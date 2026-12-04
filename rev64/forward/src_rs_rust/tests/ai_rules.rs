//! ai_rules — AI 规则层回归判据（ROUND_51 SDD §1 分层框架）。
//!
//! 用户 2026-12-02 指令："AI算法智残行为很多，比如炸弹撞小棋子的，行营不先占的，
//! 你的算法没有从根本上，规则上的设计，垃圾"。本文件把 SDD §0 诊断表里的**智残场景**
//! 固化为回归判据：任何把这些规则改回"线性参数堆砌"的改动都会 FAIL（防复发）。
//!
//! ★ 诚实边界（P5-03，2026-12-03）：本文件是**行为级判据**——构造确定性局面→`ai_pick`→
//! 断言选着落点。AI 决策含随机性，**无**"喂样本→吐伪代码"式干净对拍靶子（弱靶子），
//! 故判据为**行为级，非机械对拍**；若 AI 回退到"线性参数堆砌"会 FAIL（这正是本文件目的）。
//!
//! 规则分层（SDD §1，优先级从高到低）：
//!   R0 必胜 → R1 安全吃子 → R2 逃命（安全岛免疫）→ R3 炸弹纪律 → R4 先占营 → R5 胜法 → R6 推进。
use junqi_rs::ai::ai_pick;
use junqi_rs::board::is_camp;
use junqi_rs::state::{Cell, Rank, Side, State, MODE_FLIP, MODE_LAY, SIDE_BLUE, SIDE_RED};

fn mk(side: Side, rank: u8, cell: usize, st: &mut State) {
    st.cells[cell] = Cell { rank: Rank(rank), side, revealed: true };
}
fn lay(st: &mut State) {
    st.mode = MODE_LAY;
    st.cfg = [1, 1, 1, 1, 0];
    st.turn = SIDE_RED;
}
fn rc(cell: usize) -> String {
    format!("({},{})", cell / 5, cell % 5)
}

/// R3 炸弹纪律：相邻蓝排长（可吃但亏）+ 红行营空 → 炸弹**进营待机**，不撞排长。
///   （旧版被 advance/暴露罚拉走；炸弹是唯一能杀司令的子，不浪费在弱子。）
#[test]
fn bomb_enters_camp_not_eats_weak() {
    let mut s = State::new();
    lay(&mut s);
    mk(SIDE_RED, 10, 35, &mut s); // 红炸弹 (7,0)
    mk(SIDE_BLUE, 8, 30, &mut s); // 蓝排长 (6,0)
    let mv = ai_pick(&s, 3).unwrap();
    let (to_r, to_c) = (mv.to / 5, mv.to % 5);
    assert!(is_camp(to_r as i32, to_c as i32),
        "炸弹应进红行营待机（36），不撞排长，实选 {}->{} {}", mv.from, mv.to, rc(mv.to));
}

/// R3 炸弹纪律：相邻蓝**司令**（值得同归）→ 炸司令（唯一能杀司令的子，该用就用）。
#[test]
fn bomb_kills_commander() {
    let mut s = State::new();
    lay(&mut s);
    mk(SIDE_RED, 10, 35, &mut s); // 红炸弹 (7,0)
    mk(SIDE_BLUE, 1, 30, &mut s); // 蓝司令 (6,0)
    let mv = ai_pick(&s, 3).unwrap();
    assert_eq!((mv.from, mv.to), (35, 30),
        "炸弹应炸司令（值得），实选 {}->{}", mv.from, mv.to);
}

/// R3 炸弹纪律：相邻蓝**师长**（rank≤3 值得同归）→ 炸师长。
#[test]
fn bomb_kills_division_rank() {
    let mut s = State::new();
    lay(&mut s);
    mk(SIDE_RED, 10, 35, &mut s); // 红炸弹 (7,0)
    mk(SIDE_BLUE, 3, 30, &mut s); // 蓝师长 (6,0)
    let mv = ai_pick(&s, 3).unwrap();
    assert_eq!((mv.from, mv.to), (35, 30),
        "炸弹应炸师长（rank≤3 值得），实选 {}->{}", mv.from, mv.to);
}

/// R3 炸弹纪律：开阔地炸弹相邻蓝排长 + 红空位（无行营）→ **移开不撞排长**
///   （旧版暴露罚 200 迫使"撞排长 -40" > "暴露 -200" → 主动撞弱子）。
#[test]
fn bomb_moves_away_not_eats_weak_in_open() {
    let mut s = State::new();
    lay(&mut s);
    mk(SIDE_RED, 10, 40, &mut s); // 红炸弹 (8,0) 开阔地
    mk(SIDE_BLUE, 8, 45, &mut s); // 蓝排长 (9,0)
    let mv = ai_pick(&s, 3).unwrap();
    assert_ne!(mv.to, 45,
        "炸弹应移开不撞排长，实选 {}->{}", mv.from, mv.to);
}

/// R3 炸弹纪律（被围死）：炸弹被围、合法着法仅 {30, 40} 两个吃子（无空移）→ **两害相权**
///   撞**价值更高**的排长（rank 8），**不撞工兵级**（rank 9，浪费炸弹）。
///
/// ★ ROUND_2-A P1 修正：旧断言 `{30, 36, 40}` **包含全部合法着法 {30, 40}**（36 为行营内
///   不可入，实测合法集仅 2 格）→ **恒真**（任何 AI 含回退线性参数堆砌都能通过）；且注释
///   声称的"且不撞工兵级"**无对应断言**。现：① 把 40 改成**工兵**（合法集仍 {30, 40}），
///   ② 断言必选 **30（排长）** 而非 40（工兵）——存在不满足断言的合法着法，判据可区分。
///   ③ 断言合法着法集本身（夹具前提可审计，几何漂移会响亮失败而非静默通过）。
#[test]
fn bomb_surrounded_picks_least_bad() {
    let mut s = State::new();
    lay(&mut s);
    mk(SIDE_RED, 10, 35, &mut s); // 红炸弹 (7,0)
    mk(SIDE_BLUE, 8, 30, &mut s); // 蓝排长 (6,0) — 价值更高的可撞目标
    mk(SIDE_BLUE, 8, 36, &mut s); // 蓝排长 (7,1) — 行营内不可入（围子之一）
    mk(SIDE_BLUE, 9, 40, &mut s); // 蓝**工兵** (8,0) — 价值更低的可撞目标
    // 夹具前提：合法着法恰为 {30, 40}（36 行营内不可入）→ 断言集合本身，防几何漂移静默通过
    let legal: Vec<usize> =
        (0..60).filter(|&t| junqi_rs::rules::can_move(&s, 35, t)).collect();
    assert_eq!(legal, vec![30, 40],
        "夹具前提：炸弹合法着法恰 {{30, 40}}（实测；漂移须响亮失败）");
    let mv = ai_pick(&s, 3).unwrap();
    assert_eq!(mv.to, 30,
        "两害相权：撞**排长**(rank 8，价值高)，不撞工兵级(rank 9)；实选 {}->{}", mv.from, mv.to);
    assert_eq!(s.cells[mv.to].rank.0, 8,
        "被吃方须为排长（rank 8），非工兵级（rank 9）");
}

/// R4 先占营：无威胁 + 无净得吃 + 空行营 → **弱子（连长）**进行营（不盲目推进/送死）。
///   （旧版 advance/pst/hunting 把子拉向前进，"有营不先占"实锤；强子推进进攻，弱子占营。）
///   ★ ROUND_51b 修正：旧板面为 1v1 空盘（红连长 vs 蓝军长远端）——**终局必和**，占营奖
///   与推进同分，IDLE 平衡后（3）不足以区分，测试失去代表性。改为**中局状**：红连长(6,1)
///   相邻空红营(7,1)，蓝师长(5,2) 斜 2 格（连长**无威胁**——对角线不相邻；但前进即入蓝
///   火力圈）→ 占营是安全最优，实选 31->36 进行营。逐子门控（piece_has_net_capture /
///   piece_threatened）保证：该子无吃无威胁才占营（R4），被威胁则逃命（R2），有吃则吃（R1）。
#[test]
fn camp_first_when_idle() {
    let mut s = State::new();
    lay(&mut s);
    mk(SIDE_RED, 6, 31, &mut s); // 红连长 (6,1) 相邻空红行营 (7,1)=36
    mk(SIDE_BLUE, 3, 27, &mut s); // 蓝师长 (5,2) 斜 2 格（无直接威胁，但前进即入蓝火力圈）
    let mv = ai_pick(&s, 3).unwrap();
    let (to_r, to_c) = (mv.to / 5, mv.to % 5);
    assert!(is_camp(to_r as i32, to_c as i32),
        "无威胁弱子应先占红行营（36），实选 {}->{} {}", mv.from, mv.to, rc(mv.to));
}

/// R2 逃命：红师长被蓝军长相邻压制 → 逃（进行营/远离），**不硬碰军长送死**。
#[test]
fn flee_camp_under_strong_threat() {
    let mut s = State::new();
    lay(&mut s);
    mk(SIDE_RED, 3, 30, &mut s); // 红师长 (6,0)
    mk(SIDE_BLUE, 2, 25, &mut s); // 蓝军长 (5,0) 相邻压制
    let mv = ai_pick(&s, 3).unwrap();
    assert_ne!(mv.to, 25,
        "被军长压制应逃（不硬碰送师长），实选 {}->{}", mv.from, mv.to);
    // 逃命目标：行营 36（安全岛免疫）或 (6,1)=31（正交威胁已脱离）
    assert!(mv.to == 31 || mv.to == 36,
        "逃命应进行营(36)或脱离正交威胁(31)，实选 {}->{}", mv.from, mv.to);
}

/// ★ ROUND_52 说明（用户"小棋子主动撞大棋子"实锤）：明棋弱撞强 = 确定性自杀。
///   **机制判据不在本文件**——行为级夹具在简单局面无法区分惩罚力度（突变实验证明
///   `-300` 与 `-100000` 都不撞，判据恒真=假绿）。机制判据在 `src/ai.rs` 内部测试
///   `gen_moves_excludes_revealed_suicidal_charge`（可访问 private 候选层，含两条反向对照，
///   突变"删候选层 continue"即 FAIL）。
///   本文件只留**对外行为契约**（`ai_pick` 不选送死着法），与机制判据双保险：
///   即便内部实现改法，只要对外行为不破，此契约仍守。
fn assert_no_suicidal_pick(my_rank: u8, enemy_rank: u8, label: &str) {
    let mut s = State::new();
    lay(&mut s);
    mk(SIDE_RED, my_rank, 30, &mut s);  // 红弱子 (6,0)
    mk(SIDE_BLUE, enemy_rank, 35, &mut s); // 蓝更强明子 (7,0) 相邻
    assert!(junqi_rs::rules::can_move(&s, 30, 35),
        "[{label}] 前提：撞强子 (6,0)->(7,0) 应合法（排除属 AI 层，非规则层）");
    let mv = ai_pick(&s, 3).expect("[{label}] AI 应有着法");
    assert_ne!(mv.to, 35,
        "[{}] 弱子(rank{}) 不得撞更强明子(rank{})——确定性自杀；实选 {}->{}",
        label, my_rank, enemy_rank, mv.from, mv.to);
}

#[test]
fn contract_no_suicidal_pick_lieutenant_vs_commander() {
    assert_no_suicidal_pick(4, 1, "连长vs司令");
}

#[test]
fn contract_no_suicidal_pick_engineer_vs_commander() {
    assert_no_suicidal_pick(9, 1, "工兵vs司令");
}

/// R5 胜法（暗棋挖雷驱动，ROUND_53 修复）：蓝工兵邻**安全**敌雷（红半区，邻格无威胁）→
///   AI level3 应挖雷（暗棋唯一胜法 = 工兵挖 3 雷 + 扛旗）。旧式 `dig_pressure` 用
///   **相对竞速项**（op_avg - my_avg），双方工兵都远离雷时差≈0 → 无激励 → 工兵从不
///   接近雷 → 从不挖雷（实测暗棋 5 局终局 mines_cleared 恒 0）。
///   ★ 突变可杀伤：DIG_K 置 0（挖雷激励归零）→ 本测试 FAIL（工兵不挖，选其他着法）。
#[test]
fn engineer_digs_safe_mine() {
    let mut s = State::new();
    s.mode = MODE_FLIP;
    s.cfg = [1, 1, 1, 1, 1];
    s.turn = SIDE_BLUE;
    mk(SIDE_BLUE, 9, 25, &mut s); // 蓝工兵 (5,0)
    mk(SIDE_RED, 11, 30, &mut s); // 红雷 (6,0) 邻格（红半区，无强子威胁）
    mk(SIDE_BLUE, 7, 20, &mut s); // 蓝连长 (4,0)
    mk(SIDE_RED, 7, 21, &mut s);  // 红连长 (4,1)
    let mv = ai_pick(&s, 3).unwrap();
    assert_eq!(mv.to, 30, "工兵应挖邻格安全雷（30），实选 {}->{} {}", mv.from, mv.to, rc(mv.to));
}

// ★ 反向契约（送死过滤不得过度）由两条既有判据承担，不在此重复：
//   `bomb_kills_commander` / `bomb_kills_division_rank`（行为层：炸弹仍会撞司令）
//   + `ai::tests::gen_moves_excludes_revealed_suicidal_charge` 的反向对照③（候选层：
//     炸弹着法仍生成）。本轮修正时正是这两条一起 FAIL 才暴露"过滤误伤炸弹"。
