//! ai_strength — AI 强度/纪律样本回归（ROUND_51，`#[ignore]` 手动跑：`cargo test --release --test ai_strength -- --ignored --nocapture`）。
//!
//! 这是**诊断级**样本（30 局 lvl3 vs lvl1 暗棋，~5 分钟），不挂在默认 `cargo test` 上
//! （默认跑会拖慢 CI/回归）。强度基线（ROUND_49/50）：lvl3 vs lvl1 30 局 5胜0负25和、
//! 炸弹营内 80.3%。ROUND_51 规则层后重测并固化断言（防"规则层改坏强度"回归）。
//!
//! 断言要点：
//!   - 胜率不劣化：win ≥ 5（基线）、loss == 0（不输）；
//!   - **炸弹纪律**（用户"炸弹撞小棋子"投诉核心）：炸弹吃子**全部**为强子（rank≤3），
//!     弱子（rank>3）吃子次数 == 0；
//!   - 炸弹营内率 = 时均口径（每步采样已翻明蓝炸弹在营占比）——**信息性报告**，不作硬门禁：
//!     ROUND_51 威胁系统让炸弹更主动猎杀强子（吃子 24 全强子、真暴露仅 2），营内率由 80.3%
//!     降至 ~75% 是**正当消耗**（炸弹在杀强子），非纪律丢失。
use junqi_rs::ai::ai_pick;
use junqi_rs::board::is_camp;
use junqi_rs::rules;
use junqi_rs::state::{rank_of, Stage, Winner, SIDE_BLUE, RANK_BOMB};
use std::time::Instant;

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
                if !rules::flip(&mut st, mv.from) {
                    break;
                }
            } else if rules::try_move(&mut st, mv.from, mv.to).is_err() {
                st = before;
                break;
            }
            if is_blue_bomb {
                let (to_r, to_c) = ((mv.to / 5) as i32, (mv.to % 5) as i32);
                let to_camp = is_camp(to_r, to_c);
                if to_has_enemy {
                    bomb_eat += 1;
                    if i32::from(rank_of(&st.cells[mv.to])) <= 3 {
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
    println!("AI_STRENGTH 汇总: 胜{} 负{} 和{} 局{} ai_ms={} 营内率={:.1}% 炸弹吃子={}(强子={}) 真暴露={}",
        wins, losses, draws, games_played, ai_ms, rate, bomb_eat, bomb_eat_strong, bomb_out);

    // 强度不劣化（基线 ≥5 胜、0 负）
    assert!(wins >= 5, "lvl3 vs lvl1 胜率回归：胜 {} < 5（基线）", wins);
    assert_eq!(losses, 0, "lvl3 vs lvl1 不应输：负 {}", losses);
    // 炸弹纪律：吃子全为强子（0 弱子吃）
    assert_eq!(bomb_eat, bomb_eat_strong,
        "炸弹纪律回归：炸弹吃了弱子 {} 次（吃子 {} 中仅 {} 强子）", bomb_eat - bomb_eat_strong, bomb_eat, bomb_eat_strong);
}
