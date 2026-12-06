//! save::replay — 复盘记录域（从 save/mod.rs 拆出，ROUND_重构）。
//! Replay struct + impl（复盘游标/记录/回退）+ 复盘相关常量。
use crate::board::N_CELLS;
use super::{N_REPLAY, SAVE_MAGIC}; // mod.rs 常量（Replay 容量 + 存档头）
use crate::state::{Cell, RANK_EMPTY, RANK_TOP, Rank, Side, SIDE_BLUE, SIDE_RED, SIDE_UNKNOWN, State};
pub struct Replay {
    /// 开局 60 格快照（rank/side/revealed）
    pub init_cells: [Cell; N_CELLS],
    /// 开局 turn（ui_first 红先手语义）
    pub turn_init: Side,
    /// 开局 mode（LAY/FLIP 复盘语义）
    pub mode_init: u8,
    /// 走子序列（from, to），长度 n
    pub seq: Vec<[u8; 2]>,
    /// 每步是否翻棋（true=翻棋，false=走子）
    pub is_flip: Vec<bool>,
    /// 记录条数
    pub n: usize,
    /// 当前游标（进入复盘态从最新步开始；回退=cur-- 重建，前进=cur++ 走 1 步）
    pub cur: usize,
}

impl Replay {
    /// 初始化复盘记录器：拷开局 60 格快照 + turn/mode（规格 §7）
    ///
    /// ★ 注意：turn/mode 快照必须在 cells 快照之后写（C AUD-1000 B02-067：
    /// 旧缺陷 memset 清零含快照字段，前批误写在清零前被覆盖）。
    pub fn new(st: &State) -> Self {
        Self {
            init_cells: st.cells,
            turn_init: st.turn,
            mode_init: st.mode,
            seq: Vec::with_capacity(N_REPLAY),
            is_flip: Vec::with_capacity(N_REPLAY),
            n: 0,
            cur: 0,
        }
    }

    /// 记录一步（走子/翻棋成功）（规格 §7：容量满静默丢弃 + 越界 no-op）
    pub fn record(&mut self, from: usize, to: usize, is_flip: bool) {
        if self.n >= N_REPLAY {
            return; // 容量满静默丢弃（和棋 1000 步后半程，诚实边界）
        }
        if from >= N_CELLS || to >= N_CELLS {
            return; // 越界静默 no-op（外部输入脏值丢弃 = 无副作用）
        }
        self.seq.push([from as u8, to as u8]);
        self.is_flip.push(is_flip);
        self.n += 1;
        self.cur = self.n; // 游标跟随记录末尾
    }

    /// 设置游标（clamp 到 [0, n]）
    pub fn cur_set(&mut self, cur: usize) {
        self.cur = if cur > self.n { self.n } else { cur };
    }

    /// ★ RSAVE-001：悔棋时把复盘序列截断到 cur（丢弃撤销步的记录）。
    ///   与 cur_set 配套——只移游标不截断会让下次 record 追加到旧尾，seq 重复。
    pub fn truncate_to(&mut self, cur: usize) {
        let c = if cur > self.n { self.n } else { cur };
        self.seq.truncate(c);
        self.is_flip.truncate(c);
        self.n = c;
        self.cur = c;
    }

    pub fn cur(&self) -> usize {
        self.cur
    }
    pub fn count(&self) -> usize {
        self.n
    }

    /// 回放重建：st = 开局 60 格 cells 快照 + 前 cur 步逐条重走（规格 §7 确定性契约）
    ///
    /// 契约（C 实证）：
    /// ① 基底 = cells 快照（非 30 字节布局），精确还原 rank/side/revealed；
    /// ② 重放前全翻开（revealed=1，引擎 jq_can_move 要求）；
    /// ③ turn/mode 还原开局快照（旧硬编码 BLUE 缺陷已修）；
    /// ④ pieces_left/mines_cleared 归零（重放链自计数，防旧值残带入）；
    ///    ★ ROUND_11 D3-N1：旧注释含幻影字段 stale（Rust State 无此字段，系 C 口径残留），已删；
    /// ⑤ 中途失败（记录与引擎不一致）→ 快照恢复 + 返回 false（防御，不崩）。
    ///
    /// 返回：false=重建失败（已恢复调用方状态）/ true=重建成功。
    ///
    /// ★ ROUND_10 D3-N1 注释修正：旧注释称"仅骨架、重放由调用方驱动"已过时——
    ///   现实现（下方 ①② ... 及逐条重放段）已内置完整重放，本方法自洽完成"快照还原 +
    ///   计数器重置 + 逐条重放"，调用方无需再串接 try_move/flip。
    pub fn rewind_to(&self, st: &mut State, cur: usize) -> bool {
        // ★ 审计 A11：越界 cur clamp 到有效范围（与 cur_set 一致，不再直接拒绝）
        let cur = if cur > self.n { self.n } else { cur };
        // 防御：快照调用方原状态（重放失败时恢复）
        let snap = st.clone();
        // ① 开局 60 格快照还原
        st.cells = self.init_cells;
        // ② turn/mode 还原开局快照
        st.turn = self.turn_init;
        st.mode = self.mode_init;
        // ★ ROUND_40：ai_side 回到开局态（FLIP=UNKNOWN 待首翻定色；LAY=RED 固定），
        //   后续逐条重放的 flip() 会在首翻时重新定 ai_side（确定性重建）。
        st.ai_side = if self.mode_init == crate::state::MODE_FLIP {
            SIDE_UNKNOWN
        } else {
            SIDE_RED
        };
        // ③ winner 重置 + 计数器归零（重放链自计数）
        st.winner = crate::state::Winner::None;
        st.moves_since_eat = 0;
        st.total_moves = 0;
        st.pieces_left = [0, 0];
        st.mines_cleared = [0, 0];
        st.stage = crate::state::Stage::Play;
        // ★ F2 修复：删掉"强制全翻开"——init_cells 已是开局真实状态
        //   （明棋 revealed=true / 暗棋 revealed=false），强制翻开会让暗棋 flip 步回放失败
        //   （can_flip 见 revealed=true 直接拒）。按开局快照原样重放才是确定性重建。
        // ★ 审计 A4：逐条重放前 cur 步（规格 §7 确定性重建）
        for k in 0..cur {
            let (f, t) = (self.seq[k][0] as usize, self.seq[k][1] as usize);
            let ok = if self.is_flip[k] {
                // 暗棋翻棋步：明棋范式下已全翻开 → flip 失败属既定边界（防御中止）
                crate::rules::flip(st, f).is_some()
            } else {
                crate::rules::try_move(st, f, t).is_ok()
            };
            if !ok {
                *st = snap; // 重放失败：恢复调用方状态
                return false;
            }
        }
        true
    }
}
