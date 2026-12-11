//! board::tests — 测试（从 board.rs 拆出，ROUND_重构）。
//! #[cfg(test)] 门控，仅测试目标编译。
//! use crate::board::* 全路径（tests.rs 顶层 super=crate 根）。
    use crate::board::*;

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

    // §1.2 铁路拓扑（原版运行时底图像素实测真值，见 SPEC_RULES §1.2）
    //
    // ★ ROUND_36 修正：旧判据断言"col0/2/4 三条纵铁路"——那是**取错图**（测了
    //   spak_res/d095_aligned.png，行距 63px ≠ 运行时 board_bg.png 的 71px）导致的错拓扑。
    //   现按 SPEC_RULES §1.2 的像素实测真值重写。
    #[test]
    fn rail() {
        // 纵向铁路：col0/col4 的 row1..5 与 row6..10（不含大本营行 row0/row11）
        assert!(is_rail(1, 0) && is_rail(5, 0) && is_rail(6, 0) && is_rail(10, 0));
        assert!(is_rail(1, 4) && is_rail(5, 4) && is_rail(6, 4) && is_rail(10, 4));
        // 大本营行（row0/row11）**不是**铁路（旧实现因 col∈{0,2,4} 误判为铁路）
        assert!(!is_rail(0, 0) && !is_rail(0, 2) && !is_rail(0, 4));
        assert!(!is_rail(11, 0) && !is_rail(11, 2) && !is_rail(11, 4));
        // **col2 不是纵向铁路**（全高皆单细线）——旧实现多算，导致非工兵可在 col2 竖直滑行。
        // 注：col2 上落在**横铁路行**（row1/5/6/10）的格仍属铁路网（横线经过该格），
        //     但**竖向**不可沿 col2 滑行 —— 竖向由 rail_edge_v 判定（见下方 rail_edges 判据）。
        assert!(!is_rail(0, 2) && !is_rail(2, 2) && !is_rail(3, 2) && !is_rail(8, 2));
        // col1/col3 全高皆非纵向铁路（只取非横铁路行断言；横铁路行上的格属横线网）
        assert!(!is_rail(2, 1) && !is_rail(3, 1) && !is_rail(8, 3) && !is_rail(9, 3));
        // 横向铁路：row1/5/6/10 整行
        assert!(is_rail(1, 1) && is_rail(10, 3));
        assert!(is_rail(5, 1) && is_rail(6, 3));
        // 非铁路横行的格：(3,1) row3 非横线 → 普通格；(2,0) col0 纵向铁路 → 仍是铁路
        assert!(!is_rail(3, 1) && is_rail(2, 0));
        // 行营阻断
        assert!(!is_rail(3, 2) && !is_rail(8, 2) && !is_rail(2, 1) && !is_rail(7, 3));
        // 大本营阻断
        assert!(!is_rail(0, 1) && !is_rail(0, 3) && !is_rail(11, 1) && !is_rail(11, 3));
    }

    /// ★ ROUND_36：铁路**边**判定（按段而非按格）——SPEC_RULES §1.2 实现约定。
    #[test]
    fn rail_edges_follow_pixel_truth() {
        // 横向铁路边：row1/5/6/10 的相邻列对
        assert!(rail_edge_h(1, 0) && rail_edge_h(1, 3) && rail_edge_h(5, 1) && rail_edge_h(10, 2));
        assert!(!rail_edge_h(0, 0) && !rail_edge_h(2, 0) && !rail_edge_h(11, 0));
        // 纵向铁路边：仅 col0/col4 的 row1..4 与 row6..9 段
        assert!(rail_edge_v(1, 0) && rail_edge_v(4, 0) && rail_edge_v(6, 4) && rail_edge_v(9, 4));
        // ★ 大本营行两端段不是铁路边（原版是单细线公路）
        assert!(!rail_edge_v(0, 0) && !rail_edge_v(10, 0) && !rail_edge_v(0, 4) && !rail_edge_v(10, 4));
        // ★ 中缝（row5↔row6）不是铁路边 —— 两半区靠 row5/row6 横铁路联络
        assert!(!rail_edge_v(5, 0) && !rail_edge_v(5, 4));
        // col2 全高无铁路边
        assert!(!rail_edge_v(1, 2) && !rail_edge_v(5, 2) && !rail_edge_v(9, 2));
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

    /// ★ 2026-12-11（用户"棋子不在轨道，直接跨河"实锤）：中缝只有桥位可过。
    ///   原版运行时底图逐段实测（board_rail_probe.py）：col0/2/4 有细线（宽 3px），
    ///   col1/3 无墨线（宽 0）。旧实现任意正交相邻都放行 → 无桥处直接跨河。
    ///   突变实验：删中缝桥位判定（恢复无条件 true）→ 本测试 FAIL。
    #[test]
    fn river_crossing_only_at_bridges() {
        for c in 0..BOARD_COLS as i32 {
            let bridge = matches!(c, 0 | 2 | 4);
            assert_eq!(is_road_step(5, c, 6, c), bridge, "col{} 跨河（下→上）", c);
            assert_eq!(is_road_step(6, c, 5, c), bridge, "col{} 跨河（上→下）", c);
        }
        // 桥位仍是公路一步（非铁路滑行）；无桥位任何方向都不通。
        assert!(is_road_step(5, 0, 6, 0) && is_road_step(5, 2, 6, 2) && is_road_step(5, 4, 6, 4));
        assert!(!is_road_step(5, 1, 6, 1) && !is_road_step(5, 3, 6, 3));
    }
