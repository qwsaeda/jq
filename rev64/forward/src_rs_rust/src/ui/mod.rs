//! ui — 人机对战 UI 状态机（规格 §10，对齐 C ui_menu.h 核心屏态）
//!
//! 范围 = 人机对战核心屏态（砍掉蓝牙/四国/联网/账号）：
//!   MENU / GAME / INGAME_MENU / DIFFICULTY / NEWGAME / GAMESET / SETTINGS / EXIT_CONFIRM
//!
//! 设计：纯逻辑层（屏态迁移 + 触摸命中判定 + 面板外回滚通病）。
//! 几何（按钮 rect/面板尺寸）参数化进 `Ui` 结构体，渲染层（wgpu）消费；
//! 触摸 (x,y) → 命中判定 → 屏态迁移，可本机测试（不需 NDK/设备）。
//!
//! 规格 §10 关键不变量：
//!   - 菜单空白区 → 不消费（return false，防穿透到尾部游戏态机）
//!   - NEWGAME 取消/面板外 → 恢复切换前 mode（会话快照）
//!   - GAMESET 取消/面板外 → 恢复原 4 开关（ui_rules_load）
//!   - SETTINGS 取消/面板外 → 回滚（含 g_sound_on 双轨）
//!   - GAME 左上角重开 → stage==PLAY && UI_GAME 双守卫
//!   - 终局 OVER "再来一局" → restart

use crate::state::State;

// ★ 重构（拆按钮命中判定域）：exit/settings/newgame/difficulty/ingame 按钮几何命中拆到
//   btn_hit.rs（纯几何判定，无 UI 状态依赖）。glob re-export 保 ui::xxx API 不变。
mod btn_hit;
mod rules_text; // datah_079 规则正文排版（换行/分页，纯逻辑）
// ★ UI_DESIGN_SDD §1.2 设计令牌集中定义（调色板/尺寸/间距单一真值，组件引用不写魔数）
pub mod token;
pub use btn_hit::{difficulty_hit, exit_btn_hit, ingame_hit, is_outside_panel, newgame_btn_hit, settings_btn_hit, slider_thumb_cx, slider_vol_from_x}; // 按钮命中 pub API
pub use btn_hit::{EXIT_BTN_QUIT, EXIT_BTN_STAY, SETTINGS_PANEL, SETTINGSHUB_PANEL, SETTINGSHUB_BTNS, settingshub_hit}; // 按钮几何常量（jni 触摸 + 测试全路径调）
pub use rules_text::{rules_lines, rules_page_count, rules_page_lines, rules_next_page, RULES_CHARS_PER_LINE, RULES_LINES_PER_PAGE}; // datah_079 正文排版

// ---- 屏态（人机对战核心子集，对齐 C ui_menu.h 同名枚举）----
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Menu,      // 主菜单（人机/两人 2 按钮）
    Game,      // 对局（棋盘 + 触摸走子）
    IngameMenu, // ☰ 游戏内菜单（重新开始/悔棋/游戏规则/功能设置/软件信息/退出）
    Difficulty, // 人机难度弹窗（level × mode 8 按钮）
    NewGame,   // 两人新局弹窗（玩法/明暗棋 + 确定/取消）
    GameSet,   // 游戏设置弹窗（4 规则开关 + 确定/取消）
    Settings,  // 声音设置弹窗（音效开关 + 确定/取消）
    SettingsHub, // 功能设置 hub（datah_003：图像设置/声音设置/游戏设置）
    ImageSet,  // 图像设置弹窗（datah_008：界面动画/棋子动画/夜间模式 + 确定/取消）
    ExitConfirm, // 退出确认（退出/继续）
    Replay,    // 复盘回放（棋盘 + 底部控制条，规格 §7）
    Stats,     // 战况统计（☰ btn5：事件码计数可视化，规格 §11）
    GameRules, // 游戏规则正文（datah_079：Title 游戏规则 + Rule 文本框 + 确定，分页）
    Setup,     // 布阵编辑（datah_101/262 布局条：布局/出征/取消/返回；明棋开局前）
    Layout,    // 布局管理（datah_020 保存布局：列表 + 保存/载入/删除/关闭）
}

/// UI 状态机（人机对战）
pub struct Ui {
    pub screen: Screen,
    /// 人机对战标记（true=AI 介入红方；false=两人热座）
    pub vs_ai: bool,
    /// AI 难度（1 新手 / 2 中 / 3 高 / 4 好友）
    pub level: u8,
    /// 会话 mode 快照（NEWGAME 切换前保存，取消/面板外恢复，防全局 mode 残留）
    mode_snap: u8,
    /// 会话 4 规则开关快照（GAMESET 进弹窗前保存，取消/面板外恢复）
    cfg_snap: [u8; 5],
    /// 音效开关快照（SETTINGS 进弹窗前保存，取消/面板外恢复，双轨回滚）
    sound_snap: bool,
    /// ★ 审计 A9：进入弹窗前的原屏（取消/面板外返回原屏，非固定 Menu）
    screen_snap: Screen,
    /// ★ 审计 A9：独立音效开关状态（不再用 cfg[0] 伪装）
    pub sound_on: bool,
    /// ★ 2026-12-11 datah_008 图像设置三开关（界面动画/棋子动画/夜间模式）+ 取消快照
    pub anim_trans: bool,
    pub piece_anim: bool,
    pub night_mode: bool,
    img_snap: (bool, bool, bool),
    /// 当前子设置窗是否由「功能设置 hub」进入（关闭/取消后回 hub 而非对局）。
    hub_child: bool,
    /// ★ RJNI-004：原版 datah_001 声音设置三控件 = Sound(总静音)/BtnSound(按键声音)/Volume(音量)，
    ///   原版 .rodata 实证 SoundMgr/SoundConfig/BtnSound/AudioManager.getMaxVolume/getMinVolume。
    ///   后两项此前是"画了点不动的假按钮"——补独立状态（快照/取消回滚对称）。
    pub btn_sound_on: bool,
    pub volume: u8, // 0-100，步进 10；实际音量路由需 Java AudioManager（未逆向，暂状态层）
    btn_sound_snap: bool,
    volume_snap: u8,
    /// ★ 2026-11-25 架构级：选中态是【Ui 自有字段】，不再用 jni.rs 全局 G_SEL。
    ///   不变量：selected 只在 Screen::Game 下有意义；任何屏态切换都经 set_screen() 清空。
    ///   这样"翻A亮B"不再依赖 10+ 处手工 clear_sel()（漏一处就复发），而是结构性保证。
    selected: Option<usize>,
    /// ★ 2026-11-25 架构级（用户实锤"我点的子没反应，另一格金黄的自己翻了"根治）：
    ///   【被缓冲的玩家输入】。旧实现在 AI 回合（含 AI_REPLY_DELAY_MS 延迟窗口）里
    ///   `return 1` 直接丢弃玩家点击 → 玩家连点时几乎每次点都落在窗口内被吞掉，
    ///   只看到 AI 自己翻子。现改为：AI 回合内的点击存入本字段（不清空、不丢弃），
    ///   并催办 AI 立即应着；AI 落子后 OnTimer 用同一 apply_player_cell() 兑现本字段。
    ///   不变量：pending_cell 只在 Screen::Game 下有意义；任何屏态切换都经 set_screen() 清空。
    ///   与 selected 分开——它是"已登记、待我方回合执行的动作"，不是"走子两步态机的第一步"。
    pending_cell: Option<usize>,
    /// 悔棋栈（规格 §6：整盘快照，走子/翻棋前 push）
    pub undo_stack: Vec<State>,
    /// ★ RSAVE-001：与 undo_stack 一一对应的复盘游标快照——悔棋时把 Replay
    ///   同步回滚到此游标（否则棋盘回退但 replay 记录还在 → 再走 seq 重复、rewind 失配）。
    ///   usize::MAX = 哨兵（fuzztest 等不关心 replay 的调用方，undo 时不回滚 replay）。
    pub undo_rp_cursors: Vec<usize>,
    /// ★ 2026-12-09 datah_079 规则正文分页游标（0-based；touch 在正文区点击翻页）。
    pub rules_page: usize,
    /// ★ 2026-12-10 布阵编辑态（datah_101 布局屏；明棋开局前调整己方半场）。
    pub setup: crate::setup::Setup,
    /// ★ 2026-12-10 布局管理列表快照（datah_020；LayoutStore 的展示副本）。
    pub layout_list: Vec<String>,
    pub layout_sel: Option<usize>,
    /// ★ 2026-12-10 布阵屏来源：true=人机对战（出征后 vs_ai=1），false=两人热座。
    pub setup_vs_ai: bool,
}

impl Ui {
    pub fn new() -> Self {
        Self {
            screen: Screen::Menu,
            vs_ai: false,
            level: 3,
            mode_snap: 0,
            cfg_snap: [1, 1, 1, 1, 1],
            sound_snap: true,
            btn_sound_snap: true,
            volume_snap: 70,
            screen_snap: Screen::Menu,
            sound_on: true,
            anim_trans: true,
            piece_anim: true,
            night_mode: false,
            img_snap: (true, true, false),
            hub_child: false,
            btn_sound_on: true,
            volume: 70,
            selected: None,
            pending_cell: None,
            undo_stack: Vec::new(),
            undo_rp_cursors: Vec::new(),
            rules_page: 0,
            setup: crate::setup::Setup::default(),
            layout_list: Vec::new(),
            layout_sel: None,
            setup_vs_ai: false,
        }
    }

    /// ★ 屏态切换唯一入口（架构不变量）：任何屏态改变都必须走这里，
    ///   离开对局态时自动清选中——杜绝散落 clear_sel() 漏一处就"翻A亮B"复发。
    pub fn set_screen(&mut self, s: Screen) {
        if self.screen != s {
            self.selected = None; // 选中态只在当前屏有效，切换即作废
            self.pending_cell = None; // ★ 缓冲输入同样只在当前屏有效（换局/回菜单后不得残留）
        }
        self.screen = s;
    }
    /// 当前选中格（走子两步态机第一步），仅 Game 屏有效
    pub fn selected(&self) -> Option<usize> {
        if self.screen == Screen::Game { self.selected } else { None }
    }
    /// 设置选中（仅 Game 屏允许）
    pub fn set_selected(&mut self, cell: Option<usize>) {
        if self.screen == Screen::Game { self.selected = cell; }
    }
    /// 取走选中（走子第二步消费），仅 Game 屏有效
    pub fn take_selected(&mut self) -> Option<usize> {
        if self.screen == Screen::Game { self.selected.take() } else { None }
    }

    /// 登记被缓冲的玩家输入（AI 回合内点击，等我方回合执行）。仅 Game 屏允许。
    pub fn set_pending(&mut self, cell: Option<usize>) {
        if self.screen == Screen::Game { self.pending_cell = cell; }
    }
    /// 取走被缓冲的玩家输入（AI 应着后由 OnTimer 兑现），仅 Game 屏有效
    pub fn take_pending(&mut self) -> Option<usize> {
        if self.screen == Screen::Game { self.pending_cell.take() } else { None }
    }
    /// 当前被缓冲的玩家输入（渲染反馈/诊断用），仅 Game 屏有效
    pub fn pending(&self) -> Option<usize> {
        if self.screen == Screen::Game { self.pending_cell } else { None }
    }

    /// 进入新局弹窗前快照（规格 §10：NEWGAME 取消/面板外恢复切换前 mode）
    pub fn begin_popup(&mut self, st: &State) {
        self.mode_snap = st.mode;
        self.cfg_snap = st.cfg;
        self.img_snap = (self.anim_trans, self.piece_anim, self.night_mode);
        // ★ ROUND_90 D9-01 P1 根治：嵌套弹窗（IngameMenu→Stats→Replay）若每次都
        //   覆写 screen_snap，最终 BACK 只回上一层（Replay→Stats），且 cfg_snap 等
        //   会话快照被内层（历史态）污染 → 取消后规则开关静默回滚。
        //   修：只在【栈底】（当前屏非覆盖性弹屏）记录原屏；嵌套时保留最初的 screen_snap。
        //   覆盖性屏态 = 打开时不应作为"返回目标"的弹窗/子屏（Stats/Replay/GameSet/
        //   Settings/ExitConfirm/Difficulty/NewGame/IngameMenu 自身）。
        let covering = matches!(self.screen,
            Screen::IngameMenu | Screen::Difficulty | Screen::NewGame |
            Screen::GameSet | Screen::Settings | Screen::ExitConfirm |
            Screen::Replay | Screen::Stats | Screen::GameRules | Screen::Setup | Screen::Layout
            | Screen::SettingsHub | Screen::ImageSet);
        if !covering {
            self.screen_snap = self.screen; // 仅栈底记录原屏
        }
        // 会话 cfg/sound 快照：嵌套时同样只在栈底记录，防内层历史态覆写
        if !covering {
            self.sound_snap = self.sound_on;
            self.btn_sound_snap = self.btn_sound_on;
            self.volume_snap = self.volume;
            self.mode_snap = st.mode;
            self.cfg_snap = st.cfg;
        }
    }

    /// 取消弹窗（恢复快照 + 回主菜单，规格 §10 面板外=取消语义）
    pub fn cancel_popup(&mut self, st: &mut State) {
        // 恢复会话快照（NEWGAME/GAMESET/SETTINGS 面板外=取消）
        st.mode = self.mode_snap;
        st.cfg = self.cfg_snap;
        self.sound_on = self.sound_snap; // 音效双轨回滚
        self.btn_sound_on = self.btn_sound_snap; // RJNI-004 三控件回滚对称
        self.volume = self.volume_snap;
        (self.anim_trans, self.piece_anim, self.night_mode) = self.img_snap; // 图像设置回滚
        self.set_screen(self.screen_snap);  // 返回原屏（非固定 Menu）
    }

    /// ★ 2026-12-11 datah_003：☰「功能设置」→ 设置 hub（栈底快照，返回对局）。
    pub fn open_settings_hub(&mut self, st: &State) {
        self.begin_popup(st);
        self.hub_child = false;
        self.set_screen(Screen::SettingsHub);
    }
    /// hub → 子设置窗（图像/声音/游戏）。进入时刷新该子窗的取消快照
    /// （否则第二次进入后取消会回滚到 hub 打开时的旧值，丢掉上一次确定的修改）。
    pub fn hub_open_child(&mut self, s: Screen) {
        match s {
            Screen::ImageSet => {
                self.img_snap = (self.anim_trans, self.piece_anim, self.night_mode);
            }
            Screen::Settings => {
                self.sound_snap = self.sound_on;
                self.btn_sound_snap = self.btn_sound_on;
                self.volume_snap = self.volume;
            }
            _ => {}
        }
        self.hub_child = true;
        self.set_screen(s);
    }
    /// 子窗确定/取消后回 hub（仅当由 hub 进入）；返回 true=已回 hub。
    pub fn hub_child_return(&mut self) -> bool {
        if self.hub_child {
            self.hub_child = false;
            self.set_screen(Screen::SettingsHub);
            true
        } else { false }
    }

    /// 菜单"人机对战"→难度弹窗（规格 §10）
    pub fn menu_human(&mut self) {
        self.vs_ai = true;
        self.set_screen(Screen::Difficulty);
    }

    /// 菜单"两人对局"→新局弹窗（规格 §10）
    pub fn menu_two_player(&mut self) {
        self.vs_ai = false;
        self.set_screen(Screen::NewGame);
    }

/// 难度弹窗选（level, mode）→ 开局进对局（规格 §10：选完即开局）
    pub fn difficulty_select(&mut self, level: u8, mode: u8, st: &mut State) {
        // ★ ROUND_24 D1-N1：换难度=开新局，统一清悔棋快照 + 选中 + 缓冲输入，
        //   否则新局按 ↩ 会 undo 到上一局棋盘，旧 pending 会在新棋盘兑现
        self.reset_for_new_game();
        self.mode_snap = mode;
        self.level = level;
        // ★ 业务对齐（规格 §5.3）：按 mode 真正重建开局棋盘
        //   mode=0 明棋（红+0xc/revealed=1）；mode=1 暗棋（全 0xFF/未翻/raw rank）
        let layout = [
            3u8,7,6,5,8, 10,0,9,0,1, 2,10,0,9,5,
            4,0,6,0,7, 8,3,4,9,11, 11,12,11,8,7,
        ];
        *st = crate::gametest::init_from_layout_30(&layout, mode);
        st.cfg = [1, 1, 1, 1, 1];
        st.turn = crate::state::SIDE_BLUE;
        st.stage = crate::state::Stage::Play;
        st.winner = crate::state::Winner::None;
        self.set_screen(Screen::Game);
    }

    /// 新局弹窗"确定"→ 开局进对局（两人热座，vs_ai=false）
    pub fn newgame_confirm(&mut self, st: &mut State) {
        // ★ ROUND_24 D1-N1：两人新局同样统一清悔棋栈 + 选中 + 缓冲输入
        self.reset_for_new_game();
        st.turn = crate::state::SIDE_BLUE;
        st.stage = crate::state::Stage::Play;
        st.winner = crate::state::Winner::None;
        self.set_screen(Screen::Game);
    }

    /// 游戏设置"确定"→ 保存 4 开关（写入 st.cfg）+ 回对局（规格 §10）
    pub fn gameset_confirm(&mut self, _st: &mut State) {
        // st.cfg 已在弹窗内被用户切换（UI 层写），此处仅切屏
        self.set_screen(Screen::Game);
    }

    /// 声音设置"确定"→ 保存 + 回主菜单
    pub fn settings_confirm(&mut self, _st: &mut State) {
        self.set_screen(self.screen_snap); // 确定后回原屏
    }

    /// 走子/翻棋前 push 整盘快照（规格 §6）；不传 replay 游标 → 哨兵（不回滚 replay）
    pub fn push_undo(&mut self, st: &State) {
        self.push_undo_at(st, usize::MAX);
    }

    /// ★ RSAVE-001：push 整盘快照 + 同步记录当前复盘游标。悔棋时用 undo_with_rp
    ///   把 Replay 同步回滚到动作前，消除"棋盘退了/replay 没退"的记录漂移。
    pub fn push_undo_at(&mut self, st: &State, rp_cur: usize) {
        self.undo_stack.push(st.clone());
        self.undo_rp_cursors.push(rp_cur);
        if self.undo_stack.len() > 64 {
            self.undo_stack.remove(0);
            if !self.undo_rp_cursors.is_empty() { self.undo_rp_cursors.remove(0); }
        }
    }

    /// 悔棋：pop 快照 + 全字段恢复（规格 §6）
    pub fn undo(&mut self, st: &mut State) -> bool {
        self.undo_with_rp(st).0
    }

    /// ★ RSAVE-001：悔棋 + 返回应恢复的复盘游标（Some=需回滚，哨兵 MAX=None）
    pub fn undo_with_rp(&mut self, st: &mut State) -> (bool, Option<usize>) {
        // ★ ROUND_13 D9-N1 根治：终局 stage=Over 下悔棋会 undo_restore 把 stage 恢复成 Play
        //   「反终局」（违反 SPEC §10.2 终局无 undo 出口）。在所有调用点（jni 两入口 /
        //   ui::undo / fuzztest）共用的这一层加守卫，不弹栈、不改局面，返 false。
        if st.stage == crate::state::Stage::Over {
            return (false, None);
        }
        if let Some(snap) = self.undo_stack.pop() {
            st.undo_restore(&snap);
            let rp = self.undo_rp_cursors.pop().unwrap_or(usize::MAX);
            // ★ ROUND_52d：悔棋回滚棋盘后，走子动画/上一步高亮描述符失效——
            //   否则窗口期内仍显示刚被撤销的走子（残留移动子/错误"上一步"高亮）。
            crate::asset::clear_move_anim();
            // ★ ROUND_52d：悔棋回滚后清**缓冲输入**与选中——悔棋前 AI 回合内缓冲的
            //   pending_cell 若残留，下一 OnTimer（turn 回我方，my_turn 真）会经
            //   drain_pending_player_cell 兑现**悔棋前**的旧格（可能不合法/错误走子）。
            //   悔棋 = 撤销上一步，玩家须重新交互，旧缓冲/选中一律作废。
            //   （jni handler 已有 set_selected(None)，此处 ui 层统一清，不依赖散落调用点。）
            self.selected = None;
            self.pending_cell = None;
            (true, if rp == usize::MAX { None } else { Some(rp) })
        } else { (false, None) }
    }

    /// ★ ROUND_24 D1-N1：开新局的统一输入态重置。
    ///   `set_screen` 只在【屏态发生变化】时清 selected/pending，而 restart /
    ///   difficulty_select / newgame_confirm 可能从 Game 屏同屏调用 → set_screen(Game)
    ///   是 no-op → 上一局的 pending_cell 会残留并在新棋盘兑现（host 实证 pending=Some(6)）。
    ///   故三个开局入口必须显式走这里，不依赖 set_screen 的副作用。
    fn reset_for_new_game(&mut self) {
        self.clear_undo();
        self.selected = None;
        self.pending_cell = None;
        // ★ ROUND_52d：新局/重开/读档统一清走子动画描述符——旧局动画/上一步高亮
        //   不得在新棋盘残留（窗口期内 move_anim()/last_move_highlight() 仍读旧走子）。
        crate::asset::clear_move_anim();
    }

    /// ★ 所有清 undo_stack 的地方必须同步清游标栈，防两栈失配
    pub fn clear_undo(&mut self) {
        self.undo_stack.clear();
        self.undo_rp_cursors.clear();
    }

    /// 终局"再来一局"→ 重开（规格 §10：stage==OVER 区）
    /// ★ 对齐 C jq_restart_game：随当前 mode 重载布局（明棋 +0xc / 暗棋 0xFF），
    ///   旧实现只清空 cells → 重开是空棋盘，玩家无子可走（真 bug）。
    pub fn restart(&mut self, st: &mut State) {
        // ★ ROUND_24 D1-N1：重开是"新局"而非"屏态切换"——同屏调用时 set_screen(Game)
        //   是 no-op，旧缓冲不会清；必须显式 reset_for_new_game。
        self.reset_for_new_game();
        let mode = st.mode;
        let layout = [
            3u8,7,6,5,8, 10,0,9,0,1, 2,10,0,9,5,
            4,0,6,0,7, 8,3,4,9,11, 11,12,11,8,7,
        ];
        *st = crate::gametest::init_from_layout_30(&layout, mode);
        st.cfg = [1, 1, 1, 1, 1];
        st.turn = crate::state::SIDE_BLUE;
        st.stage = crate::state::Stage::Play;
        st.winner = crate::state::Winner::None;
        self.set_screen(Screen::Game);
    }

    /// ☰ 游戏内菜单打开/关闭（对局态，规格 §10）——★ D1 审计（2026-12-04）：死代码。
    ///   生产 ☰ 进屏走 `set_screen(Screen::IngameMenu)` 直接（jni.rs:1618/1758/1812/1852 +
    ///   ui.rs:529），本方法全仓零引用 → 已删（未接线的死 API，非契约）。
    /// 退出确认"退出"→ 回主菜单；"继续"→ 回对局
    pub fn exit_confirm(&mut self, quit: bool) {
        // ★ F6 修：取消退出回上层屏（若从 ☰ 菜单进入则回 IngameMenu），而非固定 Game
        self.set_screen(if quit {
            Screen::Menu
        } else if self.screen_snap == Screen::IngameMenu {
            Screen::IngameMenu
        } else {
            Screen::Game
        });
    }
}

/// ★ 原版 datah_041 难度弹窗真值（XML 450×335 居中 → 720 基准偏移 +135,+472.5）
/// 8 按钮：4 行(新手/中级/高级/好友区) × 2 列(布局/翻棋)，坐标已含偏移
/// ★ 2026-12-11 基准修正（480→720 ×1.5，与 GameSet/Settings 同口径）：
///   XML 155,25-275,85 等 → 面板偏移 (22,389) + ×1.5。
pub const DIFF_BTNS_ORIG: [(i32, i32, i32, i32); 8] = [
(255, 426, 435, 516), (473, 426, 653, 516),  // 新手区 Lay/Flip
(255, 539, 435, 629), (473, 539, 653, 629),  // 中级区
(255, 651, 435, 741), (473, 651, 653, 741),  // 高级区
(255, 764, 435, 854), (473, 764, 653, 854),  // 好友区
];
/// 原版 datah_012 游戏设置真值（XML 450×465，480 基准 → 720 换算 ×1.5，居中 (22.5,291.25)）
/// 4 开关 / 确定 / 取消（720 基准）
/// ★ 2026-12-10 基准修正：原用户截图 450 单位占屏宽约 93% → 布局基准 480 宽而非 720
///   （旧值按 720 基准 → 面板只有原版 2/3 大，全 UI 系统性缩小 1.5 倍）。
pub const GAMESET_BTNS_ORIG: [(i32, i32, i32, i32); 6] = [
(338, 404, 653, 494),  // 和棋开关  XML 210,75-420,135
(338, 516, 653, 606),  // 大本营    XML 210,150-420,210
(338, 629, 653, 719),  // 吃地雷    XML 210,225-420,285
(338, 741, 653, 831),  // 吃军旗    XML 210,300-420,360
( 68, 869, 338, 959),  // 确定      XML 30,385-210,445
(383, 869, 653, 959),  // 取消      XML 240,385-420,445
];
/// ★ 原版 datah_001 声音设置真值（面板 450×390 → 720 偏移 +135,+445）
/// 控件：Sound 220,75-420,135 / BtnSound 220,150-420,210 / Volume 120,232-427,280 /
///        Ok 30,305-210,365 / Cancel 240,305-420,365 —— 与 GameSet 几何不同（确定 y 750 vs 793）
pub const SETTINGS_BTNS_ORIG: [(i32, i32, i32, i32); 5] = [
(353, 460, 653, 550),  // 0=静音 Sound    XML 220,75-420,135
(353, 573, 653, 663),  // 1=按键声音 BtnSound XML 220,150-420,210
(203, 696, 663, 768),  // 2=音量 Volume   XML 120,232-427,280
( 68, 805, 338, 895),  // 3=确定 Ok       XML 30,305-210,365
(383, 805, 653, 895),  // 4=取消 Cancel   XML 240,305-420,365
];
// ★ 2026-12-10 基准修正（480 基准 ×1.5）: 450×390 → 675×585，居中 (22.5, 347.5)
pub const SETTINGS_PANEL_ORIG: Rect = Rect { x: 22, y: 347, w: 675, h: 585 };
/// 原版 datah_062 两人新局真值（面板 450×315 → 720 偏移 +135,+482.5，取整 482）
/// 控件完整 rect（原版 XML）：Lay 220,75-420,135（玩法:/布局）、Show 220,150-420,210（明暗棋:）
///   Ok 30,235-210,295、Cancel 240,235-420,295 —— 两个玩法按钮是【同一列上下两行】非同一行
/// ★ 2026-12-11 基准修正（480→720 ×1.5，面板居中 (22,404)）。
pub const NEWGAME_BTNS_ORIG: [(i32, i32, i32, i32); 4] = [
(68, 756, 338, 846),   // 0=确定 Ok    XML 30,235-210,295
(383, 756, 653, 846),  // 1=取消 Cancel XML 240,235-420,295
(353, 516, 653, 606),  // 2=Lay 玩法    XML 220,75-420,135
(353, 629, 653, 719),  // 3=Show 明暗棋 XML 220,150-420,210
];


impl Default for Ui {
    fn default() -> Self {
        Self::new()
    }
}

// ---- 触摸命中 → 屏态迁移（几何参数化，渲染层消费）----

/// 命中区域（按钮/面板 rect，归一化 0-1 或像素，由调用方定标）
#[derive(Clone, Copy, Debug)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub fn contains(&self, px: i32, py: i32) -> bool {
        px >= self.x && px < self.x + self.w && py >= self.y && py < self.y + self.h
    }
}

/// 菜单按钮几何（主菜单 2 按钮：人机/两人）
// ★ 业务对齐（2026-11-20）：主菜单按钮几何 = 原版 orig_menu.png 真机截图实测
//   （720×1280 基准，原版真值；旧自创值 y=400/520 差 467px 已废弃）
// ★ 2026-12-10 实测对账（orig_menu.png 模板匹配，720 基准）：
//   旧值 (202,867,314,76) 偏 3-6px 且高度少 18px（原版 94）。
pub const MENU_BTN_HUMAN: Rect = Rect { x: 198, y: 861, w: 321, h: 94 };     // 人机 实测 (248,1076)/1.25
pub const MENU_BTN_TWOPLAYER: Rect = Rect { x: 198, y: 976, w: 321, h: 94 }; // 两人 实测 (248,1220)/1.25
/// ★ 原版主菜单 3 小按钮（UI_COMPARE §1 实测 900 系 ÷1.25 → 720 基准）
pub const MENU_BTN_NET: Rect = Rect { x: 170, y: 1094, w: 178, h: 93 };   // 联网 实测 (212,1368)/1.25
pub const MENU_BTN_LOCAL: Rect = Rect { x: 371, y: 1094, w: 178, h: 93 }; // 联机 实测 (464,1368)/1.25
pub const MENU_BTN_FOUR: Rect = Rect { x: 582, y: 1097, w: 104, h: 86 };  // 四国军棋（无实测匹配，保留旧值）
/// 原版左下红顶白墙房子 (60,1330)-(165,1485) 900 系 → 720 基准；按用户指令 tap 不跳转
pub const MENU_BTN_HOUSE: Rect = Rect { x: 48, y: 1064, w: 84, h: 124 };
/// ★ 2026-12-10 声音设置入口（S5 自设计）：原版入口未知。
///   放在游戏设置弹窗内、面板下方（不占主菜单原版画面——主菜单已实测对齐原版）。
pub const MENU_BTN_SOUND: Rect = Rect { x: 240, y: 895, w: 240, h: 60 };

/// ★ 原版 datah_041 面板 450×335 居中 → 720 基准偏移 (135,472.5)，取整 (135,472,450,335)
///   8 按钮真值见 DIFF_BTNS_ORIG；UI_COMPARE §11 真机实测 Δ≤0.5px 佐证
///   （已删除 2026-11-20 自创几何 (180,420)-(540,820) 过时注释——与真值矛盾）
pub const DIFFICULTY_PANEL: Rect = Rect {
    x: 22,
    y: 389,
    w: 675,
    h: 502,
};

/// 面板外 = 取消语义（规格 §10 通病根治：所有设置弹窗点面板外须回滚，与取消按钮对称）
///
/// 返回：true=命中面板外（须回滚快照 + 回主菜单）；false=命中面板内某控件
/// ★ 游戏内菜单 8 按钮几何（原版真值，720×1280 基准，4 列×2 行）
pub const INGAME_BTNS: [(i32, i32, i32, i32); 8] = [
    (49, 466, 201, 624),   // 0 重新开始
    (213, 466, 365, 624),  // 1 悔棋
    (371, 466, 523, 624),  // 2 电脑变着
    (530, 466, 682, 624),  // 3 游戏规则
    (49, 653, 201, 809),   // 4 功能设置
    (213, 653, 365, 809),  // 5 战况统计
    (371, 653, 523, 809),  // 6 软件信息
    (530, 653, 682, 809),  // 7 退出程序
];

#[cfg(test)]
mod tests;
