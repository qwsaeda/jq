#!/usr/bin/env python3
"""rules_conformance_report.py — 军棋规则符合性报告（机器生成，可复现证据）。

做什么：
  1. 读 BUSINESS_RULES_SDD.md §1 条款核对表（每行 = 一条原文条款 + 判据测试名）；
  2. 从 `cargo test --lib -- --list` 验证每个引用的测试名**真实存在**（防悬空名）；
  3. 实际跑 `cargo test --lib` 一次，收集每个测试的 PASS/FAIL；
  4. 输出报告：条款 → 测试 → 实测结果；列出「无判据」条款（诚实暴露覆盖缺口）。

证据链定位：
  - 规则原文（第一手）：rev64/dist/spak_res/data_junqi_rulelay.txt / data_junqi_ruleflip.txt
  - 条款映射（SDD）：rev64/forward/docs_rs/BUSINESS_RULES_SDD.md
  - 规格矩阵：rev64/forward/docs_rs/SPEC_RULES.md（spec_trace_check.py 校验锚点）
  - 本报告：每条条款的测试**实测结果**（不是声称，是运行输出）

用法：python3 rev64/tools/rules_conformance_report.py [--out <path>]
退出码：0 = 全部条款有判据且通过；1 = 存在缺口/失败（如实）。
"""
import argparse
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent   # /disk/workspaces/jq
SDD = ROOT / "rev64/forward/docs_rs/BUSINESS_RULES_SDD.md"
CRATE = ROOT / "rev64/forward/src_rs_rust"
DEFAULT_OUT = ROOT / "rev64/forward/docs_rs/BUSINESS_RULES_CONFORMANCE.md"


def parse_clauses(text: str):
    """从 §1 表格抽 (ID, 条款说明, 判据列原文)。表头：| # | 条款 | 原文 | 实现入口 | 验证判据 | 核对 |"""
    rows = []
    in_table = False
    for line in text.splitlines():
        if re.match(r"^\|\s*#\s*\|", line):
            in_table = True
            continue
        if in_table:
            if not line.startswith("|"):
                in_table = False
                continue
            if set(line.replace("|", "").strip()) <= set("-"):
                continue
            cells = [c.strip() for c in line.strip("|").split("|")]
            if len(cells) >= 5:
                rows.append((cells[0], cells[1], cells[4]))
    return rows


def list_tests():
    r = subprocess.run(["cargo", "test", "--", "--list"], cwd=CRATE,
                       capture_output=True, text=True)
    names = []
    for line in r.stdout.splitlines():
        m = re.match(r"^(.*): test$", line.strip())
        if m:
            names.append(m.group(1))
    return names


def run_tests():
    r = subprocess.run(["cargo", "test"], cwd=CRATE, capture_output=True, text=True)
    res = {}
    for line in r.stdout.splitlines():
        m = re.match(r"^test (\S+) \.\.\. (ok|FAILED|ignored)", line.strip())
        if m:
            res[m.group(1)] = m.group(2)
    return res, r.returncode


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", default=str(DEFAULT_OUT))
    args = ap.parse_args()

    clauses = parse_clauses(SDD.read_text(encoding="utf-8"))
    tests = list_tests()
    results, _ = run_tests()

    def match(name: str):
        """把 SDD 里的短测试名匹配到完整测试路径（后缀匹配）。
        SDD 可能写 `rprobe::a1_xxx` 而实际路径是 `rprobe::tests::a1_xxx`（中间有 tests 段）
        → 先整名后缀，再取末段后缀。"""
        hits = [t for t in tests if t == name or t.endswith("::" + name)]
        if not hits:
            last = name.split("::")[-1]
            hits = [t for t in tests if t.split("::")[-1] == last]
        return hits

    lines = [
        "# 军棋规则符合性报告（机器生成）",
        "",
        "> 由 `rev64/tools/rules_conformance_report.py` 生成，勿手改。",
        "> 证据链：规则原文（spak_res rulelay/ruleflip）→ 条款映射（BUSINESS_RULES_SDD §1）",
        "> → 测试实测（本报告）。「无判据」= 诚实缺口，不是通过。",
        "",
        "| 条款 | 说明 | 判据测试 | 实测 |",
        "|---|---|---|---|",
    ]
    gaps, fails, passed = [], [], 0
    for cid, desc, crit in clauses:
        names = re.findall(r"`([A-Za-z0-9_:]+)`", crit)
        # 只留能匹配到真实测试的 token（说明性标识符如 can_move/is_base 不是测试名）
        found, dangling, outcomes = [], [], []
        for n in names:
            hits = match(n)
            if not hits:
                dangling.append(n)
                continue
            for h in hits:
                if h in found:
                    continue
                found.append(h)
                outcomes.append(f"{n}={results.get(h, 'MISSING')}")
        if not found:
            gaps.append((cid, desc, names))
            lines.append(f"| {cid} | {desc} | {'/'.join(names) or '—'} | ❌ 无判据 |")
            continue
        dangling_note = f"（无对应测试：{', '.join(dangling)}）" if dangling else ""
        ok = all(results.get(h) == "ok" for h in found)
        if ok:
            passed += 1
        else:
            fails.append((cid, desc, outcomes))
        lines.append(f"| {cid} | {desc} | {' '.join(outcomes)}{dangling_note} | {'✅' if ok else '❌ FAIL'} |")

    lines += [
        "",
        f"## 汇总",
        "",
        f"- 条款总数：{len(clauses)}",
        f"- 有判据且全部 PASS：{passed}",
        f"- 判据 FAIL：{len(fails)}",
        f"- **无判据（缺口，如实暴露）**：{len(gaps)}",
        "",
    ]
    if gaps:
        lines.append("### 无判据条款")
        for cid, desc, _ in gaps:
            lines.append(f"- {cid} {desc}")
    if fails:
        lines.append("### FAIL 条款")
        for cid, desc, out in fails:
            lines.append(f"- {cid} {desc}: {' '.join(out)}")

    Path(args.out).write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"报告：{args.out}（条款 {len(clauses)} / PASS {passed} / FAIL {len(fails)} / 无判据 {len(gaps)}）")
    return 1 if (gaps or fails) else 0


if __name__ == "__main__":
    sys.exit(main())
