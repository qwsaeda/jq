//! ui::token — UI 设计令牌（★ UI_DESIGN_SDD §1.2 集中定义点）。
//!
//! 单一真值：UI 组件（popups.rs/coord.rs）只引用本模块常量，不写魔数。
//! 改令牌 = 全 UI 生效；判据（asset::tests）挂令牌值，突变可杀伤。
//! 来源：UI_DESIGN_SDD §1.2（调色板/尺寸/间距，源自 popup_shell/popup_settings 现状
//! + datah XML 真值 + 原版图集实测）。颜色语义命名，不裸用 RGB 字面量。

// ---- 调色板（u8 三元组，RGBA 语义见各组件）----
pub mod palette {
    /// 全屏模态遮罩压暗分母（dim(num,den) → RGB×num/den；65 = 压暗到 35%）
    pub const MODAL_DIM_DIV: u8 = 65;

    /// 弹窗面板主体（★ 2026-12-08 sound.png 真原版设备截图实测：面板**半透明**——板透出，
    ///   面板体随底变化：板后木 (133,115,82)→(45,41,38)、绿 (73,101,0)→(37,44,20)、暗轨 (18,24,0)→(22,22,22)。
    ///   解出基色 (23,22,27) @ alpha 204(0.80)。四边扫描板→面板直接过渡，无边框/高光/渐变。
    ///   唯一证据 = sound.png；dlg.png(datah_216) 经 9patch 校验非面板，popup.png 实为彩色按钮——均不用。）
    ///   注：渲染值 over 木 = (45,41,38)，ui_color_check/判据断言此值。
    pub const PANEL_DARK_BODY: [u8; 3] = [23, 22, 27];
    /// 弹窗面板 alpha（半透明，原版板透出）
    pub const PANEL_DARK_ALPHA: u8 = 204;

    // ---- 弹窗面板皮肤二分类（★ 2026-12-08 军棋.apk 资源证据重建）----
    // 原版 StyleSet（datah_117）定义两种弹窗皮肤，**按 datah XML 的 style= 区分**：
    //   ① style="Dialog" → image="dlg.cfg"（datah_215 = dlg.png 24×67 浅灰渐变 + 深色底边 + 灰边）
    //   ② 显式 image="popup.cfg"（data_114 = popup.png,8,8,16,16）→ 深色半透明面板（上条）
    /// ① 类弹窗面板体（dlg.cfg）：浅灰渐变中位。dlg.png 垂直剖面 顶 237 → 底 184，
    ///   取中位 210 作平坦填充近似渐变（渐变自上而下，中心值最接近视觉平均）。
    ///   **判据**：datah_001（声音设置）/ datah_012（游戏设置）Title `color="black"`——
    ///   黑字只在浅色面板可见；深色半透明面板会把黑标题完全吞没（原版不可能）。
    pub const PANEL_DIALOG_BODY: [u8; 3] = [210, 210, 210];
    /// ① 类面板边框色（dlg.png 左右/上边 (105,105,105)）
    pub const PANEL_DIALOG_BORDER: [u8; 3] = [105, 105, 105];
    /// ① 类面板底边色（dlg.png 底部数行深色 (10,10,10)）
    pub const PANEL_DIALOG_BOTTOM: [u8; 3] = [10, 10, 10];
    /// ① 类面板不透明度（dlg.png 为不透明 9patch，alpha 255）
    pub const PANEL_DIALOG_ALPHA: u8 = 255;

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
    /// 弹窗按钮文字字高（★ 2026-12-08 sound.png 真原版实测：'确定/取消'字形 26px@900 → ~20.8px@720；
    ///   旧 30 偏大 1.27x，已按实测收缩。dlg_label 调用显式传 target_h，本常量作为唯一真值参考）
    pub const DLG_BTN_TEXT_H: f32 = 24.0;
    /// 开关状态字高。★ 2026-12-10 用户"UI渲染都有问题"实锤：旧 14px 几乎不可见。
    ///   依据：开关与确定/取消是同一控件类（datah_012 全 `style="Button"`、无 font 覆盖 →
    ///   同一默认字号），确定/取消文字走原版图集 24px → 状态字同 24。
    ///   （旧值 14 的唯一依据是已作废的 sound.png 实测，撤销。）
    pub const TOGGLE_TEXT_H: f32 = 24.0;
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
    /// ★ 2026-12-10：逐项精确实测（orig_ingame_menu.png 模板匹配，差=0.00），
    ///   替换旧"两行整齐网格"近似——原版 8 个图标位置各有几像素到几十像素的偏移，
    ///   旧统一行值导致 y 偏 13-46px（用户"显示有问题"的根因）。
    /// 图标中心 x（720 基准 = 900 系实测 ÷1.25）
    pub const ICON_CX_720: [f32; 8] = [
        124.8, 287.2, 446.4, 599.2, // 上排 4 项
        105.6, 272.8, 448.0, 605.6, // 下排 4 项
    ];
    /// 图标顶边 y（720 基准）
    pub const ICON_TOP_720: [f32; 8] = [
        476.8, 480.0, 480.8, 490.4, // 上排
        686.4, 672.8, 661.6, 663.2, // 下排
    ];
    /// 图标绘制尺寸（720 基准 = 原版 110×100 @900 系 ÷1.25）
    pub const ICON_DRAW_W: f32 = 88.0;
    pub const ICON_DRAW_H: f32 = 80.0;
    /// 文字标签中心 x（720 基准，实测自 orig_ingame_menu.png 文字包围盒）：
    ///   与图标中心**不相同**（如「功能设置」+17.2px、「战况统计」+14.4px）——
    ///   旧实现用图标中心画文字 → 文字偏左越出按钮（完整性判据抓出）。
    pub const TEXT_CX_720: [f32; 8] = [
        127.6, 288.0, 448.8, 606.8,
        122.8, 287.2, 447.2, 607.6,
    ];
    /// 文字标签中心 y（720 基准，实测：上排 594.4 / 下排 779.6-780.4）
    pub const TEXT_CY_720: [f32; 8] = [
        594.4, 594.4, 594.4, 594.4,
        780.4, 779.6, 779.6, 779.6,
    ];
    /// 半透明面板（24,424,672,424；原 900 系 840×530 ÷1.25）
    pub const PANEL_RECT_720: (f32, f32, f32, f32) = (24.0, 424.0, 840.0 / 1.25, 530.0 / 1.25);
}
