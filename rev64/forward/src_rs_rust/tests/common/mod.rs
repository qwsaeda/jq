//! tests/common — 可复用自对弈驱动（PARAM_TUNING_SDD 步骤 1）。
//!
//! 从 `ai_strength.rs` 抽出：开局（random_flip_layout）/ 推进（ai_pick + rules 应用）/
//! 终局（winner）/ 统计（规则不变量 + 纪律计数）。`param_tuning.rs` 用它跑 A/B 对弈；
//! `ai_strength.rs` 复用同一驱动与 `has_non_suicidal_alternative`（同一纪律口径）。
//!
//! 每个测试二进制各自编译一份；未被某文件使用的项用 `#![allow(dead_code)]` 抑制。
#![allow(dead_code)]

use junqi_rs::ai::{ai_pick, set_params, AiParams};
use junqi_rs::rules;
use junqi_rs::state::{rank_of, Side, Stage, State, Winner, RANK_BOMB, SIDE_BLUE};

/// 一局自对弈配置（蓝/红可各自不同难度与参数）。
#[derive(Clone, Copy, Debug)]
pub struct GameCfg {
    pub seed: u64,
    pub level_blue: u8,
    pub level_red: u8,
    pub params_blue: AiParams,
    pub params_red: AiParams,
    pub max_plies: u32,
}

impl GameCfg {
    pub fn new(seed: u64) -> Self {
        GameCfg {
            seed,
            level_blue: 2,
            level_red: 2,
            params_blue: AiParams::BASELINE,
            params_red: AiParams::BASELINE,
            max_plies: 300,
        }
    }
}

/// 一局结果 + 纪律/规则统计。
#[derive(Clone, Copy, Debug)]
pub struct GameResult {
    pub seed: u64,
    pub winner: Winner,
    pub plies: u32,
    /// ai_pick None ⟺ 规则层无合法着（违反次数；必须 0）
    pub rules_violations: u32,
    /// 可避免送死（明棋弱撞强且存在非自杀替代；炸弹豁免）
    pub avoidable_suicide: u32,
    /// 炸弹吃弱子（rank≥4 非雷非旗；纪律否决必须拦住）
    pub bomb_weak_eats: u32,
}

/// 规则层真值：当前方是否存在合法走子或翻棋（与 `ai/tests.rs` 同口径）。
pub fn rules_has_move(st: &State) -> bool {
    let me = st.turn;
    let any_move = (0..60).any(|i| {
        let c = &st.cells[i];
        if c.is_empty() || c.side != me || !c.revealed {
            return false;
        }
        (0..60).any(|t| t != i && rules::can_move(st, i, t))
    });
    let any_flip = (0..60).any(|i| rules::can_flip(st, i));
    any_move || any_flip
}

/// ★ ROUND_52d：是否存在**非自杀**的替代着法（合法非自杀走子或翻棋）。
///   区分"可避免送死"（纪律失败）与"被迫全送死"（P0-1 兜底，合法终局）。
pub fn has_non_suicidal_alternative(st: &State) -> bool {
    let me = st.turn;
    for i in 0..60 {
        if rules::can_flip(st, i) {
            return true;
        }
    }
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
                && i32::from(rank_of(d)) > 0
                && ar > i32::from(rank_of(d));
            if !suicidal {
                return true;
            }
        }
    }
    false
}

/// 从对局胜者计算某方得分：胜=1 / 和=0.5 / 负=0。
pub fn side_score(winner: Winner, side: Side) -> f64 {
    match winner {
        Winner::Draw | Winner::None => 0.5,
        Winner::Blue => {
            if side == SIDE_BLUE {
                1.0
            } else {
                0.0
            }
        }
        Winner::Red => {
            if side == SIDE_BLUE {
                0.0
            } else {
                1.0
            }
        }
    }
}

/// 跑一局：每步按行棋方注入参数，先验规则不变量，再走子并累计纪律统计。
pub fn play_game(cfg: GameCfg) -> GameResult {
    let mut st = State::random_flip_layout(cfg.seed);
    st.cfg = [1, 1, 1, 1, 1];
    st.turn = SIDE_BLUE;
    st.stage = Stage::Play;
    st.winner = Winner::None;
    let mut res = GameResult {
        seed: cfg.seed,
        winner: Winner::None,
        plies: 0,
        rules_violations: 0,
        avoidable_suicide: 0,
        bomb_weak_eats: 0,
    };
    while st.stage == Stage::Play && res.plies < cfg.max_plies {
        res.plies += 1;
        let me = st.turn;
        let (level, params) = if me == SIDE_BLUE {
            (cfg.level_blue, cfg.params_blue)
        } else {
            (cfg.level_red, cfg.params_red)
        };
        set_params(params);
        let rules_move = rules_has_move(&st);
        let mv = ai_pick(&st, level);
        // 规则底线：ai_pick None ⟺ 规则层无合法着（违反 = is_none 与 rules_move 同真同假）。
        if mv.is_none() == rules_move {
            res.rules_violations += 1;
            break;
        }
        let Some(mv) = mv else { break };
        if mv.is_flip {
            if !rules::can_flip(&st, mv.from) {
                res.rules_violations += 1;
                break;
            }
        } else if !rules::can_move(&st, mv.from, mv.to) {
            res.rules_violations += 1;
            break;
        }
        let before = st.clone();
        if !mv.is_flip {
            let victim = &before.cells[mv.to];
            let atk = &before.cells[mv.from];
            let ar = i32::from(rank_of(atk));
            let vr = i32::from(rank_of(victim));
            // 可避免送死：弱撞强（非炸弹）且存在非自杀替代。
            if !victim.is_empty() && victim.side != atk.side && vr > 0 && vr < 10
                && ar > vr && ar != RANK_BOMB.0 as i32
                && has_non_suicidal_alternative(&before)
            {
                res.avoidable_suicide += 1;
            }
            // 炸弹吃弱子（未翻目标不算：不透视）。
            if ar == RANK_BOMB.0 as i32
                && !victim.is_empty()
                && victim.side != atk.side
                && victim.revealed
                && vr > 3
                && vr != 11
                && vr != 12
            {
                res.bomb_weak_eats += 1;
            }
        }
        if mv.is_flip {
            if rules::flip(&mut st, mv.from).is_none() {
                break;
            }
        } else if rules::try_move(&mut st, mv.from, mv.to).is_err() {
            break;
        }
    }
    set_params(AiParams::BASELINE);
    res.winner = st.winner;
    res
}
