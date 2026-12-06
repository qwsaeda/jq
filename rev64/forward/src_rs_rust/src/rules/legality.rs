//! rules::legality — 走子判定域（从 rules/mod.rs 拆出，ROUND_重构）。
//! move_legal（走子合法性核心）+ validate_layout（布局校验）+ can_move/can_move_any/death_detail。
//! 依赖 rail 域（walkable/rail_path_*，move_legal 调）+ board/state。
//! pub(crate) 导出供动作执行域（try_move）+ 测试跨模块调用。
#[allow(unused_imports)]
use crate::board::{cell_col, cell_index, cell_row, is_base, is_camp, is_rail, is_road_step, N_CELLS};
use crate::state::{rank_of, side_valid, Cell, Ev, RANK_BOMB, RANK_EMPTY, RANK_FLAG, RANK_MINE, RANK_TOP, RANK_WORKER, Side, SIDE_BLUE, SIDE_RED, SIDE_UNKNOWN, Stage, State, Winner, MODE_FLIP};
use crate::rules::rail::{reconstruct_rail_path, rail_path_engineer, rail_path_engineer_path, rail_path_straight, walkable}; // rail 域（move_legal 调）
pub(crate) fn move_legal(st: &State, from: usize, to: usize, turn: Option<Side>) -> bool {
    use crate::state::{Stage, Winner};
    if st.stage != Stage::Play {
        return false;
    }
    // ★ ROUND_86 D5-01/D5-02 P1 一处根治：旧版只挡 stage!=Play，未挡
    //   【stage=Play 但 winner 已决】的脏档（读档/测试注入可构造）。该状态下
    //   炸弹分支先清双方格后才判 winner → 棋子已清但胜负不更新（D5-01）；
    //   吃旗分支 on_flag_capture 因 winner 已决提前 return → 棋子不落盘（D5-02）。
    //   修：终局判定【前置】到合法性入口，任何已决胜负态一律拒绝走子。
    if !matches!(st.winner, Winner::None) {
        return false;
    }
    if from == to {
        return false;
    }
    if from >= N_CELLS || to >= N_CELLS {
        return false;
    }
    // None = 忽略回合（原 -1）；Some(t) 校验阵营域（原 >1 拒收）。
    if let Some(t) = turn {
        if !t.is_valid() {
            return false;
        }
    }

    let src = &st.cells[from];
    let dst = &st.cells[to];
    if src.is_empty() {
        return false;
    }
    let sr = rank_of(src);

    // 回合校验（None=忽略回合时跳过）
    if let Some(t) = turn {
        if src.side != t {
            return false;
        }
    }
    // 军旗/地雷不可动
    if sr == RANK_FLAG || sr == RANK_MINE {
        return false;
    }
    // ★ ROUND_37（W-08 / R-06 裁决）：源格在大本营 + cfg1 开 → 冻结不可动。
    //   但**只有"本局移动进入过"的子才冻结**（enter_base[from]）；开局摆入大本营的棋子
    //   （原版布局 byte28 排长落 (0,3)/(11,1)）不算"进入"，可正常移动——
    //   否则每方各有 1 枚子从开局永久冻结（暗棋下还因安全岛不可被吃）= 死子缺陷。
    if st.cfg[1] == 1 && is_base(cell_row(from) as i32, cell_col(from) as i32) && st.enter_base[from] {
        return false;
    }
    // 暗棋：未翻不可动（src 未揭示；ROUND_45e 随机布局未翻 side 已有预分配色，零业务靠 revealed）
    if !src.revealed {
        return false;
    }
    let me = src.side;

    // ★ ROUND_46（用户裁决「大本营也是营，可以出营」，2026-11-30）：放宽 ROUND_41——
    //   未翻暗子仍不能走（上方源侧已拒）；但**大本营内的翻出子**可撞未翻暗子、
    //   翻开按 rank 结算。根因：暗棋随机布局下大本营子四周全是未翻暗子（ROUND_41 恒拒）
    //   → 永久卡死；原版暗棋（ruleflip）无「进入大本营不能再移动」禁例（仅明棋 rulelay 有），
    //   标准玩法允许翻出子撞未翻子、翻开再结算。info-leak 契约：目标未翻不透视其 side/rank，
    //   仅校验连通性（一步公路/铁路滑行），具体结算在 try_move 翻开后按 rank 处理。
    //   ★ ROUND_39：炸弹不可撞未翻目标（恐毁暗旗，恒拒）。
    //   ★ ROUND_41 保留：非大本营翻出子撞未翻目标仍恒拒（未翻暗子零业务，仅可 flip）。
    if st.mode == crate::state::MODE_FLIP && !dst.is_empty() && !dst.revealed {
        let fr2 = cell_row(from) as i32;
        let fc2 = cell_col(from) as i32;
        // 仅大本营内翻出子可撞开（用户裁决「大本营也是营，可以出营」）；其余维持 ROUND_41。
        if !is_base(fr2, fc2) {
            return false;
        }
        if sr == RANK_BOMB {
            return false; // ROUND_39：炸弹不冒险撞暗子（恐毁暗旗）
        }
        let tr2 = cell_row(to) as i32;
        let tc2 = cell_col(to) as i32;
        if is_road_step(fr2, fc2, tr2, tc2) {
            return true;
        }
        if is_camp(tr2, tc2) {
            return false;
        }
        if sr == RANK_WORKER {
            return rail_path_engineer(st, fr2, fc2, tr2, tc2);
        }
        return rail_path_straight(st, fr2, fc2, tr2, tc2);
    }

    // 目标被己方占 → 拒
    if !dst.is_empty() && dst.side == me {
        return false;
    }
    // ★ ROUND_39（用户裁决 R-04）：**旗不允许被撞毁** —— 炸弹撞军旗为非法着法。
    //   用户 2026-11-29 明确裁决：军旗不可被炸弹撞毁（覆盖原文"包括军旗"歧义）。
    //   已翻明的军旗：sr==炸弹 直接拒；工兵/其它子扛旗不受影响（cfg3 门在 try_move）。
    //   未翻暗旗：暗棋下不透视其真 rank（info-leak 契约），撞上去按现有规则结算——
    //   但 try_move 炸弹分支已不再"撞旗判胜"，暗旗若真为旗则由下面 try_move 处理。
    if sr == RANK_BOMB && !dst.is_empty() && dst.revealed && rank_of(dst) == RANK_FLAG {
        return false;
    }
    // 行营安全岛：敌方子不能吃行营中子（空行营可一步进入）
    let tr = cell_row(to) as i32;
    let tc = cell_col(to) as i32;
    if is_camp(tr, tc) && !dst.is_empty() && dst.side != me {
        return false;
    }
    // ★ 行营语义（依据 = 原版游戏内规则说明 rulelay/ruleflip，业务第一手）：
    //   「行营是个安全岛，进入以后，敌方棋子不能吃行营中的棋子」——只禁"吃"，未禁"进"。
    //   故：敌方可进入行营（进去后我方吃不掉它），己方子可自由走出行营去吃子
    //   （行营是安全岛非陷阱）。源侧无行营拦截 → 行营内的子能出来吃相邻敌子。
    //   暗棋 + cfg4 开：大本营安全岛（敌方不可吃大本营普通子，雷/旗除外）
    // ★ ROUND_23 P1：加 dst.revealed 门——大本营里未翻暗子不透视其真 rank（雷/旗除外判断
    //   只对已翻明子生效）；未翻暗子当作可进入，翻开再结算（与 cfg4 雷/旗门同口径）。
    if st.mode == crate::state::MODE_FLIP
        && st.cfg[4] == 1
        && is_base(tr, tc)
        && !dst.is_empty()
        && dst.side != me
        && dst.revealed
    {
        let dbr = rank_of(dst);
        if dbr != RANK_MINE && dbr != RANK_FLAG {
            return false;
        }
    }
    // 暗棋 + cfg4 开：雷/旗仅工兵可攻（旗须已挖满 3 雷）
    // ★ cfg4=0 时三条全退明棋语义（SPEC_HUMAN_PLAY §2 cfg4 作用域：①雷仅工兵②旗仅工兵且挖满3雷
    //   ③大本营安全岛；cfg4=0 → 明棋任意子可攻雷/旗）。ROUND_58 曾误判 P2-1"仅工兵应恒成立"
    //   解耦过激（把"撞雷送死"当违规吃雷），已回退——cfg4 门控是 SPEC 定义的有意行为，非 bug。
    // ★ ROUND_23 P1 修复（透视/info-leak）：旧版用 rank_of(dst) 读【隐藏真 rank】且无 revealed 门——
    //   未翻暗雷/暗旗会被此门静默拒（非工兵 can_move=false），玩家点已翻子撞暗子无响应，
    //   且能靠"能否点动"反推暗子 rank（信息泄露），与 SPEC §5.2「未翻暗子可撞」冲突。
    //   修：仅对【已翻明】的雷/旗施加 cfg4 工兵门槛；未翻暗子跳过此门（撞上去翻开再结算）。
    {
        let dr = rank_of(dst);
        if st.mode == crate::state::MODE_FLIP
            && st.cfg[4] == 1
            && !dst.is_empty()
            && dst.revealed  // ★ 只判已翻明的雷/旗；未翻暗子不透视
            && (dr == RANK_MINE || dr == RANK_FLAG)
        {
            if dr == RANK_MINE {
                if sr != RANK_WORKER {
                    return false; // 雷仅工兵可吃
                }
            } else {
                if sr != RANK_WORKER {
                    return false; // 旗仅工兵可扛
                }
                if side_valid(me) && st.mines_cleared[me as usize] < 3 {
                    return false; // 须已挖满 3 雷
                }
            }
        }
    }
    // 大本营目标格：空大本营恒拒（布局期仅军旗/地雷可入，对局期空大本营无落点）
    // ★ 依据 rulelay 原文「军旗必须放在大本营中」+ ruleflip「大本营的地雷、军旗可以吃」
    //   → 大本营内可被吃的是雷/旗；普通子进大本营按 cfg4 门控（暗棋下大本营是安全岛）。
    if is_base(tr, tc) {
        // ★ ROUND_37（R-05 裁决）：原文只说"进入任何大本营的棋子不能再移动"，
        //   并**未禁止**进入空大本营。旧实现恒拒 → 军旗被扛走后该格永久封死（不合理）。
        //   现允许进入空大本营（落子后由 enter_base 标记冻结）。
        if dst.is_empty() {
            // 允许进入；冻结由 try_move 收口处 enter_base[to]=true 维护
        }
        // 暗棋：大本营内普通子不可被吃（仅雷/旗）——审计 A2：须受 cfg4 门控，cfg4=0 退明棋语义
        // ★ ROUND_24 D5-N1（ROUND_23 同型残留修复）：暗棋未翻暗子不得被透视真 rank。
        //   上道 cfg4 雷/旗门已加 dst.revealed，这一道大本营门漏了——
        //   旧版对未翻普通子返回 false、对未翻雷/旗返回 true，玩家/AI 可凭"能否撞进去"
        //   反推大本营里暗子的兵种（信息泄露 + 与 SPEC §5.2「未翻暗子可撞」冲突）。
        //   修：仅对【已翻明】的普通子施加"大本营安全岛"限制；未翻暗子跳过本门，
        //   撞上去再翻开按真实兵种结算（与上道门同口径）。
        let d_rank = rank_of(dst);
        if st.mode == crate::state::MODE_FLIP
            && st.cfg[4] == 1
            && dst.revealed
            && d_rank != RANK_MINE
            && d_rank != RANK_FLAG
        {
            return false;
        }
    }
    // ★ 2026-11-25 架构级重写（用户指正"棋子对角不进行营"）：一步相邻统一查【公路线拓扑】
    //   board::is_road_step 是唯一真值——正交细线 + 行营斜线（原版底图实测 X 纹）。
    //   旧实现手写 4 邻接（dr/dc 判定）→ 行营对角全缺；又叠一层"camp→camp 全放行"补丁
    //   （旧 src_in_camp 特例）→ 互相矛盾且不可推导。现删补丁，全交给 is_road_step。
    let fr = cell_row(from) as i32;
    let fc = cell_col(from) as i32;
    if is_road_step(fr, fc, tr, tc) {
        return true;
    }
    // 目标为行营但非一步公路线：不可滑行进入（行营非铁路，is_rail 会拒），直接收口。
    //   行营之间对角的合法移动已由 is_road_step 覆盖（camp 斜线），无需特例放行。
    if is_camp(tr, tc) {
        return false;
    }
    // 铁路滑行
    if sr == RANK_WORKER {
        return rail_path_engineer(st, fr, fc, tr, tc);
    }
    rail_path_straight(st, fr, fc, tr, tc)
}

// ---- 布局限制校验（rulelay「棋子布局限制」三条）----
/// 布局限制（rulelay 原文：炸弹不能放在第一行 / 地雷只能放在最后两行 / 军旗只能放在大本营）。
///
/// 【口径裁决（原文未定义行号基准，此为实现口径）】
///  - "第一行" = 己方大本营所在行（蓝 row0 / 红 row11）——己方最后的防线；
///  - "最后两行" = 己方大本营行及其相邻行（蓝 row0/1 / 红 row10/11）。
///  - "大本营" = `board::is_base`（蓝(0,1)(0,3) / 红(11,1)(11,3)）。
///
/// 说明：原版有布阵编辑 + 校验流程（`strings.rs` 的 LEI_ERROR/QI_ERROR/LAY_ERROR），
/// Rust 侧暂无 SETUP 编辑 API，故此函数用于：① 钉死固定布局合法（回归）；
/// ② 为将来补布阵编辑提供唯一真值校验入口。
/// 返回第一个违规的错误文案（与 `strings.rs` 文案一致），合法返回 None。
pub fn validate_layout(st: &State) -> Option<&'static str> {
    for (i, c) in st.cells.iter().enumerate() {
        if c.is_empty() || !side_valid(c.side) {
            continue;
        }
        let row = cell_row(i) as i32;
        let r = rank_of(c);
        let back_two = if c.side == crate::state::SIDE_BLUE { row <= 1 } else { row >= 10 };
        let first_row = if c.side == crate::state::SIDE_BLUE { row == 0 } else { row == 11 };
        if r == RANK_BOMB && first_row {
            return Some("炸弹不能放在第一行");
        }
        if r == RANK_MINE && !back_two {
            return Some(crate::strings::LEI_ERROR);
        }
        if r == RANK_FLAG && !is_base(cell_row(i) as i32, cell_col(i) as i32) {
            return Some(crate::strings::QI_ERROR);
        }
    }
    None
}

// ---- 公开 API ----

/// 当前回合走子合法性（规格 §3）
pub fn can_move(st: &State, from: usize, to: usize) -> bool {
    move_legal(st, from, to, Some(st.turn))
}

/// ★ ROUND_42（用户"棋子无故消失，有没有日志记录每个子怎么死的"）：
///   吃子/同归的【死亡明细】纯函数——返回 None 表示非捕获（无死亡）。
///   输出：攻击方/受害方 rank·side·格位 + 事件 + 受害是否真消失（GONE=该格已空，
///   SURVIVED=同归/被吃子存活——用于区分"受害被吃"vs"受害幸存"的动画/逻辑差异）。
///   供 android_impl 打 logcat + setprop；非 android 桌面可单测格式。
pub fn death_detail(before: &State, st: &State, from: usize, to: usize, ev: Ev) -> Option<String> {
    if !ev.is_capture() {
        return None;
    }
    if from >= N_CELLS || to >= N_CELLS {
        return None;
    }
    let attacker = &before.cells[from];
    let victim = &before.cells[to];
    if attacker.is_empty() || victim.is_empty() {
        return None;
    }
    // victim 是否真消失：吃子/同归/扛旗/挖雷后 victim 被移除，攻方落位或格空；
    //   Ev::Dead（攻方被吃）时防守方 survivor 留在原位 → victim 仍在。按字段级不等判定。
    let now_to = &st.cells[to];
    let victim_gone = now_to.rank != victim.rank
        || now_to.side != victim.side
        || now_to.revealed != victim.revealed;
    Some(format!(
        "DEATH attacker={:?} rank{} cell{} victim={:?} rank{} cell{} ev={:?} victim={}",
        attacker.side, rank_of(attacker).0, from,
        victim.side, rank_of(victim).0, to, ev,
        if victim_gone { "GONE" } else { "SURVIVED" }
    ))
}

/// 忽略回合的走子合法性（困毙判定用，turn=-1）
pub fn can_move_any(st: &State, from: usize, to: usize) -> bool {
    move_legal(st, from, to, None)
}
