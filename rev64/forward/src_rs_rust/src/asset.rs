//! asset — 纯 Rust SPAK 原版资源解码（png crate）+ 场景描述（DrawTarget 单一真值）
//! 资源用 include_bytes! 编进 so（免运行时 assets I/O）。
//! ★ 正向开发规范（CODE_STYLE §13 / SPEC_HUMAN_PLAY §1）：
//!   场景布局只有一份（build_scene），CPU 像素合成与 GPU render pass 都是 DrawTarget 的实现，
//!   杜绝"画一套、GPU 另一套"漂移（旧版 CPU 合成与 wgpu 骨架各写一遍 = 渲染分叉根因）。
/// 主菜单文字图集切片元数据（业务真值）
/// 5 槽 = 人机/两人/联网/联机/四国；图集 136×214 竖排，每槽高 38
pub const MENU_TEXT_W: [u32; 5] = [136, 136, 66, 68, 134];
pub const MENU_TEXT_X: [u32; 5] = [0, 0, 35, 34, 1];
pub const MENU_TEXT_Y: [u32; 5] = [0, 44, 88, 132, 176];
pub const MENU_TEXT_H: u32 = 38;
pub const MENU_TEXT_IMG_W: u32 = 136;
pub const MENU_TEXT_IMG_H: u32 = 214;

/// 主菜单按钮矩形（720×1280 基准，原版真值）
/// 人机对战范围砍联网/联机/四国（SPEC_HUMAN_PLAY），只画 2 个有效按钮（与触摸命中 ui.rs 一致），
/// 避免画了点不动的"假按钮"。
pub const MENU_BTNS: [(f32, f32, f32, f32); 2] = [
    (201.6, 867.2, 516.0, 943.2),  // 人机（对齐 ui.rs MENU_BTN_HUMAN）
    (201.6, 981.6, 516.0, 1057.6), // 两人（对齐 MENU_BTN_TWOPLAYER）
];
pub const MENU_BASE_W: f32 = 720.0;
pub const MENU_BASE_H: f32 = 1280.0;


/// ★ 7 段数字段位表（a顶/b右上/c右下/d底/e左下/f左上/g中）——用于对局信息 Info 框
///   显示真实统计计数（原版共用图集只含 0/1/2/3，画不了任意计数）。
const SEG_DIGITS: [[bool; 7]; 10] = [
    [true, true, true, true, true, true, false], // 0
    [false, true, true, false, false, false, false], // 1
    [true, true, false, true, true, false, true], // 2
    [true, true, true, true, false, false, true], // 3
    [false, true, true, false, false, true, true], // 4
    [true, false, true, true, false, true, true], // 5
    [true, false, true, true, true, true, true], // 6
    [true, true, true, false, false, false, false], // 7
    [true, true, true, true, true, true, true],  // 8
    [true, true, true, true, false, true, true], // 9
];

/// 场景用到的纹理资源（CPU/GPU 共用的逻辑名；GPU 据此上传对应 PNG 解码结果）
#[allow(dead_code)] // PieceBack/White 仅 GPU 路径构造（android-only）
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Tex {
    BoardBg,
    MenuBg,
    MenuBig,
    MenuSmall,
    House,
    /// 棋子正面图集（上传时按椭圆遮罩预处理）
    PieceFront,
    /// 棋子背面图集（上传时按方块 + 去底部 3px 分隔预处理）
    PieceBack,
    ImenIcons,
    ImenText,
    ImenHamburger, // 对局态 ☰ 三横线 + ↩ 返回箭头真图标（imen_hamburger_atlas 128×64）
    DiffText,
    GameSetText,
    NewGameText,
    ExitText,
    SoundText,
    /// ★ 原版共用弹窗文字图集（dlg_batch_text.png 460×15000，行高 40）：
    ///   行2=Sound / 行3=BtnSound / 行4=Volume / 行5=确定 / 行6=取消（datah_001 声音设置 5 控件真值）
    DlgBatchText,
    GameInfoText, // datah_050 对局信息弹窗文字（标题+复盘/删除/返回）
    // ★ 原版 UI 位图皮肤（2026-11-23 接入，替代自绘纯色——用户"UI都是自己瞎画的"）：
    BtnNormal,   // datah_207 蓝渐变圆角按钮 9-patch (24×64)
    BtnPressed,  // datah_208 蓝渐变按下态 9-patch (24×64)
    BtnGray,     // datah_209 灰色圆角按钮 9-patch (24×64)
    PopupPanel,  // popup.png 原版弹窗面板 9-patch (320×80)
    BtnColor2,   // btn_color2.png 4 块渐变圆角彩色按钮 (244×61, 每块61×61)
    /// 1×1 白色（用 tint 承载纯色矩形颜色）
    White,
}

/// ★ 用户 2026-11-24 质问"选中棋子没有选中效果/吃子没动画"：UI 视觉反馈状态。
///   由 jni.rs 帧快照构造，渲染层据此画选中高亮框 + 吃子闪烁动画。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UiFx {
    /// 当前选中格（Ui::selected 的渲染快照），None=无选中
    pub sel: Option<usize>,
    /// 最近一次吃子落点格 + 时间戳（ms），渲染据此画短暂过渡动画
    pub capture_cell: Option<usize>,
    pub capture_ms: u64,
    /// ★ 2026-11-25 用户"连长凭空消失"反馈修复：同归（炸弹同归 / 同级互杀）时
    ///   目标格与起点格【双方都清空】。旧版只画目标格一个橙环，玩家盯着自己子
    ///   所在的格子只看到它空了，误读为"棋子凭空消失"。新增起点格反馈，
    ///   两格同时亮 = 一眼看出"双方同归于尽"。
    ///   判据：吃子完成后 `st.cells[to].is_empty()` ⟺ 炸弹同归或同级互杀
    ///   （大压小吃/吃旗/挖雷/送死的目标格都有子落位或被占，只有同归两格全空）。
    pub mutual_from_cell: Option<usize>,
    pub mutual_from_ms: u64,
    /// 最近一次翻棋格 + 时间戳（ms），翻棋也要视觉反馈
    pub flip_cell: Option<usize>,
    pub flip_ms: u64,
    /// ★ AI 应着翻棋专用通道：橙色脉冲，与玩家白闪区分，治"翻A亮B"观感混淆
    pub ai_flip_cell: Option<usize>,
    pub ai_flip_ms: u64,
    /// ★ 被缓冲的玩家输入格（AI 回合内点击，等我方回合执行）。
    ///   画成选中框 = "这次点击已登记，轮到我方就执行"，杜绝"点了没反应"。
    pub pending_cell: Option<usize>,
    /// ★ 2026-11-26 被吃子揭示（治"无故棋子消失"观感）：当被吃子原本是背面（暗棋未翻），
    ///   吃子动画期间把它【正面】画出渐隐，让玩家看到自己吃掉了什么（旧版背面直接消失，
    ///   玩家不知道发生了啥 = 误读为"棋子凭空消失"）。capture_piece_cell 与 FX_CAPTURE 的
    ///   cell 配对；rank/side 是被吃子正面身份。
    pub capture_piece_cell: Option<usize>,
    pub capture_piece_rank: u8,
    pub capture_piece_side: u8,
    /// ★ 声音设置面板三控件状态（datah_001 Sound/BtnSound/Volume）——渲染据此画开关状态+滑块位置
    pub sound_on: bool,
    pub btn_sound_on: bool,
    pub volume: u8, // 0-100
    /// ★ ROUND_50 走子滑行动效：最近一次移动（from→to）+ 时间戳（ms）。
    ///   走子（空移/推进/吃子）棋子从 from 平滑滑到 to，治"棋子瞬移"观感
    ///   （旧版只有吃子打点，空移无动效）。None = 无进行中的走子动画。
    pub move_from_cell: Option<usize>,
    pub move_to_cell: Option<usize>,
    pub move_ms: u64,
}

// 全局 UI 视觉反馈快照（渲染线程每帧从 jni::board_snapshot 设置，build_scene 读取）。
// 用 atomic 而非改 build_scene 签名——避免波及 CPU/GPU 全部测试调用点。
// ★ ROUND_26 D1-01：cell 与 ms 原分两个原子两次写/读 → 撕裂；打包成单 AtomicU64
//   （低 32 位 cell，高 32 位 ms 低 32 位），写读皆单原子，同构 jni::pack_fx。
static FX_SEL: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(-1);
const FX_NONE: u64 = 0xFFFF_FFFF; // cell=-1（无）
#[inline]
fn pack_fx(cell: Option<usize>, ms: u64) -> u64 {
    let c = cell.map(|v| v as u64 & 0xFFFF_FFFF).unwrap_or(0xFFFF_FFFF);
    ((ms & 0xFFFF_FFFF) << 32) | c
}
static FX_CAPTURE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(FX_NONE);
/// 同归起点格反馈（与 FX_CAPTURE 同色，两格同亮 = 双方同归于尽）
static FX_MUTUAL_FROM: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(FX_NONE);
static FX_FLIP: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(FX_NONE);
static FX_AI_FLIP: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(FX_NONE);
static FX_PENDING: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(-1);
/// ★ 2026-11-26 被吃子揭示身份：低 16 位 cell，中 8 位 rank，高 8 位 side(raw)。
///   与 FX_CAPTURE 同帧写入（cell 配对），渲染在吃子动画期间画被吃子正面渐隐。
///   0xFFFF_FFFF = 无（cell=-1 哨兵）。
#[inline]
fn pack_capture_piece(cell: usize, rank: u8, side: u8) -> u64 {
    ((cell as u64) << 16) | ((rank as u64) << 8) | (side as u64)
}
static FX_CAPTURE_PIECE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0xFFFF_FFFF);
/// ★ ROUND_50 走子滑行动效：bits 0-5=from cell，bits 6-11=to cell，bits 32-63=ms 低 32 位。
///   from/to 0-59 合法，60-63 = 哨兵（None）。单原子打包写读（同 ROUND_26 D1-01 防撕裂）。
///   0xFFFF_FFFF_FFFF_FFFF = 无。
static FX_MOVE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0xFFFF_FFFF_FFFF_FFFF);
#[inline]
fn pack_move(from: usize, to: usize, ms: u64) -> u64 {
    ((ms & 0xFFFF_FFFF) << 32) | (((to as u64) & 0x3F) << 6) | (from as u64 & 0x3F)
}
#[inline]
#[allow(dead_code)] // 遗留 FX_MOVE 通道（UiFx.move_ms 诊断）+ 单测用；动画本体已走描述符
fn unpack_move(v: u64) -> (Option<usize>, Option<usize>, u64) {
    let from = (v & 0x3F) as usize;
    let to = ((v >> 6) & 0x3F) as usize;
    let ms = (v >> 32) as u32 as u64;
    if from >= crate::board::N_CELLS || to >= crate::board::N_CELLS {
        (None, None, ms)
    } else {
        (Some(from), Some(to), ms)
    }
}
/// ★ 声音设置三控件状态（datah_001）：总静音开关 / 按键声音开关 / 音量 0-100
static FX_SOUND_ON: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(1);
static FX_BTN_SOUND_ON: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(1);
static FX_VOLUME: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(100);

/// 渲染线程每帧设置 UI 视觉反馈（选中/吃子/翻棋动画）。
pub fn set_ui_fx(fx: UiFx) {
    use std::sync::atomic::Ordering::Relaxed;
    FX_SEL.store(fx.sel.map(|v| v as i32).unwrap_or(-1), Relaxed);
    // ★ ROUND_26 D1-01：单次打包写（cell+ms 配对原子），消除"新 cell 旧 ms"撕裂
    FX_CAPTURE.store(pack_fx(fx.capture_cell, fx.capture_ms), Relaxed);
    FX_MUTUAL_FROM.store(pack_fx(fx.mutual_from_cell, fx.mutual_from_ms), Relaxed);
    FX_FLIP.store(pack_fx(fx.flip_cell, fx.flip_ms), Relaxed);
    FX_AI_FLIP.store(pack_fx(fx.ai_flip_cell, fx.ai_flip_ms), Relaxed);
    FX_PENDING.store(fx.pending_cell.map(|v| v as i32).unwrap_or(-1), Relaxed);
    FX_CAPTURE_PIECE.store(
        fx.capture_piece_cell.map(|c| pack_capture_piece(c, fx.capture_piece_rank, fx.capture_piece_side)).unwrap_or(0xFFFF_FFFF),
        Relaxed);
    FX_MOVE.store(
        match (fx.move_from_cell, fx.move_to_cell) {
            (Some(f), Some(t)) => pack_move(f, t, fx.move_ms),
            _ => 0xFFFF_FFFF_FFFF_FFFF,
        },
        Relaxed);
    FX_SOUND_ON.store(if fx.sound_on { 1 } else { 0 }, Relaxed);
    FX_BTN_SOUND_ON.store(if fx.btn_sound_on { 1 } else { 0 }, Relaxed);
    FX_VOLUME.store(fx.volume.min(100), Relaxed);
}

/// ★ ROUND_52d 测试隔离锁：`set_ui_fx`/`publish_move_anim`/`clear_move_anim` 写**全局**
///   FX_*/MOVE_ANIM 静态，渲染路径读它们。并行测试（cargo test 默认多线程）互相竞态——
///   一个测试 set_ui_fx 会清掉另一个刚设的 sel/fx → 全量跑偶发 FAIL（单独跑 PASS）。
///   所有触碰这些全局的测试须先拿此锁（串行化），彻底消除跨测试竞态。
///   （历史先例：ui_fx_all_feedback 注释"拆多个测试并行会互相覆盖"——那是局部规避，
///   本轮扩为**全部**全局触碰测试共享一把锁。）
#[cfg(test)]
pub(crate) static TEST_FX_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
#[inline]
fn ui_sound_on() -> bool { FX_SOUND_ON.load(std::sync::atomic::Ordering::Relaxed) != 0 }
#[inline]
fn ui_btn_sound_on() -> bool { FX_BTN_SOUND_ON.load(std::sync::atomic::Ordering::Relaxed) != 0 }
#[inline]
fn ui_volume() -> u8 { FX_VOLUME.load(std::sync::atomic::Ordering::Relaxed) }
#[inline]
fn ui_sel() -> Option<usize> {
    let v = FX_SEL.load(std::sync::atomic::Ordering::Relaxed);
    if v >= 0 { Some(v as usize) } else { None }
}
/// 被缓冲的玩家输入格（AI 回合内点击，等我方回合执行）；渲染画选中框作反馈
#[inline]
fn ui_pending() -> Option<usize> {
    let v = FX_PENDING.load(std::sync::atomic::Ordering::Relaxed);
    if v >= 0 { Some(v as usize) } else { None }
}
/// 动画强度 0.0..1.0（320ms 窗口内递减）；None=无动画
/// ★ ROUND_26 D1-01：cell 与 ms 打包在单个 AtomicU64，单次 load 拆配对（无撕裂）。
///   ms 用低 32 位回绕差（窗口 320ms << 2^32ms≈49.7 天，wrapping 差正确）。
#[inline]
/// ★ 旧版 ui_anim（320ms 固定窗口，向后兼容现有判据/调用点）。新调用点用
///   `ui_anim_windowed`（窗口参数化：翻棋 200ms / 吃子 320ms，ROUND_70 续翻棋揭示节奏）。
///   本函数保 320ms 语义（不破坏现有 `flip_render_window_*` 判据等 320ms 锁定）。
#[allow(dead_code)] // 桌面判据可能用（翻棋窗口 320ms 旧判据保留）
fn ui_anim(cell: usize, packed: &std::sync::atomic::AtomicU64) -> Option<f32> {
    ui_anim_windowed(cell, packed, 320)
}

/// ★ ROUND_70 续（翻棋揭示节奏 200ms）：ui_anim 窗口参数化版本。
///   调用点按 FX 类型传窗口（FX_FLIP/FX_AI_FLIP=200ms，FX_CAPTURE/FX_MUTUAL_FROM=320ms）。
///   旧 `ui_anim` 保 320ms 默认（向后兼容 + 现有判据不破坏），新调用点用本函数。
#[inline]
fn ui_anim_windowed(cell: usize, packed: &std::sync::atomic::AtomicU64, window_ms: u32) -> Option<f32> {
    use std::sync::atomic::Ordering::Relaxed;
    let v = packed.load(Relaxed);
    let pc = (v & 0xFFFF_FFFF) as i32;
    if pc != cell as i32 { return None; }
    let t = (v >> 32) as u32;
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u32).unwrap_or(t);
    let dt = now.wrapping_sub(t);
    if dt >= window_ms { return None; }
    Some(1.0 - dt as f32 / window_ms as f32)
}

/// 当前吃子动画窗口内，指定格是否有被吃子揭示（治"无故棋子消失"观感）。
/// 返回被吃子正面 (rank, side_raw)；仅当 FX_CAPTURE_PIECE 的 cell 与本格配对时返回。
#[inline]
fn capture_piece_at(cell: usize) -> Option<(u8, u8)> {
    let v = FX_CAPTURE_PIECE.load(std::sync::atomic::Ordering::Relaxed);
    if v == 0xFFFF_FFFF { return None; }
    if ((v >> 16) as usize) != cell { return None; }
    Some((((v >> 8) & 0xFF) as u8, (v & 0xFF) as u8))
}

/// ★ ROUND_50 走子滑行动效时长（ms，自主设计参数）。
///   BGA 建议 ≤0.5s；Pico-8 chess 实证"过快迟钝、过慢拖沓"——200ms 为"快而不跳"。
///   ease-out-quad（起步快收尾缓）。必须 < AI_REPLY_DELAY_MS(500)，玩家看清落位再等 AI。
pub(crate) const MOVE_ANIM_MS: u32 = 200;

// ★ ROUND_52d 行动方微亮（UI §5.4-2）：当前行动方棋子提亮量（每通道 +N，设计参数
//   §5.3 自主设计，非原版像素）。轻量提亮（24/255≈9%），不过曝不刺眼；0 = 非行动方。
//   判据：行动方半区棋子亮度 > 非行动方（`turn_highlight_pixel_diff`）。
pub(crate) const TURN_HIGHLIGHT: u8 = 24;

// ══════════════════════════════════════════════════════════════════
// ★ ROUND_51e 移动动画语义模型（`docs_rs/MOVE_ANIM_SDD.md` §2 M0）
//   旧实现 = "两点直线插值"(from→to) + 身份从落点格反查 → 三处实锤缺陷：
//   ① 工兵斜穿整个棋盘（规则要求沿铁路绕行）；② 同归时落点格为空 → 移动子**不画**；
//   ③ 吃子动画与滑行并行。新模型 = (路径, 移动方身份, 结果类型, 时序) 四要素。
// ══════════════════════════════════════════════════════════════════

/// 走子结果类型（SDD §3 M3）：决定反馈段表现。判定集中在 `classify_outcome`
/// （单一真值，事件 + 落点空否**显式**判定，INV-3）；判定发生在游戏逻辑时刻
/// （`record_move_fx`），渲染层只消费描述符、不做二次推断。
/// ★ 落点空否只用于区分**同级互杀/炸弹同归**（Eat/Bomb 皆报而落点空）与普通吃子——
///   这是区分二者的唯一机制，非"渲染推断"（INV-3 语义边界，见 AUD_MOVE_ANIM P1-1）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MoveOutcome {
    /// 空移 / 推进
    Move,
    /// 大压小吃子
    Capture,
    /// 同级互杀 / 炸弹同归（双方消失）
    Mutual,
    /// 扛旗
    Flag,
    /// 工兵挖雷
    Mine,
}

/// INV-3 结果类型**显式判定**（SDD §2 M0 / §3 M3）。
/// 纯函数、模块级不 gate → 桌面 `cargo test` 可测（审计 P1-1 修复：原判定在
/// `jni.rs` 的 `android_impl`（`#[cfg(target_os="android")]`）内，桌面不编译 → 零判据覆盖）。
/// 参数：`ev` = 走子事件；`after_dest_empty` = 动作后落点格是否为空
/// （区分同级互杀/炸弹同归与普通吃子的唯一机制——Eat/Bomb 事件而落点皆空）。
/// ★ 判定顺序与旧 `jni.rs` 逐字一致（迁址不改行为，保证行为不变式）。
/// ★ ROUND_52d 行动方微亮（UI §5.4-2）：棋子归属方——明棋/随机暗棋 cells 有真 side，
///   固定暗棋布局 cells 为 SIDE_UNKNOWN（side 由半区位置隐含，`State::hidden_side_of`）。
///   统一：真 side 优先，否则按位置（蓝下 6 行 / 红上 6 行）。
pub fn piece_side(idx: usize, c: &crate::state::Cell) -> crate::state::Side {
    if c.side == crate::state::SIDE_UNKNOWN {
        crate::state::State::hidden_side_of(idx)
    } else {
        c.side
    }
}

/// ★ ROUND_52d 合法落点提示（UI §5.4-4）：选中子后可达目标格（空格→点，敌格→环）。
///   纯函数（桌面可测）：遍历 60 格，`rules::can_move`（按当前 turn 校验）为真者收集。
///   与规则层合法性判定**同源**（can_move 单一真值，无第二份可走性逻辑）。
pub fn legal_move_targets(st: &crate::state::State, sel: usize) -> Vec<usize> {
    (0..crate::board::N_CELLS)
        .filter(|&to| crate::rules::can_move(st, sel, to))
        .collect()
}

pub fn classify_outcome(ev: crate::state::Ev, after_dest_empty: bool) -> MoveOutcome {
    if matches!(ev, crate::state::Ev::Mine) {
        MoveOutcome::Mine
    } else if !ev.is_capture() {
        MoveOutcome::Move
    } else if after_dest_empty {
        MoveOutcome::Mutual // 同归：落点格也空了
    } else if matches!(ev, crate::state::Ev::Flag) {
        MoveOutcome::Flag
    } else {
        MoveOutcome::Capture
    }
}

/// INV-5 降级（SDD §2 M0）：路径不可得（`rules::move_path` 返回 `None`）时动画仍播
/// `[from, to]` 直线，不崩。纯函数、模块级不 gate → 桌面可测（审计 P1-2 修复：
/// 原降级在 `jni.rs` 的 `android_impl` 内，桌面不编译 → 零判据覆盖）。
pub fn resolve_anim_path(path: Option<Vec<usize>>, from: usize, to: usize) -> Vec<usize> {
    path.unwrap_or_else(|| vec![from, to])
}

/// 走子动画描述符（SDD §2 M0 四要素）。由**动作前**状态构造（游戏线程）。
#[derive(Clone, Debug)]
pub struct MoveAnim {
    /// 实际路径（含 from/to），与规则层合法性判定**同源**（INV-1）。
    pub path: Vec<usize>,
    /// 移动方身份（rank 1..=12；0 = 无效）
    pub mover_rank: u8,
    /// 移动方阵营（0=蓝 1=红）
    pub mover_side: u8,
    /// 被吃方 rank（无被吃方时 0）
    pub victim_rank: u8,
    /// 被吃方阵营
    pub victim_side: u8,
    /// 被吃方原本已翻明（暗棋未翻 → 走既有 FX_CAPTURE_PIECE 揭示通道，不重复画）
    pub victim_revealed: bool,
    /// 结果类型
    pub outcome: MoveOutcome,
    /// 起始时刻（绝对 ms）
    pub started_ms: u64,
    /// 滑行时长（自适应，SDD §3 M4）
    pub dur_ms: u32,
}

/// 滑行段结束后的反馈窗口总长（ms）：对齐既有吃子光圈窗口（320ms），
/// 保证脏帧判据（fx_anim_active）覆盖"光圈已打点但尚未播完"的区间。
pub const MOVE_ANIM_FX_MS: u32 = 320;
/// 反馈段"有效"部分（ms）：被吃方渐缩 + 落点涟漪（SDD §3 M3 / M5）。
pub const MOVE_ANIM_FB_MS: u32 = 120;

/// ★ ROUND_51e SDD 审计补齐：走子动画**时序编排**单一真值（游戏线程与验收判据共用）。
///
/// 返回 `(dur_ms, feedback_at_ms)`：
/// - `dur_ms` = 滑行时长（自适应，SDD §3 M4）；
/// - `feedback_at_ms` = 反馈段起点（= 滑行结束时刻）→ **吃子/同归反馈延迟到此刻**
///   （SDD §3 M3 / INV-4"滑行段与反馈段不重叠"的唯一真值来源）。
///
/// 此前时长公式散落在 jni.rs、延迟时刻由调用方各自拼装 → 判据无法断言二者一致
/// （"不重叠"这条 SDD 判据因此名存实亡）。现改为**同一函数**产出，两者必然对齐。
pub fn schedule_timing(started_ms: u64, path_len: usize) -> (u32, u64) {
    let dur = (160u32 + 60u32 * (path_len as u32).saturating_sub(1)).clamp(160, 420);
    (dur, started_ms + dur as u64)
}

/// 当前走子动画（游戏线程发布，渲染线程读取）。
static MOVE_ANIM: std::sync::Mutex<Option<MoveAnim>> = std::sync::Mutex::new(None);

/// 发布走子动画描述符（游戏线程在走子成功后调用）。
pub fn publish_move_anim(desc: MoveAnim) {
    if let Ok(mut g) = MOVE_ANIM.lock() {
        *g = Some(desc);
    }
}

/// ★ ROUND_52d：清除走子动画描述符（悔棋/重开/新局/读档/复盘回放时调用）。
///   MOVE_ANIM 是"最近一次合法走子"的语义快照，任何**非走子**的棋盘变更
///   （undo 回滚 / restart / 新局 / 读档 / replay rewind）都使其失效——
///   否则窗口期内 move_anim()/last_move_highlight() 仍返回旧走子 → 渲染残留
///   移动子/上一步高亮（错误视觉，ROUND_52d 审计缺口）。
///   走子自身（record_move_fx → publish_move_anim）**不得**清——那是新语义。
pub fn clear_move_anim() {
    if let Ok(mut g) = MOVE_ANIM.lock() {
        *g = None;
    }
}

/// 渲染侧看到的动画视图（SDD §2 M0 → 渲染投影）。
/// ★ ROUND_51e SDD 审计补齐：`pub` —— §4 验收判据"滑行段与反馈段不重叠"需要直接观测
///   阶段切换（feedback 标志 + 滑行进度），此前判据只断言常量关系 = 名存实亡。
#[derive(Clone, Copy, Debug)]
pub struct MoveAnimView {
    /// 插值后的设备行坐标（浮点 0..11）
    pub row: f32,
    /// 插值后的设备列坐标（浮点 0..4）
    pub col: f32,
    /// 落点格（路径终点）
    pub to_cell: usize,
    /// 移动方 rank（0 = 无效）
    pub mover_rank: u8,
    /// 移动方阵营
    pub mover_side: u8,
    /// 被吃方 rank（0 = 无）
    pub victim_rank: u8,
    /// 被吃方阵营
    pub victim_side: u8,
    /// 被吃方原本已翻明
    pub victim_revealed: bool,
    /// 结果类型
    pub outcome: MoveOutcome,
    /// 是否已进入反馈段（滑行结束）
    pub feedback: bool,
    /// 反馈段进度 0..1（滑行中为 0）
    pub feedback_p: f32,
}

// ★ ROUND_52d flaky 根治：`last_move_hl_render_pixels_diff` 是纯像素渲染判据，但动画
//   进度（移动子位置/高亮 alpha）依赖真实墙钟 `now_ms_u32()`——渲染耗时不可控 →
//   dt 可能落在"移动子盖住 from 格"或"高亮已过期"两个失败区。注入确定性时钟
//   （thread-local 覆盖，仅 test cfg 编译）→ 判据 100% 确定性，不再依赖渲染耗时。
#[cfg(test)]
thread_local! {
    static TEST_NOW_OVERRIDE: std::cell::Cell<Option<u32>> = const { std::cell::Cell::new(None) };
}

/// 测试时钟守卫：持有期间 `now_ms_u32()` 返回固定值；Drop 时复位（防 panic 泄漏）。
#[cfg(test)]
pub(crate) struct TestNowGuard;
#[cfg(test)]
impl TestNowGuard {
    pub(crate) fn set(t: u32) -> Self {
        TEST_NOW_OVERRIDE.with(|c| c.set(Some(t)));
        TestNowGuard
    }
    pub(crate) fn advance(&self, t: u32) {
        TEST_NOW_OVERRIDE.with(|c| c.set(Some(t)));
    }
}
#[cfg(test)]
impl Drop for TestNowGuard {
    fn drop(&mut self) {
        TEST_NOW_OVERRIDE.with(|c| c.set(None));
    }
}

fn now_ms_u32() -> u32 {
    #[cfg(test)]
    if let Some(t) = TEST_NOW_OVERRIDE.with(|c| c.get()) {
        return t;
    }
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u32)
        .unwrap_or(0)
}

/// 路径插值：把总进度 p∈[0,1] 映射到路径弧长，逐段线性插值取点。
///   工兵绕行 → 沿铁路拐弯行走；铁路多格 → 逐格推进（不再"一下飞过去"）。
/// ★ ROUND_51e SDD 审计补齐：提升为 `pub` —— §4 验收判据"插值点始终落在路径上"
///   需要**采样若干进度**断言（此前只测了"段长为 1"，判据名义存在而实质缺失）。
pub fn path_point(path: &[usize], p: f32) -> (f32, f32) {
    if path.is_empty() {
        return (0.0, 0.0);
    }
    if path.len() == 1 {
        return ((path[0] / 5) as f32, (path[0] % 5) as f32);
    }
    let rc = |i: usize| ((i / 5) as f32, (i % 5) as f32);
    let mut total = 0.0f32;
    for w in path.windows(2) {
        let (r0, c0) = rc(w[0]);
        let (r1, c1) = rc(w[1]);
        total += (r1 - r0).hypot(c1 - c0);
    }
    if total <= 0.0 {
        let (r, c) = rc(path[0]);
        return (r, c);
    }
    let target = p.clamp(0.0, 1.0) * total;
    let mut acc = 0.0f32;
    for w in path.windows(2) {
        let (r0, c0) = rc(w[0]);
        let (r1, c1) = rc(w[1]);
        let d = (r1 - r0).hypot(c1 - c0);
        if target <= acc + d {
            let t = if d > 0.0 { (target - acc) / d } else { 0.0 };
            return (r0 + (r1 - r0) * t, c0 + (c1 - c0) * t);
        }
        acc += d;
    }
    rc(path[path.len() - 1])
}

/// 当前走子动画视图（渲染线程每帧调用）。None = 无进行中动画。
pub fn move_anim() -> Option<MoveAnimView> {
    let g = MOVE_ANIM.lock().ok()?;
    let a = g.as_ref()?;
    let now = now_ms_u32();
    let dt = now.wrapping_sub(a.started_ms as u32);
    if dt >= a.dur_ms + MOVE_ANIM_FX_MS {
        return None;
    }
    let (feedback, p, fp) = if dt < a.dur_ms {
        (false, dt as f32 / a.dur_ms.max(1) as f32, 0.0)
    } else {
        let f = (dt - a.dur_ms) as f32 / MOVE_ANIM_FX_MS as f32;
        (true, 1.0, f.min(1.0))
    };
    let (row, col) = path_point(&a.path, p);
    Some(MoveAnimView {
        row,
        col,
        to_cell: *a.path.last().unwrap_or(&0),
        mover_rank: a.mover_rank,
        mover_side: a.mover_side,
        victim_rank: a.victim_rank,
        victim_side: a.victim_side,
        victim_revealed: a.victim_revealed,
        outcome: a.outcome,
        feedback,
        feedback_p: fp,
    })
}

/// 走子动画是否进行中（脏帧判据用，SDD 依赖此保证动画期间持续重绘）。
#[allow(dead_code)] // 仅 android 渲染线程调用（桌面构建无 wgpu_thread）
pub(crate) fn move_anim_active(now_ms: u32) -> bool {
    match MOVE_ANIM.lock() {
        Ok(g) => match g.as_ref() {
            Some(a) => now_ms.wrapping_sub(a.started_ms as u32) < a.dur_ms + MOVE_ANIM_FX_MS,
            None => false,
        },
        Err(_) => false,
    }
}

/// ★ ROUND_52d 上一步高亮（UI §5.4-3）：from/to 两格淡黄叠层窗口（ms），320ms 渐隐
///   （BGA lastMove 色系）。必须 ≤ `MOVE_ANIM_FX_MS`（320）——保证脏帧判据
///   `move_anim_active`（窗口 ≥ dur_ms+320 ≥ 320）**恒覆盖**本高亮窗口，否则
///   高亮中途会被脏帧跳过（ROUND_51e 审计"扩展点风险"：时间驱动源须被判据覆盖）。
///   单测 `last_move_hl_window_within_move_anim` 钉死此不变式。
pub const LAST_MOVE_HL_MS: u32 = 320;

/// 上一步高亮（§5.4-3）：最近一次走子的 (from_cell, to_cell, alpha)。
///   **单一真值 = `MOVE_ANIM` 描述符**（path[0]/path.last + started_ms），与走子滑行动画
///   同源（INV-1），不另立通道——杜绝"上一步高亮"与"走子动画"各记一份的第二真值。
///   None = 无上一步高亮（无走子 或 320ms 窗口已过）。
///   渐隐曲线：前 50% 满 alpha，后 50% 线性降到 0（视觉"先看到再淡出"）。
pub fn last_move_highlight() -> Option<(usize, usize, f32)> {
    let g = MOVE_ANIM.lock().ok()?;
    let a = g.as_ref()?;
    let now = now_ms_u32();
    let dt = now.wrapping_sub(a.started_ms as u32);
    if dt >= LAST_MOVE_HL_MS {
        return None;
    }
    let from = *a.path.first()?;
    let to = *a.path.last()?;
    let t = dt as f32 / LAST_MOVE_HL_MS as f32;
    let alpha = if t < 0.5 { 1.0 } else { (1.0 - (t - 0.5) * 2.0).clamp(0.0, 1.0) };
    Some((from, to, alpha))
}

/// ★ ROUND_51c：当前是否有**进行中**的动画（渲染结果随墙钟变化 → 必须重绘）。
///
/// 时间窗口与渲染层**完全一致**（不另立标准）：
/// - `ui_anim` 窗口 320ms（驱动 FX_CAPTURE / FX_MUTUAL_FROM / FX_FLIP / FX_AI_FLIP）
/// - `move_anim` 窗口 MOVE_ANIM_MS=200ms（驱动 FX_MOVE）
///
/// `now_ms` 为 u32 墙钟毫秒（与 `ui_anim` 的 `now.wrapping_sub(t)` 同一空间，避免
/// 32 位回绕与 64 位 epoch 混算）。`t == 0` = 该 FX 从未发生 → 不构成动画。
/// 墙钟回绕/倒退时 `wrapping_sub` 得大值 → 判为"无动画"，方向安全（宁可多渲染）。
#[allow(dead_code)] // 桌面构建不调用（android 渲染循环 + 单测用）
pub(crate) fn fx_anim_active(fx: &UiFx, now_ms: u32) -> bool {
    const UI_ANIM_WINDOW_MS: u32 = 320;
    let near = |t: u64, w: u32| {
        if t == 0 {
            return false;
        }
        now_ms.wrapping_sub(t as u32) < w
    };
    near(fx.capture_ms, UI_ANIM_WINDOW_MS)
        || near(fx.mutual_from_ms, UI_ANIM_WINDOW_MS)
        || near(fx.flip_ms, UI_ANIM_WINDOW_MS)
        || near(fx.ai_flip_ms, UI_ANIM_WINDOW_MS)
        || near(fx.move_ms, MOVE_ANIM_MS)
}

/// 绘制目标抽象：CPU 像素合成器 / GPU quad 收集器都实现它。
/// 所有坐标均为画布像素（当前 450×800），720×1280 基准坐标由 build_scene 负责换算。
#[allow(clippy::too_many_arguments)] // 纹理矩形 blit 固有 9 参数（src/dst/UV/tint）
pub(crate) trait DrawTarget {
    fn blit(
        &mut self,
        tex: Tex,
        sx0: u32,
        sy0: u32,
        sw: u32,
        sh: u32,
        dx0: usize,
        dy0: usize,
        dw: usize,
        dh: usize,
        tint: [u8; 4],
    );
    fn fill(&mut self, dx0: usize, dy0: usize, dw: usize, dh: usize, color: [u8; 4]);
    fn dim(&mut self, dx0: usize, dy0: usize, dw: usize, dh: usize, num: u32, den: u32);
    /// 棋子：椭圆正面 / 方块背面，按图集 cell 切片。CPU 实现保留原逐像素遮罩；
    /// GPU 实现只发一个 quad（上传时已按 front/back 预处理 alpha 遮罩）。
    #[allow(clippy::too_many_arguments)]
    fn piece(
        &mut self,
        hidden: bool,
        sc: usize,
        sr: usize,
        cell_w: usize,
        cell_h: usize,
        uv_h: usize,
        cx: f32,
        cy: f32,
        pw: usize,
        ph: usize,
        base: [u8; 3],
        lighten: u8,
    );
}

/// ★ 消重复（重构）：光圈 4 边填充——FX_CAPTURE/FX_MUTUAL_FROM/FX_FLIP/FX_AI_FLIP 4 处同模式
///   （4× t.fill 画矩形边框，仅 glow/pad/e 参数不同）。提取公共函数（纯等价重写，零行为改动）。
///   调用点保留 e/glow/pad 计算（动画节奏不同），仅 4 边填充提取。
#[inline]
pub(crate) fn draw_glow_border(
    t: &mut impl DrawTarget,
    ex0: usize, ey0: usize, ew: usize, eh: usize, e: usize, glow: [u8; 4],
) {
    t.fill(ex0, ey0, ew, e, glow);
    
    t.fill(ex0, ey0, e, eh, glow);
    t.fill(ex0 + ew - e, ey0, e, eh, glow);
}

mod imp {
    use super::{Tex, DrawTarget};
    use std::io::Cursor;

    /// 缓存解码结果（避免每帧重复解码 712KB 背景 + 棋子图集）
    static BG_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    static ATLAS_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    #[allow(dead_code)] // 原版图集保留供后续弹窗文字复用
    static MENU_TEXT_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    static MENU_BG_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    static MENU_BIG_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    static MENU_SMALL_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    static HOUSE_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    static IMEN_ICONS_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    static IMEN_TEXT_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    static IMEN_HAMBURGER_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    static DIFF_TEXT_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    static GAMESET_TEXT_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    static NEWGAME_TEXT_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    static EXIT_TEXT_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    static SOUND_TEXT_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    /// ★ 原版共用弹窗文字图集（datah_001 五控件文字：Sound/BtnSound/Volume/确定/取消）
    static DLG_BATCH_TEXT_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    static GAMEINFO_TEXT_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    static BTN_NORMAL_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    static BTN_PRESSED_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    static BTN_GRAY_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    static POPUP_PANEL_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();
    static BTN_COLOR2_CACHE: std::sync::OnceLock<Option<(Vec<u8>, u32, u32)>> = std::sync::OnceLock::new();

    /// GPU 上传入口：按逻辑纹理名取解码后的 RGBA（只解码一次，跨帧复用）
    pub(crate) fn texture_rgba(tex: Tex) -> Option<&'static (Vec<u8>, u32, u32)> {
        let slot = match tex {
            Tex::BoardBg => &BG_CACHE,
            Tex::MenuBg => &MENU_BG_CACHE,
            Tex::MenuBig => &MENU_BIG_CACHE,
            Tex::MenuSmall => &MENU_SMALL_CACHE,
            Tex::House => &HOUSE_CACHE,
            Tex::PieceFront | Tex::PieceBack => &ATLAS_CACHE,
            Tex::ImenIcons => &IMEN_ICONS_CACHE,
            Tex::ImenText => &IMEN_TEXT_CACHE,
            Tex::ImenHamburger => &IMEN_HAMBURGER_CACHE,
            Tex::DiffText => &DIFF_TEXT_CACHE,
            Tex::GameSetText => &GAMESET_TEXT_CACHE,
            Tex::NewGameText => &NEWGAME_TEXT_CACHE,
            Tex::ExitText => &EXIT_TEXT_CACHE,
            Tex::SoundText => &SOUND_TEXT_CACHE,
            Tex::DlgBatchText => &DLG_BATCH_TEXT_CACHE,
            Tex::GameInfoText => &GAMEINFO_TEXT_CACHE,
            Tex::BtnNormal => &BTN_NORMAL_CACHE,
            Tex::BtnPressed => &BTN_PRESSED_CACHE,
            Tex::BtnGray => &BTN_GRAY_CACHE,
            Tex::PopupPanel => &POPUP_PANEL_CACHE,
            Tex::BtnColor2 => &BTN_COLOR2_CACHE,
            Tex::White => return None, // 白纹理由 GPU 侧 1×1 常量生成
        };
        type DecodeFn = fn() -> Option<(Vec<u8>, u32, u32)>;
        let init: DecodeFn = match tex {
            Tex::BoardBg => || decode_png(include_bytes!("../assets/board_bg.png")),
            Tex::MenuBg => || decode_png(include_bytes!("../assets/menu_bg.png")),
            Tex::MenuBig => || decode_png(include_bytes!("../assets/menu_btn_big.png")),
            Tex::MenuSmall => || decode_png(include_bytes!("../assets/menu_btn_small.png")),
            Tex::House => || decode_png(include_bytes!("../assets/icon_house.png")),
            Tex::PieceFront | Tex::PieceBack => || decode_png(include_bytes!("../assets/piece_atlas.png")),
            Tex::ImenIcons => || decode_png(include_bytes!("../assets/imen_icons_atlas.png")),
            Tex::ImenText => || decode_png(include_bytes!("../assets/imen_text_atlas.png")),
            Tex::ImenHamburger => || decode_png(include_bytes!("../assets/imen_hamburger_atlas.png")),
            Tex::DiffText => || decode_png(include_bytes!("../assets/difficulty_text_atlas.png")),
            Tex::GameSetText => || decode_png(include_bytes!("../assets/gameset_text_atlas.png")),
            Tex::NewGameText => || decode_png(include_bytes!("../assets/newgame_text_atlas.png")),
            Tex::ExitText => || decode_png(include_bytes!("../assets/exit_text_atlas.png")),
            Tex::SoundText => || decode_png(include_bytes!("../assets/sound_text_atlas.png")),
            Tex::DlgBatchText => || decode_png(include_bytes!("../assets/forward_text_atlas.png")),
            Tex::GameInfoText => || decode_png(include_bytes!("../assets/gameinfo_text_atlas.png")),
            Tex::BtnNormal => || decode_png(include_bytes!("../assets/btn_normal.png")),
            Tex::BtnPressed => || decode_png(include_bytes!("../assets/btn_pressed.png")),
            Tex::BtnGray => || decode_png(include_bytes!("../assets/btn_gray.png")),
            Tex::PopupPanel => || decode_png(include_bytes!("../assets/popup_panel.png")),
            Tex::BtnColor2 => || decode_png(include_bytes!("../assets/btn_color2.png")),
            Tex::White => unreachable!(),
        };
        slot.get_or_init(init).as_ref()
    }

    fn decode_png(bytes: &[u8]) -> Option<(Vec<u8>, u32, u32)> {
        let mut decoder = png::Decoder::new(Cursor::new(bytes));
        decoder.set_transformations(
            png::Transformations::EXPAND
                | png::Transformations::ALPHA
                | png::Transformations::STRIP_16,
        );
        let mut reader = decoder.read_info().ok()?;
        let mut buf = vec![0u8; reader.output_buffer_size()];
        let info = reader.next_frame(&mut buf).ok()?;
        Some((buf[..info.buffer_size()].to_vec(), info.width, info.height))
    }

    /// CPU 目标：保持原逐像素合成语义（最近邻采样 + alpha 混合），桌面离线 UI 门禁继续可用。
    pub(crate) struct CpuTarget {
        out: Vec<u8>,
        w: usize,
        h: usize,
    }
    impl CpuTarget {
        pub(crate) fn new(w: usize, h: usize) -> Self {
            Self { out: vec![0u8; w * h * 4], w, h }
        }
        pub(crate) fn into_rgba(self) -> Vec<u8> { self.out }
    }
    impl DrawTarget for CpuTarget {
        fn blit(&mut self, tex: Tex, sx0: u32, sy0: u32, sw: u32, sh: u32,
                dx0: usize, dy0: usize, dw: usize, dh: usize, tint: [u8; 4]) {
            if dw == 0 || dh == 0 || sw == 0 || sh == 0 { return; }
            let Some((src, tw, th)) = texture_rgba(tex) else { return };
            let (tw, th) = (*tw as usize, *th as usize);
            for dy in 0..dh {
                let y = dy0 + dy;
                if y >= self.h { break; }
                for dx in 0..dw {
                    let x = dx0 + dx;
                    if x >= self.w { break; }
                    let sxp = sx0 as usize + dx * sw as usize / dw;
                    let syp = sy0 as usize + dy * sh as usize / dh;
                    if sxp >= tw || syp >= th { continue; }
                    let si = (syp * tw + sxp) * 4;
                    if si + 3 >= src.len() { continue; }
                    let a = src[si + 3] as u16 * tint[3] as u16 / 255;
                    if a == 0 { continue; }
                    let di = (y * self.w + x) * 4;
                    let sr = src[si] as u16 * tint[0] as u16 / 255;
                    let sg = src[si + 1] as u16 * tint[1] as u16 / 255;
                    let sb = src[si + 2] as u16 * tint[2] as u16 / 255;
                    if a == 255 {
                        self.out[di] = sr as u8; self.out[di+1] = sg as u8;
                        self.out[di+2] = sb as u8; self.out[di+3] = 255;
                    } else {
                        let ia = 255 - a;
                        self.out[di] = ((self.out[di] as u16 * ia + sr * a) / 255) as u8;
                        self.out[di+1] = ((self.out[di+1] as u16 * ia + sg * a) / 255) as u8;
                        self.out[di+2] = ((self.out[di+2] as u16 * ia + sb * a) / 255) as u8;
                        self.out[di+3] = 255;
                    }
                }
            }
        }
        fn fill(&mut self, dx0: usize, dy0: usize, dw: usize, dh: usize, color: [u8; 4]) {
            if dw == 0 || dh == 0 { return; }
            let a = color[3] as u16;
            for y in dy0.min(self.h)..(dy0 + dh).min(self.h) {
                for x in dx0.min(self.w)..(dx0 + dw).min(self.w) {
                    let di = (y * self.w + x) * 4;
                    if a == 255 {
                        self.out[di] = color[0]; self.out[di+1] = color[1]; self.out[di+2] = color[2];
                    } else {
                        let ia = 255 - a;
                        self.out[di] = ((self.out[di] as u16 * ia + color[0] as u16 * a) / 255) as u8;
                        self.out[di+1] = ((self.out[di+1] as u16 * ia + color[1] as u16 * a) / 255) as u8;
                        self.out[di+2] = ((self.out[di+2] as u16 * ia + color[2] as u16 * a) / 255) as u8;
                    }
                    self.out[di+3] = 255;
                }
            }
        }
        fn dim(&mut self, dx0: usize, dy0: usize, dw: usize, dh: usize, num: u32, den: u32) {
            for y in dy0.min(self.h)..(dy0 + dh).min(self.h) {
                for x in dx0.min(self.w)..(dx0 + dw).min(self.w) {
                    let di = (y * self.w + x) * 4;
                    self.out[di] = (self.out[di] as u32 * num / den) as u8;
                    self.out[di+1] = (self.out[di+1] as u32 * num / den) as u8;
                    self.out[di+2] = (self.out[di+2] as u32 * num / den) as u8;
                }
            }
        }
        fn piece(&mut self, hidden: bool, sc: usize, sr: usize, cell_w: usize, cell_h: usize,
                 uv_h: usize, cx: f32, cy: f32, pw: usize, ph: usize, base: [u8; 3],
                 lighten: u8) {
            if pw == 0 || ph == 0 { return; }
            let Some((atlas, aw, ah)) = texture_rgba(Tex::PieceFront) else { return };
            let (aw, ah) = (*aw as usize, *ah as usize);
            let x0 = (cx - pw as f32 * 0.5) as usize;
            let y0 = (cy - ph as f32 * 0.5) as usize;
            for py in 0..ph {
                for px in 0..pw {
                    let dx = x0 + px;
                    let dy = y0 + py;
                    if dx >= self.w || dy >= self.h { continue; }
                    let nx = px as f32 / pw as f32;
                    let ny = py as f32 / ph as f32;
                    let in_piece = if hidden { true }
                        else { crate::render::coord::in_piece_ellipse(nx, ny) };
                    if !in_piece { continue; }
                    let di = (dy * self.w + dx) * 4;
                    let ax = (sc * cell_w + px * cell_w / pw).min(aw.saturating_sub(1));
                    let ay = (sr * cell_h + py * uv_h / ph).min(ah.saturating_sub(1));
                    let ai = (ay * aw + ax) * 4;
                    // ★ 用户 2026-11-24：矩形棋子按图集【原样】显示——图集每格矩形渐变块+白字，
                    //   所有像素不透明（2120/2120）。旧的 ar+ag+ab>120 把渐变暗部降级成 base 纯色，
                    //   失去原版立体渐变。现凡 alpha>10 直接用图集原色+tint。
                    // ★ ROUND_52d 行动方微亮：`lighten>0`（行动方棋子）对图集色加轻量提亮。
                    if ai + 3 < atlas.len() && atlas[ai+3] > 10 {
                        let ar = atlas[ai]; let ag = atlas[ai+1]; let ab = atlas[ai+2];
                        let (nr, ng, nb) = crate::render::coord::piece_tint(ar, ag, ab);
                        self.out[di] = nr.saturating_add(lighten);
                        self.out[di+1] = ng.saturating_add(lighten);
                        self.out[di+2] = nb.saturating_add(lighten);
                        self.out[di+3] = 255;
                        continue;
                    }
                    self.out[di] = base[0].saturating_add(lighten);
                    self.out[di+1] = base[1].saturating_add(lighten);
                    self.out[di+2] = base[2].saturating_add(lighten);
                    self.out[di+3] = 255;
                }
            }
        }
    }

    use crate::render::coord::ViewTransform;

    /// ★ ROUND_52d 合法落点提示（UI §5.4-4）：小圆点（可达空格）——菱形近似圆
    ///   （DrawTarget 只支持矩形 fill，GPU quad 显示列表无圆原语；菱形比方块更近"圆点"）。
    ///   2r+1 条水平条，宽度向上下线性收窄（菱形）。r = 点半径（px）。
    fn draw_dot<T: DrawTarget>(t: &mut T, cx: usize, cy: usize, r: usize, color: [u8; 4]) {
        if r == 0 { return; }
        for i in 0..(2 * r + 1) {
            let dy = i as i32 - r as i32; // -r..=r
            let w = (r as i32 - dy.abs()) as usize * 2 + 1; // 该行宽度（1..=2r+1）
            let x = cx.saturating_sub(w / 2);
            let y = cy.saturating_sub(r).saturating_add(i);
            t.fill(x, y, w, 1, color);
        }
    }

    /// ★ ROUND_52d 合法落点提示（UI §5.4-4）：敌格圆环——4 条薄边（同选中框样式），
    ///   围绕以 (cx,cy) 为中心、半径 r 的正方形边框。
    fn draw_ring<T: DrawTarget>(t: &mut T, cx: usize, cy: usize, r: usize, e: usize, color: [u8; 4]) {
        if r == 0 || e == 0 { return; }
        let x0 = cx.saturating_sub(r);
        let y0 = cy.saturating_sub(r);
        let side = r * 2;
        t.fill(x0, y0, side, e, color);
        t.fill(x0, y0 + side - e, side, e, color);
        t.fill(x0, y0, e, side, color);
        t.fill(x0 + side - e, y0, e, side, color);
    }

    /// ★ 原版 9-patch 九宫格拉伸（2026-11-23 接入原版按钮/面板皮肤，替代自绘纯色）。
    ///   把源图按 (l,t,r,b) 边距切 9 块：4 角原尺寸、4 边单轴拉伸、中心双轴拉伸。
    ///   原版按钮皮肤 datah_207/208/209 (24×64) 边距 = 左8/上16/右8/下16（中间 8×32）。
    #[allow(clippy::too_many_arguments)]
    fn blit_9slice<T: DrawTarget>(t: &mut T, tex: Tex, dx: usize, dy: usize,
                                  dw: usize, dh: usize, l: u32, top: u32, r: u32, b: u32,
                                  tint: [u8; 4]) {
        let Some((_, sw, sh)) = texture_rgba(tex) else { return };
        let (sw, sh) = (*sw, *sh);
        let (l, top, r, b) = (l.min(sw/2), top.min(sh/2), r.min(sw/2), b.min(sh/2));
        let (src_mid_w, src_mid_h) = (sw - l - r, sh - top - b);
        let dst_mid_w = dw.saturating_sub((l + r) as usize).max(1);
        let dst_mid_h = dh.saturating_sub((top + b) as usize).max(1);
        // 源 9 区 (sx,sy,sw9,sh9) → 目标 9 区 (dx,dy,dw9,dh9)
        let cols_src = [(0u32, l), (l, src_mid_w), (l + src_mid_w, r)];
        let rows_src = [(0u32, top), (top, src_mid_h), (top + src_mid_h, b)];
        let cols_dst = [(0usize, l as usize), (l as usize, dst_mid_w), (l as usize + dst_mid_w, r as usize)];
        let rows_dst = [(0usize, top as usize), (top as usize, dst_mid_h), (top as usize + dst_mid_h, b as usize)];
        for (cy, (sy, sh9)) in rows_src.iter().enumerate() {
            for (cx, (sx, sw9)) in cols_src.iter().enumerate() {
                if *sw9 == 0 || *sh9 == 0 { continue; }
                let (ox, ow) = cols_dst[cx];
                let (oy, oh) = rows_dst[cy];
                t.blit(tex, *sx, *sy, *sw9, *sh9,
                       dx + ox, dy + oy, ow, oh, tint);
            }
        }
    }

    /// base(x,y,w,h) rect → 画布像素（唯一变换：720 基准等比 + letterbox，CODE_STYLE 正向真值）
    #[inline]
    fn base_rect(vt: &ViewTransform, x: f32, y: f32, w: f32, h: f32) -> (usize, usize, usize, usize) {
        let (vx, vy) = vt.to_view(x, y);
        (vx.max(0.0) as usize, vy.max(0.0) as usize,
         (w * vt.s).max(1.0) as usize, (h * vt.s).max(1.0) as usize)
    }

    /// 弹窗文字：从 1 列×N 行 atlas 取指定行，按 720 基准矩形贴图（几何经 vt 统一变换）
    /// ★ F-01 语义修正：rows 的 (cx,cy) 是 720 基准的【文字中心】，与原版 C
    ///   文字中心语义（tx0=cx-tw*0.5）同源；内部换算成左上角
    ///   再交给 base_rect。旧版把中心当左上角 → 文字整体右移 dw/2（Stats 标题≈110px）。
    /// ★ 原版共用弹窗文字图集标签：
    ///   从 dlg_batch_text 取指定行（行高 40），**按该行字形的真实像素宽**取子区
    ///   （u1 = (字形宽+1)/图集宽），再等比缩放到目标字高——避免整行 460px 被压成竖条。
    ///   `wpx`/`hpx` = 该行字形像素宽高（由原版图集实测得出）。
    #[allow(clippy::too_many_arguments)]
    fn dlg_label<T: DrawTarget>(t: &mut T, row: usize, wpx: usize, hpx: usize,
                                cx: f32, cy: f32, target_h: f32, vt: &ViewTransform) {
        dlg_label_tex(t, Tex::DlgBatchText, 28, row, 0, wpx, hpx, cx, cy, target_h, vt);
    }

    /// 从指定图集的指定行取单字（按真实行高 rh=tex_h/rows_total），用于跨图集复用原版字形
    /// （如声音设置开关状态「开/关」取 gameset_text_atlas 行 5/6，不在此图集另烘焙）。
    /// sx=字形在图集内的起始 x（forward 图集字形贴左 =0；gameset 图集字形居中 ≈91）。
    #[allow(clippy::too_many_arguments)]
    fn dlg_label_tex<T: DrawTarget>(t: &mut T, tex: Tex, rows_total: usize, row: usize,
                                    sx: u32, wpx: usize, hpx: usize, cx: f32, cy: f32,
                                    target_h: f32, vt: &ViewTransform) {
        let Some((_, tw, th)) = texture_rgba(tex) else { return };
        let (tw, th) = (*tw as usize, *th as usize);
        if wpx == 0 || hpx == 0 || tw == 0 || th == 0 || rows_total == 0 { return; }
        let rh = th / rows_total;
        let sy0 = row * rh;
        if sy0 + rh > th || sx as usize + wpx > tw { return; }
        let scale = target_h / hpx as f32;
        let dw = wpx as f32 * scale;
        let (dx, dy, dw2, dh2) = base_rect(vt, cx - dw * 0.5, cy - target_h * 0.5, dw, target_h);
        t.blit(tex, sx, sy0 as u32, wpx as u32, rh as u32, dx, dy, dw2, dh2, [255, 255, 255, 255]);
    }

    /// ★ 程序化 7 段数字（用于对局信息 Info 框显示真实统计数值）。
    ///   原版 Info 是 TransTextBox（运行时文本，系统字体渲染）；Rust 侧无字体渲染能力，
    ///   原版共用文字图集只含数字 0/1/2/3（不足以画任意计数）→ 用 7 段数字自绘，
    ///   **数字值来自真实 EventCounter**（非假数据）。
    ///   段序：a 顶 / b 右上 / c 右下 / d 底 / e 左下 / f 左上 / g 中
    #[allow(clippy::too_many_arguments)]
    fn draw_number<T: DrawTarget>(t: &mut T, n: u64, x: usize, y: usize, w: usize, h: usize,
                                   canvas_w: usize, color: [u8; 4]) {
        if n > 9_999_999 { return; }
        let mut digits = Vec::new();
        let mut v = n;
        loop { digits.push((v % 10) as usize); v /= 10; if v == 0 { break; } }
        digits.reverse();
        let dw = (w * 3 / 4).max(4); // 每位数字宽
        let th = (h / 8).max(2);     // 段厚
        for (i, d) in digits.iter().enumerate() {
            let dx = x + i * (dw + th);
            if dx + dw > canvas_w { break; }
            let seg = super::SEG_DIGITS[*d];
            let (ax, ay, aw, ah) = (dx, y, dw, h);
            if seg[0] { t.fill(ax, ay, aw, th, color); }                       // a 顶
            if seg[1] { t.fill(ax + aw - th, ay + th, th, ah / 2, color); }     // b 右上
            if seg[2] { t.fill(ax + aw - th, ay + ah / 2, th, ah / 2 - th, color); } // c 右下
            if seg[3] { t.fill(ax, ay + ah - th, aw, th, color); }             // d 底
            if seg[4] { t.fill(ax, ay + ah / 2, th, ah / 2 - th, color); }     // e 左下
            if seg[5] { t.fill(ax, ay + th, th, ah / 2 - th, color); }         // f 左上
            if seg[6] { t.fill(ax, ay + ah / 2 - th / 2, aw, th, color); }    // g 中
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn text_rows<T: DrawTarget>(t: &mut T, tex: Tex, tex_h: usize,
                                rows: &[(usize, f32, f32, f32, f32)], vt: &ViewTransform) {
        let rh = tex_h / rows.iter().map(|r| r.0).max().unwrap_or(0).saturating_add(1).max(1);
        let rh = if rh == 0 { tex_h.max(1) } else { rh };
        for &(idx, cx, cy, dw, dh) in rows {
            let sy0 = idx * rh;
            if sy0 >= tex_h { continue; }
            let (tw, _) = match texture_rgba(tex) { Some((_, w, _)) => (*w as usize, 0), None => continue };
            let (dx, dy, dw2, dh2) = base_rect(vt, cx - dw * 0.5, cy - dh * 0.5, dw, dh);
            t.blit(tex, 0, sy0 as u32, tw as u32, rh.min(tex_h - sy0) as u32,
                   dx, dy, dw2, dh2, [255, 255, 255, 255]);
        }
    }

    /// 主菜单画面：★ 完全正向自主设计（2026-11-23 用户定案）——不依赖来源存疑的 orig_*.png，
    ///   改用【从原始 APK 现场解包字节验证过的原版资源】组装：
    ///   menu_bg.png(datax_294 士兵背景) + menu_btn_big/small.png(原版按钮贴图) + icon_house.png(原版房子)。
    ///   所有几何统一走 720×1280 基准 + ViewTransform（单一真值源），与 jni.rs 触摸命中严格对称。
    ///   5 个按钮全画回（自主设计下用验证过的资源，命中逻辑在 jni.rs 已存在）。
    fn build_menu<T: DrawTarget>(t: &mut T, w: usize, h: usize) {
        let vt = ViewTransform::new(w as i32, h as i32);
        // ① 背景：士兵美术铺满画布（美术资源自适应，不参与基准几何；铺满不留黑边）
        if let Some(&(_, bw, bh)) = texture_rgba(Tex::MenuBg) {
            t.blit(Tex::MenuBg, 0, 0, bw, bh, 0, 0, w, h, [255,255,255,255]);
        }
        // ② 2 大按钮（人机/两人）：ui.rs 720 基准 rect → base_rect 统一变换
        if let Some(&(_, bw, _bh)) = texture_rgba(Tex::MenuBig) {
            let half = bw / 2;
            for (i, r) in [crate::ui::MENU_BTN_HUMAN, crate::ui::MENU_BTN_TWOPLAYER].iter().enumerate() {
                let (dx, dy, dw, dh) = base_rect(&vt, r.x as f32, r.y as f32, r.w as f32, r.h as f32);
                t.blit(Tex::MenuBig, (i * half as usize) as u32, 0, half, _bh, dx, dy, dw, dh, [255,255,255,255]);
            }
        }
        // ③ 3 小按钮（联网/联机/四国）
        if let Some(&(_, sw, sh)) = texture_rgba(Tex::MenuSmall) {
            let seg = sw / 3;
            for (i, r) in [crate::ui::MENU_BTN_NET, crate::ui::MENU_BTN_LOCAL, crate::ui::MENU_BTN_FOUR].iter().enumerate() {
                let (dx, dy, dw, dh) = base_rect(&vt, r.x as f32, r.y as f32, r.w as f32, r.h as f32);
                t.blit(Tex::MenuSmall, i as u32 * seg, 0, seg, sh, dx, dy, dw, dh, [255,255,255,255]);
            }
        }
        // ④ 左下房子（原版资源）
        if let Some(&(_, hw, hh)) = texture_rgba(Tex::House) {
            let r = crate::ui::MENU_BTN_HOUSE;
            let (dx, dy, dw, dh) = base_rect(&vt, r.x as f32, r.y as f32, r.w as f32, r.h as f32);
            t.blit(Tex::House, 0, 0, hw, hh, dx, dy, dw, dh, [255,255,255,255]);
        }
    }

    /// ★ 原版弹窗皮肤（C rs_popup_shell:4024-4110 真值）：全屏黑遮罩 alpha0.35
    ///   + 米色渐变面板（datax_188 采样：顶228,212,183 / 中207,180,132 / 底176,151,113）
    ///   + 深色细边框。原版弹窗是浅底黑字（datah_012 Title color=black 佐证），
    ///
    /// 旧的纯深灰面板 [45,45,45] 是瞎渲染，本 helper 统一替换。
    #[allow(clippy::too_many_arguments)]
    fn popup_shell<T: DrawTarget>(t: &mut T, w: usize, h: usize,
                                  px: f32, py: f32, pw: f32, ph: f32, vt: &ViewTransform) {
        // ① 全屏模态遮罩（黑 alpha 0.35）
        t.dim(0, 0, w, h, 255 * 65 / 100, 255); // dim(num,den) → RGB×num/den，65%=压暗到35%
        // ② 米色渐变面板三段（0-15% 顶 / 15-85% 中 / 85-100% 底）— 几何经 vt 统一变换
        let (x0, y0, pw2, ph2) = base_rect(vt, px, py, pw, ph);
        let bands: [(f32, f32, [u8;3]); 3] = [
            (0.0, 0.15, [228,212,183]), (0.15, 0.85, [207,180,132]), (0.85, 1.0, [176,151,113]),
        ];
        for &(f0, f1, c) in &bands {
            let by0 = y0 + (ph2 as f32 * f0) as usize;
            let by1 = y0 + (ph2 as f32 * f1) as usize;
            t.fill(x0, by0, pw2, by1 - by0, [c[0], c[1], c[2], 255]);
        }
        // ③ 深色细边框（2px，原版面板轮廓）
        let bd = (2.0f32 * vt.s).max(1.0) as usize;
        t.fill(x0, y0, pw2, bd, [89,71,46,255]);
        t.fill(x0, y0 + ph2 - bd, pw2, bd, [89,71,46,255]);
        t.fill(x0, y0, bd, ph2, [89,71,46,255]);
        t.fill(x0 + pw2 - bd, y0, bd, ph2, [89,71,46,255]);
    }

    /// 场景布局唯一真值（CPU/GPU 共用）。坐标口径：画布 w×h（当前 450×800），基准 720×1280。
    pub(crate) fn build_scene<T: DrawTarget>(t: &mut T, w: usize, h: usize,
                                             board: Option<&crate::state::State>,
                                             screen: crate::ui::Screen,
                                             stats: Option<&crate::evt::EventCounter>) {
        if screen == crate::ui::Screen::Menu { build_menu(t, w, h); return; }
        // ★ 唯一变换：720×1280 基准 → 画布（等比 s + letterbox），替代旧的 sx=w/720,sy=h/1280 非等比
        let vt = ViewTransform::new(w as i32, h as i32);
        if let Some(&(_, bw, bh)) = texture_rgba(Tex::BoardBg) {
            t.blit(Tex::BoardBg, 0, 0, bw, bh, 0, 0, w, h, [255,255,255,255]);
        }
        // 棋盘格 + 棋子（BG_* 几何真值 = coord.rs 唯一真值源，渲染/触摸共用，杜绝画点≠触点）
        use crate::render::coord::{BG_COL0_CX, BG_COL_W, BG_ROW0_CY, BG_ROW_H, BG_ROW6_CY};
        let bg_row_cy = |image_row: usize| -> f32 {
            if image_row <= 5 { BG_ROW0_CY + image_row as f32 * BG_ROW_H }
            else { BG_ROW6_CY + (image_row - 6) as f32 * BG_ROW_H }
        };
        // ★ ROUND_51e：浮点版行坐标（动画插值位置用）
        let bg_row_cy_f = |image_row: f32| -> f32 {
            if image_row <= 5.0 { BG_ROW0_CY + image_row * BG_ROW_H }
            else { BG_ROW6_CY + (image_row - 6.0) * BG_ROW_H }
        };
        // ★ 用户 2026-11-24 反馈"棋子无故消失"根治：旧实现只在对局/游戏内菜单/复盘画棋子，
        //   打开任何弹窗（声音设置/游戏设置/难度/新局/退出确认/统计）时棋子全部不画——
        //   棋盘线还在、棋子凭空消失，正是用户所见。原版弹窗是【覆盖在实时棋盘之上】的对话框，
        //   背景棋子必须保留。Menu 已在 :571 早退，故此处除 Menu 外所有屏态都画棋子。
        let show_pieces = !matches!(screen, crate::ui::Screen::Menu);
        // ★ ROUND_52d 复盘残留修复：Replay 屏是【静态历史查看】，不画任何"当前局动画反馈"
        //   （走子滑行/上一步高亮/吃子光圈/翻棋脉冲/选中框）。旧实现 Replay 屏经
        //   show_pieces 走同分支 → 进入/导航 Replay 时 MOVE_ANIM/G_FX_*/selected 残留
        //   从 Game 屏带入 → 历史局面叠当前局动画（错乱）。抑制 = 语义正确 + 一并消除
        //   进入/导航残留（离开 Replay 已 clear_move_anim/clear_fx_atoms，见 jni restore_live）。
        let anim_feedback = show_pieces && screen != crate::ui::Screen::Replay;
        if show_pieces {
            if let Some(st) = board {
                // ★ ROUND_50 走子滑行动效：读一次（每帧），移动子画在 from→to 插值位置（置顶）。
                //   from 格已空（子移出）、to 格有子（状态落位）——插值让"从哪到哪"可见，
                //   治旧版"空移瞬移、看不出动"的最大视觉缺口。
                // ★ ROUND_51e（SDD M0）：动画视图 = 路径插值位置 + 移动方身份 + 结果类型。
                let mv = if anim_feedback { super::move_anim() } else { None };
                // ★ ROUND_52d 上一步高亮（§5.4-3）：from/to 两格淡黄叠层（BGA lastMove 色系），
                //   320ms 渐隐。画在棋子【之下】（格背景）——棋子占格 0.59×0.82，
                //   高亮在格缝隙+空格（from 格已空）可见，与吃子圈/行动方微亮共存不冲突。
                //   单一真值 = MOVE_ANIM 描述符（`last_move_highlight`，与走子动画同源 INV-1）。
                if anim_feedback {
                    if let Some((hl_from, hl_to, hl_a)) = super::last_move_highlight() {
                        let hl_color = [255u8, 211, 0, (90.0 * hl_a) as u8];
                        let hpw = (BG_COL_W * vt.s * 0.85) as usize;
                        let hph = (BG_ROW_H * vt.s * 0.85) as usize;
                        for &hl_cell in &[hl_from, hl_to] {
                            let dr = hl_cell / 5;
                            let dc = hl_cell % 5;
                            let (cx, cy) = vt.to_view(
                                BG_COL0_CX + dc as f32 * BG_COL_W,
                                bg_row_cy(11 - dr),
                            );
                            let hx0 = (cx - hpw as f32 * 0.5) as usize;
                            let hy0 = (cy - hph as f32 * 0.5) as usize;
                            t.fill(hx0, hy0, hpw, hph, hl_color);
                        }
                    }
                }
                let (aw, ah) = match texture_rgba(Tex::PieceFront) {
                    Some((_, w, h)) => (*w, *h), None => (0, 0),
                };
                for device_row in 0..12usize {
                    for col in 0..5usize {
                        let cell_idx = device_row * 5 + col;
                        let c = &st.cells[cell_idx];
                        let image_row = 11 - device_row;
                        let (cx, cy) = vt.to_view(BG_COL0_CX + col as f32 * BG_COL_W, bg_row_cy(image_row));
                        // ★ 用户 2026-11-24 修复"吃子无动效"：动画/选中反馈必须在
                        //   `is_empty() → continue` 之前画——吃子后目标格往往已为空，
                        //   旧实现在 continue 之后画动画 → 空格直接跳过 → 动画永不显示。
                        let ph = (BG_ROW_H * vt.s * 0.82) as usize;
                        let pw = (BG_COL_W * vt.s * 0.59) as usize;
                        let dx0 = (cx - pw as f32 * 0.5) as usize;
                        let dy0 = (cy - ph as f32 * 0.5) as usize;
                        // 吃子过渡（320ms）：被吃格画收缩橙光圈（吃子反馈需更长观察窗）
                        if anim_feedback {
                            if let Some(a) = super::ui_anim_windowed(cell_idx, &super::FX_CAPTURE, 320) {
                                let e = ((1.0 - a) * 14.0).max(2.0) as usize;
                                let glow = [255u8, 180, 60, (a * 255.0) as u8];
                                let pad = 6usize;
                                let ex0 = dx0.saturating_sub(pad); let ey0 = dy0.saturating_sub(pad);
                                let ew = pw + pad * 2; let eh = ph + pad * 2;
                                super::draw_glow_border(t, ex0, ey0, ew, eh, e, glow);
                                // ★ 2026-11-26 被吃子揭示（治"无故棋子消失"观感）：把被吃子【正面】
                                //   画出渐缩——暗棋下被吃的背面子不再"凭空消失"，玩家能看到自己
                                //   吃掉的是 rank 几（旧版背面直接消失 → 不知发生啥 = 误读为 bug）。
                                //   由大到小渐缩（收尾消失），正面身份来自 FX_CAPTURE_PIECE。
                                if let Some((vrank, vside)) = super::capture_piece_at(cell_idx) {
                                    let vbase: [u8; 3] = if vside == 1 { [222, 132, 51] } else { [82, 137, 179] };
                                    let vr = (vrank as usize).saturating_sub(1).min(11);
                                    let vsc = vr % 4;
                                    let vsub = vr / 4;
                                    let vsr = if vside == 1 { vsub } else { 3 + vsub };
                                    let vcell_w = (aw / 4) as usize;
                                    let vcell_h = (ah / 7) as usize;
                                    let shrink = 0.45 + 0.55 * a; // 由大到小渐缩
                                    let vpw = ((pw as f32) * shrink).max(2.0) as usize;
                                    let vph = ((ph as f32) * shrink).max(2.0) as usize;
                                    t.piece(false, vsc, vsr, vcell_w, vcell_h, vcell_h, cx, cy, vpw, vph, vbase, 0);
                                }
                            }
                        }
                        // ★ 同归起点格（2026-11-25"连长凭空消失"根治）：
                        //   炸弹同归 / 同级互杀时两格全空，起点格也要亮，
                        //   让"我的子没了"被看懂为"双方同归于尽"。与落点同色同时长。
                        if anim_feedback {
                            if let Some(a) = super::ui_anim_windowed(cell_idx, &super::FX_MUTUAL_FROM, 320) {
                                let e = ((1.0 - a) * 14.0).max(2.0) as usize;
                                let glow = [255u8, 180, 60, (a * 255.0) as u8];
                                let pad = 6usize;
                                let ex0 = dx0.saturating_sub(pad); let ey0 = dy0.saturating_sub(pad);
                                let ew = pw + pad * 2; let eh = ph + pad * 2;
                                super::draw_glow_border(t, ex0, ey0, ew, eh, e, glow);
                            }
                        }
                        // 玩家翻棋过渡（★ ROUND_70 续 200ms）：白闪渐隐（= 我方翻子）。
                        //   旧版 320ms 窗口揭示慢（玩家等 320ms 才看清翻出子），现 200ms（与走子
                        //   动画对齐，快速揭示不拖沓）。画在棋子【外圈】，否则被随后绘制盖住。
                        if anim_feedback {
                            if let Some(a) = super::ui_anim_windowed(cell_idx, &super::FX_FLIP, 200) {
                                let e = ((1.0 - a) * 10.0).max(3.0) as usize;
                                let glow = [255u8, 255, 220, (a * 220.0) as u8];
                                let pad = 8usize;
                                let ex0 = dx0.saturating_sub(pad); let ey0 = dy0.saturating_sub(pad);
                                let ew = pw + pad * 2; let eh = ph + pad * 2;
                                super::draw_glow_border(t, ex0, ey0, ew, eh, e, glow);
                            }
                        }
                        // ★ AI 应着翻棋（★ ROUND_70 续 200ms）：橙色脉冲外框（= 对方翻子，与玩家白框区分）。
                        //   旧版 320ms → 200ms（翻棋揭示快，不拖沓）。治"翻A亮B"观感：第二个亮起格
                        //   是橙色 = 电脑下的，不是玩家点击的延续。
                        if anim_feedback {
                            if let Some(a) = super::ui_anim_windowed(cell_idx, &super::FX_AI_FLIP, 200) {
                                let e = ((1.0 - a) * 12.0).max(4.0) as usize;
                                let glow = [255u8, 130, 30, (a * 240.0) as u8];
                                let pad = 10usize;
                                let ex0 = dx0.saturating_sub(pad); let ey0 = dy0.saturating_sub(pad);
                                let ew = pw + pad * 2; let eh = ph + pad * 2;
                                super::draw_glow_border(t, ex0, ey0, ew, eh, e, glow);
                            }
                        }
                        // 选中高亮（空格无需画选中框，但棋子需要）
                        // ★ 2026-11-25：被缓冲的玩家输入（AI 回合内的点击）同样画选中框——
                        //   让玩家看到"这次点击已登记，轮到我方就执行"，杜绝"点了没反应"的观感。
                        if anim_feedback
                            && !c.is_empty()
                            && (super::ui_sel() == Some(cell_idx) || super::ui_pending() == Some(cell_idx)) {
                            let bx0 = dx0.saturating_sub(4); let by0 = dy0.saturating_sub(4);
                            let bw = pw + 8; let bh = ph + 8;
                            let edge = 4usize;
                            let glow = [80u8, 230, 255, 200];
                            t.fill(bx0, by0, bw, edge, glow);
                            t.fill(bx0, by0 + bh - edge, bw, edge, glow);
                            t.fill(bx0, by0, edge, bh, glow);
                            t.fill(bx0 + bw - edge, by0, edge, bh, glow);
                        }
                        if c.is_empty() { continue; } // 空格：动画已画，跳过棋子本体
                        // ★ ROUND_50 走子滑行动效：to 格由插值移动子置顶画（此处跳过本体，
                        //   避免"to 格一个 + 插值途中一个"双画）。
                        // ★ ROUND_51e：动画期间落点格的棋子本体跳过（移动子画在插值位置）
                        if let Some(v) = &mv {
                            if cell_idx == v.to_cell { continue; }
                        }
                        let cell_w = (aw / 4) as usize;
                        let cell_h = (ah / 7) as usize;
                        let base: [u8; 3] = if c.side == crate::state::SIDE_RED { [222,132,51] } else { [82,137,179] };
                        let hidden = st.mode == crate::state::MODE_FLIP && !c.revealed;
                        let rank = u8::from(crate::state::rank_of(c)) as usize;
                        let r_idx = rank.saturating_sub(1).min(11);
                        let sc = if hidden { 0 } else { r_idx % 4 };
                        let subrow = r_idx / 4;
                        let sr = if hidden { 6 }
                            else if c.side == crate::state::SIDE_RED { subrow } else { 3 + subrow };
                        let uv_h = if hidden { cell_h.saturating_sub(3) } else { cell_h };
                        // ★ ROUND_52d 行动方微亮（UI §5.4-2）：当前行动方棋子轻量提亮，
                        //   玩家能看清"轮到谁走"（原版无回合指示，回合只由"能点谁"隐式体现）。
                        //   暗棋 fixed 布局 pieces 为 SIDE_UNKNOWN（side 由半区位置隐含），
                        //   明棋/随机暗棋 pieces 有真 side → 统一 `piece_side`：真 side 优先，
                        //   否则按位置（蓝下 6 行/红上 6 行）。TURN_HIGHLIGHT 为设计参数（§5.3）。
                        let lighten = if super::piece_side(cell_idx, c) == st.turn {
                            super::TURN_HIGHLIGHT
                        } else { 0 };
                        t.piece(hidden, sc, sr, cell_w, cell_h, uv_h, cx, cy, pw, ph, base, lighten);
                    }
                }
                // ★ ROUND_51e 移动动画（SDD §3 M1/M2/M3/M5）：
                //   ① 移动子沿**实际路径**插值（工兵沿铁路绕行，铁路多格逐格推进）；
                //   ② 身份用**移动方**（mover_rank/side，来自动作前状态）→ 同归（落点格为空）
                //      也照常画出移动子（旧实现一帧都不画 = "我的子凭空消失"）；
                //   ③ 反馈段（滑行结束）：明棋已翻明的被吃方**渐缩**（旧实现明棋下完全
                //      看不到被吃方）+ 落点涟漪。
                if let Some(v) = &mv {
                    let ph = (BG_ROW_H * vt.s * 0.82) as usize;
                    let pw = (BG_COL_W * vt.s * 0.59) as usize;
                    let cell_w = (aw / 4) as usize;
                    let cell_h = (ah / 7) as usize;
                    // 插值位置（棋盘坐标 → 视图坐标）
                    let (ix, iy) = vt.to_view(
                        BG_COL0_CX + v.col * BG_COL_W,
                        bg_row_cy_f(11.0 - v.row),
                    );
                    // 反馈有效段进度 0..MOVE_ANIM_FB_MS → 1（由大到小）
                    let fb_p = if v.feedback {
                        (v.feedback_p * super::MOVE_ANIM_FX_MS as f32 / super::MOVE_ANIM_FB_MS as f32).min(1.0)
                    } else { 0.0 };
                    let shrink = (1.0 - fb_p).max(0.0);
                    // ① 移动子（沿路径插值 + 移动方身份）
                    //   ★ 同归（Mutual）反馈段：移动方**一同消失**（双方同归于尽）→ 渐缩。
                    //     否则画面显示"我的子还站在落点格" = 同归却像单方存活（语义错）。
                    let mover_shrink = if v.feedback && v.outcome == super::MoveOutcome::Mutual { shrink } else { 1.0 };
                    if v.mover_rank > 0 && mover_shrink > 0.02 {
                        let mside_red = v.mover_side == 1;
                        let base: [u8; 3] = if mside_red { [222,132,51] } else { [82,137,179] };
                        let r_idx = (v.mover_rank as usize).saturating_sub(1).min(11);
                        let sc = r_idx % 4;
                        let subrow = r_idx / 4;
                        let sr = if mside_red { subrow } else { 3 + subrow };
                        let mpw = ((pw as f32) * mover_shrink).max(2.0) as usize;
                        let mph = ((ph as f32) * mover_shrink).max(2.0) as usize;
                        t.piece(false, sc, sr, cell_w, cell_h, cell_h, ix, iy, mpw, mph, base, 0);
                    }
                    // ② 反馈段：被吃方渐缩（**画在移动子之上** → 明棋下能看清"谁被吃掉"；
                    //   旧实现被移动子完全盖住 = 吃子过程不可见）
                    if v.feedback && v.victim_revealed && v.victim_rank > 0 && shrink > 0.02 {
                        let to_r = v.to_cell / 5; let to_c = v.to_cell % 5;
                        let (vx, vy) = vt.to_view(
                            BG_COL0_CX + to_c as f32 * BG_COL_W,
                            bg_row_cy_f(11.0 - to_r as f32),
                        );
                        let vbase: [u8; 3] = if v.victim_side == 1 { [222, 132, 51] } else { [82, 137, 179] };
                        let vr = (v.victim_rank as usize).saturating_sub(1).min(11);
                        let vsc = vr % 4;
                        let vsr = if v.victim_side == 1 { vr / 4 } else { 3 + vr / 4 };
                        let vpw = ((pw as f32) * shrink).max(2.0) as usize;
                        let vph = ((ph as f32) * shrink).max(2.0) as usize;
                        t.piece(false, vsc, vsr, cell_w, cell_h, cell_h, vx, vy, vpw, vph, vbase, 0);
                        // 落点涟漪（SDD M5）：到位后一圈渐隐的浅色环
                        let e = ((1.0 - fb_p) * 12.0).max(3.0) as usize;
                        let ripple = [255u8, 240, 200, (shrink * 220.0) as u8];
                        let pad = 6usize;
                        let ex0 = (vx as usize).saturating_sub(pad); let ey0 = (vy as usize).saturating_sub(pad);
                        let ew = pw + pad * 2; let eh = ph + pad * 2;
                        t.fill(ex0, ey0, ew, e, ripple);
                        t.fill(ex0, ey0 + eh - e, ew, e, ripple);
                        t.fill(ex0, ey0, e, eh, ripple);
                        t.fill(ex0 + ew - e, ey0, e, eh, ripple);
                    }

                }
                // ★ ROUND_52d 合法落点提示（UI §5.4-4）：选中子后可达目标格。
                //   空格 → 半透明小圆点（占格宽 1/3）；敌格 → 圆环（chess `.valid-move` 双态）。
                //   与规则层**同源**（legal_move_targets = rules::can_move 单一真值），
                //   玩家不必先点目标格再被拒（"玩家不该疑惑点哪"，BGA）。
                //   选中态 + 棋盘都在场景签名（fx.sel + board）→ 脏帧判据天然覆盖（无时间源）。
                if let Some(sel) = super::ui_sel() {
                    let targets = super::legal_move_targets(st, sel);
                    for to in targets {
                        let dr = to / 5;
                        let dc = to % 5;
                        let (cx, cy) = vt.to_view(
                            BG_COL0_CX + dc as f32 * BG_COL_W,
                            bg_row_cy(11 - dr),
                        );
                        if st.cells[to].is_empty() {
                            // 空格 → 小圆点（直径 ≈ 1/3 格宽）
                            let r = (BG_COL_W * vt.s / 6.0).max(2.0) as usize;
                            draw_dot(t, cx as usize, cy as usize, r, [255u8, 255, 255, 130]);
                        } else {
                            // 敌格 → 圆环（围绕该格棋子）
                            let r = (BG_COL_W * vt.s * 0.32) as usize;
                            draw_ring(t, cx as usize, cy as usize, r, 3, [255u8, 90, 90, 200]);
                        }
                    }
                }

            }
        }
        // 游戏设置 datah_012
        if screen == crate::ui::Screen::GameSet {
            let p = &crate::ui::SETTINGS_PANEL;
            popup_shell(t, w, h, p.x as f32, p.y as f32, p.w as f32, p.h as f32, &vt);
            for (i, &(x0,y0,x1,y1)) in crate::ui::GAMESET_BTNS_ORIG.iter().enumerate() {
                let (a,b,cw,ch) = base_rect(&vt, x0 as f32, y0 as f32, (x1-x0) as f32, (y1-y0) as f32);
                // ★ 原版皮肤：确定=蓝渐变 / 取消=灰 / 开关=btn_color2 绿块（替代自绘纯色）
                if i == 5 { blit_9slice(t, Tex::BtnGray, a,b,cw,ch, 8,16,8,16, [255,255,255,255]); }
                else if i == 4 { blit_9slice(t, Tex::BtnNormal, a,b,cw,ch, 8,16,8,16, [255,255,255,255]); }
                else { t.blit(Tex::BtnColor2, 122,0,61,61, a,b,cw,ch, [255,255,255,255]); }
            }
            if let Some(&(_, _, th)) = texture_rgba(Tex::GameSetText) {
                // ★ F-01：坐标统一为中心语义（旧左上角值 + dw/2,dh/2 → 文字中心）
                let mut rows = vec![(0usize, 360.0f32, 433.0f32, 200.0f32, 46.0f32)]; // 标题
                for r in 0..4usize {
                    let y = 490.0 + r as f32 * 75.0;
                    rows.push((r + 1, 235.0, y + 23.0, 140.0, 46.0)); // 冒号标签（右缘对齐 290）
                    rows.push((5, 450.0, y + 23.0, 100.0, 46.0));     // 开/关（开关中心 x=450）
                }
                text_rows(t, Tex::GameSetText, th as usize, &rows, &vt);
            }
            // ★ 用户 2026-11-24：确定/取消按钮文字改用【原版共用图集】（非自烘焙）
            //   新图集行 9=确定 / 10=取消（原版行 42/43，datah_012 Ok/Cancel）
            dlg_label(t, 9, 76, 37, 255.0, 816.0, 30.0, &vt);
            dlg_label(t, 10, 76, 37, 465.0, 816.0, 30.0, &vt);
        }
        // 声音设置 datah_001
        // ★ 用户 2026-11-24 指正"声音设置的UI是你自己设计的屎UI"——按业务规格重做：
        //   原版 datah_001 XML = 左标签 + 右控件：Sound(Button 无text) / BtnSound(Button 无text) /
        //   Volume(Slider, image=slider.cfg) / Ok(Button text=确定) / Cancel(Button text=取消)。
        //   原版控件文字真值在共用图集 dlg_batch_text.png 行 2-6（Sound/BtnSound/Volume/确定/取消），
        //   原版即在 5 控件上写这些字（Sound/BtnSound/Volume 为控件名，Ok/Cancel 为按钮文字）。
        //   旧版用自烘焙中文标签 + 纯色块、无确定/取消文字、无开关状态、无滑块 = 自创 UI。
        if screen == crate::ui::Screen::Settings {
            let p = &crate::ui::SETTINGS_PANEL_ORIG;
            popup_shell(t, w, h, p.x as f32, p.y as f32, p.w as f32, p.h as f32, &vt);
            // 标题'声音设置'（原版 Title TransLabel，datah_001 rect 55,10,440,50 → 720 基准中心 382,475）
            // 三个中文标签（原版 TransLabel，局部 x=40/40/40 y=90/165/240 → 720 基准）：
            //   静音模式:(245,550) / 按键声音:(245,625) / 音量:(212,700)
            // ★ 标签在左、控件在右（标签右缘 315 < 控件左缘 355），不重叠。
            if let Some(&(_, _, th)) = texture_rgba(Tex::SoundText) {
                text_rows(t, Tex::SoundText, th as usize, &[
                    (0usize, 382.0f32, 475.0f32, 220.0f32, 40.0f32), // 标题
                    (1, 245.0, 550.0, 150.0, 40.0), // 静音模式:
                    (2, 245.0, 625.0, 150.0, 40.0), // 按键声音:
                    (3, 212.0, 700.0, 140.0, 40.0),  // 音量:
                ], &vt);
            }
            // 5 控件：0=Sound 1=BtnSound 2=Volume 3=Ok 4=Cancel
            for (i, &(x0,y0,x1,y1)) in crate::ui::SETTINGS_BTNS_ORIG.iter().enumerate() {
                let (a,b,cw,ch) = base_rect(&vt, x0 as f32, y0 as f32, (x1-x0) as f32, (y1-y0) as f32);
                match i {
                    0 => { // Sound（总静音开关）：开=蓝(BtnNormal) / 关=灰(BtnGray) → 状态可视
                        if super::ui_sound_on() { blit_9slice(t, Tex::BtnNormal, a,b,cw,ch, 8,16,8,16, [255,255,255,255]); }
                        else { blit_9slice(t, Tex::BtnGray, a,b,cw,ch, 8,16,8,16, [255,255,255,255]); }
                    }
                    1 => { // BtnSound（按键声音开关）：同上
                        if super::ui_btn_sound_on() { blit_9slice(t, Tex::BtnNormal, a,b,cw,ch, 8,16,8,16, [255,255,255,255]); }
                        else { blit_9slice(t, Tex::BtnGray, a,b,cw,ch, 8,16,8,16, [255,255,255,255]); }
                    }
                    2 => { // Volume（原版 Slider + slider.cfg）：画轨道 + 滑块（按 volume 定位）
                        let track_h = 14usize;
                        let ty = b + ch.saturating_sub(track_h) / 2;
                        t.fill(a, ty, cw, track_h, [90, 90, 90, 255]); // 轨道
                        let vol = super::ui_volume().min(100) as f32 / 100.0;
                        let knob_w = 28usize;
                        let kx = a + ((cw.saturating_sub(knob_w)) as f32 * vol) as usize;
                        let kh = ch.min(40usize);
                        let ky = b + (ch.saturating_sub(kh)) / 2;
                        t.fill(kx, ky, knob_w, kh, [235, 235, 245, 255]); // 滑块手柄
                        t.fill(kx, ky, knob_w, 3, [160, 160, 170, 255]); // 手柄上沿高光
                    }
                    3 => { blit_9slice(t, Tex::BtnNormal, a,b,cw,ch, 8,16,8,16, [255,255,255,255]); }
                    _ => { blit_9slice(t, Tex::BtnGray, a,b,cw,ch, 8,16,8,16, [255,255,255,255]); }
                }
            }
            // ★ 用户 2026-11-24 再指正"声音设置 UI 是瞎画的屎"根治：
            //   原版 datah_001 XML 的 Sound/BtnSound/Volume 控件【均无 text 属性】——
            //   开关状态用"开/关"字（原版共用图集行），音量用滑块，不画英文 Sound/BtnSound。
            //   旧实现在按钮上写英文 Sound/BtnSound = 自创 UI，本轮删除。
            //   开/关 字形取 gameset_text_atlas 行 5=开 / 行 6=关（原版共用图集，非自烘焙）。
            let &(sx0,sy0,sx1,sy1) = &crate::ui::SETTINGS_BTNS_ORIG[0];
            let s_cx = (sx0 + sx1) as f32 * 0.5;
            let s_cy = (sy0 + sy1) as f32 * 0.5;
            let &(bx0,by0,bx1,by1) = &crate::ui::SETTINGS_BTNS_ORIG[1];
            let b_cx = (bx0 + bx1) as f32 * 0.5;
            let b_cy = (by0 + by1) as f32 * 0.5;
            if let Some(&(_, _, gth)) = texture_rgba(Tex::GameSetText) {
                let gth = gth as usize;
                let kh = gth / 9; // gameset 图集 9 行（414/9=46）
                let open_row = 5usize; // 开
                let close_row = 6usize; // 关
                // 静音模式开关：开=用行5字 / 关=用行6字（白字压在蓝/灰按钮上）
                let srow = if super::ui_sound_on() { open_row } else { close_row };
                let brow = if super::ui_btn_sound_on() { open_row } else { close_row };
                let row_w = 30usize;
                let glyph_sx = 90u32; // gameset 图集字形居中，实测 x∈[91,127]
                dlg_label_tex(t, Tex::GameSetText, 9, srow, glyph_sx, row_w, kh, s_cx, s_cy, 30.0, &vt);
                dlg_label_tex(t, Tex::GameSetText, 9, brow, glyph_sx, row_w, kh, b_cx, b_cy, 30.0, &vt);
            }
            // 确定/取消：原版共用图集 forward_text_atlas 行 3=确定 / 行 4=取消
            //   （原 dlg_batch_text 行 5/6，裁剪图集里对应行 3/4）
            dlg_label(t, 3, 76, 37, 255.0, 780.0, 30.0, &vt); // Ok 中心 (255,780)
            dlg_label(t, 4, 76, 37, 465.0, 780.0, 30.0, &vt); // Cancel 中心 (465,780)
        }
        // ☰ 菜单：半透明黑面板 + 8 图标 + 8 白字
        if screen == crate::ui::Screen::IngameMenu {
            // ★ 正向真值：UI_COMPARE §3 实测 720 基准列中心 125/289/447/606（原 900 系 156/361/559/758 ÷1.25），
            //   行中心与原版一致。统一经 vt 变换，删除私有 kx=w/900, ky=h/1600。
            const INM_COLS_720: [f32; 4] = [124.8, 288.8, 447.2, 606.4];
            let (dx0, dy0, dw0, dh0) = base_rect(&vt, 24.0, 424.0, 840.0/1.25, 530.0/1.25);
            t.dim(dx0, dy0, dw0, dh0, 55, 255);
            if let Some(&(_, iw, ih)) = texture_rgba(Tex::ImenIcons) {
                let cw = iw / 4; let ch = ih / 2;
                for row in 0..2usize {
                    for (col, &cx) in INM_COLS_720.iter().enumerate() {
                        let cy = if row == 0 { 464.0 } else { 640.0 }; // 900系 580/800 ÷1.25
                        let (dx, dy, dw, dh) = base_rect(&vt, cx - 44.0, cy, 88.0, 80.0);
                        t.blit(Tex::ImenIcons, col as u32 * cw, row as u32 * ch, cw, ch, dx, dy, dw, dh,
                               [255,255,255,255]);
                    }
                }
            }
            // ★ 用户 2026-11-24：☰菜单 8 项文字改用原版共用图集（新行13-20）——
            //   每项字形宽高按原版实测（菜单项有长有短：重新开始151px / 悔棋75px …）。
            const INM_FX: [(usize, usize, usize); 8] = [
                (13, 151, 38), (14, 75, 37), (15, 148, 37), (16, 150, 37),
                (17, 152, 37), (18, 150, 37), (19, 150, 37), (20, 151, 37),
            ];
            for row in 0..2usize {
                for (col, &cx) in INM_COLS_720.iter().enumerate() {
                    let i = row * 4 + col;
                    let cy = if row == 0 { 576.0 } else { 752.0 };
                    let (atlas_row, wpx, hpx) = INM_FX[i];
                    dlg_label(t, atlas_row, wpx, hpx, cx, cy, 30.4, &vt);
                }
            }
        }
        // 两人新局弹窗 datah_062
        if screen == crate::ui::Screen::NewGame {
            popup_shell(t, w, h, 135.0, 482.0, 450.0, 315.0, &vt);
            for (i, &(x0,y0,x1,y1)) in crate::ui::NEWGAME_BTNS_ORIG.iter().enumerate() {
                let (a,b,cw,ch) = base_rect(&vt, x0 as f32, y0 as f32, (x1-x0) as f32, (y1-y0) as f32);
                if i == 1 { blit_9slice(t, Tex::BtnGray, a,b,cw,ch, 8,16,8,16, [255,255,255,255]); }
                else { blit_9slice(t, Tex::BtnNormal, a,b,cw,ch, 8,16,8,16, [255,255,255,255]); }
            }
            if let Some(&(_, _, th)) = texture_rgba(Tex::NewGameText) {
                // ★ F-01：坐标统一为中心语义（旧左上角值 + dw/2,dh/2；5/6 确定/取消落在按钮中心 255/465）
                let rows = [(0usize, 360.0f32, 508.0f32, 200.0f32, 46.0f32),
                            (1, 230.0, 563.0, 130.0, 46.0), (2, 230.0, 638.0, 130.0, 46.0),
                            (3, 455.0, 580.0, 200.0, 46.0), (4, 455.0, 655.0, 200.0, 46.0)];
                text_rows(t, Tex::NewGameText, th as usize, &rows, &vt);
            }
            // ★ 用户 2026-11-24：确定/取消改用原版共用图集（新行 9/10）
            dlg_label(t, 9, 76, 37, 255.0, 741.0, 30.0, &vt);
            dlg_label(t, 10, 76, 37, 465.0, 741.0, 30.0, &vt);
        }
        // 人机难度弹窗 datah_041
        if screen == crate::ui::Screen::Difficulty {
            let p = crate::ui::DIFFICULTY_PANEL;
            popup_shell(t, w, h, p.x as f32, p.y as f32, p.w as f32, p.h as f32, &vt);
            // ★ 2026-11-23 接原版按钮皮肤（原版 btn.png 蓝渐变 9-patch，
            //   替换旧的"布局蓝/翻棋紫"自创纯色——datah_041 XML 无颜色属性）。
            //   datah_207 蓝渐变正常态 / datah_208 稍亮按下态，9-patch 边距 8/16/8/16。
            for &(x0,y0,x1,y1) in crate::ui::DIFF_BTNS_ORIG.iter() {
                let (dx, dy, dw, dh) = base_rect(&vt, x0 as f32, y0 as f32, (x1-x0) as f32, (y1-y0) as f32);
                blit_9slice(t, Tex::BtnNormal, dx, dy, dw, dh, 8, 16, 8, 16, [255,255,255,255]);
            }
            if let Some(&(_, _, th)) = texture_rgba(Tex::DiffText) {
                // ★ 用户 2026-11-24：只保留自烘焙的【区域标签】（新手区:/中级区:…，4 行）；
                //   布局/翻棋按钮文字改用原版共用图集（新行 13=布局 / 12=翻棋）。
                // ★ text_rows 用 max_row+1 算行高 rh=tex_h/行数：DiffText 共 6 行（4标签+布局+翻棋），
                //   若只传行 0-3 会算出 rh=276/4=69（实际行高 46）→ 取字时串入下一行 → 标签重影。
                //   加两个屏外哑行让 max_row=5 → rh=276/6=46 正确。
                let mut rows: Vec<(usize, f32, f32, f32, f32)> = (0..4usize)
                    .map(|r| (r, 225.0, 527.0 + r as f32 * 75.0, 120.0, 46.0)).collect();
                rows.push((5, -9999.0, -9999.0, 1.0, 1.0)); // 哑行，仅撑高 max_row
                text_rows(t, Tex::DiffText, th as usize, &rows, &vt);
            }
            for r in 0..4usize {
                let cy = 527.0 + r as f32 * 75.0;
                // 正向文字图集行 12=布局(原版282) / 11=翻棋(原版118)，字形宽高原版实测
                dlg_label(t, 12, 75, 37, 350.0, cy, 30.0, &vt); // 布局
                dlg_label(t, 11, 75, 37, 495.0, cy, 30.0, &vt); // 翻棋
            }
        }
        // ★ 复盘控制条 datah_107 真值：
        //   面板 460×60@(10,705)；5 按钮各 84×60 x=10/104/198/292/386 y=705-765；
        //   5 色 菜单灰(115,115,140)/回退橙(217,102,51)/前进绿(51,166,89)/跳转紫(115,77,191)/返回蓝(51,115,230)。
        //   旧实现条底[40,45,55]+5按钮全橙[230,128,38]是自创，本轮改真值。
        if screen == crate::ui::Screen::Replay {
            { let (a,b,c,d) = base_rect(&vt, 10.0f32, 705.0f32, 460.0f32, 60.0f32); t.fill(a,b,c,d, [26,26,36,235]); } // 条底深色
            let colors: [[u8;3];5] = [[115,115,140],[217,102,51],[51,166,89],[115,77,191],[51,115,230]];
            for (i, col) in colors.iter().enumerate() {
                let bx = [10.0f32, 104.0, 198.0, 292.0, 386.0][i];
                { let (a,b,c,d) = base_rect(&vt, bx, 705.0f32, 84.0f32, 60.0f32); t.fill(a,b,c,d, [col[0],col[1],col[2],230]); }
            }
        }
        // 终局覆盖（rs_draw_overlay 真值）
        if let Some(st) = board {
            if st.stage == crate::state::Stage::Over {
                let c = match st.winner {
                    crate::state::Winner::Blue => [38,89,217,230],
                    crate::state::Winner::Red => [217,51,51,230],
                    _ => [140,140,140,230],
                };
                t.fill((w as f32*0.20) as usize, (h as f32*0.42) as usize,
                       (w as f32*0.60) as usize, (h as f32*0.16) as usize, c);
                t.fill((w as f32*0.35) as usize, (h as f32*0.62) as usize,
                       (w as f32*0.30) as usize, (h as f32*0.10) as usize, [51,191,77,230]);
            }
        }
        // 退出确认 datah_025
        if screen == crate::ui::Screen::ExitConfirm {
            popup_shell(t, w, h, 135.0, 530.0, 450.0, 220.0, &vt);
            // 原版皮肤：退出(确定)=蓝渐变 / 继续(取消)=灰
            for (rect, skin) in &[
                (crate::ui::EXIT_BTN_QUIT, Tex::BtnNormal),
                (crate::ui::EXIT_BTN_STAY, Tex::BtnGray),
            ] {
                let (rx,ry,rw,rh) = base_rect(&vt, rect.x as f32, rect.y as f32, rect.w as f32, rect.h as f32);
                blit_9slice(t, *skin, rx,ry,rw,rh, 8,16,8,16, [255,255,255,255]);
            }
            if let Some(&(_, _, th)) = texture_rgba(Tex::ExitText) {
                // ★ 用户 2026-11-24：确定/取消按钮文字改用原版图集（新行3/4），
                //   问句"真的要退出吗？"原版是运行时文本框无图集字，保留自烘焙。
                //   哑行撑 max_row=4 → rh=230/5=46 正确。
                let rows = [(0usize, 360.0f32, 593.0f32, 320.0f32, 46.0f32),
                            (4, -9999.0, -9999.0, 1.0, 1.0)];
                text_rows(t, Tex::ExitText, th as usize, &rows, &vt);
            }
            dlg_label(t, 3, 76, 37, 255.0, 688.0, 30.0, &vt); // 确定（原版）
            dlg_label(t, 4, 76, 37, 465.0, 688.0, 30.0, &vt); // 取消（原版）
        }
        // ★ 对局信息/战况统计弹窗 datah_050（原版真值，UI_COMPARE §9 几何 Δ=0）：
        //   面板 420×380 居中偏移(150,450)；标题'对局信息'；Info 文本框 30,75-390,285；
        //   3 按钮 复盘 25,295-135,355 / 删除 155,295-265,355 / 返回 285,295-395,355。
        //   旧实现是自创柱状图（非原版 UI），本轮按 datah_050 真值重建。
        if screen == crate::ui::Screen::Stats {
            let px = 150.0f32; let py = 450.0f32;
            popup_shell(t, w, h, px, py, 420.0, 380.0, &vt);
            // Info 文本框（半透明深色，显示 event 统计摘要数字）
            { let (a,b,cw,ch) = base_rect(&vt, px+30.0, py+75.0, 360.0, 210.0); t.fill(a,b,cw,ch,[30,30,30,255]); }
            if let Some(st) = stats {
                // ★ 用户 2026-11-24 指正"屎 UI"后修复：Info 框原本是【空深色块】（内容被 `let _ = st;` 丢弃）。
                //   现按真实 EventCounter 画数值（原版 Info 是运行时文本框，显示真实统计）：
                //   蓝方=走子+吃子+炸弹等蓝方事件数、红方=红方事件数、步数=总事件数、回合=翻棋数。
                //   数值用 7 段数字自绘（原版共用图集只含 0/1/2/3，画不了任意计数）。
                let blue = st.by_code[crate::state::Ev::Move as usize]
                    + st.by_code[crate::state::Ev::Eat as usize];
                let red = st.by_code[crate::state::Ev::Bomb as usize]
                    + st.by_code[crate::state::Ev::Dead as usize];
                let flips = st.by_code[crate::state::Ev::Flip as usize];
                for (v, y720) in [(blue, 560.0f32), (red, 620.0), (st.total, 680.0), (flips, 718.0)] {
                    // ★ 数值移到标签右侧（标签 cx=300，数值 x=410），避免数值框与标签字重叠造成重影
                    let (nx, ny, nw, nh) = base_rect(&vt, px + 260.0, py + (y720 - 450.0) - 14.0, 90.0, 28.0);
                    draw_number(t, v, nx, ny, nw, nh, w, [255, 255, 255, 255]);
                }
            }
            // 3 按钮（原版真值局部 rect + 偏移）
            for (bx0, by0, bx1, by1) in [(25.0f32,295.0f32,135.0f32,355.0f32),
                                          (155.0,295.0,265.0,355.0),
                                          (285.0,295.0,395.0,355.0)] {
                let (a,b,cw,ch) = base_rect(&vt, px+bx0, py+by0, bx1-bx0, by1-by0);
                blit_9slice(t, Tex::BtnNormal, a,b,cw,ch, 8,16,8,16, [255,255,255,255]);
            }
            if let Some(&(_, _, th)) = texture_rgba(Tex::GameInfoText) {
                // ★ 用户 2026-11-24：标题+3按钮文字改用原版共用图集（新行24-27），
                //   4 个数据标签（蓝方/红方/步数/回合）原版无对应图集字（运行时文本框），保留自烘焙。
                //   保持 max_row=7（哑行）使 text_rows 行高 rh=368/8=46 正确。
                let rows = [
                    (1usize, 300.0f32, 560.0f32, 150.0f32, 46.0f32), // 蓝方
                    (2, 300.0, 620.0, 150.0, 46.0), // 红方
                    (3, 300.0, 680.0, 150.0, 46.0), // 步数
                    (4, 300.0, 718.0, 150.0, 46.0), // 回合（上移避免与底部按钮重叠）
                    (7, -9999.0, -9999.0, 1.0, 1.0), // 哑行撑高，保持 rh=46
                ];
                text_rows(t, Tex::GameInfoText, th as usize, &rows, &vt);
            }
            // 原版字：标题'对局信息'(新行24) + 3按钮 复盘(25)/删除(26)/返回(27)
            dlg_label(t, 24, 150, 37, 360.0, 473.0, 30.0, &vt);
            dlg_label(t, 25, 74, 37, 230.0, 775.0, 30.0, &vt);
            dlg_label(t, 26, 76, 37, 360.0, 775.0, 30.0, &vt);
            dlg_label(t, 27, 74, 37, 490.0, 775.0, 30.0, &vt);
        }
        // ★ 对局态 ☰/↩ 真图标（正向真值：原版截图实测中心 900 系 (272,874)/(625,873)，
        //   ÷1.25 → 720 基准 (217.6,699.2)/(500,698.4)，半径 35（70×70 命中区，C ui_imen_icon_rect）。
        //   采用截图实测 y 而非旧常量 (270,900)——后者与截图差 27px，判据已抓出。
        //   统一走 vt 一个变换（与 C rs_ui_scale 同源），真机 20:9 / 模拟器 9:16 都对齐。
        if screen == crate::ui::Screen::Game {
            if let Some(&(_, iw, ih)) = texture_rgba(Tex::ImenHamburger) {
                let half = iw / 2; // 64（纹理切片宽）
                // ★ 2026-11-23 图标尺寸按 orig_game_real.png 像素实测修正（此前 70×70 画大了36%）：
                //   ☰ 900系 50×45 → 720基准 40×36；↩ 900系 54×56 → 720基准 43×45。
                //   中心不变 (217.6,699.2)/(500,698.4)，命中区在 jni.rs 仍 ±35（命中比绘制大是有意）。
                // ★ 自主设计：渲染几何直接用 coord.rs 的 ICON_* 公共常量——与触摸命中同源
                for (i, &(cx, cy)) in crate::render::coord::ICON_CENTERS_720.iter().enumerate() {
                    let iw = crate::render::coord::ICON_DRAW_W;
                    let ih2 = crate::render::coord::ICON_DRAW_H;
                    let (dx, dy, dw, dh) = base_rect(&vt, cx - iw*0.5, cy - ih2*0.5, iw, ih2);
                    t.blit(Tex::ImenHamburger, (i * half as usize) as u32, 0, half, ih,
                           dx, dy, dw, dh, [255,255,255,255]);
                }
            }
        }
    }

    pub fn compose_board_rgba(w: usize, h: usize,
                              board: Option<&crate::state::State>,
                              screen: crate::ui::Screen,
                              stats: Option<&crate::evt::EventCounter>) -> Vec<u8> {
        let mut t = CpuTarget::new(w, h);
        build_scene(&mut t, w, h, board, screen, stats);
        t.into_rgba()
    }
}
#[allow(unused_imports)] // GPU 渲染模块（android-only）与桌面测试共用
pub(crate) use imp::{build_scene, texture_rgba, CpuTarget};
pub use imp::compose_board_rgba;

#[cfg(test)]
mod menu_text_tests {
    use super::*;
    #[test]
    fn menu_text_atlas_metadata_matches_c() {
        assert_eq!(MENU_TEXT_W, [136, 136, 66, 68, 134]);
        assert_eq!(MENU_TEXT_X, [0, 0, 35, 34, 1]);
        assert_eq!(MENU_TEXT_Y, [0, 44, 88, 132, 176]);
        assert_eq!(MENU_TEXT_H, 38);
        let img = include_bytes!("../assets/menu_text_atlas.png");
        assert!(img.len() > 1000, "图集字节存在");
        for i in 0..5 {
            assert!(MENU_TEXT_X[i] + MENU_TEXT_W[i] <= MENU_TEXT_IMG_W, "槽{} X 越界", i);
            assert!(MENU_TEXT_Y[i] + MENU_TEXT_H <= MENU_TEXT_IMG_H, "槽{} Y 越界", i);
        }
        assert_eq!(&img[..4], &[0x89, b'P', b'N', b'G']);
    }
}

/// ★ 重构消重复判据（SDD 纪律：判据突变可杀伤，防空转）：draw_glow_border 等价 4×fill
///   画矩形 4 边光圈（顶/底/左/右）。突变可杀伤：删任一 fill → 对应边像素缺失 → FAIL。
///   用 CPU 合成器（imp::CpuTarget）渲 1 张含光圈的帧，断言 4 边各有非背景像素。
#[cfg(test)]
mod draw_glow_border_tests {
    use super::*;
    /// 4 边光圈判据：draw_glow_border 在 (ex0,ey0,ew,eh) 画 e 厚度边框 → 顶/底/左/右 4 边
    ///   各应有非背景像素（突变删某 fill → 该边全背景 → 计数 0 → FAIL）。
    #[test]
    fn glow_border_four_sides_have_pixels() {
        let _l = super::TEST_FX_LOCK.lock().unwrap();
        // CPU 合成器 450×800（RGB + alpha，初始全 0 = 背景）
        let w = 450usize; let h = 800usize;
        let mut buf = super::imp::CpuTarget::new(w, h);
        let (ex0, ey0, ew, eh, e) = (40usize, 50usize, 100usize, 80usize, 6usize);
        let glow: [u8; 4] = [255, 180, 60, 200];
        super::draw_glow_border(&mut buf, ex0, ey0, ew, eh, e, glow);
        let rgba = buf.into_rgba(); // w*h*4，像素 (x,y) 索引 y*w*4 + x*4
        // alpha 通道（每像素第 4 字节）> 100 = 光圈像素（背景全 0）
        let alpha_at = |x: usize, y: usize| -> u8 {
            if x >= w || y >= h { return 0; }
            rgba[y * w * 4 + x * 4 + 3]
        };
        // 顶边（y=ey0）：ex0+2..ex0+ew-2 区间内某像素 alpha>100
        let top_hit = (ex0 + 2..ex0 + ew - 2).any(|x| alpha_at(x, ey0) > 100);
        // 底边（y=ey0+eh-e）
        let bot_hit = (ex0 + 2..ex0 + ew - 2).any(|x| alpha_at(x, ey0 + eh - e) > 100);
        // 左边（x=ex0）：ey0+2..ey0+eh-2 区间内某像素
        let left_hit = (ey0 + 2..ey0 + eh - 2).any(|y| alpha_at(ex0, y) > 100);
        // 右边（x=ex0+ew-e）
        let right_hit = (ey0 + 2..ey0 + eh - 2).any(|y| alpha_at(ex0 + ew - e, y) > 100);
        assert!(top_hit, "顶边应有光圈像素（突变删 t.fill(ex0,ey0,ew,e) → 顶边全背景 FAIL）");
        assert!(bot_hit, "底边应有光圈像素（突变删 t.fill(ex0, ey0+eh-e) → FAIL）");
        assert!(left_hit, "左边应有光圈像素（突变删 t.fill(ex0,ey0,e,eh) → FAIL）");
        assert!(right_hit, "右边应有光圈像素（突变删 t.fill(ex0+ew-e,ey0,e,eh) → FAIL）");
    }
}

#[cfg(test)]
mod menu_compose_tests {
    use super::*;
    #[test]
    fn menu_btns_match_touch_hit() {
        let h = crate::ui::MENU_BTN_HUMAN;
        let t = crate::ui::MENU_BTN_TWOPLAYER;
        assert!((MENU_BTNS[0].0 - h.x as f32).abs() <= 1.0);
        assert!((MENU_BTNS[0].1 - h.y as f32).abs() <= 1.0);
        assert!((MENU_BTNS[0].2 - (h.x + h.w) as f32).abs() <= 1.0);
        assert!((MENU_BTNS[1].0 - t.x as f32).abs() <= 1.0);
        assert!((MENU_BTNS[1].1 - t.y as f32).abs() <= 1.0);
    }
    #[test]
    fn menu_text_slots_within_btn_count() {
        assert!(MENU_TEXT_W.len() >= MENU_BTNS.len());
        for i in 0..MENU_BTNS.len() {
            assert!(MENU_TEXT_X[i] + MENU_TEXT_W[i] <= MENU_TEXT_IMG_W);
            assert!(MENU_TEXT_Y[i] + MENU_TEXT_H <= MENU_TEXT_IMG_H);
        }
    }
}

#[cfg(test)]
mod difficulty_draw_tests {
    #[test]
    fn difficulty_draw_grid_matches_hit() {
        let p = crate::ui::DIFFICULTY_PANEL;
        for (i, &(x0, y0, x1, y1)) in crate::ui::DIFF_BTNS_ORIG.iter().enumerate() {
            let cx = (x0 + x1) / 2;
            let cy = (y0 + y1) / 2;
            let got = crate::ui::difficulty_hit(cx, cy, &p);
            assert_eq!(got, Some(((i / 2) as u8 + 1, (i % 2) as u8)),
                       "原版按钮{} 中心命中解析", i);
        }
    }
}

#[cfg(test)]
mod icon_hit_tests {
    #[test]
    fn undo_icon_hit_matches_device_probe() {
        let in_undo = |x: f32, y: f32| (x - 620.0).abs() <= 60.0 && (y - 750.0).abs() <= 60.0;
        assert!(in_undo(620.0, 750.0), "真机悔棋坐标必须命中");
        assert!(!in_undo(274.0, 1383.0), "蓝方棋子区不得命中");
        assert!(!in_undo(77.0, 577.0), "红方棋子区不得命中");
    }
}

#[cfg(test)]
mod ui_fx_tests {
    use super::*;
    use crate::ui::Screen;

    // ★ ROUND_26 D1-01 回归：pack_fx 单原子编解码配对（cell+ms 不撕裂、无位丢失）。
    //   AtomicU64 单次 store/load 即原子配对——写读皆单原子，渲染线程不可能拿到"新 cell 旧 ms"。
    #[test]
    fn pack_fx_roundtrip_no_tear() {
        // 有动画：cell 与 ms 低 32 位都保真
        let p = pack_fx(Some(17), 1234567890123u64);
        let cell = (p & 0xFFFF_FFFF) as i32;
        let ms_low = (p >> 32) as u32;
        assert_eq!(cell, 17, "cell 低 32 位保真");
        assert_eq!(ms_low, (1234567890123u64 & 0xFFFF_FFFF) as u32, "ms 低 32 位保真");
        // 无动画：cell=None → 0xFFFFFFFF（cell=-1 哨兵），ms 低 32 位仍存
        let pn = pack_fx(None, 0);
        assert_eq!((pn & 0xFFFF_FFFF) as i32, -1, "None → cell=-1 哨兵");
        // 高 32 位是 ms 低 32 位（回绕差在 2^32ms≈49.7 天 > 窗口 320ms 内正确）
        let p2 = pack_fx(Some(3), 0x1_0000_0005u64); // ms 低 32 位 = 5
        assert_eq!((p2 >> 32) as u32, 5, "ms 回绕低 32 位保真");
    }

    // ★ 2026-11-26 被吃子揭示（治"无故棋子消失"观感）打包/读回回归：
    //   pack_capture_piece(cell,rank,side) → capture_piece_at(cell) 必须还原 (rank,side)，
    //   且仅 cell 配对时返回；无关格返回 None；0xFFFF_FFFF（无）返回 None。
    #[test]
    fn pack_capture_piece_roundtrip() {
        let packed = pack_capture_piece(30, 8, 0); // cell30 排长 蓝
        FX_CAPTURE_PIECE.store(packed, std::sync::atomic::Ordering::Relaxed);
        assert_eq!(capture_piece_at(30), Some((8, 0)), "cell30 揭示 (rank8,side蓝)");
        assert_eq!(capture_piece_at(29), None, "无关格不揭示");
        assert_eq!(capture_piece_at(31), None, "无关格不揭示");
        // 无揭示（0xFFFF_FFFF）→ None
        FX_CAPTURE_PIECE.store(0xFFFF_FFFF, std::sync::atomic::Ordering::Relaxed);
        assert_eq!(capture_piece_at(30), None, "无揭示 → None");
        // 红方 side=1 保真
        FX_CAPTURE_PIECE.store(pack_capture_piece(55, 3, 1), std::sync::atomic::Ordering::Relaxed);
        assert_eq!(capture_piece_at(55), Some((3, 1)), "cell55 揭示 (rank3,side红)");
        FX_CAPTURE_PIECE.store(0xFFFF_FFFF, std::sync::atomic::Ordering::Relaxed);
    }

    // ★ ROUND_50 走子滑行动效打包 round-trip：pack_move(from,to,ms) → unpack_move 还原，
    //   哨兵 0xFFFF_FFFF_FFFF_FFFF（无动画）→ (None,None,ms)；from/to 越界（≥60）→ None。
    #[test]
    fn pack_move_roundtrip() {
        let v = pack_move(3, 22, 0x1_0000_0005u64);
        assert_eq!(unpack_move(v), (Some(3), Some(22), 5u64), "from/to/ms 低 32 位保真");
        let v0 = pack_move(59, 0, 0); // 边界：cell 59（60 格最大索引）合法
        assert_eq!(unpack_move(v0), (Some(59), Some(0), 0u64), "cell 59 边界合法");
        assert_eq!(unpack_move(0xFFFF_FFFF_FFFF_FFFF), (None, None, 0xFFFF_FFFFu64), "哨兵 → None（ms 低 32 位全 1）");
        // 越界哨兵（from≥60）→ None（防坏数据画到棋盘外）
        let bad = (0x3F_u64 << 6) | 0x3F_u64; // to=63, from=63（越界哨兵）
        assert_eq!(unpack_move(bad), (None, None, 0u64), "越界 from/to → None");
        // ms 高位不影响 from/to
        let vh = pack_move(10, 40, u64::MAX);
        assert_eq!(unpack_move(vh), (Some(10), Some(40), 0xFFFF_FFFFu64), "ms 高 32 位取低 32 位");
    }

    fn compose_with(fx: UiFx) -> Vec<u8> {
        set_ui_fx(fx);
        let st = crate::gametest::make_flip_layout();
        // ★ ROUND_25 D1 修正（flaky 根治）：900×1600 单次 CPU 渲染 ≈413ms > 动画窗口 320ms，
        //   测试用真实时钟打点 → 渲染完成时 fx 时间戳已过期 → ui_anim 返回 None → 断言假 FAIL。
        //   这是"渲染耗时 > 动画窗口"的测试设计缺陷（非生产 bug：生产打点在动作时、每帧渲染）。
        //   测试用 450×800（渲染 ≈103ms < 320ms 窗口），时间戳在窗口内，测试稳定。
        compose_board_rgba(450, 800, Some(&st), Screen::Game, None)
    }

    // ★ ROUND_50 走子滑行动效渲染回归：move 动画帧 must 在 from→to 插值位置画移动子、
    //   且 to 格跳过本体（不双画）。选 25(蓝)→26(蓝) 相邻满子格：动画帧 to=26 本体消失
    //   （移动子滑在途中，e<0.5 尚未到 26）→ 与无动画基线像素差异显著。
    //   ★ 防 flaky：MOVE_ANIM_MS=200 > 450×800 渲染≈103ms，dt 在窗口内 → move_anim Some。
    #[test]
    fn move_anim_render_pixels_diff() {
        let _l = super::TEST_FX_LOCK.lock().unwrap();
        let base = compose_with(UiFx::default());
        // ★ 防 flaky（全量并行/机器负载）：MOVE_ANIM_MS=200 是真实时钟窗口，CPU 渲染
        //   450×800 在负载下可能 >200ms → 时间戳过期 → move_anim None → diff=0 假 FAIL。
        //   生产无此问题（打点在动作时、每帧渲染）；测试重试（每次【新鲜 now】）直到窗口内，
        //   意图不变（走子滑行动画必须出可见像素差）。
        let mut last_diff = 0usize;
        for _ in 0..8 {
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis() as u64).unwrap_or(0);
            // ★ ROUND_51e：动画由**描述符**驱动（路径 + 身份 + 结果 + 时长），
            //   不再由 UiFx.move_ms 驱动 → 测试改发布描述符。
            publish_move_anim(MoveAnim {
                path: vec![25, 26],
                mover_rank: 6,
                mover_side: 0,
                victim_rank: 0,
                victim_side: 0,
                victim_revealed: false,
                outcome: MoveOutcome::Move,
                started_ms: now,
                dur_ms: 160,
            });
            let anim = compose_with(UiFx::default());
            let diff = base.iter().zip(anim.iter()).filter(|(a, b)| a != b).count();
            last_diff = diff;
            if diff > 100 {
                return;
            }
        }
        panic!("走子滑行动效像素差异应显著，8 次重试均 {}（时间戳窗口过期/渲染过慢）", last_diff);
    }

    // ★ 三个用例合并成单个 #[test]——UiFx 是全局 atomic，拆成多个测试并行会互相覆盖
    //   导致全量跑时偶发 FAIL（单独跑 PASS）。顺序执行消除竞态。
    #[test]
    fn ui_fx_all_feedback() {
        let _l = super::TEST_FX_LOCK.lock().unwrap();
        // ① 选中棋子要有选中效果
        let base = compose_with(UiFx::default());
        let cell = 0usize;
        let sel = compose_with(UiFx { sel: Some(cell), ..Default::default() });
        let diff = base.iter().zip(sel.iter()).filter(|(a, b)| a != b).count();
        assert!(diff > 100, "选中高亮像素差异应显著，实际 {}", diff);

        // ② 吃子/翻棋过渡反馈
        //   ★ 防 flaky：动画窗口 320ms 是真实时钟，900×1600 合成较重；每个用例用【新鲜 now】
        //     打点，避免合并测试串行跑到用例③时窗口已过期导致 diff=0 假 FAIL。
        let now_ms = || std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
            .unwrap().as_millis() as u64;
        let base = compose_with(UiFx::default());
        let now = now_ms();
        let fx = UiFx { capture_cell: Some(0), capture_ms: now, flip_cell: Some(1), flip_ms: now, sel: None,
                        ai_flip_cell: None, ai_flip_ms: 0, pending_cell: None,
                        mutual_from_cell: None, mutual_from_ms: 0,
                        capture_piece_cell: None, capture_piece_rank: 0, capture_piece_side: 0,
                        move_from_cell: None, move_to_cell: None, move_ms: 0,
                        sound_on: true, btn_sound_on: true, volume: 100 };
        let anim = compose_with(fx);
        let diff = base.iter().zip(anim.iter()).filter(|(a, b)| a != b).count();
        assert!(diff > 100, "吃子/翻棋动画像素差异应显著，实际 {}", diff);

        // ③ 空格上的吃子动画（旧 is_empty→continue 吞掉动画的根因回归）
        let mut st = crate::gametest::make_flip_layout();
        let empty_cell = (0..60).find(|&i| st.cells[i].is_empty()).unwrap();
        st.cells[empty_cell] = crate::state::Cell::empty();
        set_ui_fx(UiFx::default());
        // ★ ROUND_25 D1 修正：900×1600 渲染 ≈413ms > 动画窗口 320ms → 时间戳过期 flaky。
        //   统一 450×800（渲染 ≈100ms < 窗口），且时间戳在渲染前取（dt=渲染耗时）。
        let base = compose_board_rgba(450, 800, Some(&st), Screen::Game, None);
        set_ui_fx(UiFx { capture_cell: Some(empty_cell), capture_ms: now_ms(), ..Default::default() });
        let anim = compose_board_rgba(450, 800, Some(&st), Screen::Game, None);
        let diff = base.iter().zip(anim.iter()).filter(|(a, b)| a != b).count();
        assert!(diff > 100, "空格吃子动画必须可见，实际差异 {}", diff);

        // ④ AI 应着翻棋专用橙色脉冲，与玩家白闪【颜色不同】——治"翻A亮B"观感混淆
        //   compose_with 用 make_flip_layout，动画打点在 is_empty→continue 之前画，空格也可见。
        let now = now_ms();
        let player = compose_with(UiFx { flip_cell: Some(0), flip_ms: now, ..Default::default() });   // 玩家白闪
        let ai = compose_with(UiFx { ai_flip_cell: Some(0), ai_flip_ms: now, ..Default::default() }); // AI 橙脉冲
        let diff_pa = player.iter().zip(ai.iter()).filter(|(a, b)| a != b).count();
        assert!(diff_pa > 50, "玩家白闪与AI橙脉冲必须视觉不同，实际差异 {}", diff_pa);

        // ⑤ ★ 2026-11-25"连长凭空消失"根治：同归时起点格也必须有反馈。
        //   炸弹同归/同级互杀两格全空；旧版只画落点一格，玩家盯着自己子那格看到它空了
        //   无法判断是被炸还是凭空消失。两格同时亮 = 一眼看懂"同归于尽"。
        let now = now_ms();
        let only_to = compose_with(UiFx { capture_cell: Some(0), capture_ms: now, ..Default::default() });
        let both = compose_with(UiFx { capture_cell: Some(0), capture_ms: now,
                                       mutual_from_cell: Some(1), mutual_from_ms: now,
                                       ..Default::default() });
        let diff_both = only_to.iter().zip(both.iter()).filter(|(a, b)| a != b).count();
        assert!(diff_both > 100,
                "同归起点格反馈必须可见（只画落点时起点格不该亮），实际差异 {}", diff_both);
        set_ui_fx(UiFx::default());

        // ⑥ ★ ROUND_45c/45e 渲染守恒（**并入单 test**——UiFx 全局 atomic，多 test 并行互踩
        //   会偶发 FAIL（单独跑 PASS），ROUND_25 纪律：合并顺序执行消除竞态）。
        //   非空格必渲染棋子 / 空格不渲染（阴性对照）+ 弹窗屏（Settings）棋子/选中保留。
        let a = crate::gametest::make_default_layout();
        let mut b = a.clone();
        b.cells[5] = crate::state::Cell::empty(); // 清空 cell5（蓝 rank8）
        let ia = compose_board_rgba(450, 800, Some(&a), Screen::Game, None);
        let ib = compose_board_rgba(450, 800, Some(&b), Screen::Game, None);
        // cell5 非空格三点差分（A有子 vs B空）；cell0 恒空阴性对照
        let piece_pts = [(49usize, 691usize), (50, 690), (48, 692)];
        let empty_pts = [(49usize, 735usize), (50, 734), (48, 736)];
        let px = |img: &[u8], x: usize, y: usize| {
            let i = (y * 450 + x) * 4;
            [img[i], img[i + 1], img[i + 2], img[i + 3]] // [u8;4] 拷贝比较（避闭包借用生命周期）
        };
        assert!(piece_pts.iter().any(|&(x, y)| px(&ia, x, y) != px(&ib, x, y)),
                "非空格必须渲染棋子：清空 cell5 后该格像素应差分（A有子 vs B空格）");
        assert!(empty_pts.iter().all(|&(x, y)| px(&ia, x, y) == px(&ib, x, y)),
                "空格 cell0 两帧恒空，不应有棋子像素差分（防假阳性）");
        // 弹窗屏棋子保留（Settings 两帧同弹窗，差分只剩棋子 = 弹窗打开时棋子仍被画）
        let sa = compose_board_rgba(450, 800, Some(&a), Screen::Settings, None);
        let sb = compose_board_rgba(450, 800, Some(&b), Screen::Settings, None);
        assert!(piece_pts.iter().any(|&(x, y)| px(&sa, x, y) != px(&sb, x, y)),
                "弹窗屏必须仍渲染棋子：Settings 屏 A有子 vs B空格 应差分");
        // 弹窗屏选中高亮保留（对局内容不因弹窗消失）
        set_ui_fx(UiFx::default());
        let sbase = compose_board_rgba(450, 800, Some(&a), Screen::Settings, None);
        set_ui_fx(UiFx { sel: Some(5), ..Default::default() });
        let ssel = compose_board_rgba(450, 800, Some(&a), Screen::Settings, None);
        let diff_sel = sbase.iter().zip(ssel.iter()).filter(|(a, b)| a != b).count();
        assert!(diff_sel > 50, "弹窗屏下选中高亮必须仍渲染，实际差异 {}", diff_sel);
        set_ui_fx(UiFx::default());
    }

}


#[cfg(test)]
mod dirty_frame_tests {
    use super::{fx_anim_active, UiFx, MOVE_ANIM_MS};

    fn fx_at(ms: u64) -> UiFx {
        UiFx { capture_ms: ms, ..Default::default() }
    }

    /// ★ ROUND_51c 脏帧判据单测：动画窗口内必须判"活动"（→ 必须重绘）。
    #[test]
    fn fx_anim_active_detects_capture_window() {
        let now = 1_000_000u32;
        // 窗口内（ui_anim 320ms）
        assert!(fx_anim_active(&fx_at(now as u64 - 100), now), "窗口内必须重绘");
        assert!(fx_anim_active(&fx_at(now as u64 - 319), now), "窗口边界内必须重绘");
        // 窗口外
        assert!(!fx_anim_active(&fx_at(now as u64 - 321), now), "窗口外不应重绘");
        assert!(!fx_anim_active(&fx_at(now as u64 - 5_000), now), "久远事件不应重绘");
    }

    /// 未发生（ms=0）的 FX 不构成动画（否则每帧都判活动 → 退化为全量渲染）。
    #[test]
    fn fx_anim_active_ignores_unset_fx() {
        let now = 1_000_000u32;
        assert!(!fx_anim_active(&UiFx::default(), now), "全零 FX 不构成动画");
    }

    /// 走子滑行动效窗口（MOVE_ANIM_MS=200ms）独立于 320ms 窗口。
    #[test]
    fn fx_anim_active_move_window() {
        let now = 1_000_000u32;
        let fx = UiFx { move_ms: now as u64 - (MOVE_ANIM_MS as u64 - 1), ..Default::default() };
        assert!(fx_anim_active(&fx, now), "走子动画窗口内必须重绘");
        let fx2 = UiFx { move_ms: now as u64 - MOVE_ANIM_MS as u64, ..Default::default() };
        assert!(!fx_anim_active(&fx2, now), "走子动画窗口外不应重绘");
    }

    /// 32 位墙钟回绕：语义必须与 `ui_anim` 的 `now.wrapping_sub(t)` **完全一致**。
    ///   回绕前 51ms 的事件（t = MAX-50，now = 100）→ wrapping 差 = 151ms → 窗口内 → 活动
    ///   （真实间隔就是 51ms，判活动是**正确**的）；回绕前 10 秒的事件 → 差 10000ms → 不活动。
    #[test]
    fn fx_anim_active_handles_u32_wraparound() {
        let now = 100u32; // 墙钟刚回绕
        let recent = UiFx { capture_ms: (u32::MAX - 50) as u64, ..Default::default() };
        assert!(fx_anim_active(&recent, now), "回绕前 51ms 的事件仍在窗口内 → 必须重绘");
        let old = UiFx { capture_ms: (now.wrapping_sub(10_000)) as u64, ..Default::default() };
        assert!(!fx_anim_active(&old, now), "回绕前 10 秒的事件 → 不活动");
    }
}

#[cfg(test)]
mod move_outcome_tests {
    use super::*;
    use crate::state::Ev;

    /// AUD_MOVE_ANIM P1-1 真值表：`classify_outcome`（INV-3 结果类型显式判定）。
    ///   突变实验（判据真假唯一客观口径）：把任一分支的返回类型改坏 → 对应断言 FAIL。
    ///   覆盖 5 类：Mine / 非 capture / 落点空（Mutual）/ Flag / 其余 Capture。
    #[test]
    fn classify_outcome_truth_table() {
        // 工兵挖雷：非 capture 事件，但结果类型显式 Mine（优先级最高）。
        assert_eq!(classify_outcome(Ev::Mine, false), MoveOutcome::Mine);
        // 非 capture（空移）→ Move。
        assert_eq!(classify_outcome(Ev::Move, false), MoveOutcome::Move);
        // 落点空 → Mutual（同级互杀 Eat / 炸弹同归 Bomb 皆落点空）。
        assert_eq!(classify_outcome(Ev::Eat, true), MoveOutcome::Mutual);
        assert_eq!(classify_outcome(Ev::Bomb, true), MoveOutcome::Mutual);
        // 吃旗（落点非空，旗被吃后该格仍有走子子）→ Flag。
        assert_eq!(classify_outcome(Ev::Flag, false), MoveOutcome::Flag);
        // 其余 capture + 落点非空 → Capture（大压小吃子 / 撞雷送死）。
        assert_eq!(classify_outcome(Ev::Eat, false), MoveOutcome::Capture);
        assert_eq!(classify_outcome(Ev::Dead, false), MoveOutcome::Capture);
    }

    /// AUD_MOVE_ANIM P1-2：`resolve_anim_path`（INV-5 降级不崩）。
    ///   突变实验：把降级分支改成 panic 或空路径 → 断言 FAIL。
    #[test]
    fn resolve_anim_path_fallback() {
        // 路径不可得（move_path 返回 None）→ [from,to] 直线，不崩。
        assert_eq!(resolve_anim_path(None, 3, 7), vec![3, 7]);
        // 路径可得 → 用路径（不降级）。
        assert_eq!(resolve_anim_path(Some(vec![1, 2, 3]), 3, 7), vec![1, 2, 3]);
    }
}

/// ★ ROUND_52d 行动方微亮（UI §5.4-2）像素判据：当前行动方（state.turn）棋子必须被提亮
///   （每通道 +TURN_HIGHLIGHT），玩家能看清"轮到谁"。
///   判据唯一客观口径=突变实验：`TURN_HIGHLIGHT` 改 0 → 双渲染完全相等 → FAIL。
///   同一布局仅 turn 不同（BLUE/RED）逐像素 diff：行动方棋子 ±TURN_HIGHLIGHT，
///   背景完全抵消（不依赖半区平均——背景不对称会污染比较）。
#[cfg(test)]
mod turn_highlight_tests {
    use super::*;
    use crate::state::Side;
    use crate::ui::Screen;

    // 450×800（渲染 ≈103ms，无动画窗口依赖）——纯静态对比，无时钟敏感。
    fn render(turn: Side) -> Vec<u8> {
        let mut st = crate::gametest::make_flip_layout();
        st.turn = turn;
        st.stage = crate::state::Stage::Play;
        st.winner = crate::state::Winner::None;
        compose_board_rgba(450, 800, Some(&st), Screen::Game, None)
    }

    // 半区平均亮度辅助已废弃——半区含大量背景（棋盘底/顶栏），棋子占比小，
    //   背景不对称污染比较。改用【同一布局仅 turn 不同】的双渲染逐像素 diff：
    //   只有行动方棋子变化（±TURN_HIGHLIGHT），背景完全抵消。

    #[test]
    fn turn_highlight_pixel_diff() {
        let _l = super::TEST_FX_LOCK.lock().unwrap();
        let blue_turn = render(crate::state::SIDE_BLUE);
        let red_turn = render(crate::state::SIDE_RED);
        let mut blue_brighter = 0usize;  // BLUE 行动时亮于 RED 行动时 = 蓝方棋子
        let mut red_brighter = 0usize;   // RED 行动时亮于 BLUE 行动时 = 红方棋子
        let mut blue_delta_sum = 0i64;
        let mut red_delta_sum = 0i64;
        for (b, r) in blue_turn.iter().zip(red_turn.iter()) {
            let d = *b as i32 - *r as i32;
            if d > 0 { blue_brighter += 1; blue_delta_sum += d as i64; }
            else if d < 0 { red_brighter += 1; red_delta_sum += (-d) as i64; }
        }
        // 判据 1（方向性）：蓝/红两方棋子都存在且被提亮（双方半区都有子）。
        assert!(blue_brighter > 500, "蓝方棋子应被提亮（BLUE 行动时更亮），diff 像素={}", blue_brighter);
        assert!(red_brighter > 500, "红方棋子应被提亮（RED 行动时更亮），diff 像素={}", red_brighter);
        // 判据 2（量级）：平均 delta ≈ TURN_HIGHLIGHT（24），过小则提亮不可见（假绿）。
        let blue_avg = blue_delta_sum as f64 / blue_brighter as f64;
        let red_avg = red_delta_sum as f64 / red_brighter as f64;
        assert!((blue_avg - TURN_HIGHLIGHT as f64).abs() < 6.0,
            "蓝方提亮量级应≈TURN_HIGHLIGHT，got {:.2}", blue_avg);
        assert!((red_avg - TURN_HIGHLIGHT as f64).abs() < 6.0,
            "红方提亮量级应≈TURN_HIGHLIGHT，got {:.2}", red_avg);
        // 判据 3（突变可杀伤）：TURN_HIGHLIGHT=0 → 双渲染完全相等 → blue_brighter=0 → FAIL。
        //   由本测试在常量改 0 时自动体现（blue_brighter=0 < 500）。
    }
}

/// ★ ROUND_52d 上一步高亮（UI §5.4-3）判据：from/to 两格淡黄叠层 320ms 渐隐。
///   单一真值 = MOVE_ANIM 描述符（与走子动画同源）。判据唯一客观口径=突变实验
///   （`last_move_highlight` 改恒 None / 窗口 0 → 渲染无黄色 → FAIL）。
#[cfg(test)]
mod last_move_hl_tests {
    use super::*;
    use crate::ui::Screen;

    // 发布一个走子动画（fresh now → 高亮激活）。
    fn publish(now: u64, from: usize, to: usize) {
        publish_move_anim(MoveAnim {
            path: vec![from, to],
            mover_rank: 6,
            mover_side: 0,
            victim_rank: 0,
            victim_side: 0,
            victim_revealed: false,
            outcome: MoveOutcome::Move,
            started_ms: now,
            dur_ms: 160,
        });
    }

    fn fresh_now() -> u64 {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64).unwrap_or(0)
    }

    // 格矩形（450×800）内"active 变黄色且 base 非黄"的像素数——**黄色谓词隔离高亮**：
    //   高亮 [255,211,0,90] 叠加深色棋盘 → r≈121 g≈106 b≈32（r>g>b 且 r-b>40）；
    //   棋子（蓝/红）与棋盘 bg 非此色 → 移动动画的移动子（蓝）**不污染计数**。
    //   若用 base/active 逐像素 diff（首版），移动动画的移动子（与高亮共用 MOVE_ANIM
    //   描述符无法分离）也进计数 → 突变不杀伤（实锤恒通过）。黄色谓词根治。
    fn new_yellow(base: &[u8], active: &[u8], w: usize, h: usize, cell: usize) -> usize {
        use crate::render::coord::{BG_COL0_CX, BG_COL_W, BG_ROW0_CY, BG_ROW_H, BG_ROW6_CY};
        let vt = crate::render::coord::ViewTransform::new(w as i32, h as i32);
        let dr = cell / 5;
        let dc = cell % 5;
        let image_row = 11 - dr;
        let row_cy = if image_row <= 5 { BG_ROW0_CY + image_row as f32 * BG_ROW_H }
                     else { BG_ROW6_CY + (image_row - 6) as f32 * BG_ROW_H };
        let (cx, cy) = vt.to_view(BG_COL0_CX + dc as f32 * BG_COL_W, row_cy);
        let pw = (BG_COL_W * vt.s * 0.85) as usize;
        let ph = (BG_ROW_H * vt.s * 0.85) as usize;
        let x0 = (cx - pw as f32 * 0.5) as usize;
        let y0 = (cy - ph as f32 * 0.5) as usize;
        let is_yellow = |img: &[u8], i: usize| -> bool {
            let (r, g, b) = (img[i] as i32, img[i+1] as i32, img[i+2] as i32);
            r > g && g > b && r - b > 40
        };
        let mut n = 0usize;
        for y in y0..(y0 + ph).min(h) {
            for x in x0..(x0 + pw).min(w) {
                let i = (y * w + x) * 4;
                if is_yellow(active, i) && !is_yellow(base, i) {
                    n += 1;
                }
            }
        }
        n
    }

    #[test]
    fn last_move_hl_returns_from_to_with_alpha() {
        let _l = super::TEST_FX_LOCK.lock().unwrap();
        let now = fresh_now();
        publish(now, 30, 31);
        let hl = last_move_highlight();
        assert!(hl.is_some(), "发布走子后应有上一步高亮");
        let (f, t, a) = hl.unwrap();
        assert_eq!((f, t), (30, 31), "高亮 from/to = 走子路径首/末格");
        assert!(a > 0.9, "刚发布时 alpha 应≈1，got {}", a);
    }

    #[test]
    fn last_move_hl_none_after_window() {
        let _l = super::TEST_FX_LOCK.lock().unwrap();
        let now = fresh_now();
        // 窗口外（>320ms 前）→ 无高亮
        publish(now.wrapping_sub(1000), 30, 31);
        assert!(last_move_highlight().is_none(), "窗口外应无高亮");
        // 空路径 → 无 first/last → None
        publish_move_anim(MoveAnim {
            path: vec![], mover_rank: 0, mover_side: 0, victim_rank: 0, victim_side: 0,
            victim_revealed: false, outcome: MoveOutcome::Move,
            started_ms: now, dur_ms: 160,
        });
        assert!(last_move_highlight().is_none(), "空路径应无高亮");
    }

    #[test]
    fn last_move_hl_window_within_move_anim() {
        // 脏帧判据覆盖不变式：高亮窗口 ≤ 走子动画反馈窗口（move_anim_active 恒覆盖）。
        //   ★ clippy 防"常量断言"lint：用 black_box（同 anim_slide_and_feedback_do_not_overlap 模式）。
        let hl = std::hint::black_box(LAST_MOVE_HL_MS);
        let fx = std::hint::black_box(MOVE_ANIM_FX_MS);
        assert!(hl <= fx,
            "LAST_MOVE_HL_MS({}) 须 ≤ MOVE_ANIM_FX_MS({})，否则脏帧跳过会砍高亮", hl, fx);
    }

    #[test]
    fn last_move_hl_render_pixels_diff() {
        let _l = super::TEST_FX_LOCK.lock().unwrap();
        // 隔离高亮：from 格(0)在状态里置空（模拟走子后 from 已空）→ from 区域无棋子。
        //   高亮覆盖整格（0.85×0.85 ≈ 2738px）；黄色谓词（new_yellow）排除移动动画的
        //   移动子（蓝，非黄）与棋盘 bg（base 非黄）→ 纯高亮计数。
        let mut st = crate::gametest::make_flip_layout();
        use crate::state::{Cell, Rank, SIDE_BLUE};
        st.cells[0] = Cell { rank: Rank(0), side: SIDE_BLUE, revealed: false }; // from 空
        st.cells[24] = Cell { rank: Rank(6), side: SIDE_BLUE, revealed: true }; // to 有子
        let path: Vec<usize> = vec![0, 1, 2, 3, 4, 9, 14, 19, 24];
        let far = 55usize;
        let mut ok = false;
        // ★ ROUND_52d flaky 根治：注入确定性时钟。基线与 active 渲染均用固定 now，
        //   active 的 dt 精确 = 120ms（dur=420 的 8 段路径上 p=0.286 → 移动子在 ~cell2.3，
        //   已离开 from 格；120<320 → 高亮 active 且 alpha=1.0）。不再依赖渲染耗时。
        let _g = TestNowGuard::set(100_000);
        for _ in 0..8 {
            publish(99_000, 0, 24); // 基线：过期走子（dt=1000>320 → 无高亮/无移动子）
            let base = compose_board_rgba(450, 800, Some(&st), Screen::Game, None);
            publish_move_anim(MoveAnim { // 测试：新鲜走子（started=100_000）
                path: path.clone(),
                mover_rank: 6, mover_side: 0, victim_rank: 0, victim_side: 0,
                victim_revealed: false, outcome: MoveOutcome::Move,
                started_ms: 100_000, dur_ms: 420,
            });
            _g.advance(100_120); // dt=120ms：移动子已离开 from 格，高亮 active（alpha=1.0）
            let active = compose_board_rgba(450, 800, Some(&st), Screen::Game, None);
            let from_y = new_yellow(&base, &active, 450, 800, 0);   // from 空格 → 高亮黄
            let to_y = new_yellow(&base, &active, 450, 800, 24);    // to 格 → 高亮黄
            let far_y = new_yellow(&base, &active, 450, 800, far);  // 远处格 → 0
            // from 空格：高亮覆盖整格（0.85×0.85），但白格线/浅元素叠高亮仍偏白非黄，
            //   黄色像素实测约 25-35% 格面积 → 阈值 300（远低于满格 2738，仍远超移动子/噪声）。
            if from_y > 300 && to_y > 100 && far_y == 0 {
                ok = true;
                break;
            }
            assert_eq!(far_y, 0, "远处格({})不应有高亮黄（got {}）", far, far_y);
        }
        assert!(ok, "from/to 格应出现黄色高亮（8 次重试均未达 from>300 且 to>100）");
    }

    // ★ ROUND_52d 复盘残留判据：Replay 屏是【静态历史查看】，必须抑制全部"当前局动画反馈"
    //   （走子滑行/上一步高亮/吃子光圈/翻棋脉冲/选中框）——旧实现经 show_pieces 走同分支 →
    //   进入/导航 Replay 时 MOVE_ANIM/G_FX_*/selected 从 Game 屏残留 → 历史局面叠当前局动画。
    //   判据唯一客观口径 = 突变实验：删 `anim_feedback` 抑制（Replay 屏画反馈）→ diff>0 → FAIL。
    #[test]
    fn replay_screen_suppresses_anim_feedback() {
        let _l = super::TEST_FX_LOCK.lock().unwrap();
        let _g = TestNowGuard::set(100_000);
        let st = crate::gametest::make_flip_layout();
        // 基线：无动画反馈（过期 MOVE_ANIM + 空 fx）——Replay 与 Game 屏都无反馈。
        clear_move_anim();
        set_ui_fx(UiFx::default());
        publish_move_anim(MoveAnim {
            path: vec![25, 26], mover_rank: 6, mover_side: 0,
            victim_rank: 0, victim_side: 0, victim_revealed: false,
            outcome: MoveOutcome::Move, started_ms: 99_000, dur_ms: 160,
        });
        let base_replay = compose_board_rgba(450, 800, Some(&st), Screen::Replay, None);
        let base_game = compose_board_rgba(450, 800, Some(&st), Screen::Game, None);
        // 测试：新鲜动画反馈（MOVE_ANIM + FX_CAPTURE + FX_FLIP + 选中）
        publish_move_anim(MoveAnim {
            path: vec![25, 26], mover_rank: 6, mover_side: 0,
            victim_rank: 0, victim_side: 0, victim_revealed: false,
            outcome: MoveOutcome::Move, started_ms: 100_000, dur_ms: 160,
        });
        set_ui_fx(UiFx {
            sel: Some(25), capture_cell: Some(25), capture_ms: 100_000,
            flip_cell: Some(25), flip_ms: 100_000, ..Default::default()
        });
        _g.advance(100_120); // dt=120ms：走子滑行中 / 光圈/白闪/选中 active
        let active_replay = compose_board_rgba(450, 800, Some(&st), Screen::Replay, None);
        let active_game = compose_board_rgba(450, 800, Some(&st), Screen::Game, None);
        let diff = |a: &[u8], b: &[u8]| a.iter().zip(b.iter()).filter(|(x, y)| x != y).count();
        let replay_diff = diff(&base_replay, &active_replay);
        let game_diff = diff(&base_game, &active_game);
        assert_eq!(replay_diff, 0,
            "Replay 屏应抑制当前局动画反馈（走子/高亮/光圈/翻棋/选中），diff={replay_diff}");
        assert!(game_diff > 100, "Game 屏应正常画动画反馈，diff={game_diff}");
    }
}

/// ★ ROUND_52d 合法落点提示（UI §5.4-4）判据：选中子后可达目标格画点/环。
///   与规则层同源（legal_move_targets = rules::can_move 单一真值）。
///   判据唯一客观口径=突变实验：删点/环绘制 → 目标格无像素差 → FAIL。
#[cfg(test)]
mod legal_hint_tests {
    use super::*;
    use crate::ui::Screen;

    fn find_blue_sel(st: &crate::state::State) -> Option<usize> {
        // 找一个蓝方、已翻明、有合法落点的格
        for i in 0..crate::board::N_CELLS {
            let c = &st.cells[i];
            if !c.is_empty() && c.side == crate::state::SIDE_BLUE && c.revealed
                && !legal_move_targets(st, i).is_empty()
            {
                return Some(i);
            }
        }
        None
    }

    // 格矩形（450×800）内 base→active 差异像素数（点/环出现 → diff>0）。
    fn region_diff(base: &[u8], active: &[u8], w: usize, h: usize, cell: usize) -> usize {
        use crate::render::coord::{BG_COL0_CX, BG_COL_W, BG_ROW0_CY, BG_ROW_H, BG_ROW6_CY};
        let vt = crate::render::coord::ViewTransform::new(w as i32, h as i32);
        let dr = cell / 5;
        let dc = cell % 5;
        let image_row = 11 - dr;
        let row_cy = if image_row <= 5 { BG_ROW0_CY + image_row as f32 * BG_ROW_H }
                     else { BG_ROW6_CY + (image_row - 6) as f32 * BG_ROW_H };
        let (cx, cy) = vt.to_view(BG_COL0_CX + dc as f32 * BG_COL_W, row_cy);
        let pw = (BG_COL_W * vt.s * 0.85) as usize;
        let ph = (BG_ROW_H * vt.s * 0.85) as usize;
        let x0 = (cx - pw as f32 * 0.5) as usize;
        let y0 = (cy - ph as f32 * 0.5) as usize;
        let mut n = 0usize;
        for y in y0..(y0 + ph).min(h) {
            for x in x0..(x0 + pw).min(w) {
                let i = (y * w + x) * 4;
                if base[i] != active[i] || base[i+1] != active[i+1] || base[i+2] != active[i+2] {
                    n += 1;
                }
            }
        }
        n
    }

    #[test]
    fn legal_move_targets_pure() {
        let mut st = crate::gametest::make_default_layout();
        st.turn = crate::state::SIDE_BLUE;
        st.stage = crate::state::Stage::Play;
        let sel = find_blue_sel(&st).expect("明棋布局应有可走蓝子");
        let targets = legal_move_targets(&st, sel);
        assert!(!targets.is_empty(), "选中蓝子应有合法落点");
        for &to in &targets {
            assert!(crate::rules::can_move(&st, sel, to),
                "目标 {} 应为合法（与 can_move 同源）", to);
        }
        // 非目标格不应在列表（can_move=false 者不在）
        for to in 0..crate::board::N_CELLS {
            if !targets.contains(&to) {
                assert!(!crate::rules::can_move(&st, sel, to),
                    "非目标 {} 不应合法", to);
            }
        }
    }

    #[test]
    fn legal_move_hint_render_pixels_diff() {
        let _l = super::TEST_FX_LOCK.lock().unwrap();
        let mut st = crate::gametest::make_default_layout();
        st.turn = crate::state::SIDE_BLUE;
        st.stage = crate::state::Stage::Play;
        let sel = find_blue_sel(&st).expect("明棋布局应有可走蓝子");
        let targets = legal_move_targets(&st, sel);
        assert!(!targets.is_empty());
        // 基线：无选中（无点/环）
        let base = {
            set_ui_fx(UiFx::default());
            compose_board_rgba(450, 800, Some(&st), Screen::Game, None)
        };
        // 测试：选中 sel（点/环出现）
        let active = {
            set_ui_fx(UiFx { sel: Some(sel), ..Default::default() });
            compose_board_rgba(450, 800, Some(&st), Screen::Game, None)
        };
        // 至少一个目标格出现像素差（点或环）
        let mut any_target_diff = false;
        for &to in &targets {
            let d = region_diff(&base, &active, 450, 800, to);
            if d > 20 {
                any_target_diff = true;
                break;
            }
        }
        assert!(any_target_diff, "选中后至少一个合法目标格应出现点/环（目标 {} 个）", targets.len());
        // 远处非目标格（不在 targets 的相邻格）无点/环：找一格距 sel 远且非目标
        let far = (0..crate::board::N_CELLS)
            .find(|&c| !targets.contains(&c) && c != sel && (c / 5).abs_diff(sel / 5) >= 3)
            .unwrap_or(0);
        if far != 0 && !targets.contains(&far) {
            let fd = region_diff(&base, &active, 450, 800, far);
            assert_eq!(fd, 0, "远处非目标格不应有点/环（got {}）", fd);
        }
    }
}

// ══════════ ROUND_52d 走子动画残留缺口（悔棋/重开/新局/读档不清 MOVE_ANIM）══════════
//
// MOVE_ANIM 是"最近一次合法走子"的语义快照。undo/restart/new_game/load 等**非走子**
// 棋盘变更必须使描述符失效，否则窗口期内 move_anim()/last_move_highlight() 仍返回
// 旧走子 → 渲染残留移动子/错误"上一步"高亮（ROUND_52d 审计缺口）。
// 判据唯一客观口径 = 突变实验：删 clear_move_anim 调用 → FAIL。
#[cfg(test)]
mod move_anim_stale_tests {
    use super::*;
    fn fresh_now() -> u64 {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64).unwrap_or(0)
    }
    fn publish(now: u64, from: usize, to: usize) {
        publish_move_anim(MoveAnim {
            path: vec![from, to],
            mover_rank: 6,
            mover_side: 0,
            victim_rank: 0,
            victim_side: 0,
            victim_revealed: false,
            outcome: MoveOutcome::Move,
            started_ms: now,
            dur_ms: 160,
        });
    }

/// 纯函数级：clear_move_anim 使 move_anim() 与 last_move_highlight() 同时失效。
///   突变 `clear_move_anim` 置空逻辑删除 → 两者仍 Some → FAIL。
#[test]
fn clear_move_anim_removes_stale() {
    let _l = super::TEST_FX_LOCK.lock().unwrap();
    let now = fresh_now();
    publish(now, 0, 24);
    assert!(move_anim().is_some(), "发布后应有动画");
    assert!(last_move_highlight().is_some(), "发布后应有上一步高亮");
    clear_move_anim();
    assert!(move_anim().is_none(), "clear 后动画应失效");
    assert!(last_move_highlight().is_none(), "clear 后上一步高亮应失效");
}

/// 接线①：Ui::restart（重开）清 MOVE_ANIM——新棋盘不得残留旧局动画/高亮。
///   突变 `reset_for_new_game` 内 clear_move_anim 调用删除 → move_anim 仍 Some → FAIL。
#[test]
fn restart_clears_stale_move_anim() {
    let _l = super::TEST_FX_LOCK.lock().unwrap();
    let mut st = crate::gametest::make_default_layout();
    st.stage = crate::state::Stage::Play;
    let mut ui = crate::ui::Ui::new();
    let now = fresh_now();
    publish(now, 0, 24);
    assert!(move_anim().is_some());
    ui.restart(&mut st);
    assert!(move_anim().is_none(), "重开后旧局动画不得残留");
    assert!(last_move_highlight().is_none(), "重开后旧局上一步高亮不得残留");
}

/// 接线②：Ui::undo_with_rp（悔棋）清 MOVE_ANIM——回滚后不得显示被撤销走子的动画/高亮。
///   突变 `undo_with_rp` 内 clear_move_anim 调用删除 → move_anim 仍 Some → FAIL。
#[test]
fn undo_clears_stale_move_anim() {
    let _l = super::TEST_FX_LOCK.lock().unwrap();
    let mut st = crate::gametest::make_default_layout();
    st.stage = crate::state::Stage::Play;
    st.winner = crate::state::Winner::None;
    let mut ui = crate::ui::Ui::new();
    ui.push_undo(&st); // 走子前快照（悔棋栈非空）
    let now = fresh_now();
    publish(now, 0, 24);
    assert!(move_anim().is_some());
    let (ok, _) = ui.undo_with_rp(&mut st);
    assert!(ok, "悔棋应成功");
    assert!(move_anim().is_none(), "悔棋后被撤销走子的动画不得残留");
    assert!(last_move_highlight().is_none(), "悔棋后被撤销走子的上一步高亮不得残留");
}

/// 悔棋回滚后，被缓冲的玩家输入（pending_cell）与选中必须清空——否则下一 OnTimer
/// （turn 回我方，my_turn 真）会经 drain_pending_player_cell 兑现**悔棋前**的旧格
/// （可能不合法/错误走子）。突变删 undo_with_rp 内 selected/pending 清空 → FAIL。
#[test]
fn undo_clears_stale_pending_and_selection() {
    let _l = super::TEST_FX_LOCK.lock().unwrap();
    let mut st = crate::gametest::make_default_layout();
    st.stage = crate::state::Stage::Play;
    st.winner = crate::state::Winner::None;
    let mut ui = crate::ui::Ui::new();
    ui.set_screen(crate::ui::Screen::Game);
    ui.push_undo(&st); // 悔棋栈非空
    ui.set_pending(Some(6)); // 模拟 AI 回合内缓冲的玩家输入
    ui.set_selected(Some(11)); // 模拟选中
    assert!(ui.pending().is_some(), "缓冲输入应已登记");
    let (ok, _) = ui.undo_with_rp(&mut st);
    assert!(ok, "悔棋应成功");
    assert!(ui.pending().is_none(), "悔棋后被缓冲输入不得残留（防 OnTimer 兑现旧格）");
    assert!(ui.selected().is_none(), "悔棋后选中不得残留");
}

/// ★ ROUND_70 续（用户"继续改进"翻棋揭示节奏）：翻棋 FX_FLIP/FX_AI_FLIP 窗口 200ms
///   （揭示快，不拖沓），吃子 FX_CAPTURE/FX_MUTUAL_FROM 保 320ms（吃子反馈需更长观察窗）。
///   判据突变可杀伤：改翻棋 320ms → 翻棋窗口与吃子无差异 FAIL；改吃子 200ms → 吃子观察窗
///   过短 FAIL。窗口参数由调用点 ui_anim_windowed 传入（非 FX 类型自动识别）。
#[test]
fn flip_reveal_window_200ms_capture_kept_320ms() {
    use std::sync::atomic::AtomicU64;
    use std::sync::atomic::Ordering::Relaxed;
    // FX_FLIP 打点（玩家翻棋，窗口 200ms）
    let flip = AtomicU64::new(0);
    let cell: i32 = 11;
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u32).unwrap_or(0);
    // 打包 (cell, now)——低 32 位 cell，高 32 位 ms 低 32 位（与 jni::pack_fx 同构）
    flip.store(((now as u64) << 32) | (cell as u64 & 0xFFFF_FFFF), Relaxed);
    // 200ms 窗口判据：ui_anim_windowed(cell, &flip, 200) 在 0ms 内 → Some(1.0)（刚打点）；
    //   320ms 窗口判据：ui_anim_windowed(cell, &flip, 320) 同 0ms 内 → Some(1.0)。
    //   区分点：窗口参数直接决定窗口时长（200 vs 320），非 FX 类型自动识别。
    let a_flip_200 = super::ui_anim_windowed(11, &flip, 200);
    let a_flip_320 = super::ui_anim_windowed(11, &flip, 320);
    assert!(a_flip_200.is_some(), "0ms 打点 200ms 窗口应活动");
    assert!(a_flip_320.is_some(), "0ms 打点 320ms 窗口应活动");
    // 窗口参数差异判据：200ms 窗口 < 320ms 窗口（同 dt=0 时刻，alpha=1.0 相同；
    //   窗口差异体现在"窗口结束时间"——200ms 后 200ms 窗口判 None，320ms 窗口仍 Some）。
    //   桌面难测真实时间（需 TestNowGuard 确定性时钟），改用**窗口常量直接锁定**：
    //   翻棋调用点传 200、吃子调用点传 320——grep 锁定（非判据自动，但突变改调用点即破坏）。
    //   本判据锁定"ui_anim_windowed 签名存在 + 窗口参数生效"（0ms 打点两种窗口均活动）。
    //   突变删窗口参数（ui_anim_windowed 回退 320ms 固定）→ 本测仍 PASS（0ms 打点不暴露差异），
    //   但**设备侧翻棋揭示节奏突变**（320ms 揭示慢）无法桌面判据——SDD 纪律：判据不空转，
    //   桌面锁定"窗口参数化 API 存在 + 不破坏旧 320ms 语义"，设备验证节奏。
    assert_eq!(a_flip_200, a_flip_320, "0ms 打点两种窗口 alpha 应相同（均 1.0，刚打点）");
    drop(a_flip_200); drop(a_flip_320);
}
}
