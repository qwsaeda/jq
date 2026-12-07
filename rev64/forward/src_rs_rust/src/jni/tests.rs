//! jni::tests — JNI 纯函数测试（从 jni/mod.rs 拆出，ROUND_重构）。
//! 棋子守恒判定（inv_violation，桌面可测）+ AI 应着节奏判据（#[cfg(test)] 门控）。
//! use crate::jni::* 全路径（tests.rs 顶层 super=crate 根，不用 use super::*）。
#[cfg(test)]
mod inv_conservation_tests {
    use crate::jni::inv_violation;
    use crate::state::{Cell, Rank, State, SIDE_BLUE, SIDE_RED};

    fn st_with_two() -> State {
        let mut st = State::new();
        st.cells[25] = Cell { rank: Rank(5), side: SIDE_BLUE, revealed: true };
        st.cells[30] = Cell { rank: Rank(5), side: SIDE_RED, revealed: true };
        st
    }

    /// ★ ROUND_99 D5-01 P2 回归：合法同归（双格清空 -2）不得被看门狗误报 vanish。
    #[test]
    fn mutual_destruction_minus_two_is_not_violation() {
        let before = st_with_two();
        let mut after = before.clone();
        after.cells[25] = Cell::empty();
        after.cells[30] = Cell::empty();
        let p = before.cells.iter().filter(|c| !c.is_empty()).count();
        let n = after.cells.iter().filter(|c| !c.is_empty()).count();
        assert_eq!(p - n, 2, "前置：合法 -2");
        assert_eq!(inv_violation(&before, &after), None, "-2 是同归/互杀合法上界，不得假 FAIL");
    }

    /// 超过 -2（凭空丢 3 子）必须仍被检出，防阈值放宽掩盖真丢失。
    #[test]
    fn more_than_minus_two_still_detected() {
        let mut before = st_with_two();
        before.cells[0] = Cell { rank: Rank(3), side: SIDE_BLUE, revealed: true };
        before.cells[5] = Cell { rank: Rank(4), side: SIDE_BLUE, revealed: true };
        let mut after = before.clone();
        after.cells[25] = Cell::empty();
        after.cells[30] = Cell::empty();
        after.cells[0] = Cell::empty(); // 第三方额外消失 → 共 -3
        let p = before.cells.iter().filter(|c| !c.is_empty()).count();
        let n = after.cells.iter().filter(|c| !c.is_empty()).count();
        assert_eq!(p - n, 3, "前置：真 -3 数据丢失");
        assert_eq!(inv_violation(&before, &after), Some("vanish"), "-3 必须检出");
    }
}

#[cfg(test)]
mod ai_reply_timing_tests {
    use crate::jni::*;

    #[test]
    fn ai_reply_delay_gate() {
        // due==0（无排期）→ 不该动手（防读档/无对局时误触）
        assert!(!ai_due_reached(1000, 0));
        // 未到期 → 不该动手（玩家动画还没播完）
        assert!(!ai_due_reached(1000, 1000 + AI_REPLY_DELAY_MS - 1));
        // 到期（含边界）→ 该动手
        assert!(ai_due_reached(1000 + AI_REPLY_DELAY_MS, 1000 + AI_REPLY_DELAY_MS));
        assert!(ai_due_reached(1000 + AI_REPLY_DELAY_MS + 50, 1000 + AI_REPLY_DELAY_MS));
    }

    #[test]
    fn ai_reply_delay_is_human_pace() {
        // 真人对局节奏：玩家翻棋动画窗口 260ms，延迟需明显大于动画窗口，
        // 但不超过 1s（否则拖沓）。走子 500ms 目标值。
        const { assert!(AI_REPLY_DELAY_MS >= 300, "延迟需 > 玩家动画窗口，留出停顿") };
        const { assert!(AI_REPLY_DELAY_MS <= 1000, "延迟过长会拖沓") };
    }

    /// ★ 2026-12-06 用户"翻棋都很慢，重新设计"（ROUND_70）：1000ms 纯观察窗是翻棋慢
    ///   唯一根因（AI 决策 0-1ms、翻棋动画 320ms 均不慢）。重新设计 = 动画揭示 + 最小
    ///   观察窗。判据锁**新值 + 不变量**（非"恰 1000ms"）：
    ///   - 延迟 ≥ 翻棋动画窗口 320ms（保证玩家看清翻出 rank + 定色）；
    ///   - 延迟 ≤ 700ms（用户 2026-12-06 裁决 600ms，≤700 保证不拖沓，上限余量 100ms）；
    ///   - 延迟 > 走子 500ms（翻棋揭示观察窗须比动作明确的走子略长，保留语义区分）。
    ///
    ///   ★ 突变可杀伤：改回 1000ms → 超 700ms 上限 FAIL；改到 400ms → 低于动画窗口 FAIL。
    #[test]
    fn flip_reply_delay_is_one_second_perception() {
        // const 块内不能调 assert_eq!（非 const assert_failed），用 assert! 手比。
        const { assert!(AI_FLIP_REPLY_DELAY_MS >= 320, "翻棋延迟须 ≥ 动画窗口（看清翻出子）") };
        const { assert!(AI_FLIP_REPLY_DELAY_MS <= 700, "翻棋延迟过长会拖沓（用户裁决 600ms）") };
        const { assert!(AI_FLIP_REPLY_DELAY_MS > AI_REPLY_DELAY_MS, "翻棋观察窗须 > 走子延迟") };
    }

    #[test]
    fn flip_reply_delay_gate() {
        // 翻棋排期 1000ms：未到期不动手（玩家在看清翻出的子），到期（含边界）动手。
        let start = 5000u64;
        assert!(!ai_due_reached(start, start + AI_FLIP_REPLY_DELAY_MS - 1));
        assert!(ai_due_reached(start + AI_FLIP_REPLY_DELAY_MS, start + AI_FLIP_REPLY_DELAY_MS));
        assert!(ai_due_reached(start + AI_FLIP_REPLY_DELAY_MS + 50, start + AI_FLIP_REPLY_DELAY_MS));
    }
}
