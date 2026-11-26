#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""★ 全仓逆向纯净度门禁（用户 2026-11-24/2026-11-26 指令：逆向资料全删，只留正向开发资料）

背景：2026-11-24 删除了 `rev64/reverse/`、`frida-dump/`、`course_unidbg/` 等主体逆向产物，
但盘点发现仓库仍有 47 个逆向专用工具、7 个翻译体构建脚本、顶层逆向报告与反编译重建目录，
且 `forward_purity_check.py` 只扫**正向 crate + 正向文档** → 对这些结构性残留完全不可见
（门禁覆盖盲区 = 假绿）。

本门禁补上"仓库结构层"的盲区，命中即 FAIL：
  ① 逆向产物路径/文件重新出现（目录、顶层报告、PDF 教材、逆向路线图）
  ② 逆向专用工具文件名回流（so_probe / translated_* / raw_* / thunk_code_map / …）
  ③ 活代码（工具链脚本 + Rust 正向源码）出现逆向依赖关键词
     （unidbg / frida / 影子内存 / 翻译体 / jqt_mem / dispatch 表 / objdump / 反汇编）
  ④ **悬空引用**：活脚本仍调用已删除的逆向脚本/路径（删了但还在调 = 假绿 + 运行必失败）

不阻断（仅告警统计）：
  · 历史台账/文档里的逆向溯源叙述（`rev64/forward/audit/**`、`docs_rs/` 历史类文档）
  · 本门禁自身与 `forward_purity_check.py`（豁免名单内含逆向路径字样）

用法: python3 rev64/tools/reverse_purity_check.py
退出码: 0=仓库结构纯净 / 2=有逆向产物回流或悬空引用
"""
import glob
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

# ── ① 逆向产物路径（存在即 FAIL）──────────────────────────────────────────
FORBIDDEN_PATHS = [
    "rev64/reverse", "rev64/native64", "native64", "frida-dump", "course_unidbg",
    "tqc_reconstructed", "jni_reversal_report.md", "JAVA_LAYER_ANALYSIS.md",
    "rev64/ROADMAP.md",                 # 原"32 位 native → arm64 完整逆向移植"路线图
    "rev64/tools/STATIC_EVIDENCE_INDEX.md",  # 32 位静态佐证索引
    "rev64/tools/mumu_proven_und.json",      # 翻译体 UND 实证基线
]
# 顶层逆向/二进制分析教材 PDF（文件名含这些词即 FAIL）
FORBIDDEN_PDF_PATTERNS = ["二进制", "逆向", "Linux"]

# ── ② 逆向专用工具文件名（回流即 FAIL）────────────────────────────────────
FORBIDDEN_TOOLS = """
alignment_status_check.py arm32_cycle.sh arm32_walkregress.sh bss_backfill.py
bss_single_check.py build_zxj_apk.sh build_zxj_so.sh find_accessors.py
find_full_accessors.py find_singleton_ctors.py gen_arm_thunks.py init_array_check.py
jq32_walktest.py plt_stub_check.py plt_syscall_check.py probe_cycle.py
probe_cycle.sh raw_fallback_cover_check.py raw_linker_reach_check.py
raw_linker_symbols_check.py raw_zone_lib_check.py readelf_rel_check.py
redroid_test.sh rel_dyn_check.py rel_dyn_slots_check.py rename_cnvcs_zxj.py
rodata_event_taxonomy.py rodata_path_map.py rodata_resource_map.py rule_probe_compare.py
rule_probe_known_forks.txt so_probe.py so_seg_layout_check.py so_strings.py
spak_key_check.py t32_to_a64.py text_static_check.py thunk_code_map.py
translated_abi_check.py translated_handlers_check.py translated_jni_check.py
translated_needed_check.py translated_seg_check.py translated_strpool_check.py
rpi_audit.py needed_check.py dispatch_insert.py rust_anything_check.py
rust_geom_check.py rp_desktop_compare.py
""".split()

# ── ③ 活代码逆向依赖关键词 ────────────────────────────────────────────────
RE_DEPENDENCY = re.compile(
    r"unidbg|frida|影子内存|影子运行时|32\s*位翻译体|翻译体\s*so|jqt_mem|"
    r"dispatch\s*表|vtable_dispatch|objdump|反汇编")
# 否定/声明语境（已删除、已移除、不依赖、禁止…）不违规
NEGATION = re.compile(
    r"不依赖逆向|禁止逆向|不认逆向|不用逆向|不把逆向|杜绝逆向|删除逆向|已删逆向|"
    r"逆向资料不得|逆向段已|逆向.*已(删|移除|去掉)|不外推|非逆向|逆向(资料|产物|路径).{0,12}"
    r"(仅作|只作|不阻断|不作为|历史)|历史索引|已随纯正向|"
    r"已整段(删|移除|去掉)|已(删|移除|去掉)(逆向|翻译体)|整段移除")

# 扫描范围：活代码 = 工具链脚本 + Rust 正向源码 + rev64 根脚本
ACTIVE_CODE_GLOBS = [
    "rev64/tools/*.sh", "rev64/tools/*.py", "rev64/*.sh",
    "rev64/forward/src_rs_rust/src/**/*.rs", "rev64/forward/src_rs_rust/tests/*.rs",
]
# 文档（只告警）
DOC_GLOBS = [
    "rev64/forward/docs_rs/*.md", "rev64/forward/audit/**/*.md", "*.md",
]
EXEMPT_FILES = {
    os.path.join(ROOT, "rev64/tools/reverse_purity_check.py"),
    os.path.join(ROOT, "rev64/tools/forward_purity_check.py"),
    os.path.join(ROOT, "rev64/forward/docs_rs/REVERSE_HISTORY.md"),
}
# 检测器文件：正文里的逆向关键词是【黑名单正则/检测清单】，属"检测用"而非"依赖用"
GUARD_FILES = {
    os.path.join(ROOT, "rev64/tools/ui_control_audit.py"),
    os.path.join(ROOT, "rev64/tools/forward_purity_check.py"),
    os.path.join(ROOT, "rev64/tools/reverse_purity_check.py"),
}


def _rel(path):
    return os.path.relpath(path, ROOT)


def scan_paths():
    hits = []
    for p in FORBIDDEN_PATHS:
        full = os.path.join(ROOT, p)
        if os.path.exists(full):
            hits.append((p, "逆向产物路径/文件回流"))
    for p in sorted(glob.glob(os.path.join(ROOT, "*.pdf"))):
        bn = os.path.basename(p)
        if any(k in bn for k in FORBIDDEN_PDF_PATTERNS):
            hits.append((bn, "逆向/二进制分析教材 PDF"))
    return hits


def scan_tools():
    hits = []
    for t in FORBIDDEN_TOOLS:
        for p in glob.glob(os.path.join(ROOT, "**", t), recursive=True):
            if "/.git/" in p or "/target/" in p or "/node_modules/" in p:
                continue
            hits.append((_rel(p), "逆向专用工具回流"))
    return hits


def _iter(patterns):
    seen = set()
    for pat in patterns:
        for p in glob.glob(os.path.join(ROOT, pat), recursive=True):
            if p in seen or os.path.isdir(p):
                continue
            seen.add(p)
            yield p


def scan_code():
    hits = []
    for f in _iter(ACTIVE_CODE_GLOBS):
        if os.path.abspath(f) in EXEMPT_FILES or os.path.abspath(f) in GUARD_FILES:
            continue
        try:
            lines = open(f, encoding="utf-8", errors="replace").read().split("\n")
        except OSError:
            continue
        for i, line in enumerate(lines, 1):
            if RE_DEPENDENCY.search(line) and not NEGATION.search(line):
                hits.append((f"{_rel(f)}:{i}", "活代码逆向依赖", line.strip()[:100]))
    return hits


def scan_dangling():
    """④ 活脚本引用已删除的逆向脚本/路径 → 悬空（跑必失败 / 假绿）"""
    hits = []
    targets = list(FORBIDDEN_TOOLS) + [
        "rev64/reverse", "rev64/ROADMAP.md", "jqt_mem_fuzz_check.sh",
        "vtable_dispatch_fuzz.py", "arm32_verify_all.sh", "arm32_static_evidence.sh",
        "rules_fork_check.py", "rodata_event_cover.py", "link_audit.py",
        "tex_pipeline.py", "regen_vtbl.py", "render_patch.py", "revert_to_sp27.sh",
        "gen_shadow.py", "wire_render_jni.py", "dispatch_insert.py",
    ]
    for f in _iter(ACTIVE_CODE_GLOBS):
        if os.path.abspath(f) in EXEMPT_FILES or os.path.abspath(f) in GUARD_FILES:
            continue
        try:
            text = open(f, encoding="utf-8", errors="replace").read()
        except OSError:
            continue
        for t in targets:
            for i, line in enumerate(text.split("\n"), 1):
                if t in line and not NEGATION.search(line):
                    hits.append((f"{_rel(f)}:{i}", f"悬空引用已删除逆向产物 `{t}`",
                                 line.strip()[:100]))
                    break
    return hits


def scan_docs():
    warn = []
    for f in _iter(DOC_GLOBS):
        if os.path.abspath(f) in EXEMPT_FILES:
            continue
        if os.path.basename(f) == "AGENTS.md":
            continue
        try:
            lines = open(f, encoding="utf-8", errors="replace").read().split("\n")
        except OSError:
            continue
        for i, line in enumerate(lines, 1):
            if RE_DEPENDENCY.search(line) and not NEGATION.search(line):
                warn.append((f"{_rel(f)}:{i}", "文档内逆向溯源（不阻断）",
                             line.strip()[:90]))
    return warn


def main():
    path_hits = scan_paths()
    tool_hits = scan_tools()
    code_hits = scan_code()
    dangling = scan_dangling()
    doc_warn = scan_docs()

    if doc_warn:
        print(f"! 文档内逆向溯源叙述（历史记录，不阻断）{len(doc_warn)} 处")
        for rel, kind, txt in doc_warn[:8]:
            print(f"     · {rel}  {txt[:70]}")
        if len(doc_warn) > 8:
            print(f"     · … 另 {len(doc_warn)-8} 处（历史台账/文档，不作开发依据）")

    blocking = path_hits + tool_hits + code_hits + dangling
    if not blocking:
        print("✓ 全仓逆向纯净度 PASS：无逆向产物/工具/依赖回流，无悬空引用")
        return 0

    print("═" * 78)
    print("全仓逆向纯净度 FAIL（逆向资料不得回流进正向工作区）")
    print("═" * 78)
    for rel, kind in path_hits:
        print(f"   ✗ {rel}  [{kind}]")
    for rel, kind in tool_hits:
        print(f"   ✗ {rel}  [{kind}]")
    for rel, kind, txt in code_hits:
        print(f"   ✗ {rel}  [{kind}]")
        print(f"       {txt}")
    for rel, kind, txt in dangling:
        print(f"   ✗ {rel}  [{kind}]")
        print(f"       {txt}")
    print("─" * 78)
    print(f"阻断命中 {len(blocking)} 处。整改方向：")
    print("  · 逆向产物/工具不得回流（历史索引见 rev64/forward/docs_rs/REVERSE_HISTORY.md）")
    print("  · 活代码不得依赖逆向依据（依据只能是：原版解包业务资源 / 正向规格文档 / 正向源码）")
    print("  · 悬空引用：调用已删除脚本的门禁段要同步摘除（不留死调用）")
    return 2


if __name__ == "__main__":
    sys.exit(main())
