//! log — Rust → Android logcat 桥（__android_log_print FFI）
//! 出屏攻坚真机诊断用（wgpu device/surface 状态），对齐 C LOGI 标签 junqi_rs
#[cfg(target_os = "android")]
mod imp {
    use std::ffi::c_char;
    unsafe extern "C" {
        fn __android_log_print(prio: i32, tag: *const c_char, fmt: *const c_char, ...) -> i32;
    }
    const ANDROID_LOG_INFO: i32 = 4;
    const ANDROID_LOG_ERROR: i32 = 6;
    unsafe extern "C" {
        fn __system_property_set(name: *const c_char, value: *const c_char) -> i32;
        fn __system_property_get(name: *const c_char, value: *mut c_char) -> i32;
        fn ANativeWindow_fromSurface(env: *mut std::ffi::c_void, surface: jni::sys::jobject) -> *mut std::ffi::c_void;
        fn ANativeWindow_release(window: *mut std::ffi::c_void);
        fn ANativeWindow_setBuffersGeometry(window: *mut std::ffi::c_void, w: i32, h: i32, format: i32) -> i32;
        fn ANativeWindow_lock(window: *mut std::ffi::c_void, buffer: *mut ANativeWindow_Buffer, in_out_dirty: *mut std::ffi::c_void) -> i32;
        fn ANativeWindow_unlockAndPost(window: *mut std::ffi::c_void) -> i32;
    }
    /// ANativeWindow_Buffer（NDK 结构体，共享内存像素缓冲）
    #[repr(C)]
    #[allow(non_camel_case_types)]
    pub struct ANativeWindow_Buffer {
        pub width: i32,
        pub height: i32,
        pub stride: i32,
        pub format: i32,
        pub bits: *mut std::ffi::c_void,
        // 余下字段 reserved[6]，我们只用前 5 个；分配时给足空间
        pub reserved: [u32; 6],
    }
    /// 原生直写像素到 ANativeWindow（替代 Java lockCanvas —— 真机 Android 17 BLAST 下 lockCanvas 持续失败）
    /// rgba 为 RGBA8888，按 w×h 缩放拷入 window buffer（支持 RGBA_8888 / RGBX_8888）
    pub unsafe fn native_window_draw(window: *mut std::ffi::c_void, rgba: &[u8], w: i32, h: i32) -> i32 {
        const WINDOW_FORMAT_RGBA_8888: i32 = 1;
        if window.is_null() { return -1; }
        ANativeWindow_setBuffersGeometry(window, w, h, WINDOW_FORMAT_RGBA_8888);
        let mut buf = std::mem::zeroed::<ANativeWindow_Buffer>();
        if ANativeWindow_lock(window, &mut buf, std::ptr::null_mut()) != 0 { return -2; }
        let bw = buf.width.max(1) as usize;
        let bh = buf.height.max(1) as usize;
        let stride = buf.stride.max(1) as usize;
        let bits = buf.bits as *mut u8;
        if bits.is_null() { ANativeWindow_unlockAndPost(window); return -3; }
        // ★ ROUND_51b 性能根治（用户"画面卡顿"残余根因②）：像素拷贝走平台无关核心
        //   `blit_rgba_window`（同尺寸整行 memcpy 快速路径；不等尺寸保留逐像素缩放）。
        //   旧实现逐像素浮点缩放 + 4 次单字节写 = 每帧 ~576 万次字节写（模拟器 ~20ms/帧）。
        let total = stride * bh * 4;
        let slice = std::slice::from_raw_parts_mut(bits, total);
        super::blit_rgba_window(slice, stride, rgba, w, h, bw, bh);
        ANativeWindow_unlockAndPost(window)
    }
    /// 写系统属性（adb getprop 可读，houdini 转译下比 logcat 可靠）
    pub fn setprop(name: &str, value: &str) {
        // ★ JNI-10: 内嵌 NUL 时 CString::new 返 Err，旧 unwrap 会 panic；
        //   setprop 在渲染线程的 run_test_hooks 中调用，panic 会杀掉整个渲染线程 → 永久黑屏。
        let n = std::ffi::CString::new(name).unwrap_or_else(|_| std::ffi::CString::new("invalid").unwrap());
        let v = std::ffi::CString::new(value).unwrap_or_else(|_| std::ffi::CString::new("(invalid)").unwrap());
        unsafe { __system_property_set(n.as_ptr(), v.as_ptr()); }
        // 文件探针（最可靠，adb cat 可读）：写 /data/local/tmp/jq_native_probe
        use std::io::Write;
        if let Ok(mut f) = std::fs::File::create("/data/user/0/com.qwsaeda.junqirs/files/jq_native_probe") {
            let _ = write!(f, "{}={}", name, value);
        }
    }

    /// 写结果文件（adb cat 读，比 setprop 可靠）
    pub fn write_result(name: &str, value: &str) {
        let path = format!("/data/user/0/com.qwsaeda.junqirs/files/jq_res_{}", name);
        let _ = std::fs::write(&path, value.as_bytes());
    }

    /// 文件钩子（adb echo 1 > /data/local/tmp/jq_hook_<name> 触发，native 读后删除）
    /// houdini 下 __system_property_get 读不到 adb 设的属性，文件更可靠
    /// ★ ROUND_08 D2-N1 根治：进程内去重集合——钩子触发过一次后置位，
    ///   即使文件删除失败（权限）残留，也绝不重复触发。否则 gametest 每帧重跑 120 局卡死渲染线程。
    static FIRED: std::sync::OnceLock<std::sync::Mutex<std::collections::HashSet<String>>> = std::sync::OnceLock::new();
    fn fired_set() -> &'static std::sync::Mutex<std::collections::HashSet<String>> {
        FIRED.get_or_init(|| std::sync::Mutex::new(std::collections::HashSet::new()))
    }
    pub fn hook_triggered(name: &str) -> bool {
        // ★ 2026-11-25 G5 E2E FAIL 根因修复（跨进程消费标记）：
        //   旧实现读完后 remove_file(/data/local/tmp/jq_hook_*) 想消费触发文件，
        //   但 app 的 SELinux 域无权删 shell_data_file → 静默失败 → 每次进程重启
        //   钩子全部重放，jq_hook_loadsave 会把上局 autosave 读回来，把 E2E
        //   "重进=新开局"前提彻底破坏（实测 screen=Difficulty / stage=over）。
        //   改用结果属性 jq.<name>_res 作消费标记：harness 每次触发前都会
        //   `setprop jq.<name>_res NONE`，因此非 NONE 值 = 本轮已消费。
        //   进程内 fired_set 仍保留，防同一帧双调用点并发重复触发。
        {
            let mut set = fired_set().lock().unwrap_or_else(|e| e.into_inner());
            if !set.insert(name.to_string()) { return false; }
        }
        let res_name = format!("jq.{}_res", name);
        let res = getprop(&res_name);
        if !res.is_empty() && res != "NONE" {
            if let Ok(mut set) = fired_set().lock() { set.remove(name); }
            return false;
        }
        let path = format!("/data/local/tmp/jq_hook_{}", name);
        // 用 open 读判断（不依赖 Path::exists，houdini 下更可靠）
        // remove_file 仍保留作 best-effort——删不掉也不影响正确性（靠 res 标记去重）。
        let got = match std::fs::read(&path) {
            Ok(_) => { let _ = std::fs::remove_file(&path); true }
            Err(_) => false,
        };
        if !got {
            // 读失败（文件尚未写入）→ 回滚占位，允许后续帧重试
            if let Ok(mut set) = fired_set().lock() { set.remove(name); }
        }
        got
    }

    /// 读系统属性（真机钩子触发，对齐 C setprop jq.movetest 范式）
    pub fn getprop(name: &str) -> String {
        let n = std::ffi::CString::new(name).unwrap_or_else(|_| std::ffi::CString::new("invalid").unwrap());
        let mut buf = [0u8; 128];
        let len = unsafe { __system_property_get(n.as_ptr(), buf.as_mut_ptr() as *mut c_char) };
        if len <= 0 { return String::new(); }
        let bytes: Vec<u8> = buf[..len as usize].to_vec();
        String::from_utf8_lossy(&bytes).into_owned()
    }

    fn log_buf(prio: i32, msg: &str) {
        let tag = b"junqi_rs\0";
        // 用 %s 传字符串（避免 msg 内 % 被当格式符）
        let fmt = b"%s\0";
        let cmsg = std::ffi::CString::new(msg).unwrap_or_else(|_| std::ffi::CString::new("(invalid)").unwrap());
        unsafe {
            __android_log_print(
                prio,
                tag.as_ptr() as *const c_char,
                fmt.as_ptr() as *const c_char,
                cmsg.as_ptr(),
            );
        }
    }

    /// 从 Java Surface 对象拿 ANativeWindow 指针（需配对 ANativeWindow_release）
    pub unsafe fn surface_to_window(env: *mut std::ffi::c_void, surface: jni::sys::jobject) -> *mut std::ffi::c_void {
        ANativeWindow_fromSurface(env, surface)
    }
    pub unsafe fn window_release(window: *mut std::ffi::c_void) {
        ANativeWindow_release(window)
    }
    pub fn info(msg: &str) { log_buf(ANDROID_LOG_INFO, msg); }
    pub fn error(msg: &str) { log_buf(ANDROID_LOG_ERROR, msg); }
}

/// ★ ROUND_51b 平台无关像素拷贝核心（android `native_window_draw` 与桌面单测共用）。
///
/// `rgba` = 源 RGBA8888 **紧排**（w*h*4 字节）；`bits`/`stride` = 目标窗口缓冲。
/// - **快路径**（bw==w 且 bh==h，窗口与源同尺寸——`setBuffersGeometry` 保证）：
///   整行 `copy_nonoverlapping`（memcpy），再把每像素 alpha 字节置 255。
///   旧实现逐像素浮点缩放取样 + 4 次单字节写 = 900×1600 每帧 ~576 万次字节写，
///   模拟器实测 ~20ms/帧（占帧 55%），真机同样逐字节写。
/// - **慢路径**（尺寸不一致需缩放）：保留原逐像素浮点缩放语义。
///
/// 语义等价性：两条路径都强制 alpha=255（窗口不透明），故**逐字节等价**——
/// 由 `log_blit_fast_matches_slow_path` 单测锁定（不靠注释声明）。
#[allow(clippy::too_many_arguments)]
#[allow(dead_code)] // 桌面构建不调用（android 路径 + 单测用）
pub(crate) fn blit_rgba_window(
    bits: &mut [u8], stride: usize, rgba: &[u8], w: i32, h: i32, bw: usize, bh: usize,
) {
    let wu = w.max(0) as usize;
    let hu = h.max(0) as usize;
    if bw == wu && bh == hu && rgba.len() >= wu * hu * 4 {
        for y in 0..hu {
            let s = y * wu * 4;
            let d = y * stride * 4;
            let row = &mut bits[d..d + wu * 4];
            row.copy_from_slice(&rgba[s..s + wu * 4]);
            // alpha 强制 255（与慢路径同语义；源 alpha 实际恒 255——wgpu ALPHA_BLENDING
            // 的 alpha 分量为 (One, OneMinusSrcAlpha) → 目标 alpha 恒 1.0）
            let mut i = 3;
            while i < row.len() {
                row[i] = 255;
                i += 4;
            }
        }
        return;
    }
    for y in 0..bh.min(hu) {
        let sy = (y as f32 / bh as f32 * h as f32) as usize;
        for x in 0..bw.min(wu) {
            let sx = (x as f32 / bw as f32 * w as f32) as usize;
            let si = (sy * wu + sx) * 4;
            if si + 3 >= rgba.len() { continue; }
            let di = y * stride * 4 + x * 4;
            if di + 3 >= bits.len() { continue; }
            // window RGBA_8888 小端 = R,G,B,A 字节序，与 rgba 直接一致
            bits[di] = rgba[si];
            bits[di + 1] = rgba[si + 1];
            bits[di + 2] = rgba[si + 2];
            bits[di + 3] = 255;
        }
    }
}

#[cfg(target_os = "android")]
#[cfg(target_os = "android")]
pub use imp::{error, getprop, hook_triggered, info, native_window_draw, setprop, surface_to_window, window_release, write_result};
#[cfg(not(target_os = "android"))]
pub fn info(_msg: &str) {}
#[cfg(not(target_os = "android"))]
pub fn error(_msg: &str) {}
#[cfg(not(target_os = "android"))]
pub fn setprop(_name: &str, _value: &str) {}
#[cfg(not(target_os = "android"))]
pub fn getprop(_name: &str) -> String { String::new() }
#[cfg(not(target_os = "android"))]
pub fn hook_triggered(_name: &str) -> bool { false }
#[cfg(not(target_os = "android"))]
pub fn write_result(_n: &str, _v: &str) {}

#[cfg(test)]
mod blit_tests {
    use super::blit_rgba_window;

    /// ★ ROUND_51b 等价性单测：快路径（整行 memcpy + alpha=255）与旧逐像素路径
    ///   **逐字节等价**——不靠注释声明，靠断言锁定（含源 alpha < 255 的情形）。
    fn reference_slow(bits: &mut [u8], stride: usize, rgba: &[u8], w: i32, h: i32, bw: usize, bh: usize) {
        let wu = w.max(0) as usize;
        let hu = h.max(0) as usize;
        for y in 0..bh.min(hu) {
            let sy = (y as f32 / bh as f32 * h as f32) as usize;
            for x in 0..bw.min(wu) {
                let sx = (x as f32 / bw as f32 * w as f32) as usize;
                let si = (sy * wu + sx) * 4;
                if si + 3 >= rgba.len() { continue; }
                let di = y * stride * 4 + x * 4;
                if di + 3 >= bits.len() { continue; }
                bits[di] = rgba[si];
                bits[di + 1] = rgba[si + 1];
                bits[di + 2] = rgba[si + 2];
                bits[di + 3] = 255;
            }
        }
    }

    #[test]
    fn log_blit_fast_matches_slow_path() {
        let (w, h) = (7i32, 5i32);
        let wu = w as usize;
        let hu = h as usize;
        let stride = wu + 3; // 故意加 padding 覆盖 stride≠w*4/4
        let mut src = vec![0u8; wu * hu * 4];
        let mut seed = 0x1234_5678u32;
        for b in src.iter_mut() {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            // alpha 刻意混入 <255 的值（源 alpha 实际恒 255，但等价性不能依赖该不变量）
            *b = (seed >> 24) as u8;
        }
        let mut fast = vec![0u8; stride * hu * 4];
        let mut slow = vec![0u8; stride * hu * 4];
        blit_rgba_window(&mut fast, stride, &src, w, h, wu, hu);
        reference_slow(&mut slow, stride, &src, w, h, wu, hu);
        assert_eq!(fast, slow, "快路径（整行 memcpy）必须与旧逐像素路径逐字节等价");
        // alpha 全部强制 255（窗口不透明）
        for y in 0..hu {
            for x in 0..wu {
                assert_eq!(fast[y * stride * 4 + x * 4 + 3], 255, "alpha 必须强制 255");
            }
        }
    }

    #[test]
    fn log_blit_slow_path_preserved_when_scaled() {
        // 尺寸不一致 → 走缩放慢路径（行为与旧实现一致，且不得越界 panic）
        let (w, h) = (4i32, 3i32);
        let stride = 8usize;
        let src = vec![200u8; (w * h * 4) as usize];
        let mut out = vec![0u8; stride * 6 * 4];
        blit_rgba_window(&mut out, stride, &src, w, h, 8, 6);
        let mut expect = vec![0u8; stride * 6 * 4];
        reference_slow(&mut expect, stride, &src, w, h, 8, 6);
        assert_eq!(out, expect, "缩放慢路径必须与旧实现一致");
    }
}
