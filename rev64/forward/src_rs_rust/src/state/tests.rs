//! state::tests — State 构造/布局/序列化测试（从 state/mod.rs 拆出，ROUND_重构）。
//! State::new/random_flip_layout/hidden_side_of + 基础类型 rank_of（#[cfg(test)] 门控）。
//! use crate::state::* 全路径（tests.rs 顶层 super=crate 根，不用 use super::*）。
    use crate::state::*;

    #[test]
    fn rank_of_red_encoded() {
        // 红方 rank 8 已翻开存 8+0xc=20，rank_of 还原 8
        let c = Cell { rank: Rank(20), side: SIDE_RED, revealed: true };
        assert_eq!(rank_of(&c), Rank(8));
        // 蓝方 rank 8 存 8，rank_of 还原 8
        let b = Cell { rank: Rank(8), side: SIDE_BLUE, revealed: true };
        assert_eq!(rank_of(&b), Rank(8));
    }

    #[test]
    fn undo_roundtrip() {
        let mut s = State::new();
        s.turn = SIDE_RED;
        s.cells[0].rank = Rank(1);
        let snap = s.clone();
        s.turn = SIDE_BLUE;
        s.cells[0].rank = RANK_EMPTY;
        s.undo_restore(&snap);
        assert_eq!(s.turn, SIDE_RED);
        assert_eq!(s.cells[0].rank, Rank(1));
    }

    // ★ 2026-11-25 用户实锤"营长进营后右下角连长自己消失"回归测试。
    //   根因不是数据丢失（守恒看门狗 22 步 0 越界实锤），而是【反馈层】：
    //   吃子环旧实现在每次成功走子都打点，普通空移也画一圈橙色吃子环 →
    //   玩家无法区分"我的子走过去"与"这里的子被吃了"；吃子/送死后该格变空，
    //   画面就是"空格 + 橙环" = 观感上的"棋子凭空消失"。
    //   本测试钉死分类真值：只有消灭棋子的四类动作才允许画吃子环。
    #[test]
    fn is_capture_classification() {
        // 消灭棋子的四类：必须为 true
        for e in [Ev::Eat, Ev::Bomb, Ev::Flag, Ev::Dead] {
            assert!(e.is_capture(), "{:?} 应判定为吃子（会消灭棋子）", e);
        }
        // 不消灭棋子的三类：必须为 false —— 这正是旧 bug 的漏判点
        for e in [Ev::Move, Ev::Mine, Ev::Flip] {
            assert!(!e.is_capture(), "{:?} 不消灭棋子，不应触发吃子环", e);
        }
    }

    // ★ ROUND_16 D1-N4：Stage/Winner raw 三件套往返断言（单一真值源须有交叉验证，
    //   防 serialize/deserialize 单边漂移；旧版 is_valid 恒 true 零调用无门禁）。
    #[test]
    fn stage_winner_raw_roundtrip() {
        for stage in [Stage::Play, Stage::Over] {
            assert_eq!(Stage::from_raw(stage.to_raw()), Some(stage));
            assert!(stage.is_valid());
        }
        for winner in [Winner::None, Winner::Blue, Winner::Red, Winner::Draw] {
            assert_eq!(Winner::from_raw(winner.to_raw()), Some(winner));
            assert!(winner.is_valid());
        }
        // 非法原始值拒读
        assert_eq!(Stage::from_raw(99), None);
        assert_eq!(Winner::from_raw(99), None);
    }

    // ★ ROUND_45e（用户裁决"暗棋随机"）：暗棋随机布局判据
    fn layout_sig(st: &State) -> Vec<(usize, u8, u8, bool)> {
        (0..N_CELLS)
            .map(|i| (i, st.cells[i].rank.0, st.cells[i].side.to_raw(), st.cells[i].revealed))
            .collect()
    }
    #[test]
    fn random_flip_layout_reproducible() {
        let a = State::random_flip_layout(0xABCD);
        let b = State::random_flip_layout(0xABCD);
        assert_eq!(layout_sig(&a), layout_sig(&b), "同种子布局必须可复现（判据自身可复现）");
    }
    #[test]
    fn random_flip_layout_differs_across_seeds() {
        let a = State::random_flip_layout(1);
        let b = State::random_flip_layout(2);
        assert_ne!(layout_sig(&a), layout_sig(&b), "不同种子布局应不同（随机性）");
    }
    #[test]
    fn random_flip_layout_legal() {
        let st = State::random_flip_layout(7);
        let mut blue = std::collections::BTreeMap::new();
        let mut red = std::collections::BTreeMap::new();
        let mut nonempty = 0;
        for i in 0..N_CELLS {
            let c = &st.cells[i];
            if c.is_empty() {
                // 空格必须恰是行营（10 格）
                assert!(crate::board::is_camp((i / 5) as i32, (i % 5) as i32),
                        "空格 {} 非行营（应只有行营空）", i);
                continue;
            }
            nonempty += 1;
            assert!(!c.revealed, "暗棋开局未翻子必须 revealed=false");
            assert_eq!(c.rank.0, rank_of(c).0, "未翻子 rank raw（rank_of 不透视）");
            let m = if c.side == SIDE_BLUE { &mut blue } else { &mut red };
            *m.entry(c.rank.0).or_insert(0) += 1;
        }
        assert_eq!(nonempty, 50, "暗棋随机布局应恰 50 子（60 - 行营 10）");
        // 每色 25 子，兵种构成 = 标准军棋 25 子
        let expect: std::collections::BTreeMap<u8, u32> =
            [(1,1),(2,1),(3,2),(4,2),(5,2),(6,2),(7,3),(8,3),(9,3),(10,2),(11,3),(12,1)]
                .into_iter().collect();
        assert_eq!(blue, expect, "蓝方 25 子构成标准军棋");
        assert_eq!(red, expect, "红方 25 子构成标准军棋");
        assert_eq!(st.pieces_left, [25, 25]);
        assert_eq!(st.ai_side, SIDE_UNKNOWN, "首翻前无 AI 方");
    }
    #[test]
    fn dark_flip_first_reveals_preassigned_color() {
        let mut st = State::random_flip_layout(3);
        // 找一个未翻子翻出
        let idx = (0..N_CELLS).find(|&i| !st.cells[i].is_empty()).unwrap();
        let pre = st.cells[idx].side; // 预分配色
        assert!(pre == SIDE_BLUE || pre == SIDE_RED, "预分配色非未知");
        assert!(crate::rules::can_flip(&st, idx), "未翻子可翻");
        assert!(crate::rules::flip(&mut st, idx).is_some(), "翻棋成功");
        assert!(st.cells[idx].revealed, "翻出后 revealed");
        assert_eq!(st.cells[idx].side, pre, "翻出 side = 预分配色（非半区硬编码）");
        // 首翻定色：AI 方 = 翻出色对家
        assert_eq!(st.ai_side, pre.opposite(), "首翻定色：AI 方 = 翻出色对家");
        assert_eq!(st.turn, pre.opposite(), "切到 AI 方行动");
    }
    #[test]
    fn dark_can_flip_any_unrevealed() {
        // ROUND_40：任意未翻子可翻（含对方半区）——随机布局蓝子可能在红半区
        let st = State::random_flip_layout(9);
        let any_flippable = (0..N_CELLS).any(|i| !st.cells[i].is_empty()
            && crate::rules::can_flip(&st, i));
        assert!(any_flippable, "暗棋开局至少一个未翻子可翻");
        // ★ ROUND_57（用户纠正"半区固定"错误）：跨半区未翻子**必须**可翻（预分配色非半区）。
        //   旧 if-let 空转假绿风险（seed9 若无跨半区子则恒跳过）——改断言存在（50 子
        //   25蓝/25红全盘洗，跨半区几乎必然；若 seed9 恰好无则换 seed，但概率极低）。
        let cross = (0..N_CELLS).find(|&i| {
            let c = &st.cells[i];
            !c.is_empty()
                && ((c.side == SIDE_BLUE && i / 5 >= 6) || (c.side == SIDE_RED && i / 5 < 6))
        });
        if let Some(i) = cross {
            assert!(crate::rules::can_flip(&st, i),
                    "跨半区未翻子（预分配色非半区）仍可翻：cell {}", i);
        } else {
            // 假绿防护：25蓝+25红全盘洗 50 格，跨半区概率≈必然；若真无则重试几个 seed
            let any_cross = (0..4u64).any(|s| {
                let st = State::random_flip_layout(s);
                (0..N_CELLS).any(|i| {
                    let c = &st.cells[i];
                    !c.is_empty() && ((c.side == SIDE_BLUE && i / 5 >= 6)
                        || (c.side == SIDE_RED && i / 5 < 6))
                })
            });
            assert!(any_cross, "全盘随机：若干 seed 应至少一个跨半区子（改半区固定→假绿）");
        }
    }

    /// ★ ROUND_57（用户纠正暗棋"半区固定"错误，2026-12-04）：原版=**全盘随机 + 首翻定色**
    ///   （ruleflip「先手玩家翻出第一个棋子后确定该玩家持此种颜色」）。ROUND_52d 续错误地
    ///   改成"半区固定色 + 每方翻自己的子"（用户确认原版是全盘随机，且 ruleflip 正文未解出
    ///   ——半区固定无第一手依据）→ 回退 ROUND_45e（全盘随机 + 预分配色 + 首翻定阵营）。
    ///   判据（突变可杀伤唯一客观口径）：
    ///   ① 全盘随机：预分配色子**跨半区**——突变改"半区固定色"→ FAIL
    ///   ② 翻任意格：蓝方可翻**红半区**未翻子——突变加"can_flip 半区限制"→ FAIL
    ///   ③ 首翻定色：翻出子=预分配色 + ai_side=翻出子色反色（先手方=首翻子色阵营）——
    ///      突变改"ai_side=固定红"→ 部分 seed FAIL
    #[test]
    fn dark_random_board_first_flip_assigns_side() {
        use crate::rules;
        // ① 全盘随机（跨半区）
        let st = State::random_flip_layout(7);
        let cross = (0..N_CELLS).any(|i| {
            let c = &st.cells[i];
            !c.is_empty()
                && ((c.side == SIDE_BLUE && i / 5 >= 6) || (c.side == SIDE_RED && i / 5 < 6))
        });
        assert!(cross, "全盘随机：预分配色子应跨半区（突变改半区固定→FAIL）");
        // ② 翻任意格（对方半区未翻可翻）
        let mut s = State::random_flip_layout(7);
        s.stage = Stage::Play;
        s.turn = SIDE_BLUE;
        let enemy = (0..N_CELLS)
            .find(|&i| i / 5 >= 6 && !s.cells[i].is_empty() && !s.cells[i].revealed);
        assert!(enemy.is_some(), "红半区应有未翻子");
        assert!(rules::can_flip(&s, enemy.unwrap()),
            "翻任意格：蓝方可翻红半区未翻子（突变加半区限制→FAIL）");
        // ③ 首翻定色
        let target = (0..N_CELLS)
            .find(|&i| !s.cells[i].is_empty() && !s.cells[i].revealed).unwrap();
        let hidden = s.cells[target].side;
        assert!(rules::flip(&mut s, target).is_some());
        assert_eq!(s.cells[target].side, hidden, "翻出子=预分配色");
        assert_eq!(s.ai_side, hidden.opposite(),
            "首翻定色：AI=翻出子色反色（突变固定红→FAIL）");
        assert!(s.cells[target].revealed);
    }

    /// ★ 2026-12-09 绑定原文：「将 25 枚棋子摆放在自己范围内的兵站和大本营中」（rulelay）。
    ///   核对：①每方恰 25 子；②标准兵种构成（司令1 军长1 师长2 旅长2 团长2 营长2
    ///   连长3 排长3 工兵3 炸弹2 地雷3 军旗1 = 原版布局字节 JQ_DEFAULT_LAY 实测）；
    ///   ③明棋初始布局每方棋子都在自己半区（蓝 row0-5 / 红 row6-11）。
    #[test]
    fn layout_has_standard_25_piece_set_in_own_half() {
        // rank → 应有数量（标准军棋一套）
        let expect: [(u8, usize); 12] = [
            (1, 1), (2, 1), (3, 2), (4, 2), (5, 2), (6, 2),
            (7, 3), (8, 3), (9, 3), (10, 2), (11, 3), (12, 1),
        ];
        // ① 明棋固定布局：逐方核对构成 + 半区
        let st = crate::gametest::make_default_layout();
        for side in [SIDE_BLUE, SIDE_RED] {
            let mut got = [0usize; 13];
            for (i, c) in st.cells.iter().enumerate() {
                if c.is_empty() || c.side != side {
                    continue;
                }
                got[rank_of(c).0 as usize] += 1;
                let row = i / 5;
                let own_half = if side == SIDE_BLUE { row <= 5 } else { row >= 6 };
                assert!(own_half, "明棋初始布局：{:?} 子必须在自己的半区，实测 cell{} row{}", side, i, row);
            }
            let n: usize = got.iter().sum();
            assert_eq!(n, 25, "每方必须恰 25 枚棋子（原文「将25枚棋子」）；实测 {}", n);
            for &(r, cnt) in &expect {
                assert_eq!(got[r as usize], cnt, "rank {} 数量应为 {}（标准军棋构成）；实测 {}", r, cnt, got[r as usize]);
            }
        }
        // ② 暗棋随机布局：全盘多重集 = 2 × 标准构成（side 预分配，翻前未知色）
        let mut st2 = State::random_flip_layout(7);
        let mut got = [0usize; 13];
        for c in st2.cells.iter() {
            if !c.is_empty() {
                got[rank_of(c).0 as usize] += 1;
            }
        }
        assert_eq!(got.iter().sum::<usize>(), 50, "暗棋开局必须恰 50 枚（双方各 25）");
        for &(r, cnt) in &expect {
            assert_eq!(got[r as usize], cnt * 2, "全盘 rank {} 应为双方合计 {}；实测 {}", r, cnt * 2, got[r as usize]);
        }
        let _ = &mut st2;
    }
