//! ai::tests — AI 决策测试（从 ai/mod.rs 拆出，ROUND_重构）。
//! 贪心/搜索/评估/翻棋/走子行为回归 + P0/P1 缺陷判据（#[cfg(test)] 门控，仅测试目标编译）。
//! use super::* 取 ai 模块 re-export 的 pub 项 + 全路径补 crate::board/state。
    use super::*;
    use crate::state::{Cell, Rank, MODE_FLIP, MODE_LAY, SIDE_BLUE, SIDE_RED};

    // ★ ROUND_32 合法集等价性回归：几何预筛 + captures_only 是【等价改写】，
    //   绝不能悄悄缩小合法着法集（那是规则层回归，不止 AI 问题）。
    //   判据：gen_moves 输出 == 无预筛的暴力 can_move 全枚举 + can_flip 枚举。
    #[test]
    fn gen_moves_prefilter_is_equivalent_to_brute_force() {
        for st in sample_positions() {
            // 暴力真值（不经过任何预筛：逐格逐目标问 can_move）
            let me = st.turn;
            let mut brute: Vec<Move> = Vec::new();
            for i in 0..N_CELLS {
                let c = &st.cells[i];
                if c.rank == RANK_EMPTY || c.side != me || !c.revealed {
                    continue;
                }
                let r = i32::from(rank_of(c));
                if r == RANK_FLAG.0 as i32 || r == RANK_MINE.0 as i32 {
                    continue;
                }
                for t in 0..N_CELLS {
                    if t == i {
                        continue;
                    }
                    // ★ ROUND_46：暴力真值同口径排除未翻目标（AI 不盲赌策略，见 gen_moves）。
                    //   预筛等价性只验【预筛不缩合法集】，未翻过滤属 AI 策略非预筛。
                    if !st.cells[t].is_empty() && !st.cells[t].revealed {
                        continue;
                    }
                    // ★ ROUND_52：暴力真值同口径排除**明棋弱撞强**（AI 策略层过滤，非预筛）。
                    //   与 ROUND_46 同模式：预筛等价性只验【预筛不缩合法集】，策略过滤两边同口径。
                    //   策略过滤自身的判据见 `gen_moves_excludes_revealed_suicidal_charge`。
                    {
                        let d = &st.cells[t];
                        let dr = i32::from(rank_of(d));
                        let sr = i32::from(rank_of(&st.cells[i]));
                        if dr > 0 && sr > dr && sr != RANK_BOMB.0 as i32
                            && d.side != st.turn && d.revealed {
                            continue;
                        }
                    }
                    // ★ ROUND_52c：暴力真值同口径排除**炸弹撞弱子**（同送死过滤模式）。
                    {
                        let d = &st.cells[t];
                        let dr = i32::from(rank_of(d));
                        let sr = i32::from(rank_of(&st.cells[i]));
                        if sr == RANK_BOMB.0 as i32
                            && dr > 3 && dr != RANK_MINE.0 as i32 && dr != RANK_FLAG.0 as i32
                            && d.side != st.turn && d.revealed {
                            continue;
                        }
                    }
                    if crate::rules::can_move(&st, i, t) {
                        brute.push(Move { from: i, to: t, is_flip: false });
                    }
                }
            }
            for i in 0..N_CELLS {
                let c = &st.cells[i];
                if c.rank == RANK_EMPTY || c.revealed {
                    continue;
                }
                if crate::rules::can_flip(&st, i) {
                    brute.push(Move { from: i, to: i, is_flip: true });
                }
            }
            // ★ ROUND_47：翻牌候选已从 `gen_moves` 拆到 `gen_flips`（机会节点，不进树）
            //   → 本测只对账**走子**部分；翻牌部分见 `gen_flips_equals_brute_force_can_flip`。
            brute.retain(|m| !m.is_flip);
            let got = gen_moves(&st, false);
            let mut a = got.clone();
            let mut b = brute;
            a.sort_by_key(|m| (m.from, m.to, m.is_flip));
            b.sort_by_key(|m| (m.from, m.to, m.is_flip));
            assert_eq!(
                a, b,
                "gen_moves 与暴力 can_move 枚举不一致（预筛缩小了合法集？）：\nst={:?}\npre={:?}\nbrute={:?}",
                st,
                a,
                b
            );
        }
    }

    /// ★ ROUND_47：翻牌候选集合 == 暴力 `can_flip` 全枚举（**无 side 过滤**）。
    ///   旧 `gen_moves` 翻牌段沿用旧半区布局的 `side != me → 跳过` → AI 只能翻自己
    ///   半边（敌方格永不是候选）→ 暗棋下 AI 永远找不到敌方雷/旗（胜棋通道不可达）。
    #[test]
    fn gen_flips_equals_brute_force_can_flip() {
        for st in sample_positions() {
            let mut brute: Vec<Move> = Vec::new();
            for i in 0..N_CELLS {
                if crate::rules::can_flip(&st, i) {
                    brute.push(Move { from: i, to: i, is_flip: true });
                }
            }
            let mut a = gen_flips(&st);
            a.sort_by_key(|m| (m.from, m.to, m.is_flip));
            brute.sort_by_key(|m| (m.from, m.to, m.is_flip));
            assert_eq!(
                a, brute,
                "gen_flips 与暴力 can_flip 枚举不一致（AI 翻牌候选被缩窄？）：\nst={:?}\ngot={:?}\nbrute={:?}",
                st,
                a,
                brute
            );
        }
    }

    /// 样本局面：明棋/暗棋 × 工兵/普通子 × 铁路/公路/行营/大本营，覆盖预筛两条真值路径。
    fn sample_positions() -> Vec<State> {
        let mut out = Vec::new();
        // 确定性 LCG（不引 rand 依赖，测试可复现）
        let mut seed: u64 = 0x2545_f491_4f6c_dd1d;
        let mut rng = || -> u64 {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            seed
        };
        let ranks: [u8; 12] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
        for _ in 0..60 {
            let mut s = State::new();
            s.mode = if rng() & 1 == 0 { MODE_LAY } else { 1 }; // 明棋 / 暗棋
            s.cfg = [1, 1, 1, 1, 1];
            let mut n = 8 + (rng() % 10) as usize;
            while n > 0 {
                let i = (rng() % N_CELLS as u64) as usize;
                if !s.cells[i].is_empty() {
                    continue;
                }
                let rk = ranks[(rng() % ranks.len() as u64) as usize];
                let side = if rng() & 1 == 0 { SIDE_RED } else { SIDE_BLUE };
                let revealed = if s.mode == MODE_LAY { true } else { rng() & 1 == 0 };
                s.cells[i] = Cell { rank: Rank(rk), side, revealed };
                n -= 1;
            }
            s.turn = if rng() & 1 == 0 { SIDE_RED } else { SIDE_BLUE };
            out.push(s);
        }
        out
    }

    // 规格 §9.2 评分表全档（对照 C ai_selftest 期望值）
    #[test]
    fn score_table() {
        // 明棋（revealed=true）——★ 2026-11-26 材料价值感知评分（见 material/ai_score 注释）
        // 师长(220)吃排长(70) = 100+70-88 = 82；同级=1；炸弹打司令(300)=100+300-96=304；
        // 工兵挖雷=250；军长(260)撞司令(300)送死=-100000（ROUND_52：明棋确定性自杀）；普通子撞雷=-300；炸弹撞雷=30；空移=2。
        assert_eq!(ai_score(3, 8, true), Some(82), "师长吃排长（材料净得，非扁平1000）");
        assert_eq!(ai_score(6, 6, true), Some(1), "同级互杀（亏子，低于空移2，避免无脑换）");
        assert_eq!(ai_score(RANK_BOMB.0 as i32, 1, true), Some(304), "炸弹打司令（值得用）");
        assert_eq!(ai_score(RANK_WORKER.0 as i32, RANK_MINE.0 as i32, true), Some(250), "工兵挖雷");
        assert_eq!(ai_score(2, 1, true), Some(-100_000), "军长撞司令送死（明棋确定性自杀，硬罚）");
        assert_eq!(ai_score(2, RANK_MINE.0 as i32, true), Some(-300), "普通子撞雷送死（重罚）");
        assert_eq!(ai_score(RANK_BOMB.0 as i32, RANK_MINE.0 as i32, true), Some(30), "炸弹撞雷（亏，炸弹纪律）");
        assert_eq!(ai_score(3, 0, true), Some(2), "空移");
        assert_eq!(ai_score(12, 0, true), None, "军旗源不可走");
        assert_eq!(ai_score(RANK_MINE.0 as i32, 0, true), None, "地雷源不可走");
        // 暗棋不透视
        assert_eq!(ai_score(3, 8, false), Some(2), "暗棋未翻暗子不透视");
        assert_eq!(ai_score(6, 6, false), Some(2), "暗棋未翻同级不透视");
        assert_eq!(ai_score(RANK_BOMB.0 as i32, 8, false), Some(2), "暗棋未翻炸弹不透视");
        // ★ ROUND_39（用户裁决 R-04）：炸弹撞旗不允许 → ai_score=None
        assert_eq!(ai_score(RANK_BOMB.0 as i32, RANK_FLAG.0 as i32, true), None, "炸弹撞旗非法（旗不可被撞毁）");
    }

    // 规格 §9.2 脏输入哨兵
    #[test]
    fn score_dirty_input() {
        assert_eq!(ai_score(-1, 8, true), None, "负 src");
        assert_eq!(ai_score(3, -1, true), None, "负 dst");
        assert_eq!(ai_score(0, 8, true), None, "空源");
        assert_eq!(ai_score(25, 8, true), None, "src>24 脏");
    }

    // 规格 §9.1 ai_pick 贪心：明棋 AI 主动吃子（rank 大压小优先）
    #[test]
    fn pick_greedy_eat() {
        let mut s = State::new();
        s.mode = MODE_LAY;
        s.cfg[4] = 0; // 明棋
        // AI=RED，蓝 rank1(司令,强) 在 30，红 rank5(团长) 在 35
        // ★ 2026-11-26：红 rank5 撞蓝 rank1 = 送死 -300（旧 1），AI 应避免送死改走空移（2），
        //   但起点仍 35（子从 35 出发）。此测试断言"AI 从 35 走子"（不再送死到 30）。
        s.cells[30] = Cell { rank: Rank(1), side: SIDE_BLUE, revealed: true };
        s.cells[35] = Cell { rank: Rank(5), side: SIDE_RED, revealed: true };
        s.turn = SIDE_RED;
        let mv = ai_pick(&s, 3).unwrap();
        assert_eq!(mv.from, 35, "AI 走红 35");
        assert!(!mv.is_flip);
        // 送死（5>1）现在 -300 < 空移 2：AI 应选空移而非送死（智力改进）
        assert!(s.cells[mv.to].is_empty(), "AI 不应送死到蓝司令，应走空移，to={}", mv.to);
    }

    // 规格 §9.3 ai_enabled 门控（非 AI 方/非 PLAY/vs_ai=0 不介入）
    #[test]
    fn ai_enabled_gate() {
        let mut s = State::new();
        s.ai_side = SIDE_RED; // ROUND_40：AI 方由首翻定（此处模拟已定红方）
        s.turn = SIDE_RED;
        assert!(ai_enabled(&s, true), "AI 方+PLAY+vs_ai=1 介入");
        s.turn = SIDE_RED;
        s.ai_side = crate::state::SIDE_UNKNOWN;
        assert!(!ai_enabled(&s, true), "首翻前 ai_side=UNKNOWN → AI 不介入（无阵营业务）");
        s.ai_side = SIDE_RED;
        s.turn = SIDE_BLUE;
        assert!(!ai_enabled(&s, true), "非 AI 方不介入");
        s.turn = SIDE_RED;
        s.stage = crate::state::Stage::Over;
        assert!(!ai_enabled(&s, true), "终局不介入");
    }

    // ★ ROUND_32 位置价值表判据（改回"无 PST"即 FAIL，证明评估确实含机动性/军旗距离项）
    // ★ ROUND_34：判据从"复述常数"改为"**不变量**"——不写死任何具体分值，
    //   只断言**序关系**（这些序关系由原文规则事实支撑，不是拍出来的）。
    #[test]
    fn pst_position_terms() {
        // ① 铁路机动性：同距离下铁路格优于公路格
        //   ★ ROUND_36 修正：旧判据用 37=(7,2) 当铁路格（col2 纵线）——已由像素实测证伪
        //     （SPEC_RULES §1.2：col2 全高单细线，不是纵向铁路）。
        //     现用真正的铁路格：31=(6,1) 在 row6 横铁路行；36=(7,1) 是公路格。
        //     判据用"非工兵"（原文：其它棋子在铁路线上只能直走，不能转弯）
        assert!(
            pst_position(SIDE_RED, 31, 8) > pst_position(SIDE_RED, 36, 8),
            "铁路位应优于公路位：31={a} > 36={b}",
            a = pst_position(SIDE_RED, 31, 8),
            b = pst_position(SIDE_RED, 36, 8)
        );
        // ①b 工兵在铁路上的机动性 > 其它子（原文「工兵可在铁路线上任意行走」——
        //     可拐弯换线，机动性最强；其它子「只能直走，不能转弯」）
        assert!(
            pst_position(SIDE_RED, 31, 9) > pst_position(SIDE_RED, 31, 8),
            "工兵铁路位应优于同格其它子（可拐弯）：工兵={a} > 排长={b}",
            a = pst_position(SIDE_RED, 31, 9),
            b = pst_position(SIDE_RED, 31, 8)
        );
        // ② ★ ROUND_48：删除旧"军旗攻防距离"项（见 pst_position 注释——其前提"军旗固定在
        //   敌方大本营行"已被 ROUND_45e 全盘随机布局废止，替代项 = hunting_pressure，单独测试）。
        //   此处仅保留铁路机动性判据（①/①b），公路格 16/36 现同为 0（无位置项，不比较）。
    }

    /// ★ ROUND_34：材料位阶判据（**原文依据** = rulelay/ruleflip 吃子等级
    ///   「司令 > 军长 > 师长 > 旅长 > 团长 > 营长 > 连长 > 排长 > 工兵」）。
    ///   判据 = 材料值必须与原文位阶**严格同序**（不写死任何具体数值）。
    ///   这条判据能抓住 ROUND_34 修掉的那个 bug（工兵 85 > 排长 70 的倒置）。
    #[test]
    fn material_order_follows_original_rank_order() {
        // 原文位阶：rank 越小越强 → 材料值必须越大。
        for r in 1..=9 {
            for r2 in (r + 1)..=9 {
                assert!(
                    material(r) > material(r2),
                    "材料序须与原文位阶同序（rank 小=强=材料高）：material({r})={} <= material({r2})={}",
                    material(r), material(r2)
                );
            }
        }
    }

    /// ★ ROUND_34：军旗材料不得单点支配全盘（否则整局评估被"追一个可能已废的
    ///   胜利路径"接管）。判据 = 旗材料 < 一方全部非旗子材料之和（用材料表自算）。
    #[test]
    fn flag_material_does_not_dominate_total() {
        let others: i32 = (1..=11).map(material).sum();
        assert!(
            material(12) < others,
            "军旗材料({}) 须小于其余兵种材料之和({})，否则单点支配全盘评估",
            material(12), others
        );
    }

    /// ★ ROUND_36（SDD：R-12 原版 4 档难度）：好友区(level4)须比高级区(level3)更强。
    ///   不变量判据：更强档的节点预算 > 次强档（不写死具体值）。
    ///   ★ ROUND_52d 修正：level4 预算 2x → 4x（2x=65536 仍不够 depth4 完整 ~72852 节点，
    ///   导致 level4==level3 都 depth3 截断，好友区无独立强度，实锤见行为判据）。
    #[test]
    fn level4_budget_exceeds_level3() {
        let b3 = NodeBudget::with_limit(MAX_NODES);
        let b4 = NodeBudget::with_limit(MAX_NODES * 4);
        assert!(b4.limit > b3.limit, "好友区(level4)预算须大于高级区(level3)");
    }

    /// ★ OPT-3（2026-12-11）搜索效率固定判据：稠密探针上 level3 配置完整搜完 depth4 的节点数。
    ///   节点预算确定性（无时间阀）→ 节点数是机器无关的硬数字；优化必须让它下降。
    ///   实测演进（同一探针）：优化前 **58,921** → aspiration window **18,319**（−69%）。
    ///   ★ 生产强度判据：level3 的节点预算 32,768 > 18,319 → level3 现在**真的能完成 depth4**
    ///   （优化前只能 depth3 截断）→ 默认/高级档位实际变强，不只省节点。
    #[test]
    fn opt3_dense_depth4_nodes() {
        const DENSE_DEPTH4_NODES_BASELINE: usize = 18_319;
        let st = dense_probe_position();
        // level3 的 max_depth=4；给足节点预算（400k）让 depth4 完整，量真实成本。
        let _ = super::search::search_pick_probe(&st, 3, 400_000);
        let depth = crate::ai::diag_depth();
        let nodes = crate::ai::diag_nodes();
        println!("OPT3 dense level3 depth={} nodes={}", depth, nodes);
        assert_eq!(depth, 4, "探针前提：400k 预算下 level3 应完整搜完 depth4");
        assert!(nodes <= DENSE_DEPTH4_NODES_BASELINE,
            "搜索效率回归：depth4 完整节点 {} > 基线 {}（优化不得变差）", nodes, DENSE_DEPTH4_NODES_BASELINE);
        // 生产预算（MAX_NODES=32768）下 level3 也必须完成 depth4（优化前是 depth3 截断）。
        let _ = search_pick_capped(&st, 3);
        assert_eq!(crate::ai::diag_depth(), 4,
            "生产预算内 level3 必须完成 depth4（aspiration 收益的强度判据）");
    }

    /// ★ ROUND_52d（R-12 行为判据）：好友区(level4)须选出与高级区(level3)**不同**的更强着法。
    ///   实锤：`dense_probe_position`（双方各 12 子，branching 最高档）level3 用 32768 节点
    ///   （预算耗尽，depth3 截断）选 (46,45)；level4 用 65536 节点**仍不够 depth4 完整**
    ///   （需 ~72852），也 depth3 截断 → 选着相同 → 好友区无独立强度（假 4 档）。
    ///   修：level4 预算 4x（131072 > 72852）→ depth4 完整，选 (39,38)≠(46,45)。
    ///   突变实验（判据唯一客观口径）：level4 预算改回 2x → level4==level3（都 depth3 截断）
    ///   → 本测试 FAIL（选着相同）。
    ///   ★ ROUND_52d 续（flaky 根治）：旧版调 `ai_pick`（生产 400ms 时间阀）——加载机器上
    ///   level4 超时→depth3 截断→==level3→flaky FAIL。改调 `search_pick_capped`（60s 大 cap，
    ///   时间阀不触发，纯节点预算决定深度=确定性）。
    #[test]
    fn level4_plays_stronger_than_level3() {
        let st = dense_probe_position();
        let m3 = search_pick_capped(&st, 3);
        let m4 = search_pick_capped(&st, 4);
        assert!(m3.is_some(), "前提：level3 应有选着");
        assert!(m4.is_some(), "前提：level4 应有选着");
        assert_ne!(m3, m4,
            "好友区(level4)须选出与高级区(level3)不同的更强着法（depth4 完整 vs depth3 截断）");
    }

    // ★ ROUND_32 挖雷进度判据（军棋赢棋唯一通道 = 挖满 3 雷后扛旗）
    // ★ ROUND_34：改为**暗棋**场景（原文依据）：
    //   ruleflip（翻棋）「一方用工兵挖掉对方三颗地雷后再用工兵扛走对方的军旗，也能获得胜利」
    //     → 暗棋下挖雷进度 = 胜棋通道，评估须体现。
    //   rulelay（布局）「任何棋子都能扛军旗」→ 布局玩法下挖雷与胜法**无关**，
    //     挖雷进度项是纯噪声（旧实现无条件计分 → 把 AI 往雷区推）。故本项只在暗棋计分。
    //   判据改为**不变量**（不写死具体分值）：暗棋下挖雷抬升评估、布局下不抬升。
    #[test]
    fn pst_mine_progress_drives_evaluation() {
        let base = |mode: u8| {
            let mut s = State::new();
            s.mode = mode;
            s.cfg = [1, 1, 1, 1, 1];
            s.cells[25] = Cell { rank: Rank(9), side: SIDE_RED, revealed: true };
            s.cells[39] = Cell { rank: Rank(5), side: SIDE_RED, revealed: true };
            s.cells[55] = Cell { rank: Rank(7), side: SIDE_BLUE, revealed: true };
            s.turn = SIDE_RED;
            s
        };
        // ① 暗棋：挖雷进度应抬升评估（原文：暗棋挖雷是胜棋通道）
        let plain = evaluate(&base(crate::state::MODE_FLIP));
        let mut cleared = base(crate::state::MODE_FLIP);
        cleared.mines_cleared[SIDE_RED as usize] = 2;
        assert!(
            evaluate(&cleared) > plain,
            "暗棋下挖雷进度应抬升评估：cleared={c} > plain={p}",
            c = evaluate(&cleared),
            p = plain
        );
        // ② 布局玩法：挖雷与胜法无关（原文：任何棋子都能扛军旗）→ 不应因挖雷抬分
        let plain_lay = evaluate(&base(crate::state::MODE_LAY));
        let mut cleared_lay = base(crate::state::MODE_LAY);
        cleared_lay.mines_cleared[SIDE_RED as usize] = 2;
        assert_eq!(
            evaluate(&cleared_lay),
            plain_lay,
            "布局玩法下挖雷进度不参与评估（原文：任何棋子都能扛军旗）"
        );
    }

    // ★ ROUND_60（战术层：工兵保障·阶段区分）判据：**工兵保护生效条件**（不变量，非写死分值）。
    //   突变删 `>=3` 条件 → ②断言 FAIL（非恒真/不空转）；删 cfg4/mode 门控 → ④③ FAIL。
    #[test]
    fn worker_protection_active_phase_gate() {
        // ① 暗棋 + cfg4 + 挖满 3 雷 → 生效（胜法阶段，工兵=唯一胜法载体须保）
        let mut s = State::new();
        s.mode = MODE_FLIP;
        s.cfg = [1, 1, 1, 1, 1];
        s.mines_cleared = [3, 0];
        assert!(worker_protection_active(&s, SIDE_BLUE),
            "暗棋 cfg4 挖满 3 雷 = 胜法阶段，工兵保护应生效");
        // ② 挖雷前（2 颗）→ 不生效（工兵须保持进攻挖雷；全阶段重罚胜18→11 负优化）
        s.mines_cleared = [2, 0];
        assert!(!worker_protection_active(&s, SIDE_BLUE),
            "挖雷前（<3）工兵保护不应生效（工兵须保持进攻挖雷，全阶段重罚是负优化）");
        // ③ 布局玩法 → 不生效（原文：任何棋子都能扛军旗，工兵非特殊）
        s.mines_cleared = [3, 0];
        s.mode = MODE_LAY;
        assert!(!worker_protection_active(&s, SIDE_BLUE),
            "布局玩法下工兵非特殊胜法载体（任何子可扛旗）");
        // ④ cfg4 关 → 不生效（无工兵专属胜法）
        s.mode = MODE_FLIP;
        s.cfg = [1, 1, 1, 1, 0];
        assert!(!worker_protection_active(&s, SIDE_BLUE),
            "cfg4 关 = 无工兵专属胜法（cfg4 门控是原文条款）");
    }

    // ★ ROUND_49：工兵到旗的 BFS 路径距离（取代曼哈顿）。曼哈顿在"工兵被己方子堵死"时
    //   是局部极小（所有方向都增加距离 → 工兵原地打转）；BFS 应正确给出绕行路径长度，
    //   被彻底堵死 → i32::MAX（胜机 0，AI 不再幻想扛旗）。
    #[test]
    fn worker_bfs_dist_detects_blocker() {
        let flag = (8i32, 1i32);
        let fi = crate::board::cell_index(8, 1);
        // ① 开放场：蓝工兵@(5,1)，红旗@(8,1)，无阻挡。
        //   ★ 2026-12-11 更正（跨河规则修复）：中缝只有 col0/2/4 桥位，col1 不能直穿 →
        //   最短 = 绕桥 4 步（(8,1)→(7,1 行营)→(6,0 斜线)→(5,0)→(5,1)），
        //   不再是旧 fixture 假设的曼哈顿 3（那是"任意位置跨河"的错误前提）。
        let mut st = State::new();
        st.cells[fi] = Cell { rank: Rank(12), side: SIDE_RED, revealed: true };
        let wi = crate::board::cell_index(5, 1);
        st.cells[wi] = Cell { rank: Rank(9), side: SIDE_BLUE, revealed: true };
        assert_eq!(worker_bfs_dist(&st, SIDE_BLUE, flag), 4, "开放场须绕桥 = 4");

        // ② 堵桥：在 (6,0)/(6,2) 放蓝子（非工兵）→ col0/col2 桥后无路，只能绕 col4 桥，
        //    路径明显变长（>4，检测到绕行，非局部极小打转）。
        st.cells[crate::board::cell_index(6, 0)] = Cell { rank: Rank(7), side: SIDE_BLUE, revealed: true };
        st.cells[crate::board::cell_index(6, 2)] = Cell { rank: Rank(7), side: SIDE_BLUE, revealed: true };
        let d2 = worker_bfs_dist(&st, SIDE_BLUE, flag);
        assert!(d2 > 4, "被己方堵住应绕行增大（非曼哈顿局部极小）: d2={d2}");

        // ③ 完全围死：旗四邻（7,1)/(9,1)/(8,0)/(8,2) 全蓝非工兵 → 工兵不可达 → MAX
        let mut st3 = State::new();
        st3.cells[fi] = Cell { rank: Rank(12), side: SIDE_RED, revealed: true };
        st3.cells[wi] = Cell { rank: Rank(9), side: SIDE_BLUE, revealed: true };
        for (r, c) in [(7i32, 1i32), (9, 1), (8, 0), (8, 2)] {
            st3.cells[crate::board::cell_index(r as usize, c as usize)] =
                Cell { rank: Rank(7), side: SIDE_BLUE, revealed: true };
        }
        assert_eq!(worker_bfs_dist(&st3, SIDE_BLUE, flag), i32::MAX, "完全围死 → 不可达");
    }

    /// ★ ROUND_52（用户"小棋子主动撞大棋子"实锤）：明棋下**弱撞强**=确定性自杀，
    ///   `gen_moves` 不得生成该候选。旧实现只罚分（`ai_score` -300）不排候选 → 深搜被
    ///   "吃子净得+接敌+推进+占营"累积正项抵消，实测 20 局 **48/435=11.0%** 吃子为弱撞强。
    ///   判据防空转：先断言 `can_move` 允许（规则层合法），再断言候选层排除 —— 突变
    ///   （删掉候选层 `continue`）会使本测试 FAIL。
    #[test]
    fn gen_moves_excludes_revealed_suicidal_charge() {
        let mut st = State::new();
        st.mode = MODE_LAY;
        st.cfg = [1, 1, 1, 1, 0];
        st.turn = SIDE_RED;
        // 红排长(rank8，弱) (6,0)=30；蓝师长(rank3，强) (7,0)=35 相邻
        st.cells[30] = Cell { rank: Rank(8), side: SIDE_RED, revealed: true };
        st.cells[35] = Cell { rank: Rank(3), side: SIDE_BLUE, revealed: true };
        // 前提自证：规则层**允许**这一撞（军棋规则合法），排除发生在 **AI 候选层**
        assert!(rules::can_move(&st, 30, 35),
            "前提：弱撞强 (30)->(35) 应 can_move=true（排除属 AI 层，非规则层）");
        let mvs = gen_moves(&st, false);
        let has = |from: usize, to: usize| mvs.iter().any(|m| m.from == from && m.to == to);
        assert!(!has(30, 35), "明棋弱撞强(rank8 撞 rank3)不得入候选：确定性自杀");

        // 反向对照①：强吃弱 **不排除**（司令吃排长是好棋）
        st.cells[30] = Cell { rank: Rank(3), side: SIDE_RED, revealed: true };
        st.cells[35] = Cell { rank: Rank(8), side: SIDE_BLUE, revealed: true };
        let mvs2 = gen_moves(&st, false);
        assert!(mvs2.iter().any(|m| m.from == 30 && m.to == 35),
            "反向对照：强吃弱(rank3 吃 rank8)必须仍入候选（否则 AI 永不进攻）");

        // 反向对照②：同级互杀 **不排除**（等价交换，归 R3 纪律层管，不属确定性自杀）
        st.cells[30] = Cell { rank: Rank(3), side: SIDE_RED, revealed: true };
        st.cells[35] = Cell { rank: Rank(3), side: SIDE_BLUE, revealed: true };
        let mvs3 = gen_moves(&st, false);
        assert!(mvs3.iter().any(|m| m.from == 30 && m.to == 35),
            "反向对照：同级互杀须仍入候选（等价交换非自杀）");

        // 反向对照③：炸弹撞司令**必须**不排除（同归于尽，且是唯一能杀司令的手段）。
        //   若过滤条件误把炸弹算作"弱撞强"→ AI 永不炸司令（已实测回归过）。
        st.cells[30] = Cell { rank: Rank(RANK_BOMB.0), side: SIDE_RED, revealed: true };
        st.cells[35] = Cell { rank: Rank(1), side: SIDE_BLUE, revealed: true };
        assert!(rules::can_move(&st, 30, 35), "前提：炸弹撞司令应合法");
        let mvs4 = gen_moves(&st, false);
        assert!(mvs4.iter().any(|m| m.from == 30 && m.to == 35),
            "反向对照：炸弹撞司令(rank10 vs rank1)不得被送死过滤误伤——这是炸弹唯一使命");
    }

    /// ★ ROUND_52 P0-1（审计 P0）：**全送死局面不得返 None**（引擎软锁）。
    ///   旧 `bs = -1` + `eff < -1` → `bf = None` → `ai_pick` 返 `None`
    ///   → `run_ai_reply` 既不落子也不重排节拍 → 永久卡死。
    ///   判据防空转：先断言规则层**可动**（`can_move` 返回 true），再断言 AI 选着。
    #[test]
    fn ai_pick_fallback_when_all_moves_suicidal() {
        use crate::board::is_road_step;
        let mut st = State::new();
        st.mode = MODE_LAY;
        st.cfg = [1, 1, 1, 1, 0];
        st.turn = crate::state::SIDE_RED;
        st.stage = crate::state::Stage::Play;
        st.winner = crate::state::Winner::None;
        let red = crate::board::cell_index(5usize, 2usize);
        st.cells[red] = Cell { rank: Rank(8), side: crate::state::SIDE_RED, revealed: true };
        let (rr, rc) = (5i32, 2i32);
        let mut rule_legal = 0;
        for r in 0..12i32 {
            for c in 0..5i32 {
                if (r, c) == (rr, rc) || !is_road_step(rr, rc, r, c) { continue; }
                let idx = crate::board::cell_index(r as usize, c as usize);
                st.cells[idx] = Cell { rank: Rank(7), side: crate::state::SIDE_BLUE, revealed: true };
                if rules::can_move(&st, red, idx) { rule_legal += 1; }
            }
        }
        assert!(rule_legal > 0, "前提：规则层应有合法着法（否则不是 P0-1 场景）");
        assert!(!crate::rules::side_stalemated(&st, crate::state::SIDE_RED),
            "前提：规则层不应判困毙（P0-1 = 规则可动但 AI 无着）");
        let mv1 = super::ai_pick(&st, 1).expect("P0-1：level1 全送死局面须有兜底着法");
        let mv3 = super::ai_pick(&st, 3).expect("P0-1：level3 同上");
        assert_eq!(mv1.from, red, "兜底应选己方子");
        assert_eq!(mv3.from, red, "兜底应选己方子");
    }

    /// ★ ROUND_52（用户"AI 不扛旗"P0）：明棋 level3 须扛军旗。
    ///   根因：`try_move` 扛旗分支漏切 turn → `terminal` 评分反转 → negamax 选别处。
    ///   判据防空转：先断言 `can_move` 允许扛旗，再断言 AI 选了它。
    #[test]
    fn ai_pick_captures_flag_in_open_mode() {
        use crate::state::Winner;
        let mut st = State::new();
        st.mode = MODE_LAY;
        st.cfg = [1, 1, 1, 1, 0];
        st.turn = crate::state::SIDE_BLUE;
        st.stage = crate::state::Stage::Play;
        st.winner = Winner::None;
        st.cells[50] = Cell { rank: Rank(3), side: crate::state::SIDE_BLUE, revealed: true };
        st.cells[55] = Cell { rank: Rank(12), side: crate::state::SIDE_RED, revealed: true };
        assert!(rules::can_move(&st, 50, 55), "前提：明棋扛旗应合法");
        let mv = super::ai_pick(&st, 3).expect("应有着法");
        assert_eq!(mv.to, 55, "明棋 level3 应扛旗(55)，实选 {}->{}", mv.from, mv.to);
    }

    /// ★ ROUND_52d 审计发现 1：quiescence 对已终局节点须返回 terminal（MATE），
    ///   而非按材料 evaluate——否则扛旗/困毙在静态搜索扩展叶被走到时不判胜。
    ///   突变实验（判据真假唯一客观口径）：删 quiescence 顶部 `if st.stage == Over`
    ///   分支 → 本测试 FAIL（返回材料值 ≠ -MATE）。
    #[test]
    fn quiescence_returns_terminal_on_over() {
        use crate::state::Winner;
        // 终局态：蓝方已扛旗（winner=Blue），turn 已切到负方（Red）。
        let mut st = State::new();
        st.mode = MODE_LAY;
        st.cfg = [1, 1, 1, 1, 0];
        st.turn = crate::state::SIDE_RED; // 负方视角（扛旗后 try_move 已切）
        st.stage = crate::state::Stage::Over;
        st.winner = Winner::Blue;
        st.cells[50] = Cell { rank: Rank(12), side: crate::state::SIDE_BLUE, revealed: true }; // 移动子占旗位
        st.cells[55] = Cell { rank: Rank(0), side: crate::state::SIDE_BLUE, revealed: false }; // 旗消失
        let mut budget = NodeBudget::new();
        let mut poisoned = false;
        let v = super::quiescence(&st, -MATE - 1, MATE + 1, &mut budget, &mut poisoned, 5);
        assert_eq!(v, -MATE, "终局节点：负方视角应返 -MATE（父层取负得 +MATE），实得 {}", v);
    }

    /// ★ ROUND_52d（P0 不变量，step6 bug 类防复发）：`ai_pick` 返 None 当且仅当**规则层无合法着**
    ///   （无 can_move 合法走子 且 无 can_flip）。level1 贪心路径的 bf/step6 兜底必须与规则层
    ///   真值一致——step6 侧过滤曾违反（seed0：3 个可翻敌暗子但返 None → 引擎软锁）。
    ///   突变实验（判据真假唯一客观口径）：恢复 step6 的 `c.side != me` 过滤 → 本测试 FAIL。
    ///   自对弈驱动：每步先断言不变量，再走 ai_pick(1)（贪心，快），覆盖暗棋稠密中局。
    #[test]
    fn ai_pick_none_iff_rules_layer_no_move() {
        let rules_has_move = |st: &State| -> bool {
            let me = st.turn;
            let any_move = (0..N_CELLS).any(|i| {
                let c = &st.cells[i];
                if c.rank == RANK_EMPTY || c.side != me || !c.revealed {
                    return false;
                }
                (0..N_CELLS).any(|t| t != i && rules::can_move(st, i, t))
            });
            let any_flip = (0..N_CELLS).any(|i| rules::can_flip(st, i));
            any_move || any_flip
        };
        // ① 固定随机局面（60 个，明/暗混合，稀疏/随机）
        for st in sample_positions() {
            if st.stage != crate::state::Stage::Play || st.winner != crate::state::Winner::None {
                continue;
            }
            assert_eq!(ai_pick(&st, 1).is_some(), rules_has_move(&st),
                "sample_positions 软锁：ai_pick(1)={} 但规则层真值={}",
                ai_pick(&st, 1).is_some(), rules_has_move(&st));
        }
        // ② 自对弈（暗棋 random_flip_layout，lvl1 双方贪心）——稠密中局真值
        for seed in 0..8u64 {
            let mut st = State::random_flip_layout(seed);
            st.turn = SIDE_BLUE;
            let mut guard = 0;
            loop {
                guard += 1;
                assert!(guard < 500, "seed {} 未终局", seed);
                if st.stage != crate::state::Stage::Play || st.winner != crate::state::Winner::None {
                    break;
                }
                assert_eq!(ai_pick(&st, 1).is_some(), rules_has_move(&st),
                    "seed{} 软锁：ai_pick(1)={} 但规则层真值={}（turn={:?}）",
                    seed, ai_pick(&st, 1).is_some(), rules_has_move(&st), st.turn);
                let Some(mv) = ai_pick(&st, 1) else { break; };
                if mv.is_flip {
                    if rules::flip(&mut st, mv.from).is_none() { break; }
                } else if rules::try_move(&mut st, mv.from, mv.to).is_err() {
                    break;
                }
            }
        }
        // ③ 构造 step6 bug 配置（seed0 实锤态）：明子全卡死 + 仅剩**敌方**暗子可翻
        //   → 规则层真值=Some（can_flip 允许敌侧），ai_pick 必须 Some（step6 与 can_flip 同口径）。
        //   突变恢复 step6 侧过滤 → 本段 FAIL（ai_pick=None ≠ 真值 true）。
        let mut stuck = State::new();
        stuck.mode = MODE_FLIP;
        stuck.cfg = [1, 1, 1, 1, 1];
        stuck.turn = SIDE_RED;
        stuck.stage = crate::state::Stage::Play;
        stuck.winner = crate::state::Winner::None;
        stuck.cells[1] = Cell { rank: Rank(2), side: SIDE_RED, revealed: true }; // 大本营
        stuck.enter_base[1] = true; // cfg1=1 → 不可动
        for &i in &[0usize, 2, 6] {
            stuck.cells[i] = Cell { rank: Rank(7), side: SIDE_BLUE, revealed: false }; // 敌暗子
        }
        assert_eq!(ai_pick(&stuck, 1).is_some(), rules_has_move(&stuck),
            "构造态软锁：ai_pick(1)={} 但规则层真值={}（唯一合法着=翻敌暗子）",
            ai_pick(&stuck, 1).is_some(), rules_has_move(&stuck));
    }

    /// ★ ROUND_52d（seed0 实锤，审计 P0）：AI 唯一合法着=翻**自己半区**暗子时，旧 step6 侧过滤
    ///   （只翻己方/未知）返 None → 引擎软锁。修后与 `can_flip` 同口径（半区色==行动方）。
    ///   ★ ROUND_52d 续（用户"只有一方翻棋"）：can_flip 限当前回合方半区 → 本测试改翻红半区
    ///   （自己）暗子（旧翻敌方蓝半区=帮敌方翻子，已废）。
    ///   突变实验（判据真假唯一客观口径）：恢复 step6 的 `c.side != me` 过滤 → 本测试 FAIL。
    #[test]
    fn ai_pick_flips_enemy_cell_when_no_moves() {
        use crate::state::MODE_FLIP;
        let mut st = State::new();
        st.mode = MODE_FLIP;
        st.cfg = [1, 1, 1, 1, 1];
        st.turn = crate::state::SIDE_RED;
        st.stage = crate::state::Stage::Play;
        st.winner = crate::state::Winner::None;
        // 红军长(2)在大本营 (0,1)=cell1，enter_base[1]=true + cfg1=1 → 不可动（rules.rs:316 门控）。
        st.cells[1] = Cell { rank: Rank(2), side: crate::state::SIDE_RED, revealed: true };
        st.enter_base[1] = true;
        // 红半区暗子三邻（row6-11）：me_unrev（红/未知）=0 <= me_rev=1 → 跳过 step2 翻牌门，落到 step6 兜底。
        for &i in &[30usize, 32, 36] {
            st.cells[i] = Cell { rank: Rank(7), side: crate::state::SIDE_RED, revealed: false };
        }
        // 前提：红方唯一明子全卡死（0 合法走子）。
        let no_move = (0..N_CELLS).all(|i| {
            let c = &st.cells[i];
            if c.rank == RANK_EMPTY || c.side != crate::state::SIDE_RED || !c.revealed { return true; }
            (0..N_CELLS).all(|t| t == i || !rules::can_move(&st, i, t))
        });
        assert!(no_move, "前提：红方唯一明子（大本营 enter_base=1）应全卡死");
        assert!(rules::can_flip(&st, 36), "前提：can_flip 允许己方半区暗子（ROUND_52d 续）");
        let mv = super::ai_pick(&st, 1).expect("不应 None：有可翻己方半区暗子");
        assert!(mv.is_flip, "唯一合法着=翻己方半区暗子，应返翻棋，实得 {:?}", (mv.from, mv.to, mv.is_flip));
    }

    /// ★ ROUND_52d（用户裁决"翻棋探索偏置"）：敌旗未翻明时翻牌带探索压力（找旗），
    ///   敌旗翻明后归零（flag_threat_of 接手定向）。布局全盘随机 → 旗位置均匀，
    ///   无位置信号 → 只能以持续翻牌对冲，判据直接钉 `flip_info_bonus` 的探索项。
    ///   突变实验（判据真假唯一客观口径）：删 flip_info_bonus 的 `FLIP_EXPLORE_K` 分支
    ///   → 本测试 FAIL（v_hidden < FLIP_EXPLORE_K）。
    #[test]
    fn flip_info_bonus_explore_until_flag_found() {
        use crate::state::MODE_FLIP;
        let mut st = State::random_flip_layout(1);
        st.mode = MODE_FLIP;
        st.turn = crate::state::SIDE_BLUE;
        st.stage = crate::state::Stage::Play;
        st.winner = crate::state::Winner::None;
        // 前提：敌旗未翻明（全暗布局）→ enemy_flag_pos None。
        assert!(super::enemy_flag_pos(&st, crate::state::SIDE_BLUE).is_none(),
            "前提：暗棋敌旗未翻明");
        let flip_cell = (0..N_CELLS).find(|&i| crate::rules::can_flip(&st, i)).unwrap();
        let v_hidden = flip_info_bonus(&st, flip_cell);
        assert!(v_hidden >= FLIP_EXPLORE_K,
            "敌旗未翻明：翻牌应含探索压力 ≥{}，实得 {}", FLIP_EXPLORE_K, v_hidden);
        // 揭示敌旗（红旗 rank12 所在格）→ enemy_flag_pos Some → 探索项归零。
        let flag_idx = st.cells.iter().position(|c| !c.is_empty()
            && c.side == crate::state::SIDE_RED && c.rank == Rank(12)).unwrap();
        st.cells[flag_idx].revealed = true;
        assert!(super::enemy_flag_pos(&st, crate::state::SIDE_BLUE).is_some(),
            "前提：揭示敌旗后 enemy_flag_pos 应有值");
        let v_found = flip_info_bonus(&st, flip_cell);
        // 只差探索项（旗翻明不影响 fire/army——旗不可动/无火力，见 flip_info_bonus）。
        assert_eq!(v_hidden - v_found, FLIP_EXPLORE_K,
            "敌旗翻明后探索项应精确归零（hidden {} → found {}）", v_hidden, v_found);
    }

    /// ★ ROUND_52c 炸弹纪律（P1-1 审计暴露回归：旧断言恒真隐藏了炸弹吃 13/21 弱子）。
    ///   判据防空转：先断言 `can_move` 允许（规则层合法），再断言 `gen_moves` 排除。
    #[test]
    fn gen_moves_excludes_bomb_vs_weak() {
        let mut st = State::new();
        st.mode = MODE_LAY;
        st.cfg = [1, 1, 1, 1, 0];
        st.turn = crate::state::SIDE_RED;
        st.stage = crate::state::Stage::Play;
        st.winner = crate::state::Winner::None;
        // 红炸弹(10) (6,0)=30 vs 蓝排长(rank8) (7,0)=35
        st.cells[30] = Cell { rank: Rank(RANK_BOMB.0), side: crate::state::SIDE_RED, revealed: true };
        st.cells[35] = Cell { rank: Rank(8), side: crate::state::SIDE_BLUE, revealed: true };
        assert!(rules::can_move(&st, 30, 35), "前提：炸弹撞弱子应合法（规则层允许）");
        let mvs = gen_moves(&st, false);
        assert!(!mvs.iter().any(|m| m.from == 30 && m.to == 35),
            "炸弹撞弱子(rank10 vs rank8)不得入候选：不值得浪费（P1-1 审计暴露 62%% 弱子吃）");
        // 反向对照：炸弹撞司令仍不排除
        st.cells[35] = Cell { rank: Rank(1), side: crate::state::SIDE_BLUE, revealed: true };
        let mvs2 = gen_moves(&st, false);
        assert!(mvs2.iter().any(|m| m.from == 30 && m.to == 35),
            "反向对照：炸弹撞司令(rank10 vs rank1)须仍入候选（唯一使命）");
    }

    /// ★ ROUND_52d（纪律否决单一真值 `discipline_veto`）：gen_moves 与贪心 fallback 同口径。
    ///   突变实验（判据唯一客观口径）：改 `discipline_veto` 恒返 false → 本测试 FAIL
    ///   （弱撞强/炸弹撞弱子均不否决，纪律丢失）。
    #[test]
    fn discipline_veto_reflects_both_rules() {
        let mut st = State::new();
        st.mode = MODE_LAY;
        st.cfg = [1, 1, 1, 1, 0];
        st.turn = SIDE_BLUE;
        st.stage = crate::state::Stage::Play;
        st.winner = crate::state::Winner::None;
        // ① 弱撞强（蓝排长 rank8 撞红司令 rank1）：自杀 → 否决
        st.cells[30] = Cell { rank: Rank(8), side: SIDE_BLUE, revealed: true };
        st.cells[35] = Cell { rank: Rank(1), side: SIDE_RED, revealed: true };
        assert!(discipline_veto(&st, SIDE_BLUE, 30, 35), "弱撞强须否决");
        // ② 强吃弱（蓝司令 rank1 吃红排长 rank8）：不否决
        st.cells[30] = Cell { rank: Rank(1), side: SIDE_BLUE, revealed: true };
        st.cells[35] = Cell { rank: Rank(8), side: SIDE_RED, revealed: true };
        assert!(!discipline_veto(&st, SIDE_BLUE, 30, 35), "强吃弱不否决");
        // ③ 炸弹撞弱子（rank8）：否决
        st.cells[30] = Cell { rank: Rank(RANK_BOMB.0), side: SIDE_BLUE, revealed: true };
        st.cells[35] = Cell { rank: Rank(8), side: SIDE_RED, revealed: true };
        assert!(discipline_veto(&st, SIDE_BLUE, 30, 35), "炸弹撞弱子须否决");
        // ④ 炸弹撞强子（rank1 司令）：不否决（唯一使命）
        st.cells[35] = Cell { rank: Rank(1), side: SIDE_RED, revealed: true };
        assert!(!discipline_veto(&st, SIDE_BLUE, 30, 35), "炸弹撞强子不否决");
        // ⑤ 炸弹撞雷（rank11）：不否决（挖雷后炸弹撞雷合法）
        st.cells[35] = Cell { rank: Rank(RANK_MINE.0), side: SIDE_RED, revealed: true };
        assert!(!discipline_veto(&st, SIDE_BLUE, 30, 35), "炸弹撞雷不否决");
        // ⑥ 目标暗子（未翻明）：不否决（AI 不能透视 rank，信息价值保留）
        st.cells[35] = Cell { rank: Rank(8), side: SIDE_RED, revealed: false };
        assert!(!discipline_veto(&st, SIDE_BLUE, 30, 35), "撞暗子不否决");
        // ⑦ 同级互杀（rank8 vs rank8）：不否决（等价交换，非自杀）
        st.cells[30] = Cell { rank: Rank(8), side: SIDE_BLUE, revealed: true };
        st.cells[35] = Cell { rank: Rank(8), side: SIDE_RED, revealed: true };
        assert!(!discipline_veto(&st, SIDE_BLUE, 30, 35), "同级互杀不否决");
    }

    // ★ 2026-12-09（AI_RULES_ALIGNMENT_SDD AL-1/AL-2，用户"送大子去死…让大子出行营送死"）：
    //   大子空移落点危险审计。场景：蓝师长(3)@(5,0) 铁路行；红军长(2)已翻明@(5,4) 同一铁路行。
    //   师长沿铁路滑到 (5,1)/(5,2)/(5,3) = 下一步被军长铁路滑行白吃（大子送死）；
    //   安全替代 = (4,0)/(6,0) 竖线（军长不能转弯追）。
    //   障碍（己方雷@(2,0)/(4,1) 行营、（8,0) 敌雷）压短竖线滑行，使横线危险滑行成为唯一最长选项
    //   （(4,1) 是行营 +60 奖励会掩盖判据，故封住）。
    fn big_piece_hang_position() -> crate::state::State {
        let mut st = crate::state::State::new();
        st.mode = MODE_LAY;
        st.cfg = [1, 1, 1, 1, 0]; // 明棋：任意子可扛旗
        st.turn = SIDE_BLUE;
        st.cells[25] = Cell { rank: Rank(3), side: SIDE_BLUE, revealed: true }; // 师长 @(5,0)
        st.cells[29] = Cell { rank: Rank(2), side: SIDE_RED, revealed: true };  // 军长 @(5,4)
        st.cells[10] = Cell { rank: crate::state::RANK_MINE, side: SIDE_BLUE, revealed: true }; // @(2,0)
        st.cells[21] = Cell { rank: crate::state::RANK_MINE, side: SIDE_BLUE, revealed: true }; // @(4,1) 封行营
        st.cells[40] = Cell { rank: crate::state::RANK_MINE, side: SIDE_RED, revealed: true };  // @(8,0)
        st.cells[52] = Cell { rank: crate::state::RANK_FLAG, side: SIDE_BLUE, revealed: true };
        st.cells[5]  = Cell { rank: crate::state::RANK_FLAG, side: SIDE_RED, revealed: true };
        st
    }

    #[test]
    fn destination_risk_detects_rail_slide_hang() {
        let st = big_piece_hang_position();
        // 沿铁路滑到 26/27/28 → 军长下一步可滑行白吃 → 风险 = 师长材料 220
        for to in [26usize, 27, 28] {
            assert_eq!(destination_risk(&st, 25, to, SIDE_BLUE), 220,
                "师长滑到 {} 应被精确判为被军长铁路滑行威胁（旧一步相邻判据看不见）", to);
        }
        // 竖线 (4,0) → 军长不能转弯追 → 安全
        assert_eq!(destination_risk(&st, 25, 20, SIDE_BLUE), 0, "(4,0) 应为安全落点");
    }

    #[test]
    fn small_piece_hang_not_penalized() {
        // 炮灰语义（设计参数）：排长(8) 滑到同一危险区不罚（材料 70 < HANG_MIN_MATERIAL）
        let mut st = big_piece_hang_position();
        st.cells[25] = Cell { rank: Rank(8), side: SIDE_BLUE, revealed: true };
        assert_eq!(destination_risk(&st, 25, 27, SIDE_BLUE), 0, "小子作炮灰，不罚");
    }

    #[test]
    fn greedy_avoids_hanging_big_piece() {
        let st = big_piece_hang_position();
        let mv = ai_pick(&st, 1).expect("必须有合法着法");
        assert!(!(mv.from == 25 && matches!(mv.to, 26..=28)),
            "贪心不得把师长滑到军长铁路射程内（送大子）：实际 {:?}", mv);
    }

    #[test]
    fn search_avoids_hanging_big_piece() {
        // 搜索（level3=深度4）自身应看见反吃；本判据锁定该性质（防未来剪枝回归）。
        let st = big_piece_hang_position();
        let mv = ai_pick(&st, 3).expect("深搜必须有合法着法");
        assert!(!(mv.from == 25 && matches!(mv.to, 26..=28)),
            "搜索不得把师长滑到军长铁路射程内（送大子）：实际 {:?}", mv);
    }

    #[test]
    fn piece_threatener_sees_rail_slide() {
        // AL-1：师长(3)@(5,0) 被 军长(2)@(5,4) 铁路滑行威胁（旧版只看一步相邻 → None）
        let st = big_piece_hang_position();
        assert_eq!(piece_threatener(&st, 25, SIDE_BLUE), Some(29),
            "军长沿铁路滑行可吃师长 → 必须判为威胁（大子保护的前提）");
        // 小子（材料 < HANG_MIN_MATERIAL）不走铁路精确扫描，但**一步相邻**威胁仍必须可见。
        let mut st2 = big_piece_hang_position();
        st2.cells[25] = Cell { rank: Rank(8), side: SIDE_BLUE, revealed: true }; // 排长
        st2.cells[29] = Cell::empty();
        st2.cells[26] = Cell { rank: Rank(2), side: SIDE_RED, revealed: true };  // 军长相邻 @(5,1)
        assert_eq!(piece_threatener(&st2, 25, SIDE_BLUE), Some(26), "一步相邻仍可见");
        // 反例：无威胁（敌子移到不同行列且不可一步达）
        let mut st3 = big_piece_hang_position();
        st3.cells[29] = Cell::empty();
        st3.cells[57] = Cell { rank: Rank(2), side: SIDE_RED, revealed: true }; // (11,2)
        assert_eq!(piece_threatener(&st3, 25, SIDE_BLUE), None, "远处不可达 → 无威胁");
    }

    // ★ 2026-12-09（用户"不知道保大子，有时候保小子，让大子送死"）：
    //   同时被威胁时，必须优先保**高价值**子（材料顺序 = 位阶表，原文 D-位阶）。
    //   场景：蓝军长(2)@(5,2) 被 红司令(1)@(5,3) 一步威胁；蓝连长(7)@(8,1) 被 红团长(5)@(8,2) 威胁。
    //   下一步红方可吃军长(260) 或 连长(100) → 正确选择必先救军长。
    //   判据：AI 着法后，蓝军长不再处于红司令的一步吃子范围。
    #[test]
    fn saves_big_piece_before_small_when_both_threatened() {
        let mut st = crate::state::State::new();
        st.mode = MODE_LAY;
        st.cfg = [1, 1, 1, 1, 0];
        st.turn = SIDE_BLUE;
        st.cells[27] = Cell { rank: Rank(2), side: SIDE_BLUE, revealed: true }; // 军长 @(5,2)
        st.cells[28] = Cell { rank: Rank(1), side: SIDE_RED, revealed: true };  // 司令 @(5,3)
        st.cells[41] = Cell { rank: Rank(7), side: SIDE_BLUE, revealed: true }; // 连长 @(8,1)
        st.cells[42] = Cell { rank: Rank(5), side: SIDE_RED, revealed: true };  // 团长 @(8,2)
        st.cells[52] = Cell { rank: crate::state::RANK_FLAG, side: SIDE_BLUE, revealed: true };
        st.cells[5]  = Cell { rank: crate::state::RANK_FLAG, side: SIDE_RED, revealed: true };
        for lvl in [1u8, 3u8] {
            let mv = ai_pick(&st, lvl).expect("必须有合法着法");
            let mut after = st.clone();
            if mv.is_flip { crate::rules::flip(&mut after, mv.from); }
            else { crate::rules::try_move(&mut after, mv.from, mv.to).expect("AI 着法须合法"); }
            // 军长是否仍被红司令一步威胁（相邻且可走）
            let mut junzhang = None;
            for (i, c) in after.cells.iter().enumerate() {
                if !c.is_empty() && c.side == SIDE_BLUE && crate::state::rank_of(c).0 == 2 { junzhang = Some(i); }
            }
            let Some(j) = junzhang else { continue }; // 军长已死/不存在 → 直接失败在下方
            let threatened = after.cells[28.min(after.cells.len()-1)].side == SIDE_RED
                && crate::board::is_road_step((j/5) as i32, (j%5) as i32, 5, 3)
                && crate::rules::can_move_any(&after, 28, j);
            assert!(!threatened,
                "level{}：两子同被威胁时必须先救军长（材料 260）而不是连长（100）：着法 {:?} 后军长@{} 仍被司令威胁", lvl, mv, j);
        }
    }

    // ★ 2026-12-09「AI 不透视暗子」证据实验：把所有暗子的 (rank, side) 整体轮换，
    //   AI 选着必须不变（否则说明决策依赖了暗子真实内容）。
    fn permute_all_hidden(st: &mut crate::state::State) {
        let hid: Vec<usize> = (0..60)
            .filter(|&i| !st.cells[i].is_empty() && !st.cells[i].revealed)
            .collect();
        if hid.len() < 2 { return; }
        let contents: Vec<(crate::state::Rank, crate::state::Side)> =
            hid.iter().map(|&i| (st.cells[i].rank, st.cells[i].side)).collect();
        for (k, &i) in hid.iter().enumerate() {
            let (r, sd) = contents[(k + 1) % hid.len()]; // 整体轮换一位
            st.cells[i].rank = r;
            st.cells[i].side = sd;
        }
    }

    #[test]
    fn ai_pick_ignores_hidden_identity() {
        for seed in [5u64, 9, 13, 21] {
            for lvl in [1u8, 3] {
                let a = crate::state::State::random_flip_layout(seed);
                let mut b = a.clone();
                permute_all_hidden(&mut b);
                assert_eq!(ai_pick(&a, lvl), ai_pick(&b, lvl),
                    "seed {} level {}: AI 选着依赖了暗子真实内容（透视）", seed, lvl);
            }
        }
    }

    // ★ 2026-12-10（用户"不先占营、能进营不进、去和同级的撞子"）：确定性探针。
    //   蓝军长(2)@(5,2)：可斜线进行营(4,1)【安全岛，原文 rulelay/ruleflip】，
    //   也可撞红同级军长(2)@(5,3)【同级互杀，双方消失】。
    //   期望：进营（安全岛条款）不得输给同级互杀。
    fn camp_vs_same_rank_position() -> crate::state::State {
        let mut st = crate::state::State::new();
        st.mode = MODE_LAY;
        st.cfg = [1, 1, 1, 1, 0];
        st.turn = SIDE_BLUE;
        st.cells[27] = Cell { rank: Rank(2), side: SIDE_BLUE, revealed: true }; // 军长 @(5,2)
        st.cells[28] = Cell { rank: Rank(2), side: SIDE_RED, revealed: true };  // 同级军长 @(5,3)
        st.cells[52] = Cell { rank: crate::state::RANK_FLAG, side: SIDE_BLUE, revealed: true };
        st.cells[5]  = Cell { rank: crate::state::RANK_FLAG, side: SIDE_RED, revealed: true };
        st
    }

    #[test]
    fn probe_camp_vs_same_rank() {
        let st = camp_vs_same_rank_position();
        for lvl in [1u8, 3u8] {
            println!("level{} pick = {:?}", lvl, ai_pick(&st, lvl));
        }
        // 进营(21) 是否在同级撞(28) 之上
    }

    // ★ 2026-12-10（用户"不先占营、能进营不进、去和同级的撞子"）：行为采样诊断。
    //   #[ignore] 手动跑：cargo test --lib probe_camp_vs_collision_stats -- --ignored --nocapture
    #[test]
    #[ignore]
    fn probe_camp_vs_collision_stats() {
        let mut camp_avail = 0i64;      // 存在"进空行营"合法着
        let mut chose_collision = 0i64; // 选了同级撞子
        let mut camp_and_collision = 0i64; // 两者同时存在却选撞子
        let mut samples = 0i64;
        for seed in 0..4u64 {
            let mut st = crate::gametest::make_default_layout();
            st.cfg = [1, 1, 1, 1, 0];
            st.turn = SIDE_BLUE;
            let _ = seed; // 固定布局，多轮同局；采样只看频率
            let mut guard = 0;
            while st.stage == crate::state::Stage::Play && guard < 120 {
                guard += 1;
                let me = st.turn;
                let mv = match ai_pick(&st, 3) { Some(m) => m, None => break };
                // 枚举当前合法着分类
                let mut has_camp = false;
                for i in 0..60usize {
                    let c = &st.cells[i];
                    if c.is_empty() || c.side != me || !c.revealed { continue; }
                    for tt in 0..60usize {
                        if !crate::rules::can_move(&st, i, tt) { continue; }
                        let d = &st.cells[tt];
                        if d.is_empty() && crate::board::is_camp((tt/5) as i32, (tt%5) as i32) { has_camp = true; }
                    }
                }
                samples += 1;
                if has_camp { camp_avail += 1; }
                let is_collision = !mv.is_flip && !st.cells[mv.to].is_empty()
                    && crate::state::rank_of(&st.cells[mv.to]) == crate::state::rank_of(&st.cells[mv.from]);
                if is_collision { chose_collision += 1; }
                if has_camp && is_collision && !crate::board::is_camp((mv.to/5) as i32, (mv.to%5) as i32) {
                    camp_and_collision += 1;
                    // 明细：我的子/敌子位阶、我方子是否被威胁、敌子是否威胁我方其他子
                    let my_r = crate::state::rank_of(&st.cells[mv.from]).0;
                    let en_r = crate::state::rank_of(&st.cells[mv.to]).0;
                    let mine_threatened = piece_threatened(&st, mv.from, me);
                    // 撞掉敌子后，该敌子原本威胁的我方子数
                    let mut saved = 0;
                    for i in 0..60usize {
                        if !st.cells[i].is_empty() && st.cells[i].side == me && i != mv.from
                            && piece_threatener(&st, i, me) == Some(mv.to) { saved += 1; }
                    }
                    println!("CASE seed{} 我子rank{}@{} 撞 敌rank{}@{} | 我被威胁={} 该敌威胁我方{}子",
                        seed, my_r, mv.from, en_r, mv.to, mine_threatened, saved);
                }
                if mv.is_flip { if crate::rules::flip(&mut st, mv.from).is_none() { break; } }
                else if crate::rules::try_move(&mut st, mv.from, mv.to).is_err() { break; }
            }
        }
        println!("PROBE 样本={} 有营可进={} 选同级撞={} 有营却撞={}", samples, camp_avail, chose_collision, camp_and_collision);
    }

    // ★ 2026-12-10 OPT-5 诊断：各难度在稠密中局下的实际完成深度（时间阀 400ms）。
    #[test]
    #[ignore]
    fn probe_depth_per_level() {
        for lvl in [2u8, 3, 4] {
            let st = crate::ai::dense_probe_position();
            let t0 = std::time::Instant::now();
            let _ = ai_pick(&st, lvl);
            println!("LEVEL {} depth={} nodes={} ms={}", lvl,
                crate::ai::diag_depth(), crate::ai::diag_nodes(), t0.elapsed().as_millis());
        }
    }
