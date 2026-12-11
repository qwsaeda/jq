#!/usr/bin/env python3
"""自对弈参数调优驱动（PARAM_TUNING_SDD 步骤 4）。

机制：坐标下降。每个候选参数先过战术题库（tests/tactical_bank.rs，全命中才继续），
再跑 A/B 自对弈（tests/param_tuning.rs：同种子染色互换 + Bradley-Terry Elo +
bootstrap 95% 置信区间）。**晋级条件 = Elo 差 95% 下界 > 0**，否则回退；
纪律门禁（规则底线/零可避免送死/炸弹零弱子吃）任一失败即拒绝。

用法（在 rev64/forward/src_rs_rust 下）：
  python3 scripts/tune.py --pairs 1 --rounds 1 --keys dig_k --max-evals 2
  python3 scripts/tune.py --pairs 100 --release            # 真实调参
  python3 scripts/tune.py --start "dig_k=12,hunt_k=6" --dry-run

诚实边界（与 SDD 一致）：
  - 1 对 = 2 局（染色互换），样本小；Elo CI 宽，只有粗差异可检出。
  - 军棋 70 步判和 → 和棋多、信息量低；下界 > 0 是保守晋级线。
  - 参数调优不能突破搜索深度地平线（depth4）；量级提升仍需 MCTS/PIMC。
"""

import argparse
import json
import math
import os
import subprocess
from pathlib import Path

PARAM_KEYS = [
    "root_camp_bonus_idle",
    "worker_k",
    "hunt_k",
    "dig_k",
    "flag_threat_dist1",
    "flag_threat_dist2",
    "flag_threat_dist3",
    "mine_clear_bonus",
    "flip_explore_k",
]

BASELINE = {
    "root_camp_bonus_idle": 3,
    "worker_k": 70,
    "hunt_k": 6,
    "dig_k": 12,
    "flag_threat_dist1": 1500,
    "flag_threat_dist2": 600,
    "flag_threat_dist3": 250,
    "mine_clear_bonus": 250,
    "flip_explore_k": 40,
}

# 坐标下降步长（约为基线值的 10%~25%；可按参数覆盖）
DEFAULT_STEPS = {
    "root_camp_bonus_idle": 3,
    "worker_k": 20,
    "hunt_k": 2,
    "dig_k": 4,
    "flag_threat_dist1": 300,
    "flag_threat_dist2": 150,
    "flag_threat_dist3": 100,
    "mine_clear_bonus": 50,
    "flip_explore_k": 10,
}

JSON_PREFIX = "PARAM_TUNING_JSON "


def parse_spec(spec: str) -> dict:
    out = dict(BASELINE)
    for part in spec.split(","):
        part = part.strip()
        if not part:
            continue
        k, _, v = part.partition("=")
        k = k.strip()
        if k not in BASELINE:
            raise SystemExit(f"unknown param '{k}' (valid: {','.join(PARAM_KEYS)})")
        out[k] = int(v)
    return out


def spec_of(params: dict) -> str:
    return ",".join(f"{k}={params[k]}" for k in PARAM_KEYS)


def elo_from_score(p: float) -> float:
    p = min(max(p, 1e-6), 1 - 1e-6)
    return 400.0 * math.log10(p / (1.0 - p))


def bootstrap_ci(scores, reps=2000, seed=0):
    """确定性 LCG（与 param_tuning.rs 同参数）→ 95% Elo CI。"""
    if not scores:
        return (0.0, 0.0)
    state = (seed ^ 0x9E3779B97F4A7C15) & 0xFFFFFFFFFFFFFFFF

    def next_u64():
        nonlocal state
        state = (state * 6364136223846793005 + 1442695040888963407) & 0xFFFFFFFFFFFFFFFF
        return state

    elos = []
    n = len(scores)
    for _ in range(reps):
        total = 0.0
        for _ in range(n):
            total += scores[(next_u64() >> 33) % n]
        elos.append(elo_from_score(total / n))
    elos.sort()
    # 与 Rust f64::round（半数远离 0）对齐，避免 Python 银行家舍入造成 ±1 索引漂移。
    pick = lambda q: elos[int(math.floor((len(elos) - 1) * q + 0.5))]
    return (pick(0.025), pick(0.975))


def run(cmd, cwd, env, timeout):
    if timeout:
        return subprocess.run(
            cmd, cwd=cwd, env=env, capture_output=True, text=True, timeout=timeout
        )
    return subprocess.run(cmd, cwd=cwd, env=env, capture_output=True, text=True)


def tactical_bank(cfg, spec):
    env = dict(cfg.env)
    env["JQ_AI_PARAMS"] = spec
    r = run(["cargo", "test", "--test", "tactical_bank"], cfg.root, env, cfg.timeout)
    return r.returncode == 0, (r.stdout + r.stderr)[-1500:]


def ab_score(cfg, spec):
    env = dict(cfg.env)
    env["JQ_AI_PARAMS"] = spec
    env["JQ_TUNE_PAIRS"] = str(cfg.pairs)
    env["JQ_TUNE_SEED_BASE"] = str(cfg.seed_base)
    env["JQ_TUNE_LEVEL"] = str(cfg.level)
    cmd = ["cargo", "test"]
    if cfg.release:
        cmd.append("--release")
    cmd += ["--test", "param_tuning", "--", "--ignored", "--nocapture"]
    r = run(cmd, cfg.root, env, cfg.timeout)
    for line in r.stdout.splitlines():
        if line.startswith(JSON_PREFIX):
            data = json.loads(line[len(JSON_PREFIX):])
            # tune.py 独立复算 Elo（汇总口径），并与 Rust 报告值对账防漂移。
            scores = data.get("pair_scores", [])
            mean = sum(scores) / len(scores) if scores else 0.5
            elo = elo_from_score(mean)
            lo, hi = bootstrap_ci(scores, seed=cfg.seed_base)
            if abs(elo - data.get("elo", elo)) > 1.0 or abs(lo - data.get("elo_lo", lo)) > 1.0:
                raise SystemExit(
                    f"Elo 复算不一致（Rust {data.get('elo')}/{data.get('elo_lo')} "
                    f"vs Python {elo:.1f}/{lo:.1f}）"
                )
            data["elo"] = elo
            data["elo_lo"] = lo
            data["elo_hi"] = hi
            return data, (r.stdout + r.stderr)[-1500:]
    return None, (r.stdout + r.stderr)[-3000:]


def evaluate(cfg, params, label):
    spec = spec_of(params)
    print(f"\n=== {label}: {spec}", flush=True)
    if cfg.dry_run:
        print("  [dry-run] cargo test --test tactical_bank", flush=True)
        print("  [dry-run] cargo test --test param_tuning -- --ignored --nocapture", flush=True)
        return None
    ok, out = tactical_bank(cfg, spec)
    if not ok:
        print("  bank=FAIL → 候选拒绝（战术题库未全命中）", flush=True)
        print(out, flush=True)
        return {"spec": spec, "accepted": False, "reason": "tactical_bank_failed"}
    data, out = ab_score(cfg, spec)
    if data is None:
        print("  AB=FAIL（无 PARAM_TUNING_JSON 输出）→ 候选拒绝", flush=True)
        print(out, flush=True)
        return {"spec": spec, "accepted": False, "reason": "ab_failed"}
    gates = data.get("gates", {})
    gates_ok = bool(gates.get("rules_ok")) and bool(gates.get("discipline_ok"))
    accepted = gates_ok and data["elo_lo"] > 0
    print(
        f"  bank=pass elo={data['elo']:+.1f} "
        f"CI=[{data['elo_lo']:+.1f},{data['elo_hi']:+.1f}] "
        f"W/D/L={data['wins']}/{data['draws']}/{data['losses']} "
        f"gates={'pass' if gates_ok else 'FAIL'} → "
        f"{'ACCEPT' if accepted else 'REJECT（下界≤0 或门禁失败）'}",
        flush=True,
    )
    data["accepted"] = accepted
    return data


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--root", default=str(Path(__file__).resolve().parents[1]), help="crate 根目录")
    ap.add_argument("--start", default="", help="起始参数 k=v,k=v（默认基线）")
    ap.add_argument("--keys", default=",".join(PARAM_KEYS), help="本轮参与坐标下降的键")
    ap.add_argument("--pairs", type=int, default=4, help="每候选 A/B 对数（每对 2 局）")
    ap.add_argument("--seed-base", type=int, default=0)
    ap.add_argument("--level", type=int, default=2)
    ap.add_argument("--rounds", type=int, default=2)
    ap.add_argument("--max-evals", type=int, default=8)
    ap.add_argument("--release", action="store_true", help="release 构建（真实调参建议开）")
    ap.add_argument("--timeout", type=int, default=0, help="单命令超时秒（0=不限）")
    ap.add_argument("--dry-run", action="store_true")
    ap.add_argument("--out", default="target/param_tuning_result.json")
    args = ap.parse_args()

    current = parse_spec(args.start)
    keys = [k.strip() for k in args.keys.split(",") if k.strip()]
    for k in keys:
        if k not in BASELINE:
            raise SystemExit(f"unknown key '{k}'")
    root = Path(args.root)
    env = dict(os.environ)

    cfg = argparse.Namespace(
        root=root, env=env, pairs=args.pairs, seed_base=args.seed_base,
        level=args.level, release=args.release, timeout=args.timeout,
        dry_run=args.dry_run,
    )

    history = []
    evals = 0
    for rnd in range(1, args.rounds + 1):
        improved = False
        for key in keys:
            step = DEFAULT_STEPS[key]
            for sign in (+1, -1):
                if evals >= args.max_evals:
                    break
                cand = dict(current)
                cand[key] = max(0, cand[key] + sign * step)
                if cand[key] == current[key]:
                    continue
                evals += 1
                data = evaluate(cfg, cand, f"R{rnd} {key} {sign:+d}")
                if data is None:
                    continue
                history.append({"round": rnd, "key": key, "delta": sign * step, **data})
                if data.get("accepted"):
                    current = cand
                    improved = True
                    print(f"  → 接受：{key} = {cand[key]}", flush=True)
                    break
                print(f"  → 回退：{key} 保持 {current[key]}", flush=True)
            if evals >= args.max_evals:
                break
        if not improved or evals >= args.max_evals:
            break

    result = {"baseline": BASELINE, "accepted_params": current, "history": history}
    out = Path(args.out)
    if not out.is_absolute():
        out = root / out
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(result, ensure_ascii=False, indent=2))
    print(f"\n最终参数：{spec_of(current)}")
    print(f"结果写入：{out}")


if __name__ == "__main__":
    main()
