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

/// ★ 2026-11-25 架构级重写（用户指正"修补问题而非整体规则设计"）：
///   铁路拓扑不再手写散落常量，而是以【原版棋盘底图 d095_aligned.png 实测】为唯一真值。
///   实测（像素扫描黑白虚线）：纵铁路 = col 0/2/4 三条贯穿线；横铁路 = row 1/5/6/10 四条整行；
///   row0/row11 是大本营细线行（非铁路）；行营/大本营不在铁路上。
///   旧实现 `col==2 || row==0/5/6/11` 漏 col0/4、漏 row1/10、错把 row0/11 当铁路——
///   导致 col0/4/row1/10 上的子"直线只能一步走"（认知到的 bug 根源）。
///   行营/大本营判定沿用 is_camp/is_base，此处只管铁路 membership。
pub fn is_rail(row: i32, col: i32) -> bool {
    if row < 0 || row >= BOARD_ROWS as i32 || col < 0 || col >= BOARD_COLS as i32 {
        return false;
    }
    if is_camp(row, col) || is_base(row, col) {
        return false;
    }
    col == 0 || col == 2 || col == 4 || row == 1 || row == 5 || row == 6 || row == 10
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
mod tests {
    use super::*;

    // §1 棋盘几何
    #[test]
    fn geometry() {
        assert_eq!(N_CELLS, 60);
        assert_eq!(cell_index(0, 0), 0);
        assert_eq!(cell_index(11, 4), 59);
        assert_eq!(cell_row(29), 5);
        assert_eq!(cell_col(29), 4);
        assert_eq!(cell_row(59), 11);
        assert_eq!(cell_col(59), 4);
    }

    // §1.1 行营 10 格
    #[test]
    fn camp() {
        assert!(is_camp(2, 1) && is_camp(2, 3) && is_camp(3, 2) && is_camp(4, 1) && is_camp(4, 3));
        assert!(is_camp(7, 1) && is_camp(7, 3) && is_camp(8, 2) && is_camp(9, 1) && is_camp(9, 3));
        assert!(!is_camp(0, 0) && !is_camp(5, 5) && !is_camp(-1, 2));
    }

    // §1.1 大本营 4 格
    #[test]
    fn base() {
        assert!(is_base(0, 1) && is_base(0, 3) && is_base(11, 1) && is_base(11, 3));
        assert!(!is_base(0, 0) && !is_base(11, 2) && !is_base(6, 1));
    }

    // §1.1 铁路拓扑（原版底图实测：col0/2/4 纵 + row1/5/6/10 横，行营/大本营外）
    #[test]
    fn rail() {
        // 三条纵铁路 col0/2/4（贯穿；与横线交点如 (5,0)(5,2)(5,4) 亦 true）
        assert!(is_rail(0, 0) && is_rail(5, 0) && is_rail(11, 4));
        assert!(is_rail(0, 2) && is_rail(5, 2) && is_rail(11, 2));
        assert!(is_rail(0, 4) && is_rail(6, 4) && is_rail(11, 4));
        // 四条横铁路 row1/5/6/10（整行）
        assert!(is_rail(1, 1) && is_rail(10, 3));
        assert!(is_rail(5, 1) && is_rail(6, 3));
        // 非铁路格：(3,1) col1 非纵线、row3 非横线 → 细线普通格；(2,0) 是 col0 纵线 → 铁路
        assert!(!is_rail(3, 1) && is_rail(2, 0));
        // 行营阻断
        assert!(!is_rail(3, 2) && !is_rail(8, 2) && !is_rail(2, 1) && !is_rail(7, 3));
        // 大本营阻断
        assert!(!is_rail(0, 1) && !is_rail(0, 3) && !is_rail(11, 1) && !is_rail(11, 3));
    }

    // 公路线一步相邻（正交 + 行营斜线）—— 用户"棋子对角不进行营"根因
    #[test]
    fn road_step() {
        // 正交一步
        assert!(is_road_step(2, 0, 2, 1)); // 同行相邻
        assert!(is_road_step(2, 0, 3, 0)); // 同列相邻
        // 行营斜线：camp(2,1) 与对角邻格 (1,0)(1,2)(3,0)(3,2)
        assert!(is_road_step(2, 1, 1, 0));
        assert!(is_road_step(2, 1, 1, 2));
        assert!(is_road_step(2, 1, 3, 0));
        assert!(is_road_step(2, 1, 3, 2));
        // 对称
        assert!(is_road_step(1, 0, 2, 1));
        assert!(is_road_step(3, 2, 2, 1));
        // (3,0)→(4,1)：(4,1) 是行营, (3,0) 是其对角邻格 → 有细斜线（合法）
        assert!(is_road_step(3, 0, 4, 1));
        // 普通格对角（两端都不是行营）无细斜线：(1,1)→(2,2)
        assert!(!is_road_step(1, 1, 2, 2));
        // 隔格不算一步
        assert!(!is_road_step(1, 0, 3, 2));
        // 越界守卫
        assert!(!is_road_step(-1, 0, 0, 0));
    }
}
