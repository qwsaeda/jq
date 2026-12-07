//! evt::tests — 事件契约测试（从 evt.rs 拆出，ROUND_重构）。
//! 事件码/73 名表/音效映射（#[cfg(test)] 门控，仅测试目标编译）。
//! use crate::evt::* 全路径（tests.rs 内嵌 mod 的 super=evt::tests）。
#[cfg(test)]
#[allow(clippy::module_inception)] // tests.rs 内嵌 mod tests（super=evt::tests），结构保留
mod tests {
    use crate::evt::*;
    use crate::state::Ev;

    // §11 事件名级映射（EV_MINE 名级=Junqi.Move 与 EV_MOVE 同名）
    #[test]
    fn ev_name_mapping() {
        assert_eq!(ev_name(Ev::Move), "Junqi.Move");
        assert_eq!(ev_name(Ev::Eat), "Junqi.Eat");
        assert_eq!(ev_name(Ev::Bomb), "Junqi.Bomb");
        assert_eq!(ev_name(Ev::Flag), "Junqi.Flag");
        assert_eq!(ev_name(Ev::Dead), "Junqi.Dead");
        assert_eq!(ev_name(Ev::Mine), "Junqi.Move", "EV_MINE 名级=Junqi.Move（与 MOVE 同名）");
        assert_eq!(ev_name(Ev::Flip), "Junqi.Flip");
    }

    // §11 事件码值
    #[test]
    fn ev_code_values() {
        assert_eq!(Ev::Move.as_u8(), 0);
        assert_eq!(Ev::Eat.as_u8(), 1);
        assert_eq!(Ev::Bomb.as_u8(), 2);
        assert_eq!(Ev::Flag.as_u8(), 3);
        assert_eq!(Ev::Dead.as_u8(), 4);
        assert_eq!(Ev::Mine.as_u8(), 5);
        assert_eq!(Ev::Flip.as_u8(), 6);
        assert_eq!(Ev::from_u8(5), Some(Ev::Mine));
        assert_eq!(Ev::from_u8(7), None, "越界返 None");
    }

    // §11 统计器（码分流 + 总数）
    #[test]
    fn counter_by_code() {
        let mut c = EventCounter::new();
        c.record(Ev::Move);
        c.record(Ev::Move);
        c.record(Ev::Mine); // 挖雷（码 5，名 Junqi.Move 但码独立）
        c.record(Ev::Eat);
        assert_eq!(c.count(Ev::Move), 2, "EV_MOVE 计数 2");
        assert_eq!(c.count(Ev::Mine), 1, "EV_MINE 计数 1（与 MOVE 码分流）");
        assert_eq!(c.count(Ev::Eat), 1);
        assert_eq!(c.total, 4, "总数 4");
    }
}
#[cfg(test)]
mod names_73_tests {
    use crate::evt::*;
    #[test]
    fn names_73_count_and_key() {
        assert_eq!(JQ_EVENT_NAMES_73.len(), 73, "原版 73 名表完整");
        assert_eq!(JQ_EVENT_NAMES_73[0], "Junqi.Move");
        assert_eq!(JQ_EVENT_NAMES_73[5], "Junqi.Flip");
        // ★ P2-03（P2，2026-12-03）：主事件链逐名断言（旧只抽查 [0]/[5]，未逐一断
        //   Eat/Bomb/Flag/Dead 的 name_to_73_index 命中——73 表 [0..5] 六主名须全命中）。
        for (name, idx) in [
            ("Junqi.Move", 0),
            ("Junqi.Eat", 1),
            ("Junqi.Bomb", 2),
            ("Junqi.Flag", 3),
            ("Junqi.Dead", 4),
            ("Junqi.Flip", 5),
        ] {
            assert_eq!(name_to_73_index(name), Some(idx), "73 名表主事件 {} 应命中索引 {}", name, idx);
        }
        assert_eq!(name_to_73_index("Junqi.BlueWin"), Some(9));
        assert_eq!(name_to_73_index("Junqi.NotExist"), None);
    }
}




#[cfg(test)]
mod sfx_tests {
    use crate::evt::*;
    use crate::state::Ev;
    #[test]
    fn sfx_mapping_matches_original() {
        assert_eq!(sfx_for_code(Ev::Move), "move");
        assert_eq!(sfx_for_code(Ev::Eat), "eat");
        assert_eq!(sfx_for_code(Ev::Bomb), "bomb");
        assert_eq!(sfx_for_code(Ev::Mine), "move"); // 挖雷同 move
        assert_eq!(sfx_for_name("Junqi.BlueWin"), "win");
        assert_eq!(sfx_for_name("Junqi.Draw"), "draw");
        assert_eq!(sfx_for_name("Junqi.Unknown"), "move"); // 默认
    }

    /// ★ F-05：名级事件生产链（名→73 表→7 码→音效）可消费，且与码级链逐码一致。
    #[test]
    fn event_name_dispatch_chain() {
        // 73 表命中（OnEvent 用它写 jq.on_event 属性，证明名级表有生产消费者）
        assert!(name_to_73_index("Junqi.Move").is_some());
        assert!(name_to_73_index("Junqi.BlueWin").is_some());
        assert!(name_to_73_index("Junqi.NotExist").is_none());
        // 名 → 7 码（主事件命中，终局类无 7 码）
        assert_eq!(code_for_event_name("Junqi.Move"), Some(Ev::Move));
        assert_eq!(code_for_event_name("Junqi.Flip"), Some(Ev::Flip));
        assert_eq!(code_for_event_name("Junqi.BlueWin"), None);
        // 码级 sfx_for_code 与名级 sfx_for_name(ev_name) 对 7 码全等（防两链静默分叉）
        for c in [Ev::Move, Ev::Eat, Ev::Bomb, Ev::Flag, Ev::Dead, Ev::Mine, Ev::Flip] {
            assert_eq!(sfx_for_code(c), sfx_for_name(ev_name(c)), "码/名音效链对齐 {:?}", c);
        }
    }
}
