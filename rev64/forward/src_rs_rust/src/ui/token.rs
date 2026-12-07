//! ui::token — UI 设计令牌（★ UI_DESIGN_SDD §1.2 集中定义点）。
//!
//! 单一真值：UI 组件（popups.rs/coord.rs）只引用本模块常量，不写魔数。
//! 改令牌 = 全 UI 生效；判据（asset::tests）挂令牌值，突变可杀伤。
//! 来源：UI_DESIGN_SDD §1.2（调色板/尺寸/间距，源自 popup_shell/popup_settings 现状
//! + datah XML 真值 + 原版图集实测）。颜色语义命名，不裸用 RGB 字面量。

// ---- 调色板（u8 三元组，RGBA 语义见各组件）----
pub mod palette {
    /// 弹窗面板顶段（0-15%）：米色亮
    pub const PANEL_BEIGE_TOP: [u8; 3] = [228, 212, 183];
    /// 弹窗面板中段（15-85%）：米色中
    pub const PANEL_BEIGE_MID: [u8; 3] = [207, 180, 132];
    /// 弹窗面板底段（85-100%）：米色暗（渐变收尾）
    pub const PANEL_BEIGE_BOT: [u8; 3] = [176, 151, 113];
    /// 弹窗面板深色细边框（原版面板轮廓）
    pub const PANEL_BORDER: [u8; 3] = [89, 71, 46];
    /// 全屏模态遮罩压暗分母（dim(num,den) → RGB×num/den；65 = 压暗到 35%）
    pub const MODAL_DIM_DIV: u8 = 65;

    /// 音量滑轨轨道（灰）
    pub const TRACK_GRAY: [u8; 3] = [90, 90, 90];
    /// 音量滑轨滑块手柄（亮）
    pub const KNOB_LIGHT: [u8; 3] = [235, 235, 245];
    /// 滑块手柄上沿高光
    pub const KNOB_EDGE: [u8; 3] = [160, 160, 170];

    /// 对局信息数值框底色（深色）
    pub const INFO_BOX_BG: [u8; 3] = [30, 30, 30];
    /// 复盘控制条底（深色）
    pub const REPLAY_STRIP_BG: [u8; 3] = [26, 26, 36];

    /// 行动方棋子每通道提亮（ROUND_52d，UI_AUTONOMOUS_DESIGN §5.3）
    pub const TURN_HIGHLIGHT: u8 = 24;
    /// 上一步 from/to 淡黄叠层（ROUND_52d，BGA lastMove 色系）
    pub const HL_LAST_MOVE: [u8; 4] = [255, 211, 0, 90];

    /// 主文字白
    pub const TEXT_WHITE: [u8; 3] = [255, 255, 255];
}

// ---- 尺寸/间距 ----
pub mod metrics {
    /// 文字图集行距（烘焙真值，text_rows 默认；UI_DESIGN_SDD §1.2）
    pub const ATLAS_ROW_STRIDE: usize = 46;
    /// 9-patch 按钮边距（left,top,right,bottom；原版 datah_207 实测）
    pub const BTN_9PATCH: (usize, usize, usize, usize) = (8, 16, 8, 16);
    /// 弹窗标题字高（dlg_label target_h）
    pub const DLG_TITLE_H: f32 = 30.0;
    /// 弹窗按钮文字字高
    pub const DLG_BTN_TEXT_H: f32 = 30.0;
    /// 开关状态字高（约按钮 1/3，datah_012 实证）
    pub const TOGGLE_TEXT_H: f32 = 22.0;
    /// 弹窗面板边框宽（×vt.s）
    pub const PANEL_BORDER_W: f32 = 2.0;
    /// 弹窗按钮高（datah XML 60 真值）
    pub const MENU_BTN_H: usize = 60;
    /// 450 宽弹窗在 720 基准的水平偏移（居中）
    pub const PAD_DIALOG_X: f32 = 135.0;
}
