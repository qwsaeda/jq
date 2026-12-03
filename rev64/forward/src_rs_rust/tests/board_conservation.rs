//! board_conservation — "无故棋子消失"数据层守恒证明（2026-11-26 用户指正）。
//!
//! 用户报"规则逻辑实现有很大 bug（无故棋子消失）"。本文件逐动作严格守恒验证：
//!   ① 无第三格数据丢失（动作最多改 2 格）
//!   ② 无 revealed→unrevealed（已翻子不得变回背面）
//!   ③ 棋子数无异常骤降（一步最多 -2，仅同归/炸弹）
//!   ④ 落点结算合法（移动子落位 或 守方保留）
//! 暗棋 + 明棋各 500 局随机自搏，全部通过 → 规则层【无数据丢失】，
//! "无故棋子消失"根因在反馈层（已被 asset.rs 被吃子揭示修复）。
//!
//! ★ 2026-11-26 修正：本判据测【数据层守恒】，不依赖 AI 强度——用 `ai::legal_moves`
//!   确定性枚举 + 简单取模选着（覆盖吃子/翻子/走子/扛旗等全着法类），避免与深搜 AI
//!   耦合（深搜 1600 节点 × 1000 局会使 debug 测试耗时爆炸，且违背判据本意）。
use junqi_rs::ai::legal_moves;
use junqi_rs::gametest::{make_default_layout, make_flip_layout};
use junqi_rs::rules;
use junqi_rs::state::{Cell, Stage, Winner, SIDE_BLUE};

fn cell_eq(a: &Cell, b: &Cell) -> bool {
    a.rank == b.rank && a.side == b.side && a.revealed == b.revealed
}
fn count_pieces(st: &junqi_rs::state::State) -> usize {
    st.cells.iter().filter(|c| !c.is_empty()).count()
}

fn validate_action(before: &junqi_rs::state::State, after: &junqi_rs::state::State, f: usize, t: usize, is_flip: bool) -> Result<(), String> {
    let changed: Vec<usize> = (0..60).filter(|&i| !cell_eq(&before.cells[i], &after.cells[i])).collect();
    let p_n = count_pieces(before);
    let n_n = count_pieces(after);
    if is_flip {
        if changed.len() != 1 || changed[0] != f {
            return Err(format!("FLIP 改动格 {:?}（应为 [{}]）", changed, f));
        }
        if before.cells[f].revealed || !after.cells[f].revealed {
            return Err("FLIP revealed 应为 0->1".to_string());
        }
        if p_n != n_n {
            return Err(format!("FLIP 子数变化 {}->{}", p_n, n_n));
        }
        return Ok(());
    }
    if !after.cells[f].is_empty() {
        return Err(format!("MOVE from={} 未变空", f));
    }
    for &i in &changed {
        if before.cells[i].revealed && !after.cells[i].revealed && !after.cells[i].is_empty() {
            return Err(format!("RELABLE c{} revealed 1->0", i));
        }
    }
    // ★ ROUND_46：大本营→未翻赌局着会揭示目标（revealed 0→1）——守方保留判定须容忍
    //   该揭示（rank/side 相同 + revealed 不变或 0→1），否则误判"落子既非移动子也非守方"。
    let dst_same_piece = !before.cells[t].is_empty()
        && after.cells[t].rank == before.cells[t].rank
        && after.cells[t].side == before.cells[t].side
        && after.cells[t].revealed >= before.cells[t].revealed;
    let src_landed = !after.cells[t].is_empty() && cell_eq(&after.cells[t], &before.cells[f]);
    if !after.cells[t].is_empty() && !dst_same_piece && !src_landed {
        return Err(format!("to={} 落子既非移动子也非守方保留", t));
    }
    let dc = n_n as i64 - p_n as i64;
    match dc {
        0 => {
            if after.cells[t].is_empty() {
                return Err("MOVE dc=0 但 to 也空".to_string());
            }
        }
        -1 => {}
        -2 => {
            if !after.cells[t].is_empty() {
                return Err("MUTUAL dc=-2 但 to 非空".to_string());
            }
        }
        _ => {
            return Err(format!("DC 越界 {} changed={:?}", dc, changed));
        }
    }
    if changed.len() > 2 {
        return Err(format!("OVER3 改动 {:?} 格", changed));
    }
    Ok(())
}

fn play(dark: bool, games: usize, cap: usize) -> Result<(), String> {
    // ★ ROUND_47 防空跑假绿：若 `legal_moves` 漏返翻牌（暗棋开局无已翻子 → 无走子），
    //   循环会立刻 break → 守恒"通过"但**一着没走** = 假绿。故统计总着数并设下限。
    let mut total_moves_applied = 0usize;
    for g in 0..games {
        let mut st = if dark { make_flip_layout() } else { make_default_layout() };
        st.cfg = [1, 1, 1, 1, if dark { 1 } else { 0 }];
        st.turn = SIDE_BLUE;
        st.stage = Stage::Play;
        st.winner = Winner::None;
        let mut guard = 0;
        while st.stage == Stage::Play && guard < cap {
            guard += 1;
            let moves = legal_moves(&st);
            if moves.is_empty() {
                break;
            }
            // ★ 2026-11-26 确定性取模选着：优先吃子/翻棋（让对局进展、快速收束），
            //   无则取首个合法着。仍覆盖吃子/翻子/走子/扛旗全着法类；纯模数取着会
            //   在无进展局面打转顶到 cap（debug 拖慢测试），故加进展偏好。
            //   不依赖 AI 强度（数据层判据）。
            // ★ ROUND_46：大本营→未翻赌局着（can_move=true 但 try_move 揭示后可能回滚，
            //   同色/安全岛）——不能假设 can_move⇒try_move ok。遍历候选，取首个成功着；
            //   全败则 break（无进展，守 cap 防死循环）。
            let mut mv_order: Vec<&junqi_rs::ai::Move> =
                moves.iter().filter(|m| !m.is_flip && !st.cells[m.to].is_empty()).collect();
            mv_order.extend(moves.iter().filter(|m| m.is_flip));
            if mv_order.is_empty() {
                mv_order = moves.iter().collect();
            }
            let mut acted = false;
            for &mv in &mv_order {
                let before_try = st.clone();
                if mv.is_flip {
                    if rules::flip(&mut st, mv.from).is_some() {
                        validate_action(&before_try, &st, mv.from, mv.to, true)
                            .map_err(|e| format!("G{} dark={} {}", g, dark, e))?;
                        acted = true;
                        total_moves_applied += 1;
                        break;
                    }
                } else {
                    match rules::try_move(&mut st, mv.from, mv.to) {
                        Ok(ev) => {
                            validate_action(&before_try, &st, mv.from, mv.to, false)
                                .map_err(|e| format!("G{} dark={} ev={:?} {}", g, dark, ev, e))?;
                            acted = true;
                            total_moves_applied += 1;
                            break;
                        }
                        Err(_) => {
                            // 赌局失败（同色/安全岛回滚）：状态未变，试下一着。
                            st = before_try;
                        }
                    }
                }
            }
            if !acted {
                break;
            }
        }
    }
    // ★ 防空跑假绿下限：暗棋 500 局必须真的走出大量着法（每局平均 ≥ 20 着）。
    let min_expected = games * 20;
    if total_moves_applied < min_expected {
        return Err(format!(
            "守恒判据空跑假绿：{} 局仅走出 {} 着（期望 ≥ {}）→ legal_moves 漏返翻牌？",
            games, total_moves_applied, min_expected
        ));
    }
    Ok(())
}

/// 暗棋 500 局逐动作守恒（数据层无丢失）。
#[test]
fn conservation_dark_500() {
    if let Err(e) = play(true, 500, 3000) {
        panic!("暗棋数据层守恒违反：{}", e);
    }
}

/// 明棋 500 局逐动作守恒（数据层无丢失）。
#[test]
fn conservation_light_500() {
    if let Err(e) = play(false, 500, 3000) {
        panic!("明棋数据层守恒违反：{}", e);
    }
}
