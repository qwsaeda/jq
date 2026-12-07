//! gametest::tests — 游戏自测测试（从 gametest.rs 拆出，ROUND_重构）。
//! 60 局完整对局（明棋+暗棋双模式）自测（#[cfg(test)] 门控）。
//! use crate::gametest::* 全路径（tests.rs 顶层 super=crate 根）。
    use crate::gametest::*;

    // ★ ROUND_04 D5-01：发货默认【暗棋】模式的 60 局自测——覆盖用户实际
    //   "翻子定色→AI应着→困毙"链（旧 game_selftest_60 只跑明棋，验收漏掉真实路径）
    #[test]
    fn game_selftest_60_dark() {
        let (wr, wb, dr, sm) = run_game_selftest_mode(60, true);
        let total = wr + wb + dr + sm;
        eprintln!("暗棋诊断: win_red={wr} win_blue={wb} draws={dr} stalemates={sm} total={total}");
        assert_eq!(total, 60, "暗棋 60 局全收束到合法终局（发货默认模式）");
    }

    // C game_selftest 基准：60 局全部合法终局（胜/和/困毙之一，无非法状态）
    #[test]
    fn game_selftest_60() {
        let (wr, wb, dr, sm) = run_game_selftest(60);
        let total = wr + wb + dr + sm;
        eprintln!("诊断: win_red={wr} win_blue={wb} draws={dr} stalemates={sm} total={total}");
        // 对齐 C game_selftest 判据：全收束到合法终局（胜/和/困毙之一，无 guard 截断非法态）
        assert_eq!(total, 60, "60 局全收束到合法终局（无 guard 截断非法态）");
        // 终局态合法性（stage=Over + winner 域合法）
        let mut st2 = make_default_layout();
        st2.turn = SIDE_BLUE;
        st2.stage = crate::state::Stage::Play;
        let mut g2 = 0;
        while st2.stage == crate::state::Stage::Play && g2 < 5000 {
            g2 += 1;
            let me = st2.turn;
            match ai_step(&mut st2, me, 3) {
                Some((f, t, fl)) => {
                    if fl {
                        rules::flip(&mut st2, f);
                    } else if rules::try_move(&mut st2, f, t).is_err() {
                        break;
                    }
                }
                None => break,
            }
        }
        assert!(st2.stage == crate::state::Stage::Over, "终局态 stage=Over");
        // ★ RTEST-004 修复：旧断言列尽 Winner 全部 4 变体 = 恒真（fuzztest.rs:35 同型已删）。
        //   改为有鉴别力的不变量：stage=Over 时胜者必须已决（Blue/Red/Draw），
        //   winner=None 表示对局未决却进了终局态 = 状态机不一致，须检出。
        assert!(st2.winner != crate::state::Winner::None,
            "终局 stage=Over 但 winner=None（状态机不一致，winner={:?}）", st2.winner);
        // 终局后 stage=Over（无非法 state 残留）
        let mut st = make_default_layout();
        st.turn = SIDE_BLUE;
        st.stage = crate::state::Stage::Play;
        let mut guard = 0;
        while st.stage == crate::state::Stage::Play && guard < 5000 {
            guard += 1;
            let me = st.turn;
            match ai_step(&mut st, me, 3) {
                Some((f, t, fl)) => {
                    if fl {
                        rules::flip(&mut st, f);
                    } else if rules::try_move(&mut st, f, t).is_err() {
                        break;
                    }
                }
                None => break,
            }
        }
        assert!(st.stage == crate::state::Stage::Over, "终局态 stage=Over");
    }

    // 布局合法性：每方 25 子，rank 域合法
    // ★ 审计 A6：暗棋开局初始化（全 0xFF + 未翻 + raw rank）
    #[test]
    fn flip_layout_all_unknown() {
        use crate::state::{MODE_FLIP, SIDE_UNKNOWN};
        let lay = [3u8,7,6,5,8, 10,0,9,0,1, 2,10,0,9,5, 4,0,6,0,7, 8,3,4,9,11, 11,12,11,8,7];
        let st = init_from_layout_30(&lay, MODE_FLIP);
        assert_eq!(st.mode, MODE_FLIP);
        let occupied: Vec<_> = st.cells.iter().filter(|c| !c.is_empty()).collect();
        assert!(!occupied.is_empty(), "暗棋布局有子");
        assert!(occupied.iter().all(|c| c.side == SIDE_UNKNOWN), "★ ROUND_40：暗棋全 SIDE_UNKNOWN（翻棋前零业务）");
        assert!(occupied.iter().all(|c| !c.revealed), "暗棋全未翻");
        assert!(occupied.iter().all(|c| c.rank <= Rank(12)), "暗棋 rank 用 raw（不 +0xc）");
        assert_eq!(st.ai_side, SIDE_UNKNOWN, "首翻前 ai_side=UNKNOWN（无阵营业务）");
        // ★ ROUND_40：暗藏色按半区隐含（非 side 字段）——蓝区 row<6 藏蓝、红区 row>=6 藏红
        for (i, c) in st.cells.iter().enumerate() {
            if c.is_empty() { continue; }
            let row = i / 5;
            let expect = if row < 6 { SIDE_BLUE } else { SIDE_RED };
            assert_eq!(crate::state::State::hidden_side_of(i), expect, "cell{i} (row{row}) 暗藏色应为 {expect:?}");
        }
    }

    #[test]
    fn default_layout_valid() {
        let st = make_default_layout();
        let blue = st.cells[..30].iter().filter(|c| !c.is_empty()).count();
        let red = st.cells[30..].iter().filter(|c| !c.is_empty()).count();
        assert_eq!(blue, 25, "蓝方 25 子");
        assert_eq!(red, 25, "红方 25 子");
        // 红方编码域 13-24（rank+0xc）
        for c in st.cells[30..].iter().filter(|c| !c.is_empty()) {
            assert!(c.rank >= Rank(13) && c.rank <= Rank(24), "红方 rank+0xc 编码域");
        }
    }
