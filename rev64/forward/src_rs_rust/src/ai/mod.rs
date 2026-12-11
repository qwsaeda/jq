//! ai — 人机对战 AI 贪心决策（规格 §9）
//!
//! 评分表（ai_score）+ 暗棋不透视语义。对齐 C rules.c ai_score（§9.2 评分表）。
//! ★ 重构（ROUND_重构）：拆 3 子模块（evaluate/search/greedy）+ mod.rs 残项（rank_norm/
//!   flip_pos_value + tests）。glob `pub use` re-export 保 `ai::ai_pick` 等 API 不变。
#[allow(unused_imports)] // 残段实际用 N_CELLS/rules/rank_of（clippy 非 test 构建路径分析误判）
use crate::board::N_CELLS;
#[allow(unused_imports)]
use crate::rules;
#[allow(unused_imports)]
use crate::state::{rank_of, RANK_BOMB, RANK_EMPTY, RANK_FLAG, RANK_MINE, RANK_TOP, RANK_WORKER, SIDE_UNKNOWN, State};

// ★ 重构（拆评估域）：评估 23 函数 + 常量拆到 evaluate.rs（search 域调 evaluate/root_camp_bonus/
//   root_draw_bonus）。material 改 pub(crate)（evaluate.rs 调）。
mod evaluate;
mod greedy;
mod params;
mod search;
pub use greedy::*; // ai_pick/ai_score/ai_turn/ai_enabled/gen_moves/gen_flips/apply 等 re-export（API + search/evaluate/tests 调用）
pub use search::*; // search_pick/diag_nodes/q_nodes/valve/depth 等 re-export（API + 测试 super::*）
// ★ 重构（拆评估域）：评估 23 函数 + 常量拆到 evaluate.rs（search 域调 evaluate/root_camp_bonus/
//   root_draw_bonus；测试段 `super::*` 需全量 re-export 评估函数）。
//   glob re-export（search 调用 + 测试 `super::*` 跨模块访问）——模块私有 fn/const 也导出。
pub use evaluate::*;
// ★ PARAM_TUNING_SDD：可注入评估参数（AiParams 默认 = 现值；thread-local 作用域覆盖）。
pub use params::*;

/// 阵营感知 rank 还原（裸 rank_norm：>24 钳 RANK_TOP；>12 还原 -0xc）
pub(crate) fn rank_norm(v: i32) -> i32 {
    if v > RANK_TOP.0 as i32 + 0x0c {
        RANK_TOP.0 as i32
    } else if v > RANK_TOP.0 as i32 {
        v - 0x0c
    } else {
        v
    }
}

/// AI 决策结果（走子或翻棋）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Move {
    pub from: usize,
    pub to: usize,
    pub is_flip: bool,
}

/// 贪心单步决策（规格 §9.1：遍历所有合法 (from,to) 取 ai_score 最高分者）。
///
/// 参数：
///   - `st`：当前对局状态（turn 须为 AI 方=RED，调用方守卫，§9.3 门控）
///   - `level`：难度（1=新手区弱/被动游走，≥2=贪心最优；对齐 C ui_opt_get_level）
///
/// 返回：
///   - `Some(Move)`：选中走子（is_flip=false）或翻棋（is_flip=true, from==to）
///   - `None`：无合法着法（困局兜底，调用方判困毙）
///
/// ★ ROUND_45f：翻棋格位位置价值（中心/进攻线高，边缘低）。
///   全盘随机（用户裁决）翻哪格概率一样，但翻出后的**位置价值**不同——中心格可控制/进攻，
///   边缘格无用。诊断实锤：旧翻第一个格 → AI 翻 cell1=(row0,col1) 棋盘角落（翻棋无意义）。
pub(crate) fn flip_pos_value(i: usize) -> i32 {
    let (r, c) = ((i / 5) as i32, (i % 5) as i32);
    // row 中心带（3-8）最高，次边缘（1-10）中，边缘（0/11）低
    let row_v = if (3..=8).contains(&r) { 8 } else if (1..=10).contains(&r) { 4 } else { 1 };
    // col 中线（2）最高，中带（1-3）中，边缘（0/4）低
    let col_v = if c == 2 { 5 } else if (1..=3).contains(&c) { 3 } else { 1 };
    row_v * 2 + col_v
}

/// ★ ROUND_47（用户"AI 智商还是很低级"实锤）：**暗棋翻棋 = 机会节点**，AI 不得窥视
///   未翻子真值（否则"揭示=材料增减"把翻牌决策变成"翻自己的好子"）。
///
///   诊断实锤（`tests/ai_flip_probe.rs`）：AI（蓝）首翻 97.5% 翻出**自家强子**
///   （司令/军长/师长），敌方弱子 0%；随机翻棋基线仅 8.0% → AI 在**主动把最强子
///   送给对手**。机制：搜索把翻棋当**确定节点**（`rules::flip` 揭示真 rank），
///   `evaluate` 按 side 记正负 → "揭示自家子 = +材料" 的**假信号**主导了翻牌决策。
///
/// ★ 本启发式的推导依据（**不是拍脑袋**）：
///   ROUND_45e 起暗棋布局**全盘随机**（旗/雷也散落任意非行营格）→ **所有暗格先验
///   等概率**（AI 不知哪格藏什么）→ 翻某一格的**期望材料收益恒等**（翻前暗子材料按
///   先验、翻后按真值，期望不变）→ **翻牌的选择不能来自"内容"，只能来自"位置与
///   战术上下文"**。唯一有区分度的上下文 = 该格的邻接火力：
///   - 邻接**己方**能吃子（rank≤8，非旗雷）：若翻出**敌方**弱子 → 我方立即可吃（+子）；
///   - 邻接**敌方**能吃子：若翻出**己方**子 → 立刻被吃（−子）。
///     故翻牌价值 ∝（己方火力覆盖 − 敌方火力覆盖），这与"揭示=材料增减"无关（无泄漏）。
///
///   位置基础分（`flip_pos_value`）只作次级 tie-break（翻出后能立即用 = 中心带优先）。
#[cfg(test)]
mod tests;
