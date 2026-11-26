//! ai — 人机对战 AI 贪心决策（规格 §9）
//!
//! 评分表（ai_score）+ 暗棋不透视语义。对齐 C rules.c ai_score（§9.2 评分表）。

use crate::board::N_CELLS;
use crate::rules;
use crate::state::{rank_of, RANK_BOMB, RANK_EMPTY, RANK_FLAG, RANK_MINE, RANK_TOP, RANK_WORKER, SIDE_RED, SIDE_UNKNOWN, State};

/// 阵营感知 rank 还原（裸 rank_norm：>24 钳 RANK_TOP；>12 还原 -0xc）
fn rank_norm(v: i32) -> i32 {
    if v > RANK_TOP.0 as i32 + 0x0c {
        RANK_TOP.0 as i32
    } else if v > RANK_TOP.0 as i32 {
        v - 0x0c
    } else {
        v
    }
}

/// AI 决策结果（走子或翻棋）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Move {
    pub from: usize,
    pub to: usize,
    pub is_flip: bool,
}

/// 贪心单步决策（规格 §9.1：遍历所有合法 (from,to) 取 ai_score 最高分者）。
///
/// 参数：
///   - `st`：当前对局状态（turn 须为 AI 方=RED，调用方守卫，§9.3 门控）
///   - `level`：难度（1=新手区弱/被动游走，≥2=贪心最优；对齐 C ui_opt_get_level）
///
/// 返回：
///   - `Some(Move)`：选中走子（is_flip=false）或翻棋（is_flip=true, from==to）
///   - `None`：无合法着法（困局兜底，调用方判困毙）
///
/// 语义（对齐 C jni_bridge.c ai_pick:309）：
///   ① 走子候选：遍历 AI 方已翻子（side==me 且 revealed），跳过旗/雷源，
///      对每个合法目标（rules::can_move + 暗棋未翻暗子目标过滤）算 ai_score，
///      取最高分（bs）；新手区额外记"sc>=2 取最小"（ws）被动游走。
///   ② 难度分流：level==1 → 新手区优先 ws（被动），无则 bs 兜底；level>=2 → 贪心 bs。
///   ③ 无走子 → 翻棋候选（遍历未翻子，接受 0xFF 定色归 me + 己方暗子，含军旗/地雷）。
pub fn ai_pick(st: &State, level: u8) -> Option<Move> {
    // ★ 2026-11-26 多步搜索：level>=2（中等/困难）走 negamax 深搜，替代单步贪心。
    //   level1（新手）保持被动贪心（规格难度分流，新手区不主动吃子/不深算）。
    if level >= 2 {
        if let Some(m) = search_pick(st, level) {
            return Some(m);
        }
        // 深搜无着（预算内无合法着）→ 回退贪心兜底（极少）
    }
    let me = st.turn; // 调用方须传 AI 方（RED）
    let mut bf = None; // 贪心最优走子 (from, to)
    let mut bs: i32 = -1;
    let mut wf = None; // 新手档走子（★ ROUND_18：改为取 eff 最大=走远，不再取最小）
    let mut ws: i32 = -1;

    for i in 0..N_CELLS {
        let c = &st.cells[i];
        if c.rank == RANK_EMPTY || c.side != me || !c.revealed {
            continue;
        }
        let r = i32::from(rank_of(c));
        if r == RANK_FLAG.0 as i32 || r == RANK_MINE.0 as i32 {
            continue; // 旗/雷源不可走
        }
        for t in 0..N_CELLS {
            if t == i {
                continue;
            }
            if !rules::can_move(st, i, t) {
                continue;
            }
            let d = &st.cells[t];
            // ★ ROUND_22 P1 修复（AI 死锁根治）：删旧"暗棋未翻目标不入候选"限制。
            //   旧注释称"与 move_legal 拦截语义一致"是误述——rules.rs 早就允许撞暗子
            //   （R26-Q7 移除不可撞限制）。AI 拒吃暗子但 can_move=true + 困毙不判 +
            //   ai_pick=None 时 OnTimer 不动作也不复查 → 玩家可感知"电脑不走卡住"（Probe 实证）。
            //   不透视由 ai_score 保证（暗目标恒返 2，不读真 rank），无需此处再拦。
            let sc0 = match ai_score(c.rank.0 as i32, d.rank.0 as i32, d.revealed) {
                Some(v) => v,
                None => continue, // 脏输入/不可走源（原 -2/-1 哨兵）跳过，不污染
            };
            // ★ 2026-11-26 AI 智力改进：对真实吃子做落点安全/交换评估（防"挂子"）。
            //   空移/暗子目标/非吃子 → exchange_adjust 原分返回，不改变基线。
            let sc = exchange_adjust(st, i, t, me, sc0);
            // ★ 用户 2026-11-24 指正"电脑在直线轨道一步一走"：ai_score 对空格恒返 2，
            //   故 sc>bs 只取遍历到的第一个空格（通常相邻一步），AI 从不沿铁路滑到远处。
            //   修：对【纯空移】（目标空格）按移动距离给额外偏好——同样空移，走得更远的优先。
            //   吃子/挖雷/扛旗分（700/1000）远大于空移偏好，吃子仍优先；不破坏难度分流。
            let move_dist = (crate::board::cell_row(t) as i32 - crate::board::cell_row(i) as i32).abs()
                + (crate::board::cell_col(t) as i32 - crate::board::cell_col(i) as i32).abs();
            // ★ 用户 2026-11-24 反馈"直线还是只能一步走和吃子"：AI 吃子评分（1000/900/700）
            //   对同分目标恒取遍历先遇到的【最近格】→ 观感一步一挪。修：对真实吃子（sc≥100）
            //   也加距离偏好——同分时优先沿铁路滑到【远】目标，有真人对局的走位感。
            //   不碰 sc<100（空移2/吃暗子2/送死1）语义，避免改变"新手不吃暗子/不送死"基线。
            let eff = if d.rank == RANK_EMPTY || sc >= 100 { sc + move_dist } else { sc };
            if eff > bs {
                bs = eff;
                bf = Some((i, t));
            }
            // ★ ROUND_18 审计修复（wf 方向纠正）：旧版 wf"取最小分"与距离奖励结合后
            //   反而选【最近空格】→ level=1（默认）仍一步一走。
            //   修：wf 只在【空移候选】中取 eff 最大（走远），保持"新手不主动吃子"语义
            //   —— 吃子由 bf 主导（level1 的 wf 优先即不吃子），空格里则选最远合法格。
            if eff >= 2 && d.rank == RANK_EMPTY && eff > ws {
                ws = eff;
                wf = Some((i, t));
            }
        }
    }

    // 难度分流
    if level == 1 {
        if let Some((f, t)) = wf {
            return Some(Move { from: f, to: t, is_flip: false });
        }
        if let Some((f, t)) = bf {
            if bs >= 1 {
                return Some(Move { from: f, to: t, is_flip: false });
            }
        }
    } else if let Some((f, t)) = bf {
        if bs >= 1 {
            return Some(Move { from: f, to: t, is_flip: false });
        }
    }

    // 无走子 → 翻棋候选（接受 0xFF 定色归 me + 己方暗子）
    // ★ ROUND_20 P2：删旧"军旗不可翻"排除（暗棋下军旗是背面可翻，与 can_flip 一致，
    //   防仅剩暗军旗时 AI 无着 softlock）
    for i in 0..N_CELLS {
        let c = &st.cells[i];
        if c.rank == RANK_EMPTY || c.revealed {
            continue;
        }
        if c.side != me && c.side != SIDE_UNKNOWN {
            continue;
        }
        if rules::can_flip(st, i) {
            return Some(Move { from: i, to: i, is_flip: true });
        }
    }

    // 空移兜底 ★ RRULE-007 标注：bf=Some 需 sc>bs（bs 初值 -1），而 ai_score 对合法着法
    //   恒返回 ≥1 ⇒ bf=Some 时 bs≥1 ⇒ 上方 L92/L97 必先 return，故此分支正常路径不可达。
    //   保留作脏数据/未来评分改动的防御兜底，勿误以为它是活跃选着路径。
    if let Some((f, t)) = bf {
        return Some(Move { from: f, to: t, is_flip: false });
    }
    None
}

/// AI 介入门控（规格 §9.3：仅人机 vs_ai 且 AI 方回合且 PLAY 阶段）
pub fn ai_enabled(st: &State, vs_ai: bool) -> bool {
    st.turn == SIDE_RED
        && matches!(st.stage, crate::state::Stage::Play)
        && vs_ai
}

/// 贪心单步评分（规格 §9.2）。
///
/// 返回分数：
///   +1000 吃子（src 强压 dst 弱，含炸弹撞旗 10<12）
///    +900 同级互杀（含炸弹撞炸弹）
///    +800 炸弹同归（炸弹撞普通子/炸弹撞雷）
///    +700 工兵挖雷
///       2 空移 / 暗棋未翻暗子（不透视）
///       1 送死（src 弱碰 dst 强 / 普通子撞雷）
///      -1 军旗/地雷源（不可走）
///      -2 脏输入（负 rank / src>24 / 空源）
///
/// 暗棋不透视：dst_rank 非空 且 dst_revealed=0 → 恒给 2（不按真 rank 透视敌子）。
/// 子力价值表（rank → 价值；rank 越小越强：1=司令最强 ... 8=排长最弱，
/// 9=工兵、10=炸弹、11=地雷、12=军旗）。
///
/// ★ 2026-11-26 AI 智力改进：把"所有吃子都 1000 / 同级都 900 / 炸弹都 800"的扁平
///   评分（用户实测"AI 智力差"根因之一：AI 拿炸弹打排长、拿司令撞司令同级互杀、无脑送子）
///   改为【材料价值感知】，让 AI：
///     ① 优先用廉价子吃高价值子（净得材料为正）
///     ② 不把司令/军长/炸弹浪费在排长/连长等低价值目标上（材料倒挂 → 低分/负分）
///     ③ 避免同级互杀亏子（双方同归于尽 = 我方也损失，低于空移）
fn material(rank: i32) -> i32 {
    match rank {
        1 => 300,   // 司令
        2 => 260,   // 军长
        3 => 220,   // 师长
        4 => 190,   // 旅长
        5 => 160,   // 团长
        6 => 130,   // 营长
        7 => 100,   // 连长
        8 => 70,    // 排长
        9 => 85,    // 工兵（挖雷 + 机动，略高于排长）
        10 => 240,  // 炸弹（可杀任何子，宝贵）
        11 => 120,  // 地雷（防御，不可动）
        12 => 5000, // 军旗（扛旗即胜）
        _ => 0,
    }
}

/// ★ 2026-11-26 AI 智力改进：落点安全 / 交换评估。
///
/// 对【真实吃子】候选（目标已翻开且非空），模拟该步后检查对方能否白吃或换掉我方落子：
///   - 对方能白吃/换掉（对方攻击子 rank 更小或为炸弹）且我方净材料为负（被反吃亏）→ 重罚 -400，
///     让 AI 不把子送到对方嘴里（"挂子"是用户可见的"智力差"第二根因）。
///   - 净得仍为正（用廉价子吃高价值子、被反吃仍赚）→ 不罚（是换子好棋）。
///   - 空移/暗子目标/非吃子 → 原分返回（不评估）。
///
/// 返回调整后分数（只在"挂子"时 < base，其余 == base）。
fn exchange_adjust(st: &State, from: usize, to: usize, me: crate::state::Side, base: i32) -> i32 {
    let d = &st.cells[to];
    // 只有"攻击已翻开敌子"才值得做交换评估（空移/暗子目标无信息，不评估）
    if d.is_empty() || !d.revealed {
        return base;
    }
    let mut st2 = st.clone();
    if rules::try_move(&mut st2, from, to).is_err() {
        return base;
    }
    let my = &st2.cells[to];
    if my.is_empty() {
        return base; // 攻击方同归/炸弹也死 → base 已含同级/炸弹语义
    }
    let myr = rank_of(my).0 as i32;
    if myr == RANK_FLAG.0 as i32 {
        return base; // 扛旗即胜，无安全顾虑
    }
    let opp = me.opposite();
    let mut threat = false;
    for o in 0..N_CELLS {
        let oc = &st2.cells[o];
        if oc.is_empty() || oc.side != opp || !oc.revealed {
            continue;
        }
        let or_ = rank_of(oc).0 as i32;
        if or_ == RANK_FLAG.0 as i32 || or_ == RANK_MINE.0 as i32 {
            continue;
        }
        if !rules::can_move(&st2, o, to) {
            continue;
        }
        // 对方能吃我落点：同rank（同级互杀=我方也死）或更小rank（白吃）或炸弹（同归换我）
        if or_ <= myr || or_ == RANK_BOMB.0 as i32 {
            threat = true;
            break;
        }
    }
    if !threat {
        return base;
    }
    // 对方能换掉/白吃我：净 = 受害方材料 - 我方攻击方材料（被反吃损失攻击方）
    let victim = material(rank_of(&st.cells[to]).0 as i32);
    let attacker = material(myr);
    let net = victim - attacker;
    if net > 0 {
        return base; // 廉价吃高价再被反吃仍净赚 → 是好交换，不罚
    }
    -400 // 白吃/亏本换：重罚，避免挂子
}

pub fn ai_score(src_rank: i32, dst_rank: i32, dst_revealed: bool) -> Option<i32> {
    // 脏输入拦截（规格 §9.2 哨兵 -2）
    if src_rank < 0 || dst_rank < 0 {
        return None;
    }
    if src_rank > 24 {
        return None;
    }
    // ★ RRULE-009 修复：dst_rank 上界守卫（与 src 对称）。save.rs:153 契约 rank∈[0,24]，
    //   脏目标 rank（存档/BT 注入 >24，如 255）此前经 rank_norm 钳到 12 被当军旗评 1000 分，
    //   AI 基于损坏数据决策。正常对局 rank≤24 不受影响。
    if dst_rank > 24 {
        return None;
    }
    if src_rank == 0 {
        return None; // 空源哨兵
    }
    let r = rank_norm(src_rank);
    // 军旗/地雷源不可走
    if r == RANK_FLAG.0 as i32 || r == RANK_MINE.0 as i32 {
        return None;
    }
    // 暗棋未翻暗子目标：不透视，恒 2
    if dst_rank != 0 && !dst_revealed {
        return Some(2);
    }
    // 空格目标：空移 2
    if dst_rank == 0 {
        return Some(2);
    }
    // 有目标子（已翻开）
    let dr = rank_norm(dst_rank);
    // 军旗：扛旗即胜（任何可及子，含炸弹——炸弹撞旗同归但攻方胜）
    if dr == RANK_FLAG.0 as i32 {
        return Some(5000);
    }
    if dr == RANK_MINE.0 as i32 {
        // 雷特判
        if r == RANK_WORKER.0 as i32 {
            return Some(250); // 工兵挖雷（好，但不及吃高价值子）
        }
        if r == RANK_BOMB.0 as i32 {
            return Some(30); // ★ 炸弹撞雷：亏（炸弹宝贵，旧 800 = 炸弹浪费根因）
        }
        return Some(-300); // ★ 普通子撞雷：送死重罚（旧 1 不够狠）
    }
    if r < dr {
        // 大压小：材料净得（用廉价子吃高价值子优先）。旧 1000 扁平 = AI 不区分
        // 司令吃排长 vs 排长吃司令，导致无脑浪费高价值子。
        // 系数 0.4：过度用高价值子吃低价值子仍会被明显压分（司令吃排长=100+70-120=50，
        // 排长吃司令=100+300-28=372），但保证"任意吃子"都高于空移(2)——不因过度惩罚
        // 而拒绝一切吃子（那样 AI 会永不进攻）。
        let mv = material(dr);
        let ma = material(r);
        return Some(100 + mv - (ma * 4) / 10);
    }
    if r == dr {
        // ★ 同级互杀：双方同归于尽 = 我方也损失（亏子）。旧 900 让 AI 无脑同级交换
        //   （用户实测"AI 智力差"根因）。降到 1（低于空移 2），除非无空移/无更优否则避免。
        return Some(1);
    }
    if r == RANK_BOMB.0 as i32 {
        // ★ 炸弹撞弱普通子：材料感知炸弹纪律。目标价值 ≥ 炸弹价值*0.6 才值得用，
        //   否则（炸弹打排长/连长）宁可不动（旧 800 = 炸弹浪费根因）。
        let mv = material(dr);
        let mb = material(r);
        if mv >= (mb * 6) / 10 {
            return Some(100 + mv - (mb * 4) / 10);
        }
        return Some(-40);
    }
    // 送死（攻击方更弱）：重罚（旧 1 不够狠，AI 敢拿排长撞司令）
    Some(-300)
}

// ═══════════════════════════════════════════════════════════════════════════
// ★ 2026-11-26 多步搜索（用户指正"AI 仍是贪心单步（非深搜）这么垃圾"）
//
// 旧 ai_pick = 1-ply 贪心：只看自己这一步，看不到"我吃子后对方吃回"的换子损失、
// 看不到"我走子后对方能吃我"的挂子。用户明确要求非单步。
//
// 实现：negamax + alpha-beta 剪枝 + 迭代加深 + 静态评估（材料 + 推进 + 挂子惩罚）。
//   - depth=2（level2）/ depth=4（level3，ROUND_31 从 3 提到 4 看穿缓慢陷阱）；
//     level1（新手）保持被动贪心（规格难度分流）。
//   - 暗棋诚实：搜索内只展开"确定性"着法（空格/已翻敌子/翻棋）；"吃未翻暗子"结果
//     未知，不入深层搜索（不透视），根节点给保守分（ai_score 暗棋档=2）。翻棋是
//     确定性公开信息（翻后双方可见），可入搜索。
//   - 节点预算：设备 AI 不能卡顿，超预算用已完成深度结果（fail-soft）。
// ═══════════════════════════════════════════════════════════════════════════

/// 搜索胜/负分（远超任何材料总和，避免误用为材料）
const MATE: i32 = 1_000_000;
const NEG_INF: i32 = -2_000_000;
const POS_INF: i32 = 2_000_000;

/// 节点预算（真机 AI 单次走子 ≤ 预算，防卡顿）。release 下 ~1200 节点 < 300ms。
/// 实测：branching~35（明棋），depth2 全展开 ~1225 节点；alpha-beta+排序后实际剪枝
/// 到数百；depth3 需预算控顶（fail-soft 用已完成深度）。
const MAX_NODES: usize = 1_200;

/// 迭代加深根搜索：对 st.turn（AI 方）选最优着法。
/// level>=2 走深搜；返回 None 仅当无任何合法着法（调用方判困毙兜底）。
fn search_pick(st: &State, level: u8) -> Option<Move> {
    let max_depth = if level >= 3 { 4 } else { 2 };
    let mut budget = NodeBudget::new(MAX_NODES);
    let mut best_move: Option<Move> = None;
    // 迭代加深：浅层先出可下着法（预算紧时也保证有合法着），深层细化。
    for depth in 1..=max_depth {
        let moves = gen_moves(st, true); // 根含不确定（吃未翻暗子）候选
        if moves.is_empty() {
            return best_move;
        }
        let mut cur_best: Option<Move> = None;
        let mut alpha = NEG_INF;
        for mv in &moves {
            // 不确定着法（吃未翻暗子）：诚实给保守分，不深搜（不透视暗子 rank）
            let uncertain = !mv.is_flip && !st.cells[mv.to].is_empty() && !st.cells[mv.to].revealed;
            let score = if uncertain {
                // 暗棋档保守分 2 + 距离微偏（与贪心一致：不因未知暗子改变走位）
                2
            } else {
                let mut child = st.clone();
                if !apply(&mut child, *mv) {
                    continue;
                }
                -negamax(&child, depth - 1, -POS_INF, -alpha, &mut budget)
            };
            if score > alpha {
                alpha = score;
                cur_best = Some(*mv);
            }
            if score > alpha {
                alpha = score;
                cur_best = Some(*mv);
            }
        }
        if let Some(m) = cur_best {
            best_move = Some(m);
        }
        if budget.exceeded() {
            break; // 预算耗尽：用已完成深度最佳（fail-soft）
        }
    }
    best_move
}

/// negamax（alpha-beta），返回 st.turn 视角分值。
fn negamax(st: &State, depth: i32, alpha: i32, beta: i32, budget: &mut NodeBudget) -> i32 {
    if budget.exceeded() {
        return evaluate(st);
    }
    budget.inc();
    if st.stage == crate::state::Stage::Over {
        return terminal(st);
    }
    if depth <= 0 {
        return quiescence(st, alpha, beta, budget, 8);
    }
    let mut moves = gen_moves(st, false); // 深层只展开确定性着法（诚实）
    if moves.is_empty() {
        return evaluate(st);
    }
    moves.sort_by_key(|m| order_key(st, m));
    let mut best = NEG_INF;
    let mut a = alpha;
    for mv in moves {
        let mut child = st.clone();
        if !apply(&mut child, mv) {
            continue;
        }
        let score = -negamax(&child, depth - 1, -beta, -a, budget);
        if score > best {
            best = score;
        }
        if best > a {
            a = best;
        }
        if a >= beta {
            break; // 剪枝
        }
    }
    best
}

/// 静态搜索（capture-only quiescence）：depth 用尽后只续吃子链，消除"地平线效应"——
/// 避免"我吃子 → 对方吃回"在叶节点被截断（这正是单步贪心漏掉的换子损失）。
/// ★ 2026-11-26：加节点预算 + 吃子深度上限（capture 链无限递归会拖垮真机）。
fn quiescence(st: &State, mut alpha: i32, beta: i32, budget: &mut NodeBudget, qdepth: i32) -> i32 {
    if budget.exceeded() || qdepth <= 0 {
        return evaluate(st);
    }
    budget.inc();
    let stand = evaluate(st);
    if stand >= beta {
        return beta;
    }
    if stand > alpha {
        alpha = stand;
    }
    let moves = gen_moves(st, false);
    let mut best = stand;
    for mv in moves {
        if mv.is_flip {
            continue; // 静态搜索只追吃子（翻棋是信息，非强制吃子链）
        }
        if st.cells[mv.to].is_empty() {
            continue; // 只追"吃子"（目标非空）
        }
        let mut child = st.clone();
        if !apply(&mut child, mv) {
            continue;
        }
        let score = -quiescence(&child, -beta, -alpha, budget, qdepth - 1);
        if score > best {
            best = score;
        }
        if best > alpha {
            alpha = best;
        }
        if alpha >= beta {
            break;
        }
    }
    best
}

/// 终局分值：从 st.turn 视角（负 = 当前方已输）。
fn terminal(st: &State) -> i32 {
    match st.winner {
        crate::state::Winner::Draw => 0,
        w if w == winner_of(st.turn) => MATE,
        _ => -MATE,
    }
}

fn winner_of(s: crate::state::Side) -> crate::state::Winner {
    if s == crate::state::SIDE_BLUE {
        crate::state::Winner::Blue
    } else {
        crate::state::Winner::Red
    }
}

/// 静态评估（从 st.turn 视角）：材料 + 推进（接近敌旗行）+ 行营安全奖励。
/// ★ 挂子惩罚不在此做——quiescence 已把"对方吃回"的吃子链扩展到叶（消除地平线效应），
///   静态评估若再 O(N²) 扫挂子既冗余又拖慢（每节点 3600 can_move，1600 节点 → 秒级）。
fn evaluate(st: &State) -> i32 {
    let me = st.turn;
    let opp = me.opposite();
    let mut s = 0i32;
    for i in 0..N_CELLS {
        let c = &st.cells[i];
        if c.is_empty() || !c.revealed {
            continue; // 未翻暗子 side=UNKNOWN 不计（公开信息外）
        }
        let row = crate::board::cell_row(i) as i32;
        let m = material(rank_of(c).0 as i32);
        // ★ 2026-11-26 用户"有营不进"：行营是安全岛（敌方不能吃行营中子），
        //   驻营子应得位置奖励——AI 才愿意进行营（旧版无奖励 → 永远不进行营，
        //   只知前进，把子暴露在敌方攻击下）。奖励适中（< 一次好吃子），
        //   让 AI 偏好安全位但不牺牲吃子机会。
        let camp = crate::board::is_camp(row, crate::board::cell_col(i) as i32);
        let bonus = if camp { CAMP_BONUS } else { 0 };
        if c.side == me {
            s += m + advance_bonus(me, row) + bonus;
        } else if c.side == opp {
            s -= m + advance_bonus(opp, row) + bonus;
        }
    }
    s
}

/// 推进奖励：接近敌旗行（蓝攻 row11，红攻 row0）给轻分，避免 AI 原地不进攻。
fn advance_bonus(side: crate::state::Side, row: i32) -> i32 {
    let r = if side == crate::state::SIDE_BLUE {
        row // 蓝在 0-5，越接近 11 越深入
    } else {
        11 - row // 红在 6-11，越接近 0 越深入
    };
    r * 2
}

/// ★ 2026-11-26 用户"有营不进"：行营安全奖励（驻营子被敌方保护，不可吃）。
///   取值：适中（< 一次低值吃子 ~70），让 AI 珍惜安全岛但不牺牲吃子机会。
///   实测（行为探针）：①"行营是唯一安全退路"时 AI 退营（search 已看到丢子）；
///   ②"前进也安全"时 AI 偏好进攻（深搜给渐进攻击高值，> 本奖励）——合理取舍；
///   ③"冒进缓慢陷阱"受 depth3 地平线限制（已知局限，见 AI_INTELLIGENCE_IMPROVEMENT.md）。
///   本奖励保证 AI 不因"行营无分"而完全无视安全岛。
const CAMP_BONUS: i32 = 40;

/// 着法排序键（升序 = 高分先搜，alpha-beta 剪枝效率关键）。
fn order_key(st: &State, mv: &Move) -> i32 {
    if mv.is_flip {
        return -5; // 翻棋中等优先（暗棋开局先翻子）
    }
    let c = &st.cells[mv.from];
    let d = &st.cells[mv.to];
    match ai_score(c.rank.0 as i32, d.rank.0 as i32, d.revealed) {
        Some(v) => -v,
        None => 0,
    }
}

/// 合法着法生成（st.turn 的走子 + 翻棋）。
/// include_uncertain=true（根）：含"吃未翻暗子"（诚实：根给保守分不深搜）；
/// include_uncertain=false（深层）：排除结果不确定的着法（不透视暗子）。
fn gen_moves(st: &State, include_uncertain: bool) -> Vec<Move> {
    let me = st.turn;
    let mut out = Vec::with_capacity(48);
    for i in 0..N_CELLS {
        let c = &st.cells[i];
        if c.rank == RANK_EMPTY || c.side != me || !c.revealed {
            continue;
        }
        let r = i32::from(rank_of(c));
        if r == RANK_FLAG.0 as i32 || r == RANK_MINE.0 as i32 {
            continue;
        }
        for t in 0..N_CELLS {
            if t == i {
                continue;
            }
            if !rules::can_move(st, i, t) {
                continue;
            }
            let d = &st.cells[t];
            if !include_uncertain && !d.is_empty() && !d.revealed {
                continue; // 吃未翻暗子：结果未知，不入深层搜索（诚实）
            }
            out.push(Move { from: i, to: t, is_flip: false });
        }
    }
    for i in 0..N_CELLS {
        let c = &st.cells[i];
        if c.rank == RANK_EMPTY || c.revealed {
            continue;
        }
        if c.side != me && c.side != SIDE_UNKNOWN {
            continue;
        }
        if rules::can_flip(st, i) {
            out.push(Move { from: i, to: i, is_flip: true });
        }
    }
    out
}

/// 应用着法（翻/走），返回是否成功（try_move 失败 → 不切 turn，调用方跳过）。
fn apply(st: &mut State, mv: Move) -> bool {
    if mv.is_flip {
        rules::flip(st, mv.from)
    } else {
        rules::try_move(st, mv.from, mv.to).is_ok()
    }
}

/// 合法着法枚举（公开，含不确定吃未翻暗子）——供数据层守恒/渗透等非 AI 强度判据用，
/// 避免这些判据依赖 AI 强度（深搜）导致测试过慢或与 AI 耦合。
pub fn legal_moves(st: &State) -> Vec<Move> {
    gen_moves(st, true)
}

/// 节点预算计数器（fail-soft：超预算用已完成深度结果，不卡真机）。
struct NodeBudget {
    nodes: usize,
    max: usize,
}
impl NodeBudget {
    fn new(max: usize) -> Self {
        Self { nodes: 0, max }
    }
    #[inline]
    fn inc(&mut self) {
        self.nodes += 1;
    }
    #[inline]
    fn exceeded(&self) -> bool {
        self.nodes >= self.max
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{Cell, Rank, MODE_LAY, SIDE_BLUE, SIDE_RED};

    // 规格 §9.2 评分表全档（对照 C ai_selftest 期望值）
    #[test]
    fn score_table() {
        // 明棋（revealed=true）——★ 2026-11-26 材料价值感知评分（见 material/ai_score 注释）
        // 师长(220)吃排长(70) = 100+70-88 = 82；同级=1；炸弹打司令(300)=100+300-96=304；
        // 工兵挖雷=250；军长(260)撞司令(300)送死=-300；普通子撞雷=-300；炸弹撞雷=30；空移=2。
        assert_eq!(ai_score(3, 8, true), Some(82), "师长吃排长（材料净得，非扁平1000）");
        assert_eq!(ai_score(6, 6, true), Some(1), "同级互杀（亏子，低于空移2，避免无脑换）");
        assert_eq!(ai_score(RANK_BOMB.0 as i32, 1, true), Some(304), "炸弹打司令（值得用）");
        assert_eq!(ai_score(RANK_WORKER.0 as i32, RANK_MINE.0 as i32, true), Some(250), "工兵挖雷");
        assert_eq!(ai_score(2, 1, true), Some(-300), "军长撞司令送死（重罚）");
        assert_eq!(ai_score(2, RANK_MINE.0 as i32, true), Some(-300), "普通子撞雷送死（重罚）");
        assert_eq!(ai_score(RANK_BOMB.0 as i32, RANK_MINE.0 as i32, true), Some(30), "炸弹撞雷（亏，炸弹纪律）");
        assert_eq!(ai_score(3, 0, true), Some(2), "空移");
        assert_eq!(ai_score(12, 0, true), None, "军旗源不可走");
        assert_eq!(ai_score(RANK_MINE.0 as i32, 0, true), None, "地雷源不可走");
        // 暗棋不透视
        assert_eq!(ai_score(3, 8, false), Some(2), "暗棋未翻暗子不透视");
        assert_eq!(ai_score(6, 6, false), Some(2), "暗棋未翻同级不透视");
        assert_eq!(ai_score(RANK_BOMB.0 as i32, 8, false), Some(2), "暗棋未翻炸弹不透视");
        // 炸弹撞旗（dr==FLAG → 5000 扛旗即胜档）
        assert_eq!(ai_score(RANK_BOMB.0 as i32, RANK_FLAG.0 as i32, true), Some(5000), "炸弹撞旗=扛旗即胜 5000");
    }

    // 规格 §9.2 脏输入哨兵
    #[test]
    fn score_dirty_input() {
        assert_eq!(ai_score(-1, 8, true), None, "负 src");
        assert_eq!(ai_score(3, -1, true), None, "负 dst");
        assert_eq!(ai_score(0, 8, true), None, "空源");
        assert_eq!(ai_score(25, 8, true), None, "src>24 脏");
    }

    // 规格 §9.1 ai_pick 贪心：明棋 AI 主动吃子（rank 大压小优先）
    #[test]
    fn pick_greedy_eat() {
        let mut s = State::new();
        s.mode = MODE_LAY;
        s.cfg[4] = 0; // 明棋
        // AI=RED，蓝 rank1(司令,强) 在 30，红 rank5(团长) 在 35
        // ★ 2026-11-26：红 rank5 撞蓝 rank1 = 送死 -300（旧 1），AI 应避免送死改走空移（2），
        //   但起点仍 35（子从 35 出发）。此测试断言"AI 从 35 走子"（不再送死到 30）。
        s.cells[30] = Cell { rank: Rank(1), side: SIDE_BLUE, revealed: true };
        s.cells[35] = Cell { rank: Rank(5), side: SIDE_RED, revealed: true };
        s.turn = SIDE_RED;
        let mv = ai_pick(&s, 3).unwrap();
        assert_eq!(mv.from, 35, "AI 走红 35");
        assert!(!mv.is_flip);
        // 送死（5>1）现在 -300 < 空移 2：AI 应选空移而非送死（智力改进）
        assert!(s.cells[mv.to].is_empty(), "AI 不应送死到蓝司令，应走空移，to={}", mv.to);
    }

    // 规格 §9.3 ai_enabled 门控（非 AI 方/非 PLAY/vs_ai=0 不介入）
    #[test]
    fn ai_enabled_gate() {
        let mut s = State::new();
        s.turn = SIDE_RED;
        assert!(ai_enabled(&s, true), "AI 方+PLAY+vs_ai=1 介入");
        s.turn = SIDE_BLUE;
        assert!(!ai_enabled(&s, true), "非 AI 方不介入");
        s.turn = SIDE_RED;
        s.stage = crate::state::Stage::Over;
        assert!(!ai_enabled(&s, true), "终局不介入");
    }
}
