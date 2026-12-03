//! gametest — 完整对局自测（移植 C game_selftest.c：双 AI 走满，验胜负/和棋/困毙全路径）
//!
//! 基准：蓝/红各 ai_step（贪心同 ai_score，吃子族优先 ≥50 分），60 局收束到
//! 合法终局（胜/负/和/困毙之一，无非法状态）。移植到 Rust 把"行为对齐深度"拉高
//! （单测 42 → 完整对局回归），对齐 C 正向"对齐上限"证据。

use crate::state::{Cell, State, SIDE_BLUE, SIDE_RED, Side, Rank};
use crate::{ai, rules};

/// 单方走一步（暗棋先翻，明棋走子/吃子，贪心同 ai_score）。对齐 C ai_step。
/// ★ 2026-11-26 多步搜索：完整对局自测用 level=1（贪心，快）——本函数测【游戏稳定性/
///   规则收束】，非 AI 强度。AI 强度（深搜）由 ai_intelligence 探针（小局面，分支少）
///   与真机 G5 验收单独证明。level>=2 会走 negamax（1200 节点），debug 下 60 局 ×
///   100+ 步 × 深搜会拖垮测试（release 真机不受影响，仍走深搜）。
fn ai_step(st: &mut State, _me: Side, _level: u8) -> Option<(usize, usize, bool)> {
    // ★ ROUND_09 D1-N2 简化：ai_pick 是纯函数（不改 st），旧版双调两次结果必然相同——
    //   第一次返回 flip 时第二次还是 flip，第二次调用纯属冗余。直接返回唯一结果。
    //   ai_pick 内部已含"吃子族优先 + 翻棋候选回退"的贪心，无需外层再分流。
    ai::ai_pick(st, 1).map(|mv| (mv.from, mv.to, mv.is_flip))
}

/// 终局成因识别（FIX_QUEUE F-10 / 审计 D5-02）：判定一局终局是否由【困毙】造成。
///
/// 规则引擎没有独立的"困毙"winner 枚举——困毙走两条真实路径：
///   ① 某方无子可动/可翻 → `on_stalemate` → 对方胜（winner=Red/Blue），负方盘面仍处困毙态；
///   ② 双方无普通子（死局）→ `on_draw` → winner=Draw。
/// 旧代码用 `winner==None && stage==Over` 统计困毙，因两条路径都不会留下 winner=None，
/// 该条件结构恒假 = 虚设维度。这里改用 State 内的真实信号还原成因，让 stalemates 有语义。
///
/// `side_stalemated` 要求 stage==Play && winner==None（终局态会直接返回 false），
/// 故在克隆上还原到对局中再判定——不改规则引擎、不碰其他文件。
fn is_stalemate_terminal(st: &State) -> bool {
    use crate::state::Winner;
    match st.winner {
        Winner::Red | Winner::Blue => {
            // 困毙胜：负方（胜者反方）在终局盘面仍无子可动/可翻。
            // flag 胜/炸弹撞旗胜时负方通常仍有着法 → side_stalemated=false，正确归回 win_*。
            let loser = if st.winner == Winner::Red { SIDE_BLUE } else { SIDE_RED };
            let mut probe = st.clone();
            probe.stage = crate::state::Stage::Play;
            probe.winner = Winner::None;
            rules::side_stalemated(&probe, loser)
        }
        Winner::Draw => {
            // 和棋细分：cfg0 开且达 70 步无吃子 / 1000 步上限 = 步数和棋（普通 draw）；
            // 否则（双方无普通子的死局和棋）= 困毙。
            !(st.cfg[0] == 1 && (st.moves_since_eat >= crate::state::DRAW_MOVES_SINCE_EAT || st.total_moves >= crate::state::DRAW_TOTAL_MOVES))
        }
        // ★ ROUND_10 D5-N1：Winner::None 在本统计口径下不可达（未收敛局已被 ROUND_08 D5-N2
        //   排除在合法终局外，不会调用本判定），保留 true 仅为 match 穷尽的防御兜底。
        Winner::None => true,
    }
}

/// 完整对局自测（60 局，双 AI 走满，验证终局合法 + 困毙/和棋覆盖）
pub fn run_game_selftest(games: usize) -> (u32, u32, u32, u32) {
    run_game_selftest_mode(games, false)
}

/// ★ ROUND_04 D5-01 修复：按【发货模式】跑完整对局自测。
///   dark=false = 明棋 make_default_layout（旧行为，兼容既有判据）；
///   dark=true  = 暗棋 make_flip_layout + cfg 全开（发货默认 g_opt_mode=1），
///   覆盖用户实际"翻子定色→AI应着→困毙"链——旧自测只跑明棋，验收覆盖不到真实路径。
pub fn run_game_selftest_mode(games: usize, dark: bool) -> (u32, u32, u32, u32) {
    let mut win_red = 0u32;
    let mut win_blue = 0u32;
    let mut draws = 0u32;
    let mut stalemates = 0u32;

    for _g in 0..games {
        let mut st = if dark { make_flip_layout() } else { make_default_layout() };
        if dark { st.cfg = [1, 1, 1, 1, 1]; } // 发货默认全开（暗棋门槛 cfg4=1）
        st.turn = SIDE_BLUE;
        st.stage = crate::state::Stage::Play;
        let mut guard = 0;
        while st.stage == crate::state::Stage::Play && guard < 5000 {
            guard += 1;
            let me = st.turn; // 先读 turn 到局部（ai_step 借 st 后不能再读 st.turn）
            match ai_step(&mut st, me, 3) {
                Some((f, t, is_flip)) => {
                    if is_flip {
                        if rules::flip(&mut st, f).is_none() {
                            break;
                        }
                    } else if rules::try_move(&mut st, f, t).is_err() {
                        break;
                    }
                }
                None => break, // 无合法着法（困局）
            }
        }
        // 终局统计（F-10）：困毙不再依赖恒假的 winner==None，改用真实成因识别。
        // 每局恰好计入一个维度，保证 total==games（60 局判据不变）。
        match st.winner {
            crate::state::Winner::Red => {
                if is_stalemate_terminal(&st) { stalemates += 1 } else { win_red += 1 }
            }
            crate::state::Winner::Blue => {
                if is_stalemate_terminal(&st) { stalemates += 1 } else { win_blue += 1 }
            }
            crate::state::Winner::Draw => {
                if is_stalemate_terminal(&st) { stalemates += 1 } else { draws += 1 }
            }
            crate::state::Winner::None => {
                // ★ ROUND_08 D5-N2 修复：旧版无条件 stalemates+=1 把 guard=5000 截断的未收敛局
                //   也算合法终局 → total 恒==60 判据恒真。现只有 stage==Over 才算真困毙终局；
                //   仍 Play（guard 截断/无解未处理）不计入→ total<60 → 60局判据 FAIL 暴露问题。
                if st.stage == crate::state::Stage::Over { stalemates += 1; }
            }
        }
    }
    (win_red, win_blue, draws, stalemates)
}

/// ★ 审计 A6：通用 30 字节布局装载（规格 §0/§5.3）
/// 明棋 LAY：蓝 rank 原值/红 +0xc，revealed=1，side 已定
/// 暗棋 FLIP：双方 side=SIDE_UNKNOWN(0xFF)，revealed=0，rank 统一 raw（不 +0xc）
pub fn init_from_layout_30(layout: &[u8; 30], mode: u8) -> crate::state::State {
    use crate::state::{Cell, State, SIDE_BLUE, SIDE_RED, MODE_FLIP};
    let mut st = State::new();
    st.mode = mode;
    st.turn = SIDE_BLUE;
    st.stage = crate::state::Stage::Play;
    st.winner = crate::state::Winner::None;
    st.cfg = [1, 1, 1, 1, 1];
    st.moves_since_eat = 0;
    st.total_moves = 0;
    st.mines_cleared = [0, 0];
    st.pieces_left = [0, 0];
    let flip = mode == MODE_FLIP;
    // ★ ROUND_40（用户裁决「暗棋只有翻棋后才有业务」+ 选「任意暗子可先翻·贴原文」）：
    //   暗棋开局**全 SIDE_UNKNOWN / 全未翻**（翻棋前无任何阵营业务），ai_side=UNKNOWN
    //   待首翻定色。暗藏色不写进 side 字段，而由**半区位置**隐含（state::hidden_side_of）：
    //   蓝半区 row0-5 藏蓝、红半区 row6-11 藏红；未翻子不可移动，故位置=原始半区。
    //   这样既贴 ruleflip「首翻任意子定色」，又因两半区各恰 1 司令→任方不可能两司令。
    if flip {
        st.ai_side = crate::state::SIDE_UNKNOWN;
    } else {
        st.ai_side = SIDE_RED; // 明棋沿用"AI 持红"历史口径
    }
    for (i, &v) in layout.iter().enumerate() {
        if v == 0 || v > 12 { continue; }
        let lrow = i / 5;
        let lcol = i % 5;
        // 明棋：红方 +0xc 编码、蓝方 raw、双方已翻；暗棋：双方 raw + UNKNOWN + 未翻
        let (side, rank, rev) = if flip {
            (crate::state::SIDE_UNKNOWN, v, false)
        } else {
            (SIDE_RED, v + 0x0c, true)
        };
        // 红方半区（i>=15 布局红方 15 字节 → device row6-10）
        let (dev_row, dev_col) = (6 + lrow, 4 - lcol);
        st.cells[dev_row * 5 + dev_col] = Cell { rank: Rank(rank), side, revealed: rev };
        // 蓝方半区（布局同一字节镜像到蓝方）
        let blue_side = if flip { crate::state::SIDE_UNKNOWN } else { SIDE_BLUE };
        let blue_rank = v;
        st.cells[(5 - lrow) * 5 + lcol] = Cell { rank: Rank(blue_rank), side: blue_side, revealed: rev };
    }
    st
}

/// ★ 原版默认【暗棋】布局（g_opt_mode=1，先手翻子定色）——与 make_default_layout 同一
///   JQ_DEFAULT_LAY[30]，但 side=SIDE_UNKNOWN(0xFF) / revealed=0 / raw rank（不 +0xc）。
///   orig_human.png 真机实锤：原版开局是绿色方块背面，不是明棋圆形带字。
pub fn make_flip_layout() -> State {
    let lay: [u8; 30] = [
        3, 7, 6, 5, 8, 10, 0, 9, 0, 1,
        2, 10, 0, 9, 5, 4, 0, 6, 0, 7,
        8, 3, 4, 9, 11, 11, 12, 11, 8, 7,
    ];
    init_from_layout_30(&lay, crate::state::MODE_FLIP)
}

/// 默认布局（C jq_default_lay.h JQ_DEFAULT_LAY[30] + layout.c:63-90 装载语义）
/// 每个布局字节 i（0-29）→ 蓝方 (5-lrow, lcol) + 红方 (6+lrow, 4-lcol)，红 rank+0xc。
/// lrow=i/5, lcol=i%5；v=0 跳过（行营空位）；v>12 脏字节拒（装载即拒）。
pub fn make_default_layout() -> State {
    let lay: [u8; 30] = [
        3, 7, 6, 5, 8, 10, 0, 9, 0, 1,
        2, 10, 0, 9, 5, 4, 0, 6, 0, 7,
        8, 3, 4, 9, 11, 11, 12, 11, 8, 7,
    ];
    let mut st = State::new();
    st.mode = crate::state::MODE_LAY;
    st.cfg = [1, 1, 1, 1, 0]; // 明棋
    for (i, &v) in lay.iter().enumerate() {
        if v == 0 {
            continue; // 行营空位
        }
        if v > crate::state::RANK_TOP.0 {
            continue; // 脏字节拒（B01-039/040）
        }
        let lrow = i / 5;
        let lcol = i % 5;
        // 蓝方：(5-lrow, lcol)
        let b_row = 5 - lrow;
        let b_idx = b_row * 5 + lcol;
        st.cells[b_idx] = Cell { rank: Rank(v), side: SIDE_BLUE, revealed: true };
        // 红方：(6+lrow, 4-lcol)，rank+0xc
        let r_row = 6 + lrow;
        let r_col = 4 - lcol;
        let r_idx = r_row * 5 + r_col;
        st.cells[r_idx] = Cell { rank: Rank(v + 0x0c), side: SIDE_RED, revealed: true };
    }
    st
}

#[cfg(test)]
mod tests {
    use super::*;

    // ★ ROUND_04 D5-01：发货默认【暗棋】模式的 60 局自测——覆盖用户实际
    //   "翻子定色→AI应着→困毙"链（旧 game_selftest_60 只跑明棋，验收漏掉真实路径）
    #[test]
    fn game_selftest_60_dark() {
        let (wr, wb, dr, sm) = run_game_selftest_mode(60, true);
        let total = wr + wb + dr + sm;
        eprintln!("暗棋诊断: win_red={wr} win_blue={wb} draws={dr} stalemates={sm} total={total}");
        assert_eq!(total, 60, "暗棋 60 局全收束到合法终局（发货默认模式）");
    }

    // C game_selftest 基准：60 局全部合法终局（胜/和/困毙之一，无非法状态）
    #[test]
    fn game_selftest_60() {
        let (wr, wb, dr, sm) = run_game_selftest(60);
        let total = wr + wb + dr + sm;
        eprintln!("诊断: win_red={wr} win_blue={wb} draws={dr} stalemates={sm} total={total}");
        // 对齐 C game_selftest 判据：全收束到合法终局（胜/和/困毙之一，无 guard 截断非法态）
        assert_eq!(total, 60, "60 局全收束到合法终局（无 guard 截断非法态）");
        // 终局态合法性（stage=Over + winner 域合法）
        let mut st2 = make_default_layout();
        st2.turn = SIDE_BLUE;
        st2.stage = crate::state::Stage::Play;
        let mut g2 = 0;
        while st2.stage == crate::state::Stage::Play && g2 < 5000 {
            g2 += 1;
            let me = st2.turn;
            match ai_step(&mut st2, me, 3) {
                Some((f, t, fl)) => {
                    if fl {
                        rules::flip(&mut st2, f);
                    } else if rules::try_move(&mut st2, f, t).is_err() {
                        break;
                    }
                }
                None => break,
            }
        }
        assert!(st2.stage == crate::state::Stage::Over, "终局态 stage=Over");
        // ★ RTEST-004 修复：旧断言列尽 Winner 全部 4 变体 = 恒真（fuzztest.rs:35 同型已删）。
        //   改为有鉴别力的不变量：stage=Over 时胜者必须已决（Blue/Red/Draw），
        //   winner=None 表示对局未决却进了终局态 = 状态机不一致，须检出。
        assert!(st2.winner != crate::state::Winner::None,
            "终局 stage=Over 但 winner=None（状态机不一致，winner={:?}）", st2.winner);
        // 终局后 stage=Over（无非法 state 残留）
        let mut st = make_default_layout();
        st.turn = SIDE_BLUE;
        st.stage = crate::state::Stage::Play;
        let mut guard = 0;
        while st.stage == crate::state::Stage::Play && guard < 5000 {
            guard += 1;
            let me = st.turn;
            match ai_step(&mut st, me, 3) {
                Some((f, t, fl)) => {
                    if fl {
                        rules::flip(&mut st, f);
                    } else if rules::try_move(&mut st, f, t).is_err() {
                        break;
                    }
                }
                None => break,
            }
        }
        assert!(st.stage == crate::state::Stage::Over, "终局态 stage=Over");
    }

    // 布局合法性：每方 25 子，rank 域合法
    // ★ 审计 A6：暗棋开局初始化（全 0xFF + 未翻 + raw rank）
    #[test]
    fn flip_layout_all_unknown() {
        use crate::state::{MODE_FLIP, SIDE_UNKNOWN};
        let lay = [3u8,7,6,5,8, 10,0,9,0,1, 2,10,0,9,5, 4,0,6,0,7, 8,3,4,9,11, 11,12,11,8,7];
        let st = init_from_layout_30(&lay, MODE_FLIP);
        assert_eq!(st.mode, MODE_FLIP);
        let occupied: Vec<_> = st.cells.iter().filter(|c| !c.is_empty()).collect();
        assert!(!occupied.is_empty(), "暗棋布局有子");
        assert!(occupied.iter().all(|c| c.side == SIDE_UNKNOWN), "★ ROUND_40：暗棋全 SIDE_UNKNOWN（翻棋前零业务）");
        assert!(occupied.iter().all(|c| !c.revealed), "暗棋全未翻");
        assert!(occupied.iter().all(|c| c.rank <= Rank(12)), "暗棋 rank 用 raw（不 +0xc）");
        assert_eq!(st.ai_side, SIDE_UNKNOWN, "首翻前 ai_side=UNKNOWN（无阵营业务）");
        // ★ ROUND_40：暗藏色按半区隐含（非 side 字段）——蓝区 row<6 藏蓝、红区 row>=6 藏红
        for (i, c) in st.cells.iter().enumerate() {
            if c.is_empty() { continue; }
            let row = i / 5;
            let expect = if row < 6 { SIDE_BLUE } else { SIDE_RED };
            assert_eq!(crate::state::State::hidden_side_of(i), expect, "cell{i} (row{row}) 暗藏色应为 {expect:?}");
        }
    }

    #[test]
    fn default_layout_valid() {
        let st = make_default_layout();
        let blue = st.cells[..30].iter().filter(|c| !c.is_empty()).count();
        let red = st.cells[30..].iter().filter(|c| !c.is_empty()).count();
        assert_eq!(blue, 25, "蓝方 25 子");
        assert_eq!(red, 25, "红方 25 子");
        // 红方编码域 13-24（rank+0xc）
        for c in st.cells[30..].iter().filter(|c| !c.is_empty()) {
            assert!(c.rank >= Rank(13) && c.rank <= Rank(24), "红方 rank+0xc 编码域");
        }
    }
}
