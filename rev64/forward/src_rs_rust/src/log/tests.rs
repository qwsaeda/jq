//! log::tests — 测试（从 log.rs 拆出，ROUND_重构）。
//! #[cfg(test)] 门控，仅测试目标编译。
//! use crate::log::* 全路径（tests.rs 顶层 super=crate 根）。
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
