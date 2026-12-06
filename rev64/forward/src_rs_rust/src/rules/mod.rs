//! rules — 走子/吃子/翻棋/困毙/胜负规则引擎（规格 §3-§5，对齐 C rules.c 行为）
//!
//! 公开 API（Rust 版，&State 参数化规则开关 st.cfg）：
//!   can_move(st, from, to) -> bool     当前回合走子合法性（规格 §3）
//!   can_move_any(st, from, to) -> bool  忽略回合（困毙判定用）
//!   try_move(st, from, to) -> Result<Ev, MoveError>  走子执行 + 结算（规格 §4）
//!   can_flip(st, idx) -> bool          翻棋合法性（规格 §5）
//!   flip(st, idx) -> bool              翻棋执行（规格 §5）
//!   side_stalemated(st, side) -> bool  某方困毙（规格 §4.1）
//!   side_has_normal(st, side) -> bool  某方仍有普通子（规格 §4.1 双方无普通子→Draw）

#[allow(unused_imports)]
use crate::board::{cell_col, cell_index, cell_row, is_base, is_camp, is_rail, is_road_step, N_CELLS};
#[allow(unused_imports)]
use crate::state::{
    rank_of, side_valid, Cell, Ev, Rank, RANK_BOMB, RANK_FLAG, RANK_MINE, RANK_TOP, RANK_WORKER,
    Side, SIDE_BLUE, SIDE_RED, SIDE_UNKNOWN, Stage, State, Winner, MODE_FLIP,
};

// ★ 重构（拆铁路路径域）：walkable/rail_path_*/reconstruct/move_path 拆到 rail.rs。
//   走子判定域（move_legal）+ 测试调这些 → glob re-export 保 mod.rs 内部 + 测试跨模块访问。
mod rail;
mod legality;
mod action;
#[allow(unused_imports)]
pub use action::{can_flip, can_select_for_touch, flip, on_draw, on_stalemate, side_has_normal, side_stalemated, try_move}; // pub API
pub(crate) use action::{move_legal_for_stalemate, on_flag_capture, stalemate_after, winner_from_side}; // 内部（测试 + 跨模块）
#[allow(unused_imports)]
pub use legality::{can_move, can_move_any, death_detail}; // pub API（外部调）
pub(crate) use legality::{move_legal, validate_layout}; // 内部（try_move/测试调）
#[allow(unused_imports)]
pub use rail::move_path; // pub API（外部 junqi_rs::rules::move_path 调）
pub(crate) use rail::{reconstruct_rail_path, rail_path_engineer, rail_path_engineer_path, rail_path_straight, rail_path_straight_path, walkable}; // 内部（走子域 + 测试跨模块）

/// 走子失败原因（Rust 规范化：用有语义的 Error enum 替代 `Result<Ev, ()>`）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MoveError {
    /// from/to 越界或 from==to
    BadIndices,
    /// 回合/阶段非法
    IllegalTurn,
    /// 规则层拒绝（走子不合法）
    IllegalMove,
}
impl std::fmt::Display for MoveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}
impl std::error::Error for MoveError {}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{MODE_FLIP, MODE_LAY};

    /// ★ ROUND_86 D5-01/D5-02 P1 回归：脏档 stage=Play+winner 已决时，
    ///   炸弹/吃旗分支不得先改盘后判守卫（先清格→胜负不更新 / on_flag_capture
    ///   提前 return→棋子不落盘）。修在 move_legal 入口前置终局守卫。
    #[test]
    fn decided_winner_rejects_move_even_in_play_stage() {
        let mut st = crate::gametest::make_default_layout();
        st.stage = Stage::Play;
        st.winner = crate::state::Winner::Red; // 脏档：Play 态却已决胜负
        let before = st.clone();
        // 任取一对合法走子，均应被拒（终局守卫前置）
        let mut tried = 0;
        for from in 0..N_CELLS {
            for to in 0..N_CELLS {
                if move_legal(&st, from, to, Some(st.turn)) { tried += 1; }
                if try_move(&mut st, from, to).is_ok() {
                    panic!("已决胜负脏档不得走子（from={} to={}）", from, to);
                }
            }
        }
        assert_eq!(tried, 0, "终局守卫必须前置到 move_legal，脏档无任何合法着法");
        assert!(st.cells.iter().zip(before.cells.iter()).all(|(a, b)|
            a.rank == b.rank && a.side == b.side && a.revealed == b.revealed),
            "被拒动作不得改盘");
    }

    /// ★ P0 回归：默认暗棋开局全 0xFF 未翻，首点必须可选→二次点翻棋。
    ///   旧 jni.rs 内联选中门（side==turn && revealed）使暗子永远选不中 → 对局死锁；
    ///   该逻辑在 android-only 文件里，桌面测试此前完全覆盖不到（结构性盲区）。
    #[test]
    fn touch_select_dark_chess_first_flip() {
        let st = crate::gametest::make_flip_layout();
        assert_eq!(st.mode, MODE_FLIP, "默认应暗棋开局");
        let mut can_flip_n = 0;
        for i in 0..N_CELLS {
            if st.cells[i].is_empty() { continue; }
            if can_flip(&st, i) {
                assert!(can_select_for_touch(&st, i), "可翻暗子 cell{} 首点应可选", i);
                can_flip_n += 1;
            }
        }
        // ★ ROUND_34：暗棋只翻**己方**暗子（蓝方 turn=BLUE → 蓝半区可翻，红半区不可翻）
        assert!(can_flip_n >= 20, "暗棋开局己方可翻子数 {}", can_flip_n);
        // 选中→翻棋链真执行（绕开 android-only 的 G_SEL，验证规则层可达）
        let first = (0..N_CELLS).find(|&i| can_flip(&st, i)).unwrap();
        let mut s = st.clone();
        assert!(can_select_for_touch(&s, first));
        assert!(flip(&mut s, first).is_some(), "首点选中后翻棋应成功");
        assert_eq!(s.turn, SIDE_RED, "翻后切红方（AI/对手应着）");
        // 明棋未翻子（非暗棋模式）不应被当暗子选中
        let mut ming = setup_ming();
        ming.mode = MODE_LAY;
        assert!(!can_select_for_touch(&ming, 25 + 1), "明棋空/敌格不应可选");
    }

    /// 构造明棋简单盘（蓝 1 子 (5,0)=idx25 rank3，红 1 子 (6,0)=idx30 rank8）
    fn setup_ming() -> State {
        let mut s = State::new();
        s.mode = MODE_LAY; // 明棋
        s.cfg = [1, 1, 1, 1, 0]; // 暗棋门槛关（明棋场景）
        // 蓝 (5,0)=idx25 rank3 revealed=1 side=BLUE
        s.cells[25] = Cell { rank: Rank(3), side: SIDE_BLUE, revealed: true };
        // 红 (6,0)=idx30 rank8 revealed=1 side=RED
        s.cells[30] = Cell { rank: Rank(8), side: SIDE_RED, revealed: true };
        s.turn = SIDE_BLUE;
        s
    }

    // §3 相邻一步合法（同列相邻）
    #[test]
    fn move_legal_adjacent() {
        let mut s = setup_ming();
        s.turn = SIDE_RED;
        // 红 (6,0)=30 → 空 (7,0)=35 相邻一步
        assert!(can_move(&s, 30, 35), "红 30→35 相邻合法");
    }

    // §3 回合不符拒（蓝回合走红子）
    #[test]
    fn move_legal_turn_gate() {
        let mut s = setup_ming();
        s.turn = SIDE_BLUE;
        // 蓝回合走红子 30 → 拒
        assert!(!can_move(&s, 30, 35), "蓝回合走红子拒");
    }

    // §4 吃子（蓝 rank3 吃红 rank8，30 格）
    #[test]
    fn settle_eat() {
        let mut s = setup_ming();
        s.turn = SIDE_BLUE;
        // 蓝 25(rank3) → 红 30(rank8)：相邻 25(5,0)→? 30(6,0) 同列相邻一步
        let ev = try_move(&mut s, 25, 30).unwrap();
        assert_eq!(ev, Ev::Eat, "rank3 吃 rank8 = EV_EAT");
        assert_eq!(s.cells[30].rank, Rank(3), "吃子后蓝子落 30");
        assert!(s.cells[25].is_empty(), "源格清空");
        assert_eq!(s.turn, SIDE_RED, "切到红方");
    }

    /// ★ 2026-11-25 G5 FAIL 回归测试（真机 endtest 钩子假 FAIL 根因）。
/// 钩子旧版 clone 生产 state 做 probe，而设备 60 局/终局测试会把生产 state 推到
/// stage=Over → on_draw 早退 → 假 FAIL。修法 = 钩子自带受控前置条件。
/// 本测试钉死三段语义各有独立意义（非恒真）：转换 / 幂等 / 已决胜负不覆盖。
#[test]
fn on_draw_three_stage_guard() {
    use crate::state::{Stage, Winner};
    let mut s = State::new();
    s.stage = Stage::Play;
    s.winner = Winner::None;

    // ① Play/None → Draw/Over
    on_draw(&mut s);
    assert_eq!(s.winner, Winner::Draw, "和棋转换应置 Draw");
    assert_eq!(s.stage, Stage::Over, "和棋转换应置 Over");

    // ② 终局后重复调用不改状态
    on_draw(&mut s);
    assert_eq!(s.winner, Winner::Draw, "重复 on_draw 不得改 winner");
    assert_eq!(s.stage, Stage::Over, "重复 on_draw 不得改 stage");

    // ③ 已决出胜负（蓝胜）的终局不得被 on_draw 覆盖成 Draw
    s.winner = Winner::Blue;
    on_draw(&mut s);
    assert_eq!(s.winner, Winner::Blue, "已决胜负不得被和棋覆盖");
    assert_eq!(s.stage, Stage::Over, "已决胜负的 stage 应保持 Over");
}

/// ★ ROUND_24 D5-N1 回归测试（ROUND_23 info-leak 修复的同型残留）。
/// 大本营第二道门曾直接 `rank_of(dst)` 且无 `dst.revealed`：未翻普通子不可撞、
/// 未翻雷/旗可撞 → 玩家凭"能否点动"反推大本营暗子兵种。
/// 修后：未翻暗子一律跳过此门（三种 rank 同结果）；已翻明普通子仍受安全岛门限制。
#[test]
fn base_gate_does_not_peek_hidden_rank() {
    use crate::state::{MODE_FLIP, RANK_FLAG, RANK_MINE};
    let mk = |dr: Rank, revealed: bool| -> State {
        let mut s = State::new();
        s.mode = MODE_FLIP;
        s.cfg = [1, 1, 1, 1, 1];
        s.turn = SIDE_BLUE;
        // 源 cell6=(1,1) 蓝方已翻子；目标 cell1=(0,1) 是大本营
        s.cells[6] = Cell { rank: Rank(5), side: SIDE_BLUE, revealed: true };
        s.cells[1] = Cell { rank: dr, side: SIDE_RED, revealed };
        s
    };

    // ★ ROUND_41（用户裁决）：未翻暗子零业务——大本营未翻暗子同样不可攻（只能翻）。
    //   旧版"可撞"会泄露 info（玩家凭能否点动反推兵种），现一律拒，彻底防反推。
    for dr in [Rank(5), RANK_MINE, RANK_FLAG] {
        let s = mk(dr, false);
        assert!(!can_move(&s, 6, 1),
            "未翻大本营暗子(rank={:?})不可攻（零业务，仅可翻，防 info-leak）", dr);
    }

    // 已翻明普通子仍受 cfg4 安全岛门限制（修 info-leak 不能顺手放开原规则）
    let s = mk(Rank(5), true);
    assert!(!can_move(&s, 6, 1), "已翻明普通子在大本营应仍被安全岛门拒绝");
}

/// ★ 2026-11-25 用户"连长凭空消失"同归反馈判据回归测试。
    /// 打点规则：`吃子完成后 st.cells[to].is_empty()` ⟺ 炸弹同归 / 同级互杀。
    /// 逐分支实锤，防将来改规则引擎后判据失效（例如大压小吃被改成也清空落点，
    /// 那样玩家会看到莫名其妙的两格反馈）。
    #[test]
    fn mutual_destruction_leaves_target_empty() {
        // 复用 setup_ming 的同列相邻格：25(蓝方源) → 30(红方目标)
        let mk = |sr: Rank, dr: Rank| -> State {
            let mut s = setup_ming();
            s.cells[25] = Cell { rank: sr, side: SIDE_BLUE, revealed: true };
            s.cells[30] = Cell { rank: dr, side: SIDE_RED, revealed: true };
            s.turn = SIDE_BLUE;
            s
        };

        // ① 大压小吃：落点被吃子方占据（非空）→ 不该触发同归反馈
        let mut s = mk(Rank(3), Rank(8));
        assert_eq!(try_move(&mut s, 25, 30).unwrap(), Ev::Eat);
        assert!(!s.cells[30].is_empty(), "大压小吃：落点应有吃子方落位");

        // ② 送死（src 被吃）：落点保留对方子（非空）→ 不该触发
        let mut s = mk(Rank(8), Rank(3));
        assert_eq!(try_move(&mut s, 25, 30).unwrap(), Ev::Dead);
        assert!(!s.cells[30].is_empty(), "送死：落点敌子应保留");

        // ③ 同级互杀：两格全空 → 触发同归反馈
        let mut s = mk(Rank(5), Rank(5));
        assert_eq!(try_move(&mut s, 25, 30).unwrap(), Ev::Eat);
        assert!(s.cells[30].is_empty(), "同级互杀：落点必须为空（同归判据）");
        assert!(s.cells[25].is_empty(), "同级互杀：起点必须为空（同归判据）");

        // ④ 炸弹同归：两格全空 → 触发同归反馈
        let mut s = mk(RANK_BOMB, Rank(8));
        assert_eq!(try_move(&mut s, 25, 30).unwrap(), Ev::Bomb);
        assert!(s.cells[30].is_empty(), "炸弹同归：落点必须为空（同归判据）");
        assert!(s.cells[25].is_empty(), "炸弹同归：起点必须为空（同归判据）");
    }

    // §4 同级互杀（双格清空，EV_EAT 非 BOMB）
    #[test]
    fn settle_tie() {
        let mut s = State::new();
        s.mode = MODE_LAY;
        s.cfg[4] = 0;
        s.cells[25] = Cell { rank: Rank(5), side: SIDE_BLUE, revealed: true };
        s.cells[30] = Cell { rank: Rank(5), side: SIDE_RED, revealed: true };
        s.turn = SIDE_BLUE;
        let ev = try_move(&mut s, 25, 30).unwrap();
        assert_eq!(ev, Ev::Eat, "同级互杀 = EV_EAT（非 BOMB）");
        assert!(s.cells[25].is_empty() && s.cells[30].is_empty(), "双格清空");
    }

    // §4 炸弹同归（EV_BOMB，双格清空）
    #[test]
    fn settle_bomb() {
        let mut s = State::new();
        s.mode = MODE_LAY;
        s.cfg[4] = 0;
        s.cells[25] = Cell { rank: RANK_BOMB, side: SIDE_BLUE, revealed: true };
        s.cells[30] = Cell { rank: Rank(5), side: SIDE_RED, revealed: true };
        s.turn = SIDE_BLUE;
        let ev = try_move(&mut s, 25, 30).unwrap();
        assert_eq!(ev, Ev::Bomb, "炸弹同归 = EV_BOMB");
        assert!(s.cells[25].is_empty() && s.cells[30].is_empty());
    }

    // ★ ROUND_39（用户裁决 R-04）：旗不允许被撞毁 —— 炸弹撞军旗为非法着法。
    #[test]
    fn bomb_cannot_destroy_flag() {
        let mut s = State::new();
        s.mode = MODE_LAY;
        s.cfg[4] = 0; // 明棋
        s.cfg[3] = 1;
        s.cells[25] = Cell { rank: RANK_BOMB, side: SIDE_BLUE, revealed: true };
        s.cells[30] = Cell { rank: RANK_FLAG, side: SIDE_RED, revealed: true };
        s.turn = SIDE_BLUE;
        // ① move_legal 拒炸旗
        assert!(!can_move(&s, 25, 30), "炸弹撞军旗必须被拒（旗不可被撞毁）");
        assert!(try_move(&mut s, 25, 30).is_err(), "非法着法 try_move 必须 Err");
        // ② 双方子仍在（旗未被毁）
        assert!(!s.cells[25].is_empty() && !s.cells[30].is_empty(), "拒着法不改盘");
        // ③ 普通子扛旗不受影响
        s.cells[25] = Cell { rank: Rank(3), side: SIDE_BLUE, revealed: true };
        assert!(can_move(&s, 25, 30), "普通子扛旗仍合法");
    }

    // §4.1 吃旗胜（cfg3 开：扛旗即胜，stage=Over）
    #[test]
    fn flag_capture_win() {
        let mut s = State::new();
        s.mode = MODE_LAY;
        s.cfg[4] = 0; // 暗棋门槛关（明棋任意子可扛旗）
        s.cfg[3] = 1; // 吃旗开关开
        s.cells[25] = Cell { rank: Rank(2), side: SIDE_BLUE, revealed: true };
        s.cells[30] = Cell { rank: RANK_FLAG, side: SIDE_RED, revealed: true };
        s.turn = SIDE_BLUE;
        let ev = try_move(&mut s, 25, 30).unwrap();
        assert_eq!(ev, Ev::Flag);
        assert_eq!(s.stage, crate::state::Stage::Over, "cfg3 开扛旗终局");
        assert_eq!(s.winner, Winner::Blue, "蓝方扛旗胜");
        // ★ ROUND_52d 审计发现 4：turn 契约钉死（扛旗后 turn 已切到负方，与困毙一致）。
        //   该契约是 terminal 判胜方向（winner_of(turn)）的前提；只有 stage/winner 断言
        //   会让"turn 漏切"滑过（此前仅 ai_pick_captures_flag_in_open_mode 间接覆盖）。
        assert_eq!(s.turn, SIDE_RED, "扛旗后 turn 切到负方（红）");
    }

    // §5 翻棋（★ ROUND_40：暗子 UNKNOWN → 翻出按暗藏色定色 + revealed）
    #[test]
    fn flip_0xff_fix_side() {
        let mut s = State::new();
        s.mode = MODE_FLIP;
        s.cfg[4] = 1;
        s.cells[25] = Cell { rank: Rank(3), side: SIDE_UNKNOWN, revealed: false };
        s.turn = SIDE_BLUE;
        assert!(can_flip(&s, 25), "未翻暗子可翻（任意暗子可先翻）");
        assert!(flip(&mut s, 25).is_some());
        assert_eq!(s.cells[25].side, SIDE_BLUE, "翻出按暗藏色定蓝（cell25 蓝半区）");
        assert!(s.cells[25].revealed);
        assert_eq!(s.ai_side, SIDE_RED, "首翻蓝 → AI 持反色红");
        assert_eq!(s.turn, SIDE_RED, "翻棋切回合");
    }

    // ★ ROUND_40：首翻前 AI 不介入（无阵营业务）→ 首翻后动态 ai_side 介入 → 轮转退出
    #[test]
    fn ai_reply_gate_follows_first_flip_dynamic_side() {
        let mut s = crate::gametest::make_flip_layout();
        assert!(!crate::ai::ai_enabled(&s, true), "首翻前 ai_side=UNKNOWN → AI 不介入");
        assert!(flip(&mut s, 35).is_some(), "首手翻红半区 → 先手红、AI 蓝");
        assert!(crate::ai::ai_enabled(&s, true), "首翻后 turn=ai_side → AI 应介入");
        assert!(flip(&mut s, 24).is_some(), "AI 翻蓝半区");
        assert!(!crate::ai::ai_enabled(&s, true), "回到玩家回合 → AI 不介入");
    }

    // ★ ROUND_42（用户"有没有日志记录每个子怎么死的"）：死亡明细纯函数
    #[test]
    fn death_detail_reports_victim_and_attacker() {
        let mut before = State::new();
        before.mode = MODE_LAY; before.cfg = [1, 1, 1, 1, 0]; before.turn = SIDE_BLUE;
        for c in before.cells.iter_mut() { *c = Cell::empty(); }
        before.cells[25] = Cell { rank: Rank(3), side: SIDE_BLUE, revealed: true }; // 蓝师长
        before.cells[30] = Cell { rank: Rank(8), side: SIDE_RED, revealed: true };  // 红排长
        let mut st = before.clone();
        st.cells[25] = Cell::empty();
        st.cells[30] = before.cells[25]; // 吃子后：攻方落位、受害 GONE
        let d = death_detail(&before, &st, 25, 30, Ev::Eat).expect("吃子应有死亡明细");
        assert!(d.contains("attacker=Blue") && d.contains("rank3") && d.contains("cell25"),
            "应含攻方阵营/rank/格位：{d}");
        assert!(d.contains("victim=Red") && d.contains("rank8") && d.contains("cell30"),
            "应含受害阵营/rank/格位：{d}");
        assert!(d.contains("victim=GONE"), "受害被吃应 GONE：{d}");
        // 非捕获（空移）→ None
        let mut st2 = before.clone();
        st2.cells[25] = Cell::empty();
        st2.cells[26] = before.cells[25];
        assert!(death_detail(&before, &st2, 25, 26, Ev::Move).is_none(), "空移无死亡");
    }

    // ★ ROUND_43 行为维度拆分（PIPELINE §四.4）：每个可观察行为 = 独立判据。
    //   旧版把 4 行为塞进 1 个组合判据 → spec_trace 只查判据存在，行为漏测不报。
    //   现拆成 8 个行为级判据（工兵 4 + 非工兵 4），W-12/W-14 判据列逐一锚定。
    fn probe_clear(s: &mut State, mode: u8, cfg: [u8; 5], turn: Side) {
        s.mode = mode; s.cfg = cfg; s.turn = turn;
        for c in s.cells.iter_mut() { *c = Cell::empty(); }
    }

    /// 非工兵【行为：直线滑行吃已翻敌子】（远距离吃子）
    #[test]
    fn non_engineer_slide_capture() {
        let mut s = State::new();
        probe_clear(&mut s, MODE_LAY, [1, 1, 1, 1, 0], SIDE_BLUE);
        s.cells[cell_index(5, 0)] = Cell { rank: Rank(5), side: SIDE_BLUE, revealed: true };
        s.cells[cell_index(5, 3)] = Cell { rank: Rank(8), side: SIDE_RED, revealed: true };
        assert!(can_move(&s, cell_index(5, 0), cell_index(5, 3)),
            "非工兵应能沿 row5 铁路滑行吃远处敌子");
        let ev = try_move(&mut s, cell_index(5, 0), cell_index(5, 3)).unwrap();
        assert_eq!(ev, Ev::Eat, "非工兵滑行吃=EV_EAT");
        assert!(s.cells[cell_index(5, 0)].is_empty());
        assert_eq!(rank_of(&s.cells[cell_index(5, 3)]), Rank(5), "非工兵落位");
    }

    /// 非工兵【行为：直线滑行走空格】（远距离走子，非吃）
    #[test]
    fn non_engineer_slide_empty() {
        let mut s = State::new();
        probe_clear(&mut s, MODE_LAY, [1, 1, 1, 1, 0], SIDE_BLUE);
        s.cells[cell_index(5, 0)] = Cell { rank: Rank(5), side: SIDE_BLUE, revealed: true };
        assert!(can_move(&s, cell_index(5, 0), cell_index(5, 4)), "非工兵滑行走空格");
    }

    /// 非工兵【行为：中途有子阻断滑行】（不能穿子）
    #[test]
    fn non_engineer_slide_blocked() {
        let mut s = State::new();
        probe_clear(&mut s, MODE_LAY, [1, 1, 1, 1, 0], SIDE_BLUE);
        s.cells[cell_index(5, 0)] = Cell { rank: Rank(5), side: SIDE_BLUE, revealed: true };
        s.cells[cell_index(5, 2)] = Cell { rank: Rank(7), side: SIDE_RED, revealed: true };
        assert!(!can_move(&s, cell_index(5, 0), cell_index(5, 4)), "中途有子阻断滑行");
    }

    /// 非工兵【行为：不可拐弯】（只能直走）
    #[test]
    fn non_engineer_no_turn() {
        let mut s = State::new();
        probe_clear(&mut s, MODE_LAY, [1, 1, 1, 1, 0], SIDE_BLUE);
        s.cells[cell_index(5, 0)] = Cell { rank: Rank(5), side: SIDE_BLUE, revealed: true };
        s.cells[cell_index(5, 3)] = Cell { rank: Rank(8), side: SIDE_RED, revealed: true };
        assert!(!can_move(&s, cell_index(5, 0), cell_index(3, 2)), "非工兵不可拐弯");
    }

    /// 工兵【行为：沿铁路滑行飞挖已翻敌雷】（工兵核心价值）
    #[test]
    fn engineer_slide_capture_mine() {
        let mut s = State::new();
        probe_clear(&mut s, MODE_FLIP, [1, 1, 1, 1, 1], SIDE_BLUE);
        s.cells[cell_index(5, 0)] = Cell { rank: RANK_WORKER, side: SIDE_BLUE, revealed: true };
        s.cells[cell_index(5, 3)] = Cell { rank: RANK_MINE, side: SIDE_RED, revealed: true };
        assert!(can_move(&s, cell_index(5, 0), cell_index(5, 3)),
            "工兵应能沿铁路滑行吃已翻敌雷");
        let ev = try_move(&mut s, cell_index(5, 0), cell_index(5, 3)).unwrap();
        assert_eq!(ev, Ev::Mine, "工兵滑行飞挖雷=EV_MINE");
        assert!(s.cells[cell_index(5, 0)].is_empty(), "工兵源清空");
        assert_eq!(rank_of(&s.cells[cell_index(5, 3)]), RANK_WORKER, "工兵落位挖雷");
    }

    /// 工兵【行为：沿铁路滑行飞扛已翻敌旗】（挖满 3 雷后）
    #[test]
    fn engineer_slide_capture_flag() {
        let mut s = State::new();
        probe_clear(&mut s, MODE_FLIP, [1, 1, 1, 1, 1], SIDE_BLUE);
        s.mines_cleared[SIDE_BLUE as usize] = 3;
        s.cells[cell_index(5, 0)] = Cell { rank: RANK_WORKER, side: SIDE_BLUE, revealed: true };
        s.cells[cell_index(5, 3)] = Cell { rank: RANK_FLAG, side: SIDE_RED, revealed: true };
        assert!(can_move(&s, cell_index(5, 0), cell_index(5, 3)), "工兵滑行飞扛已翻旗");
        assert_eq!(try_move(&mut s, cell_index(5, 0), cell_index(5, 3)).unwrap(), Ev::Flag);
        assert_eq!(s.winner, Winner::Blue, "飞扛旗终局胜");
    }

    /// 工兵【行为：不可滑行吃未翻暗子】（ROUND_41 零业务）
    #[test]
    fn engineer_slide_unrevealed_rejected() {
        let mut s = State::new();
        probe_clear(&mut s, MODE_FLIP, [1, 1, 1, 1, 1], SIDE_BLUE);
        s.cells[cell_index(5, 0)] = Cell { rank: RANK_WORKER, side: SIDE_BLUE, revealed: true };
        s.cells[cell_index(5, 3)] = Cell { rank: RANK_MINE, side: SIDE_UNKNOWN, revealed: false };
        assert!(!can_move(&s, cell_index(5, 0), cell_index(5, 3)), "工兵不可滑行吃未翻暗子");
    }

    /// 工兵【行为：沿铁路滑行到空格】（非吃）
    #[test]
    fn engineer_slide_empty() {
        let mut s = State::new();
        probe_clear(&mut s, MODE_FLIP, [1, 1, 1, 1, 1], SIDE_BLUE);
        s.cells[cell_index(5, 0)] = Cell { rank: RANK_WORKER, side: SIDE_BLUE, revealed: true };
        assert!(can_move(&s, cell_index(5, 0), cell_index(5, 4)), "工兵滑行走空格");
    }

    /// 工兵【行为：中途被阻断】（★ ROUND_2 语义覆盖缺口，B-03/W-12）
    ///   滑行**不得穿过**中途棋子：落在己方阻断子上被拒（穿过被拒），
    ///   阻断子**前**邻格仍可达（滑行到阻断子前停下）。
    #[test]
    fn engineer_slide_blocked_by_intermediate_own_piece() {
        let mut s = State::new();
        probe_clear(&mut s, MODE_FLIP, [1, 1, 1, 1, 1], SIDE_BLUE);
        s.cells[cell_index(5, 0)] = Cell { rank: RANK_WORKER, side: SIDE_BLUE, revealed: true };
        s.cells[cell_index(5, 2)] = Cell { rank: Rank(3), side: SIDE_BLUE, revealed: true }; // 己方阻断子
        assert!(!can_move(&s, cell_index(5, 0), cell_index(5, 2)),
            "工兵不可滑行落在己方阻断子上（穿过被拒）");
        assert!(can_move(&s, cell_index(5, 0), cell_index(5, 1)),
            "工兵可滑行到阻断子前邻格（中途停下）");
    }

    /// 暗棋【行为：非工兵不可扛旗】（★ ROUND_2 语义覆盖缺口，M-04）
    ///   M-04 仅暗棋：`sr==WORKER` 才可扛旗；rank3 非工兵即使挖满 3 雷也拒。
    #[test]
    fn dark_non_engineer_cannot_capture_flag() {
        let mut s = State::new();
        probe_clear(&mut s, MODE_FLIP, [1, 1, 1, 1, 1], SIDE_BLUE);
        s.mines_cleared[SIDE_BLUE as usize] = 3; // 挖满 3 雷，仍拒（非工兵）
        s.cells[cell_index(5, 0)] = Cell { rank: Rank(3), side: SIDE_BLUE, revealed: true };
        s.cells[cell_index(5, 1)] = Cell { rank: RANK_FLAG, side: SIDE_RED, revealed: true };
        assert!(!can_move(&s, cell_index(5, 0), cell_index(5, 1)),
            "暗棋非工兵（rank3）不可扛旗（仅工兵）");
    }

    /// 暗棋【行为：挖雷<3 拒扛旗】（★ ROUND_2 语义覆盖缺口，M-05/W-07）
    ///   M-05/W-07 门 `mines_cleared>=3`：工兵挖雷 2/3 时仍拒扛旗（正例=3/3 可扛，已有）。
    #[test]
    fn dark_engineer_cannot_capture_flag_before_3_mines() {
        let mut s = State::new();
        probe_clear(&mut s, MODE_FLIP, [1, 1, 1, 1, 1], SIDE_BLUE);
        s.mines_cleared[SIDE_BLUE as usize] = 2; // < 3
        s.cells[cell_index(5, 0)] = Cell { rank: RANK_WORKER, side: SIDE_BLUE, revealed: true };
        s.cells[cell_index(5, 1)] = Cell { rank: RANK_FLAG, side: SIDE_RED, revealed: true };
        assert!(!can_move(&s, cell_index(5, 0), cell_index(5, 1)),
            "工兵挖雷<3 时不可扛旗（门 mines_cleared>=3）");
    }

    /// 暗棋【cfg4=0 回退明棋语义：非工兵可攻雷/旗】（★ ROUND_58，SPEC_HUMAN_PLAY §2 cfg4 作用域）
    ///   cfg4=0 时"雷/旗仅工兵"三条全退明棋语义（明棋 rulelay「任何棋子都能扛军旗」+
    ///   「地雷大于所有其他棋子」→ 非工兵可撞雷送死/扛旗）。旧版 ROUND_58 误判 P2-1 解耦
    ///   过激（cfg4=0 仍拒非工兵）→ 已回退；本测试锁定 cfg4=0 回退语义。
    ///   突变（恢复 cfg4 恒开）→ 本测试 FAIL（cfg4=0 下非工兵仍拒）。
    #[test]
    fn dark_cfg4_off_reverts_to_open_semantics() {
        // 撞雷送死：非工兵 cfg4=0 → 可攻（明棋语义，try_move 结算 EV_DEAD）
        let mut s = State::new();
        probe_clear(&mut s, MODE_FLIP, [1, 1, 1, 1, 0], SIDE_BLUE); // cfg4=0
        s.cells[cell_index(5, 0)] = Cell { rank: Rank(3), side: SIDE_BLUE, revealed: true };
        s.cells[cell_index(5, 1)] = Cell { rank: RANK_MINE, side: SIDE_RED, revealed: true };
        assert!(can_move(&s, cell_index(5, 0), cell_index(5, 1)),
            "暗棋 cfg4=0：非工兵可撞雷送死（回退明棋语义）");
        // 扛旗：非工兵 cfg4=0 → 可扛（明棋语义，try_move 判胜）
        let mut s2 = State::new();
        probe_clear(&mut s2, MODE_FLIP, [1, 1, 1, 1, 0], SIDE_BLUE);
        s2.cells[cell_index(5, 0)] = Cell { rank: Rank(3), side: SIDE_BLUE, revealed: true };
        s2.cells[cell_index(5, 1)] = Cell { rank: RANK_FLAG, side: SIDE_RED, revealed: true };
        assert!(can_move(&s2, cell_index(5, 0), cell_index(5, 1)),
            "暗棋 cfg4=0：非工兵可扛旗（回退明棋语义）");
    }

    /// 暗棋【P2-1 回退验证：cfg4=0 时工兵挖雷<3 可扛旗（门槛关）】（★ ROUND_58）
    ///   cfg4=0 = 暗棋门槛关，工兵不限"挖满3雷"；cfg4=1 时仍限（见 dark_engineer_cannot_capture_flag_before_3_mines）。
    ///   突变（cfg4 恒开）→ 本测试 FAIL（cfg4=0 下工兵挖雷 2/3 仍不可扛旗）。
    #[test]
    fn dark_engineer_can_carry_flag_without_3_mines_when_cfg4_off() {
        let mut s = State::new();
        probe_clear(&mut s, MODE_FLIP, [1, 1, 1, 1, 0], SIDE_BLUE); // cfg4=0
        s.mines_cleared[SIDE_BLUE as usize] = 2; // < 3，但门槛关
        s.cells[cell_index(5, 0)] = Cell { rank: RANK_WORKER, side: SIDE_BLUE, revealed: true };
        s.cells[cell_index(5, 1)] = Cell { rank: RANK_FLAG, side: SIDE_RED, revealed: true };
        assert!(can_move(&s, cell_index(5, 0), cell_index(5, 1)),
            "暗棋 cfg4=0：工兵挖雷<3 可扛旗（门槛关）");
    }

    // ★ ROUND_41（用户裁决「未翻暗子只能翻成明子才有业务」）：未翻暗子零业务
    #[test]
    fn unflipped_piece_zero_business_only_flip() {
        let mut s = crate::gametest::make_flip_layout();
        // 找一个已翻/未翻相邻对：先翻 cell35（红半区司令），AI 蓝方再翻 cell24，造出已翻子
        assert!(flip(&mut s, 35).is_some());
        assert!(flip(&mut s, 24).is_some());
        // 找一个蓝半区未翻子（零业务）与一个蓝方**非大本营**已翻子相邻
        let mut unflipped = None;
        let mut revealed_blue = None;
        for i in 0..N_CELLS {
            let c = &s.cells[i];
            if c.is_empty() { continue; }
            if !c.revealed && unflipped.is_none() { unflipped = Some(i); }
            // ★ ROUND_46：大本营源已获"可撞未翻"例外（出营裁决），② 只验非大本营源。
            if c.revealed && c.side == SIDE_BLUE
                && !is_base(cell_row(i) as i32, cell_col(i) as i32)
                && revealed_blue.is_none() { revealed_blue = Some(i); }
        }
        let u = unflipped.expect("应有未翻暗子");
        // ① 未翻暗子不能走（作为源）——任意合法走子目标都拒
        for t in 0..N_CELLS {
            if t != u && !s.cells[t].is_empty() { continue; }
            assert!(!can_move(&s, u, t), "未翻暗子不能走（源侧零业务）");
        }
        // ② 未翻暗子不可被攻（作为目标）——已翻**非大本营**蓝子撞它被拒
        if let Some(rb) = revealed_blue {
            assert!(!can_move(&s, rb, u), "已翻子不可攻未翻暗子（目标零业务）");
            assert!(try_move(&mut s, rb, u).is_err(), "撞未翻暗子必须 Err");
        }
        // ③ 未翻暗子唯一业务 = 可翻
        assert!(can_flip(&s, u), "未翻暗子可翻（唯一业务）");
    }

    // ★ ROUND_46（用户裁决「大本营也是营，可以出营」，2026-11-30）：
    //   大本营翻出子可撞未翻暗子出营（翻开按 rank 结算）；非大本营源维持 ROUND_41。
    #[test]
    fn base_piece_can_leave_via_face_down_collision() {
        // 清空全格只摆所需子（确定性）——base(0,1)=1 大本营 / (1,1)=6 相邻 / (2,1)=11 / (3,1)=16
        let mut s = crate::gametest::make_flip_layout();
        s.stage = Stage::Play;
        s.turn = SIDE_BLUE;
        s.winner = Winner::None;
        s.ai_side = SIDE_RED;
        for c in s.cells.iter_mut() { *c = Cell::empty(); }
        s.cells[1] = Cell { rank: Rank(8), side: SIDE_BLUE, revealed: true };  // 大本营蓝排长（已翻）
        s.cells[6] = Cell { rank: Rank(9), side: SIDE_RED, revealed: false };  // 相邻未翻红工兵（弱，可被吃）
        s.cells[11] = Cell { rank: Rank(8), side: SIDE_BLUE, revealed: true }; // 非大本营蓝排长（已翻）
        s.cells[16] = Cell { rank: Rank(6), side: SIDE_RED, revealed: false }; // 相邻未翻红连长

        // ① 非大本营源：维持 ROUND_41（未翻目标恒拒）——先测（不修改状态）
        assert!(!can_move(&s, 11, 16), "非大本营源不可攻未翻（ROUND_41 保留）");
        assert!(try_move(&mut s, 11, 16).is_err(), "非大本营撞未翻必须 Err");

        // ② 大本营源：可撞未翻（can_move true）→ 出营吃子（排长 8 吃工兵 9 = Eat）
        assert!(can_move(&s, 1, 6), "大本营翻出子可撞未翻暗子（出营）");
        let ev = try_move(&mut s, 1, 6).expect("大本营出营吃子应成功");
        assert_eq!(ev, Ev::Eat, "排长吃工兵 = Eat");
        assert!(s.cells[1].is_empty(), "大本营原格已空（子出营）");
        assert_eq!(s.cells[6].rank, Rank(8), "排长落位");
        assert!(s.cells[6].revealed, "目标已翻明");
        assert_eq!(s.turn, SIDE_RED, "切 AI 方");

        // ③ 大本营源 + 同色未翻：撞开揭示后回滚（IllegalMove，状态不变、不耗回合、不揭示）
        let mut s2 = crate::gametest::make_flip_layout();
        s2.stage = Stage::Play; s2.turn = SIDE_BLUE; s2.winner = Winner::None; s2.ai_side = SIDE_RED;
        for c in s2.cells.iter_mut() { *c = Cell::empty(); }
        s2.cells[1] = Cell { rank: Rank(8), side: SIDE_BLUE, revealed: true };
        s2.cells[6] = Cell { rank: Rank(9), side: SIDE_BLUE, revealed: false }; // 同色未翻
        assert!(can_move(&s2, 1, 6), "大本营源可尝试撞未翻（can_move 尝试性 true）");
        assert!(try_move(&mut s2, 1, 6).is_err(), "同色未翻撞开回滚 → Err");
        assert_eq!(s2.cells[1].rank, Rank(8), "大本营子未动");
        assert!(!s2.cells[6].revealed, "同色未翻回滚（不揭示）");
        assert_eq!(s2.turn, SIDE_BLUE, "回合未耗（回滚不切）");
    }

    // ★ ROUND_40（用户裁决 + 贴 ruleflip 原文）：首翻任意暗子定色 + 翻前零业务 + 两司令分属双方
    #[test]
    fn first_flip_any_hidden_assigns_sides() {
        let mut s = crate::gametest::make_flip_layout();
        // ① 翻棋前：所有子 UNKNOWN + ai_side UNKNOWN（零业务）
        assert_eq!(s.ai_side, SIDE_UNKNOWN, "首翻前无阵营业务");
        assert!(s.cells.iter().filter(|c| !c.is_empty()).all(|c| c.side == SIDE_UNKNOWN && !c.revealed),
                "翻棋前所有子 UNKNOWN 未翻（无业务）");
        assert!(!can_move(&s, 24, 25), "未翻子不可走（无业务）");
        // ② 首翻**红半区**司令 cell35 → 先手=红、AI=蓝（贴"翻出第一个棋子定色"）
        assert_eq!(rank_of(&s.cells[35]), Rank(1), "cell35 红区司令");
        assert!(flip(&mut s, 35).is_some(), "首手可翻任意暗子（含红半区）");
        assert_eq!(s.cells[35].side, SIDE_RED, "翻出按暗藏色定红");
        assert_eq!(s.ai_side, SIDE_BLUE, "先手翻红 → AI 持反色蓝");
        assert_eq!(s.turn, SIDE_BLUE, "切 AI 方");
        // ③ AI 翻蓝半区司令 cell24 → 两司令分属双方（不回退"两个司令"bug）
        assert_eq!(rank_of(&s.cells[24]), Rank(1), "cell24 蓝区司令");
        assert!(flip(&mut s, 24).is_some(), "AI 可翻蓝半区司令");
        assert_eq!(s.cells[24].side, SIDE_BLUE);
        assert_ne!(s.cells[24].side, s.cells[35].side, "两司令必分属双方");
    }

    // §5.2 暗棋军旗/地雷均可翻（ROUND_20/21 修正）
    #[test]
    fn flip_flag_allowed_in_dark() {
        // ★ ROUND_20 P2：暗棋 MODE_FLIP 下军旗是背面，必须可翻（ruleflip「轮流翻棋定色」）。
        //   旧口径"军旗不可翻"从明棋误继承，导致仅剩暗军旗时 softlock（Probe C 实证）。
        let mut s = State::new();
        s.mode = MODE_FLIP;
        s.cells[25] = Cell { rank: RANK_FLAG, side: SIDE_BLUE, revealed: false };
        s.turn = SIDE_BLUE;
        assert!(can_flip(&s, 25), "暗棋下军旗背面必须可翻（防 softlock）");
        assert!(flip(&mut s, 25).is_some(), "翻军旗应成功");
        assert!(s.cells[25].revealed, "翻后 revealed");
    }

    // §4.1 困毙（单方无子可动可翻）
    #[test]
    fn stalemate_no_moves() {
        let mut s = State::new();
        s.mode = MODE_FLIP;
        s.cfg[4] = 1;
        // 红方全空 + 已翻 + 无子 → 红困毙
        s.turn = SIDE_RED;
        // 红无任何子（全空），蓝有 1 已翻子
        s.cells[25] = Cell { rank: Rank(3), side: SIDE_BLUE, revealed: true };
        assert!(side_stalemated(&s, SIDE_RED), "红无子可动=困毙");
        assert!(!side_stalemated(&s, SIDE_BLUE), "蓝有子=未困毙");
    }

    // §4.1 双方无普通子 → Draw
    #[test]
    fn draw_no_normal() {
        let mut s = State::new();
        s.mode = MODE_LAY;
        s.cfg[0] = 1;
        s.cells[25] = Cell { rank: RANK_MINE, side: SIDE_BLUE, revealed: true };
        s.cells[30] = Cell { rank: RANK_FLAG, side: SIDE_RED, revealed: true };
        assert!(!side_has_normal(&s, SIDE_BLUE), "蓝无普通子");
        assert!(!side_has_normal(&s, SIDE_RED), "红无普通子");
        stalemate_after(&mut s);
        assert_eq!(s.winner, Winner::Draw, "双方无普通子=和棋");
    }

    // ★ ROUND_39（用户裁决 R-04）+ ROUND_41（未翻零业务）：未翻暗旗不可被攻击（仅可翻）。
    //   旧版"撞暗旗→旗保留"路径已随"未翻目标不可攻"删除。
    #[test]
    fn bomb_vs_hidden_flag_keeps_flag() {
        let mut s = State::new();
        s.mode = MODE_FLIP;
        s.cfg = [1, 1, 1, 1, 1];
        for c in s.cells.iter_mut() { *c = Cell::empty(); }
        s.cells[25] = Cell { rank: RANK_BOMB, side: SIDE_BLUE, revealed: true };
        s.cells[30] = Cell { rank: RANK_FLAG, side: SIDE_UNKNOWN, revealed: false };
        s.turn = SIDE_BLUE;
        assert!(!can_move(&s, 25, 30), "未翻暗旗不可攻（零业务，仅可翻）");
        assert!(try_move(&mut s, 25, 30).is_err(), "try_move 应 Err");
        assert_eq!(rank_of(&s.cells[30]), RANK_FLAG, "旗未动（未被攻击）");
        assert!(!s.cells[25].is_empty(), "炸弹未动（着法被拒）");
    }

    // ★ ROUND_37 R-10 判据：原文条款顺序 = 胜负句在和棋句之前
    //   → 单方困毙判负 优先于 70 步判和（同一手同时满足时判负，不判和）。
    #[test]
    fn stalemate_beats_draw_when_both_hit() {
        let mut s = State::new();
        s.mode = MODE_LAY;
        s.cfg[0] = 1; // 和棋开
        for c in s.cells.iter_mut() { *c = Cell::empty(); }
        // 红方无任何子（困毙）；蓝方有 1 普通子（非双困毙）
        s.cells[25] = Cell { rank: Rank(3), side: SIDE_BLUE, revealed: true };
        s.turn = SIDE_RED;
        s.moves_since_eat = 70; // 同时满足 70 步和棋线
        stalemate_after(&mut s);
        assert_eq!(s.winner, Winner::Blue, "困毙判负应优先于 70 步判和（原文胜负句在前）");
    }

    // §4.2 计步真值表（S2）：撞雷送死 mse 不变（非 ++ 非 0）
    #[test]
    fn settle_mine_dead_mse_unchanged() {
        let mut s = State::new();
        s.mode = MODE_LAY;
        s.cfg[2] = 1;
        s.cells[25] = Cell { rank: Rank(5), side: SIDE_BLUE, revealed: true };
        s.cells[30] = Cell { rank: RANK_MINE, side: SIDE_RED, revealed: true };
        s.turn = SIDE_BLUE;
        s.moves_since_eat = 5;
        let ev = try_move(&mut s, 25, 30).unwrap();
        assert_eq!(ev, Ev::Dead, "普通子撞雷送死=EV_DEAD");
        assert_eq!(s.moves_since_eat, 5, "撞雷送死 mse 不变");
        assert_eq!(s.cells[30].rank, RANK_MINE, "雷不消失");
    }

    // §4.2 计步真值表（S2）：普通送死（源弱被吃）mse 清零
    #[test]
    fn settle_normal_dead_mse_zero() {
        let mut s = State::new();
        s.mode = MODE_LAY;
        s.cfg[4] = 0;
        s.cells[25] = Cell { rank: Rank(8), side: SIDE_BLUE, revealed: true };
        s.cells[30] = Cell { rank: Rank(1), side: SIDE_RED, revealed: true };
        s.turn = SIDE_BLUE;
        s.moves_since_eat = 7;
        let ev = try_move(&mut s, 25, 30).unwrap();
        assert_eq!(ev, Ev::Dead, "源弱被吃=EV_DEAD");
        assert_eq!(s.moves_since_eat, 0, "普通送死 mse 清零");
    }

    // §5.3 开局初始化（S8）：明棋红方 +0xc 编码
    #[test]
    fn init_mingqi_red_encoded() {
        let s = State::new();
        let mut s2 = State::new();
        s2.cells[30] = Cell { rank: Rank(15), side: SIDE_RED, revealed: true }; // 红 rank3 编码 3+0xc
        assert_eq!(rank_of(&s2.cells[30]), Rank(3), "明棋红方 rank+0xc 还原");
        assert_eq!(s.turn, SIDE_BLUE, "开局蓝先手");
        assert_eq!(s.stage, crate::state::Stage::Play);
        assert_eq!(s.winner, Winner::None);
    }

    // §5.3 暗棋开局全 0xFF（先手翻子定色）
    #[test]
    fn init_flip_all_unknown() {
        let mut s = State::new();
        s.mode = crate::state::MODE_FLIP;
        s.cfg[4] = 1;
        s.cells[25] = Cell { rank: Rank(3), side: SIDE_BLUE, revealed: false };
        s.cells[30] = Cell { rank: Rank(5), side: SIDE_RED, revealed: false };
        assert_eq!(s.cells[25].side, SIDE_BLUE, "暗棋蓝区子预设蓝");
        assert!(flip(&mut s, 25).is_some());
        assert_eq!(s.cells[25].side, SIDE_BLUE, "蓝首翻定色蓝");
    }

    // ★ 用户 2026-11-24 二次指正"行营也不能移动到行营中"——真 bug 回归：
    //   两个行营格彼此都不相邻（隔格/对角），旧版 `is_camp(to) && !adjacent → 拒`
    //   使行营→行营永远被拦。业务原文 rulelay 只禁"敌方吃行营中子"，未禁行营间移动。
    #[test]
    fn camp_to_camp_move_allowed() {
        let mut s = State::new();
        s.mode = crate::state::MODE_LAY;
        s.turn = SIDE_BLUE;
        s.stage = crate::state::Stage::Play;
        s.winner = Winner::None;
        s.cfg = [1, 1, 1, 1, 0];
        for c in s.cells.iter_mut() { *c = Cell::empty(); }
        // ★ 2026-11-25 架构级真值修正（用户"棋子对角不进行营"）：旧实现用 `src_in_camp → 放行`
        //   补丁让任意行营→任意行营都可达（含隔 row3 的 (2,1)→(4,1)），并非原版规则。
        //   原版棋盘底图：行营由【斜线】连到对角邻格 → (2,1)↔(3,2)↔(4,1) 逐对角可达，
        //   但 (2,1)→(4,1) 隔一格无直连。按真拓扑验对角相邻行营互达（board::is_road_step）。
        let from = crate::board::cell_index(2, 1);
        let to = crate::board::cell_index(3, 2); // 对角相邻行营（斜线直连）
        assert!(crate::board::is_camp(2, 1) && crate::board::is_camp(3, 2));
        assert!(crate::board::is_road_step(2, 1, 3, 2), "两行营须由斜线直连");
        s.cells[from] = Cell { rank: Rank(5), side: SIDE_BLUE, revealed: true };
        assert!(can_move(&s, from, to), "对角相邻行营必须可移动（行营斜线）");
        match try_move(&mut s, from, to) {
            Ok(_) => {
                assert!(s.cells[from].is_empty(), "源行营应清空");
                assert!(!s.cells[to].is_empty(), "目标行营应有子");
            }
            Err(e) => panic!("行营→行营 try_move 应成功，实际 {:?}", e),
        }
        // 对照：非行营源 → 远行营仍须相邻，不可滑行进入
        let mut s2 = State::new();
        s2.mode = crate::state::MODE_LAY; s2.turn = SIDE_BLUE;
        s2.stage = crate::state::Stage::Play; s2.cfg = [1,1,1,1,0];
        for c in s2.cells.iter_mut() { *c = Cell::empty(); }
        let outside = crate::board::cell_index(0, 0); // (0,0) 非行营，与 (3,2) 既非正交也非斜线邻
        s2.cells[outside] = Cell { rank: Rank(5), side: SIDE_BLUE, revealed: true };
        assert!(!can_move(&s2, outside, to), "非行营源不可一步进入远行营");
    }

    // ★ 用户 2026-11-24 指正项：行营里的己方子【能出营吃子】（行营是安全岛非陷阱）
    //   业务依据：rulelay/ruleflip「行营是个安全岛，进入以后，敌方棋子不能吃行营中的棋子」
    //   ——只禁"吃"、未禁"进"，且行营不是陷阱（子进去后仍可走出继续走棋）。
    //   明暗两棋各验一遍（暗棋下目标为未翻暗子也可吃：吃子时翻开比大小）。
    #[test]
    fn camp_piece_can_leave_and_eat_adjacent() {
        for &flip_mode in &[false, true] {
            let mut s = State::new();
            s.mode = if flip_mode { crate::state::MODE_FLIP } else { crate::state::MODE_LAY };
            s.turn = SIDE_BLUE;
            s.stage = crate::state::Stage::Play;
            s.winner = Winner::None;
            s.cfg = [1, 1, 1, 1, 1];
            for c in s.cells.iter_mut() { *c = Cell::empty(); }
            // 蓝子驻行营 (3,2)=cell17；相邻外格 (3,3)=cell18 放一枚敌子
            let camp = crate::board::cell_index(3, 2);
            let outside = crate::board::cell_index(3, 3);
            s.cells[camp] = Cell { rank: Rank(5), side: SIDE_BLUE, revealed: true };
            s.cells[outside] = Cell {
                rank: Rank(if flip_mode { 7 } else { 19 }), // 明棋红方 rank+0xc=19
                side: SIDE_RED, // ★ ROUND_41：暗棋下也须用【已翻】敌子（未翻不可攻，仅可翻）
                revealed: true,
            };
            assert!(can_select_for_touch(&s, camp), "行营里的己方子必须可选中");
            assert!(can_move(&s, camp, outside), "行营里的己方子必须能出营吃相邻子");
            let ev = try_move(&mut s, camp, outside);
            assert!(ev.is_ok(), "出营吃子必须成功：{:?}", ev);
            assert_eq!(ev.unwrap(), Ev::Eat, "出营吃相邻敌子 = EV_EAT");
            assert!(s.cells[camp].is_empty(), "出营后原营格应为空");
            assert!(!s.cells[outside].is_empty(), "被吃的目标格应换成我方子");
        }
    }

    /// ★ ROUND_34：布局限制三条（rulelay 原文）判据——用原版文案常量核对，
    /// ★ ROUND_37（SDD：W-08 / R-06 裁决）：大本营冻结只约束"本局移动进入"的子。
    ///   不变量判据：① 开局摆入大本营的棋子可移动（原版布局 byte28 排长即此情形）
    ///              ② 移动进入大本营后冻结 ③ 悔棋恢复同步。
    #[test]
    fn base_entered_freezes_initial_piece_moves() {
        // ① 开局摆入大本营的子（enter_base=false）不被冻结门拦截：
        //    用干净局面单独放大本营 cell3，验证 can_move 不因"在大本营"恒拒。
        let mut solo = State::new();
        solo.mode = MODE_LAY;
        solo.cfg = [1, 1, 1, 1, 0];
        for c in solo.cells.iter_mut() { *c = Cell::empty(); }
        solo.cells[3] = Cell { rank: Rank(8), side: SIDE_BLUE, revealed: true };
        solo.cells[4] = Cell { rank: Rank(7 + 0x0c), side: SIDE_RED, revealed: true }; // (0,4) 可吃邻敌
        solo.turn = SIDE_BLUE;
        assert!(!solo.enter_base[3], "开局摆入不算'进入'");
        assert!(can_move(&solo, 3, 4), "开局摆在大本营的子必须能移动（冻结门不得恒拒）");

        // ② 移动进入大本营 → 冻结
        let mut s2 = State::new();
        s2.mode = MODE_LAY;
        s2.cfg = [1, 1, 1, 1, 0];
        for c in s2.cells.iter_mut() { *c = Cell::empty(); }
        s2.cells[4] = Cell { rank: Rank(3), side: SIDE_BLUE, revealed: true }; // (0,4) 邻接大本营(0,3)
        s2.cells[3] = Cell { rank: Rank(8 + 0x0c), side: SIDE_RED, revealed: true }; // 大本营敌子
        s2.turn = SIDE_BLUE;
        assert!(try_move(&mut s2, 4, 3).is_ok(), "应能吃掉大本营里的敌子进入");
        assert!(s2.enter_base[3], "移动进入大本营须置标记");
        assert!(!can_move(&s2, 3, 2) && !can_move(&s2, 3, 4), "进入大本营后冻结");

        // ③ 悔棋恢复同步
        let before = s2.clone();
        s2.enter_base[3] = false;
        s2.undo_restore(&before);
        assert!(s2.enter_base[3], "undo_restore 须同步 enter_base 标记");
    }

    ///   不写死布局坐标（不变量：默认布局必须合法；三种违规各能被检出）。
    #[test]
    fn layout_restrictions_follow_original_text() {
        let lay = crate::gametest::make_default_layout();
        assert_eq!(validate_layout(&lay), None, "默认布局须满足三条布局限制");
        let flip = crate::gametest::make_flip_layout();
        assert_eq!(validate_layout(&flip), None, "暗棋布局同样须合法");

        // 军旗移出大本营 -> 检出 QI_ERROR
        let mut bad = lay.clone();
        bad.cells[cell_index(0, 1)] = Cell::empty();
        bad.cells[cell_index(4, 1)] = Cell { rank: RANK_FLAG, side: SIDE_RED, revealed: true };
        assert_eq!(validate_layout(&bad), Some(crate::strings::QI_ERROR), "军旗不在大本营须被拒");

        // 地雷移出后两行 -> 检出 LEI_ERROR
        let mut bad = lay.clone();
        bad.cells[cell_index(3, 0)] = Cell { rank: RANK_MINE, side: SIDE_BLUE, revealed: true };
        assert_eq!(validate_layout(&bad), Some(crate::strings::LEI_ERROR), "地雷不在后两行须被拒");

        // 炸弹放在己方第一行 -> 检出
        let mut bad = lay.clone();
        bad.cells[cell_index(0, 0)] = Cell { rank: RANK_BOMB, side: SIDE_BLUE, revealed: true };
        assert_eq!(validate_layout(&bad), Some("炸弹不能放在第一行"), "炸弹放第一行须被拒");
    }

}
