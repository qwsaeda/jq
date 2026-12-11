//! ai::search — 搜索核心域（从 ai/mod.rs 拆出，ROUND_重构）。
//! inner_search/negamax/quiescence/TT/NodeBudget + search_pick/diag_* API。
//! 依赖 evaluate（evaluate/root_camp_bonus/root_draw_bonus）+ greedy（ai_score/material/order_key）+
//! 候选生成（gen_moves/gen_flips）——跨子模块互引（use crate::ai::*）。
use crate::state::{Cell, MODE_LAY, Rank, SIDE_BLUE, SIDE_RED, State};
use super::evaluate::{evaluate, root_camp_bonus, root_draw_bonus};
use super::{apply, apply_flip_blind, flip_info_bonus, gen_flips, gen_moves, order_key, Move, terminal};
//     level1（新手）保持被动贪心（规格难度分流）。
//   - 暗棋诚实：搜索内只展开"确定性"着法（空格/已翻敌子/翻棋）；"吃未翻暗子"结果
//     未知，不入深层搜索（不透视），根节点给保守分（ai_score 暗棋档=2）。翻棋是
//     确定性公开信息（翻后双方可见），可入搜索。
//   - 节点预算：设备 AI 不能卡顿，超预算用已完成深度结果（fail-soft）。
// ═══════════════════════════════════════════════════════════════════════════

/// 搜索胜/负分（远超任何材料总和，避免误用为材料）
pub(crate) const MATE: i32 = 1_000_000;
pub(crate) const NEG_INF: i32 = -2_000_000;
pub(crate) const POS_INF: i32 = 2_000_000;

/// 搜索预算（★ ROUND_32：节点预算为主（确定性）+ 时间安全阀兜底）。
///
/// 旧版固定 `MAX_NODES=1200`：中局（双方各 12 子、branching~26+）depth3 即耗尽，
/// 深层搜索无从谈起。本轮把着法生成提速（几何预筛 + 静态搜索只生吃子着法）后，
/// 同节点数耗时下降，故上调节点预算换真实深度。
///
/// **为什么用节点预算而非纯时间预算**：节点预算在任何机器上给同样的思考深度，
/// 行为可复现（同一局面恒出同一着法）——时间预算会让负载/机器快慢改变 AI 决策，
/// 实测并行测试下同一探针因负载漂移出不同着法（flaky）。
/// `TIME_HARD_CAP_MS` 仅作安全阀：慢机/高负载下防异常停顿（正常路径由节点预算先绑）。
/// 真机掩蔽：AI 应着本有 500ms（翻棋后 1000ms）应着延迟（jni.rs AI_REPLY_DELAY_MS），
/// 且 `ai_pick` 在 OnTimer 线程执行、wgpu 渲染线程独立 33ms 帧循环 → 搜索耗时不卡渲染。
pub(crate) const MAX_NODES: usize = 32_768;
/// ★ ROUND_33（用户"AI 挨强敌不退/有营不进"）：单次静态搜索深度上限。
///
/// 真机实测（稠密 24 子局面，节点预算演进）：
///   ① 旧版 `n=8192 q=7762 d=2` —— **95% 预算被静态搜索吃掉**，主搜索只剩 ~430 节点，
///      迭代加深只能完成 depth 2（≈贪心+1 层）。这就是用户看到的"AI 挨着强敌不退、
///      有行营不进"——它根本没看到第 3、4 层。
///   ② 节点预算 4× 后 `n=32768 q=20777 d=3` —— 静态搜索仍占 63%，depth 3。
///   ③ 限制单次静态搜索深度到 2 层 → 静态搜索节点降到千级，主搜索拿回预算 → depth 4。
///
/// 曾试"全局节点封顶"（q_nodes 达上限后整局不再做静态搜索）→ **已撤回**：它会把
/// quiescence 整局关掉，等于重开地平线效应（ROUND_31 刚修好的挂子问题会回来）。
/// 取 2 层的理由：2 层足以看穿"这个子会被白吃"（1 层）与"吃我的子会被反吃"（2 层），
/// 4 层以上的吃子链在军棋里极罕见；更深的棋形交给主搜索的 depth 4 负责。
pub(crate) const Q_DEPTH: i32 = 2;
/// ★ ROUND_33：安全阀从 120ms 提到 400ms。
///
/// 120ms 是真机 depth2 的**共犯**：节点成本 ~2.9us/节点，120ms 只能跑 ~4000 节点，
/// 而稠密局面 depth4 需 ~31000 节点。安全阀一旦先于节点预算触发，`poisoned` 置位、
/// 置换表停写、迭代加深退回浅深度——AI 就退化成贪心。
///
/// 400ms 的依据：真机实测 depth4 稠密局面（ROUND_32 批次）中位 78ms / 最差 132ms，
///   距 400ms 有余量；（ROUND_33 批次改静态搜索深度后同一诊断局面中位 92ms，
///   两个数字对应不同批次/局面，见 AI_INTELLIGENCE_IMPROVEMENT.md 表格）。
/// 且 `ai_pick` 在 OnTimer 线程跑、渲染线程独立 33ms 帧循环，AI 应着本有 500ms 掩蔽
/// （翻棋后 1000ms）。安全阀只在**异常**（病态局面/低配机）时兜底，不该参与正常决策。
pub(crate) const TIME_HARD_CAP_MS: u64 = 400;
/// 时间检查粒度（每 N 节点读一次时钟，摊薄 Instant::now 开销）。
pub(crate) const TIME_CHECK_EVERY: usize = 32;

pub(crate) struct NodeBudget {
    pub(crate) deadline: std::time::Instant,
    pub(crate) nodes: usize,
    /// ★ quiescence 单独计数：主搜索与静态搜索争抢同一预算。若 q 吃掉大头，根迭代加深
    ///   只能完成浅深度（AI 退化成贪心）——这个拆分是定位"AI 想得浅"的唯一入口。
    pub(crate) q_nodes: usize,
    pub(crate) since_check: usize,
    pub(crate) valve_fired: bool,
    /// ★ ROUND_36：节点上限（按难度档位区分；level4 好友区用 2× 预算）。
    pub(crate) limit: usize,
}

impl NodeBudget {
    #[cfg(test)]
    pub(crate) fn new() -> Self {
        Self::with_limit(MAX_NODES)
    }
    #[cfg(test)]
    pub(crate) fn with_limit(limit: usize) -> Self {
        Self::with_limit_cap(limit, None)
    }
    /// ★ ROUND_52d 续（flaky 根治）：`level4_plays_stronger_than_level3` 依赖 level4 在
    ///   TIME_HARD_CAP_MS(400ms) 内完成 depth4——加载机器上超时→depth3 截断→==level3→flaky FAIL。
    ///   测试用 `Some(大 cap)` 走确定性路径（时间阀不触发，纯节点预算决定深度）。
    ///   cap_ms=None = 生产默认 TIME_HARD_CAP_MS。
    pub(crate) fn with_limit_cap(limit: usize, cap_ms: Option<u64>) -> Self {
        NodeBudget {
            deadline: std::time::Instant::now()
                + std::time::Duration::from_millis(cap_ms.unwrap_or(TIME_HARD_CAP_MS)),
            nodes: 0,
            q_nodes: 0,
            since_check: 0,
            valve_fired: false,
            limit,
        }
    }
    /// 每节点计费。返回 true = 主预算耗尽 或 安全阀触发，调用方转 fail-soft。
    #[inline]
    pub(crate) fn charge(&mut self, q: bool) -> bool {
        self.nodes += 1;
        if q {
            self.q_nodes += 1;
        }
        if self.nodes >= self.limit {
            return true;
        }
        self.since_check += 1;
        if self.since_check >= TIME_CHECK_EVERY {
            self.since_check = 0;
            if std::time::Instant::now() >= self.deadline {
                self.valve_fired = true;
                return true;
            }
        }
        false
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// ★ ROUND_32（用户"增强 AI，军棋 AI 网上一堆算法"）：置换表 + 迭代加深排序
//
// 军棋铁路滑行（一子可滑任意格）使同一局面经大量不同着法序可达——传统 alpha-beta
// 会把这些异序同局面重复搜索。置换表（Transposition Table）缓存"局面→已算分值"，
// 命中即复用，同节点预算下等效加深（公开算法：chessprogramming.org "Transposition
// Table"，与负值 fail-soft 界限标志配套）。
// 同时补齐迭代加深的经典收益：上一轮最佳着法下轮优先搜（根节点），配合 MVV-LVA
// 深层排序，alpha-beta 剪枝率显著提升。
// ═══════════════════════════════════════════════════════════════════════════

/// 置换表槽数（8192 × 32B = 256KB 静态分配，无堆增长）。
pub(crate) const TT_SIZE: usize = 8192;

/// 界限标志：精确 / 下界（fail-high）/ 上界（fail-low）。
pub(crate) const FLAG_EXACT: i32 = 0;
pub(crate) const FLAG_LOWER: i32 = 1;
pub(crate) const FLAG_UPPER: i32 = 2;

/// 置换表条目（Copy + Default；hash=0 且 depth=0 = 空槽，由 depth>0 判据排除误命中）。
#[derive(Clone, Copy, Default)]
pub(crate) struct TtEntry {
    hash: u64,
    depth: i32,
    flag: i32,
    score: i32,
    best: u32, // 编码 Move（from|to<<6|flip<<12），0 = 无最佳着法
}

/// Move 编码进 u32（from/to ≤ 59 各 6 位，flip 1 位）；非翻棋的 from==to 非法故 0 可作哨兵。
pub(crate) fn move_to_code(m: Move) -> u32 {
    m.from as u32 | ((m.to as u32) << 6) | (u32::from(m.is_flip) << 12)
}
pub(crate) fn code_to_move(c: u32) -> Option<Move> {
    if c == 0 {
        return None;
    }
    Some(Move {
        from: (c & 0x3f) as usize,
        to: ((c >> 6) & 0x3f) as usize,
        is_flip: (c >> 12) & 1 != 0,
    })
}

/// 置换表：局面哈希 → 已算分值。★ 每次 `search_pick` 重建——分值与本轮节点预算/
/// 回合绑定，跨局复用会把上一局的（可能 fail-soft 截断的）分值污染进新局。
pub(crate) struct Tt(Vec<TtEntry>);

impl Tt {
    pub(crate) fn new() -> Self {
        Tt(vec![TtEntry::default(); TT_SIZE])
    }
    /// 命中（键相等且为有效条目）返回条目。
    pub(crate) fn get(&self, h: u64) -> Option<&TtEntry> {
        let e = self.0.get((h as usize) % TT_SIZE)?;
        if e.hash == h && e.depth > 0 {
            Some(e)
        } else {
            None
        }
    }
    /// 写入（深度替换：同键更浅的值不冲掉已有更深的有效值）。
    pub(crate) fn put(&mut self, h: u64, depth: i32, flag: i32, score: i32, best: Move) {
        let i = (h as usize) % TT_SIZE;
        if self.0[i].hash == h && self.0[i].depth > depth {
            return;
        }
        self.0[i] = TtEntry {
            hash: h,
            depth,
            flag,
            score,
            best: move_to_code(best),
        };
    }
}

/// 局面哈希（FNV-1a 混非空格 rank/side/revealed + 回合 + 阶段）。
/// 军棋铁路滑行使同局面可达序多 → 置换表复用率高的前提就是键对局面唯一敏感。
///
/// ★ ROUND_48 修复（用户"AI 能力还是不行"实锤）：旧哈希**只混 cells + turn**，漏掉
///   `mode / cfg / stage / winner / ai_side / mines_cleared / moves_since_eat /
///   total_moves / enter_base` —— 这些字段都影响搜索语义（合法着法集合、评估值、
///   终局判定），却**不参与哈希** → **不同局面系统性同哈希** → 置换表返回**别的局面**
///   的分值 → 搜索被污染。
///   实锤（根节点分值打点，同一局面 depth4）：
///     TT 开：`26->21 空移 sc=910` **压过** `22->27 吃子 sc=872`（AI 选空移）
///     TT 关：`22->27 吃子 sc=872` **压过** `26->21 空移 sc=674`（AI 选吃子 ✓）
///   即"深搜比浅搜更差"的直接成因 = 哈希缺字段（节点越多、命中越多、污染越重）。
pub(crate) fn hash_state(st: &State) -> u64 {
    const PRIME: u64 = 0x0000_0100_0000_01b3;
    let mut h: u64 = 0xcbf2_9ce4_8422_2325; // FNV-1a 64 offset basis
    for (i, c) in st.cells.iter().enumerate() {
        if c.is_empty() {
            continue;
        }
        // 混入 (格序, rank, side, revealed)——用 splitmix64 常量做乘法雪崩
        let mix = (i as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15)
            ^ (c.rank.0 as u64).wrapping_mul(0x85eb_ca6b_08c4_0dbf)
            ^ (c.side as u64).wrapping_mul(0xc2b2_a392_6535_fbd5)
            ^ (u64::from(c.revealed)).wrapping_mul(0x1656_67b1_9e37_79f9);
        h = (h ^ mix).wrapping_mul(PRIME); // FNV-1a 64 prime
    }
    h ^= (st.turn as u64).wrapping_mul(0xd6e8_feb8_6655_bd81);
    // ★ ROUND_48：补齐全部影响搜索语义的字段（缺一即产生"同哈希不同局面"）。
    h = (h ^ (st.mode as u64)).wrapping_mul(PRIME);
    h = (h ^ (st.stage as u64)).wrapping_mul(PRIME);
    h = (h ^ (st.winner as u64)).wrapping_mul(PRIME);
    h = (h ^ (st.ai_side as u64)).wrapping_mul(PRIME);
    for &v in st.cfg.iter() {
        h = (h ^ (v as u64)).wrapping_mul(PRIME);
    }
    h = (h ^ (st.mines_cleared[0] as u64)).wrapping_mul(PRIME);
    h = (h ^ (st.mines_cleared[1] as u64)).wrapping_mul(PRIME);
    h = (h ^ (st.moves_since_eat as u64)).wrapping_mul(PRIME);
    h = (h ^ (st.total_moves as u64)).wrapping_mul(PRIME);
    // enter_base（大本营冻结标记）压成 60 位位图（只有大本营格可能为 true，
    //   但按位图全量混入 → 构造上不依赖"只有大本营格为 true"这一前提）
    let mut eb: u64 = 0;
    for (i, &f) in st.enter_base.iter().enumerate() {
        if f {
            eb |= 1u64 << i;
        }
    }
    h = (h ^ eb).wrapping_mul(PRIME);
    h
}

/**
 * 迭代加深根搜索：对 st.turn（AI 方）选最优着法。
 * level>=2 走深搜；返回 None 仅当无任何合法着法（调用方判困毙兜底）。
 */
pub fn search_pick(st: &State, level: u8) -> Option<Move> {
    search_pick_inner(st, level)
}

/// ★ 深搜统计（本次 search_pick 的节点数/时间阀是否触发/实际完成的最大深度）。
pub(crate) struct AiDiag {
    nodes: std::sync::atomic::AtomicUsize,
    q_nodes: std::sync::atomic::AtomicUsize,
    valve: std::sync::atomic::AtomicBool,
    depth: std::sync::atomic::AtomicU32,
}

static AI_DIAG: AiDiag = AiDiag {
    nodes: std::sync::atomic::AtomicUsize::new(0),
    q_nodes: std::sync::atomic::AtomicUsize::new(0),
    valve: std::sync::atomic::AtomicBool::new(false),
    depth: std::sync::atomic::AtomicU32::new(0),
};

/// 诊断读取（设备侧 `jq.ai_diag` / `jq.aidiag_res` 用）。
#[allow(dead_code)] // 设备探针 jq.ai_diag（android jni.rs 调，桌面 clippy 误判 never used）
pub fn diag_nodes() -> usize {
    AI_DIAG.nodes.load(std::sync::atomic::Ordering::Relaxed)
}
#[allow(dead_code)] // 设备探针 jq.ai_diag（android jni.rs 调，桌面 clippy 误判 never used）
pub fn diag_q_nodes() -> usize {
    AI_DIAG.q_nodes.load(std::sync::atomic::Ordering::Relaxed)
}
#[allow(dead_code)] // 设备探针 jq.ai_diag（android jni.rs 调，桌面 clippy 误判 never used）
pub fn diag_valve() -> bool {
    AI_DIAG.valve.load(std::sync::atomic::Ordering::Relaxed)
}
#[allow(dead_code)] // 设备探针 jq.ai_diag（android jni.rs 调，桌面 clippy 误判 never used）
pub fn diag_depth() -> u32 {
    AI_DIAG.depth.load(std::sync::atomic::Ordering::Relaxed)
}

pub(crate) fn search_pick_inner(st: &State, level: u8) -> Option<Move> {
    let t0 = std::time::Instant::now();
    AI_DIAG.nodes.store(0, std::sync::atomic::Ordering::Relaxed);
    AI_DIAG.q_nodes.store(0, std::sync::atomic::Ordering::Relaxed);
    AI_DIAG.valve.store(false, std::sync::atomic::Ordering::Relaxed);
    AI_DIAG.depth.store(0, std::sync::atomic::Ordering::Relaxed);
    let res = inner_search(st, level, None);
    crate::log::setprop(
        "jq.ai_diag",
        &format!(
            "n={} q={} ms={} valve={} depth={} pc={}",
            AI_DIAG.nodes.load(std::sync::atomic::Ordering::Relaxed),
            AI_DIAG.q_nodes.load(std::sync::atomic::Ordering::Relaxed),
            t0.elapsed().as_millis(),
            u8::from(AI_DIAG.valve.load(std::sync::atomic::Ordering::Relaxed)),
            AI_DIAG.depth.load(std::sync::atomic::Ordering::Relaxed),
            st.cells.iter().filter(|c| !c.is_empty()).count()
        ),
    );
    res
}

/// ★ ROUND_52d 续（flaky 根治）：确定性深搜（60s 时间上限，时间阀不触发）——测试用，
///   验证 level4 纯节点预算决定深度（不依赖生产 400ms 时间阀，加载机器上不 flaky）。
#[cfg(test)]
pub(crate) fn search_pick_capped(st: &State, level: u8) -> Option<Move> {
    inner_search(st, level, Some(60_000))
}

/// ★ OPT-3 探针：指定节点预算的确定性搜索（时间阀 60s 不触发）——
///   用来量"某深度完整搜索"的真实节点数，作为搜索效率优化的固定判据。
#[cfg(test)]
pub(crate) fn search_pick_probe(st: &State, level: u8, limit: usize) -> Option<Move> {
    inner_search_limited(st, level, Some(60_000), Some(limit))
}

/// ★ 稠密合成中局（双方各 12 子，branching 最高档）——设备侧 AI 诊断探针专用。
///   固定局面（不随机）：诊断要可复现，随机会让"中位耗时"随抽样漂移。
#[allow(dead_code)] // 设备 AI 诊断探针（jni.rs dense_probe 钩子调，桌面 clippy 误判 never used）
pub fn dense_probe_position() -> State {
    let mut s = State::new();
    s.mode = MODE_LAY;
    s.cfg = [1, 1, 1, 1, 1];
    let blue: [(usize, u8); 12] = [
        (7, 3), (10, 4), (16, 5), (24, 6), (25, 2), (27, 7), (34, 8),
        (36, 4), (43, 9), (45, 5), (53, 6), (57, 7),
    ];
    let red: [(usize, u8); 12] = [
        (39, 5), (40, 6), (41, 7), (42, 4), (44, 8), (46, 3), (48, 9),
        (50, 5), (51, 6), (54, 7), (55, 4), (59, 8),
    ];
    for &(i, r) in blue.iter() {
        s.cells[i] = Cell { rank: Rank(r), side: SIDE_BLUE, revealed: true };
    }
    for &(i, r) in red.iter() {
        s.cells[i] = Cell { rank: Rank(r), side: SIDE_RED, revealed: true };
    }
    s.turn = SIDE_RED;
    s
}

pub(crate) fn inner_search(st: &State, level: u8, cap_ms: Option<u64>) -> Option<Move> {
    inner_search_limited(st, level, cap_ms, None)
}

/// 同 `inner_search`，但可覆盖节点预算（仅测试探针用：量"完整 depth4"的真实节点成本，
/// 不受生产难度档位预算截断影响）。生产路径恒 `limit=None`。
pub(crate) fn inner_search_limited(
    st: &State,
    level: u8,
    cap_ms: Option<u64>,
    limit: Option<usize>,
) -> Option<Move> {
    // ★ ROUND_36（SDD：R-12 原版 4 档难度）——level 语义对齐 datah_041：
    //   1=新手区 / 2=中级区 / 3=高级区 / 4=好友区（原版最难档）。
    //   旧版 level>=3 ? 4 : 2 把高级区与好友区压成同档（原版最难档无独立强度）。
    //   现按档位分级：level2=depth2 / level3=depth4 / level4=depth5（★ ROUND_56 用户裁决
    //   "depth5 启用"：LMR/PVS 剪枝让 depth5 预算减半——131072 内完成（原需 262144），
    //   时间阀 400ms 兜底（ID 回退 depth4，安全不更差）。ROUND_36 旧"不加深"顾虑已由
    //   LMR 铺路改变：同预算 depth5 可行，超阀回退 depth4（强度不降）。真机 400ms 阀
    //   内若 depth5 未完成→poisoned→回退 depth4 结果（ID 保存，安全）。
    let max_depth = match level {
        0 | 1 => 2,   // 理论不进深搜（level1 走贪心），保留防御
        2 => 2,
        3 => 4,
        _ => 5,       // level4 好友区：depth5（LMR 铺路，时间阀兜底回退 depth4）
    };
    let mut budget = if level >= 4 {
        NodeBudget::with_limit_cap(limit.unwrap_or(MAX_NODES * 4), cap_ms)
    } else {
        NodeBudget::with_limit_cap(limit.unwrap_or(MAX_NODES), cap_ms)
    };
    let mut tt = Tt::new();
    let mut poisoned = false;
    let mut best_move: Option<Move> = None;
    // ★ OPT-3（2026-12-11）aspiration window：上一轮完整深度的分值通常接近本轮，
    //   用 [prev−W, prev+W] 窄窗开局。fail-low（全部着法都 ≤ 下界）才扩窗重搜；
    //   fail-high 不重搜（根层每个提升 alpha 的着法都已全窗口重搜 = 精确值）。
    const ASP_WINDOW: i32 = 250;
    let mut prev_score: Option<i32> = None;
    // 迭代加深：浅层先出可下着法（预算紧时也保证有合法着），深层细化。
    // ★ OPT-3：while 而非 for——aspiration fail-low 时 `continue` 重搜**同一层**（不递增 depth）。
    let mut depth: i32 = 1;
    while depth <= max_depth {
        let mut moves = gen_moves(st, false); // 根走子着法（★ ROUND_46：不盲赌未翻目标）
        let flips = gen_flips(st); // ★ ROUND_47：翻牌独立（机会节点，不进树）
        if moves.is_empty() && flips.is_empty() {
            record_diag(&budget);
            return best_move;
        }
        // ★ 迭代加深核心收益：上一轮最佳着法优先搜（先剪枝，后续着法易被 alpha-beta 剪掉）。
        //   稳定排序 → 并列项保持生成序；随后按 order_key 次级排序（同样稳定）。
        if let Some(bm) = best_move {
            moves.sort_by(|m, n| {
                let mp = if *m == bm { 0 } else { 1 };
                let np = if *n == bm { 0 } else { 1 };
                mp.cmp(&np)
            });
        }
        moves.sort_by_key(|m| order_key(st, m));
        let mut cur_best: Option<Move> = None;
        let mut completed = true;
        // ★ OPT-3：上轮分值 ±W 作初始窗（depth≥3 才有参考价值）。
        let asp_lo = match (prev_score, depth) {
            (Some(s), d) if d >= 3 => s - ASP_WINDOW,
            _ => NEG_INF,
        };
        let asp_hi = match (prev_score, depth) {
            (Some(s), d) if d >= 3 => s + ASP_WINDOW,
            _ => POS_INF,
        };
        let mut alpha = asp_lo;
        // ★ ROUND_62（换机制：多目标帕累托）：根层收集各着法的多目标分（挖雷/工兵/攻旗/材料），
        //   用帕累托选择代替单目标 max(material)。单目标化着法（挖雷强但保子弱）会被
        //   帕累托前沿过滤（存在另一着在保子+攻旗更强且挖雷不弱 → 支配它）。
        for mv in &moves {
            // ★ 迭代加深纪律：本轮一旦被节点预算截断（poisoned），此后所有根着法
            //   的分值是"静态评估垃圾"——它仍可能 > alpha 从而覆盖 cur_best，
            //   把上一轮完整搜出的好着冲成坏着。故 poisoned 即停，且【不采纳】本轮结果，
            //   退回上一轮完整深度的最佳着（fail-soft 用可靠结果，而非截断噪声）。
            if poisoned {
                completed = false;
                break;
            }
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
                let mut base = -negamax(&child, depth - 1, -asp_hi, -alpha, &mut budget, &mut poisoned, &mut tt);
                // ★ ROUND_48 修复（用户"小棋子主动撞大棋子送死"实锤）：根节点窄窗
                //   (-POS_INF, -alpha) 搜出的失败高值是【界限】非精确值 —— 旧代码直接把它
                //   当精确值选步，导致 AI 高估"排长撞营长"（窄窗返回 +1108 界限，真值 +638），
                //   确定性选白送步（28->27）而非吃营长（22->27 = +1098）。
                //   修：失败高（base > alpha）→ 全窗口 (-POS_INF, POS_INF) 重搜取**精确值**
                //   （标准 PVS 做法）。实锤：全窗口重搜后 28->27 = +638 < 22->27 = +1098，
                //   AI 不再白送。
                if base > alpha && !poisoned {
                    let exact = -negamax(&child, depth - 1, -POS_INF, POS_INF, &mut budget, &mut poisoned, &mut tt);
                    if !poisoned {
                        base = exact;
                    }
                }
                // ★ ROUND_34：根节点"破和"加权（原文：70 步无吃子判和 / 1000 步判和）。
                //   和棋线逼近时吃子能重置计数器 → 给吃子着法加权（幅度受限，见 root_draw_bonus）。
                // ★ ROUND_45h（用户"有行营不先占"实锤）：根着占营奖——**决胜着（MATE）不加**
                //   （取最快赢，不因占营改道），非决胜着才加（占用安全岛防御优先于无目标推进）。
                let camp_b = if base.abs() >= MATE / 2 { 0 } else { root_camp_bonus(st, mv) };
                base + root_draw_bonus(st, mv) + camp_b
            };
            if score > alpha {
                alpha = score;
                cur_best = Some(*mv);
            }
        }
        // 翻牌候选（盲翻，多目标用当前局面）
        if !flips.is_empty() {
            let mut child = st.clone();
            if apply_flip_blind(&mut child, flips[0].from) {
                let fb = -negamax(&child, depth - 1, -POS_INF, POS_INF, &mut budget, &mut poisoned, &mut tt);
                for mv in &flips {
                    if poisoned { completed = false; break; }
                    // 分值 = 盲翻后的对手最优应手取负 + 翻牌启发式分（位置/火力覆盖）
                    let score = fb + flip_info_bonus(st, mv.from);
                    if score > alpha {
                        alpha = score;
                        cur_best = Some(*mv);
                    }
                }
            }
        }
        // ★ OPT-3：fail-low（没有任何着法超过下界）→ 丢弃本轮结果，全窗重搜**同一层**。
        //   TT 里已写入的界限仍然有效，重搜通常更便宜。fail-high 不重搜：根层每个提升
        //   alpha 的着法都已全窗口重搜 = 精确值，超出上界只说明窗太窄、值本身可靠。
        if !poisoned && asp_lo > NEG_INF && alpha <= asp_lo {
            prev_score = None; // 下一轮同 depth 用全窗口
            continue;
        }
        prev_score = Some(alpha);
        if completed {
            if let Some(m) = cur_best {
                best_move = Some(m);
            }
            AI_DIAG.depth.store(depth as u32, std::sync::atomic::Ordering::Relaxed);
        }
        if poisoned {
            break;
        }
        depth += 1;
    }
    record_diag(&budget);
    best_move
}

/// 把本次搜索的节点数/静态搜索占比/时间阀状态写入诊断量。
pub(crate) fn record_diag(budget: &NodeBudget) {
    AI_DIAG.nodes.store(budget.nodes, std::sync::atomic::Ordering::Relaxed);
    AI_DIAG.q_nodes.store(budget.q_nodes, std::sync::atomic::Ordering::Relaxed);
    AI_DIAG.valve.store(budget.valve_fired, std::sync::atomic::Ordering::Relaxed);
}

/// negamax（alpha-beta + 置换表 + TT-move 优先），返回 st.turn 视角分值。
/// `poisoned`：节点预算耗尽后粘滞置位——此后所有分值是不可靠的静态评估，
///   故不再写置换表（防假值回流污染后续命中）。
pub(crate) fn negamax(
    st: &State,
    depth: i32,
    alpha: i32,
    beta: i32,
    budget: &mut NodeBudget,
    poisoned: &mut bool,
    tt: &mut Tt,
) -> i32 {
    if *poisoned {
        return evaluate(st);
    }
    if budget.charge(false) {
        *poisoned = true;
        return evaluate(st);
    }
    if st.stage == crate::state::Stage::Over {
        return terminal(st);
    }
    if depth <= 0 {
        return quiescence(st, alpha, beta, budget, poisoned, Q_DEPTH);
    }
    let h = hash_state(st);
    let orig_alpha = alpha;
    let orig_beta = beta;
    let mut a = alpha;
    let mut b = beta;
    let mut tt_move: Option<Move> = None;
    {
        // ★ 置换表查找：已算过的情形直接复用（等价于免费多搜一层）。
        if let Some(e) = tt.get(h) {
            let e = *e;
            if e.depth >= depth {
                match e.flag {
                    FLAG_EXACT => return e.score,
                    FLAG_LOWER if e.score >= beta => return e.score,
                    FLAG_UPPER if e.score <= alpha => return e.score,
                    _ => {
                        // 界限未直接剪：用 TT 分值收紧窗口（提升后续剪枝）
                        if e.flag == FLAG_LOWER && e.score > a {
                            a = e.score;
                        } else if e.flag == FLAG_UPPER && e.score < b {
                            b = e.score;
                        }
                    }
                }
            }
            tt_move = code_to_move(e.best);
        }
    }
    let mut moves = gen_moves(st, false); // 深层确定性着法（诚实）
    if moves.is_empty() {
        return evaluate(st);
    }
    // ★ 排序：TT-move 优先（置换表记住的最佳着法），再按 MVV-LVA 排序键。
    if let Some(t) = tt_move {
        moves.sort_by(|m, n| {
            let mp = if *m == t { 0 } else { 1 };
            let np = if *n == t { 0 } else { 1 };
            mp.cmp(&np)
        });
    }
    moves.sort_by_key(|m| order_key(st, m));
    let mut best = NEG_INF;
    let mut best_mv = Move { from: 0, to: 0, is_flip: false };
    let mut searched = 0usize;
    for mv in moves {
        let mut child = st.clone();
        if !apply(&mut child, mv) {
            continue;
        }
        searched += 1;
        // ★ ROUND_56（用户"AI算法垃圾，现代社会应更强"）：现代剪枝 PVS + LMR——
        //   有效加深（降 branching，同时间/预算搜更深）。这是把 depth4 硬限制推高的关键。
        //   安全：LMR 减层后若 score>alpha 必重搜全层（不漏）；PVS null-window 后若
        //   a<score<b 重搜全窗口（不漏）。军棋 MVV-LVA 排序下 late quiet moves 大概率差，
        //   减层省预算（净收益：减层省 >> 重搜用）。
        let is_capture = !mv.is_flip && !child.cells[mv.to].is_empty() && child.cells[mv.to].revealed;
        let reduction = if searched > 3 && depth >= 3 && !is_capture { 1 } else { 0 };
        let d = depth - 1 - reduction;
        let mut score;
        if searched == 1 {
            // 首着：全窗口（PVS 主变）
            score = -negamax(&child, d, -b, -a, budget, poisoned, tt);
        } else {
            // 后续着：null-window 试探（PVS）
            score = -negamax(&child, d, -a - 1, -a, budget, poisoned, tt);
            if score > a && score < b {
                score = -negamax(&child, d, -b, -a, budget, poisoned, tt); // 重搜全窗口
            }
        }
        if reduction > 0 && score > a {
            // LMR 减层后 > alpha：重搜全层验证（不漏好着）
            score = -negamax(&child, depth - 1, -b, -a, budget, poisoned, tt);
        }
        if *poisoned {
            break; // 预算耗尽：用已完成部分结果（fail-soft），不再叠加不可靠分值
        }
        if score > best {
            best = score;
            best_mv = mv;
        }
        if best > a {
            a = best;
        }
        if a >= b {
            break; // 剪枝
        }
    }
    // 写回置换表（仅未污染时；用原始窗口判标志）
    if !*poisoned && searched > 0 {
        let flag = if best <= orig_alpha {
            FLAG_UPPER
        } else if best >= orig_beta {
            FLAG_LOWER
        } else {
            FLAG_EXACT
        };
        tt.put(h, depth, flag, best, best_mv);
    }
    // ★ 首个子节点即触发预算耗尽（best 仍是 NEG_INF 哨兵）→ 回落静态评估，
    //   避免把 -2_000_000 当真实分值上抛（父层虽也会因 poisoned 停手，但哨兵外泄易污染）。
    if best == NEG_INF {
        evaluate(st)
    } else {
        best
    }
}

/// 静态搜索（capture-only quiescence）：depth 用尽后只续吃子链，消除"地平线效应"——
/// 避免"我吃子 → 对方吃回"在叶节点被截断（这正是单步贪心漏掉的换子损失）。
/// ★ 2026-11-26：加节点预算 + 吃子深度上限（capture 链无限递归会拖垮真机）。
pub(crate) fn quiescence(
    st: &State,
    mut alpha: i32,
    beta: i32,
    budget: &mut NodeBudget,
    poisoned: &mut bool,
    qdepth: i32,
) -> i32 {
    // ★ ROUND_52d 审计发现 1（预先存在，非本次引入）：静态搜索叶若已终局（扛旗/困毙在
    //   扩展叶被走到），旧版按材料评估（evaluate）而非 MATE → 地平线边缘扛旗不判胜。
    //   与 negamax（ai.rs:1046）同口径：终局恒 terminal，**先于** qdepth/poisoned 检查。
    //   注：turn 已在 `try_move` 扛旗分支切到负方 → terminal 返回 -MATE（负方视角），
    //   父层取负得 +MATE（扛旗方胜），与困毙路径一致。
    if st.stage == crate::state::Stage::Over {
        return terminal(st);
    }
    if qdepth <= 0 {
        return evaluate(st);
    }
    if *poisoned {
        return evaluate(st);
    }
    if budget.charge(true) {
        *poisoned = true;
        return evaluate(st);
    }
    let stand = evaluate(st);
    // ★ ROUND_48 修复（用户"小棋子主动撞大棋子送死"实锤）：旧 fail-hard `return beta`
    //   在**窄窗**下把"静态值已超窗"的局面返回成 `beta`（界限），父节点取负后当成
    //   **精确值** → 根节点高估"排长撞营长"（窄窗 +1108，真值 +638）→ 确定性选白送步。
    //   实锤：叶层评估 28->27(排长撞营长)=+638 < 22->27(旅长吃营长)=+1098，但搜索选了
    //   前者（fail-hard 界限 1108 冒充精确值）。修：fail-soft（返回 stand 本身，tighter
    //   bound）→ 父节点取负得真值，白送步不再虚高。
    if stand >= beta {
        return stand;
    }
    if stand > alpha {
        alpha = stand;
    }
    let moves = gen_moves(st, true); // ★ 只生吃子着法（静态搜索专用）
    let mut best = stand;
    for mv in moves {
        if mv.is_flip {
            continue; // 静态搜索只追吃子（翻棋是信息，非强制吃子链）
        }
        if st.cells[mv.to].is_empty() {
            continue; // 防御：captures_only 已保证目标非空（恒假，防参数回归）
        }
        let mut child = st.clone();
        if !apply(&mut child, mv) {
            continue;
        }
        let score = -quiescence(&child, -beta, -alpha, budget, poisoned, qdepth - 1);
        if *poisoned {
            break;
        }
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
