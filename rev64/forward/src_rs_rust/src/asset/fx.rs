//! asset::fx — FX 视觉反馈域（从 asset/mod.rs 拆出，ROUND_重构）。
//! UiFx（原子快照）+ pack_fx/ui_anim/capture_piece_at + FX_* 原子量 + MOVE_ANIM 常量。
//! 纯 atomic（不调渲染管线），pub(crate) 供渲染管线域（build_scene）跨域读 + 测试。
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
    /// ★ 2026-12-09 datah_079 规则正文分页游标（Ui::rules_page 的渲染快照）。
    pub rules_page: u8,
    /// ★ 2026-12-11 datah_008 图像设置三开关（界面动画/棋子动画/夜间模式）。
    pub anim_trans: bool,
    pub piece_anim: bool,
    pub night_mode: bool,
}

// 全局 UI 视觉反馈快照（渲染线程每帧从 jni::board_snapshot 设置，build_scene 读取）。
// 用 atomic 而非改 build_scene 签名——避免波及 CPU/GPU 全部测试调用点。
// ★ ROUND_26 D1-01：cell 与 ms 原分两个原子两次写/读 → 撕裂；打包成单 AtomicU64
//   （低 32 位 cell，高 32 位 ms 低 32 位），写读皆单原子，同构 jni::pack_fx。
pub(crate) static FX_SEL:  std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(-1);
pub(crate) const FX_NONE:  u64 = 0xFFFF_FFFF; // cell=-1（无）
#[inline]
pub(crate) fn pack_fx(cell: Option<usize>, ms: u64) -> u64 {
    let c = cell.map(|v| v as u64 & 0xFFFF_FFFF).unwrap_or(0xFFFF_FFFF);
    ((ms & 0xFFFF_FFFF) << 32) | c
}
pub(crate) static FX_CAPTURE:  std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(FX_NONE);
/// 同归起点格反馈（与 FX_CAPTURE 同色，两格同亮 = 双方同归于尽）
pub(crate) static FX_MUTUAL_FROM:  std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(FX_NONE);
pub(crate) static FX_FLIP:  std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(FX_NONE);
pub(crate) static FX_AI_FLIP:  std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(FX_NONE);
pub(crate) static FX_PENDING:  std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(-1);
/// ★ 2026-11-26 被吃子揭示身份：低 16 位 cell，中 8 位 rank，高 8 位 side(raw)。
///   与 FX_CAPTURE 同帧写入（cell 配对），渲染在吃子动画期间画被吃子正面渐隐。
///   0xFFFF_FFFF = 无（cell=-1 哨兵）。
#[inline]
pub(crate) fn pack_capture_piece(cell: usize, rank: u8, side: u8) -> u64 {
    ((cell as u64) << 16) | ((rank as u64) << 8) | (side as u64)
}
pub(crate) static FX_CAPTURE_PIECE:  std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0xFFFF_FFFF);
/// ★ ROUND_50 走子滑行动效：bits 0-5=from cell，bits 6-11=to cell，bits 32-63=ms 低 32 位。
///   from/to 0-59 合法，60-63 = 哨兵（None）。单原子打包写读（同 ROUND_26 D1-01 防撕裂）。
///   0xFFFF_FFFF_FFFF_FFFF = 无。
pub(crate) static FX_MOVE:  std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0xFFFF_FFFF_FFFF_FFFF);
#[inline]
pub(crate) fn pack_move(from: usize, to: usize, ms: u64) -> u64 {
    ((ms & 0xFFFF_FFFF) << 32) | (((to as u64) & 0x3F) << 6) | (from as u64 & 0x3F)
}
#[inline]
#[allow(dead_code)] // 遗留 FX_MOVE 通道（UiFx.move_ms 诊断）+ 单测用；动画本体已走描述符
pub(crate) fn unpack_move(v: u64) -> (Option<usize>, Option<usize>, u64) {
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
pub(crate) static FX_SOUND_ON:  std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(1);
pub(crate) static FX_ANIM_TRANS: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(1);
pub(crate) static FX_PIECE_ANIM: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(1);
pub(crate) static FX_NIGHT_MODE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
pub(crate) static FX_BTN_SOUND_ON:  std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(1);
pub(crate) static FX_VOLUME:  std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(100);
/// ★ 2026-12-09 datah_079 规则正文分页（渲染线程每帧从 UiFx.rules_page 设置）。
pub(crate) static FX_RULES_PAGE:  std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
/// ★ 2026-12-09 复盘进度（datah_111 CurMov+Move）：(cur, count) 打包单原子；
///   0xFFFF_FFFF_FFFF_FFFF = 非复盘屏/无进度。渲染线程每帧从 jni 设置，popup_replay 读取。
pub(crate) static FX_RP_PROGRESS:  std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0xFFFF_FFFF_FFFF_FFFF);
#[inline]
pub(crate) fn pack_rp_progress(cur: i32, count: i32) -> u64 {
    ((cur as u32 as u64) << 32) | (count as u32 as u64)
}
#[inline]
pub(crate) fn unpack_rp_progress(v: u64) -> Option<(i32, i32)> {
    if v == 0xFFFF_FFFF_FFFF_FFFF { None } else { Some(((v >> 32) as u32 as i32, (v & 0xFFFF_FFFF) as u32 as i32)) }
}
/// 复盘进度读取（popup_replay 用）：None = 非复盘屏。
pub(crate) fn replay_progress() -> Option<(i32, i32)> {
    unpack_rp_progress(FX_RP_PROGRESS.load(std::sync::atomic::Ordering::Relaxed))
}
/// 复盘进度写入（渲染线程每帧从 jni::board_snapshot 设置）。cur<0 或 count<0 = 清除。
pub fn set_replay_progress(cur: i32, count: i32) {
    let v = if cur < 0 || count < 0 { 0xFFFF_FFFF_FFFF_FFFF } else { pack_rp_progress(cur, count) };
    FX_RP_PROGRESS.store(v, std::sync::atomic::Ordering::Relaxed);
}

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
    FX_ANIM_TRANS.store(if fx.anim_trans { 1 } else { 0 }, Relaxed);
    FX_PIECE_ANIM.store(if fx.piece_anim { 1 } else { 0 }, Relaxed);
    FX_NIGHT_MODE.store(if fx.night_mode { 1 } else { 0 }, Relaxed);
    FX_BTN_SOUND_ON.store(if fx.btn_sound_on { 1 } else { 0 }, Relaxed);
    FX_VOLUME.store(fx.volume.min(100), Relaxed);
    FX_RULES_PAGE.store(fx.rules_page, Relaxed);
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
pub(crate) fn ui_sound_on() -> bool { FX_SOUND_ON.load(std::sync::atomic::Ordering::Relaxed) != 0 }
pub(crate) fn ui_anim_trans() -> bool { FX_ANIM_TRANS.load(std::sync::atomic::Ordering::Relaxed) != 0 }
pub(crate) fn ui_piece_anim() -> bool { FX_PIECE_ANIM.load(std::sync::atomic::Ordering::Relaxed) != 0 }
pub(crate) fn ui_night_mode() -> bool { FX_NIGHT_MODE.load(std::sync::atomic::Ordering::Relaxed) != 0 }
#[inline]
pub(crate) fn ui_btn_sound_on() -> bool { FX_BTN_SOUND_ON.load(std::sync::atomic::Ordering::Relaxed) != 0 }
#[inline]
pub(crate) fn ui_volume() -> u8 { FX_VOLUME.load(std::sync::atomic::Ordering::Relaxed) }
pub(crate) fn ui_rules_page() -> usize { FX_RULES_PAGE.load(std::sync::atomic::Ordering::Relaxed) as usize }
/// ★ 2026-12-10 布局管理列表快照（datah_020）：名称列表 + 选中行。
///   列表是动态字符串，不走 atomic；渲染线程每帧从 Ui 拷贝（Mutex 短持有）。
pub(crate) static LAYOUT_SNAP: std::sync::Mutex<(Vec<String>, Option<usize>)> =
    std::sync::Mutex::new((Vec::new(), None));
pub fn set_layout_snap(list: Vec<String>, sel: Option<usize>) {
    if let Ok(mut g) = LAYOUT_SNAP.lock() {
        *g = (list, sel);
    }
}
pub(crate) fn layout_snap() -> (Vec<String>, Option<usize>) {
    LAYOUT_SNAP.lock().map(|g| g.clone()).unwrap_or_default()
}
/// ★ 旧版 ui_anim（320ms 固定窗口，向后兼容现有判据/调用点）。新调用点用
///   `ui_anim_windowed`（窗口参数化：翻棋 200ms / 吃子 320ms，ROUND_70 续翻棋揭示节奏）。
///   本函数保 320ms 语义（不破坏现有 `flip_render_window_*` 判据等 320ms 锁定）。
#[allow(dead_code)] // 桌面判据可能用（翻棋窗口 320ms 旧判据保留）
pub(crate) fn ui_anim(cell: usize, packed: &std::sync::atomic::AtomicU64) -> Option<f32> {
    ui_anim_windowed(cell, packed, 320)
}

/// ★ ROUND_70 续（翻棋揭示节奏 200ms）：ui_anim 窗口参数化版本。
///   调用点按 FX 类型传窗口（FX_FLIP/FX_AI_FLIP=200ms，FX_CAPTURE/FX_MUTUAL_FROM=320ms）。
///   旧 `ui_anim` 保 320ms 默认（向后兼容 + 现有判据不破坏），新调用点用本函数。
#[inline]
pub(crate) fn ui_anim_windowed(cell: usize, packed: &std::sync::atomic::AtomicU64, window_ms: u32) -> Option<f32> {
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
#[cfg(test)]
pub(crate) fn capture_piece_at(cell: usize) -> Option<(u8, u8)> {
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

// ══════════════════════════════════════════════════════════════════
// ★ ROUND_51e 移动动画语义模型（`docs_rs/MOVE_ANIM_SDD.md` §2 M0）
//   旧实现 = "两点直线插值"(from→to) + 身份从落点格反查 → 三处实锤缺陷：
//   ① 工兵斜穿整个棋盘（规则要求沿铁路绕行）；② 同归时落点格为空 → 移动子**不画**；
//   ③ 吃子动画与滑行并行。新模型 = (路径, 移动方身份, 结果类型, 时序) 四要素。
// ══════════════════════════════════════════════════════════════════

