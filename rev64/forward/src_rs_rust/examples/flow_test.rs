//! 完整游戏流程离线门（game_dev_pipeline G3 的端到端补充）
//! 用纯 Rust 驱动状态机全链：菜单→难度→开局→走子/翻棋→终局→重开，
//! 断言每步状态合法、无死锁、无状态泄漏。零设备依赖、确定性。
//! 用法：cargo run --release --example flow_test
use junqi_rs::state::{State, Stage, Winner, MODE_FLIP, MODE_LAY, SIDE_BLUE};
use junqi_rs::rules;
use junqi_rs::ui::{Screen, Ui};

fn piece_count(st: &State) -> usize {
    st.cells.iter().filter(|c| c.rank.0 != 0).count()
}

fn main() {
    let mut fails = 0;
    let mut check = |name: &str, ok: bool| {
        println!("  {} {}: {}", if ok { "PASS" } else { "FAIL" }, name,
                 if ok { "ok" } else { "状态非法" });
        if !ok { fails += 1; }
    };

    // 两种模式各跑一遍完整流程
    for &mode in &[MODE_FLIP, MODE_LAY] {
        let mode_name = if mode == MODE_FLIP { "暗棋" } else { "明棋" };
        println!("=== {} 完整流程 ===", mode_name);
        let mut st = State::new();
        let mut ui = Ui::new();

        // ① 主菜单 → 人机对战 → 难度弹窗
        check(&format!("{}初始屏=Menu", mode_name), ui.screen == Screen::Menu);
        ui.begin_popup(&st);
        ui.menu_human();
        check(&format!("{}难度弹窗", mode_name), ui.screen == Screen::Difficulty);

        // ② 选难度 → 开局（level=3, mode）
        ui.difficulty_select(3, mode, &mut st);
        check(&format!("{}开局=Game", mode_name), ui.screen == Screen::Game);
        check(&format!("{}模式正确", mode_name), st.mode == mode);
        check(&format!("{}开局50子", mode_name), piece_count(&st) == 50);
        check(&format!("{}蓝先手", mode_name), st.turn == SIDE_BLUE);
        check(&format!("{}stage=Play", mode_name), st.stage == Stage::Play);

        // ③ 模拟若干步（暗棋翻子 / 明棋走子），验证规则引擎不死锁
        let mut acted = 0;
        for _ in 0..40 {
            if st.stage != Stage::Play { break; }
            let mut did = false;
            // 暗棋：先翻未翻子
            if mode == MODE_FLIP {
                for i in 0..st.cells.len() {
                    if rules::can_flip(&st, i) && rules::flip(&mut st, i).is_some() {
                        did = true; acted += 1; break;
                    }
                }
            }
            // 走子：遍历找合法着法
            if !did {
                'outer: for from in 0..st.cells.len() {
                    for to in 0..st.cells.len() {
                        if rules::can_move(&st, from, to) && rules::try_move(&mut st, from, to).is_ok() {
                            did = true; acted += 1; break 'outer;
                        }
                    }
                }
            }
            if !did { break; } // 无合法着法 = 困局，正常终止
        }
        check(&format!("{}有实际走子({})", mode_name, acted), acted > 0);

        // ④ 终局：用 on_draw 触发和棋（合法终局态）
        rules::on_draw(&mut st);
        check(&format!("{}终局stage=OVER", mode_name), st.stage == Stage::Over);
        check(&format!("{}终局winner=DRAW", mode_name), st.winner == Winner::Draw);

        // ★ ROUND_13 D9-N1：终局 undo 必须被拒（不得 undo_restore 回 Play「反终局」）
        let undo_at_over = ui.undo_with_rp(&mut st).0;
        check(&format!("{}终局undo被拒", mode_name), !undo_at_over && st.stage == Stage::Over);

        // ⑤ 重开：state 完全重置，无状态泄漏
        ui.restart(&mut st);
        check(&format!("{}重开=Game", mode_name), ui.screen == Screen::Game);
        check(&format!("{}重开50子", mode_name), piece_count(&st) == 50);
        check(&format!("{}重开蓝先手", mode_name), st.turn == SIDE_BLUE);
        check(&format!("{}重开stage=Play", mode_name), st.stage == Stage::Play);
        check(&format!("{}重开winner=NONE", mode_name), st.winner == Winner::None);
    }

    // ⑥ 退出确认流程：Game → ExitConfirm → 取消回 Game（快照对称）
    println!("=== 退出确认流程 ===");
    let mut st = State::new();
    let mut ui = Ui::new();
    ui.begin_popup(&st);
    ui.menu_human();
    ui.difficulty_select(3, MODE_LAY, &mut st);
    ui.begin_popup(&st);
    ui.screen = Screen::ExitConfirm;
    ui.exit_confirm(false); // 取消
    check("退出取消回 Game", ui.screen == Screen::Game);

    // ⑦ 规则开关快照恢复（ROUND_12 D9-N1 行为级回归）：进入覆盖性屏态前 begin_popup
    //   快照当前 cfg，BACK 经 cancel_popup 必须恢复该快照——否则用户规则开关设置静默回滚。
    //   （jni.rs 入口是否调 begin_popup 由静态核验保证；此处验证快照原语本身正确。）
    println!("=== 规则开关快照恢复 ===");
    let mut st = State::new();
    let mut ui = Ui::new();
    let custom_cfg = [1u8, 0, 1, 0, 1]; // 用户改后的规则开关（含 cfg0 关）
    st.cfg = custom_cfg;
    ui.begin_popup(&st);                  // 进覆盖屏前快照（jni 入口已补）
    st.cfg = [1, 1, 1, 1, 1];             // 模拟覆盖屏期间 cfg 被改
    ui.cancel_popup(&mut st);             // BACK 恢复快照
    check("BACK恢复用户规则开关cfg", st.cfg == custom_cfg);

    if fails == 0 {
        println!("== 完整流程门 PASS（菜单→难度→开局→走子→终局→重开 + 退出确认）==");
    } else {
        println!("== 完整流程门 FAIL（{} 项状态非法）==", fails);
        std::process::exit(1);
    }
}
