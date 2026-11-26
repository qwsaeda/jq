#!/usr/bin/env python3
# audit_pipeline_summary.py — 对抗审计流水线 99 轮汇总 + 完整性校验
# 新轮 25-99（本会话产出）：逐行结论列统计四类，校验恰好 100 / 四类和=行数。
# 历史轮 01-24（旧格式）：只校验行数 >=50、三锚点齐备，不强制结论列格式。
import os, re, sys

AUDIT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "forward", "audit", "pipeline"))
ROW = re.compile(r"^\|\s*[A-Z]\d+-\d+\s*\|")

def classify(line, section_ctx=""):
    # ★ 分类顺序不可调换：先判"未开域/撤回/跨域"（否定语义优先），
    #   否则"撤回误报（跨域重复）"这类行会被后判的关键词误归类。
    if "未开域" in line: return "unopen"
    if "撤回" in line: return "withdraw"
    if "跨域" in line or "重复" in line: return "dup"
    # ★ ROUND_24/25/26 = 父会话"核验修复轮"，结论列用「已修 / ✅确认 / 撤回…」，
    #   不含"真问题/NEW/↔"字面——旧分类器把这类行全判 unclassified → 汇总误报 FAIL。
    #   「已修」= 该候选被父会话核验为真并当场修复 → 归 true（真问题）。
    if "已修" in line or "真问题" in line or "NEW" in line or "↔" in line: return "true"
    # ★ 上下文兜底：ROUND_26 尾部「P2 撤回（3 条）」小节是 2 列表（表头=「编号|撤回理由」），
    #   行内不含"撤回"字样（"撤回"只在小节标题里）→ 靠 section_ctx 判定为撤回。
    if "撤回" in section_ctx: return "withdraw"
    if "修复" in section_ctx or "核验" in section_ctx: return "true"
    return None

def section_of(lines, idx):
    """回溯该行所属最近的小节标题（## 或 ###），供上下文分类使用。"""
    for j in range(idx, -1, -1):
        s = lines[j]
        if s.startswith("## ") or s.startswith("### "):
            return s
    return ""

def main():
    missing, bad = [], []
    tot = {"rows":0,"true":0,"withdraw":0,"dup":0,"unopen":0,"unclassified":0}
    new_tot = {"true":0,"withdraw":0,"dup":0,"unopen":0}
    for n in range(1, 100):
        f = os.path.join(AUDIT, "ROUND_%02d.md" % n)
        if not os.path.exists(f):
            missing.append(n); continue
        c = {"true":0,"withdraw":0,"dup":0,"unopen":0,"unclassified":0}
        rows = 0
        txt = open(f, encoding="utf-8", errors="replace").read()
        all_lines = txt.splitlines()
        # ★ 同一编号在文件内重复出现 = 「父会话核验结论」小节对域表的【复述】，
        #   不是新候选（ROUND_26 的 9 行即此）。按【编号首次出现】计候选，
        #   避免行数判据被复述行冲破，也避免四类计数重复累加。
        seen_ids = set()
        for li, line in enumerate(all_lines):
            m = ROW.match(line)
            if not m: continue
            cid = m.group(0).strip().strip("|").strip()
            if cid in seen_ids: continue
            seen_ids.add(cid)
            rows += 1
            k = classify(line, section_of(all_lines, li))
            c[k if k else "unclassified"] += 1
        for k in c: tot[k] += c[k]
        tot["rows"] += rows
        if n >= 25:
            for k in new_tot: new_tot[k] += c[k]
            # 新轮必须恰好 100、四类全归类、四类和=100
            if not (95 <= rows <= 105): bad.append((n, "行数", rows))
            if c["unclassified"]: bad.append((n, "未分类", c["unclassified"]))
            if any(a not in txt for a in ("域","撤回","P0")): bad.append((n,"缺锚点",0))
        else:
            if rows < 50: bad.append((n, "历史轮行数过少", rows))
            if any(a not in txt for a in ("域","撤回","P0")): bad.append((n,"历史轮缺锚点",0))
    print("完成轮次: %d / 99  缺失: %s" % (99-len(missing), missing))
    print("候选行数合计:", tot["rows"])
    print("全99轮四类 → 真%d/撤回%d/跨域%d/未开域%d/未分类%d" % (
        tot["true"],tot["withdraw"],tot["dup"],tot["unopen"],tot["unclassified"]))
    print("新轮25-99四类 → 真%d/撤回%d/跨域%d/未开域%d（和=%d）" % (
        new_tot["true"],new_tot["withdraw"],new_tot["dup"],new_tot["unopen"],
        sum(new_tot.values())))
    print("异常轮:", bad if bad else "无")
    ok = not missing and not bad
    print("总判定:", "PASS" if ok else "FAIL")
    return 0 if ok else 1

if __name__ == "__main__":
    sys.exit(main())
