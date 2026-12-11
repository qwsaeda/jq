//! ui::tests — UI 屏态/按钮命中测试（从 ui/mod.rs 拆出，ROUND_重构）。
//! 屏态切换/难度初始化/设置按钮/退出按钮/新局按钮（各 #[cfg(test)] mod，仅测试目标编译）。
//! 各测试模块 use crate::ui::*（全路径取 ui 模块 pub 项：Ui/Rect/Screen/btn_hit/按钮几何常量）。
//! ★ 不用 use super::*——tests.rs 内嵌套 mod 的 super=ui::tests（非 ui），取不到 Ui/Screen。
#[cfg(test)]
#[allow(clippy::module_inception)] // tests.rs 内嵌 mod tests（super=ui::tests），结构保留
mod tests {
    use crate::ui::*;
    use crate::state::{MODE_FLIP, MODE_LAY, SIDE_BLUE, State};

    // ★ ROUND_24 D1-N1 回归测试：restart 同屏调用时 set_screen(Game) 是 no-op，
    //   旧实现不清 pending/selected → 旧点击在新棋盘兑现（host 实证 pending=Some(6)）。
    //   三个开局入口统一走 reset_for_new_game，本测试钉死重开路径。
    #[test]
    fn new_game_clears_pending_even_on_same_screen() {
        let mut st = State::new();
        let mut ui = Ui::new();
        ui.set_screen(Screen::Game);
        ui.set_pending(Some(6));
        ui.set_selected(Some(7));
        assert_eq!(ui.pending(), Some(6), "前置：缓冲已登记");

        // 同屏 restart（终局"再来一局"的典型路径）
        ui.restart(&mut st);
        assert_eq!(ui.screen, Screen::Game, "restart 后仍在 Game 屏");
        assert_eq!(ui.pending(), None, "重开必须清缓冲输入，否则旧点击在新棋盘兑现");
        assert_eq!(ui.selected(), None, "重开必须清选中态");

        // difficulty_select / newgame_confirm 同屏调用同样要清
        ui.set_pending(Some(11));
        ui.difficulty_select(1, MODE_FLIP, &mut st);
        assert_eq!(ui.pending(), None, "难度选开局必须清缓冲");
        ui.set_pending(Some(13));
        ui.newgame_confirm(&mut st);
        assert_eq!(ui.pending(), None, "两人新局必须清缓冲");
    }

    // ★ ROUND_90 D9-01 P1 回归：嵌套弹窗（Game→IngameMenu→Stats→Replay）的
    //   screen_snap 必须保留【栈底 Game】，不可被内层 begin_popup 覆写成 Stats。
    //   否则 Replay→BACK 只回 Stats，且 cfg_snap 取历史态 → 规则开关静默回滚。
    #[test]
    fn nested_popup_keeps_bottom_screen_snap() {
        let mut st = State::new();
        let mut ui = Ui::new();
        ui.set_screen(Screen::Game);
        st.cfg = [1, 1, 1, 1, 1];
        ui.begin_popup(&st); // 栈底：Game
        assert_eq!(ui.screen_snap, Screen::Game);

        // 第一层弹窗
        ui.set_screen(Screen::IngameMenu);
        ui.begin_popup(&st); // 嵌套：当前 IngameMenu 是 covering → 不覆写
        assert_eq!(ui.screen_snap, Screen::Game, "嵌套不可覆写栈底原屏");

        // 第二层弹窗（Stats→Replay）
        ui.set_screen(Screen::Stats);
        ui.begin_popup(&st);
        assert_eq!(ui.screen_snap, Screen::Game, "深层嵌套仍须保留 Game");

        // 取消回到栈底
        st.cfg = [0, 0, 0, 0, 0]; // 内层期间"假改"
        ui.cancel_popup(&mut st);
        assert_eq!(ui.screen, Screen::Game, "BACK 应回栈底 Game 而非 Stats");
        assert_eq!(st.cfg, [1, 1, 1, 1, 1], "cfg 快照未被内层历史态污染");
    }

    // ★ 2026-11-25 架构不变量回归：选中态只在 Game 屏有效，任何屏态切换都清空。
    //   这是"翻A亮B"反复不稳的结构性根治——不再依赖散落 clear_sel()。
    #[test]
    fn selection_cleared_on_every_screen_transition() {
        let mut ui = Ui::new();
        ui.set_screen(Screen::Game);
        assert_eq!(ui.selected(), None);
        ui.set_selected(Some(6));
        assert_eq!(ui.selected(), Some(6), "Game 屏可选中");
        // 切到任何别的屏 → 自动清空
        for s in [Screen::IngameMenu, Screen::Difficulty, Screen::NewGame, Screen::GameSet,
                  Screen::Settings, Screen::ExitConfirm, Screen::Replay, Screen::Stats, Screen::Menu] {
            ui.set_selected(Some(6));
            ui.set_screen(s);
            assert_eq!(ui.selected(), None, "切到 {:?} 选中必须清空", s);
        }
        // 非 Game 屏 set_selected 无效
        ui.set_screen(Screen::Menu);
        ui.set_selected(Some(6));
        assert_eq!(ui.selected(), None, "非 Game 屏不可选中");
        // 从非 Game 切回 Game 也不带旧选中
        ui.set_screen(Screen::Game);
        assert_eq!(ui.selected(), None);

        // ★ 2026-11-25 用户实锤"我点的子没反应，另一格金黄的自己翻了"根治：
        //   被缓冲的玩家输入（AI 回合内点击）与选中态同享"屏态切换即作废"不变量。
        //   漏清一处 = 回主菜单再开局后，旧局的缓冲点击被当成新局的玩家动作执行。
        ui.set_screen(Screen::Game);
        ui.set_pending(Some(6));
        assert_eq!(ui.pending(), Some(6), "Game 屏可登记被缓冲的点击");
        for s in [Screen::IngameMenu, Screen::Difficulty, Screen::NewGame, Screen::GameSet,
                  Screen::Settings, Screen::ExitConfirm, Screen::Replay, Screen::Stats, Screen::Menu] {
            ui.set_pending(Some(6));
            ui.set_screen(s);
            assert_eq!(ui.pending(), None, "切到 {:?} 被缓冲输入必须清空", s);
        }
        // 非 Game 屏 set_pending 无效
        ui.set_screen(Screen::Menu);
        ui.set_pending(Some(6));
        assert_eq!(ui.pending(), None, "非 Game 屏不可登记被缓冲输入");
        // 从非 Game 切回 Game 也不带旧的被缓冲输入
        ui.set_screen(Screen::Game);
        assert_eq!(ui.pending(), None);
        // take_pending 消费后不可重放
        ui.set_pending(Some(9));
        assert_eq!(ui.take_pending(), Some(9));
        assert_eq!(ui.take_pending(), None, "被缓冲输入一次性消费");
    }

    // §10 菜单"人机对战"→难度弹窗
    #[test]
    fn menu_to_difficulty() {
        let mut ui = Ui::new();
        ui.menu_human();
        assert_eq!(ui.screen, Screen::Difficulty);
        assert!(ui.vs_ai);
    }

    // §10 难度选（level=1 新手 翻棋 mode）→ 开局进对局
    #[test]
    fn difficulty_start_game() {
        let mut ui = Ui::new();
        let mut st = State::new();
        ui.menu_human();
        ui.difficulty_select(1, MODE_FLIP, &mut st);
        assert_eq!(ui.screen, Screen::Game);
        assert_eq!(st.mode, MODE_FLIP, "翻棋 mode 应用");
        assert_eq!(st.turn, SIDE_BLUE, "蓝先手");
        assert_eq!(st.stage, crate::state::Stage::Play);
    }

    // §10 NEWGAME 取消/面板外 → 恢复切换前 mode（会话快照）
    #[test]
    fn newgame_outside_rollback() {
        let mut ui = Ui::new();
        let mut st = State::new();
        st.mode = MODE_LAY;
        ui.begin_popup(&st); // 快照 mode=LAY
        st.mode = MODE_FLIP; // 弹窗内切换（未确认）
        ui.cancel_popup(&mut st); // 面板外=取消
        assert_eq!(st.mode, MODE_LAY, "取消恢复快照 mode");
        assert_eq!(ui.screen, Screen::Menu);
    }

    // §10 GAMESET 取消 → 恢复原 4 开关
    #[test]
    fn gameset_outside_rollback() {
        let mut ui = Ui::new();
        let mut st = State::new();
        st.cfg = [1, 1, 1, 1, 1];
        ui.begin_popup(&st);
        st.cfg = [0, 0, 1, 1, 1]; // 弹窗内改开关
        ui.cancel_popup(&mut st);
        assert_eq!(st.cfg, [1, 1, 1, 1, 1], "取消恢复原开关");
    }

    // §10 终局"再来一局"→ 重开（对齐 C jq_restart_game：随 mode 重载布局 + 计数归零 + 回对局）
    #[test]
    fn restart_after_over() {
        let mut ui = Ui::new();
        let mut st = State::new();
        st.stage = crate::state::Stage::Over;
        st.total_moves = 50;
        ui.restart(&mut st);
        let pieces = st.cells.iter().filter(|c| !c.is_empty()).count();
        assert!(pieces == 50, "重开重载布局=50子（原版每方25）；旧实现清空成空棋盘是 bug");
        assert_eq!(st.total_moves, 0, "计数归零");
        assert_eq!(st.stage, crate::state::Stage::Play);
        assert_eq!(ui.screen, Screen::Game);
    }

    // §10 面板外判定
    #[test]
    fn outside_panel_detect() {
        let panel = Rect { x: 135, y: 445, w: 450, h: 390 };
        assert!(!is_outside_panel(200, 500, &panel), "面板内非 outside");
        assert!(is_outside_panel(10, 10, &panel), "面板外=outside");
    }

    // §10 难度 8 按钮命中解析（col+1=level, row=mode）
    #[test]
    fn difficulty_hit_parse() {
        // ★ 原版 datah_041 真值按钮中心：i=3 = 中级区 Flip → level=2 mode=1
        let (x0, y0, x1, y1) = DIFF_BTNS_ORIG[3];
        let cx = (x0 + x1) / 2;
        let cy = (y0 + y1) / 2;
        let panel = DIFFICULTY_PANEL;
        let got = difficulty_hit(cx, cy, &panel).unwrap();
        assert_eq!(got, (2, 1), "中级区翻棋 → level=2 mode=1");
    }
}
#[cfg(test)]
mod difficulty_init_tests {
    use crate::ui::*;
    #[test]
    fn difficulty_flip_inits_dark_board() {
        let mut ui = Ui::new();
        let mut st = crate::state::State::new();
        ui.difficulty_select(2, 1, &mut st); // mode=1 暗棋
        assert_eq!(st.mode, 1);
        let pieces: Vec<_> = st.cells.iter().filter(|c| !c.is_empty()).collect();
        assert!(!pieces.is_empty());
        assert!(pieces.iter().all(|c| c.side == crate::state::SIDE_UNKNOWN), "★ ROUND_40：暗棋全 UNKNOWN（翻棋前零业务）");
        assert!(pieces.iter().all(|c| !c.revealed), "暗棋全未翻");
        assert_eq!(st.ai_side, crate::state::SIDE_UNKNOWN, "首翻前 ai_side=UNKNOWN");
        // 明棋
        let mut st2 = crate::state::State::new();
        ui.difficulty_select(2, 0, &mut st2);
        let pieces2: Vec<_> = st2.cells.iter().filter(|c| !c.is_empty()).collect();
        assert!(pieces2.iter().all(|c| c.revealed), "明棋全已翻");
    }
}



#[cfg(test)]
mod settings_btn_tests {
    use crate::ui::*;
    #[test]
    fn settings_btn_hit_grid() {
        // ★ 原版 datah_012 真值：每个按钮中心命中正确索引（0-3开关/4确定/5取消）
        for (i, &(x0, y0, x1, y1)) in GAMESET_BTNS_ORIG.iter().enumerate() {
            let cx = ((x0 + x1) / 2) as f32;
            let cy = ((y0 + y1) / 2) as f32;
            assert_eq!(settings_btn_hit(cx, cy, true), Some(i as u8), "原版按钮{} 中心命中", i);
        }
        assert_eq!(settings_btn_hit(10.0, 10.0, true), None);
        // ★ 原版 datah_001 声音设置真值：3 开关(0-2) + 确定(4) + 取消(5)，几何与 GameSet 不同
        for (i, &(x0, y0, x1, y1)) in SETTINGS_BTNS_ORIG.iter().enumerate() {
            let cx = ((x0 + x1) / 2) as f32;
            let cy = ((y0 + y1) / 2) as f32;
            let want = if i < 3 { i as u8 } else { (i + 1) as u8 };
            assert_eq!(settings_btn_hit(cx, cy, false), Some(want), "声音设置原版按钮{} 中心命中", i);
        }
        // 防复发：GameSet 确定 y=793 与 Settings 确定 y=780 是不同真值，不能混用
        // 防复发：两弹窗「确定」位置不同（GameSet 在 XML 385, Settings 在 305），不可混用
        let (gx, gy) = (((GAMESET_BTNS_ORIG[4].0 + GAMESET_BTNS_ORIG[4].2) / 2) as f32,
                        ((GAMESET_BTNS_ORIG[4].1 + GAMESET_BTNS_ORIG[4].3) / 2) as f32);
        let (sx, sy) = (((SETTINGS_BTNS_ORIG[3].0 + SETTINGS_BTNS_ORIG[3].2) / 2) as f32,
                        ((SETTINGS_BTNS_ORIG[3].1 + SETTINGS_BTNS_ORIG[3].3) / 2) as f32);
        assert_eq!(settings_btn_hit(gx, gy, true), Some(4), "GameSet 确定中心");
        assert_eq!(settings_btn_hit(sx, sy, false), Some(4), "Settings 确定中心");
        assert_eq!(settings_btn_hit(gx, gy, false), None, "Settings 下 GameSet 确定中心不命中");
        assert_eq!(settings_btn_hit(sx, sy, true), None, "GameSet 下 Settings 确定中心不命中");
    }
}

#[cfg(test)]
mod exit_btn_tests {
    use crate::ui::*;
    #[test]
    fn exit_btn_hit_quadrants() {
        // ★ 原版 datah_025 真值中心（×1.5 基准）：确定(203,723)=退出 / 取消(518,723)=继续
        assert_eq!(exit_btn_hit(203.0, 723.0), Some(true), "确定=退出");
        assert_eq!(exit_btn_hit(518.0, 723.0), Some(false), "取消=继续");
        // 按钮外沿内仍命中（覆盖整块 rect）
        assert_eq!(exit_btn_hit(70.0, 680.0), Some(true), "确定左上角");
        assert_eq!(exit_btn_hit(650.0, 766.0), Some(false), "取消右下角");
        assert_eq!(exit_btn_hit(450.0, 200.0), None, "面板外");
        // 与 Menu/GameSet 命中同源：均为 720 基准（jni.rs 统一 ×0.8 转入）
    }
}

#[cfg(test)]
mod newgame_btn_tests {
    use crate::ui::*;
    #[test]
    fn newgame_btn_hit_orig_truth() {
        // ★ 原版 datah_062 真值（720 基准）：0=Ok 1=Cancel 2=Lay 3=Show
        for (i, &(x0, y0, x1, y1)) in NEWGAME_BTNS_ORIG.iter().enumerate() {
            let cx = ((x0 + x1) / 2) as f32;
            let cy = ((y0 + y1) / 2) as f32;
            assert_eq!(newgame_btn_hit(cx, cy), Some(i as u8), "原版新局按钮{} 中心命中", i);
        }
        // 原版 XML 防复发：Lay/Show 同列(x 355-555)上下两行(557-617 / 632-692)，非同一行
        assert_eq!(NEWGAME_BTNS_ORIG[2].0, NEWGAME_BTNS_ORIG[3].0, "Lay/Show 同列");
        assert!(NEWGAME_BTNS_ORIG[2].1 < NEWGAME_BTNS_ORIG[3].1, "Lay 在 Show 上方");
        assert_eq!(newgame_btn_hit(10.0, 10.0), None, "面板外");
    }
}

#[cfg(test)]
mod slider_tests {
    use crate::ui::*;

    // ★ 2026-12-09：音量滑轨画/命中同一真值（slider_thumb_cx 与 slider_vol_from_x 互逆），
    //   替代旧"每次点击 +10 循环"（与滑轨视觉位置不符）。
    #[test]
    fn slider_position_and_tap_share_one_truth() {
        let (x0, x1, h) = (355.0f32, 555.0, 60.0);
        // 往返：vol → 滑块中心 → 反解 vol（两函数严格互逆，误差 ≤1 来自 u8 取整）
        for vol in [0u8, 10, 25, 50, 75, 90, 100] {
            let cx = slider_thumb_cx(x0, x1, h, vol);
            let back = slider_vol_from_x(x0, x1, h, cx);
            assert!((back as i32 - vol as i32).abs() <= 1,
                "vol {} → cx {} → 反解 {}（应 ≤1 误差）", vol, cx, back);
        }
        // 端点语义：滑块中心内缩半个滑块；点轨道两端 = 0/100；越界钳位
        let half = h * 0.5;
        assert!((slider_thumb_cx(x0, x1, h, 0) - (x0 + half)).abs() < 0.01, "vol=0 在左缘内缩半径");
        assert!((slider_thumb_cx(x0, x1, h, 100) - (x1 - half)).abs() < 0.01, "vol=100 在右缘内缩半径");
        assert_eq!(slider_vol_from_x(x0, x1, h, x0), 0);
        assert_eq!(slider_vol_from_x(x0, x1, h, x1), 100);
        assert_eq!(slider_vol_from_x(x0, x1, h, x0 - 500.0), 0);
        assert_eq!(slider_vol_from_x(x0, x1, h, x1 + 500.0), 100);
        // 单调不减
        let mut prev = 0u8;
        for px in (x0 as i32..=x1 as i32).step_by(5) {
            let v = slider_vol_from_x(x0, x1, h, px as f32);
            assert!(v >= prev, "映射必须单调：px {} v {} < prev {}", px, v, prev);
            prev = v;
        }
    }
}

#[cfg(test)]
mod slider_wiring_tests {
    /// ★ 2026-12-09 单一真值接线判据：音量滑轨的**绘制**走 slider_thumb_cx，
    ///   **触摸**走其反函数 slider_vol_from_x（画与点同源）。
    ///   突变：任一侧改回独立计算 → FAIL。
    #[test]
    fn slider_draw_and_touch_use_same_truth() {
        let pops = include_str!("../asset/popups.rs");
        assert!(pops.contains("slider_thumb_cx"), "绘制必须走单一真值 slider_thumb_cx");
        let touch = include_str!("../jni/touch.rs");
        assert!(touch.contains("slider_vol_from_x"), "触摸必须走同一映射的反函数");
    }
}

#[cfg(test)]
mod rules_text_tests {
    /// ★ 2026-12-09 datah_079 规则正文排版：换行不得增删字符；分页不重不漏；下一页循环。
    #[test]
    fn rules_text_wraps_and_pages_without_loss() {
        use crate::strings::{ORIG_RULES_FLIP, ORIG_RULES_LAY};
        let norm = |s: &str| s.chars().filter(|c| !c.is_whitespace()).collect::<String>();
        for (flip, src) in [(false, ORIG_RULES_LAY), (true, ORIG_RULES_FLIP)] {
            let lines = crate::ui::rules_lines(flip);
            let joined: String = lines.concat();
            assert_eq!(norm(&joined), norm(src), "换行/分页不得增删原文内容");
            let pages = crate::ui::rules_page_count(flip);
            assert!(pages >= 1);
            let mut got = 0;
            for p in 0..pages {
                got += crate::ui::rules_page_lines(flip, p).len();
            }
            assert_eq!(got, lines.len(), "分页必须覆盖全部行，不重不漏");
            assert_eq!(crate::ui::rules_next_page(flip, pages - 1), 0, "末页下一页回绕到首页");
        }
    }
}

#[cfg(test)]
mod ingame_menu_scale_tests {
    /// ★ 2026-12-09 datah_006 近似对齐锁定：☰ 菜单 8 按钮 ≈ 原版 XML 以面板中心为原点 ×1.5。
    ///   datah_006：面板 450×285 居中，IconBtn 105×135 @ x=15/120/225/330，y=25/150。
    ///   **实测口径**（不粉饰）：面板 672×424@(24,424) vs XML×1.5 = 675×427.5@(22.5,426.25)
    ///   （Δ≤1.5px）；按钮 x 中心逐个偏差 1.25/7.75/8.25/9.75px（手工按截图摆放，非严格等比）；
    ///   行中心比纯模型高 ~21px（按截图实测）。故 x 容差 10、y 容差 25 = 锁定"近似"，非精确。
    ///   突变：任一按钮挪出容差 → FAIL。
    #[test]
    fn ingame_menu_matches_datah006_scaled_by_1_5() {
        let s = 1.5f32;
        let panel_cx = 360.0f32; // 720 基准屏幕中心
        let panel_cy = 640.0f32;
        // XML 面板居中于屏幕：原点 (135, 497.5)
        let (px, py) = ((720.0 - 450.0) / 2.0, (1280.0 - 285.0) / 2.0);
        for row in 0..2usize {
            for col in 0..4usize {
                let k = row * 4 + col;
                let xml_cx = px + 15.0 + 105.0 * col as f32 + 105.0 / 2.0;
                // datah_006 行起点 y=25 / 150（行高 135，两行重叠 10px，按 XML 原值）
                let xml_cy = py + if row == 0 { 25.0 } else { 150.0 } + 135.0 / 2.0;
                let want_cx = panel_cx + (xml_cx - panel_cx) * s;
                let want_cy = panel_cy + (xml_cy - panel_cy) * s;
                let (x0, y0, x1, y1) = crate::ui::INGAME_BTNS[k];
                let got_cx = (x0 + x1) as f32 / 2.0;
                let got_cy = (y0 + y1) as f32 / 2.0;
                assert!((got_cx - want_cx).abs() <= 10.0,
                    "按钮 {} x 中心 {} 应≈ datah_006×1.5 = {}（±10 实测容差）", k, got_cx, want_cx);
                // 行中心：截图实测行位比纯模型高 ~21px（布局按实测），容差放宽到 25
                assert!((got_cy - want_cy).abs() <= 25.0,
                    "按钮 {} y 中心 {} 应≈ datah_006×1.5 = {}（±25 实测容差）", k, got_cy, want_cy);
            }
        }
    }
}

#[cfg(test)]
mod completeness_tests {
    //! ★ 2026-12-10 用户标准：「老版是完整的，你是显示不全的」→ 元素完整性可执行判据。
    //!   每条：子控件 ⊆ 面板、面板 ⊆ 屏幕(720×1280)、同级控件互不重叠。
    //!   突变（控件越界/重叠/面板出屏）→ FAIL。
    use crate::ui::*;

    fn inside(child: (i32, i32, i32, i32), panel: Rect) -> bool {
        child.0 >= panel.x && child.1 >= panel.y
            && child.2 <= panel.x + panel.w && child.3 <= panel.y + panel.h
    }
    fn on_screen(x0: i32, y0: i32, x1: i32, y1: i32) -> bool {
        x0 >= 0 && y0 >= 0 && x1 <= 720 && y1 <= 1280
    }
    fn no_overlap(a: (i32, i32, i32, i32), b: (i32, i32, i32, i32)) -> bool {
        a.2 <= b.0 || b.2 <= a.0 || a.3 <= b.1 || b.3 <= a.1
    }
    fn panel_ok(p: Rect, name: &str) {
        assert!(on_screen(p.x, p.y, p.x + p.w, p.y + p.h), "{} 面板必须完整在屏幕内", name);
    }
    fn children_ok(btn: &[(i32, i32, i32, i32)], p: Rect, name: &str) {
        for (i, &b) in btn.iter().enumerate() {
            assert!(inside(b, p), "{} 控件{} {:?} 越出面板 {:?}", name, i, b, p);
        }
        for i in 0..btn.len() {
            for j in i + 1..btn.len() {
                assert!(no_overlap(btn[i], btn[j]), "{} 控件 {} 与 {} 重叠", name, i, j);
            }
        }
    }

    #[test]
    fn all_popup_controls_fit_their_panels() {
        panel_ok(SETTINGS_PANEL, "GameSet");
        children_ok(&GAMESET_BTNS_ORIG, SETTINGS_PANEL, "GameSet");
        panel_ok(SETTINGS_PANEL_ORIG, "Settings");
        children_ok(&SETTINGS_BTNS_ORIG, SETTINGS_PANEL_ORIG, "Settings");
        panel_ok(SETTINGSHUB_PANEL, "SettingsHub");
        children_ok(&SETTINGSHUB_BTNS, SETTINGSHUB_PANEL, "SettingsHub");
        panel_ok(DIFFICULTY_PANEL, "Difficulty");
        children_ok(&DIFF_BTNS_ORIG, DIFFICULTY_PANEL, "Difficulty");
        // NewGame 面板 (22,404,675,472)（480 基准 ×1.5）
        let ng = Rect { x: 22, y: 404, w: 675, h: 472 };
        panel_ok(ng, "NewGame");
        children_ok(&NEWGAME_BTNS_ORIG, ng, "NewGame");
        // ExitConfirm 面板 (22,475,675,330)
        let ex = Rect { x: 22, y: 475, w: 675, h: 330 };
        panel_ok(ex, "ExitConfirm");
        assert!(inside((EXIT_BTN_QUIT.x, EXIT_BTN_QUIT.y, EXIT_BTN_QUIT.x + EXIT_BTN_QUIT.w, EXIT_BTN_QUIT.y + EXIT_BTN_QUIT.h), ex));
        assert!(inside((EXIT_BTN_STAY.x, EXIT_BTN_STAY.y, EXIT_BTN_STAY.x + EXIT_BTN_STAY.w, EXIT_BTN_STAY.y + EXIT_BTN_STAY.h), ex));
        // ☰ 菜单：8 按钮 ⊆ 面板且互不重叠
        let inm = Rect { x: crate::ui::token::ingame_menu::PANEL_RECT_720.0 as i32,
                         y: crate::ui::token::ingame_menu::PANEL_RECT_720.1 as i32,
                         w: crate::ui::token::ingame_menu::PANEL_RECT_720.2 as i32,
                         h: crate::ui::token::ingame_menu::PANEL_RECT_720.3 as i32 };
        panel_ok(inm, "IngameMenu");
        children_ok(&INGAME_BTNS, inm, "IngameMenu");
    }

    #[test]
    fn all_menu_buttons_on_screen_without_overlap() {
        let all = [MENU_BTN_HUMAN, MENU_BTN_TWOPLAYER, MENU_BTN_NET, MENU_BTN_LOCAL,
                   MENU_BTN_FOUR, MENU_BTN_HOUSE];
        for (i, r) in all.iter().enumerate() {
            assert!(on_screen(r.x, r.y, r.x + r.w, r.y + r.h), "主菜单按钮 {} 必须完整在屏幕内", i);
        }
        for i in 0..all.len() {
            for j in i + 1..all.len() {
                let (a, b) = (all[i], all[j]);
                assert!(no_overlap((a.x, a.y, a.x + a.w, a.y + a.h), (b.x, b.y, b.x + b.w, b.y + b.h)),
                    "主菜单按钮 {} 与 {} 重叠", i, j);
            }
        }
    }
}
