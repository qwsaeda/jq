//! fuzztest — Rust 正向逻辑层渗透测试（对齐 fuzz_probe 4 变异器理念，无蓝牙）
//! 纯逻辑层随机变异 0 崩溃 + 状态域不变量 + 可复现性。
//! ★ 与 C fuzz_probe（src_rs）物理隔离：这是 Rust 版 src_rs_rust 的渗透判据。

#[cfg(test)]
mod tests;
