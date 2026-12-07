//! jni — JNI 壳（14 个 Java_com_qwsaeda_App_* 导出，规格：smali 侧 0 改动）
//!
//! 对齐 C jni_bridge.c 14 个导出（包名 com.qwsaeda.junqirs）。仅 android target 编译
//! （cfg(target_os="android")），桌面 cargo test 不链接 jni（纯逻辑层 41 测试不受影响）。
//! 人机对战范围（砍蓝牙）：OnBluetooth 导出空实现（保 smali 契约）；
//! 其余 13 个内部调纯逻辑层（rules/ai/ui/evt/state）。
//! JNI 入口纪律：每个导出持全局锁（对齐 C g_mutex）；OnTouch/OnTimer 走规则层。

/// ★ 真人对局节奏：玩家落子后不立即同步执行 AI（旧版同帧翻两子无节奏感），
///   而是排一个延迟应着，由 OnTimer（Java 每 100ms）到期后执行 → 玩家翻棋动画先播完 →
///   停顿 → AI 应着。500ms ≈ 5 tick，过渡自然且不拖沓。
#[cfg(any(target_os = "android", test))]
const AI_REPLY_DELAY_MS: u64 = 500;
/// ★ 2026-11-26 用户"翻棋回合应该休息1s停顿，更符合人感知判断"：
///   玩家【翻棋】后 AI 应着延迟从 500ms 提到 **1000ms**——翻子揭示需要更长的观察窗
///   （玩家要看清翻出来是 rank 几 + 定色，再等 AI 动）；走子仍 500ms（动作明确无需长停）。
///   1000ms ≈ 10 tick（OnTimer 每 100ms），停顿自然不拖沓。
/// ★ 2026-12-06 用户"翻棋都很慢，重新设计"（ROUND_70）：1000ms 是**纯观察窗**（非动画/
///   决策——AI 决策实测 0-1ms、翻棋动画 320ms 均不慢，唯一慢 = 固定延迟）。1000ms 内
///   动画 320ms 早已播完，剩下 680ms 纯干等 → 翻棋阶段 ~20 步 = 20 秒纯等待。
///   **重新设计**：翻棋节奏 = 动画揭示(320) + 最小观察窗(280) = **600ms**（用户 2026-12-06
///   裁决，比 1s 提速 40%）。600ms ≈ 6 tick，玩家看清翻出子后 AI 立即应着，不拖沓。
#[cfg(any(target_os = "android", test))]
const AI_FLIP_REPLY_DELAY_MS: u64 = 600;
/// 纯判定：now 是否已到应着时间。due==0（无排期）恒 false。
#[cfg(any(target_os = "android", test))]
#[inline]
fn ai_due_reached(now: u64, due: u64) -> bool {
    due != 0 && now >= due
}
#[cfg(target_os = "android")]
mod android_impl;
#[cfg(target_os = "android")]
mod touch;
#[cfg(target_os = "android")]
mod oncreate;
#[cfg(target_os = "android")]
mod inner_fns; // 12 短 JNI _inner 函数 // OnCreate 初始化域 // 触摸入口分发域
#[cfg(target_os = "android")]
mod helpers; // JNI 辅助域
#[cfg(target_os = "android")]
mod gameplay; // AI 应着 + 玩家触摸分发域
#[cfg(target_os = "android")]
mod state_impl; // 全局锁/状态域
#[cfg(target_os = "android")]
mod fx; // JNI 事件反馈打点域
#[cfg(target_os = "android")]
mod test_hooks; // 设备测试钩子域（从 android_impl.rs 拆出）
#[cfg(target_os = "android")]
use android_impl::*; // re-export android_impl 内部项（JNI 导出等，桌面不编译）

/// ★ ROUND_99 D5-01：棋子守恒看门狗的【纯判定】（提到 crate 根，桌面可测）。
///   返回越界类型或 None。原实现把判定埋在 android-only 模块内，桌面 setprop 是
///   no-op → 看门狗自身假 FAIL（-2 合法同归被误报）在桌面零判据。
///   阈值：-2 是炸弹同归/同级互杀的合法上界（`inv_violation` 已逐动作证明），
///   超过 -2 仍是真数据丢失，必检出。
#[cfg(any(target_os = "android", test))] // 桌面非测试构建无调用者 → dead_code 门禁
#[inline]
fn inv_violation(before: &crate::state::State, after: &crate::state::State) -> Option<&'static str> {
    let prev = &before.cells;
    let now = &after.cells;
    let cell_eq = |a: &crate::state::Cell, b: &crate::state::Cell| {
        a.rank == b.rank && a.side == b.side && a.revealed == b.revealed
    };
    let changed: Vec<usize> = (0..crate::board::N_CELLS)
        .filter(|&i| !cell_eq(&prev[i], &now[i]))
        .collect();
    let over = changed.len() > 3;
    let relabel = changed.iter().any(|&i|
        prev[i].revealed && !now[i].revealed && !now[i].is_empty());
    let p_n = prev.iter().filter(|c| !c.is_empty()).count();
    let n_n = now.iter().filter(|c| !c.is_empty()).count();
    let vanish = p_n > n_n + 2;
    if over { Some("over3") }
    else if relabel { Some("relabel") }
    else if vanish { Some("vanish") }
    else { None }
}


// 桌面（非 android）：不编译 JNI 壳（jni 依赖仅 android target），纯逻辑层正常测试
#[cfg(not(target_os = "android"))]
pub fn _jni_desktop_noop() {}

#[cfg(target_os = "android")]
pub use android_impl::board_snapshot;
#[cfg(not(target_os = "android"))]
pub fn board_snapshot() -> Option<()> { None }

#[cfg(target_os = "android")]
pub(crate) use test_hooks::run_test_hooks;
#[cfg(not(target_os = "android"))]
pub fn run_test_hooks(_env: *mut ()) {}

#[cfg(target_os = "android")]
pub(crate) use helpers::render_size;
#[cfg(not(target_os = "android"))]
#[allow(dead_code)] // 仅 android 渲染线程消费；桌面保留签名供静态门禁
pub(crate) fn render_size() -> (u32, u32) { (900, 1600) }
#[cfg(target_os = "android")]
pub(crate) use helpers::set_render_size;
#[cfg(not(target_os = "android"))]
#[allow(dead_code)]
pub(crate) fn set_render_size(_w: u32, _h: u32) {}

#[cfg(test)]
mod tests;
