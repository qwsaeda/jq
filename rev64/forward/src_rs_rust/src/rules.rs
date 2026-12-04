//! rules — 走子/吃子/翻棋/困毙/胜负规则引擎（规格 §3-§5，对齐 C rules.c 行为）
//!
//! 公开 API（Rust 版，&State 参数化规则开关 st.cfg）：
//!   can_move(st, from, to) -> bool     当前回合走子合法性（规格 §3）
//!   can_move_any(st, from, to) -> bool  忽略回合（困毙判定用）
//!   try_move(st, from, to) -> Result<Ev, MoveError>  走子执行 + 结算（规格 §4）
//!   can_flip(st, idx) -> bool          翻棋合法性（规格 §5）
//!   flip(st, idx) -> bool              翻棋执行（规格 §5）
//!   side_stalemated(st, side) -> bool  某方困毙（规格 §4.1）
//!   side_has_normal(st, side) -> bool  某方仍有普通子（规格 §4.1 双方无普通子→Draw）

use crate::board::{cell_col, cell_index, cell_row, is_base, is_camp, is_rail, is_road_step, N_CELLS};
use crate::state::{
    rank_of, side_valid, Cell, Ev, Rank, RANK_BOMB, RANK_FLAG, RANK_MINE, RANK_TOP, RANK_WORKER,
    Side, SIDE_BLUE, SIDE_RED, SIDE_UNKNOWN, Stage, State, Winner, MODE_FLIP,
};

/// 走子失败原因（Rust 规范化：用有语义的 Error enum 替代 `Result<Ev, ()>`）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MoveError {
    /// from/to 越界或 from==to
    BadIndices,
    /// 回合/阶段非法
    IllegalTurn,
    /// 规则层拒绝（走子不合法）
    IllegalMove,
}
impl std::fmt::Display for MoveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}
impl std::error::Error for MoveError {}


// ---- 铁路通行性（中间格/目标格可走判定）----
/// 铁路滑行中间格是否可通行（空格 + 非行营 + 非大本营；目标格允许占用=吃子）
fn walkable(st: &State, row: i32, col: i32) -> bool {
    if !(0..12).contains(&row) || !(0..5).contains(&col) {
        return false;
    }
    if is_camp(row, col) || is_base(row, col) {
        return false; // 行营/大本营非铁路不可穿行
    }
    // 中间格须为空（滑行路径不能穿子）
    let c = &st.cells[cell_index(row as usize, col as usize)];
    c.is_empty()
}

/// 工兵铁路滑行（可拐弯，BFS 铁路网）
///
/// ★ ROUND_36（SDD）：BFS 的**邻接判定改为按铁路边**（`board::rail_edge_v` / `rail_edge_h`），
///   不再按"相邻格是否 is_rail"隐式连通 —— 原实现会把 col2 的上下半区、col0/4 的
///   row0↔1 与 row10↔11 段误连成铁路（这些段原版是单细线公路）。
///   原文：「工兵可在铁路线上任意行走，其它棋子在铁路线上只能直走，不能转弯」
///   → 工兵沿**真实铁路边**网络拐弯，非工兵只能沿一条直线。
fn rail_path_engineer(st: &State, fr: i32, fc: i32, tr: i32, tc: i32) -> bool {
    // ★ ROUND_51e（MOVE_ANIM_SDD §3 M1 / INV-1）：路径与合法性**同源**——bool 版直接调用
    //   路径版取 is_some()，杜绝"合法性认定的路"与"动画画的路"两套语义漂移。
    rail_path_engineer_path(st, fr, fc, tr, tc).is_some()
}

/// ★ ROUND_51e（MOVE_ANIM_SDD §3 M1）：工兵铁路 BFS **路径**（含 from/to 的格序列）。
///
/// 语义与既有可达性判定**逐点一致**（4 邻接顺序、`rail_edge_v`/`rail_edge_h` 真实铁路边、目标格免 walkable
/// 可吃子、起点免 walkable、容量上限 64），只多记录前驱以便回溯路径。
fn rail_path_engineer_path(st: &State, fr: i32, fc: i32, tr: i32, tc: i32) -> Option<Vec<usize>> {
    // 目标格自身须可走（可通行 or 可吃子）；滑行终点须为空格（规格 §3：工兵滑行不吃子）
    if !is_rail(tr, tc) {
        return None;
    }
    // ★ ROUND_42：工兵滑行目标可为【已翻】敌子（可吃）——rulelay「工兵可在铁路线上任意行走」，
    //   工兵是唯一能飞的角色（挖雷/扛旗/飞袭）。旧版"滑行终点须为空（吃子走相邻专属分支）"
    //   → 工兵只能一步吃 = 违背规则（用户"只能一步一步吃子"实锤）。
    //   未翻暗子零业务（ROUND_41）不可攻；己方子不可吃（move_legal 已拒，此处防御再断）。
    let dst = &st.cells[cell_index(tr as usize, tc as usize)];
    if !dst.is_empty() {
        let src = &st.cells[cell_index(fr as usize, fc as usize)];
        if !dst.revealed || dst.side == src.side {
            return None;
        }
        // 已翻敌子 → 允许 BFS 滑行到目标吃子（BFS 内目标格免 walkable）
    }
    // BFS 铁路网（起点→终点，可拐弯）——用标准库 VecDeque + HashSet（惯用 Rust，
    // 替代原 C 风格手写 [i32;64] 双数组队列 + head/tail 游标 + [[bool;5];12]）。
    // 行为逐点等价：起点直接入队（不查 walkable）、4 邻接顺序、目标格免 walkable、
    // 入队即标记 visited、容量上限 64（原 tail<64 截断）均保留。
    use std::collections::{HashMap, HashSet, VecDeque};
    if fr == tr && fc == tc {
        return None; // from==to 入口已拒
    }
    // ★ 起点不查 walkable（工兵自身有子为合法起点）——保留原语义
    if !is_rail(fr, fc) {
        return None;
    }
    let mut visited: HashSet<(i32, i32)> = HashSet::new();
    // ★ 前驱表（路径回溯用）——可达性语义不变，仅多记一条边
    let mut prev: HashMap<(i32, i32), (i32, i32)> = HashMap::new();
    let mut queue: VecDeque<(i32, i32)> = VecDeque::with_capacity(64);
    visited.insert((fr, fc));
    queue.push_back((fr, fc));
    const ADJ: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
    while let Some((r, c)) = queue.pop_front() {
        if r == tr && c == tc {
            return Some(reconstruct_rail_path(&prev, (fr, fc), (tr, tc)));
        }
        for &(dr, dc) in &ADJ {
            let (nr, nc) = (r + dr, c + dc);
            if !(0..12).contains(&nr) || !(0..5).contains(&nc) {
                continue;
            }
            // ★ ROUND_36：该方向上 (r,c)→(nr,nc) 必须是**真实铁路边**
            //   （横边或竖边）——按"相邻格是否 is_rail"隐式连通会把 col2 上下半区等
            //   原版公路段误连成铁路。
            let edge_ok = if dr == 0 {
                crate::board::rail_edge_h(r, c.min(nc))
            } else {
                crate::board::rail_edge_v(r.min(nr), c)
            };
            if !edge_ok {
                continue; // 非铁路边 → 只能走一步公路，不能滑行/拐弯
            }
            if visited.contains(&(nr, nc)) || !is_rail(nr, nc) {
                continue;
            }
            if nr == tr && nc == tc {
                // 目标格免 walkable（可吃子）
                prev.insert((nr, nc), (r, c));
                return Some(reconstruct_rail_path(&prev, (fr, fc), (tr, nc)));
            }
            if !walkable(st, nr, nc) {
                continue;
            }
            visited.insert((nr, nc));
            prev.insert((nr, nc), (r, c));
            if queue.len() < 64 {
                queue.push_back((nr, nc)); // 容量上限 64，对齐原 tail<64 截断
            }
        }
    }
    None
}

/// ★ ROUND_51e：按前驱表回溯铁路路径（格索引序列，含起点与终点）。
fn reconstruct_rail_path(
    prev: &std::collections::HashMap<(i32, i32), (i32, i32)>,
    from: (i32, i32),
    to: (i32, i32),
) -> Vec<usize> {
    let mut path = vec![cell_index(to.0 as usize, to.1 as usize)];
    let mut cur = to;
    while cur != from {
        match prev.get(&cur) {
            Some(&p) => {
                path.push(cell_index(p.0 as usize, p.1 as usize));
                cur = p;
            }
            None => break,
        }
    }
    path.reverse();
    path
}

/// 非工兵沿铁路直走（不拐弯）——2026-11-25 架构重写 + 2026-11-28（ROUND_36）按**段**修正。
///
/// 依据 = SPEC_RULES §1.2 像素实测真值：
///   - 横向铁路边：row 1/5/6/10 的相邻列对；
///   - 纵向铁路边：**仅 col0/col4** 的 row1↔2 … row4↔5 与 row6↔7 … row9↔10；
///     row0↔1、row5↔6（中缝）、row10↔11 **不是**铁路竖边。
///   - **col2 不是纵向铁路**（旧实现按"整列"判定 → 非工兵可在 col2 竖直滑行，原版不允许）。
fn rail_path_straight(st: &State, fr: i32, fc: i32, tr: i32, tc: i32) -> bool {
    // ★ ROUND_51e（SDD M1 / INV-1）：与合法性判定同源——bool 版调用路径版取 is_some()。
    rail_path_straight_path(st, fr, fc, tr, tc).is_some()
}

/// ★ ROUND_51e（SDD M1）：非工兵沿铁路直走的**路径**（格索引序列，含 from/to）。
///
/// 语义与既有可达性判定**逐点一致**（同行/同列、每段必须是真实铁路边、中途格须可通行）。
fn rail_path_straight_path(st: &State, fr: i32, fc: i32, tr: i32, tc: i32) -> Option<Vec<usize>> {
    if fr != tr && fc != tc {
        return None; // 必须同行或同列
    }
    if !is_rail(fr, fc) || !is_rail(tr, tc) {
        return None;
    }
    // 竖向：逐段判定该段是否为铁路竖边 + 中途格须可通行（不能穿子）
    if fr != tr {
        let (lo, hi) = if fr < tr { (fr, tr) } else { (tr, fr) };
        for r in lo..hi {
            if !crate::board::rail_edge_v(r, fc) {
                return None; // 该段非铁路竖边 → 一步公路，不能滑行
            }
            if r > lo && !walkable(st, r, fc) {
                return None; // 中途有子 → 阻断
            }
        }
        let step = if tr > fr { 1 } else { -1 };
        let mut path = Vec::with_capacity(((hi - lo) as usize) + 1);
        let mut r = fr;
        path.push(cell_index(r as usize, fc as usize));
        while r != tr {
            r += step;
            path.push(cell_index(r as usize, fc as usize));
        }
        return Some(path);
    }
    // 横向：逐段判定该段是否为铁路横边 + 中途格须可通行
    let (lo, hi) = if fc < tc { (fc, tc) } else { (tc, fc) };
    for c in lo..hi {
        if !crate::board::rail_edge_h(fr, c) {
            return None; // 该段非铁路横边 → 一步公路
        }
        if c > lo && !walkable(st, fr, c) {
            return None; // 中途有子 → 阻断
        }
    }
    let step = if tc > fc { 1 } else { -1 };
    let mut path = Vec::with_capacity(((hi - lo) as usize) + 1);
    let mut c = fc;
    path.push(cell_index(fr as usize, c as usize));
    while c != tc {
        c += step;
        path.push(cell_index(fr as usize, c as usize));
    }
    Some(path)
}

/// ★ ROUND_51e（SDD §3 M1）：**走子实际路径**（格索引序列，含 from/to）——动画沿此路径行走。
///
/// 与 `move_legal` 的分支语义对齐：
/// - 一步公路（含**行营斜线**进营）→ `[from, to]`；
/// - 其余走法只可能是铁路滑行（目标须空或敌子）：工兵 → 铁路 BFS 最短路（可拐弯）；
///   其它子 → 铁路直线滑行；
/// - 目标为己方子 / 路径不存在 → `None`（调用方按 SDD INV-5 退化为 `[from, to]` 直线）。
///
/// ★ 用途仅限**动画**：本函数不做回合/终局/暗棋可动性等业务判定（那些由规则层把关），
///   也不改变任何对局状态（纯查询）。
pub fn move_path(st: &State, from: usize, to: usize) -> Option<Vec<usize>> {
    if from >= N_CELLS || to >= N_CELLS || from == to {
        return None;
    }
    let src = &st.cells[from];
    if src.is_empty() {
        return None;
    }
    let fr = cell_row(from) as i32;
    let fc = cell_col(from) as i32;
    let tr = cell_row(to) as i32;
    let tc = cell_col(to) as i32;
    // ① 一步公路（含行营斜线）
    if is_road_step(fr, fc, tr, tc) {
        return Some(vec![from, to]);
    }
    // ② 目标为己方子 → 不可走（与 move_legal 同口径）
    let dst = &st.cells[to];
    if !dst.is_empty() && dst.side == src.side {
        return None;
    }
    // ③ 铁路滑行：工兵可拐弯（BFS），其它子直线
    if rank_of(src) == RANK_WORKER {
        rail_path_engineer_path(st, fr, fc, tr, tc)
    } else {
        rail_path_straight_path(st, fr, fc, tr, tc)
    }
}

/// 走子合法性核心（参数 turn：当前方 0/1，-1=忽略回合（困毙用））
fn move_legal(st: &State, from: usize, to: usize, turn: Option<Side>) -> bool {
    use crate::state::{Stage, Winner};
    if st.stage != Stage::Play {
        return false;
    }
    // ★ ROUND_86 D5-01/D5-02 P1 一处根治：旧版只挡 stage!=Play，未挡
    //   【stage=Play 但 winner 已决】的脏档（读档/测试注入可构造）。该状态下
    //   炸弹分支先清双方格后才判 winner → 棋子已清但胜负不更新（D5-01）；
    //   吃旗分支 on_flag_capture 因 winner 已决提前 return → 棋子不落盘（D5-02）。
    //   修：终局判定【前置】到合法性入口，任何已决胜负态一律拒绝走子。
    if !matches!(st.winner, Winner::None) {
        return false;
    }
    if from == to {
        return false;
    }
    if from >= N_CELLS || to >= N_CELLS {
        return false;
    }
    // None = 忽略回合（原 -1）；Some(t) 校验阵营域（原 >1 拒收）。
    if let Some(t) = turn {
        if !t.is_valid() {
            return false;
        }
    }

    let src = &st.cells[from];
    let dst = &st.cells[to];
    if src.is_empty() {
        return false;
    }
    let sr = rank_of(src);

    // 回合校验（None=忽略回合时跳过）
    if let Some(t) = turn {
        if src.side != t {
            return false;
        }
    }
    // 军旗/地雷不可动
    if sr == RANK_FLAG || sr == RANK_MINE {
        return false;
    }
    // ★ ROUND_37（W-08 / R-06 裁决）：源格在大本营 + cfg1 开 → 冻结不可动。
    //   但**只有"本局移动进入过"的子才冻结**（enter_base[from]）；开局摆入大本营的棋子
    //   （原版布局 byte28 排长落 (0,3)/(11,1)）不算"进入"，可正常移动——
    //   否则每方各有 1 枚子从开局永久冻结（暗棋下还因安全岛不可被吃）= 死子缺陷。
    if st.cfg[1] == 1 && is_base(cell_row(from) as i32, cell_col(from) as i32) && st.enter_base[from] {
        return false;
    }
    // 暗棋：未翻不可动（src 未揭示；ROUND_45e 随机布局未翻 side 已有预分配色，零业务靠 revealed）
    if !src.revealed {
        return false;
    }
    let me = src.side;

    // ★ ROUND_46（用户裁决「大本营也是营，可以出营」，2026-11-30）：放宽 ROUND_41——
    //   未翻暗子仍不能走（上方源侧已拒）；但**大本营内的翻出子**可撞未翻暗子、
    //   翻开按 rank 结算。根因：暗棋随机布局下大本营子四周全是未翻暗子（ROUND_41 恒拒）
    //   → 永久卡死；原版暗棋（ruleflip）无「进入大本营不能再移动」禁例（仅明棋 rulelay 有），
    //   标准玩法允许翻出子撞未翻子、翻开再结算。info-leak 契约：目标未翻不透视其 side/rank，
    //   仅校验连通性（一步公路/铁路滑行），具体结算在 try_move 翻开后按 rank 处理。
    //   ★ ROUND_39：炸弹不可撞未翻目标（恐毁暗旗，恒拒）。
    //   ★ ROUND_41 保留：非大本营翻出子撞未翻目标仍恒拒（未翻暗子零业务，仅可 flip）。
    if st.mode == crate::state::MODE_FLIP && !dst.is_empty() && !dst.revealed {
        let fr2 = cell_row(from) as i32;
        let fc2 = cell_col(from) as i32;
        // 仅大本营内翻出子可撞开（用户裁决「大本营也是营，可以出营」）；其余维持 ROUND_41。
        if !is_base(fr2, fc2) {
            return false;
        }
        if sr == RANK_BOMB {
            return false; // ROUND_39：炸弹不冒险撞暗子（恐毁暗旗）
        }
        let tr2 = cell_row(to) as i32;
        let tc2 = cell_col(to) as i32;
        if is_road_step(fr2, fc2, tr2, tc2) {
            return true;
        }
        if is_camp(tr2, tc2) {
            return false;
        }
        if sr == RANK_WORKER {
            return rail_path_engineer(st, fr2, fc2, tr2, tc2);
        }
        return rail_path_straight(st, fr2, fc2, tr2, tc2);
    }

    // 目标被己方占 → 拒
    if !dst.is_empty() && dst.side == me {
        return false;
    }
    // ★ ROUND_39（用户裁决 R-04）：**旗不允许被撞毁** —— 炸弹撞军旗为非法着法。
    //   用户 2026-11-29 明确裁决：军旗不可被炸弹撞毁（覆盖原文"包括军旗"歧义）。
    //   已翻明的军旗：sr==炸弹 直接拒；工兵/其它子扛旗不受影响（cfg3 门在 try_move）。
    //   未翻暗旗：暗棋下不透视其真 rank（info-leak 契约），撞上去按现有规则结算——
    //   但 try_move 炸弹分支已不再"撞旗判胜"，暗旗若真为旗则由下面 try_move 处理。
    if sr == RANK_BOMB && !dst.is_empty() && dst.revealed && rank_of(dst) == RANK_FLAG {
        return false;
    }
    // 行营安全岛：敌方子不能吃行营中子（空行营可一步进入）
    let tr = cell_row(to) as i32;
    let tc = cell_col(to) as i32;
    if is_camp(tr, tc) && !dst.is_empty() && dst.side != me {
        return false;
    }
    // ★ 行营语义（依据 = 原版游戏内规则说明 rulelay/ruleflip，业务第一手）：
    //   「行营是个安全岛，进入以后，敌方棋子不能吃行营中的棋子」——只禁"吃"，未禁"进"。
    //   故：敌方可进入行营（进去后我方吃不掉它），己方子可自由走出行营去吃子
    //   （行营是安全岛非陷阱）。源侧无行营拦截 → 行营内的子能出来吃相邻敌子。
    //   暗棋 + cfg4 开：大本营安全岛（敌方不可吃大本营普通子，雷/旗除外）
    // ★ ROUND_23 P1：加 dst.revealed 门——大本营里未翻暗子不透视其真 rank（雷/旗除外判断
    //   只对已翻明子生效）；未翻暗子当作可进入，翻开再结算（与 cfg4 雷/旗门同口径）。
    if st.mode == crate::state::MODE_FLIP
        && st.cfg[4] == 1
        && is_base(tr, tc)
        && !dst.is_empty()
        && dst.side != me
        && dst.revealed
    {
        let dbr = rank_of(dst);
        if dbr != RANK_MINE && dbr != RANK_FLAG {
            return false;
        }
    }
    // 暗棋 + cfg4 开：雷/旗仅工兵可攻（旗须已挖满 3 雷）
    // ★ ROUND_23 P1 修复（透视/info-leak）：旧版用 rank_of(dst) 读【隐藏真 rank】且无 revealed 门——
    //   未翻暗雷/暗旗会被此门静默拒（非工兵 can_move=false），玩家点已翻子撞暗子无响应，
    //   且能靠"能否点动"反推暗子 rank（信息泄露），与 SPEC §5.2「未翻暗子可撞」冲突。
    //   修：仅对【已翻明】的雷/旗施加 cfg4 工兵门槛；未翻暗子跳过此门（撞上去翻开再结算）。
    {
        let dr = rank_of(dst);
        if st.mode == crate::state::MODE_FLIP
            && st.cfg[4] == 1
            && !dst.is_empty()
            && dst.revealed  // ★ 只判已翻明的雷/旗；未翻暗子不透视
            && (dr == RANK_MINE || dr == RANK_FLAG)
        {
            if dr == RANK_MINE {
                if sr != RANK_WORKER {
                    return false; // 雷仅工兵可吃
                }
            } else {
                if sr != RANK_WORKER {
                    return false; // 旗仅工兵可扛
                }
                if side_valid(me) && st.mines_cleared[me as usize] < 3 {
                    return false; // 须已挖满 3 雷
                }
            }
        }
    }
    // 大本营目标格：空大本营恒拒（布局期仅军旗/地雷可入，对局期空大本营无落点）
    // ★ 依据 rulelay 原文「军旗必须放在大本营中」+ ruleflip「大本营的地雷、军旗可以吃」
    //   → 大本营内可被吃的是雷/旗；普通子进大本营按 cfg4 门控（暗棋下大本营是安全岛）。
    if is_base(tr, tc) {
        // ★ ROUND_37（R-05 裁决）：原文只说"进入任何大本营的棋子不能再移动"，
        //   并**未禁止**进入空大本营。旧实现恒拒 → 军旗被扛走后该格永久封死（不合理）。
        //   现允许进入空大本营（落子后由 enter_base 标记冻结）。
        if dst.is_empty() {
            // 允许进入；冻结由 try_move 收口处 enter_base[to]=true 维护
        }
        // 暗棋：大本营内普通子不可被吃（仅雷/旗）——审计 A2：须受 cfg4 门控，cfg4=0 退明棋语义
        // ★ ROUND_24 D5-N1（ROUND_23 同型残留修复）：暗棋未翻暗子不得被透视真 rank。
        //   上道 cfg4 雷/旗门已加 dst.revealed，这一道大本营门漏了——
        //   旧版对未翻普通子返回 false、对未翻雷/旗返回 true，玩家/AI 可凭"能否撞进去"
        //   反推大本营里暗子的兵种（信息泄露 + 与 SPEC §5.2「未翻暗子可撞」冲突）。
        //   修：仅对【已翻明】的普通子施加"大本营安全岛"限制；未翻暗子跳过本门，
        //   撞上去再翻开按真实兵种结算（与上道门同口径）。
        let d_rank = rank_of(dst);
        if st.mode == crate::state::MODE_FLIP
            && st.cfg[4] == 1
            && dst.revealed
            && d_rank != RANK_MINE
            && d_rank != RANK_FLAG
        {
            return false;
        }
    }
    // ★ 2026-11-25 架构级重写（用户指正"棋子对角不进行营"）：一步相邻统一查【公路线拓扑】
    //   board::is_road_step 是唯一真值——正交细线 + 行营斜线（原版底图实测 X 纹）。
    //   旧实现手写 4 邻接（dr/dc 判定）→ 行营对角全缺；又叠一层"camp→camp 全放行"补丁
    //   （旧 src_in_camp 特例）→ 互相矛盾且不可推导。现删补丁，全交给 is_road_step。
    let fr = cell_row(from) as i32;
    let fc = cell_col(from) as i32;
    if is_road_step(fr, fc, tr, tc) {
        return true;
    }
    // 目标为行营但非一步公路线：不可滑行进入（行营非铁路，is_rail 会拒），直接收口。
    //   行营之间对角的合法移动已由 is_road_step 覆盖（camp 斜线），无需特例放行。
    if is_camp(tr, tc) {
        return false;
    }
    // 铁路滑行
    if sr == RANK_WORKER {
        return rail_path_engineer(st, fr, fc, tr, tc);
    }
    rail_path_straight(st, fr, fc, tr, tc)
}

// ---- 布局限制校验（rulelay「棋子布局限制」三条）----
/// 布局限制（rulelay 原文：炸弹不能放在第一行 / 地雷只能放在最后两行 / 军旗只能放在大本营）。
///
/// 【口径裁决（原文未定义行号基准，此为实现口径）】
///  - "第一行" = 己方大本营所在行（蓝 row0 / 红 row11）——己方最后的防线；
///  - "最后两行" = 己方大本营行及其相邻行（蓝 row0/1 / 红 row10/11）。
///  - "大本营" = `board::is_base`（蓝(0,1)(0,3) / 红(11,1)(11,3)）。
///
/// 说明：原版有布阵编辑 + 校验流程（`strings.rs` 的 LEI_ERROR/QI_ERROR/LAY_ERROR），
/// Rust 侧暂无 SETUP 编辑 API，故此函数用于：① 钉死固定布局合法（回归）；
/// ② 为将来补布阵编辑提供唯一真值校验入口。
/// 返回第一个违规的错误文案（与 `strings.rs` 文案一致），合法返回 None。
pub fn validate_layout(st: &State) -> Option<&'static str> {
    for (i, c) in st.cells.iter().enumerate() {
        if c.is_empty() || !side_valid(c.side) {
            continue;
        }
        let row = cell_row(i) as i32;
        let r = rank_of(c);
        let back_two = if c.side == crate::state::SIDE_BLUE { row <= 1 } else { row >= 10 };
        let first_row = if c.side == crate::state::SIDE_BLUE { row == 0 } else { row == 11 };
        if r == RANK_BOMB && first_row {
            return Some("炸弹不能放在第一行");
        }
        if r == RANK_MINE && !back_two {
            return Some(crate::strings::LEI_ERROR);
        }
        if r == RANK_FLAG && !is_base(cell_row(i) as i32, cell_col(i) as i32) {
            return Some(crate::strings::QI_ERROR);
        }
    }
    None
}

// ---- 公开 API ----

/// 当前回合走子合法性（规格 §3）
pub fn can_move(st: &State, from: usize, to: usize) -> bool {
    move_legal(st, from, to, Some(st.turn))
}

/// ★ ROUND_42（用户"棋子无故消失，有没有日志记录每个子怎么死的"）：
///   吃子/同归的【死亡明细】纯函数——返回 None 表示非捕获（无死亡）。
///   输出：攻击方/受害方 rank·side·格位 + 事件 + 受害是否真消失（GONE=该格已空，
///   SURVIVED=同归/被吃子存活——用于区分"受害被吃"vs"受害幸存"的动画/逻辑差异）。
///   供 android_impl 打 logcat + setprop；非 android 桌面可单测格式。
pub fn death_detail(before: &State, st: &State, from: usize, to: usize, ev: Ev) -> Option<String> {
    if !ev.is_capture() {
        return None;
    }
    if from >= N_CELLS || to >= N_CELLS {
        return None;
    }
    let attacker = &before.cells[from];
    let victim = &before.cells[to];
    if attacker.is_empty() || victim.is_empty() {
        return None;
    }
    // victim 是否真消失：吃子/同归/扛旗/挖雷后 victim 被移除，攻方落位或格空；
    //   Ev::Dead（攻方被吃）时防守方 survivor 留在原位 → victim 仍在。按字段级不等判定。
    let now_to = &st.cells[to];
    let victim_gone = now_to.rank != victim.rank
        || now_to.side != victim.side
        || now_to.revealed != victim.revealed;
    Some(format!(
        "DEATH attacker={:?} rank{} cell{} victim={:?} rank{} cell{} ev={:?} victim={}",
        attacker.side, rank_of(attacker).0, from,
        victim.side, rank_of(victim).0, to, ev,
        if victim_gone { "GONE" } else { "SURVIVED" }
    ))
}

/// 忽略回合的走子合法性（困毙判定用，turn=-1）
pub fn can_move_any(st: &State, from: usize, to: usize) -> bool {
    move_legal(st, from, to, None)
}

/// 走子执行 + 结算（规格 §4）。返回事件码；失败（非法）返回 Err。
pub fn try_move(st: &mut State, from: usize, to: usize) -> Result<Ev, MoveError> {
    if from == to || from >= N_CELLS || to >= N_CELLS {
        return Err(MoveError::BadIndices);
    }
    if !move_legal(st, from, to, Some(st.turn)) {
        return Err(MoveError::IllegalMove);
    }
    // ★ ROUND_46：目标未翻暗子（大本营翻出子撞开）→ 临时揭示 → 重跑 move_legal（目标已明，
    //   安全岛/雷旗门槛/同色拒 全部生效）→ 非法则回滚揭示（无 info-leak，不消耗回合）；
    //   合法则保持揭示并按真 rank 结算（下方正常分支接管）。
    {
        let dst0 = st.cells[to];
        if st.mode == crate::state::MODE_FLIP && !dst0.is_empty() && !dst0.revealed {
            let hidden_side = if dst0.side == SIDE_UNKNOWN {
                crate::state::State::hidden_side_of(to)
            } else {
                dst0.side
            };
            st.cells[to].side = hidden_side;
            st.cells[to].revealed = true;
            if !move_legal(st, from, to, Some(st.turn)) {
                st.cells[to].side = dst0.side;
                st.cells[to].revealed = false;
                return Err(MoveError::IllegalMove);
            }
        }
    }
    let src = &st.cells[from];
    let sr = rank_of(src);
    let dst = &st.cells[to];
    let dr = rank_of(dst);
    let me = src.side;
    if !side_valid(me) {
        // ★ ROUND_11 D1-N2：此分支在当前调用链不可达——上方 move_legal(Some(st.turn))
        //   已校验 turn 合法且 src.side==turn，故 me 必合法。保留作防御（外部若绕过
        //   move_legal 直调 try_move 传脏子，仍有明确失败而非越界），不当活代码计。
        return Err(MoveError::IllegalTurn);
    }
    // 快照两侧 cell（避免后续改 st 字段时持 &st.cells 冲突）
    let src_cell = *src;
    let dst_cell = *dst;

    let ev = if dst_cell.is_empty() {
        // 空目标：互换（from←to=0，to←src）
        st.cells[to] = src_cell;
        st.cells[from] = Cell::empty();
        st.moves_since_eat += 1;
        Ev::Move
    } else if sr == RANK_BOMB || dr == RANK_BOMB {
        // 炸弹同归 —— RRULE-001：不再读 dst_side（见下方裁定注释）
        // ★ ROUND_39（用户裁决 R-04）+ ROUND_41（未翻零业务）：
        //   ① 已翻明军旗在 move_legal 已被拒（非法着法），不会走到这里；
        //   ② 未翻暗子（含暗旗）在 move_legal 已被拒（零业务），不会走到这里。
        //   故炸弹分支只处理"已翻明非旗"目标 → 双格清空、双方消失。
        st.cells[from] = Cell::empty();
        st.cells[to] = Cell::empty();
        st.moves_since_eat = 0;
        Ev::Bomb
    } else if dr == RANK_FLAG {
        // 吃旗
        if st.cfg[3] == 1 {
            // cfg3 开：扛旗即胜
            on_flag_capture(st, me);
            // ★ ROUND_52d 审计发现 2（防御）：`move_legal` 前置守卫（stage==Play && winner==None）
            //   保证 `on_flag_capture` 必置 Over；若未来改为"某种情况不置 Over"，此断言在
            //   debug 构建捕获——否则该分支会 `return Ok(Ev::Flag)` 且不改盘/不切 turn（部分状态）。
            debug_assert!(st.stage == Stage::Over);
            if st.stage == Stage::Over {
                st.cells[to] = src_cell;
                st.cells[from] = Cell::empty();
                st.total_moves += 1;
                st.moves_since_eat = 0;
                // ★ ROUND_52（P0）：切 turn——旧版漏切 → `terminal` 把 winner 误判为
                //   "轮到的方"（实际是"刚走的那方"赢了）→ negamax 扛旗评分反转
                //   （本该 MATE 成了 -MATE，AI 永远不扛旗）。
                st.turn = me.opposite();
            }
            return Ok(Ev::Flag);
        } else {
            // cfg3 关：走子正常收口，不判胜
            st.cells[to] = src_cell;
            st.cells[from] = Cell::empty();
            st.turn = me.opposite();
            st.total_moves += 1;
            st.moves_since_eat = 0;
            stalemate_after(st);
            return Ok(Ev::Flag);
        }
    } else if dr == RANK_MINE {
        // 地雷
        if sr == RANK_WORKER && st.cfg[2] == 1 {
            // 工兵挖雷（cfg2 开）：工兵留位，雷消失
            st.cells[to] = src_cell;
            st.cells[from] = Cell::empty();
            st.mines_cleared[me as usize] += 1;
            st.moves_since_eat = 0;
            Ev::Mine // 挖雷（码 EV_MINE=5，名级 Junqi.Move 与 EV_MOVE 同名不同码）
        } else {
            // 非工兵撞雷 或 cfg2 关：送死（雷不消失，无子被吃 → 不清零 moves_since_eat）
            st.cells[from] = Cell::empty();
            Ev::Dead
        }
    } else {
        // 普通吃子比较（rank 小=强）
        if sr < dr {
            // 大压小：src 吃 dst
            st.cells[to] = src_cell;
            st.cells[from] = Cell::empty();
            st.moves_since_eat = 0;
            Ev::Eat
        } else if sr > dr {
            // src 被吃
            st.cells[from] = Cell::empty();
            st.moves_since_eat = 0;
            Ev::Dead
        } else {
            // 同级互杀（双格清空，EV_EAT 非 BOMB——对齐原版事件名）
            st.cells[from] = Cell::empty();
            st.cells[to] = Cell::empty();
            st.moves_since_eat = 0;
            Ev::Eat
        }
    };

    // ★ ROUND_37（W-08）：维护"本局移动进入大本营"标记。
    //   源格若是大本营且子已移出 → 清标记（子离开大本营）；
    //   落点若是大本营 → 置标记（本步移动进入 → 此后冻结）。
    if is_base(cell_row(from) as i32, cell_col(from) as i32) {
        st.enter_base[from] = false;
    }
    if is_base(cell_row(to) as i32, cell_col(to) as i32) && !st.cells[to].is_empty() {
        st.enter_base[to] = true;
    }

    // 通用收口（非终局路径：切 turn + 计数 + 收口）
    if st.stage == Stage::Play {
        st.turn = me.opposite();
        st.total_moves += 1;
        stalemate_after(st);
    }
    Ok(ev)
}

/// ★ 触摸首点选中判定（抽成桌面可测纯函数，根治 jni.rs android-only 测试盲区）
/// 已翻己方子可选走；暗棋模式下未翻暗子只要可翻即选中（二次点同格 → flip）。
/// 旧 jni.rs 内联判定只认 `side==turn && revealed`，导致默认暗棋开局全 0xFF 未翻
/// → 首点永远选不中 → 翻棋链不可达 → 人类与 AI 双双死锁，对局根本无法开始（P0）。
pub fn can_select_for_touch(st: &State, cell: usize) -> bool {
    if cell >= N_CELLS || st.cells[cell].is_empty() {
        return false;
    }
    let c = &st.cells[cell];
    if c.side == st.turn && c.revealed {
        return true; // 己方已翻子：可选走子
    }
    if st.mode == MODE_FLIP && !c.revealed {
        return can_flip(st, cell); // 暗棋未翻子：可翻即可选（定色归翻子方）
    }
    false
}

/// 翻棋合法性（规格 §5.2 / SPEC_RULES §3.1：暗棋所有背面子含军旗/地雷均可翻）
pub fn can_flip(st: &State, idx: usize) -> bool {
    use crate::state::Stage;
    if idx >= N_CELLS || st.stage != Stage::Play {
        return false;
    }
    // ★ RRULE-003 修复：翻棋门只应在暗棋模式生效——与 can_select_for_touch:403
    //   （要求 MODE_FLIP）对齐，消除同模块两套翻棋门判定相左。明棋模式正常无未翻子
    //   （全 revealed=true），此门不影响正常对局/困毙扫描。
    if st.mode != crate::state::MODE_FLIP {
        return false;
    }
    let c = &st.cells[idx];
    if c.is_empty() || c.revealed {
        return false;
    }
    // ★ ROUND_52d（用户"只有一方翻棋"）：翻棋限**当前回合方半区**——ruleflip「轮流翻棋，
    //   每方翻自己的子」。旧实现无条件 true（任意子可翻含对方半区）→ 玩家翻对方半区子 =
    //   帮对方翻子（视觉"只有一方翻棋"）。半区固定色（random_flip_layout 蓝半区蓝子/红半区
    //   红子）下，翻自己半区必翻自己色。idx<30 = device row0-5 = 蓝半区；idx>=30 = 红半区。
    let half = if idx < N_CELLS / 2 { crate::state::SIDE_BLUE } else { crate::state::SIDE_RED };
    if half != st.turn {
        return false;
    }
    // ★ ROUND_40（用户裁决「暗棋只有翻棋后才有业务」+ 贴 ruleflip 原文）：
    //   **任意暗子可翻**（含首手），不按 side 过滤——首翻前所有子 side=UNKNOWN，
    //   本就没有己方/敌方概念（零业务）。翻出子按**暗藏色**（半区固定）定 side：
    //   暗藏色不随翻子方改变 → 两半区各恰 1 司令，任方不可能两司令。
    true
}

/// 翻棋执行（规格 §5：首翻定色 + revealed + 切 turn + 收口，不计步）
///
/// ★ ROUND_2-A 修正（P1，P2-02 缺口真闭合）：旧返回 `bool` → **事件码在规则层无法产出**，
///   `Ev::Flip` 只能在 jni 分发层 `cnt.record(Ev::Flip)` 产生（不可桌面断言）。
///   改为 `Option<Ev>`：成功 = `Some(Ev::Flip)`（规则层即产出事件码，与 jni 记录同源）、
///   不可翻 = `None`。副作用链「翻棋 → 事件码」由此可在规则层机械对拍（`evtest::dark_flip`）。
///   jni 仍按 `is_some()` 判断成功（语义不变），另把返回的 `Ev` 交给 `cnt.record`（单一真值源）。
pub fn flip(st: &mut State, idx: usize) -> Option<crate::state::Ev> {
    if !can_flip(st, idx) {
        return None;
    }
    // ★ ROUND_40：暗藏色按半区固定（未翻子不可移动，位置即原始半区）
    // ★ ROUND_45e（用户裁决"暗棋随机"）：未翻子 side 已有**预分配色**（random_flip_layout）
    //   则直接 reveal（颜色预分配，不靠半区）；兼容旧测试布局（side=UNKNOWN → 半区固定色）。
    let hidden = if st.cells[idx].side == SIDE_UNKNOWN {
        crate::state::State::hidden_side_of(idx)
    } else {
        st.cells[idx].side
    };
    {
        let c = &mut st.cells[idx];
        c.side = hidden; // 定为暗藏色/预分配色（翻棋后才"有业务"）
        c.revealed = true;
    }
    // ★ ROUND_40：首翻定双方阵营——先手方=翻出暗藏色，AI 方=反色（动态，不再硬编码红方）
    if st.ai_side == SIDE_UNKNOWN {
        st.ai_side = hidden.opposite();
        st.turn = st.ai_side; // 切到对手（人机=AI 方）行动
    } else {
        st.turn = st.turn.opposite();
    }
    stalemate_after(st); // 翻棋收口（和棋+困毙），不切计步（§4.2）
    Some(crate::state::Ev::Flip) // ★ ROUND_2-A：规则层产出事件码（与 jni cnt.record 同源）
}

/// 某方困毙（规格 §4.1：无子可动/可翻 → 该方负）
pub fn side_stalemated(st: &State, side: Side) -> bool {
    if !side_valid(side) || st.stage != Stage::Play {
        return false;
    }
    if matches!(st.winner, Winner::Blue | Winner::Red | Winner::Draw) {
        return false; // 已终局
    }
    // 还有未翻暗子可翻 → 未困毙
    // ★ 困毙"可翻"集合 = can_flip 集合（ROUND_20/21 修正后：暗棋所有背面子含军旗/地雷均可翻）。
    //   ROUND_22 D5-N2：加 mode 门——明棋 MODE_LAY 下 can_flip 恒 false（无翻子动作），
    //   脏档（MODE_LAY+未翻子）不能把未翻子算"还能翻"→ 否则 can_flip/can_sel/can_move 全 false
    //   却 stalemated=false = softlock。明棋正常无未翻子，此门只影响脏档。
    let can_flip_mode = st.mode == crate::state::MODE_FLIP;
    for c in st.cells.iter().enumerate() {
        // ★ ROUND_52d（用户"只有一方翻棋"）：困毙"可翻"集合限**该方半区**——半区固定色下
        //   每方只翻自己半区子，某方半区无未翻子才真困毙（旧任意未翻→未困毙，跨半区子误判
        //   为己方可翻）。can_flip 同口径（半区色 == 行动方）。
        if can_flip_mode
            && !c.1.is_empty()
            && !c.1.revealed
            && (if c.0 < N_CELLS / 2 { crate::state::SIDE_BLUE } else { crate::state::SIDE_RED }) == side
        {
            return false; // 暗棋该方半区有未翻子可翻 → 未困毙
        }
    }
    // 还有可动子（忽略回合扫描）→ 未困毙
    for f in 0..N_CELLS {
        let c = &st.cells[f];
        if c.is_empty() {
            continue;
        }
        let cr = rank_of(c);
        if cr == RANK_FLAG || cr == RANK_MINE {
            continue; // 旗/雷不可动
        }
        // 暗棋：源须已揭示 + 侧匹配（ROUND_45e：未翻零业务靠 revealed，不靠 side==0xFF）
        if !c.revealed {
            continue;
        }
        if c.side != side {
            continue;
        }
        for t in 0..N_CELLS {
            if move_legal_for_stalemate(st, f, t) {
                return false;
            }
        }
    }
    true
}

/// 困毙扫描专用：走子合法性（RRULE-006 命名修正：旧名 `_ignore_flip_gate` 误导——
///   实际并未跳过暗棋揭示门，而是直接复用 move_legal 的前置门判断"该方已翻子能否走"）
fn move_legal_for_stalemate(st: &State, from: usize, to: usize) -> bool {
    // 复用 move_legal 的回合忽略 + 暗棋源揭示门：move_legal 已含 `!src.revealed||side==0xFF→false`，
    // 困毙扫描需"已揭示己方子能否走"——直接调 move_legal(-1) 即可（前置门自动拦 0xFF/未翻）
    move_legal(st, from, to, None)
}

/// 某方仍有普通子（规格 §4.1：双方无普通子→Draw；存在性非可动性）
pub fn side_has_normal(st: &State, side: Side) -> bool {
    for c in st.cells.iter() {
        if c.is_empty() {
            continue;
        }
        // ★ ROUND_34：未翻暗子 = 潜在普通子，一律续局（不透视预设 rank——暗棋未翻子
        //   rank 保密，不能用它判雷/旗）。ROUND_45e：零业务靠 revealed。
        if !c.revealed {
            return true; // 未翻暗子：潜在普通子，续局
        }
        if c.side != side {
            continue;
        }
        let mut r = rank_of(c);
        // ★ RRULE-005 标注：rank_of（state.rs）已保证返回 rank ≤ RANK_TOP(12)，
        //   故下面 r > RANK_TOP 分支在正常路径恒假（红方 +0xc 编码在 rank_of 里已还原）。
        //   保留此分支作脏数据兜底 + C-faithful 对齐，勿误以为它处理常规红方 rank。
        if side == SIDE_RED && r > RANK_TOP {
            r = Rank(r.0 - 0x0c); // 红方 +0xc 归一（正常路径不可达，脏值兜底）
        }
        if r == RANK_MINE || r == RANK_FLAG {
            continue;
        }
        return true; // rank 1-10（含炸弹）= 普通子
    }
    false
}

/// 终局收口（规格 §4.1 / SPEC_RULES §3.4）
///
/// ★ ROUND_37 R-10 裁决（依据 = rulelay/ruleflip 原文**条款顺序**）：
///   「棋子被吃光、军旗被扛、**无棋可走都会被判负**。连续 70 步没有吃子，判和。
///     双方总步数达到 1000 步，判和。」——胜负句在和棋句**之前**。
///   故优先级：**困毙判负 > 和棋**。旧实现先判和再判困毙 → 同一手既达成困毙又到
///   70/1000 步时误判和棋（困毙方逃脱判负）。现按原文顺序反转。
fn stalemate_after(st: &mut State) {
    if st.stage != Stage::Play {
        return;
    }
    // ① 双方均无普通子 → Draw（R-08 特例优先）：
    //    从"杀光对方所有能移动的棋子则胜"推导——双方可动子都被杀光 → 谁也无法达成胜法。
    //    这是**双困毙特例**，必须先于单方困毙判定，否则"双方只剩雷/旗"会被判先手方负
    //    （而非和棋）——原版 R-08 判据钉死的正是这个结果。
    if !side_has_normal(st, SIDE_BLUE) && !side_has_normal(st, SIDE_RED) {
        on_draw(st);
        return;
    }
    // ② 困毙判负（原文胜负句）—— 当前方无棋可走 → 对方胜
    if side_stalemated(st, st.turn) {
        on_stalemate(st, st.turn);
        return;
    }
    // ③ 和棋（cfg0 开）：70 步无吃子 或 总 1000 步（原文和棋句，末位）
    if st.cfg[0] == 1 && (st.moves_since_eat >= crate::state::DRAW_MOVES_SINCE_EAT || st.total_moves >= crate::state::DRAW_TOTAL_MOVES) {
        on_draw(st);
    }
}

/// 和棋（规格 §4.1：winner=Draw, stage=Over）
/// ★ C 双守卫（B01-065/066）：stage!=PLAY 拒收 + winner!=NONE 拒收（防脏 winner 被覆盖/重复终局副作用）
pub fn on_draw(st: &mut State) {
    if st.stage != Stage::Play {
        return;
    }
    if !matches!(st.winner, Winner::None) {
        return;
    }
    st.winner = Winner::Draw;
    st.stage = Stage::Over;
}

/// 吃旗胜（规格 §4.1：攻方胜）
fn on_flag_capture(st: &mut State, me: Side) {
    if st.stage != Stage::Play {
        return; // 双终局叠加：stage 已 OVER 拒收（攻子入位不回滚）
    }
    // ★ ROUND_13 D5-N1：补 winner 双守卫（对齐 on_draw/on_stalemate）——
    //   脏档 stage=Play + winner 已决时，不得被扛旗覆盖已决胜负。
    if !matches!(st.winner, Winner::None) {
        return;
    }
    st.winner = winner_from_side(me);
    st.stage = Stage::Over;
}

/// 困毙（规格 §4.1：无棋可走方负，对方胜）
pub fn on_stalemate(st: &mut State, loser_side: Side) {
    // ★ F6: 对齐 C jq_on_stalemate 的 SIDE_VALID 守卫——Unknown 传入应拒绝而非误判红胜
    if !loser_side.is_valid() {
        return;
    }
    if st.stage != Stage::Play {
        return;
    }
    if !matches!(st.winner, Winner::None) {
        return;
    }
    st.winner = winner_from_side(loser_side.opposite());
    st.stage = Stage::Over;
}

// ---- 阵营→Winner 辅助（自由函数，跨模块不给 state::Winner 加 impl）----
fn winner_from_side(s: Side) -> Winner {
    if s == SIDE_BLUE {
        Winner::Blue
    } else {
        Winner::Red
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{MODE_FLIP, MODE_LAY};

    /// ★ ROUND_86 D5-01/D5-02 P1 回归：脏档 stage=Play+winner 已决时，
    ///   炸弹/吃旗分支不得先改盘后判守卫（先清格→胜负不更新 / on_flag_capture
    ///   提前 return→棋子不落盘）。修在 move_legal 入口前置终局守卫。
    #[test]
    fn decided_winner_rejects_move_even_in_play_stage() {
        let mut st = crate::gametest::make_default_layout();
        st.stage = Stage::Play;
        st.winner = crate::state::Winner::Red; // 脏档：Play 态却已决胜负
        let before = st.clone();
        // 任取一对合法走子，均应被拒（终局守卫前置）
        let mut tried = 0;
        for from in 0..N_CELLS {
            for to in 0..N_CELLS {
                if move_legal(&st, from, to, Some(st.turn)) { tried += 1; }
                if try_move(&mut st, from, to).is_ok() {
                    panic!("已决胜负脏档不得走子（from={} to={}）", from, to);
                }
            }
        }
        assert_eq!(tried, 0, "终局守卫必须前置到 move_legal，脏档无任何合法着法");
        assert!(st.cells.iter().zip(before.cells.iter()).all(|(a, b)|
            a.rank == b.rank && a.side == b.side && a.revealed == b.revealed),
            "被拒动作不得改盘");
    }

    /// ★ P0 回归：默认暗棋开局全 0xFF 未翻，首点必须可选→二次点翻棋。
    ///   旧 jni.rs 内联选中门（side==turn && revealed）使暗子永远选不中 → 对局死锁；
    ///   该逻辑在 android-only 文件里，桌面测试此前完全覆盖不到（结构性盲区）。
    #[test]
    fn touch_select_dark_chess_first_flip() {
        let st = crate::gametest::make_flip_layout();
        assert_eq!(st.mode, MODE_FLIP, "默认应暗棋开局");
        let mut can_flip_n = 0;
        for i in 0..N_CELLS {
            if st.cells[i].is_empty() { continue; }
            if can_flip(&st, i) {
                assert!(can_select_for_touch(&st, i), "可翻暗子 cell{} 首点应可选", i);
                can_flip_n += 1;
            }
        }
        // ★ ROUND_34：暗棋只翻**己方**暗子（蓝方 turn=BLUE → 蓝半区可翻，红半区不可翻）
        assert!(can_flip_n >= 20, "暗棋开局己方可翻子数 {}", can_flip_n);
        // 选中→翻棋链真执行（绕开 android-only 的 G_SEL，验证规则层可达）
        let first = (0..N_CELLS).find(|&i| can_flip(&st, i)).unwrap();
        let mut s = st.clone();
        assert!(can_select_for_touch(&s, first));
        assert!(flip(&mut s, first).is_some(), "首点选中后翻棋应成功");
        assert_eq!(s.turn, SIDE_RED, "翻后切红方（AI/对手应着）");
        // 明棋未翻子（非暗棋模式）不应被当暗子选中
        let mut ming = setup_ming();
        ming.mode = MODE_LAY;
        assert!(!can_select_for_touch(&ming, 25 + 1), "明棋空/敌格不应可选");
    }

    /// 构造明棋简单盘（蓝 1 子 (5,0)=idx25 rank3，红 1 子 (6,0)=idx30 rank8）
    fn setup_ming() -> State {
        let mut s = State::new();
        s.mode = MODE_LAY; // 明棋
        s.cfg = [1, 1, 1, 1, 0]; // 暗棋门槛关（明棋场景）
        // 蓝 (5,0)=idx25 rank3 revealed=1 side=BLUE
        s.cells[25] = Cell { rank: Rank(3), side: SIDE_BLUE, revealed: true };
        // 红 (6,0)=idx30 rank8 revealed=1 side=RED
        s.cells[30] = Cell { rank: Rank(8), side: SIDE_RED, revealed: true };
        s.turn = SIDE_BLUE;
        s
    }

    // §3 相邻一步合法（同列相邻）
    #[test]
    fn move_legal_adjacent() {
        let mut s = setup_ming();
        s.turn = SIDE_RED;
        // 红 (6,0)=30 → 空 (7,0)=35 相邻一步
        assert!(can_move(&s, 30, 35), "红 30→35 相邻合法");
    }

    // §3 回合不符拒（蓝回合走红子）
    #[test]
    fn move_legal_turn_gate() {
        let mut s = setup_ming();
        s.turn = SIDE_BLUE;
        // 蓝回合走红子 30 → 拒
        assert!(!can_move(&s, 30, 35), "蓝回合走红子拒");
    }

    // §4 吃子（蓝 rank3 吃红 rank8，30 格）
    #[test]
    fn settle_eat() {
        let mut s = setup_ming();
        s.turn = SIDE_BLUE;
        // 蓝 25(rank3) → 红 30(rank8)：相邻 25(5,0)→? 30(6,0) 同列相邻一步
        let ev = try_move(&mut s, 25, 30).unwrap();
        assert_eq!(ev, Ev::Eat, "rank3 吃 rank8 = EV_EAT");
        assert_eq!(s.cells[30].rank, Rank(3), "吃子后蓝子落 30");
        assert!(s.cells[25].is_empty(), "源格清空");
        assert_eq!(s.turn, SIDE_RED, "切到红方");
    }

    /// ★ 2026-11-25 G5 FAIL 回归测试（真机 endtest 钩子假 FAIL 根因）。
/// 钩子旧版 clone 生产 state 做 probe，而设备 60 局/终局测试会把生产 state 推到
/// stage=Over → on_draw 早退 → 假 FAIL。修法 = 钩子自带受控前置条件。
/// 本测试钉死三段语义各有独立意义（非恒真）：转换 / 幂等 / 已决胜负不覆盖。
#[test]
fn on_draw_three_stage_guard() {
    use crate::state::{Stage, Winner};
    let mut s = State::new();
    s.stage = Stage::Play;
    s.winner = Winner::None;

    // ① Play/None → Draw/Over
    on_draw(&mut s);
    assert_eq!(s.winner, Winner::Draw, "和棋转换应置 Draw");
    assert_eq!(s.stage, Stage::Over, "和棋转换应置 Over");

    // ② 终局后重复调用不改状态
    on_draw(&mut s);
    assert_eq!(s.winner, Winner::Draw, "重复 on_draw 不得改 winner");
    assert_eq!(s.stage, Stage::Over, "重复 on_draw 不得改 stage");

    // ③ 已决出胜负（蓝胜）的终局不得被 on_draw 覆盖成 Draw
    s.winner = Winner::Blue;
    on_draw(&mut s);
    assert_eq!(s.winner, Winner::Blue, "已决胜负不得被和棋覆盖");
    assert_eq!(s.stage, Stage::Over, "已决胜负的 stage 应保持 Over");
}

/// ★ ROUND_24 D5-N1 回归测试（ROUND_23 info-leak 修复的同型残留）。
/// 大本营第二道门曾直接 `rank_of(dst)` 且无 `dst.revealed`：未翻普通子不可撞、
/// 未翻雷/旗可撞 → 玩家凭"能否点动"反推大本营暗子兵种。
/// 修后：未翻暗子一律跳过此门（三种 rank 同结果）；已翻明普通子仍受安全岛门限制。
#[test]
fn base_gate_does_not_peek_hidden_rank() {
    use crate::state::{MODE_FLIP, RANK_FLAG, RANK_MINE};
    let mk = |dr: Rank, revealed: bool| -> State {
        let mut s = State::new();
        s.mode = MODE_FLIP;
        s.cfg = [1, 1, 1, 1, 1];
        s.turn = SIDE_BLUE;
        // 源 cell6=(1,1) 蓝方已翻子；目标 cell1=(0,1) 是大本营
        s.cells[6] = Cell { rank: Rank(5), side: SIDE_BLUE, revealed: true };
        s.cells[1] = Cell { rank: dr, side: SIDE_RED, revealed };
        s
    };

    // ★ ROUND_41（用户裁决）：未翻暗子零业务——大本营未翻暗子同样不可攻（只能翻）。
    //   旧版"可撞"会泄露 info（玩家凭能否点动反推兵种），现一律拒，彻底防反推。
    for dr in [Rank(5), RANK_MINE, RANK_FLAG] {
        let s = mk(dr, false);
        assert!(!can_move(&s, 6, 1),
            "未翻大本营暗子(rank={:?})不可攻（零业务，仅可翻，防 info-leak）", dr);
    }

    // 已翻明普通子仍受 cfg4 安全岛门限制（修 info-leak 不能顺手放开原规则）
    let s = mk(Rank(5), true);
    assert!(!can_move(&s, 6, 1), "已翻明普通子在大本营应仍被安全岛门拒绝");
}

/// ★ 2026-11-25 用户"连长凭空消失"同归反馈判据回归测试。
    /// 打点规则：`吃子完成后 st.cells[to].is_empty()` ⟺ 炸弹同归 / 同级互杀。
    /// 逐分支实锤，防将来改规则引擎后判据失效（例如大压小吃被改成也清空落点，
    /// 那样玩家会看到莫名其妙的两格反馈）。
    #[test]
    fn mutual_destruction_leaves_target_empty() {
        // 复用 setup_ming 的同列相邻格：25(蓝方源) → 30(红方目标)
        let mk = |sr: Rank, dr: Rank| -> State {
            let mut s = setup_ming();
            s.cells[25] = Cell { rank: sr, side: SIDE_BLUE, revealed: true };
            s.cells[30] = Cell { rank: dr, side: SIDE_RED, revealed: true };
            s.turn = SIDE_BLUE;
            s
        };

        // ① 大压小吃：落点被吃子方占据（非空）→ 不该触发同归反馈
        let mut s = mk(Rank(3), Rank(8));
        assert_eq!(try_move(&mut s, 25, 30).unwrap(), Ev::Eat);
        assert!(!s.cells[30].is_empty(), "大压小吃：落点应有吃子方落位");

        // ② 送死（src 被吃）：落点保留对方子（非空）→ 不该触发
        let mut s = mk(Rank(8), Rank(3));
        assert_eq!(try_move(&mut s, 25, 30).unwrap(), Ev::Dead);
        assert!(!s.cells[30].is_empty(), "送死：落点敌子应保留");

        // ③ 同级互杀：两格全空 → 触发同归反馈
        let mut s = mk(Rank(5), Rank(5));
        assert_eq!(try_move(&mut s, 25, 30).unwrap(), Ev::Eat);
        assert!(s.cells[30].is_empty(), "同级互杀：落点必须为空（同归判据）");
        assert!(s.cells[25].is_empty(), "同级互杀：起点必须为空（同归判据）");

        // ④ 炸弹同归：两格全空 → 触发同归反馈
        let mut s = mk(RANK_BOMB, Rank(8));
        assert_eq!(try_move(&mut s, 25, 30).unwrap(), Ev::Bomb);
        assert!(s.cells[30].is_empty(), "炸弹同归：落点必须为空（同归判据）");
        assert!(s.cells[25].is_empty(), "炸弹同归：起点必须为空（同归判据）");
    }

    // §4 同级互杀（双格清空，EV_EAT 非 BOMB）
    #[test]
    fn settle_tie() {
        let mut s = State::new();
        s.mode = MODE_LAY;
        s.cfg[4] = 0;
        s.cells[25] = Cell { rank: Rank(5), side: SIDE_BLUE, revealed: true };
        s.cells[30] = Cell { rank: Rank(5), side: SIDE_RED, revealed: true };
        s.turn = SIDE_BLUE;
        let ev = try_move(&mut s, 25, 30).unwrap();
        assert_eq!(ev, Ev::Eat, "同级互杀 = EV_EAT（非 BOMB）");
        assert!(s.cells[25].is_empty() && s.cells[30].is_empty(), "双格清空");
    }

    // §4 炸弹同归（EV_BOMB，双格清空）
    #[test]
    fn settle_bomb() {
        let mut s = State::new();
        s.mode = MODE_LAY;
        s.cfg[4] = 0;
        s.cells[25] = Cell { rank: RANK_BOMB, side: SIDE_BLUE, revealed: true };
        s.cells[30] = Cell { rank: Rank(5), side: SIDE_RED, revealed: true };
        s.turn = SIDE_BLUE;
        let ev = try_move(&mut s, 25, 30).unwrap();
        assert_eq!(ev, Ev::Bomb, "炸弹同归 = EV_BOMB");
        assert!(s.cells[25].is_empty() && s.cells[30].is_empty());
    }

    // ★ ROUND_39（用户裁决 R-04）：旗不允许被撞毁 —— 炸弹撞军旗为非法着法。
    #[test]
    fn bomb_cannot_destroy_flag() {
        let mut s = State::new();
        s.mode = MODE_LAY;
        s.cfg[4] = 0; // 明棋
        s.cfg[3] = 1;
        s.cells[25] = Cell { rank: RANK_BOMB, side: SIDE_BLUE, revealed: true };
        s.cells[30] = Cell { rank: RANK_FLAG, side: SIDE_RED, revealed: true };
        s.turn = SIDE_BLUE;
        // ① move_legal 拒炸旗
        assert!(!can_move(&s, 25, 30), "炸弹撞军旗必须被拒（旗不可被撞毁）");
        assert!(try_move(&mut s, 25, 30).is_err(), "非法着法 try_move 必须 Err");
        // ② 双方子仍在（旗未被毁）
        assert!(!s.cells[25].is_empty() && !s.cells[30].is_empty(), "拒着法不改盘");
        // ③ 普通子扛旗不受影响
        s.cells[25] = Cell { rank: Rank(3), side: SIDE_BLUE, revealed: true };
        assert!(can_move(&s, 25, 30), "普通子扛旗仍合法");
    }

    // §4.1 吃旗胜（cfg3 开：扛旗即胜，stage=Over）
    #[test]
    fn flag_capture_win() {
        let mut s = State::new();
        s.mode = MODE_LAY;
        s.cfg[4] = 0; // 暗棋门槛关（明棋任意子可扛旗）
        s.cfg[3] = 1; // 吃旗开关开
        s.cells[25] = Cell { rank: Rank(2), side: SIDE_BLUE, revealed: true };
        s.cells[30] = Cell { rank: RANK_FLAG, side: SIDE_RED, revealed: true };
        s.turn = SIDE_BLUE;
        let ev = try_move(&mut s, 25, 30).unwrap();
        assert_eq!(ev, Ev::Flag);
        assert_eq!(s.stage, crate::state::Stage::Over, "cfg3 开扛旗终局");
        assert_eq!(s.winner, Winner::Blue, "蓝方扛旗胜");
        // ★ ROUND_52d 审计发现 4：turn 契约钉死（扛旗后 turn 已切到负方，与困毙一致）。
        //   该契约是 terminal 判胜方向（winner_of(turn)）的前提；只有 stage/winner 断言
        //   会让"turn 漏切"滑过（此前仅 ai_pick_captures_flag_in_open_mode 间接覆盖）。
        assert_eq!(s.turn, SIDE_RED, "扛旗后 turn 切到负方（红）");
    }

    // §5 翻棋（★ ROUND_40：暗子 UNKNOWN → 翻出按暗藏色定色 + revealed）
    #[test]
    fn flip_0xff_fix_side() {
        let mut s = State::new();
        s.mode = MODE_FLIP;
        s.cfg[4] = 1;
        s.cells[25] = Cell { rank: Rank(3), side: SIDE_UNKNOWN, revealed: false };
        s.turn = SIDE_BLUE;
        assert!(can_flip(&s, 25), "未翻暗子可翻（任意暗子可先翻）");
        assert!(flip(&mut s, 25).is_some());
        assert_eq!(s.cells[25].side, SIDE_BLUE, "翻出按暗藏色定蓝（cell25 蓝半区）");
        assert!(s.cells[25].revealed);
        assert_eq!(s.ai_side, SIDE_RED, "首翻蓝 → AI 持反色红");
        assert_eq!(s.turn, SIDE_RED, "翻棋切回合");
    }

    // ★ ROUND_52d 续（用户"只有一方翻棋"实锤）：暗棋**每方翻自己的子**——翻棋限当前回合方
    //   半区 + 布局半区固定色。旧实现：random_flip_layout 全盘洗牌（色随机跨半区）+ can_flip
    //   无条件 true（任意子可翻含对方半区）→ 玩家翻自己半区翻出对方色 = 帮对方翻子（视觉
    //   "只有一方翻棋"），违背 ruleflip「轮流翻棋每方翻自己的子」。
    //   突变实验（判据真假唯一客观口径）：删 can_flip 半区限制 → 本测试 FAIL（③④）；
    //   回退 random_flip_layout 全盘洗牌 → 本测试 FAIL（①）。
    #[test]
    fn flip_restricted_to_own_half_each_side() {
        use crate::state::{SIDE_RED, SIDE_BLUE};
        // ① 布局半区固定色：蓝半区（cell0-29）全蓝子、红半区（cell30-59）全红子
        let st = State::random_flip_layout(7);
        for (i, c) in st.cells.iter().enumerate() {
            if c.is_empty() { continue; }
            let expect = if i < N_CELLS / 2 { SIDE_BLUE } else { SIDE_RED };
            assert_eq!(c.side, expect, "半区固定色违反：cell{} 应 {:?} 实 {:?}", i, expect, c.side);
            assert!(!c.revealed, "布局期子应全未翻");
        }
        // ② 蓝方回合：仅蓝半区可翻
        let mut s = State::random_flip_layout(7);
        s.stage = Stage::Play;
        s.turn = SIDE_BLUE;
        assert!(can_flip(&s, 25), "蓝方回合蓝半区暗子可翻");
        assert!(!can_flip(&s, 35), "蓝方回合红半区暗子不可翻（每方翻自己的子）");
        // ③ 红方回合：仅红半区可翻
        s.turn = SIDE_RED;
        assert!(!can_flip(&s, 25), "红方回合蓝半区暗子不可翻");
        assert!(can_flip(&s, 35), "红方回合红半区暗子可翻");
        // ④ 困毙"可翻"集合限半区：蓝方半区无未翻子 + 无可动子（仅地雷）→ 困毙；
        //   红方半区有未翻子 → 红方仍可翻（未困毙）。旧实现把红半区未翻子也算蓝方可翻 →
        //   蓝方永困毙不了（bug）。
        let mut t = State::new();
        t.mode = MODE_FLIP;
        t.cfg = [1, 1, 1, 1, 1];
        t.stage = Stage::Play;
        t.turn = SIDE_BLUE;
        t.winner = Winner::None;
        t.cells[0] = Cell { rank: RANK_MINE, side: SIDE_BLUE, revealed: true }; // 蓝方仅不可动地雷
        t.cells[30] = Cell { rank: Rank(9), side: SIDE_RED, revealed: false }; // 红方未翻子
        assert!(side_stalemated(&t, SIDE_BLUE), "蓝半区无未翻子 + 蓝方无可动 → 蓝方困毙");
        assert!(!side_stalemated(&t, SIDE_RED), "红半区仍有未翻子 → 红方未困毙");
    }

    // ★ ROUND_40：首翻前 AI 不介入（无阵营业务）→ 首翻后动态 ai_side 介入 → 轮转退出
    #[test]
    fn ai_reply_gate_follows_first_flip_dynamic_side() {
        let mut s = crate::gametest::make_flip_layout();
        assert!(!crate::ai::ai_enabled(&s, true), "首翻前 ai_side=UNKNOWN → AI 不介入");
        assert!(flip(&mut s, 24).is_some(), "首手翻蓝半区 → 先手蓝、AI 红（ROUND_52d 续限半区）");
        assert!(crate::ai::ai_enabled(&s, true), "首翻后 turn=ai_side → AI 应介入");
        assert!(flip(&mut s, 35).is_some(), "AI 翻红半区");
        assert!(!crate::ai::ai_enabled(&s, true), "回到玩家回合 → AI 不介入");
    }

    // ★ ROUND_42（用户"有没有日志记录每个子怎么死的"）：死亡明细纯函数
    #[test]
    fn death_detail_reports_victim_and_attacker() {
        let mut before = State::new();
        before.mode = MODE_LAY; before.cfg = [1, 1, 1, 1, 0]; before.turn = SIDE_BLUE;
        for c in before.cells.iter_mut() { *c = Cell::empty(); }
        before.cells[25] = Cell { rank: Rank(3), side: SIDE_BLUE, revealed: true }; // 蓝师长
        before.cells[30] = Cell { rank: Rank(8), side: SIDE_RED, revealed: true };  // 红排长
        let mut st = before.clone();
        st.cells[25] = Cell::empty();
        st.cells[30] = before.cells[25]; // 吃子后：攻方落位、受害 GONE
        let d = death_detail(&before, &st, 25, 30, Ev::Eat).expect("吃子应有死亡明细");
        assert!(d.contains("attacker=Blue") && d.contains("rank3") && d.contains("cell25"),
            "应含攻方阵营/rank/格位：{d}");
        assert!(d.contains("victim=Red") && d.contains("rank8") && d.contains("cell30"),
            "应含受害阵营/rank/格位：{d}");
        assert!(d.contains("victim=GONE"), "受害被吃应 GONE：{d}");
        // 非捕获（空移）→ None
        let mut st2 = before.clone();
        st2.cells[25] = Cell::empty();
        st2.cells[26] = before.cells[25];
        assert!(death_detail(&before, &st2, 25, 26, Ev::Move).is_none(), "空移无死亡");
    }

    // ★ ROUND_43 行为维度拆分（PIPELINE §四.4）：每个可观察行为 = 独立判据。
    //   旧版把 4 行为塞进 1 个组合判据 → spec_trace 只查判据存在，行为漏测不报。
    //   现拆成 8 个行为级判据（工兵 4 + 非工兵 4），W-12/W-14 判据列逐一锚定。
    fn probe_clear(s: &mut State, mode: u8, cfg: [u8; 5], turn: Side) {
        s.mode = mode; s.cfg = cfg; s.turn = turn;
        for c in s.cells.iter_mut() { *c = Cell::empty(); }
    }

    /// 非工兵【行为：直线滑行吃已翻敌子】（远距离吃子）
    #[test]
    fn non_engineer_slide_capture() {
        let mut s = State::new();
        probe_clear(&mut s, MODE_LAY, [1, 1, 1, 1, 0], SIDE_BLUE);
        s.cells[cell_index(5, 0)] = Cell { rank: Rank(5), side: SIDE_BLUE, revealed: true };
        s.cells[cell_index(5, 3)] = Cell { rank: Rank(8), side: SIDE_RED, revealed: true };
        assert!(can_move(&s, cell_index(5, 0), cell_index(5, 3)),
            "非工兵应能沿 row5 铁路滑行吃远处敌子");
        let ev = try_move(&mut s, cell_index(5, 0), cell_index(5, 3)).unwrap();
        assert_eq!(ev, Ev::Eat, "非工兵滑行吃=EV_EAT");
        assert!(s.cells[cell_index(5, 0)].is_empty());
        assert_eq!(rank_of(&s.cells[cell_index(5, 3)]), Rank(5), "非工兵落位");
    }

    /// 非工兵【行为：直线滑行走空格】（远距离走子，非吃）
    #[test]
    fn non_engineer_slide_empty() {
        let mut s = State::new();
        probe_clear(&mut s, MODE_LAY, [1, 1, 1, 1, 0], SIDE_BLUE);
        s.cells[cell_index(5, 0)] = Cell { rank: Rank(5), side: SIDE_BLUE, revealed: true };
        assert!(can_move(&s, cell_index(5, 0), cell_index(5, 4)), "非工兵滑行走空格");
    }

    /// 非工兵【行为：中途有子阻断滑行】（不能穿子）
    #[test]
    fn non_engineer_slide_blocked() {
        let mut s = State::new();
        probe_clear(&mut s, MODE_LAY, [1, 1, 1, 1, 0], SIDE_BLUE);
        s.cells[cell_index(5, 0)] = Cell { rank: Rank(5), side: SIDE_BLUE, revealed: true };
        s.cells[cell_index(5, 2)] = Cell { rank: Rank(7), side: SIDE_RED, revealed: true };
        assert!(!can_move(&s, cell_index(5, 0), cell_index(5, 4)), "中途有子阻断滑行");
    }

    /// 非工兵【行为：不可拐弯】（只能直走）
    #[test]
    fn non_engineer_no_turn() {
        let mut s = State::new();
        probe_clear(&mut s, MODE_LAY, [1, 1, 1, 1, 0], SIDE_BLUE);
        s.cells[cell_index(5, 0)] = Cell { rank: Rank(5), side: SIDE_BLUE, revealed: true };
        s.cells[cell_index(5, 3)] = Cell { rank: Rank(8), side: SIDE_RED, revealed: true };
        assert!(!can_move(&s, cell_index(5, 0), cell_index(3, 2)), "非工兵不可拐弯");
    }

    /// 工兵【行为：沿铁路滑行飞挖已翻敌雷】（工兵核心价值）
    #[test]
    fn engineer_slide_capture_mine() {
        let mut s = State::new();
        probe_clear(&mut s, MODE_FLIP, [1, 1, 1, 1, 1], SIDE_BLUE);
        s.cells[cell_index(5, 0)] = Cell { rank: RANK_WORKER, side: SIDE_BLUE, revealed: true };
        s.cells[cell_index(5, 3)] = Cell { rank: RANK_MINE, side: SIDE_RED, revealed: true };
        assert!(can_move(&s, cell_index(5, 0), cell_index(5, 3)),
            "工兵应能沿铁路滑行吃已翻敌雷");
        let ev = try_move(&mut s, cell_index(5, 0), cell_index(5, 3)).unwrap();
        assert_eq!(ev, Ev::Mine, "工兵滑行飞挖雷=EV_MINE");
        assert!(s.cells[cell_index(5, 0)].is_empty(), "工兵源清空");
        assert_eq!(rank_of(&s.cells[cell_index(5, 3)]), RANK_WORKER, "工兵落位挖雷");
    }

    /// 工兵【行为：沿铁路滑行飞扛已翻敌旗】（挖满 3 雷后）
    #[test]
    fn engineer_slide_capture_flag() {
        let mut s = State::new();
        probe_clear(&mut s, MODE_FLIP, [1, 1, 1, 1, 1], SIDE_BLUE);
        s.mines_cleared[SIDE_BLUE as usize] = 3;
        s.cells[cell_index(5, 0)] = Cell { rank: RANK_WORKER, side: SIDE_BLUE, revealed: true };
        s.cells[cell_index(5, 3)] = Cell { rank: RANK_FLAG, side: SIDE_RED, revealed: true };
        assert!(can_move(&s, cell_index(5, 0), cell_index(5, 3)), "工兵滑行飞扛已翻旗");
        assert_eq!(try_move(&mut s, cell_index(5, 0), cell_index(5, 3)).unwrap(), Ev::Flag);
        assert_eq!(s.winner, Winner::Blue, "飞扛旗终局胜");
    }

    /// 工兵【行为：不可滑行吃未翻暗子】（ROUND_41 零业务）
    #[test]
    fn engineer_slide_unrevealed_rejected() {
        let mut s = State::new();
        probe_clear(&mut s, MODE_FLIP, [1, 1, 1, 1, 1], SIDE_BLUE);
        s.cells[cell_index(5, 0)] = Cell { rank: RANK_WORKER, side: SIDE_BLUE, revealed: true };
        s.cells[cell_index(5, 3)] = Cell { rank: RANK_MINE, side: SIDE_UNKNOWN, revealed: false };
        assert!(!can_move(&s, cell_index(5, 0), cell_index(5, 3)), "工兵不可滑行吃未翻暗子");
    }

    /// 工兵【行为：沿铁路滑行到空格】（非吃）
    #[test]
    fn engineer_slide_empty() {
        let mut s = State::new();
        probe_clear(&mut s, MODE_FLIP, [1, 1, 1, 1, 1], SIDE_BLUE);
        s.cells[cell_index(5, 0)] = Cell { rank: RANK_WORKER, side: SIDE_BLUE, revealed: true };
        assert!(can_move(&s, cell_index(5, 0), cell_index(5, 4)), "工兵滑行走空格");
    }

    /// 工兵【行为：中途被阻断】（★ ROUND_2 语义覆盖缺口，B-03/W-12）
    ///   滑行**不得穿过**中途棋子：落在己方阻断子上被拒（穿过被拒），
    ///   阻断子**前**邻格仍可达（滑行到阻断子前停下）。
    #[test]
    fn engineer_slide_blocked_by_intermediate_own_piece() {
        let mut s = State::new();
        probe_clear(&mut s, MODE_FLIP, [1, 1, 1, 1, 1], SIDE_BLUE);
        s.cells[cell_index(5, 0)] = Cell { rank: RANK_WORKER, side: SIDE_BLUE, revealed: true };
        s.cells[cell_index(5, 2)] = Cell { rank: Rank(3), side: SIDE_BLUE, revealed: true }; // 己方阻断子
        assert!(!can_move(&s, cell_index(5, 0), cell_index(5, 2)),
            "工兵不可滑行落在己方阻断子上（穿过被拒）");
        assert!(can_move(&s, cell_index(5, 0), cell_index(5, 1)),
            "工兵可滑行到阻断子前邻格（中途停下）");
    }

    /// 暗棋【行为：非工兵不可扛旗】（★ ROUND_2 语义覆盖缺口，M-04）
    ///   M-04 仅暗棋：`sr==WORKER` 才可扛旗；rank3 非工兵即使挖满 3 雷也拒。
    #[test]
    fn dark_non_engineer_cannot_capture_flag() {
        let mut s = State::new();
        probe_clear(&mut s, MODE_FLIP, [1, 1, 1, 1, 1], SIDE_BLUE);
        s.mines_cleared[SIDE_BLUE as usize] = 3; // 挖满 3 雷，仍拒（非工兵）
        s.cells[cell_index(5, 0)] = Cell { rank: Rank(3), side: SIDE_BLUE, revealed: true };
        s.cells[cell_index(5, 1)] = Cell { rank: RANK_FLAG, side: SIDE_RED, revealed: true };
        assert!(!can_move(&s, cell_index(5, 0), cell_index(5, 1)),
            "暗棋非工兵（rank3）不可扛旗（仅工兵）");
    }

    /// 暗棋【行为：挖雷<3 拒扛旗】（★ ROUND_2 语义覆盖缺口，M-05/W-07）
    ///   M-05/W-07 门 `mines_cleared>=3`：工兵挖雷 2/3 时仍拒扛旗（正例=3/3 可扛，已有）。
    #[test]
    fn dark_engineer_cannot_capture_flag_before_3_mines() {
        let mut s = State::new();
        probe_clear(&mut s, MODE_FLIP, [1, 1, 1, 1, 1], SIDE_BLUE);
        s.mines_cleared[SIDE_BLUE as usize] = 2; // < 3
        s.cells[cell_index(5, 0)] = Cell { rank: RANK_WORKER, side: SIDE_BLUE, revealed: true };
        s.cells[cell_index(5, 1)] = Cell { rank: RANK_FLAG, side: SIDE_RED, revealed: true };
        assert!(!can_move(&s, cell_index(5, 0), cell_index(5, 1)),
            "工兵挖雷<3 时不可扛旗（门 mines_cleared>=3）");
    }

    // ★ ROUND_41（用户裁决「未翻暗子只能翻成明子才有业务」）：未翻暗子零业务
    #[test]
    fn unflipped_piece_zero_business_only_flip() {
        let mut s = crate::gametest::make_flip_layout();
        // 找一个已翻/未翻相邻对：先翻 cell24（蓝半区，turn=BLUE 首翻），AI 红方再翻 cell35，
        //   造出已翻子（ROUND_52d 续：翻棋限当前回合方半区）
        assert!(flip(&mut s, 24).is_some());
        assert!(flip(&mut s, 35).is_some());
        // 找一个蓝半区未翻子（零业务）与一个蓝方**非大本营**已翻子相邻
        let mut unflipped = None;
        let mut revealed_blue = None;
        for i in 0..N_CELLS {
            let c = &s.cells[i];
            if c.is_empty() { continue; }
            if !c.revealed && unflipped.is_none() { unflipped = Some(i); }
            // ★ ROUND_46：大本营源已获"可撞未翻"例外（出营裁决），② 只验非大本营源。
            if c.revealed && c.side == SIDE_BLUE
                && !is_base(cell_row(i) as i32, cell_col(i) as i32)
                && revealed_blue.is_none() { revealed_blue = Some(i); }
        }
        let u = unflipped.expect("应有未翻暗子");
        // ① 未翻暗子不能走（作为源）——任意合法走子目标都拒
        for t in 0..N_CELLS {
            if t != u && !s.cells[t].is_empty() { continue; }
            assert!(!can_move(&s, u, t), "未翻暗子不能走（源侧零业务）");
        }
        // ② 未翻暗子不可被攻（作为目标）——已翻**非大本营**蓝子撞它被拒
        if let Some(rb) = revealed_blue {
            assert!(!can_move(&s, rb, u), "已翻子不可攻未翻暗子（目标零业务）");
            assert!(try_move(&mut s, rb, u).is_err(), "撞未翻暗子必须 Err");
        }
        // ③ 未翻暗子唯一业务 = 可翻
        assert!(can_flip(&s, u), "未翻暗子可翻（唯一业务）");
    }

    // ★ ROUND_46（用户裁决「大本营也是营，可以出营」，2026-11-30）：
    //   大本营翻出子可撞未翻暗子出营（翻开按 rank 结算）；非大本营源维持 ROUND_41。
    #[test]
    fn base_piece_can_leave_via_face_down_collision() {
        // 清空全格只摆所需子（确定性）——base(0,1)=1 大本营 / (1,1)=6 相邻 / (2,1)=11 / (3,1)=16
        let mut s = crate::gametest::make_flip_layout();
        s.stage = Stage::Play;
        s.turn = SIDE_BLUE;
        s.winner = Winner::None;
        s.ai_side = SIDE_RED;
        for c in s.cells.iter_mut() { *c = Cell::empty(); }
        s.cells[1] = Cell { rank: Rank(8), side: SIDE_BLUE, revealed: true };  // 大本营蓝排长（已翻）
        s.cells[6] = Cell { rank: Rank(9), side: SIDE_RED, revealed: false };  // 相邻未翻红工兵（弱，可被吃）
        s.cells[11] = Cell { rank: Rank(8), side: SIDE_BLUE, revealed: true }; // 非大本营蓝排长（已翻）
        s.cells[16] = Cell { rank: Rank(6), side: SIDE_RED, revealed: false }; // 相邻未翻红连长

        // ① 非大本营源：维持 ROUND_41（未翻目标恒拒）——先测（不修改状态）
        assert!(!can_move(&s, 11, 16), "非大本营源不可攻未翻（ROUND_41 保留）");
        assert!(try_move(&mut s, 11, 16).is_err(), "非大本营撞未翻必须 Err");

        // ② 大本营源：可撞未翻（can_move true）→ 出营吃子（排长 8 吃工兵 9 = Eat）
        assert!(can_move(&s, 1, 6), "大本营翻出子可撞未翻暗子（出营）");
        let ev = try_move(&mut s, 1, 6).expect("大本营出营吃子应成功");
        assert_eq!(ev, Ev::Eat, "排长吃工兵 = Eat");
        assert!(s.cells[1].is_empty(), "大本营原格已空（子出营）");
        assert_eq!(s.cells[6].rank, Rank(8), "排长落位");
        assert!(s.cells[6].revealed, "目标已翻明");
        assert_eq!(s.turn, SIDE_RED, "切 AI 方");

        // ③ 大本营源 + 同色未翻：撞开揭示后回滚（IllegalMove，状态不变、不耗回合、不揭示）
        let mut s2 = crate::gametest::make_flip_layout();
        s2.stage = Stage::Play; s2.turn = SIDE_BLUE; s2.winner = Winner::None; s2.ai_side = SIDE_RED;
        for c in s2.cells.iter_mut() { *c = Cell::empty(); }
        s2.cells[1] = Cell { rank: Rank(8), side: SIDE_BLUE, revealed: true };
        s2.cells[6] = Cell { rank: Rank(9), side: SIDE_BLUE, revealed: false }; // 同色未翻
        assert!(can_move(&s2, 1, 6), "大本营源可尝试撞未翻（can_move 尝试性 true）");
        assert!(try_move(&mut s2, 1, 6).is_err(), "同色未翻撞开回滚 → Err");
        assert_eq!(s2.cells[1].rank, Rank(8), "大本营子未动");
        assert!(!s2.cells[6].revealed, "同色未翻回滚（不揭示）");
        assert_eq!(s2.turn, SIDE_BLUE, "回合未耗（回滚不切）");
    }

    // ★ ROUND_40（用户裁决 + 贴 ruleflip 原文）：首翻任意暗子定色 + 翻前零业务 + 两司令分属双方
    #[test]
    fn first_flip_any_hidden_assigns_sides() {
        let mut s = crate::gametest::make_flip_layout();
        // ① 翻棋前：所有子 UNKNOWN + ai_side UNKNOWN（零业务）
        assert_eq!(s.ai_side, SIDE_UNKNOWN, "首翻前无阵营业务");
        assert!(s.cells.iter().filter(|c| !c.is_empty()).all(|c| c.side == SIDE_UNKNOWN && !c.revealed),
                "翻棋前所有子 UNKNOWN 未翻（无业务）");
        assert!(!can_move(&s, 24, 25), "未翻子不可走（无业务）");
        // ② 首翻**蓝半区**司令 cell24 → 先手=蓝、AI=红（贴"翻出第一个棋子定色"；
        //   ROUND_52d 续：首翻限当前回合方半区，故翻蓝半区非任意）
        assert_eq!(rank_of(&s.cells[24]), Rank(1), "cell24 蓝区司令");
        assert!(flip(&mut s, 24).is_some(), "首手可翻己方半区暗子（蓝半区）");
        assert_eq!(s.cells[24].side, SIDE_BLUE, "翻出按暗藏色定蓝");
        assert_eq!(s.ai_side, SIDE_RED, "先手翻蓝 → AI 持反色红");
        assert_eq!(s.turn, SIDE_RED, "切 AI 方");
        // ③ AI 翻红半区司令 cell35 → 两司令分属双方（不回退"两个司令"bug）
        assert_eq!(rank_of(&s.cells[35]), Rank(1), "cell35 红区司令");
        assert!(flip(&mut s, 35).is_some(), "AI 可翻红半区司令");
        assert_eq!(s.cells[35].side, SIDE_RED);
        assert_ne!(s.cells[24].side, s.cells[35].side, "两司令必分属双方");
    }

    // §5.2 暗棋军旗/地雷均可翻（ROUND_20/21 修正）
    #[test]
    fn flip_flag_allowed_in_dark() {
        // ★ ROUND_20 P2：暗棋 MODE_FLIP 下军旗是背面，必须可翻（ruleflip「轮流翻棋定色」）。
        //   旧口径"军旗不可翻"从明棋误继承，导致仅剩暗军旗时 softlock（Probe C 实证）。
        let mut s = State::new();
        s.mode = MODE_FLIP;
        s.cells[25] = Cell { rank: RANK_FLAG, side: SIDE_BLUE, revealed: false };
        s.turn = SIDE_BLUE;
        assert!(can_flip(&s, 25), "暗棋下军旗背面必须可翻（防 softlock）");
        assert!(flip(&mut s, 25).is_some(), "翻军旗应成功");
        assert!(s.cells[25].revealed, "翻后 revealed");
    }

    // §4.1 困毙（单方无子可动可翻）
    #[test]
    fn stalemate_no_moves() {
        let mut s = State::new();
        s.mode = MODE_FLIP;
        s.cfg[4] = 1;
        // 红方全空 + 已翻 + 无子 → 红困毙
        s.turn = SIDE_RED;
        // 红无任何子（全空），蓝有 1 已翻子
        s.cells[25] = Cell { rank: Rank(3), side: SIDE_BLUE, revealed: true };
        assert!(side_stalemated(&s, SIDE_RED), "红无子可动=困毙");
        assert!(!side_stalemated(&s, SIDE_BLUE), "蓝有子=未困毙");
    }

    // §4.1 双方无普通子 → Draw
    #[test]
    fn draw_no_normal() {
        let mut s = State::new();
        s.mode = MODE_LAY;
        s.cfg[0] = 1;
        s.cells[25] = Cell { rank: RANK_MINE, side: SIDE_BLUE, revealed: true };
        s.cells[30] = Cell { rank: RANK_FLAG, side: SIDE_RED, revealed: true };
        assert!(!side_has_normal(&s, SIDE_BLUE), "蓝无普通子");
        assert!(!side_has_normal(&s, SIDE_RED), "红无普通子");
        stalemate_after(&mut s);
        assert_eq!(s.winner, Winner::Draw, "双方无普通子=和棋");
    }

    // ★ ROUND_39（用户裁决 R-04）+ ROUND_41（未翻零业务）：未翻暗旗不可被攻击（仅可翻）。
    //   旧版"撞暗旗→旗保留"路径已随"未翻目标不可攻"删除。
    #[test]
    fn bomb_vs_hidden_flag_keeps_flag() {
        let mut s = State::new();
        s.mode = MODE_FLIP;
        s.cfg = [1, 1, 1, 1, 1];
        for c in s.cells.iter_mut() { *c = Cell::empty(); }
        s.cells[25] = Cell { rank: RANK_BOMB, side: SIDE_BLUE, revealed: true };
        s.cells[30] = Cell { rank: RANK_FLAG, side: SIDE_UNKNOWN, revealed: false };
        s.turn = SIDE_BLUE;
        assert!(!can_move(&s, 25, 30), "未翻暗旗不可攻（零业务，仅可翻）");
        assert!(try_move(&mut s, 25, 30).is_err(), "try_move 应 Err");
        assert_eq!(rank_of(&s.cells[30]), RANK_FLAG, "旗未动（未被攻击）");
        assert!(!s.cells[25].is_empty(), "炸弹未动（着法被拒）");
    }

    // ★ ROUND_37 R-10 判据：原文条款顺序 = 胜负句在和棋句之前
    //   → 单方困毙判负 优先于 70 步判和（同一手同时满足时判负，不判和）。
    #[test]
    fn stalemate_beats_draw_when_both_hit() {
        let mut s = State::new();
        s.mode = MODE_LAY;
        s.cfg[0] = 1; // 和棋开
        for c in s.cells.iter_mut() { *c = Cell::empty(); }
        // 红方无任何子（困毙）；蓝方有 1 普通子（非双困毙）
        s.cells[25] = Cell { rank: Rank(3), side: SIDE_BLUE, revealed: true };
        s.turn = SIDE_RED;
        s.moves_since_eat = 70; // 同时满足 70 步和棋线
        stalemate_after(&mut s);
        assert_eq!(s.winner, Winner::Blue, "困毙判负应优先于 70 步判和（原文胜负句在前）");
    }

    // §4.2 计步真值表（S2）：撞雷送死 mse 不变（非 ++ 非 0）
    #[test]
    fn settle_mine_dead_mse_unchanged() {
        let mut s = State::new();
        s.mode = MODE_LAY;
        s.cfg[2] = 1;
        s.cells[25] = Cell { rank: Rank(5), side: SIDE_BLUE, revealed: true };
        s.cells[30] = Cell { rank: RANK_MINE, side: SIDE_RED, revealed: true };
        s.turn = SIDE_BLUE;
        s.moves_since_eat = 5;
        let ev = try_move(&mut s, 25, 30).unwrap();
        assert_eq!(ev, Ev::Dead, "普通子撞雷送死=EV_DEAD");
        assert_eq!(s.moves_since_eat, 5, "撞雷送死 mse 不变");
        assert_eq!(s.cells[30].rank, RANK_MINE, "雷不消失");
    }

    // §4.2 计步真值表（S2）：普通送死（源弱被吃）mse 清零
    #[test]
    fn settle_normal_dead_mse_zero() {
        let mut s = State::new();
        s.mode = MODE_LAY;
        s.cfg[4] = 0;
        s.cells[25] = Cell { rank: Rank(8), side: SIDE_BLUE, revealed: true };
        s.cells[30] = Cell { rank: Rank(1), side: SIDE_RED, revealed: true };
        s.turn = SIDE_BLUE;
        s.moves_since_eat = 7;
        let ev = try_move(&mut s, 25, 30).unwrap();
        assert_eq!(ev, Ev::Dead, "源弱被吃=EV_DEAD");
        assert_eq!(s.moves_since_eat, 0, "普通送死 mse 清零");
    }

    // §5.3 开局初始化（S8）：明棋红方 +0xc 编码
    #[test]
    fn init_mingqi_red_encoded() {
        let s = State::new();
        let mut s2 = State::new();
        s2.cells[30] = Cell { rank: Rank(15), side: SIDE_RED, revealed: true }; // 红 rank3 编码 3+0xc
        assert_eq!(rank_of(&s2.cells[30]), Rank(3), "明棋红方 rank+0xc 还原");
        assert_eq!(s.turn, SIDE_BLUE, "开局蓝先手");
        assert_eq!(s.stage, crate::state::Stage::Play);
        assert_eq!(s.winner, Winner::None);
    }

    // §5.3 暗棋开局全 0xFF（先手翻子定色）
    #[test]
    fn init_flip_all_unknown() {
        let mut s = State::new();
        s.mode = crate::state::MODE_FLIP;
        s.cfg[4] = 1;
        s.cells[25] = Cell { rank: Rank(3), side: SIDE_BLUE, revealed: false };
        s.cells[30] = Cell { rank: Rank(5), side: SIDE_RED, revealed: false };
        assert_eq!(s.cells[25].side, SIDE_BLUE, "暗棋蓝区子预设蓝");
        assert!(flip(&mut s, 25).is_some());
        assert_eq!(s.cells[25].side, SIDE_BLUE, "蓝首翻定色蓝");
    }

    // ★ 用户 2026-11-24 二次指正"行营也不能移动到行营中"——真 bug 回归：
    //   两个行营格彼此都不相邻（隔格/对角），旧版 `is_camp(to) && !adjacent → 拒`
    //   使行营→行营永远被拦。业务原文 rulelay 只禁"敌方吃行营中子"，未禁行营间移动。
    #[test]
    fn camp_to_camp_move_allowed() {
        let mut s = State::new();
        s.mode = crate::state::MODE_LAY;
        s.turn = SIDE_BLUE;
        s.stage = crate::state::Stage::Play;
        s.winner = Winner::None;
        s.cfg = [1, 1, 1, 1, 0];
        for c in s.cells.iter_mut() { *c = Cell::empty(); }
        // ★ 2026-11-25 架构级真值修正（用户"棋子对角不进行营"）：旧实现用 `src_in_camp → 放行`
        //   补丁让任意行营→任意行营都可达（含隔 row3 的 (2,1)→(4,1)），并非原版规则。
        //   原版棋盘底图：行营由【斜线】连到对角邻格 → (2,1)↔(3,2)↔(4,1) 逐对角可达，
        //   但 (2,1)→(4,1) 隔一格无直连。按真拓扑验对角相邻行营互达（board::is_road_step）。
        let from = crate::board::cell_index(2, 1);
        let to = crate::board::cell_index(3, 2); // 对角相邻行营（斜线直连）
        assert!(crate::board::is_camp(2, 1) && crate::board::is_camp(3, 2));
        assert!(crate::board::is_road_step(2, 1, 3, 2), "两行营须由斜线直连");
        s.cells[from] = Cell { rank: Rank(5), side: SIDE_BLUE, revealed: true };
        assert!(can_move(&s, from, to), "对角相邻行营必须可移动（行营斜线）");
        match try_move(&mut s, from, to) {
            Ok(_) => {
                assert!(s.cells[from].is_empty(), "源行营应清空");
                assert!(!s.cells[to].is_empty(), "目标行营应有子");
            }
            Err(e) => panic!("行营→行营 try_move 应成功，实际 {:?}", e),
        }
        // 对照：非行营源 → 远行营仍须相邻，不可滑行进入
        let mut s2 = State::new();
        s2.mode = crate::state::MODE_LAY; s2.turn = SIDE_BLUE;
        s2.stage = crate::state::Stage::Play; s2.cfg = [1,1,1,1,0];
        for c in s2.cells.iter_mut() { *c = Cell::empty(); }
        let outside = crate::board::cell_index(0, 0); // (0,0) 非行营，与 (3,2) 既非正交也非斜线邻
        s2.cells[outside] = Cell { rank: Rank(5), side: SIDE_BLUE, revealed: true };
        assert!(!can_move(&s2, outside, to), "非行营源不可一步进入远行营");
    }

    // ★ 用户 2026-11-24 指正项：行营里的己方子【能出营吃子】（行营是安全岛非陷阱）
    //   业务依据：rulelay/ruleflip「行营是个安全岛，进入以后，敌方棋子不能吃行营中的棋子」
    //   ——只禁"吃"、未禁"进"，且行营不是陷阱（子进去后仍可走出继续走棋）。
    //   明暗两棋各验一遍（暗棋下目标为未翻暗子也可吃：吃子时翻开比大小）。
    #[test]
    fn camp_piece_can_leave_and_eat_adjacent() {
        for &flip_mode in &[false, true] {
            let mut s = State::new();
            s.mode = if flip_mode { crate::state::MODE_FLIP } else { crate::state::MODE_LAY };
            s.turn = SIDE_BLUE;
            s.stage = crate::state::Stage::Play;
            s.winner = Winner::None;
            s.cfg = [1, 1, 1, 1, 1];
            for c in s.cells.iter_mut() { *c = Cell::empty(); }
            // 蓝子驻行营 (3,2)=cell17；相邻外格 (3,3)=cell18 放一枚敌子
            let camp = crate::board::cell_index(3, 2);
            let outside = crate::board::cell_index(3, 3);
            s.cells[camp] = Cell { rank: Rank(5), side: SIDE_BLUE, revealed: true };
            s.cells[outside] = Cell {
                rank: Rank(if flip_mode { 7 } else { 19 }), // 明棋红方 rank+0xc=19
                side: SIDE_RED, // ★ ROUND_41：暗棋下也须用【已翻】敌子（未翻不可攻，仅可翻）
                revealed: true,
            };
            assert!(can_select_for_touch(&s, camp), "行营里的己方子必须可选中");
            assert!(can_move(&s, camp, outside), "行营里的己方子必须能出营吃相邻子");
            let ev = try_move(&mut s, camp, outside);
            assert!(ev.is_ok(), "出营吃子必须成功：{:?}", ev);
            assert_eq!(ev.unwrap(), Ev::Eat, "出营吃相邻敌子 = EV_EAT");
            assert!(s.cells[camp].is_empty(), "出营后原营格应为空");
            assert!(!s.cells[outside].is_empty(), "被吃的目标格应换成我方子");
        }
    }

    /// ★ ROUND_34：布局限制三条（rulelay 原文）判据——用原版文案常量核对，
    /// ★ ROUND_37（SDD：W-08 / R-06 裁决）：大本营冻结只约束"本局移动进入"的子。
    ///   不变量判据：① 开局摆入大本营的棋子可移动（原版布局 byte28 排长即此情形）
    ///              ② 移动进入大本营后冻结 ③ 悔棋恢复同步。
    #[test]
    fn base_entered_freezes_initial_piece_moves() {
        // ① 开局摆入大本营的子（enter_base=false）不被冻结门拦截：
        //    用干净局面单独放大本营 cell3，验证 can_move 不因"在大本营"恒拒。
        let mut solo = State::new();
        solo.mode = MODE_LAY;
        solo.cfg = [1, 1, 1, 1, 0];
        for c in solo.cells.iter_mut() { *c = Cell::empty(); }
        solo.cells[3] = Cell { rank: Rank(8), side: SIDE_BLUE, revealed: true };
        solo.cells[4] = Cell { rank: Rank(7 + 0x0c), side: SIDE_RED, revealed: true }; // (0,4) 可吃邻敌
        solo.turn = SIDE_BLUE;
        assert!(!solo.enter_base[3], "开局摆入不算'进入'");
        assert!(can_move(&solo, 3, 4), "开局摆在大本营的子必须能移动（冻结门不得恒拒）");

        // ② 移动进入大本营 → 冻结
        let mut s2 = State::new();
        s2.mode = MODE_LAY;
        s2.cfg = [1, 1, 1, 1, 0];
        for c in s2.cells.iter_mut() { *c = Cell::empty(); }
        s2.cells[4] = Cell { rank: Rank(3), side: SIDE_BLUE, revealed: true }; // (0,4) 邻接大本营(0,3)
        s2.cells[3] = Cell { rank: Rank(8 + 0x0c), side: SIDE_RED, revealed: true }; // 大本营敌子
        s2.turn = SIDE_BLUE;
        assert!(try_move(&mut s2, 4, 3).is_ok(), "应能吃掉大本营里的敌子进入");
        assert!(s2.enter_base[3], "移动进入大本营须置标记");
        assert!(!can_move(&s2, 3, 2) && !can_move(&s2, 3, 4), "进入大本营后冻结");

        // ③ 悔棋恢复同步
        let before = s2.clone();
        s2.enter_base[3] = false;
        s2.undo_restore(&before);
        assert!(s2.enter_base[3], "undo_restore 须同步 enter_base 标记");
    }

    ///   不写死布局坐标（不变量：默认布局必须合法；三种违规各能被检出）。
    #[test]
    fn layout_restrictions_follow_original_text() {
        let lay = crate::gametest::make_default_layout();
        assert_eq!(validate_layout(&lay), None, "默认布局须满足三条布局限制");
        let flip = crate::gametest::make_flip_layout();
        assert_eq!(validate_layout(&flip), None, "暗棋布局同样须合法");

        // 军旗移出大本营 -> 检出 QI_ERROR
        let mut bad = lay.clone();
        bad.cells[cell_index(0, 1)] = Cell::empty();
        bad.cells[cell_index(4, 1)] = Cell { rank: RANK_FLAG, side: SIDE_RED, revealed: true };
        assert_eq!(validate_layout(&bad), Some(crate::strings::QI_ERROR), "军旗不在大本营须被拒");

        // 地雷移出后两行 -> 检出 LEI_ERROR
        let mut bad = lay.clone();
        bad.cells[cell_index(3, 0)] = Cell { rank: RANK_MINE, side: SIDE_BLUE, revealed: true };
        assert_eq!(validate_layout(&bad), Some(crate::strings::LEI_ERROR), "地雷不在后两行须被拒");

        // 炸弹放在己方第一行 -> 检出
        let mut bad = lay.clone();
        bad.cells[cell_index(0, 0)] = Cell { rank: RANK_BOMB, side: SIDE_BLUE, revealed: true };
        assert_eq!(validate_layout(&bad), Some("炸弹不能放在第一行"), "炸弹放第一行须被拒");
    }

}
