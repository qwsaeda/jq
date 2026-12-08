//! asset::move_anim — 走子动画域（从 asset/mod.rs 拆出，ROUND_重构）。
//! MoveOutcome/piece_side/legal_move_targets/MoveAnim/schedule_timing/move_anim/last_move_highlight
//! + DrawTarget trait + draw_glow_border（4 边矩形，渲染共享）。
use super::fx::{MOVE_ANIM_MS, UiFx}; // fx 域（fx_anim_active/fx 字段 + 动画窗口常量）
use super::Tex; // 渲染管线（DrawTarget::blit 接 Tex，mod.rs 定义）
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
pub trait DrawTarget {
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
    /// 原始 RGBA 缓冲贴图（运行时从原版字体光栅化的动态文字）。CPU 全量合成；
    /// GPU 暂为诚实边界（无动态纹理通道，见 WGPU_RENDER_DESIGN——GPU 直出屏未验证，
    /// MuMu 回退 CPU 合成路径为当前验证路径）。
    fn blit_rgba(&mut self, rgba: &[u8], sw: u32, sh: u32,
                 dx0: usize, dy0: usize, dw: usize, dh: usize);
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

