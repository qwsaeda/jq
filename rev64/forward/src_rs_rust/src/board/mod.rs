//! board — 棋盘几何 + 铁路/行营/大本营拓扑（对齐 C board.c 行为）
//!
//! 规格 §1：12×5=60 格；蓝方 row0-5 / 红方 row6-11。
//! 纯函数，无状态。

pub const BOARD_ROWS: usize = 12;
pub const BOARD_COLS: usize = 5;
pub const N_CELLS: usize = BOARD_ROWS * BOARD_COLS; // 60

/// 行营（安全岛）10 格坐标：蓝 (2,1)(2,3)(3,2)(4,1)(4,3) + 红镜像 (7,1)(7,3)(8,2)(9,1)(9,3)
/// 敌方不能**吃**行营中子；空行营可一步进入；非铁路不可穿行。
pub fn is_camp(row: i32, col: i32) -> bool {
    matches!(
        (row, col),
        (2, 1) | (2, 3) | (3, 2) | (4, 1) | (4, 3)
            | (7, 1) | (7, 3) | (8, 2) | (9, 1) | (9, 3)
    )
}

/// 大本营 4 格：蓝 (0,1)(0,3) / 红 (11,1)(11,3)。军旗落点；进后不可动（cfg1）；空不可入。
pub fn is_base(row: i32, col: i32) -> bool {
    (row == 0 || row == 11) && (col == 1 || col == 3)
}

/// ★ 2026-11-25 架构级重写 + 2026-11-28（ROUND_36 SDD）像素实测修正：
///   铁路拓扑**不再手写散落常量**，唯一真值 = 原版运行时棋盘底图
///   `assets/board_bg.png`（= 原版 pak datax_177 的无损 PNG 重编码）的像素实测，
///   规格见 `docs_rs/SPEC_RULES.md §1.2`（可复现：`tools/board_rail_probe.py`）。
///
/// 实测真值（判据 = 粗黑/双线轨道 vs 单细线）：
///   横向铁路 = row 1 / 5 / 6 / 10（双线轨道，暗带 2 条）
///   纵向铁路 = col 0 / 4 的 row1..row5 与 row6..row10 段（14px 粗黑）
///               （row0↔1、row10↔11 段是单线公路，不互通）
///   col 1 / 2 / 3 **全高均为单细线** → col2 不是纵向铁路
///
/// ★ 旧实现的历史错误（ROUND_36 更正）：旧版声明 `col==0||col==2||col==4` 为纵铁路、
///   且 row0/row11 因 col∈{0,2,4} 被误判为铁路——那是**取错图**导致的
///   （当时测的是 `spak_res/d095_aligned.png`，其行距 63px ≠ 运行时 71px，
///   按 71px 采样会错位打到别的元素）。后果：非工兵可在 col2 竖直滑行（原版不允许）、
///   且大本营行的子被当成在铁路上。
///   行营/大本营判定沿用 is_camp/is_base，不属铁路。
pub fn is_rail(row: i32, col: i32) -> bool {
    if row < 0 || row >= BOARD_ROWS as i32 || col < 0 || col >= BOARD_COLS as i32 {
        return false;
    }
    if is_camp(row, col) || is_base(row, col) {
        return false; // 行营/大本营不在铁路上
    }
    // 横向铁路：row 1/5/6/10 整行
    if matches!(row, 1 | 5 | 6 | 10) {
        return true;
    }
    // 纵向铁路：col 0/4 的 row1..5 与 row6..10（不含 row0/11 两端段）
    if (col == 0 || col == 4) && ((1..=5).contains(&row) || (6..=10).contains(&row)) {
        return true;
    }
    false
}

/// 纵向铁路边：格 (row,col) 与 (row+1,col) 之间是否为铁路竖边。
///
/// 真值（SPEC_RULES §1.2）：仅 col0/col4 的 row1↔2 … row4↔5 与 row6↔7 … row9↔10
/// 为铁路竖边；row0↔1、row5↔6（中缝）、row10↔11 为公路。
/// 中缝（row5↔row6）不是铁路 —— 原版两半区之间靠**横铁路 row5/row6** 联络。
pub fn rail_edge_v(row: i32, col: i32) -> bool {
    if row < 0 || row >= BOARD_ROWS as i32 - 1 || col < 0 || col >= BOARD_COLS as i32 {
        return false;
    }
    if col != 0 && col != 4 {
        return false;
    }
    // 竖边段：1↔2,2↔3,3↔4,4↔5 与 6↔7,7↔8,8↔9,9↔10
    matches!(row, 1 | 2 | 3 | 4 | 6 | 7 | 8 | 9)
}

/// 横向铁路边：格 (row,col) 与 (row,col+1) 之间是否为铁路横边。
///
/// 真值（SPEC_RULES §1.2）：row 1/5/6/10 的所有相邻列对为铁路横边。
pub fn rail_edge_h(row: i32, col: i32) -> bool {
    if row < 0 || row >= BOARD_ROWS as i32 || col < 0 || col >= BOARD_COLS as i32 - 1 {
        return false;
    }
    matches!(row, 1 | 5 | 6 | 10)
}

/// 公路线一步相邻（含行营斜线）。原版棋盘细线分两类：
///   ① 正交相邻（上下左右，同行/同列差1）——所有相邻结点都有细线；
///   ② 行营斜线——每个行营格与它的 4 个对角邻格由细斜线相连（原版底图实测 X 纹）。
/// 返回 true 表示两格由一条细线直连，任何棋子可走一步（铁路滑行另走 rules::rail_path_*）。
/// ★ 用户 2026-11-25 指正"棋子对角不进行营"——旧实现只有正交相邻，斜线全缺。
pub fn is_road_step(fr: i32, fc: i32, tr: i32, tc: i32) -> bool {
    if fr < 0 || fr >= BOARD_ROWS as i32 || tr < 0 || tr >= BOARD_ROWS as i32
        || fc < 0 || fc >= BOARD_COLS as i32 || tc < 0 || tc >= BOARD_COLS as i32 {
        return false;
    }
    let dr = (tr - fr).abs();
    let dc = (tc - fc).abs();
    // ① 正交一步
    if dr + dc == 1 {
        // ★ 2026-12-11（用户"棋子不在轨道，直接跨河"实锤）：中缝 row5↔row6 只有桥位
        //   可过。原版运行时底图逐段实测（board_rail_probe.py）：col0/2/4 有细线（宽 3px），
        //   col1/3 **无任何墨线**（宽 0）。旧实现无条件放行正交一步 → 无桥处可直接跨河。
        if dc == 0 && ((fr == 5 && tr == 6) || (fr == 6 && tr == 5)) {
            return matches!(fc, 0 | 2 | 4);
        }
        return true;
    }
    // ② 行营斜线一步（至少一端是行营，对角相邻）
    if dr == 1 && dc == 1 && (is_camp(fr, fc) || is_camp(tr, tc)) {
        return true;
    }
    false
}

/// 索引 = row*5 + col（无越界守卫，调用方契约 0..N_CELLS，BFS 性能敏感）
pub fn cell_index(row: usize, col: usize) -> usize {
    row * BOARD_COLS + col
}
pub fn cell_row(idx: usize) -> usize {
    idx / BOARD_COLS
}
pub fn cell_col(idx: usize) -> usize {
    idx % BOARD_COLS
}

#[cfg(test)]
mod tests;
