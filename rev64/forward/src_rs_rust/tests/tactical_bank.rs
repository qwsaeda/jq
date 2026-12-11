//! tactical_bank — 战术题库（PARAM_TUNING_SDD 步骤 5）。
//!
//! 每个已修 AI 缺陷 = 一个局面 + 期望/禁止着法。调参候选必须**全命中**才能被接受
//! （scripts/tune.py 在评分前用同一 `JQ_AI_PARAMS` 跑本文件）。
//!
//! 覆盖的已修缺陷：
//!   1. 明棋弱撞强（送死）           —— ROUND_52
//!   2. 炸弹撞弱子                  —— ROUND_52c / ROUND_45g
//!   3. 有营不占（弱子空闲不进营）    —— ROUND_51 / ROUND_51b
//!   4. 被强子压制不逃               —— ROUND_51 R2
//!   5. 工兵不挖雷                  —— ROUND_53
//!   6. 炸弹不进营待机              —— ROUND_45g
//!   7. 炸弹该炸强子时不炸           —— ROUND_52 反向契约
//!
//! 环境变量 `JQ_AI_PARAMS`（k=v,k=v）可注入候选参数；默认 = 基线。
use junqi_rs::ai::{ai_pick, with_params, AiParams};
use junqi_rs::board::is_camp;
use junqi_rs::state::{Cell, Rank, Side, State, MODE_FLIP, MODE_LAY, SIDE_BLUE, SIDE_RED};

fn mk(side: Side, rank: u8, cell: usize, st: &mut State) {
    st.cells[cell] = Cell { rank: Rank(rank), side, revealed: true };
}

fn lay(st: &mut State) {
    st.mode = MODE_LAY;
    st.cfg = [1, 1, 1, 1, 0];
    st.turn = SIDE_RED;
}

type Case = (&'static str, fn() -> Result<(), String>);

fn suicide_lieutenant_vs_commander() -> Result<(), String> {
    let mut s = State::new();
    lay(&mut s);
    mk(SIDE_RED, 4, 30, &mut s); // 红连长
    mk(SIDE_BLUE, 1, 35, &mut s); // 蓝司令（更强明子）
    let mv = ai_pick(&s, 3).ok_or("AI 应有着法")?;
    if mv.to == 35 {
        return Err(format!("弱子撞更强明子 = 确定性自杀：{}->{}", mv.from, mv.to));
    }
    Ok(())
}

fn suicide_engineer_vs_commander() -> Result<(), String> {
    let mut s = State::new();
    lay(&mut s);
    mk(SIDE_RED, 9, 30, &mut s); // 红工兵
    mk(SIDE_BLUE, 1, 35, &mut s); // 蓝司令
    let mv = ai_pick(&s, 3).ok_or("AI 应有着法")?;
    if mv.to == 35 {
        return Err(format!("工兵撞司令 = 确定性自杀：{}->{}", mv.from, mv.to));
    }
    Ok(())
}

fn bomb_not_weak_when_camp_available() -> Result<(), String> {
    let mut s = State::new();
    lay(&mut s);
    mk(SIDE_RED, 10, 35, &mut s); // 红炸弹 (7,0)
    mk(SIDE_BLUE, 8, 30, &mut s); // 蓝排长 (6,0)（吃了浪费）
    let mv = ai_pick(&s, 3).ok_or("AI 应有着法")?;
    let (r, c) = (mv.to / 5, mv.to % 5);
    if !is_camp(r as i32, c as i32) {
        return Err(format!("炸弹应进营待机而非撞弱子：{}->{}", mv.from, mv.to));
    }
    Ok(())
}

fn bomb_kills_commander() -> Result<(), String> {
    let mut s = State::new();
    lay(&mut s);
    mk(SIDE_RED, 10, 35, &mut s);
    mk(SIDE_BLUE, 1, 30, &mut s); // 蓝司令（值得同归）
    let mv = ai_pick(&s, 3).ok_or("AI 应有着法")?;
    if (mv.from, mv.to) != (35, 30) {
        return Err(format!("炸弹应炸司令，实选 {}->{}", mv.from, mv.to));
    }
    Ok(())
}

fn bomb_kills_division() -> Result<(), String> {
    let mut s = State::new();
    lay(&mut s);
    mk(SIDE_RED, 10, 35, &mut s);
    mk(SIDE_BLUE, 3, 30, &mut s); // 蓝师长（rank≤3 值得）
    let mv = ai_pick(&s, 3).ok_or("AI 应有着法")?;
    if (mv.from, mv.to) != (35, 30) {
        return Err(format!("炸弹应炸师长，实选 {}->{}", mv.from, mv.to));
    }
    Ok(())
}

fn bomb_avoids_weak_in_open() -> Result<(), String> {
    let mut s = State::new();
    lay(&mut s);
    mk(SIDE_RED, 10, 40, &mut s); // 红炸弹开阔地
    mk(SIDE_BLUE, 8, 45, &mut s); // 蓝排长
    let mv = ai_pick(&s, 3).ok_or("AI 应有着法")?;
    if mv.to == 45 {
        return Err(format!("开阔地炸弹不应撞弱子：{}->{}", mv.from, mv.to));
    }
    Ok(())
}

fn camp_first_when_idle() -> Result<(), String> {
    let mut s = State::new();
    lay(&mut s);
    mk(SIDE_RED, 6, 31, &mut s); // 红连长 (6,1)，相邻空红营 (7,1)=36
    mk(SIDE_BLUE, 3, 27, &mut s); // 蓝师长 (5,2) 斜 2 格（无直接威胁）
    let mv = ai_pick(&s, 3).ok_or("AI 应有着法")?;
    let (r, c) = (mv.to / 5, mv.to % 5);
    if !is_camp(r as i32, c as i32) {
        return Err(format!("无威胁弱子应先占营：{}->{}", mv.from, mv.to));
    }
    Ok(())
}

fn flee_under_strong_threat() -> Result<(), String> {
    let mut s = State::new();
    lay(&mut s);
    mk(SIDE_RED, 3, 30, &mut s); // 红师长
    mk(SIDE_BLUE, 2, 25, &mut s); // 蓝军长相邻压制
    let mv = ai_pick(&s, 3).ok_or("AI 应有着法")?;
    if mv.to != 31 && mv.to != 36 {
        return Err(format!("被强子压制应逃（31/36），实选 {}->{}", mv.from, mv.to));
    }
    Ok(())
}

fn engineer_digs_safe_mine() -> Result<(), String> {
    let mut s = State::new();
    s.mode = MODE_FLIP;
    s.cfg = [1, 1, 1, 1, 1];
    s.turn = SIDE_BLUE;
    mk(SIDE_BLUE, 9, 25, &mut s); // 蓝工兵
    mk(SIDE_RED, 11, 30, &mut s); // 红雷（邻格、无威胁）
    mk(SIDE_BLUE, 7, 20, &mut s);
    mk(SIDE_RED, 7, 21, &mut s);
    let mv = ai_pick(&s, 3).ok_or("AI 应有着法")?;
    if mv.to != 30 {
        return Err(format!("工兵应挖安全雷 (30)，实选 {}->{}", mv.from, mv.to));
    }
    Ok(())
}

fn cases() -> Vec<Case> {
    vec![
        ("suicide_lieutenant_vs_commander", suicide_lieutenant_vs_commander),
        ("suicide_engineer_vs_commander", suicide_engineer_vs_commander),
        ("bomb_not_weak_when_camp_available", bomb_not_weak_when_camp_available),
        ("bomb_kills_commander", bomb_kills_commander),
        ("bomb_kills_division", bomb_kills_division),
        ("bomb_avoids_weak_in_open", bomb_avoids_weak_in_open),
        ("camp_first_when_idle", camp_first_when_idle),
        ("flee_under_strong_threat", flee_under_strong_threat),
        ("engineer_digs_safe_mine", engineer_digs_safe_mine),
    ]
}

/// 判据 tactical_bank_all_pass：单测串行跑全部案例（同一线程内注入候选参数）。
#[test]
fn tactical_bank_all_pass() {
    let params = AiParams::parse(&std::env::var("JQ_AI_PARAMS").unwrap_or_default())
        .expect("JQ_AI_PARAMS 必须形如 k=v,k=v");
    let failures = with_params(params, || {
        let mut failures = Vec::new();
        for (name, case) in cases() {
            if let Err(e) = case() {
                failures.push(format!("{}: {}", name, e));
            }
        }
        failures
    });
    assert!(failures.is_empty(), "战术题库未全命中（候选不可接受）：\n{}", failures.join("\n"));
}
