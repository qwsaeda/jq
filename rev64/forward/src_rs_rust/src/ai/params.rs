//! ai::params — 可注入的评估参数（PARAM_TUNING_SDD 步骤 2）。
//!
//! 设计：`AiParams` 是**纯数据**（Copy），默认值 `BASELINE` = 调参前的全部现值
//! （零行为变化）。运行期通过 thread-local 覆盖，生产路径不设覆盖时恒读默认值；
//! 自对弈调参驱动在同一线程内按行棋方切换参数（候选/基线 A/B 染色互换）。
//!
//! 为什么用 thread-local 而不是把 `&AiParams` 穿过 negamax/quiescence/evaluate 全链：
//! 后者要改几十个函数签名与全部测试调用点，回归面远大于收益；thread-local 的作用域
//! 是"单线程内显式 set/restore"，测试线程彼此隔离（libtest 每测试独立线程），
//! 生产代码从不 set → 恒为默认。`with_params` 负责 restore。
//!
//! 约束：`AiParams` 只影响**评估/启发式权重**，不参与规则判定（rules/ 是底线）。

use std::cell::Cell;

/// 可调评估参数（首轮参数空间 = PARAM_TUNING_SDD §参数空间）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AiParams {
    /// 无威胁无净吃时弱子占营奖（evaluate::root_camp_bonus）
    pub root_camp_bonus_idle: i32,
    /// 暗棋每存活工兵胜机价值（evaluate::worker_win_pressure）
    pub worker_k: i32,
    /// 接敌压力权重（evaluate::hunting_pressure）
    pub hunt_k: i32,
    /// 挖雷驱动权重（evaluate::dig_pressure）
    pub dig_k: i32,
    /// 扛旗威胁：距旗 1 格
    pub flag_threat_dist1: i32,
    /// 扛旗威胁：距旗 2 格
    pub flag_threat_dist2: i32,
    /// 扛旗威胁：距旗 3 格
    pub flag_threat_dist3: i32,
    /// 每挖一枚敌雷的战略分
    pub mine_clear_bonus: i32,
    /// 暗棋敌旗未明时翻牌探索压力
    pub flip_explore_k: i32,
}

impl AiParams {
    /// 基线 = 引入 AiParams 前的全部现值（零行为变化的唯一真值）。
    /// 直接引用原评估常量（单一真值，不复制数字）；评估代码读注入参数。
    pub const BASELINE: AiParams = AiParams {
        root_camp_bonus_idle: super::evaluate::ROOT_CAMP_BONUS_IDLE,
        worker_k: super::evaluate::WORKER_K,
        hunt_k: super::evaluate::HUNT_K,
        dig_k: super::evaluate::DIG_K,
        flag_threat_dist1: super::evaluate::FLAG_THREAT_DIST1,
        flag_threat_dist2: super::evaluate::FLAG_THREAT_DIST2,
        flag_threat_dist3: super::evaluate::FLAG_THREAT_DIST3,
        mine_clear_bonus: super::evaluate::MINE_CLEAR_BONUS,
        flip_explore_k: super::greedy::FLIP_EXPLORE_K,
    };

    /// 参数键（顺序稳定；tune.py 与错误信息共用）。
    pub const KEYS: [&'static str; 9] = [
        "root_camp_bonus_idle",
        "worker_k",
        "hunt_k",
        "dig_k",
        "flag_threat_dist1",
        "flag_threat_dist2",
        "flag_threat_dist3",
        "mine_clear_bonus",
        "flip_explore_k",
    ];

    /// 参数值上限（防恶意/手滑的极端值在 debug 构建里整数溢出）。
    pub const MAX_ABS: i32 = 1_000_000;

    pub fn get(&self, key: &str) -> Option<i32> {
        Some(match key {
            "root_camp_bonus_idle" => self.root_camp_bonus_idle,
            "worker_k" => self.worker_k,
            "hunt_k" => self.hunt_k,
            "dig_k" => self.dig_k,
            "flag_threat_dist1" => self.flag_threat_dist1,
            "flag_threat_dist2" => self.flag_threat_dist2,
            "flag_threat_dist3" => self.flag_threat_dist3,
            "mine_clear_bonus" => self.mine_clear_bonus,
            "flip_explore_k" => self.flip_explore_k,
            _ => return None,
        })
    }

    pub fn set(&mut self, key: &str, value: i32) -> Result<(), String> {
        if value.abs() > Self::MAX_ABS {
            return Err(format!(
                "value {value} for '{key}' out of range ±{}",
                Self::MAX_ABS
            ));
        }
        match key {
            "root_camp_bonus_idle" => self.root_camp_bonus_idle = value,
            "worker_k" => self.worker_k = value,
            "hunt_k" => self.hunt_k = value,
            "dig_k" => self.dig_k = value,
            "flag_threat_dist1" => self.flag_threat_dist1 = value,
            "flag_threat_dist2" => self.flag_threat_dist2 = value,
            "flag_threat_dist3" => self.flag_threat_dist3 = value,
            "mine_clear_bonus" => self.mine_clear_bonus = value,
            "flip_explore_k" => self.flip_explore_k = value,
            _ => {
                return Err(format!(
                    "unknown AiParams key '{key}' (valid: {})",
                    Self::KEYS.join(",")
                ))
            }
        }
        Ok(())
    }

    /// 解析 `k=v,k=v` 形式（空串 = 默认值）。未知键/坏值 → Err（不静默忽略）。
    pub fn parse(spec: &str) -> Result<AiParams, String> {
        let mut p = AiParams::default();
        for part in spec.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            let (k, v) = part
                .split_once('=')
                .ok_or_else(|| format!("bad param '{part}' (expected k=v)"))?;
            let v: i32 = v
                .trim()
                .parse()
                .map_err(|_| format!("bad value for '{}': '{}'", k.trim(), v.trim()))?;
            p.set(k.trim(), v)?;
        }
        Ok(p)
    }

    /// 稳定 JSON（字段顺序 = KEYS；供 param_tuning 输出被 tune.py 解析）。
    pub fn to_json(&self) -> String {
        let mut s = String::from("{");
        for (i, k) in Self::KEYS.iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            s.push_str(&format!("\"{}\":{}", k, self.get(k).unwrap_or_default()));
        }
        s.push('}');
        s
    }
}

impl Default for AiParams {
    fn default() -> Self {
        Self::BASELINE
    }
}

thread_local! {
    /// 当前线程生效的参数（生产路径从不 set = 恒 BASELINE）。
    static CURRENT: Cell<AiParams> = const { Cell::new(AiParams::BASELINE) };
}

/// 当前线程参数（热路径：Cell 读取，无锁）。
pub fn current_params() -> AiParams {
    CURRENT.with(Cell::get)
}

/// 覆盖当前线程参数（调用方负责恢复；调参驱动按行棋方 set）。
pub fn set_params(p: AiParams) {
    CURRENT.with(|c| c.set(p));
}

/// 作用域内覆盖参数，退出时恢复（异常展开时线程结束，不会泄漏到其它测试线程）。
pub fn with_params<R>(p: AiParams, f: impl FnOnce() -> R) -> R {
    let prev = current_params();
    set_params(p);
    let r = f();
    set_params(prev);
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 默认值 = 引入参数化前的现值（零行为变化的锚点；改默认必须同时改此断言）。
    #[test]
    fn baseline_default_matches_legacy_values() {
        let d = AiParams::default();
        assert_eq!(d, AiParams::BASELINE);
        assert_eq!(d.root_camp_bonus_idle, 3);
        assert_eq!(d.worker_k, 70);
        assert_eq!(d.hunt_k, 6);
        assert_eq!(d.dig_k, 12);
        assert_eq!(d.flag_threat_dist1, 1500);
        assert_eq!(d.flag_threat_dist2, 600);
        assert_eq!(d.flag_threat_dist3, 250);
        assert_eq!(d.mine_clear_bonus, 250);
        assert_eq!(d.flip_explore_k, 40);
    }

    #[test]
    fn parse_and_set_roundtrip() {
        let p = AiParams::parse("dig_k=1, hunt_k = 7 ,flip_explore_k=0").unwrap();
        assert_eq!(p.dig_k, 1);
        assert_eq!(p.hunt_k, 7);
        assert_eq!(p.flip_explore_k, 0);
        assert_eq!(p.worker_k, AiParams::BASELINE.worker_k, "未指定键保持默认");
        assert!(AiParams::parse("").unwrap() == AiParams::BASELINE);
    }

    #[test]
    fn parse_rejects_unknown_key_and_bad_value() {
        assert!(AiParams::parse("nope=1").unwrap_err().contains("unknown"));
        assert!(AiParams::parse("dig_k=x").unwrap_err().contains("bad value"));
        assert!(AiParams::parse("dig_k").unwrap_err().contains("expected k=v"));
        assert!(AiParams::parse(&format!("dig_k={}", AiParams::MAX_ABS + 1)).is_err());
    }

    #[test]
    fn with_params_restores_previous() {
        assert_eq!(current_params(), AiParams::BASELINE);
        let mut p = AiParams::BASELINE;
        p.dig_k = 0;
        let inside = with_params(p, current_params);
        assert_eq!(inside.dig_k, 0);
        assert_eq!(current_params(), AiParams::BASELINE, "作用域退出必须恢复");
    }

    /// 注入是**活**的（防"参数结构存在但没人读"的假绿）：
    /// 同一局面下 dig_k=0 与默认的 evaluate 必须不同。
    #[test]
    fn param_injection_changes_evaluation() {
        use crate::state::{Cell, Rank, State, MODE_FLIP, SIDE_BLUE, SIDE_RED};
        let mut st = State::new();
        st.mode = MODE_FLIP;
        st.cfg = [1, 1, 1, 1, 1];
        st.turn = SIDE_BLUE;
        st.cells[25] = Cell { rank: Rank(9), side: SIDE_BLUE, revealed: true }; // 蓝工兵
        st.cells[30] = Cell { rank: Rank(11), side: SIDE_RED, revealed: true }; // 红雷（邻格）
        let base = super::super::evaluate(&st);
        let mut p = AiParams::BASELINE;
        p.dig_k = 0;
        let zero = with_params(p, || super::super::evaluate(&st));
        // dig_pressure = 15-1 = 14 → 差值 = 12*14（worker_win_pressure 不受 dig_k 影响）
        assert_eq!(base - zero, AiParams::BASELINE.dig_k * 14,
            "dig_k 必须真实参与评估（base {} zero {}）", base, zero);
    }
}
