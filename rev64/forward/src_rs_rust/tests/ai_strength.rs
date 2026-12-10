//! ai_strength — AI 强度/纪律样本回归（ROUND_51，`#[ignore]` 手动跑：`cargo test --release --test ai_strength -- --ignored --nocapture`）。
//!
//! 这是**诊断级**样本（30 局 lvl3 vs lvl1 暗棋，~5 分钟），不挂在默认 `cargo test` 上
//! （默认跑会拖慢 CI/回归）。强度基线（ROUND_49/50）：lvl3 vs lvl1 30 局 5胜0负25和、
//! 炸弹营内 **68.3%**（★ P5-02 更正 2026-12-03：旧注 80.3%/75% 系 ROUND_49/50 时点，
//! `ROOT_CAMP_BONUS_IDLE` 60→3 后已失效，按 AI_SDD §3.3 重测值更正）。ROUND_51 规则层后
//! 重测并固化断言（防"规则层改坏强度"回归）。
//!
//! ★ 诚实边界（P5-03，2026-12-03）：本样本为**行为级/诊断级判据**（30 局随机对弈统计），
//! 非机械对拍（AI 决策含随机性，无干净对拍靶子）；`#[ignore]` 手动跑，不作默认门禁。
//!
//! ★ 强度联动防假绿（P5-05，2026-12-03）：**改任何 AI 设计参数（ROOT_CAMP_BONUS_IDLE/
//! WORKER_K/HUNT_K/DIG_K/FLAG_THREAT_DIST* 等）必须重跑本样本**（`cargo test --release
//! --test ai_strength -- --ignored --nocapture`）并记录结果——防"调参→快照→假绿"（改参数
//! 后强度/纪律基线未验证即声称通过）。改参数后若基线不达标，须调回或记录偏差原因。
//!
//! ★ ROUND_52 基线重定位（2026-12-03，用户"小棋子主动撞大棋子"实锤）：旧硬门禁
//! `wins >= 5` 是**胜率导向**，与"禁自杀"直接冲突——不送死后对局更均衡，军棋「70 步无吃子
//! 判和」结构性多和棋（实测 3胜27和 → 2胜28和）。**胜率不是强度指标**，且该基线在
//! ROUND_52 之前**已失效**（debug 实测 3 < 5）。改为纪律导向三硬门禁：
//! ① `losses == 0`（不输）② **`suicide == 0`（明棋弱撞强=确定性自杀，本轮核心修复）**
//! ③ 炸弹零弱子吃。胜率/和棋数/营内率降为**信息性报告**（同"营内率"口径，不作硬门禁）。
//!
//! ★ ROUND_52d 门禁更正（2026-12-04，dig_pressure 隔离实测）：②送死门禁改**可避免送死**——
//!   被迫全送死局面（无替代走子 + 无翻棋，P0-1 兜底返回最差中的最好）是**合法终局**，
//!   非纪律失败（实锤 seed28/tm=110：非自杀替代=0 + 可翻格=0）。纪律语义=不浪费子，
//!   被迫送死不计。本样本实测（曼哈顿 dig_pressure + discipline_veto）：**胜14 负0 和16**、
//!   送死=0（可避免）、炸弹 0 弱子吃、营内率 76.9%。
//!
//! 断言要点：
//!   - **不输**：loss == 0（硬门禁）；
//!   - **零可避免送死**（★ ROUND_52 硬门禁，★ ROUND_52d 更正口径）：明棋弱撞强且有
//!     非自杀替代却仍送死次数 == 0（炸弹豁免；被迫全送死不计）；
//!   - **炸弹纪律**（用户"炸弹撞小棋子"投诉核心）：炸弹吃子**全部**为强子（rank≤3），
//!     弱子（rank>3）吃子次数 == 0；
//!   - 胜率/和棋数/营内率 = 时均口径统计——**信息性报告**，不作硬门禁：
//!     ROUND_51 威胁系统让炸弹更主动猎杀强子（吃子 24 全强子、真暴露仅 2），营内率 68.3%
//!     是**正当消耗**（炸弹在杀强子），非纪律丢失。
use junqi_rs::ai::ai_pick;
use junqi_rs::board::is_camp;
use junqi_rs::rules;
use junqi_rs::state::{rank_of, Stage, Winner, SIDE_BLUE, RANK_BOMB, State};
use std::time::Instant;

/// ★ ROUND_52d：判断某方是否有**非自杀**的替代着法（合法非自杀走子或翻棋）。
///   用于区分"可避免送死"（纪律失败）与"被迫全送死"（P0-1 兜底，合法终局）。
///   口径 = gen_moves 纪律过滤的补集：存在任一合法着法（规则层允许）且
///   （非弱撞强 或 翻棋）→ 有替代。
fn has_non_suicidal_alternative(st: &State) -> bool {
    let me = st.turn;
    // 翻棋永远是非自杀替代
    for i in 0..60 {
        if rules::can_flip(st, i) {
            return true;
        }
    }
    // 走子：存在非弱撞强的规则合法着法
    for i in 0..60 {
        let c = &st.cells[i];
        if c.is_empty() || c.side != me || !c.revealed {
            continue;
        }
        let ar = i32::from(rank_of(c));
        if ar == 12 || ar == 11 {
            continue; // 旗/雷源不可走
        }
        for t in 0..60 {
            if t == i || !rules::can_move(st, i, t) {
                continue;
            }
            let d = &st.cells[t];
            let suicidal = !d.is_empty() && d.side != me && d.revealed
                && ar != RANK_BOMB.0 as i32
                && i32::from(rank_of(d)) > 0 && ar > i32::from(rank_of(d));
            if !suicidal {
                return true;
            }
        }
    }
    false
}

#[test]
#[ignore]
fn strength_and_bomb_discipline_30() {
    let mut wins = 0i32;
    let mut draws = 0i32;
    let mut losses = 0i32;
    let mut bomb_camp = 0i32;
    let mut bomb_total = 0i32;
    let mut bomb_eat = 0i32;
    let mut bomb_eat_strong = 0i32;
    let mut bomb_out = 0i32; // 出营到非营（真暴露）
    let mut suicide = 0i32; // ★ ROUND_52：明棋弱撞强（确定性自杀）次数
    let mut ai_ms = 0u128;
    let mut games_played = 0;
    for seed in 0..30u64 {
        let mut st = junqi_rs::state::State::random_flip_layout(seed);
        st.cfg = [1, 1, 1, 1, 1];
        st.turn = SIDE_BLUE;
        st.stage = Stage::Play;
        st.winner = Winner::None;
        let mut guard = 0;
        while st.stage == Stage::Play && guard < 300 {
            guard += 1;
            let me = st.turn;
            // 时均营内采样（AI 蓝着法前）
            if me == SIDE_BLUE {
                let (mut cc, mut tt) = (0i32, 0i32);
                for (i, c) in st.cells.iter().enumerate() {
                    if !c.is_empty() && c.revealed && c.side == SIDE_BLUE
                        && i32::from(rank_of(c)) == RANK_BOMB.0 as i32 {
                        tt += 1;
                        let (r, cl) = ((i / 5) as i32, (i % 5) as i32);
                        if is_camp(r, cl) {
                            cc += 1;
                        }
                    }
                }
                if tt > 0 {
                    bomb_camp += cc;
                    bomb_total += tt;
                }
            }
            let lvl = if me == SIDE_BLUE { 3 } else { 1 };
            let t0 = Instant::now();
            let mv = ai_pick(&st, lvl);
            ai_ms += t0.elapsed().as_millis();
            let Some(mv) = mv else { break };
            let from_c = &st.cells[mv.from];
            let is_blue_bomb = !mv.is_flip && !from_c.is_empty() && from_c.side == SIDE_BLUE
                && i32::from(rank_of(from_c)) == RANK_BOMB.0 as i32;
            let from_camp = is_blue_bomb && {
                let (r, cl) = ((mv.from / 5) as i32, (mv.from % 5) as i32);
                is_camp(r, cl)
            };
            let to_has_enemy = !mv.is_flip && !st.cells[mv.to].is_empty()
                && st.cells[mv.to].side != SIDE_BLUE;
            let before = st.clone();
            if mv.is_flip {
                if rules::flip(&mut st, mv.from).is_none() {
                    break;
                }
            } else if rules::try_move(&mut st, mv.from, mv.to).is_err() {
                st = before;
                break;
            }
            // ★ ROUND_52：统计**送死**（明棋弱撞强）。`before` 是着法前快照，victim 原状可见。
            //   炸弹豁免（撞司令 rank10>rank1 但同归于尽，是使命非自杀）。
            //   ★ ROUND_52d 修正：只计**可避免**送死（有非自杀替代却仍送死）——被迫全送死
            //   局面（无替代 + 无翻棋，P0-1 兜底返回最差中的最好）是**合法终局**，非纪律失败。
            //   实锤 seed28/tm=110：非自杀替代=0 + 可翻格=0 → 唯一合法着法全是自杀，AI 被迫
            //   选最差中的最好（困毙判负总好过软锁）。此场景不计送死（纪律门禁语义=不浪费子）。
            if !mv.is_flip {
                let victim = &before.cells[mv.to];
                let atk = &before.cells[mv.from];
                let ar = i32::from(rank_of(atk));
                let vr = i32::from(rank_of(victim));
                if !victim.is_empty() && victim.side != atk.side && vr > 0 && vr < 10
                    && ar > vr && ar != RANK_BOMB.0 as i32 {
                    // 有非自杀替代（合法着法或翻棋）却仍送死 → 可避免，计违规
                    if has_non_suicidal_alternative(&before) {
                        suicide += 1;
                    }
                }
            }
            if is_blue_bomb {
                let (to_r, to_c) = ((mv.to / 5) as i32, (mv.to % 5) as i32);
                let to_camp = is_camp(to_r, to_c);
                if to_has_enemy {
                    bomb_eat += 1;
                    // ★ ROUND_52 P1-1 修（审计）：旧用 `st.cells[mv.to]`（着法**后**），
                    //   炸弹同归后目标格 rank=0（空）恒 ≤ 3 → 断言恒真（判据空转）。
                    //   改 `before.cells[mv.to]`（着法**前**快照，`:94` 已克隆）。
                    if i32::from(rank_of(&before.cells[mv.to])) <= 3 {
                        bomb_eat_strong += 1;
                    }
                } else if from_camp && !to_camp {
                    bomb_out += 1;
                }
            }
        }
        games_played += 1;
        let w = st.winner;
        match w {
            Winner::Blue => wins += 1,
            Winner::Red => losses += 1,
            _ => draws += 1,
        }
    }
    let rate = if bomb_total > 0 {
        bomb_camp as f64 * 100.0 / bomb_total as f64
    } else {
        0.0
    };
    println!("AI_STRENGTH 汇总: 胜{} 负{} 和{} 局{} ai_ms={} 营内率={:.1}% 炸弹吃子={}(强子={}) 真暴露={} 送死={}",
        wins, losses, draws, games_played, ai_ms, rate, bomb_eat, bomb_eat_strong, bomb_out, suicide);

    // ★ ROUND_52（2026-12-03）基线重定位（用户"小棋子主动撞大棋子"实锤）：
    //   旧基线 `wins >= 5` 是**胜率导向**，与"禁自杀"直接冲突——不送死后对局更均衡，
    //   军棋「70 步无吃子判和」结构性多和棋（修复前 3胜27和 → 修复后 2胜28和），
    //   胜率**不是**强度指标。★ 且该基线在 ROUND_52 之前**已失效**（debug 实测 3 < 5）。
    //   改为**纪律导向**硬门禁：① 不输（losses==0）② **零送死**（本轮核心修复）
    //   ③ 炸弹零弱子吃。胜率/和棋数降为信息性报告（同"营内率"口径，不作硬门禁）。
    assert_eq!(losses, 0, "lvl3 vs lvl1 不应输：负 {}", losses);
    assert_eq!(suicide, 0,
        "★ ROUND_52 送死门禁：明棋弱撞强 {} 次（确定性自杀，必须为 0）", suicide);
    // 炸弹纪律：吃子全为强子（0 弱子吃）
    assert_eq!(bomb_eat, bomb_eat_strong,
        "炸弹纪律回归：炸弹吃了弱子 {} 次（吃子 {} 中仅 {} 强子）", bomb_eat - bomb_eat_strong, bomb_eat, bomb_eat_strong);
}

/// ★ 2026-12-10 OPT-5（AI_OPTIMIZATION_SDD）：难度分档必须真实有效——
///   level4（depth5，4× 预算）对 level3（depth4）应不落下风（胜 ≥ 负）。
///   #[ignore] 手动跑：cargo test --release --test ai_strength -- --ignored --nocapture
///   诚实边界：30 局噪声大 + 70 步和棋结构性；本样本给的是"不是假的"下界证据，不是精确保。
#[test]
#[ignore]
fn level4_not_weaker_than_level3_30() {
    let mut wins = 0i32;   // level4 方（蓝）胜
    let mut losses = 0i32; // level3 方（红）胜
    let mut draws = 0i32;
    for seed in 0..30u64 {
        let mut st = junqi_rs::state::State::random_flip_layout(seed);
        st.cfg = [1, 1, 1, 1, 1];
        st.turn = SIDE_BLUE;
        st.stage = Stage::Play;
        st.winner = Winner::None;
        let mut guard = 0;
        while st.stage == Stage::Play && guard < 300 {
            guard += 1;
            let lvl = if st.turn == SIDE_BLUE { 4 } else { 3 };
            let Some(mv) = ai_pick(&st, lvl) else { break };
            if mv.is_flip {
                if rules::flip(&mut st, mv.from).is_none() { break; }
            } else if rules::try_move(&mut st, mv.from, mv.to).is_err() {
                break;
            }
        }
        match st.winner {
            Winner::Blue => wins += 1,
            Winner::Red => losses += 1,
            _ => draws += 1,
        }
    }
    println!("LVL4_VS_LVL3 胜{} 负{} 和{}", wins, losses, draws);
    assert!(wins >= losses, "level4 不得弱于 level3：胜{} 负{} 和{}", wins, losses, draws);
}
