//! rules::rail — 铁路路径域（从 rules/mod.rs 拆出，ROUND_重构）。
//! 工兵铁路滑行（BFS 铁路网）+ 非工兵直走 + move_path 路径查询。
//! 23 函数中 walkable/rail_path_engineer/reconstruct_rail_path/rail_path_straight/*_path/move_path。
//! pub(crate) 导出供走子判定域（move_legal）+ 测试跨模块调用。
#[allow(unused_imports)]
use crate::board::{cell_col, cell_index, cell_row, is_base, is_camp, is_rail, is_road_step, N_CELLS};
use crate::state::{rank_of, RANK_WORKER, State};
pub(crate) fn walkable(st: &State, row: i32, col: i32) -> bool {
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
pub(crate) fn rail_path_engineer(st: &State, fr: i32, fc: i32, tr: i32, tc: i32) -> bool {
    // ★ ROUND_51e（MOVE_ANIM_SDD §3 M1 / INV-1）：路径与合法性**同源**——bool 版直接调用
    //   路径版取 is_some()，杜绝"合法性认定的路"与"动画画的路"两套语义漂移。
    rail_path_engineer_path(st, fr, fc, tr, tc).is_some()
}

/// ★ ROUND_51e（MOVE_ANIM_SDD §3 M1）：工兵铁路 BFS **路径**（含 from/to 的格序列）。
///
/// 语义与既有可达性判定**逐点一致**（4 邻接顺序、`rail_edge_v`/`rail_edge_h` 真实铁路边、目标格免 walkable
/// 可吃子、起点免 walkable、容量上限 64），只多记录前驱以便回溯路径。
pub(crate) fn rail_path_engineer_path(st: &State, fr: i32, fc: i32, tr: i32, tc: i32) -> Option<Vec<usize>> {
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
pub(crate) fn reconstruct_rail_path(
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
pub(crate) fn rail_path_straight(st: &State, fr: i32, fc: i32, tr: i32, tc: i32) -> bool {
    // ★ ROUND_51e（SDD M1 / INV-1）：与合法性判定同源——bool 版调用路径版取 is_some()。
    rail_path_straight_path(st, fr, fc, tr, tc).is_some()
}

/// ★ ROUND_51e（SDD M1）：非工兵沿铁路直走的**路径**（格索引序列，含 from/to）。
///
/// 语义与既有可达性判定**逐点一致**（同行/同列、每段必须是真实铁路边、中途格须可通行）。
pub(crate) fn rail_path_straight_path(st: &State, fr: i32, fc: i32, tr: i32, tc: i32) -> Option<Vec<usize>> {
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
