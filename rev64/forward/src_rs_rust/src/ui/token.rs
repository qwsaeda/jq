//! ui::token — UI 设计令牌（★ UI_DESIGN_SDD §1.2 集中定义点）。
//!
//! 单一真值：UI 组件（popups.rs/coord.rs）只引用本模块常量，不写魔数。
//! 改令牌 = 全 UI 生效；判据（asset::tests）挂令牌值，突变可杀伤。
//! 来源：UI_DESIGN_SDD §1.2（调色板/尺寸/间距，源自 popup_shell/popup_settings 现状
//! + datah XML 真值 + 原版图集实测）。颜色语义命名，不裸用 RGB 字面量。

// ---- 调色板（u8 三元组，RGBA 语义见各组件）----
pub mod palette {
    /// 弹窗面板主体：均匀深灰（★ 2026-12-08 原版实测 gameset/difficulty 弹窗 =
    ///   gameset_orig_vs_fw.png 左半 + difficulty_orig_vs_fw.png 左半，P2 采样 (45,45,45)，
    ///   无渐变）。原版 Dialog 皮肤 = dlg.cfg（datam_088 StyleSet），不透明深灰面板。
    pub const PANEL_DARK_BODY: [u8; 3] = [45, 45, 45];
    /// 弹窗面板深棕/金细边框（原版实测 (77,67,49)）
    pub const PANEL_DARK_BORDER: [u8; 3] = [77, 67, 49];
    /// 面板内侧灰高光边（原版实测 (120,120,120)，内嵌 1px）
    pub const PANEL_DARK_EDGE: [u8; 3] = [120, 120, 120];
    /// 开关「开」= 纯绿（★ 2026-12-08 原版 gameset 弹窗 P2 实测 (80,190,140)，无渐变；
    ///   原版开关皮肤 = btn.cfg 渲染，无独立绿色 PNG → 用原版采样色填充）
    pub const TOGGLE_ON_GREEN: [u8; 3] = [80, 190, 140];
    /// 全屏模态遮罩压暗分母（dim(num,den) → RGB×num/den；65 = 压暗到 35%）
    pub const MODAL_DIM_DIV: u8 = 65;

    /// 音量滑轨轨道（凹槽内壁深，beveled groove；原版 slider.cfg 不可得 → 正向自绘，UI_DESIGN_SDD §4）
    pub const TRACK_GRAY: [u8; 3] = [90, 90, 90];
    /// 音量滑轨滑块手柄（亮）
    pub const KNOB_LIGHT: [u8; 3] = [235, 235, 245];
    /// 滑块手柄上沿高光
    pub const KNOB_EDGE: [u8; 3] = [160, 160, 170];
    /// 凹槽上下沿高光（bevel，内凹感）
    pub const TRACK_HL_TOP: [u8; 3] = [235, 220, 190];
    pub const TRACK_HL_BOT: [u8; 3] = [140, 118, 86];
    /// 滑块蓝渐变（顶/中/底，对齐 BtnNormal 按钮光泽；原版滑块同光泽风）
    pub const KNOB_BLUE_TOP: [u8; 3] = [58, 126, 177];
    pub const KNOB_BLUE_MID: [u8; 3] = [19, 117, 190];
    pub const KNOB_BLUE_BOT: [u8; 3] = [7, 106, 179];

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

// ---- UI_DESIGN_SDD §2.2 弹窗按钮文字行号集中表（弹窗族 → 原版图集 row/w/h）----
// 单一真值：各弹窗按钮文字查本表，不散落 row 魔数（旧 popups.rs 各函数裸写 9/10/3/4/24…）。
// 行号 = gen_forward_text_atlas.py 裁剪后新图集行（原版 dlg_batch_text 视觉确认行号）。
pub mod dlg_rows {
    /// datah_001 声音设置族：确定/取消（forward 行 3/4，原版 dlg_batch 行 5/6）
    pub const OK_001: (usize, usize, usize) = (3, 75, 36);
    pub const CANCEL_001: (usize, usize, usize) = (4, 74, 37);
    /// datah_012/062/025 族：确定/取消（forward 行 9/10，原版 dlg_batch 行 42/43）
    pub const OK_012: (usize, usize, usize) = (9, 76, 37);
    pub const CANCEL_012: (usize, usize, usize) = (10, 76, 37);
    /// datah_041 难度：布局/翻棋（forward 行 12/11，原版 282/118）
    pub const LAYOUT: (usize, usize, usize) = (12, 75, 37);
    pub const FLIP: (usize, usize, usize) = (11, 75, 37);
    /// datah_050 对局信息：标题/复盘/删除/返回（forward 行 24/25/26/27）
    pub const STATS_TITLE: (usize, usize, usize) = (24, 150, 37);
    pub const REPLAY: (usize, usize, usize) = (25, 74, 37);
    pub const DELETE: (usize, usize, usize) = (26, 76, 37);
    pub const BACK: (usize, usize, usize) = (27, 74, 37);
    /// ☰ 菜单 8 项（forward 行 13-20）：重新开始/悔棋/电脑变着/游戏规则/功能设置/战况统计/软件信息/退出程序
    pub const INGAME_MENU_8: [(usize, usize, usize); 8] = [
        (13, 151, 38), (14, 75, 37), (15, 148, 37), (16, 150, 37),
        (17, 152, 37), (18, 150, 37), (19, 150, 37), (20, 151, 37),
    ];
}

// ---- UI_DESIGN_SDD §2.3 ☰ 菜单图标切片规范（渲染与触摸同源单一真值）----
// 列/行中心、绘制尺寸、面板、文字行中心（720 基准，UI_COMPARE §3 实测 ÷1.25）。
pub mod ingame_menu {
    /// 4 列图标中心 x（720 基准，原 900 系 156/361/559/758 ÷1.25）
    pub const ICON_COLS_720: [f32; 4] = [124.8, 288.8, 447.2, 606.4];
    /// 2 行图标中心 y（上排 464 / 下排 640）
    pub const ICON_ROWS_720: [f32; 2] = [464.0, 640.0];
    /// 图标绘制尺寸（720 基准）
    pub const ICON_DRAW_W: f32 = 88.0;
    pub const ICON_DRAW_H: f32 = 80.0;
    /// 文字行中心 y（图标下方：上排 576 / 下排 752）
    pub const TEXT_ROWS_720: [f32; 2] = [576.0, 752.0];
    /// 半透明面板（24,424,672,424；原 900 系 840×530 ÷1.25）
    pub const PANEL_RECT_720: (f32, f32, f32, f32) = (24.0, 424.0, 840.0 / 1.25, 530.0 / 1.25);
}
