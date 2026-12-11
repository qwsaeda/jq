//! ai::greedy — 贪心决策域（从 ai/mod.rs 拆出，ROUND_重构）。
//! ai_pick（贪心兜底 + 翻棋信息建立）+ 候选生成（gen_moves/gen_flips/apply/apply_flip_blind）+
//! 评分表（material/ai_score/exchange_adjust）+ flip_info_bonus。
#[allow(unused_imports)] // cell_row/cell_col/Cell/Rank 等残段用全路径（crate::board::cell_row），clippy 误判
use crate::board::{N_CELLS, cell_row, cell_col};
#[allow(unused_imports)]
use crate::state::{rank_of, Cell, MODE_FLIP, MODE_LAY, Rank, RANK_BOMB, RANK_EMPTY, RANK_FLAG, RANK_MINE, RANK_TOP, RANK_WORKER, SIDE_BLUE, SIDE_RED, SIDE_UNKNOWN, Side, State};
use crate::rules;
use super::Move;
use super::{rank_norm, flip_pos_value}; // mod.rs 残项（贪心块未搬走，保 mod.rs）
use super::evaluate::{enemy_flag_pos, destination_risk, CAMP_BONUS, CAMP_BONUS_BOMB}; // 评估域
use super::search::{search_pick, MATE}; // 搜索域
pub(crate) fn flip_info_bonus(st: &State, cell: usize) -> i32 {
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
        v += super::current_params().flip_explore_k;
    }
    v
}

/// ★ ROUND_48：某方已翻明且可动的子数（旗/雷不可动，未翻暗子不算）。
pub(crate) fn count_revealed_movable(st: &State, side: crate::state::Side) -> i32 {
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
pub(crate) const FLIP_COVER_BONUS: i32 = 30;
/// ★ ROUND_48：建军队翻牌激励系数/满编线（**设计参数**，原文未定义）。
///   缺 1 个已翻明可动子 = +ARMY_BUILD_K；到 ARMY_BUILD_TARGET 个可动子后归 0。
///   量级（K=15）：缺 4 子 +60（≈进营），缺 5 子 +75（≈吃排长）——只在军队未成型时
///   让翻牌压过"蹭营/空移"，满编后翻牌归零、吃子/走子主导。
pub(crate) const ARMY_BUILD_K: i32 = 15;
pub(crate) const ARMY_BUILD_TARGET: i32 = 5;
/// ★ ROUND_52d：暗棋探索偏置系数（**设计参数**，无原版出处）。
///   敌旗未翻明时，每个翻牌候选 +FLIP_EXPLORE_K（等概率信息增益，见 flip_info_bonus）。
///   量级（40）：弱于真实吃子（70~300，吃子还 reset 和棋计数），强于无收益空走/推进（~20）→
///   有吃子时让位吃子、无吃子时持续探索找旗。敌旗翻明后该项归零。
pub(crate) const FLIP_EXPLORE_K: i32 = 40;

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
            // ★ 2026-12-09（AI_RULES_ALIGNMENT_SDD AL-2，用户"大子出行营送死"）：**空移**落点
            //   危险审计。exchange_adjust 只评估吃子落点；空移完全不评估 → 大子离开安全岛
            //   进入敌铁路滑行射程被距离奖励拉过去送死。精确 can_move_any 判可达。
            if d.rank == RANK_EMPTY {
                sc -= destination_risk(st, i, t, me);
            }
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
pub(crate) fn exchange_adjust(st: &State, from: usize, to: usize, me: crate::state::Side, base: i32) -> i32 {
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

/// 终局分值：从 st.turn 视角（负 = 当前方已输）。
pub(crate) fn terminal(st: &State) -> i32 {
    match st.winner {
        crate::state::Winner::Draw => 0,
        w if w == winner_of(st.turn) => MATE,
        _ => -MATE,
    }
}

pub(crate) fn winner_of(s: crate::state::Side) -> crate::state::Winner {
    if s == crate::state::SIDE_BLUE {
        crate::state::Winner::Blue
    } else {
        crate::state::Winner::Red
    }
}

/// 着法排序键（升序 = 高分先搜，alpha-beta 剪枝效率关键）。
pub(crate) fn order_key(st: &State, mv: &Move) -> i32 {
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
pub(crate) fn discipline_veto(st: &State, me: crate::state::Side, from: usize, to: usize) -> bool {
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
pub(crate) fn gen_moves(st: &State, captures_only: bool) -> Vec<Move> {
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
pub(crate) fn gen_flips(st: &State) -> Vec<Move> {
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
pub(crate) fn apply_flip_blind(st: &mut State, idx: usize) -> bool {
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
pub(crate) fn apply(st: &mut State, mv: Move) -> bool {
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

