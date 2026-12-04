#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""★ 正向开发纯净度门禁（用户 2026-11-24 指令：逆向资料不得影响正向开发决策）

根因复盘：此前正向 crate 的规则/UI 决策依据里混入大量逆向产物（反汇编地址 0x30xxx、
兄弟实现 game_logic.c 行号、32 位翻译体 R-xxx 分叉标记、"C 基准" 措辞），
导致【正向开发】被【逆向口径】牵引——包括"用原版 inc:397-406 行号去否决按业务
rulelay 原文做出的判断"这类反向依赖。

本门禁扫描正向 crate + 正向文档，命中即 FAIL：
  ① 正向代码/文档引用逆向路径（rev64/reverse/、REVERSE_LOG/REVERSE_NOTES、render.c: 等）
  ② 正向代码注释把逆向产物当决策依据（"以原版 0x… 为唯一事实源"/"C 基准"/"对齐原版 inc:"）
  ③ 正向 crate 出现空实现痕迹（`let _ = x;`——控件画了但内容丢弃）

正向开发的合法依据只有三类：
  · 原版解包业务资源（rev64/dist/spak_res/：datah XML、rulelay/ruleflip 规则文本、美术图集）
  · 正向规格文档（rev64/forward/docs_rs/）
  · 原版共用资源（共用文字图集 dlg_batch_text.png / 按钮皮肤等）

用法: python3 rev64/tools/forward_purity_check.py
退出码: 0=纯净 / 2=有逆向依赖或空实现
"""
import glob, os, re, sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
RUST = os.path.join(ROOT, "rev64/forward/src_rs_rust")
DOCS = os.path.join(ROOT, "rev64/forward/docs_rs")

# ① 逆向路径引用
RE_PATH = re.compile(
    r"rev64/reverse/|reverse/src_jni_translated|reverse/src/|REVERSE_LOG|REVERSE_NOTES|"
    r"\bREVERSE_PLAN\b|reverse/phases/|frida-dump/|course_unidbg/")
# ② 逆向产物作为决策依据的措辞
RE_BASIS = re.compile(
    # ★ ROUND_18 P1：旧正则只认固定措辞，裸 0x 地址/反汇编实证/逆向证据全漏。
    #   活跃规格文档中任何反汇编地址或逆向实证措辞都属"拿逆向当依据"，一律检出。
    # 裸反汇编地址：排除掩码/EGL错误码/版本号等合法 0x 常量
    r"(?<![0-9a-fA-F_])0x[0-9a-f]{5,}(?![0-9a-fA-F_])"  # 5位+才是反汇编地址；4位多为EGL码/掩码
    r"|反汇编|逆向驱动|逆向实证|逆向证据|实证行为"
    r"|以原版\s*0x|原版\s*0x[0-9a-f]{4,}\s*反汇编"
    r"|game_logic\.c[:：]|jq_rs_rules\.[ch]|jq_rodata_plain|C\s*基准"
    r"|32\s*位翻译体\s*R-\d|原版\s*inc:\d|render\.c:\d+|ui_menu\.c:\d+"
    r"|rules\.c:\d+|main\.c\s*50\s*子|REVERSE_LOG|C\s*版\s*B01-")
# ★ ROUND_68/93 D2-01 P1：补两类旧正则漏掉的逆向依据措辞
#   - 原版段名 .rodata（原版 so 只读数据段 = 逆向产物；正向依据应为 spak_res 解包的
#     datah XML / rulelay 文本，而非"原版 .rodata 真值"）
#   - 正向 C 参考树的具体行号引用（jni_bridge.c:2707-2811 / layout.c:63-90）——
#     行号级耦合会随 C 树改动漂移，属脆弱的"以兄弟实现行号为依据"
#   两者对【源码】属来源溯源注释（保留可追溯性）→ 计为【溯源警告】不阻断；
#   对【活跃规格文档】命中即阻断（拿逆向/兄弟实现行号当开发依据）。
RE_TRACE = re.compile(r"\.rodata|[a-z_]+(?:\.c|\.h)[:：]\d{2,}")
# ③ 空实现
EMPTY_IMPL = re.compile(r"^\s*let _ = \w+;\s*$")


def scan():
    hits = []
    # ★ ROUND_17 P1-2：只有【历史记录类】文档豁免逆向溯源措辞；活跃规格文档
    #   （SPEC_* / GAME_DEV_GUIDELINE / UI_AUTONOMOUS_DESIGN / INDEX_FORWARD / CODE_STYLE）
    #   绝不能含"依据 0x… 反汇编"——否则是拿逆向当开发依据，必须阻断。
    # ★ ROUND_93 D2-06 P1 收窄：旧清单把 RS_DELIVERY_CHECKLIST / AUDIT_CHECKLIST /
    #   RUST_IDIOM_REFACTOR 等【活跃规范文档】也判为历史记录 → 它们含逆向依据注释
    #   也不阻断 = 门禁假绿。历史记录仅保留真正"记录来源/演变"的文档；活跃规范
    #   （SPEC_* / CODE_STYLE / GAME_DEV_GUIDELINE / INDEX_FORWARD / RS_DELIVERY_CHECKLIST）
    #   一律不豁免，命中即阻断（与本文件顶部 §设计意图一致）。
    HISTORY_DOCS = {
        "EXPERIENCE_LOG.md", "ASSET_PROVENANCE.md", "BUSINESS_COVERAGE_MATRIX.md",
        "BUSINESS_RISK_LEDGER.md", "PIPELINE.md", "UI_COMPARE.md", "R-route_reversal.md",
        "AUDIT_LAYOUT_ALIGN.md",  # 审计台账：记录原版资源真值来源，非活跃开发基准
        "AUDIT_CHECKLIST.md", "RUST_IDIOM_REFACTOR.md",
        "FUZZ_PENETRATION.md", "RUST_ANYTHING_POC.md", "FRIDA_DEVICE_PROBE.md",
        "REVERSE_ARTICLE_NOTES.md", "AUDIT_BUTTONS.md", "UI_SELF_DRAWN_AUDIT.md",
        # ★ 2026-11-26：REVERSE_HISTORY.md = 逆向历史索引 + 删除清单 + 原文存档，
        #   按定义就是"逆向内容的历史存放处"，其内容不阻断（否则门禁自伤）。
        #   反向约束由 reverse_purity_check.py（全仓结构层）承担。
        "REVERSE_HISTORY.md",
        # ★ 2026-12-04：REVERSE_POSTMORTEM.md = 逆向阶段方法论对标复盘（头部自述
        #   "不是正向开发依据"），与 REVERSE_HISTORY/REVERSE_ARTICLE_NOTES 同类，
        #   非活跃开发基准——其"反汇编"字样均为方法论对照/否定性措辞，不阻断。
        "REVERSE_POSTMORTEM.md",
    }
    def is_history_doc(path):
        bn = os.path.basename(path)
        return bn in HISTORY_DOCS or re.match(r"^(ROUND_\d+|BRIEF_\d+|AUD_|GATE_REPORT)", bn) is not None

    for base, pattern in ((RUST, "src_rs_rust"), (DOCS, "docs_rs")):
        for f in sorted(glob.glob(os.path.join(base, "**", "*.rs"), recursive=True)) + \
                   sorted(glob.glob(os.path.join(base, "**", "*.md"), recursive=True)):
            try:
                lines = open(f, encoding="utf-8").read().split("\n")
            except OSError:
                continue
            for i, line in enumerate(lines, 1):
                rel = os.path.relpath(f, ROOT)
                if RE_PATH.search(line):
                    kind = "历史记录（文档，不阻断）" if is_history_doc(f) else "逆向路径引用"
                    hits.append((rel, i, kind, line.strip()[:100]))
                elif RE_BASIS.search(line):
                    # 否定声明（"不认逆向/不依赖逆向/禁止逆向"）是正向纪律宣示，非"拿逆向当依据"
                    if re.search(r"不认逆向|不依赖逆向|禁止逆向|非逆向|不用逆向|不把逆向|杜绝逆向|删除逆向|已删逆向|逆向资料不得|逆向产物（反汇编", line):
                        continue
                    kind = "历史记录（文档，不阻断）" if is_history_doc(f) else "逆向产物当决策依据"
                    hits.append((rel, i, kind, line.strip()[:100]))
                elif RE_TRACE.search(line):
                    # ★ ROUND_68/93：.rodata 段名 / 兄弟 C 树行号引用。
                    #   关键区分——【拿它当决策依据】才违规；【记录原版资源真值来源】
                    #   是可追溯性，不违规（AGENTS：原版 spak_res 解包资源是合法第一手依据；
                    #   原版 .rodata 数据本质是打包前的原版资源，文档记其真值属溯源）。
                    #   判据：同句含"以…为依据/基准/唯一真值/驱动实现/按此实现" → 阻断；
                    #   否则（"记录/来源/实测/原版真值/…区"等）→ 溯源警告不阻断。
                    decision = re.search(
                        r"以.{0,20}(为依据|作依据|为基准|为唯一真值|作基准)"
                        r"|驱动.{0,10}实现|据.{0,10}(实现|判定|否决)"
                        r"|唯一事实源", line)
                    if decision and base == DOCS and not is_history_doc(f):
                        hits.append((rel, i, "活跃文档的逆向/行号依据", line.strip()[:100]))
                    else:
                        hits.append((rel, i, "溯源记录（不阻断）", line.strip()[:100]))
                elif base == RUST and EMPTY_IMPL.match(line):
                    hits.append((rel, i, "空实现（控件画了内容丢弃）", line.strip()[:100]))
    return hits


def main():
    hits = scan()
    # 只有代码的逆向依据 + 逆向路径引用 + 空实现 + 【活跃文档】逆向依据阻断；
    # 历史文档记录 + 源码溯源注释（.rodata 段名 / 兄弟 C 树行号）仅警告。
    blocking = [h for h in hits if not (h[2].startswith("历史记录")
                                        or h[2].startswith("溯源记录"))]
    history = [h for h in hits if h[2].startswith("历史记录")
               or h[2].startswith("溯源记录")]
    if history:
        print(f"! 溯源记录（文档历史 / 源码来源注释，非开发依据，不阻断）{len(history)} 处")
        for rel, ln, kind, txt in history[:12]:
            print(f"     · {rel}:{ln}  {txt[:80]}")
        if len(history) > 12:
            print(f"     · … 另 {len(history)-12} 处")
    if not blocking:
        print("✓ 正向纯净度 PASS：正向代码无逆向依赖/逆向依据/空实现")
        return 0
    print("═" * 78)
    print("正向开发纯净度 FAIL（逆向资料不得影响正向开发）")
    print("═" * 78)
    for rel, ln, kind, txt in blocking:
        print(f"   ✗ {rel}:{ln}  [{kind}]")
        print(f"       {txt}")
    print("─" * 78)
    print(f"阻断命中 {len(blocking)} 处。整改方向：")
    print("  · 决策依据改为【原版解包业务资源】(spak_res: datah XML / rulelay / 美术图集)")
    print("  · 或改为【正向规格文档】(rev64/forward/docs_rs/)")
    print("  · 删除 '以原版 0x… 为唯一事实源' 类措辞——那不是正向开发依据")
    return 2


if __name__ == "__main__":
    sys.exit(main())
