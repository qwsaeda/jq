//! save::serialize — 状态序列化域（从 save/mod.rs 拆出，ROUND_重构）。
//! serialize_state/deserialize_state（State <-> 文本，存档用）。
use crate::state::{Cell, Rank, RANK_EMPTY, RANK_TOP, Side, SIDE_BLUE, SIDE_RED, SIDE_UNKNOWN, Stage, State, Winner};
use crate::board::N_CELLS;
use super::{N_REPLAY, SAVE_MAGIC, validate_state}; // mod.rs 常量 + 验证域
pub fn serialize_state(st: &State) -> String {
    // ★ ROUND_15 D1-N4：改用 state 单一真值源的 to_raw（原硬编码两处 match 易漂移）
    let stage = st.stage.to_raw();
    let winner = st.winner.to_raw();
    let mut s = format!(
        "{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
        SAVE_MAGIC, st.turn.to_raw(), stage, winner, st.moves_since_eat, st.total_moves,
        st.mines_cleared[0], st.mines_cleared[1], st.pieces_left[0], st.pieces_left[1],
        st.mode, st.cfg[0], st.cfg[1], st.cfg[2], st.cfg[3], st.cfg[4], st.ai_side.to_raw()
    );
    for c in st.cells.iter() {
        s.push_str(&format!("|{},{},{}", c.rank.0, c.side.to_raw(), if c.revealed { 1 } else { 0 }));
    }
    s
}

/// 反序列化 + 分层校验（SPEC §8）：
/// ① magic / 字段数 / 枚举原始域不符 → 拒读（返回 None，调用方状态不变）
/// ② cells 越域格 → 就地净化（rank=0/side=0xFF/revealed=false）
/// ③ 计数负值 → 钳 0
pub fn deserialize_state(text: &str) -> Option<State> {
    use crate::state::{Stage, Winner};
    let parts: Vec<&str> = text.split('|').collect();
    if parts.len() != 17 + N_CELLS || parts[0] != SAVE_MAGIC { return None; }
    let hdr = 17; // ★ ROUND_40：头部新增 ai_side(16) → cells 起点 16→17
    let p = |i: usize| parts[i].parse::<i32>().ok();
    // ★ P2 根治：严格 u8 范围解析——旧 `p(i)? as u8` 会把 256 截断成 0、257 截断成 1
    //   静默接受越域枚举（SPEC §8 要求拒读）。现在解析 i32 后显式判 0..=255 再转。
    let pu8 = |i: usize| -> Option<u8> { let v = p(i)?; if (0..=255).contains(&v) { Some(v as u8) } else { None } };
    // 枚举原始域（硬拒，拒读不改调用方）
    let turn = crate::state::Side::from_raw(pu8(1)?)?;
    if !turn.is_valid() { return None; }
    // ★ ROUND_15 D1-N4：改用 state 单一真值源的 from_raw（与 serialize 对称）
    let stage = Stage::from_raw(p(2)?)?;
    let winner = Winner::from_raw(p(3)?)?;
    let mode = pu8(10)?; // 头部字段：magic(0) turn(1) stage(2) winner(3) mse(4) tm(5) mc0(6) mc1(7) pl0(8) pl1(9) mode(10) cfg(11..16)
    if mode > 1 { return None; }
    let cfg: [u8; 5] = [pu8(11)?, pu8(12)?, pu8(13)?, pu8(14)?, pu8(15)?];
    let ai_side = crate::state::Side::from_raw(pu8(16)?).unwrap_or(SIDE_UNKNOWN);
    let mut st = State {
        cells: [Cell::empty(); N_CELLS],
        enter_base: [false; N_CELLS], // W-08：不持久化，读档视为"本局未移动进入"
        turn, stage, winner,
        moves_since_eat: p(4)?, total_moves: p(5)?,
        mines_cleared: [p(6)?, p(7)?], pieces_left: [p(8)?, p(9)?],
        mode, ai_side, cfg, wgpu_init_done: false, wgpu_log_done: false,
    };
    // ★ ROUND_09 D1-N1 修复：cells 逐格【就地净化】（与 SPEC §8 / validate_state 契约一致）——
    //   旧版对非法 side / revealed="2" / parse 失败走 ? / return None = 硬拒整档，
    //   单格脏字段就丢整份存档，与"越域格强制归零、不拒读"的规格相反。
    //   现所有单格字段异常都归零该格（Cell::empty），整档仍可读。
    for i in 0..N_CELLS {
        let cell_fields: Vec<&str> = parts[hdr + i].split(',').collect();
        // 字段结构异常（非 3 段）也只归零该格，不拒整档
        if cell_fields.len() != 3 { st.cells[i] = Cell::empty(); continue; }
        let rank = match cell_fields[0].parse::<u8>() { Ok(v) => v as i32, Err(_) => { st.cells[i] = Cell::empty(); continue; } };
        let side_raw = match cell_fields[1].parse::<u8>() { Ok(v) => v, Err(_) => { st.cells[i] = Cell::empty(); continue; } };
        // 非法阵营域 → 归 UNKNOWN（不拒整档）；后续 rank 净化按未定方域（≤12）
        let side = crate::state::Side::from_raw(side_raw).unwrap_or(SIDE_UNKNOWN);
        // revealed 非 0/1 → 归 false（不拒整档）
        let mut revealed = match cell_fields[2] { "0" => false, "1" => true, _ => false };
        // ★ ROUND_09 D5-N1 修复：脏档 revealed=true 但 side=UNKNOWN(0xFF) 是不一致态（揭示必已定色）——
        //   困毙扫描两分支都会跳过该格（分支1要 !revealed，分支2要 side≠UNKNOWN）→ 误判困毙。
        //   归一为 revealed=false，退回"可翻未定色子"语义，两分支不再同时落空。
        if revealed && side == SIDE_UNKNOWN { revealed = false; }
        // rank 域 side 感知净化（红≤24 / 蓝·未定≤12，越域归零）
        let rank_limit = RANK_TOP.0 as i32 + if side == SIDE_RED { 0x0c } else { 0 };
        let rank_ok = rank >= 0 && rank <= rank_limit;
        st.cells[i] = if rank_ok {
            Cell { rank: Rank(rank as u8), side, revealed }
        } else {
            Cell::empty()
        };
    }
    // 阶段2：计数负值钳 0（就地净化，不改枚举已校验领域）
    validate_state(&mut st);
    Some(st)
}
