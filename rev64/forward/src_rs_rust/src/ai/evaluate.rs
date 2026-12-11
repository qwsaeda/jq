//! ai::evaluate — 静态评估域（从 ai/mod.rs 拆出，ROUND_重构）。
//! 23 纯评估函数 + ~20 评估常量（evaluate/draw_pressure/piece_threatener/dig_pressure 等）。
//! `evaluate`/`root_camp_bonus`/`root_draw_bonus` 改 `pub(crate)` 供 search 域调用；
//! 其它函数模块内可见（同块互调）。

use crate::board::N_CELLS;
use crate::state::{rank_of, Rank, RANK_BOMB, RANK_FLAG, RANK_MINE, RANK_WORKER, State};
use super::{ai_score, material, Move}; // ai_score（greedy 段 L534）+ material（L434）+ Move（L22）

pub(crate) fn evaluate(st: &State) -> i32 {
    let me = st.turn;
    let opp = me.opposite();
    // ★ PARAM_TUNING_SDD：可注入评估参数（默认 = 基线，零行为变化）。
    let p = super::current_params();
    let mut s = 0i32;
    for (i, c) in st.cells.iter().enumerate() {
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
        // ★ ROUND_34：ruleflip 原文「行营、**大本营**是个安全岛」——安全岛是两处并列，
        //   旧版只给行营加分（大本营无奖励）→ 暗棋下 AI 不知道大本营也安全。
        let base_safe = camp || crate::board::is_base(row, crate::board::cell_col(i) as i32);
        // ★ ROUND_45g（用户"炸弹有营不进"实锤）：炸弹**珍惜生命**——被碰=同归=浪费
        //   （炸弹是唯一能杀司令的子，用低值子换掉=亏）。炸弹进安全岛奖励**高于**普通子
        //   （普通子进营只是躲，炸弹进营是保威慑）。诊断实锤：level3 炸弹进营 evaluate -222
        //   （行营限机动→可动子数差惩罚）< 走 30（-170），故 AI 选暴露 30 不进行营。
        let bonus = if base_safe {
            if rank_of(c).0 as i32 == RANK_BOMB.0 as i32 { CAMP_BONUS_BOMB } else { CAMP_BONUS }
        } else { 0 };
        // ★ ROUND_45g：炸弹**暴露**（非安全岛）= 惩罚（炸弹被碰=同归=浪费；唯一能杀司令
        //   的子不该无谓暴露）。地平线效应：depth4 看不到敌 3 步后碰炸弹，旧评估高估
        //   "暂安暴露"（炸弹走 30）> 进营 → level3 有营不进。暴露罚让深搜选进营。
        if rank_of(c).0 as i32 == RANK_BOMB.0 as i32 && !base_safe {
            if c.side == me {
                s -= BOMB_EXPOSE_PENALTY;
            } else if c.side == opp {
                s += BOMB_EXPOSE_PENALTY;
            }
        }
        // ★ ROUND_45g（用户"炸弹有营不进，让别人碰"实锤）：炸弹是**一次性防御武器**
        //   （碰即同归），**不需要推进/机动**——它是威慑/反制司令的资产，价值=保存（安全），
        //   不是机动。旧版给炸弹发 `advance_bonus`（推进） + `pst_position`（铁路机动/近旗）
        //   像普通子一样 → 炸弹被鼓励走上铁路（暴露）而非进行营（安全岛），
        //   诊断实锤：level3 炸弹进营 root=-36 < 暴露 -28（8 分差全来自 advance+pst 机动）。
        //   修：炸弹 advance/pst 一律 0（只算材料 + 安全岛奖励 - 暴露罚）。
        let is_bomb = rank_of(c).0 as i32 == RANK_BOMB.0 as i32;
        let adv = if is_bomb { 0 } else { advance_bonus(c.side, row) };
        let pst = if is_bomb { 0 } else { pst_position(c.side, i, rank_of(c).0 as i32) };
        if c.side == me {
            s += m + adv + bonus + pst;
        } else if c.side == opp {
            s -= m + adv + bonus + pst;
        }
        // ★ ROUND_51 规则层（SDD §2.2）：威胁罚——**强子**（rank≤3 司令/军长/师长）被威胁
        //   必须保（逃命，罚 = 材料+80）；**弱子**被威胁不罚（当炮灰牺牲，保持进攻——否则
        //   AI 一被威胁就逃，进攻性尽失 → 和棋剧增，实测胜率 5/30→2/30 回归）。
        //   敌子被威胁 → 奖（想吃）；但**攻击者是我方炸弹 → 不给奖**（炸弹待机进营，
        //   不主动威胁——威胁奖会鼓励炸弹出营威胁敌强子，实测炸弹营内率 80%→62% 回归）。
        if c.revealed {
            let my_rank = i32::from(rank_of(c));
            if piece_threatener(st, i, me).is_some() {
                if my_rank <= 3 {
                    s -= threat_penalty(my_rank);
                } else if worker_protection_active(st, me)
                    && my_rank == i32::from(RANK_WORKER.0)
                {
                    // ★ ROUND_60（战术层：工兵保障·阶段区分，2026-12-05，用户"提升 AI 终局转化"）：
                    //   工兵威胁重罚**仅在挖满 3 雷后（胜法阶段）**生效——暗棋工兵是唯一胜法载体，
                    //   挖满雷后工兵被威胁 = 胜法丧失（和棋）。挖雷前（<3）不罚：工兵须保持进攻
                    //   挖雷（重罚会让工兵躲威胁不挖雷 → 不赢，实测"全阶段重罚"胜18→11 负优化）。
                    //   诊断依据（seed5 过程中，winner=None）：挖满雷时工兵 cell8 曼哈顿 2（本应扛旗），
                    //   AI 让工兵退到 cell13 曼哈顿 3（路径被敌工兵互杀+己方地雷堵死）打转 100 步——
                    //   工兵退离旗是"被威胁躲避"（工兵 rank9>3 弱子不罚，旧规则）。
                    //   值低于强子威胁罚（司令≈480）以免过度保守。（设计参数，ROUND_60 实测回归。）
                    s -= WORKER_THREAT_PENALTY;
                }
            } else if let Some(att) = piece_threatener(st, i, opp) {
                let att_rank = i32::from(rank_of(&st.cells[att]));
                if att_rank != RANK_BOMB.0 as i32 {
                    s += threat_penalty(my_rank);
                }
            }
        }
    }
    // ★ ROUND_32 挖雷进度：军棋赢棋的唯一路径是扛旗，而扛旗须先挖满 3 雷
    //   （rules.rs cfg4 门控 mines_cleared>=3）——每挖掉一枚敌雷都是向胜利推进一步。
    //   旧评估完全没有这项 → AI 宁可把工兵留在原地也不挖雷（实测：挖雷净得 +35 材料，
    //   却输给"退行营 +40 行营奖"的静态分），把唯一通往胜利的通道当无价值动作。
    // ★ ROUND_34 修正：**只在该项是胜棋路径时才计分**。原文依据：
    //   ruleflip（翻棋玩法）「一方用工兵挖掉对方三颗地雷后再用工兵扛走对方的军旗，
    //   也能获得胜利」→ 暗棋下挖雷进度 = 胜棋通道。
    //   但 rulelay（布局玩法）「任何棋子都能扛军旗」→ 布局玩法下扛旗不看雷数，
    //   挖雷进度与胜法无关（纯噪声，且会把 AI 往雷区推）。
    //   故：仅 mode==FLIP 且 cfg4 开（暗棋门槛）时计此项。
    // ★ ROUND_52（P0）：`flag_win_threat` 已提至块外（明棋也需扛旗压力）；
    //   `worker_win_pressure` / `MINE_CLEAR_BONUS` 仍留在块内（暗棋专属）。
    if st.mode == crate::state::MODE_FLIP && st.cfg[4] == 1 {
        s += p.mine_clear_bonus
            * (mine_progress(st, me) - mine_progress(st, opp));
        // ★ ROUND_49：暗棋胜机（工兵保存）——见 worker_win_pressure。
        s += worker_win_pressure(st, me);
        // ★ ROUND_53（2026-12-04）挖雷驱动移入暗棋块：旧式在块外（明棋也计）——
        //   明棋任何子可扛旗，不需要挖雷，dig_pressure 对明棋是纯噪声（ROUND_34 意图
        //   即"仅 mode==FLIP 计此项"，历史遗漏移出）。暗棋唯一胜法=挖 3 雷+扛旗，
        //   工兵接近敌雷是战略优先，DIG_K 提高至 12（最近工兵→敌雷每格 12 分，
        //   压过保存工兵 70/个 与推进 2/格）。
        s += p.dig_k * dig_pressure(st, me);
        // ★ ROUND_60（战术层：工兵保障·阶段区分，保留）：工兵威胁重罚仅在挖满 3 雷后（胜法
        //   阶段）生效——挖雷前不罚（工兵须保持进攻挖雷，全阶段重罚胜18→11 负优化）。
    }
    // ★ ROUND_52（P0）：扛旗威胁**两模式通用**（明棋任何子可扛 / 暗棋工兵+挖雷后扛）——
    //   `flag_threat_of` 内部按 `is_flip_rule` 分流。旧代码只在 FLIP+cfg4 块内调用
    //   → 明棋下恒返 0 → AI 永不扛旗（实测明棋 level3 不选 50→55=旗）。
    s += flag_win_threat(st, me);
    // ★ ROUND_34 新增：**可动子数差**（原文依据 = rulelay/ruleflip「杀光对方所有能移动的
    //   棋子则获得胜利」）。旧评估只算材料总额 → 同级互换（材料差 0）与"安全空走"同分，
    //   AI 无杀子动机（"杀光"这条胜法在评估里完全不可见）。
    //   权重用**一个普通子的材料量级**（连长 100）——不是新拍脑袋的数，
    //   而是"少一个能动子 ≈ 少一个连长"的量纲换算（子数与材料同量纲时可加）。
    s += KILL_PIECE_BONUS * (mobile_count(st, me) - mobile_count(st, opp));
    // ★ ROUND_48：接敌压力（hunting）——随机布局下半区位置项失效，AI 的子会原地打转；
    //   本项让 AI 主动朝最近的已知敌子/敌旗靠拢（见 `hunting_pressure` 依据注释）。
    s += p.hunt_k * hunting_pressure(st, me);
    s
}

/// 某方仍可移动的子数（原文「杀光对方所有能移动的棋子则获得胜利」中的"能移动的"）。
/// 旗/雷不可动（原文：军旗/地雷是布防子，非动子）；未翻暗子不算（公开信息外）。
pub(crate) fn mobile_count(st: &State, side: crate::state::Side) -> i32 {
    let mut n = 0;
    for c in st.cells.iter() {
        if c.is_empty() || !c.revealed || c.side != side {
            continue;
        }
        let r = rank_of(c).0;
        if r == RANK_FLAG.0 || r == RANK_MINE.0 {
            continue; // 旗/雷不可动
        }
        n += 1;
    }
    n
}

/// 和棋迫近度（0 = 离和棋还远；越大越接近和棋线）。
///
/// 原文依据：连续 70 步没有吃子判和 / 双方总步数达 1000 步判和（rulelay/ruleflip）。
/// 两条线取"更紧迫"的那条。已过线返回 0（规则层已判和，评估不再介入）。
///
/// ★ ROUND_34 说明（**这是共享量，不是双方差**）：`moves_since_eat` / `total_moves`
/// 是**全局共享计数器**（谁吃子都重置），所以"和棋迫近度"两侧相同 —— 写成
/// `pressure(me) - pressure(opp)` 恒为 0（在 negamax 里还会被整体抵消，等于死码）。
/// 正确的表达位置是**根节点选着**：和棋线逼近时，"吃子"能重置计数器，
/// 因此在根节点给吃子着法加权（见 `root_draw_bonus`）——那里才有区分度。
pub(crate) fn draw_pressure(st: &State) -> i32 {
    let by_total = crate::state::DRAW_TOTAL_MOVES - st.total_moves;
    let by_silence = crate::state::DRAW_MOVES_SINCE_EAT - st.moves_since_eat;
    let left = by_total.min(by_silence).max(0);
    if left >= crate::state::DRAW_MOVES_SINCE_EAT {
        return 0;
    }
    crate::state::DRAW_MOVES_SINCE_EAT - left
}

/// ★ ROUND_45h（用户"有行营不先占"实锤）：根着占营奖励（目标=行营/大本营安全岛）。
///   搜索高估"推进"（攻击性）> 占营（防御性），致"有营不先占"（诊断：lvl3 排长推进
///   压过占营）。根占营奖让防御优先于无目标推进。**仅非吃子/非炸弹/非决胜着**——
///   吃子另有材料分、炸弹有自身安全逻辑、决胜着（MATE）取最快赢，不因占营奖改道。
///   ★ 仅**无安全强吃机会**（逐子 `piece_has_net_capture`——ROUND_51b 全局→逐子门控修正）时发奖——若任意我子能
///   **安全**吃掉相邻敌子（大压小/同级且吃后不被回吃），搜索基础分已含该吃子收益，
///   再发占营奖 = 重复计分（诊断实锤：军长 30->36 占营 base=190 与直接吃 30->35 相同，
///   +奖使其反超吃子 → 有子不吃；深搜：司令 10->15 安全吃工兵被师长占营反超）。
///   设计参数（原文未定义）；< 最低净吃 70。
pub(crate) const ROOT_CAMP_BONUS: i32 = 7;
/// ★ ROUND_51 规则层（SDD §2.4）：无威胁 + 无净得正吃时占营奖（先占营待敌）。
///   ★ ROUND_51b 平衡修正：旧 60 → 占营总奖 = CAMP_BONUS(60)+60 = 120，**超过未来吃子材料
///   (60-100)** → AI 有 2-3 步吃子机会却先占营（over-camp），实测 lvl3 vs lvl1 30 局 6→1 胜
///   （和棋 24→29，AI 过度防御）回归。改为 **3**：占营总奖 63，仍 > 空闲推进 ~50（先占营待敌
///   有效），但 < 最低净吃 ~70（R1 吃子仍优先，不因占营放弃吃）。
///   逐子门控（piece_has_net_capture / piece_threatened）保证：该子有吃 → 不吃营；被威胁 →
///   逃命；无吃无威胁 → 先占营（空闲弱子）。
///   ★ P5 审计补强（2026-12-03）：**设计参数（原文未定义）**——无原版出处，值由 ROUND_51/51b
///   实测回归确定（SDD_WORKFLOW §2.5 禁伪称原版依据）。
pub(crate) const ROOT_CAMP_BONUS_IDLE: i32 = 3;

/// 军棋吃子规则：`atk`（我方 rank）能否吃 `vic`（敌 rank）。
///   大压小：rank 数值小=强（军长 2 吃师长 3）；同级互杀；工兵(9) 吃雷/旗(11/12)；
///   炸弹(10) 吃任何子（军旗除外——非法着，由 rules 层拒）。
pub(crate) fn rank_can_eat(atk: Rank, vic: Rank) -> bool {
    let a = atk.0 as i32;
    let v = vic.0 as i32;
    if a == RANK_BOMB.0 as i32 {
        v != RANK_FLAG.0 as i32
    } else if a == RANK_WORKER.0 as i32 {
        v == RANK_MINE.0 as i32 || v == RANK_FLAG.0 as i32 || v >= a
    } else {
        a <= v
    }
}

/// ★ ROUND_51 规则层（SDD §2.1）：我方子 `idx` 是否被敌已翻子**威胁**（下一步可被吃）。
///   规则依据：rulelay/ruleflip「行营、大本营是个安全岛」——敌**不能吃**营中子，
///   → **安全岛免疫**（营/大本营中子不算威胁）。
///   威胁 = 敌 atk 在**一步可达**（`is_road_step`：正交一步或行营斜线一步，非工兵铁路
///   直线滑行威胁另见诚实边界 §4）且 `rank_can_eat(atk_rank, my_rank)`
///   且我**不能吃 atk**（我能吃它 → 有反制手段，交给搜索权衡吃/逃——否则静态罚会造成
///   双重计分、让 AI 拒吃好交换 [probe_protected_good_exchange_taken]）。
///   ★ 返回**威胁者 cell**（`Some` = 被威胁；`None` = 安全/免疫）——调用方据此区分
///   "攻击者是不是炸弹"（威胁奖不含炸弹威胁，炸弹待机进营不主动威胁）。
pub(crate) fn piece_threatener(st: &State, idx: usize, me: crate::state::Side) -> Option<usize> {
    let my = &st.cells[idx];
    if my.is_empty() || !my.revealed || my.side != me {
        return None;
    }
    let my_rank = rank_of(my);
    let (mr, mc) = (crate::board::cell_row(idx) as i32, crate::board::cell_col(idx) as i32);
    // 安全岛免疫（行营/大本营中子不被吃 → 不算威胁）
    if crate::board::is_camp(mr, mc) || crate::board::is_base(mr, mc) {
        return None;
    }
    let opp = me.opposite();
    for ar in (mr - 1)..=(mr + 1) {
        for ac in (mc - 1)..=(mc + 1) {
            if ar < 0 || ar >= crate::board::BOARD_ROWS as i32
                || ac < 0 || ac >= crate::board::BOARD_COLS as i32 {
                continue;
            }
            if ar == mr && ac == mc {
                continue;
            }
            // 仅一步可达（正交一步 / 行营斜线一步）；非可达斜线（非行营）不构成一步威胁
            if !crate::board::is_road_step(mr, mc, ar, ac) {
                continue;
            }
            let ai = crate::board::cell_index(ar as usize, ac as usize);
            let a = &st.cells[ai];
            if a.is_empty() || !a.revealed || a.side != opp {
                continue;
            }
            let a_rank = rank_of(a);
            if !rank_can_eat(a_rank, my_rank) {
                continue;
            }
            // 我能否吃 atk（rank_can_eat）→ 有反制手段，**不算静态威胁**（交给搜索权衡）
            if rank_can_eat(my_rank, a_rank) {
                continue;
            }
            return Some(ai);
        }
    }
    // ★ 2026-12-09（AI_RULES_ALIGNMENT_SDD AL-1，用户"让大子出行营送死"）：**铁路滑行威胁**。
    //   规则依据：A-铁路（铁路滑行吃子 = 规则内合法吃子，can_move_any 是唯一真值）。
    //   旧实现只看一步相邻 → 铁路滑行（军棋最常见吃子方式）不可见 → 大子离开安全岛进入
    //   滑行射程不罚。只对高价值子（材料 ≥ HANG_MIN_MATERIAL）做精确可达，控制热路径成本：
    //   沿 4 直线找第一个挡线子，是敌已翻子才调一次 can_move_any。
    if material(my_rank.0 as i32) >= HANG_MIN_MATERIAL {
        for (dr, dc) in [(0i32, 1i32), (0, -1), (1, 0), (-1, 0)] {
            let (mut rr, mut cc) = (mr + dr, mc + dc);
            while rr >= 0 && rr < crate::board::BOARD_ROWS as i32
                && cc >= 0 && cc < crate::board::BOARD_COLS as i32 {
                let ai = crate::board::cell_index(rr as usize, cc as usize);
                let a = &st.cells[ai];
                if !a.is_empty() {
                    if a.revealed && a.side == opp {
                        let a_rank = rank_of(a);
                        if rank_can_eat(a_rank, my_rank) && !rank_can_eat(my_rank, a_rank)
                            && crate::rules::can_move_any(st, ai, idx) {
                            return Some(ai);
                        }
                    }
                    break; // 第一个挡线子之后不可直达
                }
                rr += dr;
                cc += dc;
            }
        }
    }
    None
}

/// ★ ROUND_51：`piece_threatener` 的 bool 包装（R4 占营门控 / 快速检查用）。
pub(crate) fn piece_threatened(st: &State, idx: usize, me: crate::state::Side) -> bool {
    piece_threatener(st, idx, me).is_some()
}

/// ★ 2026-12-09（AI_RULES_ALIGNMENT_SDD AL-1/AL-2）：**大子**门槛（材料分界）。
///   原文未定义"大子"（只有位阶表），此为**设计参数**：取团长及以上（材料 ≥ 160）。
///   用途：① 威胁判定的铁路精确扫描只对高价值子做（热路径成本）；② 落点危险审计只罚大子
///   （小子可作炮灰）。
pub(crate) const HANG_MIN_MATERIAL: i32 = 160;

/// ★ 2026-12-09（AL-2，用户"大子出行营送死"实锤）：**落点危险审计**（精确规则可达）。
///
/// 规则依据：D-位阶 + A-铁路（敌子若下一步能合法吃我落点子，按位阶我必被吃）。
/// `exchange_adjust` 只评估吃子落点；空移（最常见）完全不评估 → 大子被"走远"奖励拉进
///   敌铁路滑行射程。本函数：
///   ① `rules::try_move` 真值走一遍（规则单一真值，不重复实现走法）；
///   ② 对敌**已翻明**子逐个 `rules::can_move_any`（含铁路滑行/行营斜线）精确判可达；
///   ③ 敌能吃我、而我不能反吃（能吃=交换，交搜索权衡）→ 记材料损失。
/// 不透视：未翻暗子跳过（与 `ai_score` 暗目标恒 2 同口径）。
/// 返回正分 = 应扣的损失量纲（0 = 安全）。
pub(crate) fn destination_risk(st: &State, from: usize, to: usize, me: crate::state::Side) -> i32 {
    if from >= N_CELLS || to >= N_CELLS {
        return 0;
    }
    let mut child = st.clone();
    if crate::rules::try_move(&mut child, from, to).is_err() {
        return 0;
    }
    if child.stage != crate::state::Stage::Play {
        return 0; // 终局着法（扛旗等）不罚
    }
    let piece = &child.cells[to];
    if piece.is_empty() {
        return 0; // 同归于尽/落点已定
    }
    let my_rank = rank_of(piece).0 as i32;
    if my_rank == RANK_FLAG.0 as i32 || my_rank == RANK_MINE.0 as i32
        || my_rank == RANK_BOMB.0 as i32
    {
        return 0; // 炸弹被碰=同归（使命完成）；雷/旗不可动
    }
    let mat = material(my_rank);
    if mat < HANG_MIN_MATERIAL {
        return 0; // 小子可作炮灰（设计参数）
    }
    let opp = me.opposite();
    let mut worst = 0;
    for o in 0..N_CELLS {
        let oc = &child.cells[o];
        if oc.is_empty() || oc.side != opp || !oc.revealed {
            continue;
        }
        let or_ = rank_of(oc).0 as i32;
        if or_ == RANK_FLAG.0 as i32 || or_ == RANK_MINE.0 as i32 {
            continue;
        }
        if !rank_can_eat(Rank(or_ as u8), Rank(my_rank as u8)) {
            continue;
        }
        if rank_can_eat(Rank(my_rank as u8), Rank(or_ as u8)) {
            continue; // 可反吃 → 交换，交搜索权衡
        }
        if !crate::rules::can_move_any(&child, o, to) {
            continue;
        }
        worst = worst.max(mat);
    }
    worst
}

/// ★ ROUND_51b：`fi` 处我子（side `me`）是否存在**净得正**的相邻吃子候选（ai_score>30，
///   排除同级互杀=1 / 亏吃=-300）。**逐子**门控——`root_camp_bonus` 用它对**该子**判定
///   "该吃就吃（R1）还是先占营（R4）"，不再全局一刀切（全局在真实对局几乎恒真）。
pub(crate) fn piece_has_net_capture(st: &State, fi: usize, me: crate::state::Side) -> bool {
    let a = &st.cells[fi];
    if a.is_empty() || !a.revealed || a.side != me {
        return false;
    }
    let ar = rank_of(a);
    let (fr, fc) = (crate::board::cell_row(fi) as i32, crate::board::cell_col(fi) as i32);
    for dr in -1i32..=1 {
        for dc in -1i32..=1 {
            if dr == 0 && dc == 0 {
                continue;
            }
            let vr = fr + dr;
            let vc = fc + dc;
            if vr < 0 || vr >= crate::board::BOARD_ROWS as i32
                || vc < 0 || vc >= crate::board::BOARD_COLS as i32 {
                continue;
            }
            let vi = crate::board::cell_index(vr as usize, vc as usize);
            let v = &st.cells[vi];
            if v.is_empty() || !v.revealed || v.side == me {
                continue;
            }
            let vrk = rank_of(v);
            if rank_can_eat(ar, vrk)
                && ai_score(ar.0 as i32, vrk.0 as i32, true).is_some_and(|s| s > 30)
            {
                return true;
            }
        }
    }
    false
}

pub(crate) fn root_camp_bonus(st: &State, mv: &Move) -> i32 {
    if mv.is_flip || !st.cells[mv.to].is_empty() {
        return 0; // 翻棋/吃子不走占营奖
    }
    let src = &st.cells[mv.from];
    let src_rank = i32::from(rank_of(src));
    if i32::from(rank_of(src)) == RANK_BOMB.0 as i32 {
        return 0; // 炸弹已有 CAMP_BONUS_BOMB + BOMB_EXPOSE_PENALTY（ROUND_45g）
    }
    let (r, c) = (crate::board::cell_row(mv.to) as i32, crate::board::cell_col(mv.to) as i32);
    if crate::board::is_camp(r, c) || crate::board::is_base(r, c) {
        // ★ ROUND_51b 逐子门控（修复"有营不占"仍 79.8%）：旧 `any_net_positive_capture` /
        //   `any_piece_threatened` 是**全局**——真实对局几乎总有某子可吃/被威胁 → R4 占营奖
        //   几乎从不发 → 弱子被 advance/hunt 拉走不占营。改为**只看源子**：该子自己有净得正吃
        //   → R1（该吃就吃）；该子被威胁 → R2（逃命）；该子无吃无威胁 → R4 先占营。
        if piece_has_net_capture(st, mv.from, st.turn) {
            return 0; // 该子有净得正吃：吃子优先（R1 > R4）
        }
        // ★ ROUND_51：先占营（R4）只对**弱子**（rank≥4）——弱子驻安全岛待敌（"有营不先占"
        //   智残实锤）；**强子**（rank≤3）推进进攻，不因占营拖累（否则 AI 一有营就待机，
        //   进攻性尽失 → 和棋剧增，实测胜率 5/30→2/30 回归）。弱子无威胁 → 高额占营奖。
        if src_rank >= 4 && !piece_threatened(st, mv.from, st.turn) {
            return super::current_params().root_camp_bonus_idle;
        }
        ROOT_CAMP_BONUS
    } else {
        0
    }
}

/// 根节点"破和"加权：和棋线逼近时，吃子着法额外加权（吃子会重置 `moves_since_eat`）。
///
/// 原文依据：rulelay/ruleflip「连续 70 步没有吃子，判和。双方总步数达到 1000 步，判和」
///   —— AI 若一味空走不破和，会把对局走成和棋（双方都不赢）。
///
/// 权重口径：`DRAW_AVOID_BONUS`（设计参数）按"离和棋线的距离"线性放大，
/// 上限不超过一次低值吃子的量级（连长 100）——即"宁可多吃一子破和"，
/// 但不至于为破和而吃明显亏损的子（那种在 evaluate 层已被材料差否决）。
pub(crate) fn root_draw_bonus(st: &State, mv: &Move) -> i32 {
    let pressure = draw_pressure(st);
    if pressure == 0 {
        return 0;
    }
    // 只有真吃子（目标非空且已翻开）能重置计数器
    let is_capture = !mv.is_flip && !st.cells[mv.to].is_empty() && st.cells[mv.to].revealed;
    if !is_capture {
        return 0;
    }
    (pressure * DRAW_AVOID_BONUS).min(DRAW_AVOID_BONUS_CAP)
}

/// 工兵挖雷通路压力（暗棋**唯一胜法之一**）。
///
/// 原文 ruleflip：「一方用工兵挖掉对方三颗地雷后再用工兵扛走对方的军旗，也能获得胜利」
///   → 暗棋下"杀光对方所有可移动的棋子"几乎不可达（敌人子大多未翻、位置未知），
///   **唯一现实胜法就是挖雷 + 扛旗**。
/// ★ 旧评估的缺口：`mine_progress` 只在**已经挖完**后才给分（`mines_cleared`），
///   评估里**没有任何项让工兵"往雷那边走"** → AI 的工兵不去挖雷 → 挖雷通路不可达
///   → AI 只能等 70 步无吃子判和（实测 90~100% 对局是和棋）。
///   本项：我方工兵到「最近敌方已翻雷」的曼哈顿距离均值（越近越好，敌我对称）；
///   已挖满 3 雷时目标改为敌方军旗（扛旗）。
///   ★ P5 审计补强（2026-12-03）：**设计参数（原文未定义）**——无原版出处，
///   值由 ROUND_51 实测回归确定（SDD_WORKFLOW §2.5 禁伪称原版依据）。
pub(crate) const DIG_K: i32 = 12;

/// 我方工兵到挖雷/扛旗目标的平均距离（无工兵 → 视为很远 = 无挖雷通路）
pub(crate) fn dig_pressure(st: &State, me: crate::state::Side) -> i32 {
    let opp = me.opposite();
    // 目标：敌方已翻明的雷；已挖满 3 雷则加敌方军旗（扛旗）
    let mut targets: Vec<(i32, i32)> = Vec::new();
    for (i, c) in st.cells.iter().enumerate() {
        if c.is_empty() || !c.revealed || c.side != opp {
            continue;
        }
        if rank_of(c).0 as i32 == RANK_MINE.0 as i32 {
            targets.push((crate::board::cell_row(i) as i32, crate::board::cell_col(i) as i32));
        }
    }
    if st.mines_cleared[me as usize] >= 3 {
        // ★ ROUND_49 修复：enemy_flag_pos(X) 返回"side != X 的旗"（X 的敌旗）。
        //   旧写 enemy_flag_pos(opp) → 返回**我方自己的旗**（工兵朝自家旗挖，而非敌旗）。
        //   修：enemy_flag_pos(me) 返回 opp 的旗（我方要扛的敌旗）。
        if let Some(fp) = enemy_flag_pos(st, me) {
            targets.push(fp);
        }
    }
    if targets.is_empty() {
        return 0;
    }
    // ★ ROUND_53（2026-12-04）挖雷驱动修复：旧式 `op_avg - my_avg` 是**相对竞速项**——
    //   双方工兵都远离敌雷时 op_avg ≈ my_avg → 差 ≈ 0 → 无激励驱动工兵接近雷，
    //   AI 从不挖雷（实测暗棋 5 局终局 mines_cleared 恒 0，工兵→雷距 5→9 远离）。
    //   旧式也只用 `my_avg`（**所有**工兵平均）——多工兵时单兵接近被稀释。
    //   改**最近工兵→最近敌雷**曼哈顿距离（单兵目标明确）：越近 → 分越高。
    //   值域 [0, HUNT_MAX_DIST]，无工兵恒 0（不驱动）。暗棋唯一胜法=挖 3 雷+扛旗，
    //   故工兵接近敌雷应是暗棋的战略优先（压过保存工兵/推进）。
    let mut min_d = i32::MAX;
    for i in 0..N_CELLS {
        let c = &st.cells[i];
        if c.is_empty() || !c.revealed || c.side != me {
            continue;
        }
        if rank_of(c).0 as i32 != RANK_WORKER.0 as i32 {
            continue;
        }
        let (r, cc) = (crate::board::cell_row(i) as i32, crate::board::cell_col(i) as i32);
        let d = targets
            .iter()
            .map(|&(r2, c2)| (r - r2).abs() + (cc - c2).abs())
            .min()
            .unwrap_or(HUNT_MAX_DIST);
        min_d = min_d.min(d);
    }
    if min_d == i32::MAX {
        return 0; // 无工兵 = 无挖雷通路
    }
    (HUNT_MAX_DIST - min_d).max(0)
}

/// 已挖敌雷数（0-3；脏档负值钳 0、超 3 钳 3——save.rs 另有界校验）。
pub(crate) fn mine_progress(st: &State, side: crate::state::Side) -> i32 {
    st.mines_cleared[side as usize].clamp(0, 3)
}

/// ★ ROUND_32 位置价值表（PST）：① 铁路机动性 ② 军旗攻防距离。
///
/// ★ ROUND_34 依据陈述纠正（旧注释是**错的**，且错误陈述给自创常数"背书"使其长期免于复核）：
///   旧注释称「铁路线上棋子可移动到铁路线上其他任意位置」——**与原版原文矛盾**。
///   原文（rulelay/ruleflip）：「铁路上没有障碍时，**工兵**可在铁路线上任意行走，
///   **其它棋子在铁路线上只能直走，不能转弯**」。即"任意行走"是**工兵专属**，
///   其它棋子是"沿直线滑行多格、但不能转弯"。
///   现按原文如实表述：铁路位对**非工兵**的价值 = 沿直线滑行多格（机动性优于公路
///   每步 1 格）；对**工兵**额外有转弯能力（可换纵线，机动性最强）。
pub(crate) fn pst_position(side: crate::state::Side, i: usize, rank: i32) -> i32 {
    let row = crate::board::cell_row(i) as i32;
    let col = crate::board::cell_col(i) as i32;
    let mut v = 0i32;
    // ① 铁路机动性（行营/大本营不在铁路网，天然不得分）
    if crate::board::is_rail(row, col) {
        // 工兵可拐弯（原文「工兵可在铁路线上任意行走」）→ 机动性最强，给满额；
        // 其它子只能直走（原文「其它棋子在铁路线上只能直走，不能转弯」）→ 给较少。
        v += if rank == RANK_WORKER.0 as i32 { RAIL_BONUS_WORKER } else { RAIL_BONUS };
    }
    // ★ ROUND_48：删除旧「到敌方军旗行(敌大本营行)的距离」项。
    //   旧项前提 = 军旗固定在敌方大本营行（明棋/半区布局）；**ROUND_45e 起暗棋布局全盘
    //   随机**（军旗散落任意非行营格）→ 该前提已失效 → 旧项把 AI 的子拉向**空角落**
    //   （那里根本没有旗）→ AI 的子永不接敌 → 无吃子 → 撞「70 步无吃子判和」。
    //   实测（等级 3 对等级 1 暗棋）：旧版 0 胜 11 和，残局剩 3 子各自分散。
    //   替代项 = `evaluate::hunting_pressure`（朝**最近的已知敌子/敌旗**靠拢）。
    let _ = (side, i, row);
    v
}

/// ★ ROUND_48：接敌压力（hunting）——本方每个已翻明**可动子**到「最近敌方目标」的
///   曼哈顿距离之和；敌方对称。
///   目标 = 敌方已翻明可动子 + 敌方已翻明**军旗**（扛旗即胜 = 直接胜棋目标）。
///   值 = `敌方距离和 − 我方距离和`（我方更近 = 我方取得先手/能决战 → 对我有利）。
///
/// ★ 依据（不是拍脑袋）：ROUND_45e 起暗棋布局**全盘随机** → 「敌旗在敌后场行」「前进
///   即逼近敌阵」等半区前提全部失效 → 旧评估只剩材料项 → AI 的子**原地打转**（实测
///   大量"空移"着法）→ 双方永远接触不到 → 长期无吃子 → 撞「70 步无吃子判和」→
///   暗棋几乎全和棋（等级 3 对等级 1 实测 0 胜 11 和）。接敌项让 AI **主动去找敌子**。
///   幅度 6/格（> 推进项 2/格，< 一次吃子 100+）——只改"往哪走"，不改"吃不吃"。
///   ★ P5 审计补强（2026-12-03）：**设计参数（原文未定义）**——依据为 ROUND_45e 起
///   实测发现（暗棋随机布局→旧评估原地打转→全和棋），非原版出处，值由实测回归确定。
pub(crate) const HUNT_K: i32 = 6;
/// 距离上限（棋盘曼哈顿最大 11+4=15）
pub(crate) const HUNT_MAX_DIST: i32 = 15;

/// 双方已翻明可动子 + 敌方军旗的坐标收集
pub(crate) fn hunt_targets(st: &State, side: crate::state::Side) -> Vec<(i32, i32)> {
    let mut v = Vec::new();
    for (i, c) in st.cells.iter().enumerate() {
        if c.is_empty() || !c.revealed || c.side != side {
            continue;
        }
        let r = rank_of(c).0 as i32;
        // 旗/雷不可动 → 不作为"接敌目标"（但敌方**军旗**单独作目标，见下）
        if r == RANK_FLAG.0 as i32 || r == RANK_MINE.0 as i32 {
            continue;
        }
        // ★ ROUND_49（用户"炸弹不主要进营等别人来撞"实锤）：**炸弹不是接敌目标**。
        //   炸弹是**一次性防御武器**（碰即同归），不该被"接敌压力"拉着朝敌子靠拢
        //   （旧版把炸弹也当 pursuit 目标 → 炸弹被鼓励游走/追敌，而非进营待机）。
        //   同时敌方炸弹也是**陷阱**（我子不该被奖励去接近它）。
        if r == RANK_BOMB.0 as i32 {
            continue;
        }
        v.push((crate::board::cell_row(i) as i32, crate::board::cell_col(i) as i32));
    }
    v
}

/// 敌方已翻明军旗坐标（扛旗即胜的直接目标）
pub(crate) fn enemy_flag_pos(st: &State, side: crate::state::Side) -> Option<(i32, i32)> {
    for (i, c) in st.cells.iter().enumerate() {
        if c.is_empty() || !c.revealed || c.side == side {
            continue;
        }
        if rank_of(c).0 as i32 == RANK_FLAG.0 as i32 {
            return Some((crate::board::cell_row(i) as i32, crate::board::cell_col(i) as i32));
        }
    }
    None
}

/// 接敌压力值（正值 = 我方更接近敌子 → 对我有利）
pub(crate) fn hunting_pressure(st: &State, me: crate::state::Side) -> i32 {
    let opp = me.opposite();
    let mut mine = hunt_targets(st, me);
    let theirs = hunt_targets(st, opp);
    // ★ ROUND_49 修复：**不把敌方军旗加入"接敌目标"**。旧版把敌旗加进 `theirs` →
    //   所有子（含非工兵）都被"接敌压力"朝敌旗靠拢 → 挖满 3 雷后非工兵在旗旁打转
    //   （实测 seed201：非工兵在 (7,1)↔(7,2) 距旗 1-2 格来回 80+ 步，但非工兵**不能扛旗**）。
    //   军旗是**工兵专属**胜法（rules.rs：工兵扛旗），工兵→旗的驱动由 `flag_threat_of`
    //   （工兵专属、按距旗格位陡峭加分）承担，非工兵不应被"接敌"拉着去旗边空转。
    //   我方军旗仍在 `mine`（防御：敌子离我旗越远越好），下方保留。
    if let Some(fp) = enemy_flag_pos(st, me) {
        mine.push(fp);
    }
    if mine.is_empty() || theirs.is_empty() {
        return 0;
    }
    let sum_min = |a: &Vec<(i32, i32)>, b: &Vec<(i32, i32)>| -> i32 {
        a.iter()
            .map(|&(r1, c1)| {
                b.iter()
                    .map(|&(r2, c2)| (r1 - r2).abs() + (c1 - c2).abs())
                    .min()
                    .unwrap_or(HUNT_MAX_DIST)
            })
            .sum()
    };
    sum_min(&theirs, &mine) - sum_min(&mine, &theirs)
}

/// 推进奖励：接近敌旗行（蓝攻 row11，红攻 row0）给轻分，避免 AI 原地不进攻。
pub(crate) fn advance_bonus(side: crate::state::Side, row: i32) -> i32 {
    let r = if side == crate::state::SIDE_BLUE {
        row // 蓝在 0-5，越接近 11 越深入
    } else {
        11 - row // 红在 6-11，越接近 0 越深入
    };
    r * 2
}

/// ★ 2026-11-26 用户"有营不进"：行营/大本营安全奖励（驻营子被敌方保护，不可吃）。
///   取值：适中（< 一次低值吃子 ~70），让 AI 珍惜安全岛但不牺牲吃子机会。
///   实测（行为探针）：①"行营是唯一安全退路"时 AI 退营（search 已看到丢子）；
///   ②"前进也安全"时 AI 偏好进攻（深搜给渐进攻击高值，> 本奖励）——合理取舍；
///   ③"冒进缓慢陷阱"受 depth3 地平线限制（已知局限，见 AI_INTELLIGENCE_IMPROVEMENT.md）。
///   本奖励保证 AI 不因"行营无分"而完全无视安全岛。
/// ★ ROUND_34：覆盖**大本营**（ruleflip「行营、大本营是个安全岛」两处并列）。
pub(crate) const CAMP_BONUS: i32 = 60;
/// ★ ROUND_51 规则层（SDD §2.2）：威胁罚。我子被敌威胁（下一步可被吃，非安全岛）→ 罚；
///   敌子被威胁 → 奖。量级 = 被威胁子材料 + 80（确保"逃命"压过推进/接敌/占营——被威胁
///   时 AI 优先逃，而不是推进/送死）。依据原文「行营、大本营是个安全岛」（安全岛免疫）。
///   设计参数（原文未定义威胁珍惜度；> 一次推进/接敌最大分，< 必胜 MATE 半程）。
pub(crate) const THREAT_BASE: i32 = 80;
/// ★ ROUND_60（战术层：工兵保障·阶段区分，2026-12-05）：**挖满雷后工兵威胁罚**。
///   仅 mode==FLIP && cfg4 && mines_cleared>=3（胜法阶段）生效——挖满雷后工兵被威胁
///   = 胜法丧失（和棋）；挖雷前不罚（工兵须保持进攻挖雷，全阶段重罚胜18→11 负优化）。
///   值低于强子威胁罚（司令 material+80≈480）以免工兵过度保守，高于工兵材料（60）
///   以体现"胜法丧失"量级。（设计参数，原文未定义，ROUND_60 实测回归确定。）
pub(crate) const WORKER_THREAT_PENALTY: i32 = 200;

/// ★ ROUND_60（战术层：工兵保障·阶段区分，2026-12-05）：**工兵保护是否生效**（可测纯函数）。
///   生效条件（三条**同时**）：暗棋（mode==FLIP）+ cfg4（工兵专属胜法开）+ 我方已挖满 3 雷
///   （胜法阶段）。挖雷前（<3）不生效——工兵须保持进攻挖雷（全阶段重罚胜18→11 负优化）。
///   抽为 pub 纯函数供单测锁定阶段语义（突变删 `>=3` 条件 → 判据 FAIL）。
pub fn worker_protection_active(st: &State, me: crate::state::Side) -> bool {
    st.mode == crate::state::MODE_FLIP
        && st.cfg[4] == 1
        && st.mines_cleared[me as usize] >= 3
}
/// 我方被威胁子 → 罚 `material(my_rank) + THREAT_BASE`（强子被威胁罚重，弱子罚轻——弱子
///   可作炮灰牺牲，强子必须保）。敌子被威胁 → 等量奖（敌子将被吃=好）。
pub(crate) fn threat_penalty(rank: i32) -> i32 {
    material(rank) + THREAT_BASE
}
/// ★ ROUND_45g：炸弹专属安全岛奖励（>普通子 CAMP_BONUS，<炸弹吃高价值 304）。
///   炸弹被碰=同归=浪费（唯一能杀司令的子），进安全岛=保威慑。设计参数（原文未定义）。
pub(crate) const CAMP_BONUS_BOMB: i32 = 50;
/// ★ ROUND_45g：炸弹暴露惩罚（非安全岛）。炸弹被碰=同归=浪费，不该无谓暴露。
///   设计参数（原文未定义炸弹珍惜度）；< 炸弹吃司令 304（仍优先吃高价值）。
///   ⚠ 注意：CAMP_BONUS_BOMB=300 恰低于 ai_score(炸弹,司令)=304——炸弹会离开安全岛
///   去杀司令（304>300），但不会浪费在低级子（<300）上。这是"安全第一 + 仍可斩司令"的
///   平衡点（设计参数，原文未定义）。
pub(crate) const BOMB_EXPOSE_PENALTY: i32 = 200;

/// ★ ROUND_32 位置价值表常量。
/// 铁路机动性加分（**设计参数**）：非工兵在铁路线上只能直走（原文），但可沿直线滑行多格，
///   优于公路每步 1 格 → 铁路位价值略高。取值远小于一次吃子（≥60），只作同类局面
///   tie-breaker，不驱动送子/弃子。
pub(crate) const RAIL_BONUS: i32 = 6;
/// 工兵在铁路上的机动性加分（**设计参数**）：原文「工兵可在铁路线上任意行走」——
///   工兵可拐弯换线，机动性显著高于其它子，故给更高加成。
pub(crate) const RAIL_BONUS_WORKER: i32 = 12;

/// ★ ROUND_34 新增：可动子数差权重（**设计参数**，量纲锚定 = 一个连长的材料 100）。
///   原文依据：rulelay/ruleflip「杀光对方所有能移动的棋子则获得胜利」——
///   "杀光"这条胜法必须在评估里可见，否则 AI 无杀子动机。
pub(crate) const KILL_PIECE_BONUS: i32 = 100;

/// ★ ROUND_34 新增：根节点"破和"加权（**设计参数**）。
///   原文依据：rulelay/ruleflip「连续 70 步没有吃子，判和。双方总步数达到 1000 步，判和」。
///   越接近和棋线越该主动吃子破和（吃子重置 `moves_since_eat`）。
///   单位 = 每逼近 1 步的加权；上限 `DRAW_AVOID_BONUS_CAP`（< 一次连长级吃子）。
/// ★ ROUND_48 调幅：旧 (3, CAP=60) 远小于一次低值吃子（连长 100）→ 破和加权
///   **压不过吃子本身**，实测 90~100% 对局仍死于"70 步无吃子判和"
///   （lvl3 vs lvl3 20 局全和、lvl3 vs lvl1 30 局 27 和，其中 25 和由该规则产生）。
///   现 (5, CAP=160)：逼近和棋线时"吃子破和"与"吃子本身"同量级 → 真正能破和。
pub(crate) const DRAW_AVOID_BONUS: i32 = 5;
/// 破和加权上限（设计参数）：不超过一次低价值吃子的量级，
///   即"宁可多吃一子破和"，但不为破和吃明显亏损的子。
pub(crate) const DRAW_AVOID_BONUS_CAP: i32 = 160;
/// ★ ROUND_48：删除旧 `FLAG_ATTACK_K`（军旗行距离项）——其前提（军旗固定在敌方大本营行）
///   已被 ROUND_45e 全盘随机布局废止，替代项见 `hunting_pressure`。
/// 每挖掉一枚敌雷的战略分：扛旗须先挖满 3 雷（rules.rs cfg4 门控），
///   挖雷是把"唯一赢棋通道"往前推的动作，须 > 一次低值吃子才不被浅评估压下。
pub(crate) const MINE_CLEAR_BONUS: i32 = 250;

/// ★ ROUND_49（用户"AI 智商还是很低，没办法陪人玩"实锤）：**暗棋胜机项**。
///   原文（ruleflip）唯一胜法 = 「工兵挖3雷 + 工兵扛旗」。旧评估：
///   ① 工兵材料只 60（最低）→ AI 把**唯一能赢的子**当消耗品送死（实测 6 局工兵送死 8 次）；
///   ② 挖满 3 雷后无"扛旗威胁"项 → AI 从不执行胜法（实测 6 局 0 胜、扛旗 0 次、
///      挖满 3 雷仍 70 步和棋）。
///   修：暗棋（mode==FLIP && cfg4）下
///   ① `WORKER_K` 每存活工兵 = 胜机价值（工兵 ≠ 材料 60，是唯一胜法载体）；
///   ② `FLAG_THREAT_K` 挖满 3 雷后工兵越接近敌旗胜机越高（主导材料，逼 AI 行军扛旗）。
///   （设计参数，原文未定义；量纲 = 材料分，受 MATE 上界约束。）
///   ★ ROUND_49 调幅：旧 WORKER_K=100/FLAG_THREAT_K=220 过度主导评估 → AI 全押胜棋路径、
///   忽视炸弹进营/防御，实测 lvl3 vs lvl1 由 14-0 退到 0胜1负、炸弹营内 83.9%→42.4%。
///   调低到"足以保存工兵/鼓励扛旗，但不压过防御与炸弹进营"。
pub(crate) const WORKER_K: i32 = 70;
/// ★ ROUND_49 调幅（非线性格位）：旧线性 `(HUNT_MAX_DIST - best) * K` 把威胁**摊平**到全盘——
///   工兵距旗 8 格仍得 640 分，但 AI 看不到"长途奔袭扛旗"（depth4 极限），
///   只见"走一步距旗反而更远"（被己方子卡住）→ 工兵原地打转/挖完雷后搁浅（seed201 实测：
///   挖满 3 雷后工兵被己方司令/师长卡在 (1,2)，38 步未动）。
///   改**陡峭格位**：距旗 1 格（几乎必杀）给近胜分、2 格明确胜机、3 格方向，4 格以上才用
///   线性轻引。这样 AI **只在工兵接近敌旗时全力投入**，不会因远端轻引牺牲防御/炸弹进营。
///   ★ P5 审计补强（2026-12-03）：**设计参数（原文未定义）**——无原版出处，
///   值由 ROUND_49 seed201 实测回归确定（SDD_WORKFLOW §2.5 禁伪称原版依据）。
pub(crate) const FLAG_THREAT_DIST1: i32 = 1500; // 距旗 1 格：下一手扛旗（ai_score 旗=5000，此处是"接近"驱动）
pub(crate) const FLAG_THREAT_DIST2: i32 = 600; // 距旗 2 格：明确胜机，驱动推进
pub(crate) const FLAG_THREAT_DIST3: i32 = 250; // 距旗 3 格：胜机方向

/// 某方已翻明存活的工兵数（未翻暗子不算——公开信息外；旗/雷/它子不计）。
pub(crate) fn count_workers(st: &State, side: crate::state::Side) -> i32 {
    st.cells
        .iter()
        .filter(|c| {
            !c.is_empty() && c.revealed && c.side == side
                && rank_of(c).0 as i32 == RANK_WORKER.0 as i32
        })
        .count() as i32
}

/// 暗棋工兵胜机（我方存活工兵数 − 敌方存活工兵数，× WORKER_K）。
pub(crate) fn worker_win_pressure(st: &State, me: crate::state::Side) -> i32 {
    let opp = me.opposite();
    super::current_params().worker_k * (count_workers(st, me) - count_workers(st, opp))
}

/// 挖满 3 雷后的"扛旗威胁"（我方 − 敌方）。工兵离敌旗越近，胜机越高。
pub(crate) fn flag_win_threat(st: &State, me: crate::state::Side) -> i32 {
    let opp = me.opposite();
    flag_threat_of(st, me) - flag_threat_of(st, opp)
}

pub(crate) fn flag_threat_of(st: &State, side: crate::state::Side) -> i32 {
    // ★ ROUND_52（用户"AI 不扛旗"P0 实锤）：**明棋 vs 暗棋分路**。
    //   明棋（rulelay）：「任何棋子都能扛军旗」——不需挖雷，任何己方子到旗即胜。
    //   暗棋（ruleflip + cfg4=1）：「工兵挖 3 雷后扛旗」——mines_cleared≥3 门控。
    //   旧代码无条件检查 mines_cleared → 明棋下恒返 0 → evaluate 无扛旗压力
    //   → negamax 路径 AI 永不扛旗（实测明棋 level3 选 50→30 不选 50→55=旗）。
    let is_flip_rule = st.mode == crate::state::MODE_FLIP && st.cfg[4] == 1;
    if is_flip_rule && st.mines_cleared[side as usize] < 3 {
        return 0; // 暗棋：未挖满 3 雷 → 无扛旗胜法
    }
    let flag = match enemy_flag_pos(st, side) {
        Some(f) => f,
        None => return 0, // 敌旗未翻明 → 无已知目标
    };
    let d = if is_flip_rule {
        // 暗棋：最近存活工兵到敌旗的 BFS 路径距离（见 worker_bfs_dist 注释）
        worker_bfs_dist(st, side, flag)
    } else {
        // 明棋：最近**任意可动子**到敌旗的 BFS 路径距离
        nearest_movable_bfs_dist(st, side, flag)
    };
    if d == i32::MAX {
        return 0; // 无子可达 → 无法执行胜法
    }
    // 陡峭格位：d 小（近旗）→ 威胁大；d 大（绕行）→ 递减到轻引。
    // 单调递减，且 d≥4 恒 < FLAG_THREAT_DIST3（不反向压近距）。
    let p = super::current_params();
    match d {
        1 => p.flag_threat_dist1,
        2 => p.flag_threat_dist2,
        3 => p.flag_threat_dist3,
        4 => 200,
        5 => 170,
        6 => 140,
        7 => 110,
        8 => 90,
        9 => 70,
        // 远（≥10 格）：轻引（不压防御/炸弹进营），只让子"大致朝旗方向走"。
        _ => 50,
    }
}

/// ★ ROUND_52：明棋下**最近任意可动己方子**到敌旗的 BFS 路径距离。
///   与 `worker_bfs_dist` 的区别：明棋任何子都能扛旗（不限工兵），
///   且己方子**不阻挡**（都能让路，非工兵也会移动）。
///   从旗向外 BFS：4 邻 + 行营斜线，空格可过、敌子可过（吃代价忽略）、
///   己方子可过（它们会让路）。首达己方可动子 = 终点。
pub(crate) fn nearest_movable_bfs_dist(st: &State, side: crate::state::Side, flag: (i32, i32)) -> i32 {
    const INF: i32 = i32::MAX / 2;
    let fi = crate::board::cell_index(flag.0 as usize, flag.1 as usize);
    if fi >= crate::board::N_CELLS {
        return INF;
    }
    let mut dist = [INF; crate::board::N_CELLS];
    dist[fi] = 0;
    let mut q = std::collections::VecDeque::new();
    q.push_back(fi);
    while let Some(cur) = q.pop_front() {
        let d = dist[cur];
        let cr = crate::board::cell_row(cur) as i32;
        let cc = crate::board::cell_col(cur) as i32;
        for (dr, dc) in [
            (-1i32, 0i32), (1, 0), (0, -1), (0, 1),
            (-1, -1), (-1, 1), (1, -1), (1, 1),
        ] {
            let nr = cr + dr;
            let nc = cc + dc;
            if nr < 0 || nr >= crate::board::BOARD_ROWS as i32
                || nc < 0 || nc >= crate::board::BOARD_COLS as i32 {
                continue;
            }
            if !crate::board::is_road_step(cr, cc, nr, nc) {
                continue;
            }
            let ni = crate::board::cell_index(nr as usize, nc as usize);
            if dist[ni] != INF {
                continue;
            }
            let c = &st.cells[ni];
            if c.is_empty() {
                dist[ni] = d + 1;
                q.push_back(ni);
            } else if c.side != side {
                dist[ni] = d + 1; // 敌子可过（吃，代价忽略）
                q.push_back(ni);
            } else {
                // 己方子：可过（明棋任何子都能扛旗，它们会让路）
                dist[ni] = d + 1;
                q.push_back(ni);
            }
        }
    }
    // 最近己方可动子（非旗/非雷/非空/已翻明）的路径距离
    let mut best = INF;
    for (i, c) in st.cells.iter().enumerate() {
        if c.is_empty() || !c.revealed || c.side != side {
            continue;
        }
        let r = i32::from(rank_of(c).0);
        if r == RANK_FLAG.0 as i32 || r == RANK_MINE.0 as i32 {
            continue; // 旗/雷不可动
        }
        best = best.min(dist[i]);
    }
    if best >= INF {
        i32::MAX
    } else {
        best
    }
}

/// ★ ROUND_49：工兵到敌旗的**真实路径距离**（BFS，考虑阻挡/绕行）。
///   从旗向外做 BFS：每步 = 公路一步（4 邻 + 行营斜线）。己方**非工兵**格阻挡
///   （工兵不能吃己方子、不能穿过）；空格可过；敌子可过（吃敌子代价忽略——
///   BFS 是路径长度的下界，保守偏长，符合"能到就行"的威胁口径）。
///   返回最近**己方工兵**的路径格数；无工兵可达 → i32::MAX。
///   ★ 只做公路一步（不建模铁路滑行）：保守（铁路只会缩短路径，此处理性偏长不偏短），
///   且正确捕获"被己方子堵死"这一真实根因（曼哈顿做不到）。
pub(crate) fn worker_bfs_dist(st: &State, side: crate::state::Side, flag: (i32, i32)) -> i32 {
    const INF: i32 = i32::MAX / 2;
    let fi = crate::board::cell_index(flag.0 as usize, flag.1 as usize);
    if fi >= crate::board::N_CELLS {
        return INF;
    }
    let mut dist = [INF; crate::board::N_CELLS];
    dist[fi] = 0;
    let mut q = std::collections::VecDeque::new();
    q.push_back(fi);
    while let Some(cur) = q.pop_front() {
        let d = dist[cur];
        let cr = crate::board::cell_row(cur) as i32;
        let cc = crate::board::cell_col(cur) as i32;
        // 4 邻 + 行营斜线（统一用 is_road_step 判定）
        for (dr, dc) in [
            (-1i32, 0i32),
            (1, 0),
            (0, -1),
            (0, 1),
            (-1, -1),
            (-1, 1),
            (1, -1),
            (1, 1),
        ] {
            let nr = cr + dr;
            let nc = cc + dc;
            if nr < 0 || nr >= crate::board::BOARD_ROWS as i32 || nc < 0 || nc >= crate::board::BOARD_COLS as i32 {
                continue;
            }
            if !crate::board::is_road_step(cr, cc, nr, nc) {
                continue;
            }
            let ni = crate::board::cell_index(nr as usize, nc as usize);
            if dist[ni] != INF {
                continue; // 已访问（BFS 首达即最短）
            }
            let c = &st.cells[ni];
            if c.is_empty() {
                dist[ni] = d + 1;
                q.push_back(ni);
            } else if c.side != side {
                dist[ni] = d + 1; // 敌子可过（吃，代价忽略）
                q.push_back(ni);
            } else if rank_of(c).0 as i32 == RANK_WORKER.0 as i32 {
                dist[ni] = d + 1; // 己方工兵 = 终点（记录，不扩展——它堵住通路）
            }
            // 己方非工兵 → 阻挡（不记录，不扩展）
        }
    }
    // 最近己方工兵的路径距离
    let mut best = INF;
    for (i, c) in st.cells.iter().enumerate() {
        if c.is_empty() || !c.revealed || c.side != side {
            continue;
        }
        if rank_of(c).0 as i32 != RANK_WORKER.0 as i32 {
            continue;
        }
        best = best.min(dist[i]);
    }
    if best >= INF {
        i32::MAX
    } else {
        best
    }
}
