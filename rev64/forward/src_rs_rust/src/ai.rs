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
