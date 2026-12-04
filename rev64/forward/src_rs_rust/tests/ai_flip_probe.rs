//! ai_flip_probe — 暗棋**翻牌决策**回归判据（ROUND_47：AI 智商低的根因修复）
//!
//! ★ 根因（用户"AI 智商还是很低级"实锤取证）：
//!   暗棋里翻牌占 AI 动作的大半，而旧实现有两个耦合缺陷：
//!   D1【peek】搜索把翻牌当**确定节点**（`rules::flip` 揭示真 rank/归属），
//!      `evaluate` 按 side 记正负 → "揭示自家子 = +材料" 的**假信号**主导翻牌决策。
//!      实测：AI 首翻 **97.5%** 翻出自家强子（司令/军长/师长）——**主动把最强子送给对手**；
//!      随机翻牌基线仅 8.0%。
//!   D2【候选被限死】旧 `gen_moves` 翻牌段沿用旧半区布局的 `side != me → 跳过` 过滤
//!      → **AI 只能翻自己半边的格**，敌方格永不是候选 → ①敌方弱子 0% ②AI 永远找不到
//!      敌方雷/旗 → **暗棋唯一扛旗胜法对 AI 结构性不可达**。
//!
//! ★ 修复：翻牌 = **机会节点**（`apply_flip_blind` 盲翻 → 评估看不到真子）+ 翻牌候选
//!   去掉 side 过滤（与 `can_flip`/UI 一致）+ `flip_info_bonus`（火力覆盖差启发式，
//!   依据：ROUND_45e 起布局全盘随机 → **所有暗格先验等概率** → 翻牌价值只能来自位置
//!   与战术上下文，不可能来自"内容"）。
//!
//! 本文件是上述三点的**回归护栏**（防回退到 peek / 候选限死 / 无战术倾向）。
use junqi_rs::ai::ai_pick;
use junqi_rs::board::cell_index;
use junqi_rs::rules;
use junqi_rs::state::{Cell, Rank, Stage, SIDE_BLUE, SIDE_RED, State, MODE_FLIP};

fn clear(st: &mut State) {
    for c in st.cells.iter_mut() {
        *c = Cell::empty();
    }
    st.mode = MODE_FLIP;
    st.cfg = [1, 1, 1, 1, 1];
    st.stage = Stage::Play;
    st.turn = SIDE_RED; // AI 方 = 红
    st.ai_side = SIDE_RED;
}

fn put(st: &mut State, row: usize, col: usize, rank: u8, side: junqi_rs::state::Side, rev: bool) {
    st.cells[cell_index(row, col)] = Cell { rank: Rank(rank), side, revealed: rev };
}

/// 归一化 rank（红方 +0xc 还原）——判定"强子"用
fn norm_rank(c: &Cell) -> i32 {
    let raw = c.rank.0 as i32;
    if c.side == SIDE_RED && raw > 12 { raw - 12 } else { raw }
}

/// ★ 判据①：AI 翻牌**无内容偏置**——自家强子（司令/军长/师长）翻出率必须接近随机基线
///   （随机基线 ≈ 8%：每方 25 子中 rank≤3 共 4 枚 → 4/50 = 8%）。
///   旧实现 = 97.5%（peek 假信号）→ 本判据以 30% 为红线（留足统计噪声余量）。
#[test]
fn probe_flip_no_content_bias() {
    let (mut own_strong, mut enemy_any, mut total) = (0usize, 0usize, 0usize);
    for seed in 0..40u64 {
        let mut st = State::random_flip_layout(seed);
        st.stage = Stage::Play;
        st.turn = SIDE_BLUE;
        st.ai_side = SIDE_BLUE; // AI 执蓝
        let mv = match ai_pick(&st, 3) {
            Some(m) => m,
            None => continue,
        };
        if !mv.is_flip {
            continue;
        }
        let c = &st.cells[mv.from];
        if c.is_empty() {
            continue;
        }
        total += 1;
        if c.side != SIDE_BLUE {
            enemy_any += 1; // D2：AI 能翻敌方格
        }
        if c.side == SIDE_BLUE && norm_rank(c) <= 3 {
            own_strong += 1;
        }
    }
    assert!(total >= 30, "样本不足（total={}），判据无效", total);
    let own_rate = 100.0 * own_strong as f64 / total as f64;
    let enemy_rate = 100.0 * enemy_any as f64 / total as f64;
    assert!(
        own_rate <= 30.0,
        "AI 翻牌仍偏自家强子 {:.1}%（>30% 红线；随机基线 16% 蓝半区 4/25）→ peek 未消除",
        own_rate
    );
    // ★ ROUND_52d 续（用户"只有一方翻棋"）：翻棋限当前回合方半区 → AI（蓝）只能翻蓝半区
    //   （自己色），**不允许**翻敌方格（那是帮敌方翻子）。旧 D2"AI 必须能翻敌方格"断言
    //   已随半区语义废止——现在正确不变式 = AI 只翻己方格（enemy_rate ≈ 0）。
    assert!(
        enemy_rate <= 1.0,
        "AI 翻到了敌方格 {:.1}%（>1%）→ 翻牌候选未限半区（D2 语义回退）",
        enemy_rate
    );
}

/// ★ 判据②（D2 回归）：**只有敌方暗格可翻**时，AI 必须仍能翻（不能 None / 不能只认己方格）。
#[test]
fn probe_flip_can_target_enemy_cells_only() {
    let mut st = State::new();
    clear(&mut st);
    // 两个敌方（蓝）暗格，AI 方 = 红 → 旧 side 过滤会让候选为空 → ai_pick=None（softlock）
    put(&mut st, 6, 1, 9, SIDE_BLUE, false);
    put(&mut st, 6, 3, 11, SIDE_BLUE, false);
    let mv = ai_pick(&st, 3).expect("AI 应有翻牌候选（敌方暗格也可翻）");
    assert!(mv.is_flip, "无可走子时应翻棋，实际 {:?}", mv);
    assert!(
        mv.from == cell_index(6, 1) || mv.from == cell_index(6, 3),
        "应翻两处敌方暗格之一，实际 from={}",
        mv.from
    );
    assert!(rules::can_flip(&st, mv.from), "选中格必须可翻");
}

/// ★ 判据③（战术倾向）：**火力覆盖差**启发式——优先翻【与己方能吃子相邻】的格
///   （己方半区格，翻出己方子，邻接己方排长形成推进阵型），而不是同位置分但无火力覆盖的格。
///   (6,0) 与 (6,4) 的位置基础分相同（同 row、同边缘列），唯一差异 = (6,0) 邻接己方排长。
///   ★ ROUND_52d 续（用户"只有一方翻棋"）：翻棋限当前回合方半区 → AI=红 翻红半区（row6-11）
///   己方暗子（旧构造用蓝半区敌方格，已废）。火力覆盖语义随半区定色：翻出己方子邻接己方
///   排长 = 推进/防守连接（my_fire），非旧"吃翻出敌弱子"。
///   ★ 排长须放**非行营**格（(9,1) 是行营 is_camp(9,1)=true → is_road_step 允许斜线一步逃逸，
///   排长能斜走对角 → 测试构造失效）；(6,1) 非行营，正交四邻（5,1/7,1/6,0/6,2）封死即可。
#[test]
fn probe_flip_prefers_own_firepower_coverage() {
    let mut st = State::new();
    clear(&mut st);
    put(&mut st, 6, 1, 8, SIDE_RED, true); // 己方排长（已翻，非行营）→ 火力覆盖 (6,0)
    // 用己方地雷封死排长去路（旗/雷不可动 + 己方子挡路）→ AI 无走子可走，必须翻牌
    put(&mut st, 5, 1, 11, SIDE_RED, true);
    put(&mut st, 7, 1, 11, SIDE_RED, true);
    put(&mut st, 6, 2, 11, SIDE_RED, true);
    put(&mut st, 6, 0, 9, SIDE_RED, false); // 己方半区暗子，有火力覆盖
    put(&mut st, 6, 4, 9, SIDE_RED, false); // 己方半区暗子，无火力覆盖（位置分相同）
    let mv = ai_pick(&st, 3).expect("AI 应有翻牌候选");
    assert!(mv.is_flip, "无可走子时应翻棋，实际 {:?}", mv);
    assert_eq!(
        mv.from,
        cell_index(6, 0),
        "应优先翻与己方能吃子相邻的格（火力覆盖差启发式）"
    );
}
