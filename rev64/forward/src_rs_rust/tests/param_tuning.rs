//! param_tuning — A/B 自对弈参数调优框架（PARAM_TUNING_SDD 步骤 3，`#[ignore]`）。
//!
//! 用法（由 scripts/tune.py 调用，也可手动）：
//! ```bash
//! JQ_AI_PARAMS="dig_k=10,hunt_k=8" JQ_TUNE_PAIRS=4 \
//!   cargo test --release --test param_tuning -- --ignored --nocapture
//! ```
//! 环境变量：
//!   - `JQ_AI_PARAMS`    候选参数 `k=v,k=v`（空 = 基线）
//!   - `JQ_TUNE_BASELINE` 基线参数（默认 AiParams::BASELINE）
//!   - `JQ_TUNE_PAIRS`   对局对数（每对 = 同种子染色互换 2 局；默认 1）
//!   - `JQ_TUNE_SEED_BASE` 起始种子（默认 0）
//!   - `JQ_TUNE_LEVEL`   双方搜索难度（默认 2；调参须同难度隔离评估参数）
//!   - `JQ_TUNE_MAX_PLIES` 单局步数上限（默认 300）
//!
//! 输出：`PARAM_TUNING_JSON {...}` 单行 JSON（pair 分数 / 均值 / Bradley-Terry Elo 差
//! 及 bootstrap 95% 置信区间 / 纪律门禁）。
//!
//! 硬门禁（不满足即 FAIL，不允许"调参→快照→假绿"）：
//!   ① 规则底线 `ai_pick None ⟺ 规则层无合法着`；② 零可避免送死；③ 炸弹零弱子吃。
//!   ④ 战术题库（tests/tactical_bank.rs）由 tune.py 在同候选参数下单独跑，全过才接受。
mod common;

use common::{play_game, GameCfg, GameResult};
use junqi_rs::ai::AiParams;
use junqi_rs::state::{Side, SIDE_BLUE};

fn env_u64(name: &str, default: u64) -> u64 {
    std::env::var(name)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

/// Bradley-Terry（两人）→ Elo 差：p = 候选得分率（和=0.5）。
fn elo_from_score(p: f64) -> f64 {
    let p = p.clamp(1e-6, 1.0 - 1e-6);
    400.0 * (p / (1.0 - p)).log10()
}

/// Pair 分数的 bootstrap 95% 置信区间（确定性 LCG，可复现）。
fn bootstrap_ci(scores: &[f64], reps: usize, seed: u64) -> (f64, f64) {
    if scores.is_empty() {
        return (0.0, 0.0);
    }
    let mut state = seed ^ 0x9e37_79b9_7f4a_7c15;
    let mut elos = Vec::with_capacity(reps);
    for _ in 0..reps {
        let mut sum = 0.0;
        for _ in 0..scores.len() {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let idx = ((state >> 33) as usize) % scores.len();
            sum += scores[idx];
        }
        elos.push(elo_from_score(sum / scores.len() as f64));
    }
    elos.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let pick = |q: f64| -> f64 {
        let i = ((elos.len() - 1) as f64 * q).round() as usize;
        elos[i]
    };
    (pick(0.025), pick(0.975))
}

/// 候选视角的单局结果分类（信息性报告）。
fn classify(r: &GameResult, candidate_side: Side) -> &'static str {
    let s = common::side_score(r.winner, candidate_side);
    if s > 0.75 {
        "win"
    } else if s < 0.25 {
        "loss"
    } else {
        "draw"
    }
}

/// Elo/CI 公式的已知点（防"框架跑通但数字算错"）。
#[test]
fn elo_formula_known_points() {
    assert!((elo_from_score(0.5) - 0.0).abs() < 1e-9);
    assert!((elo_from_score(0.75) - 190.848_501_9).abs() < 0.01);
    assert!((elo_from_score(0.25) + 190.848_501_9).abs() < 0.01);
    let (lo, hi) = bootstrap_ci(&[0.75, 0.75], 200, 0);
    assert!((lo - hi).abs() < 1e-9, "常量样本 CI 应退化到点估计：{lo} {hi}");
    assert!((lo - 190.848_501_9).abs() < 0.01);
}

#[test]
#[ignore]
fn param_tuning_ab_framework_runs() {
    let candidate = AiParams::parse(&std::env::var("JQ_AI_PARAMS").unwrap_or_default())
        .expect("JQ_AI_PARAMS 必须形如 k=v,k=v");
    let baseline = AiParams::parse(&std::env::var("JQ_TUNE_BASELINE").unwrap_or_default())
        .expect("JQ_TUNE_BASELINE 必须形如 k=v,k=v");
    let pairs = env_u64("JQ_TUNE_PAIRS", 1).max(1);
    let seed_base = env_u64("JQ_TUNE_SEED_BASE", 0);
    let level = env_u64("JQ_TUNE_LEVEL", 2).clamp(1, 4) as u8;
    let max_plies = env_u64("JQ_TUNE_MAX_PLIES", 300) as u32;

    let mut pair_scores = Vec::new();
    let mut results = Vec::new();
    let (mut wins, mut draws, mut losses) = (0u32, 0u32, 0u32);
    let (mut rules_violations, mut suicide, mut bomb_weak) = (0u32, 0u32, 0u32);

    for pair in 0..pairs {
        let seed = seed_base + pair;
        let mut cfg = GameCfg::new(seed);
        cfg.level_blue = level;
        cfg.level_red = level;
        cfg.max_plies = max_plies;
        // ① 候选持蓝 vs 基线持红
        cfg.params_blue = candidate;
        cfg.params_red = baseline;
        let g1 = play_game(cfg);
        // ② 同种子同布局染色互换：候选持红 vs 基线持蓝
        cfg.params_blue = baseline;
        cfg.params_red = candidate;
        let g2 = play_game(cfg);
        for (g, side) in [(&g1, SIDE_BLUE), (&g2, Side::Red)] {
            match classify(g, side) {
                "win" => wins += 1,
                "loss" => losses += 1,
                _ => draws += 1,
            }
            rules_violations += g.rules_violations;
            suicide += g.avoidable_suicide;
            bomb_weak += g.bomb_weak_eats;
        }
        let s1 = common::side_score(g1.winner, SIDE_BLUE);
        let s2 = common::side_score(g2.winner, Side::Red);
        pair_scores.push((s1 + s2) / 2.0);
        results.push(format!(
            "{{\"seed\":{},\"blue_vs_red\":\"{:?}\",\"red_vs_blue\":\"{:?}\",\"pair_score\":{:.4}}}",
            seed, g1.winner, g2.winner, (s1 + s2) / 2.0
        ));
    }

    let mean = pair_scores.iter().sum::<f64>() / pair_scores.len() as f64;
    let elo = elo_from_score(mean);
    let (elo_lo, elo_hi) = bootstrap_ci(&pair_scores, 2000, seed_base);
    let gates_ok = rules_violations == 0 && suicide == 0 && bomb_weak == 0;
    let json = format!(
        "{{\"framework\":\"param_tuning\",\"level\":{},\"pairs\":{},\"games\":{},\
\"candidate\":{},\"baseline\":{},\"pair_scores\":[{}],\"mean\":{:.4},\
\"elo\":{:.1},\"elo_lo\":{:.1},\"elo_hi\":{:.1},\
\"wins\":{},\"draws\":{},\"losses\":{},\
\"gates\":{{\"rules_ok\":{},\"discipline_ok\":{},\"rules_violations\":{},\
\"avoidable_suicide\":{},\"bomb_weak_eats\":{}}},\"games_detail\":[{}]}}",
        level,
        pairs,
        pairs * 2,
        candidate.to_json(),
        baseline.to_json(),
        pair_scores
            .iter()
            .map(|v| format!("{:.4}", v))
            .collect::<Vec<_>>()
            .join(","),
        mean,
        elo,
        elo_lo,
        elo_hi,
        wins,
        draws,
        losses,
        rules_violations == 0,
        suicide == 0 && bomb_weak == 0,
        rules_violations,
        suicide,
        bomb_weak,
        results.join(",")
    );
    println!("PARAM_TUNING_JSON {}", json);

    // 判据 param_tuning_ab_framework_runs：至少跑通 1 对（2 局）并产出分数。
    assert_eq!(pair_scores.len() as u64, pairs, "每对必须产出分数");
    assert!(pairs * 2 >= 2, "至少 2 局（A/B 染色互换）");
    // 硬门禁（失败时 JSON 已先输出，tune.py 可读到失败原因）。
    assert_eq!(rules_violations, 0, "规则底线被候选参数破坏：{} 次", rules_violations);
    assert_eq!(suicide, 0, "可避免送死：{} 次（纪律门禁）", suicide);
    assert_eq!(bomb_weak, 0, "炸弹吃弱子：{} 次（纪律门禁）", bomb_weak);
    assert!(gates_ok, "门禁未通过");
}
