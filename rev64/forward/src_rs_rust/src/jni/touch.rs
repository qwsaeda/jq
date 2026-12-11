//! jni::touch — 触摸入口分发域（从 jni/android_impl.rs 拆出，ROUND_重构）。
//! OnTouch_inner：9 屏态匹配 + 图标命中 + cell 分发（翻棋/走子唯一入口的调用点）。
//! 导出 wrapper 在 jni/mod.rs（JNI 符号不变），仅 _inner 物理拆出。
use crate::jni::state_impl::*;
use crate::jni::fx::*;
use crate::jni::helpers::{jq_show_dialog, render_size};
use crate::{evt, ui};
use jni::objects::JClass;

/// ★ 2026-12-10 布局存档目录（与存档同 files/ 根，见 inner_fns 的路径约定）。
fn layouts_store() -> crate::save::LayoutStore {
    crate::save::LayoutStore::new(crate::setup::layouts_dir(std::path::Path::new(
        "/data/user/0/com.qwsaeda.junqirs/files")))
}
    #[allow(non_snake_case)] // 名称镜像 JNI 导出符号 Java_com_qwsaeda_App_OnTouch
    pub(crate) fn Java_com_qwsaeda_App_OnTouch_inner(
        env: *mut jni::sys::JNIEnv,
        _cls: JClass,
        me: jni::sys::jobject,
    )-> jni::sys::jboolean {
        let mut je = match unsafe { jni::JNIEnv::from_raw(env) } { Ok(e) => e, Err(_) => return 0 };
        let ev = unsafe { jni::objects::JObject::from_raw(me) };
        let action = je.call_method(&ev, "getAction", "()I", &[]).ok().and_then(|v| v.i().ok()).unwrap_or(-1);
        if action != 0 { return 0; } // 只处理 ACTION_DOWN
        let raw_x = je.call_method(&ev, "getX", "()F", &[]).ok().and_then(|v| v.f().ok()).unwrap_or(0.0);
        let raw_y = je.call_method(&ev, "getY", "()F", &[]).ok().and_then(|v| v.f().ok()).unwrap_or(0.0);
        // ★ 正向真值（与渲染严格对称）：统一走唯一 ViewTransform（720 基准等比+letterbox，
        //   与 C view_to_base / 渲染 to_view 同源）。逆变换得 720 基准，再 ×1.25 还原 900 系虚拟坐标，
        //   下面所有命中区常量（部分 720 基准 bx/by、部分 900 系 x/y）保持不变。
        //   删除旧的 raw*900/vw（非等比、无 letterbox，真机 20:9 触摸错位）。
        let (vw, vh) = render_size();
        let vt = crate::render::coord::ViewTransform::new(vw as i32, vh as i32);
        let (bx720, by720) = vt.to_base(raw_x, raw_y);
        let x = bx720 * crate::render::coord::VIRTUAL_900; // 900 系虚拟 x（命中常量口径）
        let y = by720 * crate::render::coord::VIRTUAL_900; // 900 系虚拟 y

        // ★ 审计 A8：按 ui.screen 屏态分发（菜单空白不消费 / 对局态选中→走子·翻棋 / AI 衔接）
        let screen = with_lock(|_st, u, _c| u.screen);
        crate::log::setprop("jq.touch_screen", &format!("{:?}", screen));
        match screen {
            ui::Screen::Menu => {
                // ★ 业务对齐：主菜单按钮命中（几何用原版 orig_menu.png 真值 720×1280 基准）
                //   MotionEvent 坐标是 view 实际尺寸（900×1600）→ 归一化到 720×1280
                let (bx, by) = (x * crate::render::coord::VIRTUAL_720, y * crate::render::coord::VIRTUAL_720);
                let hit = with_lock(|st, u, _c| {
                    if ui::MENU_BTN_HUMAN.contains(bx as i32, by as i32) {
                        u.begin_popup(st); u.menu_human(); // ★ UI-03: 进弹窗前快照 mode/cfg
                        Some("human")
                    } else if ui::MENU_BTN_TWOPLAYER.contains(bx as i32, by as i32) {
                        u.begin_popup(st); u.menu_two_player();
                        Some("two")

                    } else if ui::MENU_BTN_NET.contains(bx as i32, by as i32) {
                        Some("net")
                    } else if ui::MENU_BTN_LOCAL.contains(bx as i32, by as i32) {
                        Some("local")
                    } else if ui::MENU_BTN_FOUR.contains(bx as i32, by as i32) {
                        Some("four")
                    } else if ui::MENU_BTN_HOUSE.contains(bx as i32, by as i32) {
                        Some("house")
                    } else { None } // 菜单空白不消费（规格 §10.2 防穿透）
                });
                // ★ ROUND_06 D9-01 假按钮回归修复：4 个范围外按钮（联网/联机/四国/房子）
                //   此前只 setprop 无业务动作=画了点不动。按 SPEC_BUSINESS §4 reachable≠usable，
                //   弹【诚实边界对话框】明确"不在人机对战范围"，消除假按钮（锁外调 JNI，安全）。
                if let Some(ref which) = hit {
                    let boundary = match &**which {
                        "net" | "local" | "four" => Some(
                            ("功能边界", "当前为人机对战版本，联网/联机/四国功能未开放")),
                        "house" => Some(("官方信息", "军棋 · 人机对战版本")),
                        _ => None,
                    };
                    if let Some((title, text)) = boundary {
                        jq_show_dialog(&mut je, title, text);
                    }
                }
                if let Some(which) = hit {
                    crate::log::setprop("jq.menu_hit", which);
                    // ★ 音频路由落地（原版 sound.xml Ui SoundSet + BtnSound 开关）：
                    //   菜单按钮点击播 Ui 音效，受 btn_sound_on 控制 + sound_on 总静音。
                    //   原版 sound.xml 列 Click/Close/Pop，但 SPAK 解包无 click.wav（仅 close/pop），
                    //   用已内嵌的 pop（弹窗/按钮音，语义最近）替代，不臆造缺失资源。
                    //   锁内快读状态 → 锁外播 JNI（严禁持 GAME 锁调 JNI 阻塞渲染线程）。
                    let ui_sfx = with_lock(|_st, u, _c| (u.btn_sound_on, u.sound_on, u.volume));
                    if ui_sfx.0 && ui_sfx.1 {
                        let _ = crate::sfx::play(&mut je, &ev, "pop", ui_sfx.2);
                        if je.exception_check().unwrap_or(false) { let _ = je.exception_clear(); }
                    }
                    return 1;
                }
                return 0;
            }
            ui::Screen::Difficulty => {
                // 难度弹窗：8 按钮（level 1-4 × mode 布局/翻棋）→ 开局
                crate::log::setprop("jq.diff_enter", &format!("{}_{}", x as i32, y as i32));
                let (bx, by) = (x * crate::render::coord::VIRTUAL_720, y * crate::render::coord::VIRTUAL_720);
                let hit = with_lock(|st, u, _c| {
                    if let Some((lv, md)) = ui::difficulty_hit(bx as i32, by as i32, &ui::DIFFICULTY_PANEL) {
                        // ★ 2026-12-10 明棋（md==0）→ 先布阵（datah_101），出征后再开局；
                        //   暗棋随机布局 → 直接开局。level 记住，出征时用。
                        if md == 0 {
                            u.level = lv;
                            u.setup_vs_ai = true;
                            u.begin_popup(st); // 与两人流程对称（嵌套时保留栈底快照）
                            u.setup = crate::setup::Setup::default_layout();
                            u.set_screen(ui::Screen::Setup);
                            return Some((lv, md, false));
                        }
                        u.difficulty_select(lv, md, st);
                        // ★ F5 修：难度弹窗（人机入口）选定后确保 vs_ai=1，AI 必介入
                        u.vs_ai = true;
                        Some((lv, md, true))
                    } else { None }
                });
                if let Some((lv, md, started)) = hit {
                    if started {
                        with_lock(|_st, u, _c| u.set_selected(None)); // ★ P1: 换局清残留选中
                        reset_replay(); // ★ F2 新局重建复盘记录器
                    }
                    crate::log::setprop("jq.difficulty", &format!("{}_{}", lv, md));
                    return 1;
                }
                // ★ UI-10: 面板外=取消回主菜单（原 return 0 无动作，用户只能选难度才能离开）
                with_lock(|st, u, _c| u.cancel_popup(st));
                crate::log::setprop("jq.diff_cancel", "1");
                return 1;
            }
            ui::Screen::Layout => {
                // ★ 2026-12-10 datah_020：面板 400×535 居中 @(160,372.5)
                //   列表 (180,447)-(540,812) 行高 32；按钮 y827-887：
                //   保存(175-260)/载入(270-355，占原「改名」槽)/删除(365-450)/关闭(460-545)。
                let (bx, by) = (x * crate::render::coord::VIRTUAL_720, y * crate::render::coord::VIRTUAL_720);
                let store = layouts_store();
                if (447.0..=812.0).contains(&by) && (180.0..=540.0).contains(&bx) {
                    with_lock(|_st, u, _c| {
                        let row = ((by - 447.0) / 32.0) as usize;
                        if row < u.layout_list.len() { u.layout_sel = Some(row); }
                    });
                    return 1;
                }
                if (827.0..=887.0).contains(&by) {
                    let act = if (175.0..=260.0).contains(&bx) { 0 }
                        else if (270.0..=355.0).contains(&bx) { 1 }
                        else if (365.0..=450.0).contains(&bx) { 2 }
                        else if (460.0..=545.0).contains(&bx) { 3 } else { 9 };
                    match act {
                        0 => { // 保存：覆盖选中，否则自动新名
                            let (name, lay) = with_lock(|_st, u, _c| (
                                u.layout_sel.and_then(|i| u.layout_list.get(i).cloned())
                                    .unwrap_or_else(|| crate::setup::next_layout_name(&u.layout_list)),
                                u.setup.to_layout30()));
                            let ok = store.save(&name, &lay).is_ok();
                            crate::log::setprop("jq.layout_act", if ok { "save" } else { "save_fail" });
                        }
                        1 => { // 载入：选中 → 布阵
                            let sel = with_lock(|_st, u, _c| u.layout_sel.and_then(|i| u.layout_list.get(i).cloned()));
                            if let Some(name) = sel {
                                if let Ok(lay) = store.load(&name) {
                                    with_lock(|st, u, _c| { u.setup = crate::setup::Setup::from_layout30(&lay); u.cancel_popup(st); });
                                    crate::log::setprop("jq.layout_act", "load");
                                    return 1;
                                }
                            }
                            crate::log::setprop("jq.layout_act", "load_fail");
                        }
                        2 => { // 删除
                            let sel = with_lock(|_st, u, _c| u.layout_sel.and_then(|i| u.layout_list.get(i).cloned()));
                            if let Some(name) = sel {
                                let ok = store.delete(&name).is_ok();
                                crate::log::setprop("jq.layout_act", if ok { "delete" } else { "delete_fail" });
                            }
                        }
                        3 => { // 关闭
                            with_lock(|st, u, _c| u.cancel_popup(st));
                            crate::log::setprop("jq.layout_act", "close");
                            return 1;
                        }
                        _ => {}
                    }
                    // 刷新列表
                    let list = store.list();
                    with_lock(|_st, u, _c| {
                        u.layout_list = list;
                        if u.layout_sel.map(|i| i >= u.layout_list.len()).unwrap_or(false) { u.layout_sel = None; }
                    });
                    return 1;
                }
                return 1;
            }
            ui::Screen::Setup => {
                // ★ 2026-12-10 datah_101：按钮条 460×60@(10,705)，4 Button 84×60
                //   x=10/104/198/292/386。本轮实现 出征(1)/取消(2)/返回(3)；布局(0) 未实现。
                //   棋盘格：点两格 = 交换（与 ui::setup::Setup::tap 同义，选中态经 FX_SEL 高亮）。
                let (bx, by) = (x * crate::render::coord::VIRTUAL_720, y * crate::render::coord::VIRTUAL_720);
                if (705.0..=765.0).contains(&by) && bx >= 10.0 && bx <= 470.0 {
                    // 原版 x：出征 104-188 / 取消 198-282 / 返回 386-470（布局 10-94 未实现）
                    let btn = if (104.0..=188.0).contains(&bx) { 1 }
                        else if (198.0..=282.0).contains(&bx) { 2 }
                        else if (386.0..=470.0).contains(&bx) { 3 }
                        else { 0 };
                    match btn {
                        1 => { // 出征：校验通过才开局
                            let started = with_lock(|st, u, c| {
                                if u.setup.validate().is_some() {
                                    return false;
                                }
                                *st = u.setup.to_state();
                                // 人机来源：AI 介入（明棋 ai_side=RED 已由 to_state 设定）
                                u.vs_ai = u.setup_vs_ai;
                                u.newgame_confirm(st);
                                *c = evt::EventCounter::new();
                                true
                            });
                            if started {
                                reset_replay();
                                crate::log::setprop("jq.setup_act", "ready");
                            } else {
                                crate::log::setprop("jq.setup_act", "invalid");
                            }
                        }
                        2 => { with_lock(|_st, u, _c| u.setup.reset()); crate::log::setprop("jq.setup_act", "reset"); }
                        3 => { with_lock(|st, u, _c| u.cancel_popup(st)); crate::log::setprop("jq.setup_act", "back"); }
                        0 => { // 布局 → datah_020 布局管理
                            let list = layouts_store().list();
                            with_lock(|st, u, _c| {
                                u.begin_popup(st);
                                u.layout_list = list;
                                u.layout_sel = None;
                                u.set_screen(ui::Screen::Layout);
                            });
                            crate::log::setprop("jq.setup_act", "layout");
                        }
                        _ => { crate::log::setprop("jq.setup_act", "unimpl"); }
                    }
                    return 1;
                }
                if let Some(cell) = crate::render::coord::cell_from_base(bx, by) {
                    if cell / 5 <= 5 { // 己方半场（State rows 0-5 = 蓝方）
                        with_lock(|_st, u, _c| { u.setup.tap(cell); });
                    }
                    return 1;
                }
                return 0;
            }
            ui::Screen::NewGame => {
                // ★ 原版 datah_062 真值按钮：0=确定 1=取消 2=明棋 3=暗棋（画=点同源）
                //   MotionEvent view 900×1600 → 720×1280 基准（与绘制 sx/sy 同源）
                let (bx, by) = (x * crate::render::coord::VIRTUAL_720, y * crate::render::coord::VIRTUAL_720);
                match ui::newgame_btn_hit(bx, by) {
                    Some(2) => { // 明棋
                        with_lock(|st, _u, _c| { st.mode = 0; });
                        crate::log::setprop("jq.ingame_act", "newgame_mode0");
                    }
                    Some(3) => { // 暗棋
                        with_lock(|st, _u, _c| { st.mode = 1; });
                        crate::log::setprop("jq.ingame_act", "newgame_mode1");
                    }
                    Some(0) => { // 确定 → 开局（明棋先布阵 datah_101；暗棋随机直接开局）
                        let to_setup = with_lock(|st, u, c| {
                            let mode = st.mode;
                            if mode == 0 {
                                // ★ 2026-12-10 明棋：进入布阵编辑（己方半场可调），出征后再开局。
                                u.begin_popup(st);
                                u.setup_vs_ai = false;
                                u.setup = crate::setup::Setup::default_layout();
                                u.set_screen(ui::Screen::Setup);
                                false
                            } else {
                                u.difficulty_select(u.level, mode, st);
                                u.vs_ai = false;
                                // ★ ROUND_52d：新局统计清零（见历史注释）
                                *c = evt::EventCounter::new();
                                true
                            }
                        });
                        if to_setup {
                            with_lock(|_st, u, _c| u.set_selected(None));
                            reset_replay();
                        }
                        crate::log::setprop("jq.ingame_act", if to_setup { "newgame_confirm" } else { "setup_enter" });
                    }
                    Some(1) | None => { // 取消 / 面板外 → 恢复 mode 快照
                        with_lock(|st, u, _c| u.cancel_popup(st));
                        crate::log::setprop("jq.ingame_act", "newgame_cancel");
                    }
                    // ★ ROUND_15 D1-N1：去掉可触发的 unreachable!()——异常按钮 index
                    //   （触摸命中区越界/未来新增按钮未接）不应 panic 跨 FFI 导致进程 abort。
                    _ => { crate::log::setprop("jq.ingame_act", "unknown_btn"); }
                }
                return 1;
            }
            ui::Screen::ExitConfirm => {
                // ★ 原版 datah_025 真值（720 基准）；MotionEvent view 900×1600 → ×0.8
                //   退出确认按按钮分派（确定=退出→Menu / 取消=继续→Game），面板外=继续（保守不退出）
                let (bx, by) = (x * crate::render::coord::VIRTUAL_720, y * crate::render::coord::VIRTUAL_720);
                match ui::exit_btn_hit(bx, by) {
                    Some(true) => { // 退出 → 回主菜单
                        with_lock(|_st, u, _c| u.exit_confirm(true));
                        crate::log::setprop("jq.exit_act", "quit");
                    }
                    Some(false) | None => { // 继续 / 面板外 → 回对局
                        with_lock(|_st, u, _c| u.exit_confirm(false));
                        crate::log::setprop("jq.exit_act", "stay");
                    }
                }
                return 1;
            }
            ui::Screen::IngameMenu => {
                // ★ 游戏内菜单 8 按钮（原版几何）；点按钮→动作，点外→关菜单回对局
                let (bx, by) = (x * crate::render::coord::VIRTUAL_720, y * crate::render::coord::VIRTUAL_720); // view 900×1600 → 720×1280 基准
                let hit = ui::ingame_hit(bx as i32, by as i32);
                match hit {
                    Some(0) => { // 重新开始
                        with_lock(|st, u, c| {
                            u.restart(st);
                            // ★ ROUND_52d：重开统计清零——restart 内 reset_for_new_game 清
                            //   undo/选中/缓冲/MOVE_ANIM，但 cnt 在 Game 内；重开=新局，统计从零计。
                            *c = evt::EventCounter::new();
                        }); reset_replay(); // restart 内 set_screen(Game) 已清选中
                        clear_fx_atoms(); // ★ ROUND_52d：重开清 G_FX_* 事件打点（旧局光圈/翻棋残留）
                        crate::log::setprop("jq.ingame_act", "restart");
                    }
                    Some(1) => { // 悔棋（真执行）
                        // ★ RSAVE-001：悔棋同步回滚复盘记录（棋盘退/replay 没退 → seq 重复）
                        // ★ ROUND_13 D9-N1：终局 stage=Over 下 ↩ 无守卫会 undo_restore 把 stage
                        //   恢复成 Play「反终局」（违反 SPEC §10.2 终局无 undo 出口）。先判终局。
                        let over = with_game(|g| g.state.stage == crate::state::Stage::Over);
                        let ok = if over {
                            false
                        } else {
                            with_game(|g| {
                                let (ok, rp_cur) = g.ui.undo_with_rp(&mut g.state);
                                if ok { if let Some(cur) = rp_cur { g.rp.cur_set(cur); g.rp.truncate_to(cur); } }
                                ok
                            })
                        };
                        if ok { clear_fx_atoms(); } // ★ ROUND_52d：悔棋成功清 G_FX_*（被撤销走子光圈/翻棋残留）
                        with_lock(|_st, u, _c| u.set_selected(None));
                        crate::log::setprop("jq.ingame_act", if ok { "undo_ok" } else { "undo_empty" });
                    }
                    Some(7) => { // 退出程序
                        // ★ F6 修：begin_popup 快照 → 取消退出回 IngameMenu（非直接 Game）
                        with_lock(|st, u, _c| { u.begin_popup(st); u.set_screen(ui::Screen::ExitConfirm); });
                        crate::log::setprop("jq.ingame_act", "exit");
                    }
                    Some(2) => { // 电脑变着：电脑替当前回合方走一着（原版业务，非难度弹窗）
                        // ★ 2026-12-11：旧实现打开难度弹窗（选难度会直接重开一局，丢当前局）=
                        //   业务错。原版语义（C 时代已实测口径）：ai_pick 当前回合方走子。
                        //   复用 OnTimer 同一条应着路径：临时把当前方视为 AI 方 → run_ai_reply(true)，
                        //   走完恢复 vs_ai/ai_side（事件/复盘/守恒全走同一实现）。
                        let playable = with_lock(|st, _u, _c| st.stage == crate::state::Stage::Play);
                        if playable {
                            let (old_vs_ai, old_ai_side) = with_lock(|st, u, _c| {
                                let old = (u.vs_ai, st.ai_side);
                                u.vs_ai = true;
                                st.ai_side = st.turn;
                                old
                            });
                            let (ai_ev, sound_on) = crate::jni::gameplay::run_ai_reply(true);
                            with_lock(|st, u, _c| {
                                u.vs_ai = old_vs_ai;
                                st.ai_side = old_ai_side;
                                u.set_screen(ui::Screen::Game);
                            });
                            if sound_on {
                                crate::jni::helpers::play_sfx_with_env(env, sound_on, ai_ev);
                            }
                        } else {
                            with_lock(|_st, u, _c| u.set_screen(ui::Screen::Game));
                        }
                        crate::log::setprop("jq.ingame_act", "ai_move");
                    }
                    Some(3) => { // 游戏规则 → datah_079 规则正文屏
                        // ★ 2026-12-09 入口对齐 datah_006「Rule=游戏规则」/ datah_079「Title=游戏规则」：
                        //   旧版此项目打开的是 4 开关面板（datah_012），与菜单项名不符。
                        with_lock(|st, u, _c| { u.begin_popup(st); u.rules_page = 0; u.set_screen(ui::Screen::GameRules); });
                        crate::log::setprop("jq.ingame_act", "rules");
                    }
                    Some(4) => { // 功能设置 → 原版设置 hub（datah_003：图像/声音/游戏设置）
                        with_lock(|st, u, _c| u.open_settings_hub(st));
                        crate::log::setprop("jq.ingame_act", "settings_hub");
                    }
                    Some(5) => { // 战况统计 → Stats 屏（F3：事件计数可视化）
                        // ★ ROUND_12 D9-N1：Stats 是覆盖性屏态，补 begin_popup 快照——
                        //   否则 BACK 经 cancel_popup 读陈旧 cfg_snap → 用户规则开关设置静默回滚。
                        with_lock(|st, u, _c| { u.begin_popup(st); u.set_screen(ui::Screen::Stats); });
                        // 精确数值同时写属性（判据可读）
                        with_game(|g| crate::log::setprop("jq.stats", &format!("{}:{}:{}:{}:{}:{}:{} t{}",
                            g.cnt.by_code[0], g.cnt.by_code[1], g.cnt.by_code[2], g.cnt.by_code[3],
                            g.cnt.by_code[4], g.cnt.by_code[5], g.cnt.by_code[6], g.cnt.total)));
                        crate::log::setprop("jq.ingame_act", "stats");
                    }
                    Some(6) => { // 软件信息 → Java AlertDialog（复用 C jq_show_dialog 路径）
                        // ★ F-04：btn6「软件信息」原落在通配 Some(i) 仅 setprop=点不动。
                        //   调 App.showInfo 弹原生对话框（不新增 Screen 变体、不改 Java 文件）；
                        //   Java 弹窗模态，确定后仍回 IngameMenu，原生屏态不变。
                        jq_show_dialog(&mut je,
                            "软件信息",
                            "新军棋（com.qwsaeda.junqirs）\n版本 1.6.8 · 64 位正向重写版\n范围：人机对战；联网/蓝牙/四国/账号未实现（诚实边界）");
                        crate::log::setprop("jq.ingame_act", "about");
                    }
                    Some(i) => { crate::log::setprop("jq.ingame_act", &format!("btn{}", i)); }
                    None => { // 面板外→关菜单
                        with_lock(|_s, u, _c| { u.set_screen(ui::Screen::Game); });
                        crate::log::setprop("jq.ingame_act", "close");
                    }
                }
                return 1;
            }
            ui::Screen::GameRules => {
                // ★ 2026-12-09 datah_079：Ok (130,535)-(310,595) 局部 + 面板 (140,365)
                //   → 绝对 (270,900)-(450,960)；正文区 (170,445)-(550,880) → 点=下一页（循环）。
                let (bx, by) = (x * crate::render::coord::VIRTUAL_720, y * crate::render::coord::VIRTUAL_720);
                if (270.0..=450.0).contains(&bx) && (900.0..=960.0).contains(&by) {
                    with_lock(|st, u, _c| { u.cancel_popup(st); u.rules_page = 0; });
                    crate::log::setprop("jq.rules_act", "ok");
                } else if (170.0..=550.0).contains(&bx) && (445.0..=880.0).contains(&by) {
                    with_lock(|st, u, _c| {
                        u.rules_page = crate::ui::rules_next_page(st.mode == crate::state::MODE_FLIP, u.rules_page);
                    });
                    crate::log::setprop("jq.rules_act", "page");
                }
                return 1;
            }
            ui::Screen::SettingsHub => {
                // ★ 2026-12-11 datah_003：图像设置/声音设置/游戏设置 三按钮。
                let (bx, by) = (x * crate::render::coord::VIRTUAL_720, y * crate::render::coord::VIRTUAL_720);
                match ui::settingshub_hit(bx as i32, by as i32) {
                    Some(0) => { with_lock(|_st, u, _c| u.hub_open_child(ui::Screen::ImageSet)); crate::log::setprop("jq.popup_act", "image"); }
                    Some(1) => { with_lock(|_st, u, _c| u.hub_open_child(ui::Screen::Settings)); crate::log::setprop("jq.popup_act", "sound"); }
                    Some(2) => { with_lock(|_st, u, _c| u.hub_open_child(ui::Screen::GameSet)); crate::log::setprop("jq.popup_act", "gameset"); }
                    _ => { with_lock(|st, u, _c| u.cancel_popup(st)); crate::log::setprop("jq.popup_act", "cancel"); }
                }
                return 1;
            }
            ui::Screen::ImageSet => {
                // ★ 2026-12-11 datah_008：界面动画/棋子动画/夜间模式 + 确定/取消（几何同 datah_001）。
                let (bx, by) = (x * crate::render::coord::VIRTUAL_720, y * crate::render::coord::VIRTUAL_720);
                match ui::settings_btn_hit(bx, by, false) {
                    None => { with_lock(|st, u, _c| { u.cancel_popup(st); u.hub_child_return(); }); crate::log::setprop("jq.popup_act", "cancel"); }
                    Some(4) => { with_lock(|_st, u, _c| { u.hub_child_return(); }); crate::log::setprop("jq.popup_act", "confirm"); }
                    Some(5) => { with_lock(|st, u, _c| { u.cancel_popup(st); u.hub_child_return(); }); crate::log::setprop("jq.popup_act", "cancel"); }
                    Some(idx) => {
                        with_lock(|_st, u, _c| match idx {
                            0 => u.anim_trans = !u.anim_trans,
                            1 => u.piece_anim = !u.piece_anim,
                            _ => u.night_mode = !u.night_mode,
                        });
                        crate::log::setprop("jq.popup_act", &format!("img{}_toggle", idx));
                    }
                }
                return 1;
            }
            ui::Screen::GameSet | ui::Screen::Settings => {
                // ★ 原版真值：GameSet=datah_012 / Settings=datah_001；MotionEvent 900×1600 → ×0.8 转 720 基准
                let is_gameset = screen == ui::Screen::GameSet;
                let (bx, by) = (x * crate::render::coord::VIRTUAL_720, y * crate::render::coord::VIRTUAL_720);
                match ui::settings_btn_hit(bx, by, is_gameset) {
                    None => {
                        with_lock(|st, u, _c| { u.cancel_popup(st); u.hub_child_return(); });
                        crate::log::setprop("jq.popup_act", "cancel");
                    }
                    Some(4) => { // 确定（GameSet 回对局 / Settings 回原屏；hub 子窗回 hub）
                        with_lock(|st, u, _c| {
                            if is_gameset { u.gameset_confirm(st); } else { u.settings_confirm(st); }
                            u.hub_child_return();
                        });
                        crate::log::setprop("jq.popup_act", "confirm");
                    }
                    Some(5) => { // 取消
                        with_lock(|st, u, _c| { u.cancel_popup(st); u.hub_child_return(); });
                        crate::log::setprop("jq.popup_act", "cancel");
                    }
                    Some(idx) => { // 开关（0-3 GameSet cfg / 0-2 Settings 声音三控件）
                        if is_gameset && idx < 4 {
                            with_lock(|st, _u, _c| { st.cfg[idx as usize] = if st.cfg[idx as usize] == 1 { 0 } else { 1 }; });
                            crate::log::setprop("jq.popup_act", &format!("cfg{}_toggle", idx));
                        } else if !is_gameset {
                            // ★ RJNI-004：原版 datah_001 声音设置三控件（Sound/BtnSound/Volume）
                            //   此前只有 idx0 生效，idx1/2 是"画了点不动的假按钮"。
                            //   原版 .rodata 实证 SoundMgr/SoundConfig/BtnSound/AudioManager 三配置独立。
                            match idx {
                                0 => {
                                    with_lock(|_st, u, _c| { u.sound_on = !u.sound_on; });
                                    crate::log::setprop("jq.popup_act", "sound_toggle");
                                }
                                1 => {
                                    with_lock(|_st, u, _c| { u.btn_sound_on = !u.btn_sound_on; });
                                    crate::log::setprop("jq.popup_act", "btnsound_toggle");
                                }
                                2 => {
                                    // ★ 2026-12-09：按点击位置设定音量（原版 Slider 语义：
                                    //   点哪就是哪），旧实现每次 +10 循环与滑轨视觉位置不符。
                                    //   映射与绘制同源：ui::btn_hit::slider_vol_from_x。
                                    let (x0, y0, x1, y1) = crate::ui::SETTINGS_BTNS_ORIG[2];
                                    let v = with_lock(|_st, u, _c| {
                                        u.volume = crate::ui::slider_vol_from_x(
                                            x0 as f32, x1 as f32, (y1 - y0) as f32, bx);
                                        u.volume
                                    });
                                    let _ = (y0, y1);
                                    crate::log::setprop("jq.popup_act", &format!("volume_{}", v));
                                }
                                _ => {}
                            }
                        }
                    }
                }
                return 1;
            }
            ui::Screen::Replay => {
                // ★ 轮10 datah_107 真值：控制条 460×60@(10,705) 720基准，5按钮各84×60
                //   x=10/104/198/292/386 y=705-765 → view(900系)×1.25。命中→对应动作。
                let (bx, by) = (x * crate::render::coord::VIRTUAL_720, y * crate::render::coord::VIRTUAL_720);
                // ★ 2026-12-09 datah_111 复盘进度滑轨 (75,20,445,48)@(10,635) → 绝对 (85,655)-(530,703)：
                //   点哪跳到哪（与绘制同一映射 slider_vol_from_x / slider_thumb_cx 互逆）。
                if (655.0..=703.0).contains(&by) && (85.0..=530.0).contains(&bx) {
                    let pct = crate::ui::slider_vol_from_x(85.0, 530.0, 48.0, bx);
                    let (_ok, label) = with_game(|g| {
                        let count = g.rp.count();
                        let target = (((count as f32) * (pct as f32 / 100.0)).round() as usize).min(count);
                        let old = g.rp.cur();
                        g.rp.cur_set(target);
                        let ok = g.rp.rewind_to(&mut g.state, target);
                        if !ok { g.rp.cur_set(old); } // 失败回滚游标（与回退/前进同口径）
                        (ok, if ok { "seek" } else { "seek_fail" })
                    });
                    crate::log::setprop("jq.replay_act", label);
                    return 1;
                }
                let btn = if by >= 705.0 && by <= 765.0 {
                    [10.0f32, 104.0, 198.0, 292.0, 386.0].iter().position(|&x0| bx >= x0 && bx <= x0 + 84.0)
                } else { None };
                if let Some(btn) = btn {
                    match btn {
                        0 => { // 菜单：返回游戏内菜单
                            // ★ ROUND_07 D9-N3：离开复盘必须恢复实时局面——否则复盘回退的历史步带入后续走子
                            restore_live_and_reset_rp();
                            with_lock(|_s, u, _c| { u.set_screen(ui::Screen::IngameMenu); });
                            crate::log::setprop("jq.replay_act", "menu");
                        }
                        1 | 2 | 3 => { // 回退/前进/跳转（ROUND_08 D9-N1：rewind 失败回滚游标）
                            let (_ok, label) = with_game(|g| {
                                let old = g.rp.cur();
                                let target = match btn {
                                    1 => old.saturating_sub(1),
                                    2 => (old + 1).min(g.rp.count()),
                                    _ => g.rp.count(),
                                };
                                g.rp.cur_set(target);
                                let ok = g.rp.rewind_to(&mut g.state, target);
                                if !ok { g.rp.cur_set(old); } // 失败回滚游标，保持棋盘/游标一致
                                let label = match btn { 1 => if ok { "prev" } else { "prev_fail" },
                                                        2 => if ok { "next" } else { "next_fail" },
                                                        _ => if ok { "jump_end" } else { "jump_fail" } };
                                (ok, label)
                            });
                            crate::log::setprop("jq.replay_act", label);
                        }
                        _ => { // 返回对局：恢复实时终局局面（ROUND_07 复用统一 helper）
                            let restored = restore_live_and_reset_rp();
                            with_lock(|_s, u, _c| { u.set_screen(ui::Screen::Game); });
                            // ★ ROUND_12 D10-N1：标签语义修正——restored=true 才是"恢复了实时局面"，
                            //   旧版 `if restored {"back"} else {"back_restored"}` 语义反转误导诊断。
                            crate::log::setprop("jq.replay_act", if restored { "back_restored" } else { "back" });
                        }
                    }
                    return 1;
                }
                return 0;
            }
            ui::Screen::Stats => {
                // ★ 2026-12-11：datah_050 ×1.5 → 3 按钮 x82.5-247.5/277.5-442.5/472.5-637.5，y797.5-887.5。
                let bx = x * crate::render::coord::VIRTUAL_720; let by = y * crate::render::coord::VIRTUAL_720;
                let in_btn = |x0: f32, x1: f32| bx >= x0 && bx <= x1 && by >= 797.5 && by <= 887.5;
                if in_btn(82.5, 247.5) { // 复盘 → Replay 屏
                    save_live_state(); // ★ F-09：进复盘统一存实时局面（原仅此入口内联保存）
                    // ★ ROUND_12 D9-N1：Stats→Replay 补 begin_popup 快照（与 Game→Replay 入口一致）——
                    //   必须在 rewind 之前快照（rewind 会改 g.state），否则 cfg_snap 取自历史态 →
                    //   BACK 经 cancel_popup 用陈旧 cfg_snap → 规则开关回滚。
                    with_game(|g| {
                        g.ui.begin_popup(&g.state);
                        let cur = g.rp.count();
                        g.rp.rewind_to(&mut g.state, cur);
                        g.ui.set_screen(crate::ui::Screen::Replay);
                    });
                    crate::log::setprop("jq.stats_act", "replay");
                } else if in_btn(277.5, 442.5) { // 删除 → 清复盘记录（诚实：无删除存档，仅清本局复盘）
                    with_game(|g| { g.rp = crate::save::Replay::new(&g.state); });
                    crate::log::setprop("jq.stats_act", "delete");
                } else { // 返回 / 面板外 → 回 ☰
                    with_lock(|_s, u, _c| { u.set_screen(ui::Screen::IngameMenu); });
                    crate::log::setprop("jq.stats_act", "back");
                }
                return 1;
            }
            ui::Screen::Game => {
                // ★ 2026-12-11：终局弹窗 = 原版 datah_078（新局/复盘/关闭），
                //   按钮绝对 rect（720 基准）= 面板(135,530) + XML 控件 rect。
                let over = with_lock(|st, _u, _c| st.stage == crate::state::Stage::Over);
                if over {
                    let in_rect = |x0: f32, y0: f32, x1: f32, y1: f32|
                        bx720 >= x0 && bx720 <= x1 && by720 >= y0 && by720 <= y1;
                    if in_rect(160.0, 665.0, 280.0, 725.0) { // 新局
                        with_lock(|st, u, _c| u.restart(st)); reset_replay();
                        clear_fx_atoms();
                        crate::log::setprop("jq.ingame_act", "restart");
                        return 1;
                    }
                    if in_rect(300.0, 665.0, 420.0, 725.0) { // 复盘
                        let has = with_game(|g| g.rp.count() > 0);
                        if has {
                            save_live_state();
                            with_lock(|st, u, _c| { u.begin_popup(st); });
                            with_game(|g| {
                                let cur = g.rp.count(); g.rp.rewind_to(&mut g.state, cur);
                            });
                            with_lock(|_s, u, _c| { u.set_screen(ui::Screen::Replay); });
                            crate::log::setprop("jq.replay_act", "enter");
                            return 1;
                        }
                    }
                    if in_rect(440.0, 665.0, 560.0, 725.0) { // 关闭 → 回 ☰ 菜单
                        save_live_state();
                        with_lock(|st, u, _c| { u.begin_popup(st); u.set_screen(ui::Screen::IngameMenu); });
                        crate::log::setprop("jq.ingame_act", "close_over");
                        return 1;
                    }
                }
                // ★ 正向真值：图标命中用原版截图实测的 720 基准中心（与渲染 base_rect 严格同一常量），
                //   ☰(217.6,699.2) ↩(500,698.4)，半径35。用 ViewTransform 逆变换 bx720/by720 判命中。
                // ★ 自主设计：命中半径用 coord.rs 公共常量 ICON_R，与渲染同源
                let r_icon = crate::render::coord::ICON_R;
                let in_icon = |cx: f32, cy: f32| (bx720 - cx).abs() <= r_icon && (by720 - cy).abs() <= r_icon;
                if in_icon(crate::render::coord::ICON_CENTERS_720[0].0, crate::render::coord::ICON_CENTERS_720[0].1) { // ☰ 游戏内菜单
                    save_live_state(); // ★ F-09：进覆盖性屏态前统一存实时局面
                    // ★ ROUND_07 D9-N1 修复：补 begin_popup 快照 screen_snap=Game——
                    //   否则新局后 screen_snap 停留默认 Menu，BACK 经 cancel_popup 回 Menu 丢局。
                    with_lock(|st, u, _c| { u.begin_popup(st); u.set_screen(ui::Screen::IngameMenu); });
                    crate::log::setprop("jq.game_icon", "menu");
                    return 1;
                } else if in_icon(crate::render::coord::ICON_CENTERS_720[1].0, crate::render::coord::ICON_CENTERS_720[1].1) { // ↩ 悔棋（真执行）
                    // ★ RSAVE-001：悔棋同步回滚复盘（与菜单悔棋同路径）
                    let ok = with_game(|g| {
                        let (ok, rp_cur) = g.ui.undo_with_rp(&mut g.state);
                        if ok { if let Some(cur) = rp_cur { g.rp.cur_set(cur); g.rp.truncate_to(cur); } }
                        ok
                    });
                    if ok { clear_fx_atoms(); } // ★ ROUND_52d：↩ 悔棋成功清 G_FX_*（被撤销走子残留）
                    with_lock(|_st, u, _c| u.set_selected(None));
                    crate::log::setprop("jq.game_icon", if ok { "undo_ok" } else { "undo_empty" });
                    return 1;
                }
                // ★ 用真实 view 尺寸（不再是硬编码 900×1600），view_to_cell 内部走 coord 统一变换
                let cell = match crate::render::view_to_cell(raw_x as i32, raw_y as i32, vw as i32, vh as i32) {
                    Some(c) => c,
                    None => return 0,
                };
                crate::log::setprop("jq.touch", &format!("cell{}", cell));
                // ★ ROUND_19 D9-N2 修复：人机对战 AI 回合（turn=RED）玩家不得抢翻/选子——
                //   旧版 can_flip/can_sel 全用 st.turn，turn=RED 时玩家能翻红子、选 AI 的子 →
                //   定色被抢、回合错乱（用户"翻棋没反应/对手能翻我不能"根因之一）。
                //   两人热座（vs_ai=0）无此门，双方轮流操作。
                let ai_turn = with_lock(|st, u, _c| crate::ai::ai_enabled(st, u.vs_ai));
                if ai_turn {
                    // ★ 2026-11-25 用户实锤"我点的子没反应，另一格金黄的自己翻了"根治：
                    //   旧实现在这里 return 1 把玩家输入【丢弃】，只留一句日志——AI 的 500ms
                    //   延迟窗口内玩家每次连点都被吞，随后只看到 AI 自己翻子（红方棋子是金黄色）。
                    //   改为：输入存入 Ui::pending_cell（自有字段，屏态切换即清）+ 催办 AI 立即应着；
                    //   OnTimer 里 AI 落子后回合回到我方，用同一个 apply_player_cell() 兑现。
                    //   不变量：**玩家输入永不丢弃**，只是延到我方回合执行。
                    with_lock(|_st, u, _c| u.set_pending(Some(cell)));
                    ai_force_due();
                    crate::log::setprop("jq.touch", &format!("cell{}(queued,ai_catchup)", cell));
                    return 1;
                }
                // ★ 2026-11-25 架构级重写（用户"翻棋是没有选中状态"/"修补非架构"指正）：
                //   把【翻棋】与【走子】拆成两条独立、互不耦合的路径——
                //   ① 翻棋 = 无状态动作：暗棋模式单击未翻子即翻，完全不读/写选中态（G_SEL）。
                //      旧实现把翻棋伪装成"选中态 from==cell 的二次点击"，残留选中格会让下次
                //      点击被误解为 from→cell 走子 → "翻A亮B"反复不稳（根因=两动作耦合）。
                //   ② 走子 = 两步选中态机（仅已翻明子）：首次点选中、二次点走子。
                //   两路径在入口按 can_flip 一次性分派，互不串扰。
                return super::gameplay::apply_player_cell(env, cell);
            }
        } // 9 屏态全覆盖（无兜底：新增屏态时编译期强制接线，防 NewGame 卡死漏接复发）
    }
