//! rules::action — 动作执行域（从 rules/mod.rs 拆出，ROUND_重构）。
//! try_move（走子执行 + 结算）+ can_select/can_flip/flip（翻棋）+ side_stalemated/侧 has_normal
//! + on_draw/on_flag_capture/on_stalemate（终局判定）+ winner_from_side。
//! 依赖 legality 域（move_legal/validate_layout）+ rail 域（move_path）+ board/state。
//! pub API 保 rules::try_move/can_flip/flip/on_draw 等不变（mod.rs glob re-export）。
use crate::board::{cell_col, cell_index, cell_row, is_base, is_camp, N_CELLS};
use crate::state::{rank_of, side_valid, Cell, Ev, Rank, RANK_BOMB, RANK_EMPTY, RANK_FLAG, RANK_MINE, RANK_TOP, RANK_WORKER, Side, SIDE_BLUE, SIDE_RED, SIDE_UNKNOWN, Stage, State, Winner, MODE_FLIP};
use crate::rules::legality::{move_legal, validate_layout}; // legality 域（try_move/can_flip 调）
use crate::rules::rail::move_path; // rail 域
use crate::rules::MoveError; // MoveError 定义在 rules 根（mod.rs）
pub fn try_move(st: &mut State, from: usize, to: usize) -> Result<Ev, MoveError> {
    if from == to || from >= N_CELLS || to >= N_CELLS {
        return Err(MoveError::BadIndices);
    }
    if !move_legal(st, from, to, Some(st.turn)) {
        return Err(MoveError::IllegalMove);
    }
    // ★ ROUND_46：目标未翻暗子（大本营翻出子撞开）→ 临时揭示 → 重跑 move_legal（目标已明，
    //   安全岛/雷旗门槛/同色拒 全部生效）→ 非法则回滚揭示（无 info-leak，不消耗回合）；
    //   合法则保持揭示并按真 rank 结算（下方正常分支接管）。
    {
        let dst0 = st.cells[to];
        if st.mode == crate::state::MODE_FLIP && !dst0.is_empty() && !dst0.revealed {
            let hidden_side = if dst0.side == SIDE_UNKNOWN {
                crate::state::State::hidden_side_of(to)
            } else {
                dst0.side
            };
            st.cells[to].side = hidden_side;
            st.cells[to].revealed = true;
            if !move_legal(st, from, to, Some(st.turn)) {
                st.cells[to].side = dst0.side;
                st.cells[to].revealed = false;
                return Err(MoveError::IllegalMove);
            }
        }
    }
    let src = &st.cells[from];
    let sr = rank_of(src);
    let dst = &st.cells[to];
    let dr = rank_of(dst);
    let me = src.side;
    if !side_valid(me) {
        // ★ ROUND_11 D1-N2：此分支在当前调用链不可达——上方 move_legal(Some(st.turn))
        //   已校验 turn 合法且 src.side==turn，故 me 必合法。保留作防御（外部若绕过
        //   move_legal 直调 try_move 传脏子，仍有明确失败而非越界），不当活代码计。
        return Err(MoveError::IllegalTurn);
    }
    // 快照两侧 cell（避免后续改 st 字段时持 &st.cells 冲突）
    let src_cell = *src;
    let dst_cell = *dst;

    let ev = if dst_cell.is_empty() {
        // 空目标：互换（from←to=0，to←src）
        st.cells[to] = src_cell;
        st.cells[from] = Cell::empty();
        st.moves_since_eat += 1;
        Ev::Move
    } else if sr == RANK_BOMB || dr == RANK_BOMB {
        // 炸弹同归 —— RRULE-001：不再读 dst_side（见下方裁定注释）
        // ★ ROUND_39（用户裁决 R-04）+ ROUND_41（未翻零业务）：
        //   ① 已翻明军旗在 move_legal 已被拒（非法着法），不会走到这里；
        //   ② 未翻暗子（含暗旗）在 move_legal 已被拒（零业务），不会走到这里。
        //   故炸弹分支只处理"已翻明非旗"目标 → 双格清空、双方消失。
        st.cells[from] = Cell::empty();
        st.cells[to] = Cell::empty();
        st.moves_since_eat = 0;
        Ev::Bomb
    } else if dr == RANK_FLAG {
        // 吃旗
        if st.cfg[3] == 1 {
            // cfg3 开：扛旗即胜
            on_flag_capture(st, me);
            // ★ ROUND_52d 审计发现 2（防御）：`move_legal` 前置守卫（stage==Play && winner==None）
            //   保证 `on_flag_capture` 必置 Over；若未来改为"某种情况不置 Over"，此断言在
            //   debug 构建捕获——否则该分支会 `return Ok(Ev::Flag)` 且不改盘/不切 turn（部分状态）。
            debug_assert!(st.stage == Stage::Over);
            if st.stage == Stage::Over {
                st.cells[to] = src_cell;
                st.cells[from] = Cell::empty();
                st.total_moves += 1;
                st.moves_since_eat = 0;
                // ★ ROUND_52（P0）：切 turn——旧版漏切 → `terminal` 把 winner 误判为
                //   "轮到的方"（实际是"刚走的那方"赢了）→ negamax 扛旗评分反转
                //   （本该 MATE 成了 -MATE，AI 永远不扛旗）。
                st.turn = me.opposite();
            }
            return Ok(Ev::Flag);
        } else {
            // cfg3 关：走子正常收口，不判胜
            st.cells[to] = src_cell;
            st.cells[from] = Cell::empty();
            st.turn = me.opposite();
            st.total_moves += 1;
            st.moves_since_eat = 0;
            stalemate_after(st);
            return Ok(Ev::Flag);
        }
    } else if dr == RANK_MINE {
        // 地雷
        if sr == RANK_WORKER && st.cfg[2] == 1 {
            // 工兵挖雷（cfg2 开）：工兵留位，雷消失
            st.cells[to] = src_cell;
            st.cells[from] = Cell::empty();
            st.mines_cleared[me as usize] += 1;
            st.moves_since_eat = 0;
            Ev::Mine // 挖雷（码 EV_MINE=5，名级 Junqi.Move 与 EV_MOVE 同名不同码）
        } else {
            // 非工兵撞雷 或 cfg2 关：送死（雷不消失，无子被吃 → 不清零 moves_since_eat）
            st.cells[from] = Cell::empty();
            Ev::Dead
        }
    } else {
        // 普通吃子比较（rank 小=强）
        if sr < dr {
            // 大压小：src 吃 dst
            st.cells[to] = src_cell;
            st.cells[from] = Cell::empty();
            st.moves_since_eat = 0;
            Ev::Eat
        } else if sr > dr {
            // src 被吃
            st.cells[from] = Cell::empty();
            st.moves_since_eat = 0;
            Ev::Dead
        } else {
            // 同级互杀（双格清空，EV_EAT 非 BOMB——对齐原版事件名）
            st.cells[from] = Cell::empty();
            st.cells[to] = Cell::empty();
            st.moves_since_eat = 0;
            Ev::Eat
        }
    };

    // ★ ROUND_37（W-08）：维护"本局移动进入大本营"标记。
    //   源格若是大本营且子已移出 → 清标记（子离开大本营）；
    //   落点若是大本营 → 置标记（本步移动进入 → 此后冻结）。
    if is_base(cell_row(from) as i32, cell_col(from) as i32) {
        st.enter_base[from] = false;
    }
    if is_base(cell_row(to) as i32, cell_col(to) as i32) && !st.cells[to].is_empty() {
        st.enter_base[to] = true;
    }

    // 通用收口（非终局路径：切 turn + 计数 + 收口）
    if st.stage == Stage::Play {
        st.turn = me.opposite();
        st.total_moves += 1;
        stalemate_after(st);
    }
    Ok(ev)
}

/// ★ 触摸首点选中判定（抽成桌面可测纯函数，根治 jni.rs android-only 测试盲区）
/// 已翻己方子可选走；暗棋模式下未翻暗子只要可翻即选中（二次点同格 → flip）。
/// 旧 jni.rs 内联判定只认 `side==turn && revealed`，导致默认暗棋开局全 0xFF 未翻
/// → 首点永远选不中 → 翻棋链不可达 → 人类与 AI 双双死锁，对局根本无法开始（P0）。
pub fn can_select_for_touch(st: &State, cell: usize) -> bool {
    if cell >= N_CELLS || st.cells[cell].is_empty() {
        return false;
    }
    let c = &st.cells[cell];
    if c.side == st.turn && c.revealed {
        return true; // 己方已翻子：可选走子
    }
    if st.mode == MODE_FLIP && !c.revealed {
        return can_flip(st, cell); // 暗棋未翻子：可翻即可选（定色归翻子方）
    }
    false
}

/// 翻棋合法性（规格 §5.2 / SPEC_RULES §3.1：暗棋所有背面子含军旗/地雷均可翻）
pub fn can_flip(st: &State, idx: usize) -> bool {
    use crate::state::Stage;
    if idx >= N_CELLS || st.stage != Stage::Play {
        return false;
    }
    // ★ RRULE-003 修复：翻棋门只应在暗棋模式生效——与 can_select_for_touch:403
    //   （要求 MODE_FLIP）对齐，消除同模块两套翻棋门判定相左。明棋模式正常无未翻子
    //   （全 revealed=true），此门不影响正常对局/困毙扫描。
    if st.mode != crate::state::MODE_FLIP {
        return false;
    }
    let c = &st.cells[idx];
    if c.is_empty() || c.revealed {
        return false;
    }
    // ★ ROUND_40（用户裁决「暗棋只有翻棋后才有业务」+ 贴 ruleflip 原文）：
    //   **任意暗子可翻**（含首手），不按 side 过滤——首翻前所有子 side=预分配色
    //   （ROUND_45e 全盘随机，非半区），本就没有己方/敌方概念（零业务靠 revealed）。
    //   ★ ROUND_57 更正：翻出子按**预分配色**（全盘随机布局 side 预置）定 side——
    //   不随翻子方改变，暗藏色不按半区（跨半区可翻，见 dark_random_board_first_flip_assigns_side）。
    true
}

/// 翻棋执行（规格 §5：首翻定色 + revealed + 切 turn + 收口，不计步）
///
/// ★ ROUND_2-A 修正（P1，P2-02 缺口真闭合）：旧返回 `bool` → **事件码在规则层无法产出**，
///   `Ev::Flip` 只能在 jni 分发层 `cnt.record(Ev::Flip)` 产生（不可桌面断言）。
///   改为 `Option<Ev>`：成功 = `Some(Ev::Flip)`（规则层即产出事件码，与 jni 记录同源）、
///   不可翻 = `None`。副作用链「翻棋 → 事件码」由此可在规则层机械对拍（`evtest::dark_flip`）。
///   jni 仍按 `is_some()` 判断成功（语义不变），另把返回的 `Ev` 交给 `cnt.record`（单一真值源）。
pub fn flip(st: &mut State, idx: usize) -> Option<crate::state::Ev> {
    if !can_flip(st, idx) {
        return None;
    }
    // ★ ROUND_40：暗藏色=预分配色（ROUND_45e 全盘随机布局 side 预置；★ ROUND_57 更正：
    //   非半区固定——ROUND_52d 续半区固定已回退，原版=全盘随机+首翻定色）。
    // ★ ROUND_45e（用户裁决"暗棋随机"）：未翻子 side 已有**预分配色**（random_flip_layout）
    //   则直接 reveal（颜色预分配，不靠半区）；兼容旧测试布局（side=UNKNOWN → 半区隐含色）。
    let hidden = if st.cells[idx].side == SIDE_UNKNOWN {
        crate::state::State::hidden_side_of(idx)
    } else {
        st.cells[idx].side
    };
    {
        let c = &mut st.cells[idx];
        c.side = hidden; // 定为暗藏色/预分配色（翻棋后才"有业务"）
        c.revealed = true;
    }
    // ★ ROUND_40：首翻定双方阵营——先手方=翻出暗藏色，AI 方=反色（动态，不再硬编码红方）
    if st.ai_side == SIDE_UNKNOWN {
        st.ai_side = hidden.opposite();
        st.turn = st.ai_side; // 切到对手（人机=AI 方）行动
    } else {
        st.turn = st.turn.opposite();
    }
    stalemate_after(st); // 翻棋收口（和棋+困毙），不切计步（§4.2）
    Some(crate::state::Ev::Flip) // ★ ROUND_2-A：规则层产出事件码（与 jni cnt.record 同源）
}

/// 某方困毙（规格 §4.1：无子可动/可翻 → 该方负）
pub fn side_stalemated(st: &State, side: Side) -> bool {
    if !side_valid(side) || st.stage != Stage::Play {
        return false;
    }
    if matches!(st.winner, Winner::Blue | Winner::Red | Winner::Draw) {
        return false; // 已终局
    }
    // 还有未翻暗子可翻 → 未困毙
    // ★ 困毙"可翻"集合 = can_flip 集合（ROUND_20/21 修正后：暗棋所有背面子含军旗/地雷均可翻）。
    //   ROUND_22 D5-N2：加 mode 门——明棋 MODE_LAY 下 can_flip 恒 false（无翻子动作），
    //   脏档（MODE_LAY+未翻子）不能把未翻子算"还能翻"→ 否则 can_flip/can_sel/can_move 全 false
    //   却 stalemated=false = softlock。明棋正常无未翻子，此门只影响脏档。
    let can_flip_mode = st.mode == crate::state::MODE_FLIP;
    for c in st.cells.iter() {
        // ★ ROUND_45e：随机布局未翻子 side 有预分配色 → 未翻即可翻（can_flip 任意未翻，
        //   ROUND_40 已推翻"只翻己方"），零业务靠 revealed（不靠 side==0xFF）。
        if can_flip_mode
            && !c.is_empty()
            && !c.revealed
        {
            return false; // 暗棋未翻己方/未定色子可翻 → 未困毙
        }
    }
    // 还有可动子（忽略回合扫描）→ 未困毙
    for f in 0..N_CELLS {
        let c = &st.cells[f];
        if c.is_empty() {
            continue;
        }
        let cr = rank_of(c);
        if cr == RANK_FLAG || cr == RANK_MINE {
            continue; // 旗/雷不可动
        }
        // 暗棋：源须已揭示 + 侧匹配（ROUND_45e：未翻零业务靠 revealed，不靠 side==0xFF）
        if !c.revealed {
            continue;
        }
        if c.side != side {
            continue;
        }
        for t in 0..N_CELLS {
            if move_legal_for_stalemate(st, f, t) {
                return false;
            }
        }
    }
    true
}

/// 困毙扫描专用：走子合法性（RRULE-006 命名修正：旧名 `_ignore_flip_gate` 误导——
///   实际并未跳过暗棋揭示门，而是直接复用 move_legal 的前置门判断"该方已翻子能否走"）
pub(crate) fn move_legal_for_stalemate(st: &State, from: usize, to: usize) -> bool {
    // 复用 move_legal 的回合忽略 + 暗棋源揭示门：move_legal 已含 `!src.revealed||side==0xFF→false`，
    // 困毙扫描需"已揭示己方子能否走"——直接调 move_legal(-1) 即可（前置门自动拦 0xFF/未翻）
    move_legal(st, from, to, None)
}

/// 某方仍有普通子（规格 §4.1：双方无普通子→Draw；存在性非可动性）
pub fn side_has_normal(st: &State, side: Side) -> bool {
    for c in st.cells.iter() {
        if c.is_empty() {
            continue;
        }
        // ★ ROUND_34：未翻暗子 = 潜在普通子，一律续局（不透视预设 rank——暗棋未翻子
        //   rank 保密，不能用它判雷/旗）。ROUND_45e：零业务靠 revealed。
        if !c.revealed {
            return true; // 未翻暗子：潜在普通子，续局
        }
        if c.side != side {
            continue;
        }
        let mut r = rank_of(c);
        // ★ RRULE-005 标注：rank_of（state.rs）已保证返回 rank ≤ RANK_TOP(12)，
        //   故下面 r > RANK_TOP 分支在正常路径恒假（红方 +0xc 编码在 rank_of 里已还原）。
        //   保留此分支作脏数据兜底 + C-faithful 对齐，勿误以为它处理常规红方 rank。
        if side == SIDE_RED && r > RANK_TOP {
            r = Rank(r.0 - 0x0c); // 红方 +0xc 归一（正常路径不可达，脏值兜底）
        }
        if r == RANK_MINE || r == RANK_FLAG {
            continue;
        }
        return true; // rank 1-10（含炸弹）= 普通子
    }
    false
}

/// 终局收口（规格 §4.1 / SPEC_RULES §3.4）
///
/// ★ ROUND_37 R-10 裁决（依据 = rulelay/ruleflip 原文**条款顺序**）：
///   「棋子被吃光、军旗被扛、**无棋可走都会被判负**。连续 70 步没有吃子，判和。
///     双方总步数达到 1000 步，判和。」——胜负句在和棋句**之前**。
///   故优先级：**困毙判负 > 和棋**。旧实现先判和再判困毙 → 同一手既达成困毙又到
///   70/1000 步时误判和棋（困毙方逃脱判负）。现按原文顺序反转。
pub(crate) fn stalemate_after(st: &mut State) {
    if st.stage != Stage::Play {
        return;
    }
    // ① 双方均无普通子 → Draw（R-08 特例优先）：
    //    从"杀光对方所有能移动的棋子则胜"推导——双方可动子都被杀光 → 谁也无法达成胜法。
    //    这是**双困毙特例**，必须先于单方困毙判定，否则"双方只剩雷/旗"会被判先手方负
    //    （而非和棋）——原版 R-08 判据钉死的正是这个结果。
    if !side_has_normal(st, SIDE_BLUE) && !side_has_normal(st, SIDE_RED) {
        on_draw(st);
        return;
    }
    // ② 困毙判负（原文胜负句）—— 当前方无棋可走 → 对方胜
    if side_stalemated(st, st.turn) {
        on_stalemate(st, st.turn);
        return;
    }
    // ③ 和棋（cfg0 开）：70 步无吃子 或 总 1000 步（原文和棋句，末位）
    if st.cfg[0] == 1 && (st.moves_since_eat >= crate::state::DRAW_MOVES_SINCE_EAT || st.total_moves >= crate::state::DRAW_TOTAL_MOVES) {
        on_draw(st);
    }
}

/// 和棋（规格 §4.1：winner=Draw, stage=Over）
/// ★ C 双守卫（B01-065/066）：stage!=PLAY 拒收 + winner!=NONE 拒收（防脏 winner 被覆盖/重复终局副作用）
pub fn on_draw(st: &mut State) {
    if st.stage != Stage::Play {
        return;
    }
    if !matches!(st.winner, Winner::None) {
        return;
    }
    st.winner = Winner::Draw;
    st.stage = Stage::Over;
}

/// 吃旗胜（规格 §4.1：攻方胜）
pub(crate) fn on_flag_capture(st: &mut State, me: Side) {
    if st.stage != Stage::Play {
        return; // 双终局叠加：stage 已 OVER 拒收（攻子入位不回滚）
    }
    // ★ ROUND_13 D5-N1：补 winner 双守卫（对齐 on_draw/on_stalemate）——
    //   脏档 stage=Play + winner 已决时，不得被扛旗覆盖已决胜负。
    if !matches!(st.winner, Winner::None) {
        return;
    }
    st.winner = winner_from_side(me);
    st.stage = Stage::Over;
}

/// 困毙（规格 §4.1：无棋可走方负，对方胜）
pub fn on_stalemate(st: &mut State, loser_side: Side) {
    // ★ F6: 对齐 C jq_on_stalemate 的 SIDE_VALID 守卫——Unknown 传入应拒绝而非误判红胜
    if !loser_side.is_valid() {
        return;
    }
    if st.stage != Stage::Play {
        return;
    }
    if !matches!(st.winner, Winner::None) {
        return;
    }
    st.winner = winner_from_side(loser_side.opposite());
    st.stage = Stage::Over;
}

// ---- 阵营→Winner 辅助（自由函数，跨模块不给 state::Winner 加 impl）----
pub(crate) fn winner_from_side(s: Side) -> Winner {
    if s == SIDE_BLUE {
        Winner::Blue
    } else {
        Winner::Red
    }
}
