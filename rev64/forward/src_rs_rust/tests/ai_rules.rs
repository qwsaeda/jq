//! ai_rules — AI 规则层回归判据（ROUND_51 SDD §1 分层框架）。
//!
//! 用户 2026-12-02 指令："AI算法智残行为很多，比如炸弹撞小棋子的，行营不先占的，
//! 你的算法没有从根本上，规则上的设计，垃圾"。本文件把 SDD §0 诊断表里的**智残场景**
//! 固化为回归判据：任何把这些规则改回"线性参数堆砌"的改动都会 FAIL（防复发）。
//!
//! 规则分层（SDD §1，优先级从高到低）：
//!   R0 必胜 → R1 安全吃子 → R2 逃命（安全岛免疫）→ R3 炸弹纪律 → R4 先占营 → R5 胜法 → R6 推进。
use junqi_rs::ai::ai_pick;
use junqi_rs::board::is_camp;
use junqi_rs::state::{Cell, Rank, Side, State, MODE_LAY, SIDE_BLUE, SIDE_RED};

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

/// R3 炸弹纪律（被围死）：炸弹被 3 排长围死、无空移 → 两害相权撞一个（无奈，非主动浪费）。
///   断言：必撞围着的排长之一（别无选择），且**不撞工兵级**（排长是围子中最低可撞）。
#[test]
fn bomb_surrounded_picks_least_bad() {
    let mut s = State::new();
    lay(&mut s);
    mk(SIDE_RED, 10, 35, &mut s); // 红炸弹 (7,0)
    mk(SIDE_BLUE, 8, 30, &mut s); // 蓝排长 (6,0)
    mk(SIDE_BLUE, 8, 36, &mut s); // 蓝排长 (7,1)
    mk(SIDE_BLUE, 8, 40, &mut s); // 蓝排长 (8,0)
    let mv = ai_pick(&s, 3).unwrap();
    assert!(mv.to == 30 || mv.to == 36 || mv.to == 40,
        "被围死只能撞围着的排长（两害相权），实选 {}->{}", mv.from, mv.to);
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
