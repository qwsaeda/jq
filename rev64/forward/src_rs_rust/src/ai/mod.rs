//! ai — 人机对战 AI 贪心决策（规格 §9）
//!
//! 评分表（ai_score）+ 暗棋不透视语义。对齐 C rules.c ai_score（§9.2 评分表）。

use crate::board::N_CELLS;
use crate::rules;
use crate::state::{rank_of, Cell, MODE_LAY, Rank, RANK_BOMB, RANK_EMPTY, RANK_FLAG, RANK_MINE, RANK_TOP, RANK_WORKER, SIDE_BLUE, SIDE_RED, SIDE_UNKNOWN, State};

// ★ 重构（拆评估域）：评估 23 函数 + 常量拆到 evaluate.rs（search 域调 evaluate/root_camp_bonus/
//   root_draw_bonus）。material 改 pub(crate)（evaluate.rs 调）。
mod evaluate;
// ★ 重构（拆评估域）：评估 23 函数 + 常量拆到 evaluate.rs（search 域调 evaluate/root_camp_bonus/
//   root_draw_bonus；测试段 `super::*` 需全量 re-export 评估函数）。
//   glob re-export（search 调用 + 测试 `super::*` 跨模块访问）——模块私有 fn/const 也导出。
pub(crate) use evaluate::*;

/// 阵营感知 rank 还原（裸 rank_norm：>24 钳 RANK_TOP；>12 还原 -0xc）
fn rank_norm(v: i32) -> i32 {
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
fn flip_pos_value(i: usize) -> i32 {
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
fn flip_info_bonus(st: &State, cell: usize) -> i32 {
    let me = st.turn;
    let mut v = flip_pos_value(cell); // 基础位置分（次级 tie-break）
    let r = crate::board::cell_row(cell) as i32;
    let c = crate::board::cell_col(cell) as i32;
    // 火力覆盖差：邻接「己方能吃子」数 − 邻接「敌方能吃子」数（各封顶 2）
    let mut my_fire = 0i32;
    let mut opp_fire = 0i32;
    for (dr, dc) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)] {
        let nr = r + dr;
        let nc = c + dc;
        if !(0..=11).contains(&nr) || !(0..=4).contains(&nc) {
            continue;
        }
        let n = crate::board::cell_index(nr as usize, nc as usize);
        let oc = &st.cells[n];
        if oc.is_empty() || !oc.revealed {
            continue;
        }
        let rk = rank_of(oc).0 as i32;
        if rk == RANK_FLAG.0 as i32 || rk == RANK_MINE.0 as i32 {
            continue; // 旗/雷无火力
        }
        if rk > 8 {
            continue; // 只有 rank≤8（排长及以上）能吃工兵 → 才算"火力"
        }
        if oc.side == me {
            my_fire += 1;
        } else {
            opp_fire += 1;
        }
    }
    v += FLIP_COVER_BONUS * (my_fire.min(2) - opp_fire.min(2));
    // ★ ROUND_48：**建军队翻牌激励**（暗棋唯一胜法 = 工兵挖 3 雷 + 扛旗，而工兵与强子
    //   都在未翻暗子里）——旧翻牌分只有位置 + 火力覆盖（典型 5~30），压不过一次
    //   "行营来回蹭"（进营 +60）→ AI 在有 1 个已翻子时宁可**空移蹭营**也不翻牌
    //   （实测残局：BLUE 仅 1 子已翻明、无工兵，30+ 步在 42↔48 两个行营间来回弹，
    //   敌旗已明却不翻牌找工兵 → 撞 70 步无吃子判和）。本项：**已翻明可动子越少，
    //   翻牌越值钱**（信息/战力稀缺期建军队），封顶到满编线 —— 只改"何时翻牌"，
    //   不改变翻牌对吃子候选的相对次序（吃子仍由 negamax 材料分主导）。
    //   量纲：缺 1 个可动子 +`ARMY_BUILD_K`；到 `ARMY_BUILD_TARGET` 个可动子后为 0
    //   （此时军队成型，改走子/吃子，不再无脑翻）。
    let my_revealed = count_revealed_movable(st, me);
    v += ARMY_BUILD_K * (ARMY_BUILD_TARGET - my_revealed).max(0);
    // ★ ROUND_52d（用户裁决"翻棋探索偏置"）：暗棋**敌旗未翻明**时，翻牌带持续探索压力
    //   （找旗）。布局全盘随机（`random_flip_layout` 旗位置均匀于 50 格）→ 每格翻牌对
    //   "找旗"的信息增益**等概率**，无位置信号可循 → 只能以"持续翻牌"对冲，**不能**
    //   像 ARMY_BUILD 那样建成军队后归零（否则 AI 建军队后停翻 → 永远找不到旗，
    //   实测暗棋 W=0/5）。此压力在敌旗翻明后归零（`flag_threat_of` 接手定向驱动）。
    //   FLIP_EXPLORE_K 为**设计参数**（无原版出处）；量级与"弱吃/推进"相当——
    //   让翻牌在有吃子时让位（吃子 reset 和棋计数），无吃子时持续探索。
    if st.mode == crate::state::MODE_FLIP && enemy_flag_pos(st, me).is_none() {
        v += FLIP_EXPLORE_K;
    }
    v
}

/// ★ ROUND_48：某方已翻明且可动的子数（旗/雷不可动，未翻暗子不算）。
fn count_revealed_movable(st: &State, side: crate::state::Side) -> i32 {
    let mut n = 0i32;
    for c in st.cells.iter() {
        if c.is_empty() || !c.revealed || c.side != side {
            continue;
        }
        let r = rank_of(c).0 as i32;
        if r == RANK_FLAG.0 as i32 || r == RANK_MINE.0 as i32 {
            continue;
        }
        n += 1;
    }
    n
}

/// ★ ROUND_47：翻牌启发式权重（原文未定义 = 设计参数；量纲对齐材料分档）。
///   30 ≈ 半个排长（70）—— 不足以压过一次真实吃子（70~300），但足以压过"无收益的
///   空走/推进一步"（advance/pst 量级 ~20）→ 暗棋前期以翻牌建信息为主。
const FLIP_COVER_BONUS: i32 = 30;
/// ★ ROUND_48：建军队翻牌激励系数/满编线（**设计参数**，原文未定义）。
///   缺 1 个已翻明可动子 = +ARMY_BUILD_K；到 ARMY_BUILD_TARGET 个可动子后归 0。
///   量级（K=15）：缺 4 子 +60（≈进营），缺 5 子 +75（≈吃排长）——只在军队未成型时
///   让翻牌压过"蹭营/空移"，满编后翻牌归零、吃子/走子主导。
const ARMY_BUILD_K: i32 = 15;
const ARMY_BUILD_TARGET: i32 = 5;
/// ★ ROUND_52d：暗棋探索偏置系数（**设计参数**，无原版出处）。
///   敌旗未翻明时，每个翻牌候选 +FLIP_EXPLORE_K（等概率信息增益，见 flip_info_bonus）。
///   量级（40）：弱于真实吃子（70~300，吃子还 reset 和棋计数），强于无收益空走/推进（~20）→
///   有吃子时让位吃子、无吃子时持续探索找旗。敌旗翻明后该项归零。
const FLIP_EXPLORE_K: i32 = 40;

/// 语义（对齐 C jni_bridge.c ai_pick:309）：
///   ① 走子候选：遍历 AI 方已翻子（side==me 且 revealed），跳过旗/雷源，
///      对每个合法目标（rules::can_move + 暗棋未翻暗子目标过滤）算 ai_score，
///      取最高分（bs）；新手区额外记"sc>=2 取最小"（ws）被动游走。
///   ② 难度分流：level==1 → 新手区优先 ws（被动），无则 bs 兜底；level>=2 → 贪心 bs。
///   ③ 无走子 → 翻棋候选（遍历未翻子，接受 0xFF 定色归 me + 己方暗子，含军旗/地雷）。
pub fn ai_pick(st: &State, level: u8) -> Option<Move> {
    // ★ 2026-11-26 多步搜索：level>=2（中等/困难）走 negamax 深搜，替代单步贪心。
    //   level1（新手）保持被动贪心（规格难度分流，新手区不主动吃子/不深算）。
    if level >= 2 {
        if let Some(m) = search_pick(st, level) {
            return Some(m);
        }
        // 深搜无着（预算内无合法着）→ 回退贪心兜底（极少）
    }
    let me = st.turn; // 调用方须传 AI 方（ROUND_40 起由首翻定 ai_side，可能红/蓝）
    // ★ ROUND_45（用户"暗棋全在一起来"实锤）：暗棋开局 AI 应【优先翻棋】建立信息，
    //   而非乱走已翻子（诊断实测：level1 暗棋选已翻司令(4,2)->(4,3) 乱走不翻）。
    //   规则：暗棋下未翻子 > 已翻子（开局信息不足）→ 翻棋优先。level2/3 走 negamax
    //   已会翻（search_pick 含翻棋着法），此处只补 level1 贪心路径。
    if st.mode == crate::state::MODE_FLIP {
        let me_unrev = st.cells.iter()
            .filter(|c| !c.is_empty() && !c.revealed
                && (c.side == me || c.side == crate::state::SIDE_UNKNOWN)).count();
        let me_rev = st.cells.iter()
            .filter(|c| !c.is_empty() && c.revealed && c.side == me).count();
        if me_unrev > me_rev {
            // ★ ROUND_45f（用户"翻棋的意义是什么"实锤）：旧翻 can_flip **第一个格**（诊断
            //   实测 AI 翻 cell1=(row0,col1) 棋盘角落）——翻棋无意义感根源。改翻**位置价值
            //   最高**未翻格（中心/进攻线优先，边缘低）。全盘随机（用户裁决）翻哪格概率一样，
            //   但翻出后的**位置价值**不同：中心可控制/进攻，边缘格无用。
            let mut best: Option<usize> = None;
            let mut best_v: i32 = i32::MIN;
            for i in 0..N_CELLS {
                if rules::can_flip(st, i) {
                    // ★ ROUND_47：与深搜同口径的翻牌启发式（位置 + 火力覆盖差），
                    //   不看隐藏子真值（旧 `flip_pos_value` 只算位置，无战术区分度）。
                    let v = flip_info_bonus(st, i);
                    if v > best_v {
                        best_v = v;
                        best = Some(i);
                    }
                }
            }
            if let Some(i) = best {
                return Some(Move { from: i, to: i, is_flip: true });
            }
        }
    }
    let mut bf = None; // 贪心最优走子 (from, to)
    // ★ ROUND_52 P0-1：旧 `bs = -1` 导致所有送死着法（`eff ≈ -100_000 < -1`）
    //   无法更新 `bf` → `bf = None` → `ai_pick` 返 `None` → 引擎软锁。
    //   改 `i32::MIN`：任何着法（含送死）都能更新 `bf`，P0-1 兜底段才能兜住。
    let mut bs: i32 = i32::MIN;
    // ★ ROUND_52d：纪律否决的最优着法（最差中的最好，P0-1 兜底用）。
    //   纪律过滤（discipline_veto）会排除自杀/炸弹浪费着法 → `bf` 可能 None；
    //   若所有规则合法着法全被否决，回退 `bf_vetoed`（总比不动等死好，P0-1 语义）。
    let mut bf_vetoed: Option<(usize, usize)> = None;
    let mut bs_vetoed: i32 = i32::MIN;
    // ★ ROUND_45b（用户"直线不吃棋子"实锤）：安全吃子候选（真实吃子且不被反吃）。
    //   exchange_adjust 未罚（sc==sc0）且非同级互杀（sc0>2）→ 安全净吃。
    //   level1 优先安全吃子（旧阈值 bs>=100 太高：师长吃排长=50<100 不达 → 选行营，
    //   诊断实测"直线不吃棋子"）。新手区被动=不冒险，安全吃子不算冒险。
    let mut bf_safe = None;
    let mut bs_safe: i32 = -1;
    let mut wf = None; // 新手档走子（★ ROUND_18：改为取 eff 最大=走远，不再取最小）
    let mut ws: i32 = -1;

    for i in 0..N_CELLS {
        let c = &st.cells[i];
        if c.rank == RANK_EMPTY || c.side != me || !c.revealed {
            continue;
        }
        let r = i32::from(rank_of(c));
        if r == RANK_FLAG.0 as i32 || r == RANK_MINE.0 as i32 {
            continue; // 旗/雷源不可走
        }
        for t in 0..N_CELLS {
            if t == i {
                continue;
            }
            if !rules::can_move(st, i, t) {
                continue;
            }
            let d = &st.cells[t];
            // ★ ROUND_22 P1 修复（AI 死锁根治）：删旧"暗棋未翻目标不入候选"限制。
            //   旧注释称"与 move_legal 拦截语义一致"是误述——rules.rs 早就允许撞暗子
            //   （R26-Q7 移除不可撞限制）。AI 拒吃暗子但 can_move=true + 困毙不判 +
            //   ai_pick=None 时 OnTimer 不动作也不复查 → 玩家可感知"电脑不走卡住"（Probe 实证）。
            //   不透视由 ai_score 保证（暗目标恒返 2，不读真 rank），无需此处再拦。
            // ★ ROUND_52d：纪律否决统一（单一真值 `discipline_veto`，与 gen_moves 同口径）。
            //   实锤 seed5：`search_pick` 预算耗尽返 None → 贪心 fallback 用 `rules::can_move`
            //   直接生成（旧无过滤），蓝炸弹@1→0 吃已翻明排长（rank=4）——纪律违规。
            //   修：fallback 也走 `discipline_veto`（见下方 eff 计算后）。但**全被否决时须保留
            //   P0-1 兜底**（不返 None = 软锁）：被否决着法记 `bf_vetoed`（最差中的最好）。
            let sc0 = match ai_score(c.rank.0 as i32, d.rank.0 as i32, d.revealed) {
                Some(v) => v,
                None => continue, // 脏输入/不可走源（原 -2/-1 哨兵）跳过，不污染
            };
            // ★ 2026-11-26 AI 智力改进：对真实吃子做落点安全/交换评估（防"挂子"）。
            //   空移/暗子目标/非吃子 → exchange_adjust 原分返回，不改变基线。
            let mut sc = exchange_adjust(st, i, t, me, sc0);
            // ★ ROUND_45（用户"有行营不占"实锤）：目标格=安全岛（行营/大本营）→ 加行营奖励。
            //   旧版贪心路径（level1）完全没有行营奖励 → level1 永不进行营（诊断实测：
            //   师长@(2,0) 相邻空行营，level1 选(2,0)->(5,0) 不占）。行营是安全岛（原文
            //   「行营是个安全岛，进入以后敌方棋子不能吃」），所有难度都该珍惜。
            let (tr_, tc_) = (crate::board::cell_row(t) as i32, crate::board::cell_col(t) as i32);
            if crate::board::is_camp(tr_, tc_) || crate::board::is_base(tr_, tc_) {
                // ★ ROUND_45g：炸弹进安全岛奖励更高（炸弹保威慑，被碰=浪费）
                let bonus = if i32::from(rank_of(&st.cells[i])) == RANK_BOMB.0 as i32 {
                    CAMP_BONUS_BOMB
                } else { CAMP_BONUS };
                sc += bonus;
            }
            // ★ 用户 2026-11-24 指正"电脑在直线轨道一步一走"：ai_score 对空格恒返 2，
            //   故 sc>bs 只取遍历到的第一个空格（通常相邻一步），AI 从不沿铁路滑到远处。
            //   修：对【纯空移】（目标空格）按移动距离给额外偏好——同样空移，走得更远的优先。
            //   吃子/挖雷/扛旗分（700/1000）远大于空移偏好，吃子仍优先；不破坏难度分流。
            let move_dist = (crate::board::cell_row(t) as i32 - crate::board::cell_row(i) as i32).abs()
                + (crate::board::cell_col(t) as i32 - crate::board::cell_col(i) as i32).abs();
            // ★ 用户 2026-11-24 反馈"直线还是只能一步走和吃子"：同分目标恒取遍历先遇到的
            //   【最近格】→ 观感一步一挪。修：加距离偏好——同分时优先沿铁路滑到【远】目标。
            //
            // ★ ROUND_34 修正旧尺度残留：门槛 `sc >= 100` 来自**旧扁平表**(1000/900/800/700)，
            //   换材料表后「师长吃排长」= 82 **低于门槛**、「炸弹打司令」= 304、「挖雷」= 250
            //   高于门槛 → 距离偏好只对高价值吃子生效（"选择性距离偏好" = 假调参）。
            //   现改用【是否真实吃子】作判据（有敌子目标 = 吃子），而非某个魔法分值：
            //   吃子一律加距离偏好，空移/暗子/送死维持原语义（新手不吃暗子/不送死基线）。
            let is_real_capture = !d.is_empty() && d.revealed;
            let eff = if d.rank == RANK_EMPTY || is_real_capture { sc + move_dist } else { sc };
            // ★ ROUND_52d：纪律否决（见上方注释）——否决着法记 `bf_vetoed`（最差中的最好，
            //   P0-1 兜底用）；`bf` 主路径只收纪律合法着法。
            if discipline_veto(st, me, i, t) {
                if eff > bs_vetoed {
                    bs_vetoed = eff;
                    bf_vetoed = Some((i, t));
                }
                continue;
            }
            if eff > bs {
                bs = eff;
                bf = Some((i, t));
            }
            // ★ ROUND_45b：安全吃子记录——真实吃子、exchange 未罚（sc==sc0，不被反吃）、
            //   非同级互杀/非亏（sc0>2，同归于尽=1 不算安全净吃）。
            if is_real_capture && sc == sc0 && sc0 > 2 && eff > bs_safe {
                bs_safe = eff;
                bf_safe = Some((i, t));
            }
            // ★ ROUND_18 审计修复（wf 方向纠正）：旧版 wf"取最小分"与距离奖励结合后
            //   反而选【最近空格】→ level=1（默认）仍一步一走。
            //   修：wf 只在【空移候选】中取 eff 最大（走远），保持"新手不主动吃子"语义
            //   —— 吃子由 bf 主导（level1 的 wf 优先即不吃子），空格里则选最远合法格。
            if eff >= 2 && d.rank == RANK_EMPTY && eff > ws {
                ws = eff;
                wf = Some((i, t));
            }
        }
    }

    // ★ ROUND_52 P0-1（审计 P0）：贪心门槛 `bs >= 1` 在**所有着法都是送死**（`bs = -100_000`）时
    //   拒绝返回任何着法 → `ai_pick` 返 `None` → 引擎 `run_ai_reply` 既不落子也不重排节拍
    //   → **软锁**（规则层 `side_stalemated = false` 说"可动"，AI 层说"无着"，引擎谁也不认）。
    //   构造：己方子所有规则合法目标全为更强明子（弱撞强 = `gen_moves` 过滤排除，
    //   贪心 `ai_score = -100_000 < 1` 也排除）→ 整局卡死。
    //   修：`bs >= 1` 正常返回；否则 **回退到"最差中的最好"**（仍选 `bf`，哪怕送死）
    //   → 总比不动等死好（与规则层"困毙判负"语义一致）。
    let best = |f: usize, t: usize| Move { from: f, to: t, is_flip: false };
    if level == 1 {
        // ★ ROUND_45b：安全吃子（不被反吃、非同级互杀）优先——新手区被动=不冒险。
        if let Some((f, t)) = bf_safe {
            if bs_safe > 2 {
                return Some(best(f, t));
            }
        }
        if let Some((f, t)) = wf {
            return Some(best(f, t));
        }
        if let Some((f, t)) = bf {
            if bs >= 1 {
                return Some(best(f, t));
            }
        }
    } else if let Some((f, t)) = bf {
        if bs >= 1 {
            return Some(best(f, t));
        }
    }
    // ★ P0-1 兜底：所有纪律合法着法都是送死/被否决（bs < 1 或 bf=None）→ 选"最差中的最好"。
    //   规则层仍可动（side_stalemated=false）但 AI 无着 = 软锁。困毙判负总好过永久卡死。
    //   ★ ROUND_52d：纪律过滤后 `bf` 可能 None（全被否决）→ 回退 `bf_vetoed`（否决着法中
    //   最优，如"唯一合法着=撞更强明子"的送死），保持 P0-1 不返 None。
    if let Some((f, t)) = bf {
        return Some(best(f, t));
    }
    if let Some((f, t)) = bf_vetoed {
        return Some(best(f, t));
    }

    // 无走子 → 翻棋候选
    // ★ ROUND_52d（审计 P0，seed0 实锤）：旧版在此处加 `c.side != me && c.side != SIDE_UNKNOWN`
    //   过滤，只翻**己方/未知**暗子——但 `rules::can_flip`（ROUND_40「任意暗子可翻」）允许翻
    //   **敌方**暗子，且 `random_flip_layout` 预分配 side=BLUE/RED（非 UNKNOWN）→ 当 AI 唯一合法
    //   着法是翻**敌方**暗子（己方子全卡死 + 未翻格皆敌侧）时，此过滤排除全部候选 → `ai_pick`
    //   返 `None` → 引擎软锁（规则层 `side_stalemated=false` 说可动，AI 说无着，谁也不认）。
    //   实锤 seed0：红方 3 个可翻格 side 全 = Blue，`can_flip` 全真，`ai_pick(Red,1)`=None。
    //   修：与 `can_flip` 同口径（删 side 过滤），与上段翻牌路径（`rules::can_flip` 遍历）一致。
    for i in 0..N_CELLS {
        if rules::can_flip(st, i) {
            return Some(Move { from: i, to: i, is_flip: true });
        }
    }

    // 空移兜底 ★ RRULE-007 标注：bf=Some 需 sc>bs（bs 初值 -1），而 ai_score 对合法着法
    //   恒返回 ≥1 ⇒ bf=Some 时 bs≥1 ⇒ 上方 L92/L97 必先 return，故此分支正常路径不可达。
    //   保留作脏数据/未来评分改动的防御兜底，勿误以为它是活跃选着路径。
    if let Some((f, t)) = bf {
        return Some(Move { from: f, to: t, is_flip: false });
    }
    None
}

/// AI 介入门控（规格 §9.3：仅人机 vs_ai 且 AI 方回合且 PLAY 阶段）
/// ★ ROUND_40：AI 是否该走——按首翻确定的动态 `ai_side`（不再硬编码红方）。
///   首翻前 `ai_side=UNKNOWN` → 恒 false（无阵营业务，等玩家翻子定色）。
pub fn ai_turn(st: &State) -> bool {
    st.ai_side != crate::state::SIDE_UNKNOWN
        && st.turn == st.ai_side
        && matches!(st.stage, crate::state::Stage::Play)
}

pub fn ai_enabled(st: &State, vs_ai: bool) -> bool {
    vs_ai && ai_turn(st)
}

/// 贪心单步评分（规格 §9.2）。
///
/// 返回分数：
///   +1000 吃子（src 强压 dst 弱，含炸弹撞旗 10<12）
///    +900 同级互杀（含炸弹撞炸弹）
///    +800 炸弹同归（炸弹撞普通子/炸弹撞雷）
///    +700 工兵挖雷
///       2 空移 / 暗棋未翻暗子（不透视）
///       1 送死（src 弱碰 dst 强 / 普通子撞雷）
///      -1 军旗/地雷源（不可走）
///      -2 脏输入（负 rank / src>24 / 空源）
///
/// 暗棋不透视：dst_rank 非空 且 dst_revealed=0 → 恒给 2（不按真 rank 透视敌子）。
/// 子力价值表（rank → 价值；rank 越小越强：1=司令最强 ... 8=排长最弱，
/// 9=工兵、10=炸弹、11=地雷、12=军旗）。
///
/// ★ 2026-11-26 AI 智力改进：把"所有吃子都 1000 / 同级都 900 / 炸弹都 800"的扁平
///   评分（用户实测"AI 智力差"根因之一：AI 拿炸弹打排长、拿司令撞司令同级互杀、无脑送子）
///   改为【材料价值感知】，让 AI：
///     ① 优先用廉价子吃高价值子（净得材料为正）
///     ② 不把司令/军长/炸弹浪费在排长/连长等低价值目标上（材料倒挂 → 低分/负分）
///     ③ 避免同级互杀亏子（双方同归于尽 = 我方也损失，低于空移）
/// 棋子材料估值（**设计参数，无原版出处** —— 原版只给【战斗位阶】，不给材料分）。
///
/// ★ ROUND_34 修正（依据 = rulelay/ruleflip 吃子等级原文「司令 > 军长 > 师长 > 旅长 >
///   团长 > 营长 > 连长 > 排长 > 工兵」）：
///   旧版把工兵定成 85 > 排长 70，**与原文位阶直接倒置** —— AI 因此优先去杀"排长"
///   之外的低价值目标时误判工兵（原文：排长吃工兵，排长 > 工兵），且
///   `exchange_adjust` 的"净得"判定（victim-attacker）因该倒置只在"排长吃工兵"
///   这一条路径上可达，其余吃子恒判净亏 → 大量合法吃子被 -400 否决
///   （实证：师长吃排长 82 分 → 被判 -400 → AI 宁可空走 2 分，用户观感"有子不吃"）。
///   现按原文位阶严格单调：工兵 60 < 排长 70。
///
/// 【数值口径说明（诚实边界）】
///   - 战斗位阶**顺序**有原文依据；**绝对数值**无出处，是设计参数。
///   - 炸弹/地雷/军旗的绝对值同为设计参数；它们的【战斗语义】有原文依据：
///     炸弹遇任何子同归于尽（rulelay）、地雷仅工兵可挖（ruleflip）、军旗被扛即胜。
///   - 工兵的挖雷/扛旗**战略**价值由 `MINE_CLEAR_BONUS`（挖雷进度）单独表达，
///     不再靠抬高材料分——避免与战斗位阶混为一谈（原文位阶是排长 > 工兵）。
pub(crate) fn material(rank: i32) -> i32 {
    match rank {
        1 => 300,   // 司令
        2 => 260,   // 军长
        3 => 220,   // 师长
        4 => 190,   // 旅长
        5 => 160,   // 团长
        6 => 130,   // 营长
        7 => 100,   // 连长
        8 => 70,    // 排长
        9 => 60,    // 工兵（原文位阶：排长 > 工兵 → 战斗材料低于排长）
        10 => 240,  // 炸弹（可杀任何子，宝贵）
        11 => 120,  // 地雷（防御，不可动）
        12 => 200,  // 军旗（★ ROUND_34：5000→200；扛旗=终局由 terminal() 的 MATE 表达，
                    //   不再用材料分近似——旧 5000 单点支配全盘，且 cfg[3] 关时旗被移除
                    //   会让评估永久偏移 +5000）
        _ => 0,
    }
}

/// ★ 2026-11-26 AI 智力改进：落点安全 / 交换评估。
///
/// 对【真实吃子】候选（目标已翻开且非空），模拟该步后检查对方能否白吃或换掉我方落子：
///   - 对方能白吃/换掉（对方攻击子 rank 更小或为炸弹）→ 按【实际净材料损失】重罚，
///     让 AI 不把子送到对方嘴里（"挂子"是用户可见的"智力差"第二根因）。
///   - 空移/暗子目标/非吃子 → 原分返回（不评估）。
///
/// ★ ROUND_34 重写（旧版有两处**逻辑倒置**，是"AI 不肯吃子"的直接制造者）：
///   ① 旧版 `net = victim - attacker` 且 `net > 0` 才免罚。但"大压小"吃子里
///      **攻击方 rank 更小 = 更强 = 材料更高** → net 恒为负 → **所有可被反吃的
///      合法吃子一律 -400**（注释描述的"廉价吃高价再被反吃仍净赚"在规则上不可达：
///      能吃就意味着比对方强）。实测后果：AI 拒绝几乎所有吃子。
///   ② 旧版 -400（挂子）< -300（送死）→ "被反吃"被判得比"直接自杀"更糟，
///      材料意义上正好颠倒（挂子 = 换子 = 得 victim 亏 attacker；自杀 = 纯亏 attacker）。
///   现改为：**罚额 = 实际净材料损失**（attacker - victim 的正部），按材料量纲，
///   并保证"挂子损失 ≤ 送死损失"（同等交换下两者都不优于空移）。
///   同时补上旧版缺失的**终局检查**：我这步已终局（扛旗即胜）→ 直接放行，
///   不再被挂子罚否决（否则去掉大额军旗材料后 AI 会拒绝赢棋）。
fn exchange_adjust(st: &State, from: usize, to: usize, me: crate::state::Side, base: i32) -> i32 {
    let d = &st.cells[to];
    // 只有"攻击已翻开敌子"才值得做交换评估（空移/暗子目标无信息，不评估）
    if d.is_empty() || !d.revealed {
        return base;
    }
    let mut st2 = st.clone();
    if rules::try_move(&mut st2, from, to).is_err() {
        return base;
    }
    // ★ ROUND_34 补终局检查：扛旗即胜（cfg3 开）→ 这步已结束对局，无"被反吃"可言。
    if st2.stage == crate::state::Stage::Over {
        return base;
    }
    let my = &st2.cells[to];
    if my.is_empty() {
        return base; // 攻击方同归/炸弹也死 → base 已含同级/炸弹语义
    }
    let myr = rank_of(my).0 as i32;
    if myr == RANK_FLAG.0 as i32 {
        return base; // 扛旗即胜，无安全顾虑
    }
    let opp = me.opposite();
    let mut threat = false;
    for o in 0..N_CELLS {
        let oc = &st2.cells[o];
        if oc.is_empty() || oc.side != opp || !oc.revealed {
            continue;
        }
        let or_ = rank_of(oc).0 as i32;
        if or_ == RANK_FLAG.0 as i32 || or_ == RANK_MINE.0 as i32 {
            continue;
        }
        if !rules::can_move(&st2, o, to) {
            continue;
        }
        // 对方能吃我落点：同rank（同级互杀=我方也死）或更小rank（白吃）或炸弹（同归换我）
        if or_ <= myr || or_ == RANK_BOMB.0 as i32 {
            threat = true;
            break;
        }
    }
    if !threat {
        return base;
    }
    // 对方能换掉/白吃我：实际净材料损失 = 我的攻击子材料 - 我吃到的敌子材料。
    //   两者都是"材料"量纲 → 罚额与 ai_score 的吃子分同量纲，可直接相加比较。
    let victim = material(rank_of(&st.cells[to]).0 as i32);
    let attacker = material(myr);
    let loss = (attacker - victim).max(0);
    if loss == 0 {
        return base; // 换子不亏材料（吃到的 ≥ 亏掉的）→ 不罚
    }
    // 罚额 = 净损失本身（不再额外放大），并夹在"不低于空移"的合理区间：
    //   亏本交换至少不能优于空移（空移 base=2），故取 max(loss, base 之上界)。
    //   用 base 自身做上界 → 挂子着法一定劣于同分支的空移，不会被"贪吃"选中。
    base.saturating_sub(loss).min(base - 1)
}

pub fn ai_score(src_rank: i32, dst_rank: i32, dst_revealed: bool) -> Option<i32> {
    // 脏输入拦截（规格 §9.2 哨兵 -2）
    if src_rank < 0 || dst_rank < 0 {
        return None;
    }
    if src_rank > 24 {
        return None;
    }
    // ★ RRULE-009 修复：dst_rank 上界守卫（与 src 对称）。save.rs:153 契约 rank∈[0,24]，
    //   脏目标 rank（存档/BT 注入 >24，如 255）此前经 rank_norm 钳到 12 被当军旗评 1000 分，
    //   AI 基于损坏数据决策。正常对局 rank≤24 不受影响。
    if dst_rank > 24 {
        return None;
    }
    if src_rank == 0 {
        return None; // 空源哨兵
    }
    let r = rank_norm(src_rank);
    // 军旗/地雷源不可走
    if r == RANK_FLAG.0 as i32 || r == RANK_MINE.0 as i32 {
        return None;
    }
    // 暗棋未翻暗子目标：不透视，恒 2
    if dst_rank != 0 && !dst_revealed {
        return Some(2);
    }
    // 空格目标：空移 2
    if dst_rank == 0 {
        return Some(2);
    }
    // 有目标子（已翻开）
    let dr = rank_norm(dst_rank);
    // 军旗：扛旗即胜（普通子扛旗）
    // ★ ROUND_39（用户裁决 R-04）：**旗不允许被撞毁** —— 炸弹撞旗是非法着法，
    //   ai_score 不给胜分（返回 None → ai_pick 跳过该候选）。
    if dr == RANK_FLAG.0 as i32 {
        if r == RANK_BOMB.0 as i32 {
            return None; // 炸弹不可撞旗（非法着法，评分层也不推荐）
        }
        return Some(5000);
    }
    if dr == RANK_MINE.0 as i32 {
        // 雷特判
        if r == RANK_WORKER.0 as i32 {
            return Some(250); // 工兵挖雷（好，但不及吃高价值子）
        }
        if r == RANK_BOMB.0 as i32 {
            return Some(30); // ★ 炸弹撞雷：亏（炸弹宝贵，旧 800 = 炸弹浪费根因）
        }
        return Some(-300); // ★ 普通子撞雷：送死重罚（旧 1 不够狠）
    }
    if r < dr {
        // 大压小：材料净得（用廉价子吃高价值子优先）。旧 1000 扁平 = AI 不区分
        // 司令吃排长 vs 排长吃司令，导致无脑浪费高价值子。
        // 系数 0.4：过度用高价值子吃低价值子仍会被明显压分（司令吃排长=100+70-120=50，
        // 排长吃司令=100+300-28=372），但保证"任意吃子"都高于空移(2)——不因过度惩罚
        // 而拒绝一切吃子（那样 AI 会永不进攻）。
        let mv = material(dr);
        let ma = material(r);
        return Some(100 + mv - (ma * 4) / 10);
    }
    if r == dr {
        // ★ 同级互杀：双方同归于尽 = 我方也损失（亏子）。旧 900 让 AI 无脑同级交换
        //   （用户实测"AI 智力差"根因）。降到 1（低于空移 2），除非无空移/无更优否则避免。
        return Some(1);
    }
    if r == RANK_BOMB.0 as i32 {
        // ★ 炸弹撞弱普通子：材料感知炸弹纪律。目标价值 ≥ 炸弹价值*0.6 才值得用，
        //   否则（炸弹打排长/连长）宁可不动（旧 800 = 炸弹浪费根因）。
        let mv = material(dr);
        let mb = material(r);
        if mv >= (mb * 6) / 10 {
            return Some(100 + mv - (mb * 4) / 10);
        }
        return Some(-40);
    }
    // 送死（攻击方更弱）：
    // ★ ROUND_52 修正（用户"小棋子主动撞大棋子"实锤）：走到这里时 `dst_revealed` **必为 true**
    //   （函数开头 `dst_rank!=0 && !dst_revealed → Some(2)` 已截走暗子目标），
    //   即这是**纯明棋送死**——已知对方更强还撞过去 = 确定性自杀，属**结果**而非"偏好"。
    //   旧 -300 不够狠：实测 20 局明/暗对弈 **48/435=11.0% 的吃子是弱撞强**
    //   （rank7=11/rank8=14/rank9=12，样例含 (9,1) 工兵撞司令、(4,1) 连长撞司令）——
    //   因接敌项 HUNT_K=6/格（最远 +90）+ 推进 2/格 + 占营 3 + 位置分等累积正项
    //   足以把 -300 抬到"可选"区间。改 **-100000**：低于任何累积正分之和，
    //   正常局面永不选；仅当**所有己方子都只能送死**（真死局）时才会落到此处，
    //   与"困毙判负"语义一致（总比不动等死好）。
    //   暗棋不受影响：暗子目标在函数开头已恒返 2（不透视），信息价值保留。
    Some(-100_000)
}

// ═══════════════════════════════════════════════════════════════════════════
// ★ 2026-11-26 多步搜索（用户指正"AI 仍是贪心单步（非深搜）这么垃圾"）
//
// 旧 ai_pick = 1-ply 贪心：只看自己这一步，看不到"我吃子后对方吃回"的换子损失、
// 看不到"我走子后对方能吃我"的挂子。用户明确要求非单步。
//
// 实现：negamax + alpha-beta 剪枝 + 迭代加深 + 静态评估（材料 + 推进 + 挂子惩罚）。
//   - depth=2（level2）/ depth=4（level3，ROUND_31 从 3 提到 4 看穿缓慢陷阱）；
//     level1（新手）保持被动贪心（规格难度分流）。
//   - 暗棋诚实：搜索内只展开"确定性"着法（空格/已翻敌子/翻棋）；"吃未翻暗子"结果
//     未知，不入深层搜索（不透视），根节点给保守分（ai_score 暗棋档=2）。翻棋是
//     确定性公开信息（翻后双方可见），可入搜索。
//   - 节点预算：设备 AI 不能卡顿，超预算用已完成深度结果（fail-soft）。
// ═══════════════════════════════════════════════════════════════════════════

/// 搜索胜/负分（远超任何材料总和，避免误用为材料）
const MATE: i32 = 1_000_000;
const NEG_INF: i32 = -2_000_000;
const POS_INF: i32 = 2_000_000;

/// 搜索预算（★ ROUND_32：节点预算为主（确定性）+ 时间安全阀兜底）。
///
/// 旧版固定 `MAX_NODES=1200`：中局（双方各 12 子、branching~26+）depth3 即耗尽，
/// 深层搜索无从谈起。本轮把着法生成提速（几何预筛 + 静态搜索只生吃子着法）后，
/// 同节点数耗时下降，故上调节点预算换真实深度。
///
/// **为什么用节点预算而非纯时间预算**：节点预算在任何机器上给同样的思考深度，
/// 行为可复现（同一局面恒出同一着法）——时间预算会让负载/机器快慢改变 AI 决策，
/// 实测并行测试下同一探针因负载漂移出不同着法（flaky）。
/// `TIME_HARD_CAP_MS` 仅作安全阀：慢机/高负载下防异常停顿（正常路径由节点预算先绑）。
/// 真机掩蔽：AI 应着本有 500ms（翻棋后 1000ms）应着延迟（jni.rs AI_REPLY_DELAY_MS），
/// 且 `ai_pick` 在 OnTimer 线程执行、wgpu 渲染线程独立 33ms 帧循环 → 搜索耗时不卡渲染。
const MAX_NODES: usize = 32_768;
/// ★ ROUND_33（用户"AI 挨强敌不退/有营不进"）：单次静态搜索深度上限。
///
/// 真机实测（稠密 24 子局面，节点预算演进）：
///   ① 旧版 `n=8192 q=7762 d=2` —— **95% 预算被静态搜索吃掉**，主搜索只剩 ~430 节点，
///      迭代加深只能完成 depth 2（≈贪心+1 层）。这就是用户看到的"AI 挨着强敌不退、
///      有行营不进"——它根本没看到第 3、4 层。
///   ② 节点预算 4× 后 `n=32768 q=20777 d=3` —— 静态搜索仍占 63%，depth 3。
///   ③ 限制单次静态搜索深度到 2 层 → 静态搜索节点降到千级，主搜索拿回预算 → depth 4。
///
/// 曾试"全局节点封顶"（q_nodes 达上限后整局不再做静态搜索）→ **已撤回**：它会把
/// quiescence 整局关掉，等于重开地平线效应（ROUND_31 刚修好的挂子问题会回来）。
/// 取 2 层的理由：2 层足以看穿"这个子会被白吃"（1 层）与"吃我的子会被反吃"（2 层），
/// 4 层以上的吃子链在军棋里极罕见；更深的棋形交给主搜索的 depth 4 负责。
const Q_DEPTH: i32 = 2;
/// ★ ROUND_33：安全阀从 120ms 提到 400ms。
///
/// 120ms 是真机 depth2 的**共犯**：节点成本 ~2.9us/节点，120ms 只能跑 ~4000 节点，
/// 而稠密局面 depth4 需 ~31000 节点。安全阀一旦先于节点预算触发，`poisoned` 置位、
/// 置换表停写、迭代加深退回浅深度——AI 就退化成贪心。
///
/// 400ms 的依据：真机实测 depth4 稠密局面（ROUND_32 批次）中位 78ms / 最差 132ms，
///   距 400ms 有余量；（ROUND_33 批次改静态搜索深度后同一诊断局面中位 92ms，
///   两个数字对应不同批次/局面，见 AI_INTELLIGENCE_IMPROVEMENT.md 表格）。
/// 且 `ai_pick` 在 OnTimer 线程跑、渲染线程独立 33ms 帧循环，AI 应着本有 500ms 掩蔽
/// （翻棋后 1000ms）。安全阀只在**异常**（病态局面/低配机）时兜底，不该参与正常决策。
const TIME_HARD_CAP_MS: u64 = 400;
/// 时间检查粒度（每 N 节点读一次时钟，摊薄 Instant::now 开销）。
const TIME_CHECK_EVERY: usize = 32;

struct NodeBudget {
    deadline: std::time::Instant,
    nodes: usize,
    /// ★ quiescence 单独计数：主搜索与静态搜索争抢同一预算。若 q 吃掉大头，根迭代加深
    ///   只能完成浅深度（AI 退化成贪心）——这个拆分是定位"AI 想得浅"的唯一入口。
    q_nodes: usize,
    since_check: usize,
    valve_fired: bool,
    /// ★ ROUND_36：节点上限（按难度档位区分；level4 好友区用 2× 预算）。
    limit: usize,
}

impl NodeBudget {
    #[cfg(test)]
    fn new() -> Self {
        Self::with_limit(MAX_NODES)
    }
    #[cfg(test)]
    fn with_limit(limit: usize) -> Self {
        Self::with_limit_cap(limit, None)
    }
    /// ★ ROUND_52d 续（flaky 根治）：`level4_plays_stronger_than_level3` 依赖 level4 在
    ///   TIME_HARD_CAP_MS(400ms) 内完成 depth4——加载机器上超时→depth3 截断→==level3→flaky FAIL。
    ///   测试用 `Some(大 cap)` 走确定性路径（时间阀不触发，纯节点预算决定深度）。
    ///   cap_ms=None = 生产默认 TIME_HARD_CAP_MS。
    fn with_limit_cap(limit: usize, cap_ms: Option<u64>) -> Self {
        NodeBudget {
            deadline: std::time::Instant::now()
                + std::time::Duration::from_millis(cap_ms.unwrap_or(TIME_HARD_CAP_MS)),
            nodes: 0,
            q_nodes: 0,
            since_check: 0,
            valve_fired: false,
            limit,
        }
    }
    /// 每节点计费。返回 true = 主预算耗尽 或 安全阀触发，调用方转 fail-soft。
    #[inline]
    fn charge(&mut self, q: bool) -> bool {
        self.nodes += 1;
        if q {
            self.q_nodes += 1;
        }
        if self.nodes >= self.limit {
            return true;
        }
        self.since_check += 1;
        if self.since_check >= TIME_CHECK_EVERY {
            self.since_check = 0;
            if std::time::Instant::now() >= self.deadline {
                self.valve_fired = true;
                return true;
            }
        }
        false
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// ★ ROUND_32（用户"增强 AI，军棋 AI 网上一堆算法"）：置换表 + 迭代加深排序
//
// 军棋铁路滑行（一子可滑任意格）使同一局面经大量不同着法序可达——传统 alpha-beta
// 会把这些异序同局面重复搜索。置换表（Transposition Table）缓存"局面→已算分值"，
// 命中即复用，同节点预算下等效加深（公开算法：chessprogramming.org "Transposition
// Table"，与负值 fail-soft 界限标志配套）。
// 同时补齐迭代加深的经典收益：上一轮最佳着法下轮优先搜（根节点），配合 MVV-LVA
// 深层排序，alpha-beta 剪枝率显著提升。
// ═══════════════════════════════════════════════════════════════════════════

/// 置换表槽数（8192 × 32B = 256KB 静态分配，无堆增长）。
const TT_SIZE: usize = 8192;

/// 界限标志：精确 / 下界（fail-high）/ 上界（fail-low）。
const FLAG_EXACT: i32 = 0;
const FLAG_LOWER: i32 = 1;
const FLAG_UPPER: i32 = 2;

/// 置换表条目（Copy + Default；hash=0 且 depth=0 = 空槽，由 depth>0 判据排除误命中）。
#[derive(Clone, Copy, Default)]
struct TtEntry {
    hash: u64,
    depth: i32,
    flag: i32,
    score: i32,
    best: u32, // 编码 Move（from|to<<6|flip<<12），0 = 无最佳着法
}

/// Move 编码进 u32（from/to ≤ 59 各 6 位，flip 1 位）；非翻棋的 from==to 非法故 0 可作哨兵。
fn move_to_code(m: Move) -> u32 {
    m.from as u32 | ((m.to as u32) << 6) | (u32::from(m.is_flip) << 12)
}
fn code_to_move(c: u32) -> Option<Move> {
    if c == 0 {
        return None;
    }
    Some(Move {
        from: (c & 0x3f) as usize,
        to: ((c >> 6) & 0x3f) as usize,
        is_flip: (c >> 12) & 1 != 0,
    })
}

/// 置换表：局面哈希 → 已算分值。★ 每次 `search_pick` 重建——分值与本轮节点预算/
/// 回合绑定，跨局复用会把上一局的（可能 fail-soft 截断的）分值污染进新局。
struct Tt(Vec<TtEntry>);

impl Tt {
    fn new() -> Self {
        Tt(vec![TtEntry::default(); TT_SIZE])
    }
    /// 命中（键相等且为有效条目）返回条目。
    fn get(&self, h: u64) -> Option<&TtEntry> {
        let e = self.0.get((h as usize) % TT_SIZE)?;
        if e.hash == h && e.depth > 0 {
            Some(e)
        } else {
            None
        }
    }
    /// 写入（深度替换：同键更浅的值不冲掉已有更深的有效值）。
    fn put(&mut self, h: u64, depth: i32, flag: i32, score: i32, best: Move) {
        let i = (h as usize) % TT_SIZE;
        if self.0[i].hash == h && self.0[i].depth > depth {
            return;
        }
        self.0[i] = TtEntry {
            hash: h,
            depth,
            flag,
            score,
            best: move_to_code(best),
        };
    }
}

/// 局面哈希（FNV-1a 混非空格 rank/side/revealed + 回合 + 阶段）。
/// 军棋铁路滑行使同局面可达序多 → 置换表复用率高的前提就是键对局面唯一敏感。
///
/// ★ ROUND_48 修复（用户"AI 能力还是不行"实锤）：旧哈希**只混 cells + turn**，漏掉
///   `mode / cfg / stage / winner / ai_side / mines_cleared / moves_since_eat /
///   total_moves / enter_base` —— 这些字段都影响搜索语义（合法着法集合、评估值、
///   终局判定），却**不参与哈希** → **不同局面系统性同哈希** → 置换表返回**别的局面**
///   的分值 → 搜索被污染。
///   实锤（根节点分值打点，同一局面 depth4）：
///     TT 开：`26->21 空移 sc=910` **压过** `22->27 吃子 sc=872`（AI 选空移）
///     TT 关：`22->27 吃子 sc=872` **压过** `26->21 空移 sc=674`（AI 选吃子 ✓）
///   即"深搜比浅搜更差"的直接成因 = 哈希缺字段（节点越多、命中越多、污染越重）。
fn hash_state(st: &State) -> u64 {
    const PRIME: u64 = 0x0000_0100_0000_01b3;
    let mut h: u64 = 0xcbf2_9ce4_8422_2325; // FNV-1a 64 offset basis
    for (i, c) in st.cells.iter().enumerate() {
        if c.is_empty() {
            continue;
        }
        // 混入 (格序, rank, side, revealed)——用 splitmix64 常量做乘法雪崩
        let mix = (i as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15)
            ^ (c.rank.0 as u64).wrapping_mul(0x85eb_ca6b_08c4_0dbf)
            ^ (c.side as u64).wrapping_mul(0xc2b2_a392_6535_fbd5)
            ^ (u64::from(c.revealed)).wrapping_mul(0x1656_67b1_9e37_79f9);
        h = (h ^ mix).wrapping_mul(PRIME); // FNV-1a 64 prime
    }
    h ^= (st.turn as u64).wrapping_mul(0xd6e8_feb8_6655_bd81);
    // ★ ROUND_48：补齐全部影响搜索语义的字段（缺一即产生"同哈希不同局面"）。
    h = (h ^ (st.mode as u64)).wrapping_mul(PRIME);
    h = (h ^ (st.stage as u64)).wrapping_mul(PRIME);
    h = (h ^ (st.winner as u64)).wrapping_mul(PRIME);
    h = (h ^ (st.ai_side as u64)).wrapping_mul(PRIME);
    for &v in st.cfg.iter() {
        h = (h ^ (v as u64)).wrapping_mul(PRIME);
    }
    h = (h ^ (st.mines_cleared[0] as u64)).wrapping_mul(PRIME);
    h = (h ^ (st.mines_cleared[1] as u64)).wrapping_mul(PRIME);
    h = (h ^ (st.moves_since_eat as u64)).wrapping_mul(PRIME);
    h = (h ^ (st.total_moves as u64)).wrapping_mul(PRIME);
    // enter_base（大本营冻结标记）压成 60 位位图（只有大本营格可能为 true，
    //   但按位图全量混入 → 构造上不依赖"只有大本营格为 true"这一前提）
    let mut eb: u64 = 0;
    for (i, &f) in st.enter_base.iter().enumerate() {
        if f {
            eb |= 1u64 << i;
        }
    }
    h = (h ^ eb).wrapping_mul(PRIME);
    h
}

/**
 * 迭代加深根搜索：对 st.turn（AI 方）选最优着法。
 * level>=2 走深搜；返回 None 仅当无任何合法着法（调用方判困毙兜底）。
 */
pub fn search_pick(st: &State, level: u8) -> Option<Move> {
    search_pick_inner(st, level)
}

/// ★ 深搜统计（本次 search_pick 的节点数/时间阀是否触发/实际完成的最大深度）。
struct AiDiag {
    nodes: std::sync::atomic::AtomicUsize,
    q_nodes: std::sync::atomic::AtomicUsize,
    valve: std::sync::atomic::AtomicBool,
    depth: std::sync::atomic::AtomicU32,
}

static AI_DIAG: AiDiag = AiDiag {
    nodes: std::sync::atomic::AtomicUsize::new(0),
    q_nodes: std::sync::atomic::AtomicUsize::new(0),
    valve: std::sync::atomic::AtomicBool::new(false),
    depth: std::sync::atomic::AtomicU32::new(0),
};

/// 诊断读取（设备侧 `jq.ai_diag` / `jq.aidiag_res` 用）。
pub fn diag_nodes() -> usize {
    AI_DIAG.nodes.load(std::sync::atomic::Ordering::Relaxed)
}
pub fn diag_q_nodes() -> usize {
    AI_DIAG.q_nodes.load(std::sync::atomic::Ordering::Relaxed)
}
pub fn diag_valve() -> bool {
    AI_DIAG.valve.load(std::sync::atomic::Ordering::Relaxed)
}
pub fn diag_depth() -> u32 {
    AI_DIAG.depth.load(std::sync::atomic::Ordering::Relaxed)
}

fn search_pick_inner(st: &State, level: u8) -> Option<Move> {
    let t0 = std::time::Instant::now();
    AI_DIAG.nodes.store(0, std::sync::atomic::Ordering::Relaxed);
    AI_DIAG.q_nodes.store(0, std::sync::atomic::Ordering::Relaxed);
    AI_DIAG.valve.store(false, std::sync::atomic::Ordering::Relaxed);
    AI_DIAG.depth.store(0, std::sync::atomic::Ordering::Relaxed);
    let res = inner_search(st, level, None);
    crate::log::setprop(
        "jq.ai_diag",
        &format!(
            "n={} q={} ms={} valve={} depth={} pc={}",
            AI_DIAG.nodes.load(std::sync::atomic::Ordering::Relaxed),
            AI_DIAG.q_nodes.load(std::sync::atomic::Ordering::Relaxed),
            t0.elapsed().as_millis(),
            u8::from(AI_DIAG.valve.load(std::sync::atomic::Ordering::Relaxed)),
            AI_DIAG.depth.load(std::sync::atomic::Ordering::Relaxed),
            st.cells.iter().filter(|c| !c.is_empty()).count()
        ),
    );
    res
}

/// ★ ROUND_52d 续（flaky 根治）：确定性深搜（60s 时间上限，时间阀不触发）——测试用，
///   验证 level4 纯节点预算决定深度（不依赖生产 400ms 时间阀，加载机器上不 flaky）。
#[cfg(test)]
fn search_pick_capped(st: &State, level: u8) -> Option<Move> {
    inner_search(st, level, Some(60_000))
}

/// ★ 稠密合成中局（双方各 12 子，branching 最高档）——设备侧 AI 诊断探针专用。
///   固定局面（不随机）：诊断要可复现，随机会让"中位耗时"随抽样漂移。
pub fn dense_probe_position() -> State {
    let mut s = State::new();
    s.mode = MODE_LAY;
    s.cfg = [1, 1, 1, 1, 1];
    let blue: [(usize, u8); 12] = [
        (7, 3), (10, 4), (16, 5), (24, 6), (25, 2), (27, 7), (34, 8),
        (36, 4), (43, 9), (45, 5), (53, 6), (57, 7),
    ];
    let red: [(usize, u8); 12] = [
        (39, 5), (40, 6), (41, 7), (42, 4), (44, 8), (46, 3), (48, 9),
        (50, 5), (51, 6), (54, 7), (55, 4), (59, 8),
    ];
    for &(i, r) in blue.iter() {
        s.cells[i] = Cell { rank: Rank(r), side: SIDE_BLUE, revealed: true };
    }
    for &(i, r) in red.iter() {
        s.cells[i] = Cell { rank: Rank(r), side: SIDE_RED, revealed: true };
    }
    s.turn = SIDE_RED;
    s
}

fn inner_search(st: &State, level: u8, cap_ms: Option<u64>) -> Option<Move> {
    // ★ ROUND_36（SDD：R-12 原版 4 档难度）——level 语义对齐 datah_041：
    //   1=新手区 / 2=中级区 / 3=高级区 / 4=好友区（原版最难档）。
    //   旧版 level>=3 ? 4 : 2 把高级区与好友区压成同档（原版最难档无独立强度）。
    //   现按档位分级：level2=depth2 / level3=depth4 / level4=depth5（★ ROUND_56 用户裁决
    //   "depth5 启用"：LMR/PVS 剪枝让 depth5 预算减半——131072 内完成（原需 262144），
    //   时间阀 400ms 兜底（ID 回退 depth4，安全不更差）。ROUND_36 旧"不加深"顾虑已由
    //   LMR 铺路改变：同预算 depth5 可行，超阀回退 depth4（强度不降）。真机 400ms 阀
    //   内若 depth5 未完成→poisoned→回退 depth4 结果（ID 保存，安全）。
    let max_depth = match level {
        0 | 1 => 2,   // 理论不进深搜（level1 走贪心），保留防御
        2 => 2,
        3 => 4,
        _ => 5,       // level4 好友区：depth5（LMR 铺路，时间阀兜底回退 depth4）
    };
    let mut budget = if level >= 4 {
        NodeBudget::with_limit_cap(MAX_NODES * 4, cap_ms)
    } else {
        NodeBudget::with_limit_cap(MAX_NODES, cap_ms)
    };
    let mut tt = Tt::new();
    let mut poisoned = false;
    let mut best_move: Option<Move> = None;
    // 迭代加深：浅层先出可下着法（预算紧时也保证有合法着），深层细化。
    for depth in 1..=max_depth {
        let mut moves = gen_moves(st, false); // 根走子着法（★ ROUND_46：不盲赌未翻目标）
        let flips = gen_flips(st); // ★ ROUND_47：翻牌独立（机会节点，不进树）
        if moves.is_empty() && flips.is_empty() {
            record_diag(&budget);
            return best_move;
        }
        // ★ 迭代加深核心收益：上一轮最佳着法优先搜（先剪枝，后续着法易被 alpha-beta 剪掉）。
        //   稳定排序 → 并列项保持生成序；随后按 order_key 次级排序（同样稳定）。
        if let Some(bm) = best_move {
            moves.sort_by(|m, n| {
                let mp = if *m == bm { 0 } else { 1 };
                let np = if *n == bm { 0 } else { 1 };
                mp.cmp(&np)
            });
        }
        moves.sort_by_key(|m| order_key(st, m));
        let mut cur_best: Option<Move> = None;
        let mut completed = true;
        let mut alpha = NEG_INF;
        // ★ ROUND_62（换机制：多目标帕累托）：根层收集各着法的多目标分（挖雷/工兵/攻旗/材料），
        //   用帕累托选择代替单目标 max(material)。单目标化着法（挖雷强但保子弱）会被
        //   帕累托前沿过滤（存在另一着在保子+攻旗更强且挖雷不弱 → 支配它）。
        for mv in &moves {
            // ★ 迭代加深纪律：本轮一旦被节点预算截断（poisoned），此后所有根着法
            //   的分值是"静态评估垃圾"——它仍可能 > alpha 从而覆盖 cur_best，
            //   把上一轮完整搜出的好着冲成坏着。故 poisoned 即停，且【不采纳】本轮结果，
            //   退回上一轮完整深度的最佳着（fail-soft 用可靠结果，而非截断噪声）。
            if poisoned {
                completed = false;
                break;
            }
            // 不确定着法（吃未翻暗子）：诚实给保守分，不深搜（不透视暗子 rank）
            let uncertain = !mv.is_flip && !st.cells[mv.to].is_empty() && !st.cells[mv.to].revealed;
            let score = if uncertain {
                // 暗棋档保守分 2 + 距离微偏（与贪心一致：不因未知暗子改变走位）
                2
            } else {
                let mut child = st.clone();
                if !apply(&mut child, *mv) {
                    continue;
                }
                let mut base = -negamax(&child, depth - 1, -POS_INF, -alpha, &mut budget, &mut poisoned, &mut tt);
                // ★ ROUND_48 修复（用户"小棋子主动撞大棋子送死"实锤）：根节点窄窗
                //   (-POS_INF, -alpha) 搜出的失败高值是【界限】非精确值 —— 旧代码直接把它
                //   当精确值选步，导致 AI 高估"排长撞营长"（窄窗返回 +1108 界限，真值 +638），
                //   确定性选白送步（28->27）而非吃营长（22->27 = +1098）。
                //   修：失败高（base > alpha）→ 全窗口 (-POS_INF, POS_INF) 重搜取**精确值**
                //   （标准 PVS 做法）。实锤：全窗口重搜后 28->27 = +638 < 22->27 = +1098，
                //   AI 不再白送。
                if base > alpha && !poisoned {
                    let exact = -negamax(&child, depth - 1, -POS_INF, POS_INF, &mut budget, &mut poisoned, &mut tt);
                    if !poisoned {
                        base = exact;
                    }
                }
                // ★ ROUND_34：根节点"破和"加权（原文：70 步无吃子判和 / 1000 步判和）。
                //   和棋线逼近时吃子能重置计数器 → 给吃子着法加权（幅度受限，见 root_draw_bonus）。
                // ★ ROUND_45h（用户"有行营不先占"实锤）：根着占营奖——**决胜着（MATE）不加**
                //   （取最快赢，不因占营改道），非决胜着才加（占用安全岛防御优先于无目标推进）。
                let camp_b = if base.abs() >= MATE / 2 { 0 } else { root_camp_bonus(st, mv) };
                base + root_draw_bonus(st, mv) + camp_b
            };
            if score > alpha {
                alpha = score;
                cur_best = Some(*mv);
            }
        }
        // 翻牌候选（盲翻，多目标用当前局面）
        if !flips.is_empty() {
            let mut child = st.clone();
            if apply_flip_blind(&mut child, flips[0].from) {
                let fb = -negamax(&child, depth - 1, -POS_INF, POS_INF, &mut budget, &mut poisoned, &mut tt);
                for mv in &flips {
                    if poisoned { completed = false; break; }
                    // 分值 = 盲翻后的对手最优应手取负 + 翻牌启发式分（位置/火力覆盖）
                    let score = fb + flip_info_bonus(st, mv.from);
                    if score > alpha {
                        alpha = score;
                        cur_best = Some(*mv);
                    }
                }
            }
        }
        if completed {
            if let Some(m) = cur_best {
                best_move = Some(m);
            }
            AI_DIAG.depth.store(depth as u32, std::sync::atomic::Ordering::Relaxed);
        }
        if poisoned {
            break;
        }
    }
    record_diag(&budget);
    best_move
}

/// 把本次搜索的节点数/静态搜索占比/时间阀状态写入诊断量。
fn record_diag(budget: &NodeBudget) {
    AI_DIAG.nodes.store(budget.nodes, std::sync::atomic::Ordering::Relaxed);
    AI_DIAG.q_nodes.store(budget.q_nodes, std::sync::atomic::Ordering::Relaxed);
    AI_DIAG.valve.store(budget.valve_fired, std::sync::atomic::Ordering::Relaxed);
}

/// negamax（alpha-beta + 置换表 + TT-move 优先），返回 st.turn 视角分值。
/// `poisoned`：节点预算耗尽后粘滞置位——此后所有分值是不可靠的静态评估，
///   故不再写置换表（防假值回流污染后续命中）。
fn negamax(
    st: &State,
    depth: i32,
    alpha: i32,
    beta: i32,
    budget: &mut NodeBudget,
    poisoned: &mut bool,
    tt: &mut Tt,
) -> i32 {
    if *poisoned {
        return evaluate(st);
    }
    if budget.charge(false) {
        *poisoned = true;
        return evaluate(st);
    }
    if st.stage == crate::state::Stage::Over {
        return terminal(st);
    }
    if depth <= 0 {
        return quiescence(st, alpha, beta, budget, poisoned, Q_DEPTH);
    }
    let h = hash_state(st);
    let orig_alpha = alpha;
    let orig_beta = beta;
    let mut a = alpha;
    let mut b = beta;
    let mut tt_move: Option<Move> = None;
    {
        // ★ 置换表查找：已算过的情形直接复用（等价于免费多搜一层）。
        if let Some(e) = tt.get(h) {
            let e = *e;
            if e.depth >= depth {
                match e.flag {
                    FLAG_EXACT => return e.score,
                    FLAG_LOWER if e.score >= beta => return e.score,
                    FLAG_UPPER if e.score <= alpha => return e.score,
                    _ => {
                        // 界限未直接剪：用 TT 分值收紧窗口（提升后续剪枝）
                        if e.flag == FLAG_LOWER && e.score > a {
                            a = e.score;
                        } else if e.flag == FLAG_UPPER && e.score < b {
                            b = e.score;
                        }
                    }
                }
            }
            tt_move = code_to_move(e.best);
        }
    }
    let mut moves = gen_moves(st, false); // 深层确定性着法（诚实）
    if moves.is_empty() {
        return evaluate(st);
    }
    // ★ 排序：TT-move 优先（置换表记住的最佳着法），再按 MVV-LVA 排序键。
    if let Some(t) = tt_move {
        moves.sort_by(|m, n| {
            let mp = if *m == t { 0 } else { 1 };
            let np = if *n == t { 0 } else { 1 };
            mp.cmp(&np)
        });
    }
    moves.sort_by_key(|m| order_key(st, m));
    let mut best = NEG_INF;
    let mut best_mv = Move { from: 0, to: 0, is_flip: false };
    let mut searched = 0usize;
    for mv in moves {
        let mut child = st.clone();
        if !apply(&mut child, mv) {
            continue;
        }
        searched += 1;
        // ★ ROUND_56（用户"AI算法垃圾，现代社会应更强"）：现代剪枝 PVS + LMR——
        //   有效加深（降 branching，同时间/预算搜更深）。这是把 depth4 硬限制推高的关键。
        //   安全：LMR 减层后若 score>alpha 必重搜全层（不漏）；PVS null-window 后若
        //   a<score<b 重搜全窗口（不漏）。军棋 MVV-LVA 排序下 late quiet moves 大概率差，
        //   减层省预算（净收益：减层省 >> 重搜用）。
        let is_capture = !mv.is_flip && !child.cells[mv.to].is_empty() && child.cells[mv.to].revealed;
        let reduction = if searched > 3 && depth >= 3 && !is_capture { 1 } else { 0 };
        let d = depth - 1 - reduction;
        let mut score;
        if searched == 1 {
            // 首着：全窗口（PVS 主变）
            score = -negamax(&child, d, -b, -a, budget, poisoned, tt);
        } else {
            // 后续着：null-window 试探（PVS）
            score = -negamax(&child, d, -a - 1, -a, budget, poisoned, tt);
            if score > a && score < b {
                score = -negamax(&child, d, -b, -a, budget, poisoned, tt); // 重搜全窗口
            }
        }
        if reduction > 0 && score > a {
            // LMR 减层后 > alpha：重搜全层验证（不漏好着）
            score = -negamax(&child, depth - 1, -b, -a, budget, poisoned, tt);
        }
        if *poisoned {
            break; // 预算耗尽：用已完成部分结果（fail-soft），不再叠加不可靠分值
        }
        if score > best {
            best = score;
            best_mv = mv;
        }
        if best > a {
            a = best;
        }
        if a >= b {
            break; // 剪枝
        }
    }
    // 写回置换表（仅未污染时；用原始窗口判标志）
    if !*poisoned && searched > 0 {
        let flag = if best <= orig_alpha {
            FLAG_UPPER
        } else if best >= orig_beta {
            FLAG_LOWER
        } else {
            FLAG_EXACT
        };
        tt.put(h, depth, flag, best, best_mv);
    }
    // ★ 首个子节点即触发预算耗尽（best 仍是 NEG_INF 哨兵）→ 回落静态评估，
    //   避免把 -2_000_000 当真实分值上抛（父层虽也会因 poisoned 停手，但哨兵外泄易污染）。
    if best == NEG_INF {
        evaluate(st)
    } else {
        best
    }
}

/// 静态搜索（capture-only quiescence）：depth 用尽后只续吃子链，消除"地平线效应"——
/// 避免"我吃子 → 对方吃回"在叶节点被截断（这正是单步贪心漏掉的换子损失）。
/// ★ 2026-11-26：加节点预算 + 吃子深度上限（capture 链无限递归会拖垮真机）。
fn quiescence(
    st: &State,
    mut alpha: i32,
    beta: i32,
    budget: &mut NodeBudget,
    poisoned: &mut bool,
    qdepth: i32,
) -> i32 {
    // ★ ROUND_52d 审计发现 1（预先存在，非本次引入）：静态搜索叶若已终局（扛旗/困毙在
    //   扩展叶被走到），旧版按材料评估（evaluate）而非 MATE → 地平线边缘扛旗不判胜。
    //   与 negamax（ai.rs:1046）同口径：终局恒 terminal，**先于** qdepth/poisoned 检查。
    //   注：turn 已在 `try_move` 扛旗分支切到负方 → terminal 返回 -MATE（负方视角），
    //   父层取负得 +MATE（扛旗方胜），与困毙路径一致。
    if st.stage == crate::state::Stage::Over {
        return terminal(st);
    }
    if qdepth <= 0 {
        return evaluate(st);
    }
    if *poisoned {
        return evaluate(st);
    }
    if budget.charge(true) {
        *poisoned = true;
        return evaluate(st);
    }
    let stand = evaluate(st);
    // ★ ROUND_48 修复（用户"小棋子主动撞大棋子送死"实锤）：旧 fail-hard `return beta`
    //   在**窄窗**下把"静态值已超窗"的局面返回成 `beta`（界限），父节点取负后当成
    //   **精确值** → 根节点高估"排长撞营长"（窄窗 +1108，真值 +638）→ 确定性选白送步。
    //   实锤：叶层评估 28->27(排长撞营长)=+638 < 22->27(旅长吃营长)=+1098，但搜索选了
    //   前者（fail-hard 界限 1108 冒充精确值）。修：fail-soft（返回 stand 本身，tighter
    //   bound）→ 父节点取负得真值，白送步不再虚高。
    if stand >= beta {
        return stand;
    }
    if stand > alpha {
        alpha = stand;
    }
    let moves = gen_moves(st, true); // ★ 只生吃子着法（静态搜索专用）
    let mut best = stand;
    for mv in moves {
        if mv.is_flip {
            continue; // 静态搜索只追吃子（翻棋是信息，非强制吃子链）
        }
        if st.cells[mv.to].is_empty() {
            continue; // 防御：captures_only 已保证目标非空（恒假，防参数回归）
        }
        let mut child = st.clone();
        if !apply(&mut child, mv) {
            continue;
        }
        let score = -quiescence(&child, -beta, -alpha, budget, poisoned, qdepth - 1);
        if *poisoned {
            break;
        }
        if score > best {
            best = score;
        }
        if best > alpha {
            alpha = best;
        }
        if alpha >= beta {
            break;
        }
    }
    best
}

/// 终局分值：从 st.turn 视角（负 = 当前方已输）。
fn terminal(st: &State) -> i32 {
    match st.winner {
        crate::state::Winner::Draw => 0,
        w if w == winner_of(st.turn) => MATE,
        _ => -MATE,
    }
}

fn winner_of(s: crate::state::Side) -> crate::state::Winner {
    if s == crate::state::SIDE_BLUE {
        crate::state::Winner::Blue
    } else {
        crate::state::Winner::Red
    }
}

/// 着法排序键（升序 = 高分先搜，alpha-beta 剪枝效率关键）。
fn order_key(st: &State, mv: &Move) -> i32 {
    if mv.is_flip {
        return -5; // 翻棋中等优先（暗棋开局先翻子）
    }
    let c = &st.cells[mv.from];
    let d = &st.cells[mv.to];
    let v = ai_score(c.rank.0 as i32, d.rank.0 as i32, d.revealed).unwrap_or_default();
    // ★ ROUND_36：距离偏好（用户 2026-11-24"直线只能一步吃子"的修复）。
    //   旧实现只在贪心 level1 的 `eff` 里加距离偏好，深搜 level2/3/4 走 order_key 时
    //   两同分着法稳定排序 → 总取生成序先到的近格 → 用户看到"AI 一步一挪"。
    //   现让 order_key 与贪心同口径：真实吃子同分时按"走得更远"优先。
    //   ★ 幅度 must be tiny（远小于任何真实分值差），只作 tie-break，不驱动送子。
    let is_capture = !d.is_empty() && d.revealed;
    let dist = (crate::board::cell_row(mv.to) as i32 - crate::board::cell_row(mv.from) as i32).abs()
        + (crate::board::cell_col(mv.to) as i32 - crate::board::cell_col(mv.from) as i32).abs();
    let tie = if is_capture { dist.min(3) } else { 0 }; // 上限 3 << 最小吃子分 60
    -(v + tie)
}

/// ★ ROUND_52d：纪律否决（gen_moves / 贪心 fallback 同口径，单一真值）。
///   返回 `true` = 该着法违反纪律，应排除候选。
///   - **弱撞强**（攻击方非炸弹，目标已翻明且更强 rank 更小）：确定性自杀 → 否决
///     （ROUND_52：明棋弱撞强 = 必死，旧只罚分，深搜被累积正项抵消）。
///   - **炸弹撞弱子**（炸弹，目标已翻明 rank≥4 非雷非旗）：浪费炸弹 → 否决
///     （ROUND_52c：炸弹只该杀强子/撞雷，旧软罚 -40 被抵消）。
///   - **未翻目标（暗子）不否决**——AI 不能透视 rank，信息价值保留。
fn discipline_veto(st: &State, me: crate::state::Side, from: usize, to: usize) -> bool {
    let d = &st.cells[to];
    if d.is_empty() || d.side == me || !d.revealed {
        return false;
    }
    let r = i32::from(rank_of(&st.cells[from]));
    let dr = i32::from(rank_of(d));
    if r != RANK_BOMB.0 as i32 {
        // 弱撞强（非炸弹）：确定性自杀
        if dr > 0 && r > dr {
            return true;
        }
    } else {
        // 炸弹撞弱子（rank≥4 非雷非旗）：不值得
        if dr > 3 && dr != RANK_MINE.0 as i32 && dr != RANK_FLAG.0 as i32 {
            return true;
        }
    }
    false
}

/// 合法着法生成（st.turn 的走子 + 翻棋）。
/// captures_only=true（静态搜索）：只生吃子着法（目标非空且非己方）——
///   静态搜索只追吃子链，免掉全量生成后过滤（每节点省 ~90% can_move 调用）。
/// ★ ROUND_46：移除旧 `include_uncertain` 参数——AI **永不盲赌**未翻目标（赌局着
///   try_move 同色会回滚 Err、无回退 → AI 反复挑同一赌局着但不动手=卡死）。
/// ★ ROUND_52d：纪律否决统一走 `discipline_veto`（单一真值，与贪心 fallback 同口径）。
fn gen_moves(st: &State, captures_only: bool) -> Vec<Move> {
    let me = st.turn;
    let mut out = Vec::with_capacity(48);
    for i in 0..N_CELLS {
        let c = &st.cells[i];
        if c.rank == RANK_EMPTY || c.side != me || !c.revealed {
            continue;
        }
        let r = i32::from(rank_of(c));
        if r == RANK_FLAG.0 as i32 || r == RANK_MINE.0 as i32 {
            continue;
        }
        let fr = crate::board::cell_row(i) as i32;
        let fc = crate::board::cell_col(i) as i32;
        for t in 0..N_CELLS {
            if t == i {
                continue;
            }
            // ★ ROUND_32 性能（等价改写，不改变合法集）：`move_legal` 的 true 路径只有两条——
            //   ① 公路一步（is_road_step）；② 铁路滑行（非工兵=同行或同列；工兵=起点终点均在铁路）。
            //   先用这两条【必要条件】预筛，跳掉 ~90% 格子的重型 can_move（原每节点 60×60=3600 次）。
            let tr = crate::board::cell_row(t) as i32;
            let tc = crate::board::cell_col(t) as i32;
            let reachable = if r == RANK_WORKER.0 as i32 {
                crate::board::is_road_step(fr, fc, tr, tc)
                    || (crate::board::is_rail(fr, fc) && crate::board::is_rail(tr, tc))
            } else {
                crate::board::is_road_step(fr, fc, tr, tc) || tr == fr || tc == fc
            };
            if !reachable {
                continue;
            }
            let d = &st.cells[t];
            if captures_only && (d.is_empty() || d.side == me) {
                continue; // 静态搜索只追吃子
            }
            if !rules::can_move(st, i, t) {
                continue;
            }
            // ★ ROUND_46：AI **永不盲赌**未翻目标——赌局着（大本营源→未翻，try_move 同色会
            //   回滚 Err）无回退 → AI 反复挑同一赌局着但不动手（卡死）。AI 不能透视未翻色，
            //   应走标准暗棋（先翻后走）；玩家赌局仍由 jni ⓪ 分支承载。
            //   （替代旧 `include_uncertain` 门：该门曾让根层放行"吃未翻暗子"候选，
            //   ROUND_41 起 move_legal 恒拒使其空转；ROUND_46 大本营源放行后它会复活
            //   并引发上述卡死，故改为无条件过滤。）
            if !d.is_empty() && !d.revealed {
                continue;
            }
            // ★ ROUND_52（用户"小棋子主动撞大棋子"实锤）：明棋下撞向**已翻明的更强敌子**
            //   = 确定性自杀（对方 rank 更小 = 更强，军棋规则我方必死）→ 不生成该候选。
            //   旧实现只罚分不排候选：`ai_score` 送死 -300 在**简单局面**够狠，但深搜里
            //   被"吃子净得 + 接敌 HUNT_K + 推进 + 占营"等累积正项抵消（horizon 内看不到
            //   反吃），实测 20 局 **48/435=11.0% 的吃子是弱撞强**（rank7=11/rank8=14/
            //   rank9=12，样例含工兵撞司令、连长撞司令）。
            //   暗棋不受影响（未翻目标已在上方过滤，信息价值保留）。同级互杀（r==dr）不在此列，
            //   属等价交换，由 R3 炸弹纪律层管。军旗(12)/雷(11) 目标我方 r 不可能 > 它们，无副作用。
            //   ★ 炸弹**豁免**：炸弹(rank10) 撞司令(rank1) 满足 `r>dr` 但**不是**自杀——
            //     同归于尽，且是炸弹的唯一使命（"炸弹是唯一能杀司令的"）。不排除炸弹，
            //     否则 AI 永不炸司令（实测 bomb_kills_commander/bomb_kills_division_rank 回归）。
            // ★ ROUND_52d：纪律否决统一（单一真值 `discipline_veto`，防 gen_moves/贪心
            //   fallback 口径漂移）。含 ROUND_52 弱撞强自杀 + ROUND_52c 炸弹撞弱子，
            //   与下方"★ ROUND_52/ROUND_52c"两段过滤语义一致。
            if discipline_veto(st, me, i, t) {
                continue;
            }
            out.push(Move { from: i, to: t, is_flip: false });
        }
    }
    out
}

/// ★ ROUND_47：翻棋着法**独立生成**（不进 negamax 树）——翻棋是**机会节点**（结果不可知），
///   放进确定性搜索树 = peek 未翻子真值 → 污染翻牌决策（根因）。
///   根层用 `flip_info_bonus`（位置/火力覆盖，不看隐藏内容）单独评分。
fn gen_flips(st: &State) -> Vec<Move> {
    let mut out = Vec::new();
    for i in 0..N_CELLS {
        // ★ ROUND_47 修 D2：旧 `gen_moves` 翻棋段沿用**旧半区布局**的 `side != me → 跳过`
        //   过滤（那时 side=UNKNOWN/半区固定色，"己方暗子"=本半区）→ **AI 只能翻自己
        //   半边的格，敌方格永不是候选**。ROUND_45e 起布局全盘随机（side 预分配），
        //   该过滤使 AI ①永远翻不出敌方弱子（诊断实锤：敌方弱子 0%）②永远找不到敌方
        //   雷/旗 → **暗棋胜棋通道（挖满 3 雷 + 扛旗）AI 根本走不通**。
        //   规则侧 `can_flip` 与 UI ① 分支都允许翻**任意**暗子（ruleflip「轮流翻棋」）
        //   → AI 候选必须与之一致：**走 can_flip 单一真值**（无独立 side 过滤）。
        if rules::can_flip(st, i) {
            out.push(Move { from: i, to: i, is_flip: true });
        }
    }
    out
}

/// ★ ROUND_47：搜索内模拟翻棋用【盲翻】——翻完后把该格**恢复为未翻**，
///   使 `evaluate` 跳过它 → 评估看不到真 rank/归属 → **消除"揭示=材料增减"污染**
///   （根因：把机会节点当确定节点 = peek 未翻子真值）。
///
///   副作用（保守近似，规格登记）：该子在本节点内仍视为"未揭示"→ 对手不能立刻吃它。
///   故搜索对"翻出后可被吃"的时序**偏乐观**，属已知简化（真机 depth4 影响可控）。
fn apply_flip_blind(st: &mut State, idx: usize) -> bool {
    if !rules::can_flip(st, idx) {
        return false;
    }
    let old_side = st.cells[idx].side;
    let old_rev = st.cells[idx].revealed;
    let hidden = if old_side == SIDE_UNKNOWN {
        crate::state::State::hidden_side_of(idx)
    } else {
        old_side
    };
    // 走一遍真翻棋的**局面后果**（定色 + 切回合）
    {
        let c = &mut st.cells[idx];
        c.side = hidden;
        c.revealed = true;
    }
    if st.ai_side == SIDE_UNKNOWN {
        st.ai_side = hidden.opposite();
        st.turn = st.ai_side;
    } else {
        st.turn = st.turn.opposite();
    }
    // ★ 盲化：把该格恢复为暗态 → `evaluate` 跳过它（看不到真 rank/归属）→ 无材料泄漏。
    st.cells[idx].side = old_side;
    st.cells[idx].revealed = old_rev;
    // 终局收口**不做**：盲态下局面与翻前等价（仅回合切换），终局状态不变；
    //   若真翻会让对手困毙（罕见），搜索看不到该胜着 → 保守近似（规格登记）。
    true
}

/// 应用着法（翻/走），返回是否成功（try_move 失败 → 不切 turn，调用方跳过）。
/// ★ ROUND_47：翻棋走【盲翻】（apply_flip_blind）→ 搜索不窥视未翻子真值。
fn apply(st: &mut State, mv: Move) -> bool {
    if mv.is_flip {
        apply_flip_blind(st, mv.from)
    } else {
        rules::try_move(st, mv.from, mv.to).is_ok()
    }
}

/// 合法着法枚举（公开，含不确定吃未翻暗子）——供数据层守恒/渗透等非 AI 强度判据用，
/// 避免这些判据依赖 AI 强度（深搜）导致测试过慢或与 AI 耦合。
pub fn legal_moves(st: &State) -> Vec<Move> {
    // ★ ROUND_47：必须**含翻牌**——本 API 语义是"当前局面的全部合法动作"（走子 + 翻棋）。
    //   拆走翻牌（机会节点不进搜索树）后若此处仍只返 `gen_moves`，暗棋开局（无已翻子）
    //   → 返回空 → ①设备钩子 undotest/replaytest 恒 fail ②守恒看门狗（`inv_violation`）暗棋局
    //   变成**空跑假绿**（无着法可走 → 循环立刻 break → 守恒"通过"）。二者都是假绿。
    let mut out = gen_moves(st, false);
    out.extend(gen_flips(st));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{Cell, Rank, MODE_FLIP, MODE_LAY, SIDE_BLUE, SIDE_RED};

    // ★ ROUND_32 合法集等价性回归：几何预筛 + captures_only 是【等价改写】，
    //   绝不能悄悄缩小合法着法集（那是规则层回归，不止 AI 问题）。
    //   判据：gen_moves 输出 == 无预筛的暴力 can_move 全枚举 + can_flip 枚举。
    #[test]
    fn gen_moves_prefilter_is_equivalent_to_brute_force() {
        for st in sample_positions() {
            // 暴力真值（不经过任何预筛：逐格逐目标问 can_move）
            let me = st.turn;
            let mut brute: Vec<Move> = Vec::new();
            for i in 0..N_CELLS {
                let c = &st.cells[i];
                if c.rank == RANK_EMPTY || c.side != me || !c.revealed {
                    continue;
                }
                let r = i32::from(rank_of(c));
                if r == RANK_FLAG.0 as i32 || r == RANK_MINE.0 as i32 {
                    continue;
                }
                for t in 0..N_CELLS {
                    if t == i {
                        continue;
                    }
                    // ★ ROUND_46：暴力真值同口径排除未翻目标（AI 不盲赌策略，见 gen_moves）。
                    //   预筛等价性只验【预筛不缩合法集】，未翻过滤属 AI 策略非预筛。
                    if !st.cells[t].is_empty() && !st.cells[t].revealed {
                        continue;
                    }
                    // ★ ROUND_52：暴力真值同口径排除**明棋弱撞强**（AI 策略层过滤，非预筛）。
                    //   与 ROUND_46 同模式：预筛等价性只验【预筛不缩合法集】，策略过滤两边同口径。
                    //   策略过滤自身的判据见 `gen_moves_excludes_revealed_suicidal_charge`。
                    {
                        let d = &st.cells[t];
                        let dr = i32::from(rank_of(d));
                        let sr = i32::from(rank_of(&st.cells[i]));
                        if dr > 0 && sr > dr && sr != RANK_BOMB.0 as i32
                            && d.side != st.turn && d.revealed {
                            continue;
                        }
                    }
                    // ★ ROUND_52c：暴力真值同口径排除**炸弹撞弱子**（同送死过滤模式）。
                    {
                        let d = &st.cells[t];
                        let dr = i32::from(rank_of(d));
                        let sr = i32::from(rank_of(&st.cells[i]));
                        if sr == RANK_BOMB.0 as i32
                            && dr > 3 && dr != RANK_MINE.0 as i32 && dr != RANK_FLAG.0 as i32
                            && d.side != st.turn && d.revealed {
                            continue;
                        }
                    }
                    if crate::rules::can_move(&st, i, t) {
                        brute.push(Move { from: i, to: t, is_flip: false });
                    }
                }
            }
            for i in 0..N_CELLS {
                let c = &st.cells[i];
                if c.rank == RANK_EMPTY || c.revealed {
                    continue;
                }
                if crate::rules::can_flip(&st, i) {
                    brute.push(Move { from: i, to: i, is_flip: true });
                }
            }
            // ★ ROUND_47：翻牌候选已从 `gen_moves` 拆到 `gen_flips`（机会节点，不进树）
            //   → 本测只对账**走子**部分；翻牌部分见 `gen_flips_equals_brute_force_can_flip`。
            brute.retain(|m| !m.is_flip);
            let got = gen_moves(&st, false);
            let mut a = got.clone();
            let mut b = brute;
            a.sort_by_key(|m| (m.from, m.to, m.is_flip));
            b.sort_by_key(|m| (m.from, m.to, m.is_flip));
            assert_eq!(
                a, b,
                "gen_moves 与暴力 can_move 枚举不一致（预筛缩小了合法集？）：\nst={:?}\npre={:?}\nbrute={:?}",
                st,
                a,
                b
            );
        }
    }

    /// ★ ROUND_47：翻牌候选集合 == 暴力 `can_flip` 全枚举（**无 side 过滤**）。
    ///   旧 `gen_moves` 翻牌段沿用旧半区布局的 `side != me → 跳过` → AI 只能翻自己
    ///   半边（敌方格永不是候选）→ 暗棋下 AI 永远找不到敌方雷/旗（胜棋通道不可达）。
    #[test]
    fn gen_flips_equals_brute_force_can_flip() {
        for st in sample_positions() {
            let mut brute: Vec<Move> = Vec::new();
            for i in 0..N_CELLS {
                if crate::rules::can_flip(&st, i) {
                    brute.push(Move { from: i, to: i, is_flip: true });
                }
            }
            let mut a = gen_flips(&st);
            a.sort_by_key(|m| (m.from, m.to, m.is_flip));
            brute.sort_by_key(|m| (m.from, m.to, m.is_flip));
            assert_eq!(
                a, brute,
                "gen_flips 与暴力 can_flip 枚举不一致（AI 翻牌候选被缩窄？）：\nst={:?}\ngot={:?}\nbrute={:?}",
                st,
                a,
                brute
            );
        }
    }

    /// 样本局面：明棋/暗棋 × 工兵/普通子 × 铁路/公路/行营/大本营，覆盖预筛两条真值路径。
    fn sample_positions() -> Vec<State> {
        let mut out = Vec::new();
        // 确定性 LCG（不引 rand 依赖，测试可复现）
        let mut seed: u64 = 0x2545_f491_4f6c_dd1d;
        let mut rng = || -> u64 {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            seed
        };
        let ranks: [u8; 12] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
        for _ in 0..60 {
            let mut s = State::new();
            s.mode = if rng() & 1 == 0 { MODE_LAY } else { 1 }; // 明棋 / 暗棋
            s.cfg = [1, 1, 1, 1, 1];
            let mut n = 8 + (rng() % 10) as usize;
            while n > 0 {
                let i = (rng() % N_CELLS as u64) as usize;
                if !s.cells[i].is_empty() {
                    continue;
                }
                let rk = ranks[(rng() % ranks.len() as u64) as usize];
                let side = if rng() & 1 == 0 { SIDE_RED } else { SIDE_BLUE };
                let revealed = if s.mode == MODE_LAY { true } else { rng() & 1 == 0 };
                s.cells[i] = Cell { rank: Rank(rk), side, revealed };
                n -= 1;
            }
            s.turn = if rng() & 1 == 0 { SIDE_RED } else { SIDE_BLUE };
            out.push(s);
        }
        out
    }

    // 规格 §9.2 评分表全档（对照 C ai_selftest 期望值）
    #[test]
    fn score_table() {
        // 明棋（revealed=true）——★ 2026-11-26 材料价值感知评分（见 material/ai_score 注释）
        // 师长(220)吃排长(70) = 100+70-88 = 82；同级=1；炸弹打司令(300)=100+300-96=304；
        // 工兵挖雷=250；军长(260)撞司令(300)送死=-100000（ROUND_52：明棋确定性自杀）；普通子撞雷=-300；炸弹撞雷=30；空移=2。
        assert_eq!(ai_score(3, 8, true), Some(82), "师长吃排长（材料净得，非扁平1000）");
        assert_eq!(ai_score(6, 6, true), Some(1), "同级互杀（亏子，低于空移2，避免无脑换）");
        assert_eq!(ai_score(RANK_BOMB.0 as i32, 1, true), Some(304), "炸弹打司令（值得用）");
        assert_eq!(ai_score(RANK_WORKER.0 as i32, RANK_MINE.0 as i32, true), Some(250), "工兵挖雷");
        assert_eq!(ai_score(2, 1, true), Some(-100_000), "军长撞司令送死（明棋确定性自杀，硬罚）");
        assert_eq!(ai_score(2, RANK_MINE.0 as i32, true), Some(-300), "普通子撞雷送死（重罚）");
        assert_eq!(ai_score(RANK_BOMB.0 as i32, RANK_MINE.0 as i32, true), Some(30), "炸弹撞雷（亏，炸弹纪律）");
        assert_eq!(ai_score(3, 0, true), Some(2), "空移");
        assert_eq!(ai_score(12, 0, true), None, "军旗源不可走");
        assert_eq!(ai_score(RANK_MINE.0 as i32, 0, true), None, "地雷源不可走");
        // 暗棋不透视
        assert_eq!(ai_score(3, 8, false), Some(2), "暗棋未翻暗子不透视");
        assert_eq!(ai_score(6, 6, false), Some(2), "暗棋未翻同级不透视");
        assert_eq!(ai_score(RANK_BOMB.0 as i32, 8, false), Some(2), "暗棋未翻炸弹不透视");
        // ★ ROUND_39（用户裁决 R-04）：炸弹撞旗不允许 → ai_score=None
        assert_eq!(ai_score(RANK_BOMB.0 as i32, RANK_FLAG.0 as i32, true), None, "炸弹撞旗非法（旗不可被撞毁）");
    }

    // 规格 §9.2 脏输入哨兵
    #[test]
    fn score_dirty_input() {
        assert_eq!(ai_score(-1, 8, true), None, "负 src");
        assert_eq!(ai_score(3, -1, true), None, "负 dst");
        assert_eq!(ai_score(0, 8, true), None, "空源");
        assert_eq!(ai_score(25, 8, true), None, "src>24 脏");
    }

    // 规格 §9.1 ai_pick 贪心：明棋 AI 主动吃子（rank 大压小优先）
    #[test]
    fn pick_greedy_eat() {
        let mut s = State::new();
        s.mode = MODE_LAY;
        s.cfg[4] = 0; // 明棋
        // AI=RED，蓝 rank1(司令,强) 在 30，红 rank5(团长) 在 35
        // ★ 2026-11-26：红 rank5 撞蓝 rank1 = 送死 -300（旧 1），AI 应避免送死改走空移（2），
        //   但起点仍 35（子从 35 出发）。此测试断言"AI 从 35 走子"（不再送死到 30）。
        s.cells[30] = Cell { rank: Rank(1), side: SIDE_BLUE, revealed: true };
        s.cells[35] = Cell { rank: Rank(5), side: SIDE_RED, revealed: true };
        s.turn = SIDE_RED;
        let mv = ai_pick(&s, 3).unwrap();
        assert_eq!(mv.from, 35, "AI 走红 35");
        assert!(!mv.is_flip);
        // 送死（5>1）现在 -300 < 空移 2：AI 应选空移而非送死（智力改进）
        assert!(s.cells[mv.to].is_empty(), "AI 不应送死到蓝司令，应走空移，to={}", mv.to);
    }

    // 规格 §9.3 ai_enabled 门控（非 AI 方/非 PLAY/vs_ai=0 不介入）
    #[test]
    fn ai_enabled_gate() {
        let mut s = State::new();
        s.ai_side = SIDE_RED; // ROUND_40：AI 方由首翻定（此处模拟已定红方）
        s.turn = SIDE_RED;
        assert!(ai_enabled(&s, true), "AI 方+PLAY+vs_ai=1 介入");
        s.turn = SIDE_RED;
        s.ai_side = crate::state::SIDE_UNKNOWN;
        assert!(!ai_enabled(&s, true), "首翻前 ai_side=UNKNOWN → AI 不介入（无阵营业务）");
        s.ai_side = SIDE_RED;
        s.turn = SIDE_BLUE;
        assert!(!ai_enabled(&s, true), "非 AI 方不介入");
        s.turn = SIDE_RED;
        s.stage = crate::state::Stage::Over;
        assert!(!ai_enabled(&s, true), "终局不介入");
    }

    // ★ ROUND_32 位置价值表判据（改回"无 PST"即 FAIL，证明评估确实含机动性/军旗距离项）
    // ★ ROUND_34：判据从"复述常数"改为"**不变量**"——不写死任何具体分值，
    //   只断言**序关系**（这些序关系由原文规则事实支撑，不是拍出来的）。
    #[test]
    fn pst_position_terms() {
        // ① 铁路机动性：同距离下铁路格优于公路格
        //   ★ ROUND_36 修正：旧判据用 37=(7,2) 当铁路格（col2 纵线）——已由像素实测证伪
        //     （SPEC_RULES §1.2：col2 全高单细线，不是纵向铁路）。
        //     现用真正的铁路格：31=(6,1) 在 row6 横铁路行；36=(7,1) 是公路格。
        //     判据用"非工兵"（原文：其它棋子在铁路线上只能直走，不能转弯）
        assert!(
            pst_position(SIDE_RED, 31, 8) > pst_position(SIDE_RED, 36, 8),
            "铁路位应优于公路位：31={a} > 36={b}",
            a = pst_position(SIDE_RED, 31, 8),
            b = pst_position(SIDE_RED, 36, 8)
        );
        // ①b 工兵在铁路上的机动性 > 其它子（原文「工兵可在铁路线上任意行走」——
        //     可拐弯换线，机动性最强；其它子「只能直走，不能转弯」）
        assert!(
            pst_position(SIDE_RED, 31, 9) > pst_position(SIDE_RED, 31, 8),
            "工兵铁路位应优于同格其它子（可拐弯）：工兵={a} > 排长={b}",
            a = pst_position(SIDE_RED, 31, 9),
            b = pst_position(SIDE_RED, 31, 8)
        );
        // ② ★ ROUND_48：删除旧"军旗攻防距离"项（见 pst_position 注释——其前提"军旗固定在
        //   敌方大本营行"已被 ROUND_45e 全盘随机布局废止，替代项 = hunting_pressure，单独测试）。
        //   此处仅保留铁路机动性判据（①/①b），公路格 16/36 现同为 0（无位置项，不比较）。
    }

    /// ★ ROUND_34：材料位阶判据（**原文依据** = rulelay/ruleflip 吃子等级
    ///   「司令 > 军长 > 师长 > 旅长 > 团长 > 营长 > 连长 > 排长 > 工兵」）。
    ///   判据 = 材料值必须与原文位阶**严格同序**（不写死任何具体数值）。
    ///   这条判据能抓住 ROUND_34 修掉的那个 bug（工兵 85 > 排长 70 的倒置）。
    #[test]
    fn material_order_follows_original_rank_order() {
        // 原文位阶：rank 越小越强 → 材料值必须越大。
        for r in 1..=9 {
            for r2 in (r + 1)..=9 {
                assert!(
                    material(r) > material(r2),
                    "材料序须与原文位阶同序（rank 小=强=材料高）：material({r})={} <= material({r2})={}",
                    material(r), material(r2)
                );
            }
        }
    }

    /// ★ ROUND_34：军旗材料不得单点支配全盘（否则整局评估被"追一个可能已废的
    ///   胜利路径"接管）。判据 = 旗材料 < 一方全部非旗子材料之和（用材料表自算）。
    #[test]
    fn flag_material_does_not_dominate_total() {
        let others: i32 = (1..=11).map(material).sum();
        assert!(
            material(12) < others,
            "军旗材料({}) 须小于其余兵种材料之和({})，否则单点支配全盘评估",
            material(12), others
        );
    }

    /// ★ ROUND_36（SDD：R-12 原版 4 档难度）：好友区(level4)须比高级区(level3)更强。
    ///   不变量判据：更强档的节点预算 > 次强档（不写死具体值）。
    ///   ★ ROUND_52d 修正：level4 预算 2x → 4x（2x=65536 仍不够 depth4 完整 ~72852 节点，
    ///   导致 level4==level3 都 depth3 截断，好友区无独立强度，实锤见行为判据）。
    #[test]
    fn level4_budget_exceeds_level3() {
        let b3 = NodeBudget::with_limit(MAX_NODES);
        let b4 = NodeBudget::with_limit(MAX_NODES * 4);
        assert!(b4.limit > b3.limit, "好友区(level4)预算须大于高级区(level3)");
    }

    /// ★ ROUND_52d（R-12 行为判据）：好友区(level4)须选出与高级区(level3)**不同**的更强着法。
    ///   实锤：`dense_probe_position`（双方各 12 子，branching 最高档）level3 用 32768 节点
    ///   （预算耗尽，depth3 截断）选 (46,45)；level4 用 65536 节点**仍不够 depth4 完整**
    ///   （需 ~72852），也 depth3 截断 → 选着相同 → 好友区无独立强度（假 4 档）。
    ///   修：level4 预算 4x（131072 > 72852）→ depth4 完整，选 (39,38)≠(46,45)。
    ///   突变实验（判据唯一客观口径）：level4 预算改回 2x → level4==level3（都 depth3 截断）
    ///   → 本测试 FAIL（选着相同）。
    ///   ★ ROUND_52d 续（flaky 根治）：旧版调 `ai_pick`（生产 400ms 时间阀）——加载机器上
    ///   level4 超时→depth3 截断→==level3→flaky FAIL。改调 `search_pick_capped`（60s 大 cap，
    ///   时间阀不触发，纯节点预算决定深度=确定性）。
    #[test]
    fn level4_plays_stronger_than_level3() {
        let st = dense_probe_position();
        let m3 = search_pick_capped(&st, 3);
        let m4 = search_pick_capped(&st, 4);
        assert!(m3.is_some(), "前提：level3 应有选着");
        assert!(m4.is_some(), "前提：level4 应有选着");
        assert_ne!(m3, m4,
            "好友区(level4)须选出与高级区(level3)不同的更强着法（depth4 完整 vs depth3 截断）");
    }

    // ★ ROUND_32 挖雷进度判据（军棋赢棋唯一通道 = 挖满 3 雷后扛旗）
    // ★ ROUND_34：改为**暗棋**场景（原文依据）：
    //   ruleflip（翻棋）「一方用工兵挖掉对方三颗地雷后再用工兵扛走对方的军旗，也能获得胜利」
    //     → 暗棋下挖雷进度 = 胜棋通道，评估须体现。
    //   rulelay（布局）「任何棋子都能扛军旗」→ 布局玩法下挖雷与胜法**无关**，
    //     挖雷进度项是纯噪声（旧实现无条件计分 → 把 AI 往雷区推）。故本项只在暗棋计分。
    //   判据改为**不变量**（不写死具体分值）：暗棋下挖雷抬升评估、布局下不抬升。
    #[test]
    fn pst_mine_progress_drives_evaluation() {
        let base = |mode: u8| {
            let mut s = State::new();
            s.mode = mode;
            s.cfg = [1, 1, 1, 1, 1];
            s.cells[25] = Cell { rank: Rank(9), side: SIDE_RED, revealed: true };
            s.cells[39] = Cell { rank: Rank(5), side: SIDE_RED, revealed: true };
            s.cells[55] = Cell { rank: Rank(7), side: SIDE_BLUE, revealed: true };
            s.turn = SIDE_RED;
            s
        };
        // ① 暗棋：挖雷进度应抬升评估（原文：暗棋挖雷是胜棋通道）
        let plain = evaluate(&base(crate::state::MODE_FLIP));
        let mut cleared = base(crate::state::MODE_FLIP);
        cleared.mines_cleared[SIDE_RED as usize] = 2;
        assert!(
            evaluate(&cleared) > plain,
            "暗棋下挖雷进度应抬升评估：cleared={c} > plain={p}",
            c = evaluate(&cleared),
            p = plain
        );
        // ② 布局玩法：挖雷与胜法无关（原文：任何棋子都能扛军旗）→ 不应因挖雷抬分
        let plain_lay = evaluate(&base(crate::state::MODE_LAY));
        let mut cleared_lay = base(crate::state::MODE_LAY);
        cleared_lay.mines_cleared[SIDE_RED as usize] = 2;
        assert_eq!(
            evaluate(&cleared_lay),
            plain_lay,
            "布局玩法下挖雷进度不参与评估（原文：任何棋子都能扛军旗）"
        );
    }

    // ★ ROUND_60（战术层：工兵保障·阶段区分）判据：**工兵保护生效条件**（不变量，非写死分值）。
    //   突变删 `>=3` 条件 → ②断言 FAIL（非恒真/不空转）；删 cfg4/mode 门控 → ④③ FAIL。
    #[test]
    fn worker_protection_active_phase_gate() {
        // ① 暗棋 + cfg4 + 挖满 3 雷 → 生效（胜法阶段，工兵=唯一胜法载体须保）
        let mut s = State::new();
        s.mode = MODE_FLIP;
        s.cfg = [1, 1, 1, 1, 1];
        s.mines_cleared = [3, 0];
        assert!(worker_protection_active(&s, SIDE_BLUE),
            "暗棋 cfg4 挖满 3 雷 = 胜法阶段，工兵保护应生效");
        // ② 挖雷前（2 颗）→ 不生效（工兵须保持进攻挖雷；全阶段重罚胜18→11 负优化）
        s.mines_cleared = [2, 0];
        assert!(!worker_protection_active(&s, SIDE_BLUE),
            "挖雷前（<3）工兵保护不应生效（工兵须保持进攻挖雷，全阶段重罚是负优化）");
        // ③ 布局玩法 → 不生效（原文：任何棋子都能扛军旗，工兵非特殊）
        s.mines_cleared = [3, 0];
        s.mode = MODE_LAY;
        assert!(!worker_protection_active(&s, SIDE_BLUE),
            "布局玩法下工兵非特殊胜法载体（任何子可扛旗）");
        // ④ cfg4 关 → 不生效（无工兵专属胜法）
        s.mode = MODE_FLIP;
        s.cfg = [1, 1, 1, 1, 0];
        assert!(!worker_protection_active(&s, SIDE_BLUE),
            "cfg4 关 = 无工兵专属胜法（cfg4 门控是原文条款）");
    }

    // ★ ROUND_49：工兵到旗的 BFS 路径距离（取代曼哈顿）。曼哈顿在"工兵被己方子堵死"时
    //   是局部极小（所有方向都增加距离 → 工兵原地打转）；BFS 应正确给出绕行路径长度，
    //   被彻底堵死 → i32::MAX（胜机 0，AI 不再幻想扛旗）。
    #[test]
    fn worker_bfs_dist_detects_blocker() {
        let flag = (8i32, 1i32);
        let fi = crate::board::cell_index(8, 1);
        // ① 开放场：蓝工兵@(5,1)，红旗@(8,1)，无阻挡 → BFS = 曼哈顿 = 3
        let mut st = State::new();
        st.cells[fi] = Cell { rank: Rank(12), side: SIDE_RED, revealed: true };
        let wi = crate::board::cell_index(5, 1);
        st.cells[wi] = Cell { rank: Rank(9), side: SIDE_BLUE, revealed: true };
        assert_eq!(worker_bfs_dist(&st, SIDE_BLUE, flag), 3, "开放场 BFS=曼哈顿=3");

        // ② 堵死：在 (6,1)/(7,1) 放蓝司令（非工兵）→ 工兵须绕 (5,0)→(6,0)→(7,0)→(8,0)→(8,1)
        //    长度 5（>3，检测到绕行，非局部极小打转）。
        st.cells[crate::board::cell_index(6, 1)] = Cell { rank: Rank(7), side: SIDE_BLUE, revealed: true };
        st.cells[crate::board::cell_index(7, 1)] = Cell { rank: Rank(7), side: SIDE_BLUE, revealed: true };
        let d2 = worker_bfs_dist(&st, SIDE_BLUE, flag);
        assert!(d2 > 3, "被己方堵住应绕行增大（非曼哈顿局部极小）: d2={d2}");

        // ③ 完全围死：旗四邻（7,1)/(9,1)/(8,0)/(8,2) 全蓝非工兵 → 工兵不可达 → MAX
        let mut st3 = State::new();
        st3.cells[fi] = Cell { rank: Rank(12), side: SIDE_RED, revealed: true };
        st3.cells[wi] = Cell { rank: Rank(9), side: SIDE_BLUE, revealed: true };
        for (r, c) in [(7i32, 1i32), (9, 1), (8, 0), (8, 2)] {
            st3.cells[crate::board::cell_index(r as usize, c as usize)] =
                Cell { rank: Rank(7), side: SIDE_BLUE, revealed: true };
        }
        assert_eq!(worker_bfs_dist(&st3, SIDE_BLUE, flag), i32::MAX, "完全围死 → 不可达");
    }

    /// ★ ROUND_52（用户"小棋子主动撞大棋子"实锤）：明棋下**弱撞强**=确定性自杀，
    ///   `gen_moves` 不得生成该候选。旧实现只罚分（`ai_score` -300）不排候选 → 深搜被
    ///   "吃子净得+接敌+推进+占营"累积正项抵消，实测 20 局 **48/435=11.0%** 吃子为弱撞强。
    ///   判据防空转：先断言 `can_move` 允许（规则层合法），再断言候选层排除 —— 突变
    ///   （删掉候选层 `continue`）会使本测试 FAIL。
    #[test]
    fn gen_moves_excludes_revealed_suicidal_charge() {
        let mut st = State::new();
        st.mode = MODE_LAY;
        st.cfg = [1, 1, 1, 1, 0];
        st.turn = SIDE_RED;
        // 红排长(rank8，弱) (6,0)=30；蓝师长(rank3，强) (7,0)=35 相邻
        st.cells[30] = Cell { rank: Rank(8), side: SIDE_RED, revealed: true };
        st.cells[35] = Cell { rank: Rank(3), side: SIDE_BLUE, revealed: true };
        // 前提自证：规则层**允许**这一撞（军棋规则合法），排除发生在 **AI 候选层**
        assert!(rules::can_move(&st, 30, 35),
            "前提：弱撞强 (30)->(35) 应 can_move=true（排除属 AI 层，非规则层）");
        let mvs = gen_moves(&st, false);
        let has = |from: usize, to: usize| mvs.iter().any(|m| m.from == from && m.to == to);
        assert!(!has(30, 35), "明棋弱撞强(rank8 撞 rank3)不得入候选：确定性自杀");

        // 反向对照①：强吃弱 **不排除**（司令吃排长是好棋）
        st.cells[30] = Cell { rank: Rank(3), side: SIDE_RED, revealed: true };
        st.cells[35] = Cell { rank: Rank(8), side: SIDE_BLUE, revealed: true };
        let mvs2 = gen_moves(&st, false);
        assert!(mvs2.iter().any(|m| m.from == 30 && m.to == 35),
            "反向对照：强吃弱(rank3 吃 rank8)必须仍入候选（否则 AI 永不进攻）");

        // 反向对照②：同级互杀 **不排除**（等价交换，归 R3 纪律层管，不属确定性自杀）
        st.cells[30] = Cell { rank: Rank(3), side: SIDE_RED, revealed: true };
        st.cells[35] = Cell { rank: Rank(3), side: SIDE_BLUE, revealed: true };
        let mvs3 = gen_moves(&st, false);
        assert!(mvs3.iter().any(|m| m.from == 30 && m.to == 35),
            "反向对照：同级互杀须仍入候选（等价交换非自杀）");

        // 反向对照③：炸弹撞司令**必须**不排除（同归于尽，且是唯一能杀司令的手段）。
        //   若过滤条件误把炸弹算作"弱撞强"→ AI 永不炸司令（已实测回归过）。
        st.cells[30] = Cell { rank: Rank(RANK_BOMB.0), side: SIDE_RED, revealed: true };
        st.cells[35] = Cell { rank: Rank(1), side: SIDE_BLUE, revealed: true };
        assert!(rules::can_move(&st, 30, 35), "前提：炸弹撞司令应合法");
        let mvs4 = gen_moves(&st, false);
        assert!(mvs4.iter().any(|m| m.from == 30 && m.to == 35),
            "反向对照：炸弹撞司令(rank10 vs rank1)不得被送死过滤误伤——这是炸弹唯一使命");
    }

    /// ★ ROUND_52 P0-1（审计 P0）：**全送死局面不得返 None**（引擎软锁）。
    ///   旧 `bs = -1` + `eff < -1` → `bf = None` → `ai_pick` 返 `None`
    ///   → `run_ai_reply` 既不落子也不重排节拍 → 永久卡死。
    ///   判据防空转：先断言规则层**可动**（`can_move` 返回 true），再断言 AI 选着。
    #[test]
    fn ai_pick_fallback_when_all_moves_suicidal() {
        use crate::board::is_road_step;
        let mut st = State::new();
        st.mode = MODE_LAY;
        st.cfg = [1, 1, 1, 1, 0];
        st.turn = crate::state::SIDE_RED;
        st.stage = crate::state::Stage::Play;
        st.winner = crate::state::Winner::None;
        let red = crate::board::cell_index(5usize, 2usize);
        st.cells[red] = Cell { rank: Rank(8), side: crate::state::SIDE_RED, revealed: true };
        let (rr, rc) = (5i32, 2i32);
        let mut rule_legal = 0;
        for r in 0..12i32 {
            for c in 0..5i32 {
                if (r, c) == (rr, rc) || !is_road_step(rr, rc, r, c) { continue; }
                let idx = crate::board::cell_index(r as usize, c as usize);
                st.cells[idx] = Cell { rank: Rank(7), side: crate::state::SIDE_BLUE, revealed: true };
                if rules::can_move(&st, red, idx) { rule_legal += 1; }
            }
        }
        assert!(rule_legal > 0, "前提：规则层应有合法着法（否则不是 P0-1 场景）");
        assert!(!crate::rules::side_stalemated(&st, crate::state::SIDE_RED),
            "前提：规则层不应判困毙（P0-1 = 规则可动但 AI 无着）");
        let mv1 = super::ai_pick(&st, 1).expect("P0-1：level1 全送死局面须有兜底着法");
        let mv3 = super::ai_pick(&st, 3).expect("P0-1：level3 同上");
        assert_eq!(mv1.from, red, "兜底应选己方子");
        assert_eq!(mv3.from, red, "兜底应选己方子");
    }

    /// ★ ROUND_52（用户"AI 不扛旗"P0）：明棋 level3 须扛军旗。
    ///   根因：`try_move` 扛旗分支漏切 turn → `terminal` 评分反转 → negamax 选别处。
    ///   判据防空转：先断言 `can_move` 允许扛旗，再断言 AI 选了它。
    #[test]
    fn ai_pick_captures_flag_in_open_mode() {
        use crate::state::Winner;
        let mut st = State::new();
        st.mode = MODE_LAY;
        st.cfg = [1, 1, 1, 1, 0];
        st.turn = crate::state::SIDE_BLUE;
        st.stage = crate::state::Stage::Play;
        st.winner = Winner::None;
        st.cells[50] = Cell { rank: Rank(3), side: crate::state::SIDE_BLUE, revealed: true };
        st.cells[55] = Cell { rank: Rank(12), side: crate::state::SIDE_RED, revealed: true };
        assert!(rules::can_move(&st, 50, 55), "前提：明棋扛旗应合法");
        let mv = super::ai_pick(&st, 3).expect("应有着法");
        assert_eq!(mv.to, 55, "明棋 level3 应扛旗(55)，实选 {}->{}", mv.from, mv.to);
    }

    /// ★ ROUND_52d 审计发现 1：quiescence 对已终局节点须返回 terminal（MATE），
    ///   而非按材料 evaluate——否则扛旗/困毙在静态搜索扩展叶被走到时不判胜。
    ///   突变实验（判据真假唯一客观口径）：删 quiescence 顶部 `if st.stage == Over`
    ///   分支 → 本测试 FAIL（返回材料值 ≠ -MATE）。
    #[test]
    fn quiescence_returns_terminal_on_over() {
        use crate::state::Winner;
        // 终局态：蓝方已扛旗（winner=Blue），turn 已切到负方（Red）。
        let mut st = State::new();
        st.mode = MODE_LAY;
        st.cfg = [1, 1, 1, 1, 0];
        st.turn = crate::state::SIDE_RED; // 负方视角（扛旗后 try_move 已切）
        st.stage = crate::state::Stage::Over;
        st.winner = Winner::Blue;
        st.cells[50] = Cell { rank: Rank(12), side: crate::state::SIDE_BLUE, revealed: true }; // 移动子占旗位
        st.cells[55] = Cell { rank: Rank(0), side: crate::state::SIDE_BLUE, revealed: false }; // 旗消失
        let mut budget = NodeBudget::new();
        let mut poisoned = false;
        let v = super::quiescence(&st, -MATE - 1, MATE + 1, &mut budget, &mut poisoned, 5);
        assert_eq!(v, -MATE, "终局节点：负方视角应返 -MATE（父层取负得 +MATE），实得 {}", v);
    }

    /// ★ ROUND_52d（P0 不变量，step6 bug 类防复发）：`ai_pick` 返 None 当且仅当**规则层无合法着**
    ///   （无 can_move 合法走子 且 无 can_flip）。level1 贪心路径的 bf/step6 兜底必须与规则层
    ///   真值一致——step6 侧过滤曾违反（seed0：3 个可翻敌暗子但返 None → 引擎软锁）。
    ///   突变实验（判据真假唯一客观口径）：恢复 step6 的 `c.side != me` 过滤 → 本测试 FAIL。
    ///   自对弈驱动：每步先断言不变量，再走 ai_pick(1)（贪心，快），覆盖暗棋稠密中局。
    #[test]
    fn ai_pick_none_iff_rules_layer_no_move() {
        let rules_has_move = |st: &State| -> bool {
            let me = st.turn;
            let any_move = (0..N_CELLS).any(|i| {
                let c = &st.cells[i];
                if c.rank == RANK_EMPTY || c.side != me || !c.revealed {
                    return false;
                }
                (0..N_CELLS).any(|t| t != i && rules::can_move(st, i, t))
            });
            let any_flip = (0..N_CELLS).any(|i| rules::can_flip(st, i));
            any_move || any_flip
        };
        // ① 固定随机局面（60 个，明/暗混合，稀疏/随机）
        for st in sample_positions() {
            if st.stage != crate::state::Stage::Play || st.winner != crate::state::Winner::None {
                continue;
            }
            assert_eq!(ai_pick(&st, 1).is_some(), rules_has_move(&st),
                "sample_positions 软锁：ai_pick(1)={} 但规则层真值={}",
                ai_pick(&st, 1).is_some(), rules_has_move(&st));
        }
        // ② 自对弈（暗棋 random_flip_layout，lvl1 双方贪心）——稠密中局真值
        for seed in 0..8u64 {
            let mut st = State::random_flip_layout(seed);
            st.turn = SIDE_BLUE;
            let mut guard = 0;
            loop {
                guard += 1;
                assert!(guard < 500, "seed {} 未终局", seed);
                if st.stage != crate::state::Stage::Play || st.winner != crate::state::Winner::None {
                    break;
                }
                assert_eq!(ai_pick(&st, 1).is_some(), rules_has_move(&st),
                    "seed{} 软锁：ai_pick(1)={} 但规则层真值={}（turn={:?}）",
                    seed, ai_pick(&st, 1).is_some(), rules_has_move(&st), st.turn);
                let Some(mv) = ai_pick(&st, 1) else { break; };
                if mv.is_flip {
                    if rules::flip(&mut st, mv.from).is_none() { break; }
                } else if rules::try_move(&mut st, mv.from, mv.to).is_err() {
                    break;
                }
            }
        }
        // ③ 构造 step6 bug 配置（seed0 实锤态）：明子全卡死 + 仅剩**敌方**暗子可翻
        //   → 规则层真值=Some（can_flip 允许敌侧），ai_pick 必须 Some（step6 与 can_flip 同口径）。
        //   突变恢复 step6 侧过滤 → 本段 FAIL（ai_pick=None ≠ 真值 true）。
        let mut stuck = State::new();
        stuck.mode = MODE_FLIP;
        stuck.cfg = [1, 1, 1, 1, 1];
        stuck.turn = SIDE_RED;
        stuck.stage = crate::state::Stage::Play;
        stuck.winner = crate::state::Winner::None;
        stuck.cells[1] = Cell { rank: Rank(2), side: SIDE_RED, revealed: true }; // 大本营
        stuck.enter_base[1] = true; // cfg1=1 → 不可动
        for &i in &[0usize, 2, 6] {
            stuck.cells[i] = Cell { rank: Rank(7), side: SIDE_BLUE, revealed: false }; // 敌暗子
        }
        assert_eq!(ai_pick(&stuck, 1).is_some(), rules_has_move(&stuck),
            "构造态软锁：ai_pick(1)={} 但规则层真值={}（唯一合法着=翻敌暗子）",
            ai_pick(&stuck, 1).is_some(), rules_has_move(&stuck));
    }

    /// ★ ROUND_52d（seed0 实锤，审计 P0）：AI 唯一合法着=翻**自己半区**暗子时，旧 step6 侧过滤
    ///   （只翻己方/未知）返 None → 引擎软锁。修后与 `can_flip` 同口径（半区色==行动方）。
    ///   ★ ROUND_52d 续（用户"只有一方翻棋"）：can_flip 限当前回合方半区 → 本测试改翻红半区
    ///   （自己）暗子（旧翻敌方蓝半区=帮敌方翻子，已废）。
    ///   突变实验（判据真假唯一客观口径）：恢复 step6 的 `c.side != me` 过滤 → 本测试 FAIL。
    #[test]
    fn ai_pick_flips_enemy_cell_when_no_moves() {
        use crate::state::MODE_FLIP;
        let mut st = State::new();
        st.mode = MODE_FLIP;
        st.cfg = [1, 1, 1, 1, 1];
        st.turn = crate::state::SIDE_RED;
        st.stage = crate::state::Stage::Play;
        st.winner = crate::state::Winner::None;
        // 红军长(2)在大本营 (0,1)=cell1，enter_base[1]=true + cfg1=1 → 不可动（rules.rs:316 门控）。
        st.cells[1] = Cell { rank: Rank(2), side: crate::state::SIDE_RED, revealed: true };
        st.enter_base[1] = true;
        // 红半区暗子三邻（row6-11）：me_unrev（红/未知）=0 <= me_rev=1 → 跳过 step2 翻牌门，落到 step6 兜底。
        for &i in &[30usize, 32, 36] {
            st.cells[i] = Cell { rank: Rank(7), side: crate::state::SIDE_RED, revealed: false };
        }
        // 前提：红方唯一明子全卡死（0 合法走子）。
        let no_move = (0..N_CELLS).all(|i| {
            let c = &st.cells[i];
            if c.rank == RANK_EMPTY || c.side != crate::state::SIDE_RED || !c.revealed { return true; }
            (0..N_CELLS).all(|t| t == i || !rules::can_move(&st, i, t))
        });
        assert!(no_move, "前提：红方唯一明子（大本营 enter_base=1）应全卡死");
        assert!(rules::can_flip(&st, 36), "前提：can_flip 允许己方半区暗子（ROUND_52d 续）");
        let mv = super::ai_pick(&st, 1).expect("不应 None：有可翻己方半区暗子");
        assert!(mv.is_flip, "唯一合法着=翻己方半区暗子，应返翻棋，实得 {:?}", (mv.from, mv.to, mv.is_flip));
    }

    /// ★ ROUND_52d（用户裁决"翻棋探索偏置"）：敌旗未翻明时翻牌带探索压力（找旗），
    ///   敌旗翻明后归零（flag_threat_of 接手定向）。布局全盘随机 → 旗位置均匀，
    ///   无位置信号 → 只能以持续翻牌对冲，判据直接钉 `flip_info_bonus` 的探索项。
    ///   突变实验（判据真假唯一客观口径）：删 flip_info_bonus 的 `FLIP_EXPLORE_K` 分支
    ///   → 本测试 FAIL（v_hidden < FLIP_EXPLORE_K）。
    #[test]
    fn flip_info_bonus_explore_until_flag_found() {
        use crate::state::MODE_FLIP;
        let mut st = State::random_flip_layout(1);
        st.mode = MODE_FLIP;
        st.turn = crate::state::SIDE_BLUE;
        st.stage = crate::state::Stage::Play;
        st.winner = crate::state::Winner::None;
        // 前提：敌旗未翻明（全暗布局）→ enemy_flag_pos None。
        assert!(super::enemy_flag_pos(&st, crate::state::SIDE_BLUE).is_none(),
            "前提：暗棋敌旗未翻明");
        let flip_cell = (0..N_CELLS).find(|&i| crate::rules::can_flip(&st, i)).unwrap();
        let v_hidden = flip_info_bonus(&st, flip_cell);
        assert!(v_hidden >= FLIP_EXPLORE_K,
            "敌旗未翻明：翻牌应含探索压力 ≥{}，实得 {}", FLIP_EXPLORE_K, v_hidden);
        // 揭示敌旗（红旗 rank12 所在格）→ enemy_flag_pos Some → 探索项归零。
        let flag_idx = st.cells.iter().position(|c| !c.is_empty()
            && c.side == crate::state::SIDE_RED && c.rank == Rank(12)).unwrap();
        st.cells[flag_idx].revealed = true;
        assert!(super::enemy_flag_pos(&st, crate::state::SIDE_BLUE).is_some(),
            "前提：揭示敌旗后 enemy_flag_pos 应有值");
        let v_found = flip_info_bonus(&st, flip_cell);
        // 只差探索项（旗翻明不影响 fire/army——旗不可动/无火力，见 flip_info_bonus）。
        assert_eq!(v_hidden - v_found, FLIP_EXPLORE_K,
            "敌旗翻明后探索项应精确归零（hidden {} → found {}）", v_hidden, v_found);
    }

    /// ★ ROUND_52c 炸弹纪律（P1-1 审计暴露回归：旧断言恒真隐藏了炸弹吃 13/21 弱子）。
    ///   判据防空转：先断言 `can_move` 允许（规则层合法），再断言 `gen_moves` 排除。
    #[test]
    fn gen_moves_excludes_bomb_vs_weak() {
        let mut st = State::new();
        st.mode = MODE_LAY;
        st.cfg = [1, 1, 1, 1, 0];
        st.turn = crate::state::SIDE_RED;
        st.stage = crate::state::Stage::Play;
        st.winner = crate::state::Winner::None;
        // 红炸弹(10) (6,0)=30 vs 蓝排长(rank8) (7,0)=35
        st.cells[30] = Cell { rank: Rank(RANK_BOMB.0), side: crate::state::SIDE_RED, revealed: true };
        st.cells[35] = Cell { rank: Rank(8), side: crate::state::SIDE_BLUE, revealed: true };
        assert!(rules::can_move(&st, 30, 35), "前提：炸弹撞弱子应合法（规则层允许）");
        let mvs = gen_moves(&st, false);
        assert!(!mvs.iter().any(|m| m.from == 30 && m.to == 35),
            "炸弹撞弱子(rank10 vs rank8)不得入候选：不值得浪费（P1-1 审计暴露 62%% 弱子吃）");
        // 反向对照：炸弹撞司令仍不排除
        st.cells[35] = Cell { rank: Rank(1), side: crate::state::SIDE_BLUE, revealed: true };
        let mvs2 = gen_moves(&st, false);
        assert!(mvs2.iter().any(|m| m.from == 30 && m.to == 35),
            "反向对照：炸弹撞司令(rank10 vs rank1)须仍入候选（唯一使命）");
    }

    /// ★ ROUND_52d（纪律否决单一真值 `discipline_veto`）：gen_moves 与贪心 fallback 同口径。
    ///   突变实验（判据唯一客观口径）：改 `discipline_veto` 恒返 false → 本测试 FAIL
    ///   （弱撞强/炸弹撞弱子均不否决，纪律丢失）。
    #[test]
    fn discipline_veto_reflects_both_rules() {
        let mut st = State::new();
        st.mode = MODE_LAY;
        st.cfg = [1, 1, 1, 1, 0];
        st.turn = SIDE_BLUE;
        st.stage = crate::state::Stage::Play;
        st.winner = crate::state::Winner::None;
        // ① 弱撞强（蓝排长 rank8 撞红司令 rank1）：自杀 → 否决
        st.cells[30] = Cell { rank: Rank(8), side: SIDE_BLUE, revealed: true };
        st.cells[35] = Cell { rank: Rank(1), side: SIDE_RED, revealed: true };
        assert!(discipline_veto(&st, SIDE_BLUE, 30, 35), "弱撞强须否决");
        // ② 强吃弱（蓝司令 rank1 吃红排长 rank8）：不否决
        st.cells[30] = Cell { rank: Rank(1), side: SIDE_BLUE, revealed: true };
        st.cells[35] = Cell { rank: Rank(8), side: SIDE_RED, revealed: true };
        assert!(!discipline_veto(&st, SIDE_BLUE, 30, 35), "强吃弱不否决");
        // ③ 炸弹撞弱子（rank8）：否决
        st.cells[30] = Cell { rank: Rank(RANK_BOMB.0), side: SIDE_BLUE, revealed: true };
        st.cells[35] = Cell { rank: Rank(8), side: SIDE_RED, revealed: true };
        assert!(discipline_veto(&st, SIDE_BLUE, 30, 35), "炸弹撞弱子须否决");
        // ④ 炸弹撞强子（rank1 司令）：不否决（唯一使命）
        st.cells[35] = Cell { rank: Rank(1), side: SIDE_RED, revealed: true };
        assert!(!discipline_veto(&st, SIDE_BLUE, 30, 35), "炸弹撞强子不否决");
        // ⑤ 炸弹撞雷（rank11）：不否决（挖雷后炸弹撞雷合法）
        st.cells[35] = Cell { rank: Rank(RANK_MINE.0), side: SIDE_RED, revealed: true };
        assert!(!discipline_veto(&st, SIDE_BLUE, 30, 35), "炸弹撞雷不否决");
        // ⑥ 目标暗子（未翻明）：不否决（AI 不能透视 rank，信息价值保留）
        st.cells[35] = Cell { rank: Rank(8), side: SIDE_RED, revealed: false };
        assert!(!discipline_veto(&st, SIDE_BLUE, 30, 35), "撞暗子不否决");
        // ⑦ 同级互杀（rank8 vs rank8）：不否决（等价交换，非自杀）
        st.cells[30] = Cell { rank: Rank(8), side: SIDE_BLUE, revealed: true };
        st.cells[35] = Cell { rank: Rank(8), side: SIDE_RED, revealed: true };
        assert!(!discipline_veto(&st, SIDE_BLUE, 30, 35), "同级互杀不否决");
    }
}
