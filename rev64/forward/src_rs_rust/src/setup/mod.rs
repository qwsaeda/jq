//! setup — 布阵编辑模型（datah_101/262 布局屏：布局/出征/取消/返回）。
//!
//! 编辑的是**己方半场 30 格**（蓝方 rows 0-5，5×6）上的 25 枚标准棋子。
//! 不变量：编辑只在格间**移动/交换**棋子（不增不减）→ 25 枚构成天然守恒。
//! 校验：复用 `rules::validate_layout`（rulelay 原文三条限制的唯一真值）。
//! 开局：己方半场 → 原版 30 字节布局（`gametest::init_from_layout_30` 同构，垂直翻转）→ State。

use crate::state::{State, SIDE_BLUE};

/// 己方半场格数（6 行 × 5 列）。
pub const HALF_CELLS: usize = 30;

/// 布阵编辑态（己方半场 30 格 + 选中格）。
#[derive(Clone)]
pub struct Setup {
    /// 己方半场：索引 = row*5+col（row 0..5），值 = rank raw（1..12），0 = 空。
    pub cells: [u8; HALF_CELLS],
    pub selected: Option<usize>,
}

impl Setup {
    /// 从固定默认布局（`gametest::make_default_layout`）取蓝方半场。
    pub fn default_layout() -> Self {
        let st = crate::gametest::make_default_layout();
        let mut cells = [0u8; HALF_CELLS];
        for r in 0..6usize {
            for c in 0..5usize {
                cells[r * 5 + c] = st.cells[r * 5 + c].rank.0;
            }
        }
        Self { cells, selected: None }
    }

    /// 棋子数（必须恒 25；编辑只在格间移动/交换）。
    pub fn piece_count(&self) -> usize {
        self.cells.iter().filter(|&&v| v != 0).count()
    }

    /// 点击某格：
    ///   - 未选中：该格有子 → 选中；空格 → 无动作。
    ///   - 已选中：点同一格 → 取消；点其它格 → 交换两格内容（含与空格交换=移动），清选中。
    ///
    /// 返回是否发生了移动/交换（供音效/日志）。
    pub fn tap(&mut self, idx: usize) -> bool {
        if idx >= HALF_CELLS {
            return false;
        }
        match self.selected {
            None => {
                if self.cells[idx] != 0 {
                    self.selected = Some(idx);
                }
                false
            }
            Some(s) if s == idx => {
                self.selected = None;
                false
            }
            Some(s) => {
                self.cells.swap(s, idx);
                self.selected = None;
                true
            }
        }
    }

    /// 己方半场 → 原版 30 字节布局（与 `init_from_layout_30` 同构：layout[i] 对应蓝方 (5-lrow,lcol)）。
    pub fn to_layout30(&self) -> [u8; 30] {
        let mut lay = [0u8; 30];
        for (i, slot) in lay.iter_mut().enumerate() {
            let (lrow, lcol) = (i / 5, i % 5);
            *slot = self.cells[(5 - lrow) * 5 + lcol];
        }
        lay
    }

    /// 原版 30 字节布局 → 己方半场（`to_layout30` 的逆）。
    pub fn from_layout30(lay: &[u8; 30]) -> Self {
        let mut cells = [0u8; HALF_CELLS];
        for (i, &v) in lay.iter().enumerate() {
            let (lrow, lcol) = (i / 5, i % 5);
            cells[(5 - lrow) * 5 + lcol] = v;
        }
        Self { cells, selected: None }
    }

    /// 开局 State（明棋四人？否：两人对战，蓝先手；cfg 同 `make_default_layout`）。
    pub fn to_state(&self) -> State {
        let mut st = crate::gametest::init_from_layout_30(&self.to_layout30(), crate::state::MODE_LAY);
        st.cfg = [1, 1, 1, 1, 0]; // 明棋（与 make_default_layout 一致）
        st.turn = SIDE_BLUE;
        st
    }

    /// 校验（复用 `rules::validate_layout` 唯一真值）。返回错误文案或 None。
    pub fn validate(&self) -> Option<&'static str> {
        if self.piece_count() != 25 {
            return Some(crate::strings::LAY_ERROR);
        }
        crate::rules::validate_layout(&self.to_state())
    }

    /// 取消：恢复默认布局。
    pub fn reset(&mut self) {
        *self = Self::default_layout();
    }
}

impl Default for Setup {
    fn default() -> Self {
        Self::default_layout()
    }
}

/// 位阶名（用于调试/日志）。
pub fn rank_name(v: u8) -> &'static str {
    match v {
        1 => "司令", 2 => "军长", 3 => "师长", 4 => "旅长", 5 => "团长",
        6 => "营长", 7 => "连长", 8 => "排长", 9 => "工兵", 10 => "炸弹",
        11 => "地雷", 12 => "军旗", _ => "空",
    }
}

/// 布局目录（磁盘边界：与存档同 files/ 根，见 jni/inner_fns.rs 的路径约定）。
pub fn layouts_dir(files_dir: &std::path::Path) -> std::path::PathBuf {
    files_dir.join("layouts")
}

/// 下一个自动布局名（现有名称中取最小未用编号："布局1"、"布局2"…）。
pub fn next_layout_name(existing: &[String]) -> String {
    for n in 1..=9999u32 {
        let cand = format!("布局{}", n);
        if !existing.iter().any(|x| x == &cand) {
            return cand;
        }
    }
    "布局".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_setup_is_complete_and_valid() {
        let s = Setup::default_layout();
        assert_eq!(s.piece_count(), 25, "每方恰 25 枚");
        assert_eq!(s.validate(), None, "默认布局必须通过原版布局限制");
        // 明棋开局 State：蓝先手、AI 侧=红（人机来源时 vs_ai 直接复用）
        let st = s.to_state();
        assert_eq!(st.turn, crate::state::SIDE_BLUE);
        assert_eq!(st.ai_side, crate::state::SIDE_RED);
        // 标准构成：1 司令/1 军长/2 师长/2 旅长/2 团长/2 营长/3 连长/3 排长/3 工兵/2 炸弹/3 地雷/1 军旗
        let mut cnt = [0usize; 13];
        for &v in s.cells.iter() { if v != 0 { cnt[v as usize] += 1; } }
        for (r, n) in [(1,1),(2,1),(3,2),(4,2),(5,2),(6,2),(7,3),(8,3),(9,3),(10,2),(11,3),(12,1)] {
            assert_eq!(cnt[r], n, "rank {} 数量", r);
        }
    }

    #[test]
    fn swap_preserves_pieces_and_roundtrips_to_state() {
        let mut s = Setup::default_layout();
        let before = s.cells;
        // 找两个非空格交换
        let a = (0..HALF_CELLS).find(|&i| s.cells[i] != 0).unwrap();
        let b = (0..HALF_CELLS).find(|&i| i != a && s.cells[i] != 0).unwrap();
        assert!(!s.tap(b), "首次点=选中，不移动");
        assert_eq!(s.selected, Some(b));
        assert!(s.tap(a), "第二次点=交换");
        assert_eq!(s.cells[a], before[b]);
        assert_eq!(s.cells[b], before[a]);
        assert_eq!(s.piece_count(), 25, "交换不增不减");
        assert_eq!(s.selected, None);
        // 与空格交换 = 移动
        let e = (0..HALF_CELLS).find(|&i| s.cells[i] == 0).unwrap();
        let p = (0..HALF_CELLS).find(|&i| s.cells[i] != 0).unwrap();
        let r = s.cells[p];
        s.tap(p); s.tap(e);
        assert_eq!(s.cells[e], r);
        assert_eq!(s.cells[p], 0);
        // to_state 两方镜像：红方 (11-r, 4-c) = 蓝方 (r,c) 同位阶
        let st = s.to_state();
        for r in 0..6usize { for c in 0..5usize {
            let b = st.cells[r * 5 + c];
            let rd = st.cells[(11 - r) * 5 + (4 - c)];
            if b.is_empty() {
                assert!(rd.is_empty(), "蓝空则红镜像也空");
            } else {
                assert_eq!(crate::state::rank_of(&b), crate::state::rank_of(&rd), "镜像同位阶");
            }
        }}
    }

    #[test]
    fn validation_rejects_flag_outside_base() {
        let mut s = Setup::default_layout();
        // 军旗移到非大本营格（找一个非 base 的非空格交换）
        let flag = (0..HALF_CELLS).find(|&i| s.cells[i] == 12).unwrap();
        let target = (0..HALF_CELLS).find(|&i| {
            let (r, c) = ((i / 5) as i32, (i % 5) as i32);
            s.cells[i] != 0 && !crate::board::is_base(r, c) && i != flag
        }).unwrap();
        s.tap(flag); s.tap(target);
        assert_eq!(s.validate(), Some(crate::strings::QI_ERROR), "军旗不在大本营必须拒");
        s.reset();
        assert_eq!(s.validate(), None);
    }

    #[test]
    fn auto_layout_name_picks_smallest_free() {
        assert_eq!(next_layout_name(&[]), "布局1");
        assert_eq!(next_layout_name(&["布局1".to_string()]), "布局2");
        assert_eq!(next_layout_name(&["布局1".to_string(), "布局3".to_string()]), "布局2");
        assert_eq!(next_layout_name(&["自定义".to_string()]), "布局1");
    }

    #[test]
    fn validation_rejects_mine_outside_back_two_rows() {
        let mut s = Setup::default_layout();
        let mine = (0..HALF_CELLS).find(|&i| s.cells[i] == 11).unwrap();
        // 移到第二行（row1 属后两行 row0-1？蓝方大本营在 row0 → 后两行 = row0/1）
        // 取 row3 的非空格（明确非法）
        let target = (3 * 5..4 * 5).find(|&i| s.cells[i] != 0).unwrap();
        s.tap(mine); s.tap(target);
        assert_eq!(s.validate(), Some(crate::strings::LEI_ERROR), "地雷不在后两行必须拒");
    }
}
