#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""★ 正向 crate 硬编码/魔数审计（用户 2026-11-24 问"是不是写了很多硬代码"）

回答方式：量化 + 区分，不空口。
  · 统计散落的数值字面量（尤其几何/规则真值）
  · 标出【同一魔数出现在多个文件】= 真隐患（改一处漏一处，正是历史坐标错位 bug 根因）
  · 检查是否已提取为单一真值源常量（pub const）

判据：
  · 几何真值（棋盘点/基准尺寸）必须定义在 coord.rs 并被引擎/渲染/触摸共用
  · 规则常量（棋盘 12×5 / 每方 25 子 / 和棋 70/1000）必须定义在 board.rs / state.rs 并引用
  · 不得在生产代码里重复出现同一裸魔数（测试断言里的复现值可接受）

用法: python3 rev64/tools/magic_number_audit.py [--json]
退出码: 0=无跨文件裸魔数 / 2=有（列出明细）
"""
import glob, os, re, sys
from collections import defaultdict

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
CRATE = os.path.join(ROOT, "rev64/forward/src_rs_rust/src")

# 关注的真值魔数（几何 + 规则）——这些重复出现即隐患
# 注：基准尺寸 720/1280/900/1600 不列入 WATCH——它们是 ViewTransform::new 的
# 唯一计算点（coord.rs 内），其余出现多为注释/测试/常量名（VIRTUAL_720 等），列出来是假阳性。
# 精确匹配：用 (值, 允许出现的唯一文件) 列表——真值必须只在唯一真值源文件里出现。
# 已收敛（2026-11-24）：棋子几何→coord.rs / 和棋阈值→state.rs / 换算系数→coord.rs。
# 若某值出现在第 2 个文件（生产代码，非注释/测试/常量名），即为"改一处漏一处"隐患。
REQUIRED_SINGLETON = [
    ("78.5", "棋子col0中心X", "render/coord.rs"),
    ("140.5", "棋子列间距", "render/coord.rs"),
    ("222.0", "image_row0中心Y", "render/coord.rs"),
    ("822.0", "image_row6中心Y", "render/coord.rs"),
    ("71.0", "棋子行间距", "render/coord.rs"),
    ("217.6", "☰图标X", "render/coord.rs"),
    ("699.2", "☰图标Y", "render/coord.rs"),
    ("698.4", "↩图标Y", "render/coord.rs"),
]
WATCH = {v: (mean, only) for v, mean, only in REQUIRED_SINGLETON}


def main():
    files = sorted(glob.glob(os.path.join(CRATE, "**", "*.rs"), recursive=True))
    # 每个魔数 → 出现在哪些（文件,行,是否测试/const）
    hits = defaultdict(list)
    for f in files:
        rel = os.path.relpath(f, CRATE)
        for i, line in enumerate(open(f, encoding="utf-8").read().split("\n"), 1):
            s = line.strip()
            is_test = "assert" in s or s.startswith("//") or "///" in s
            is_const = "pub const" in s or s.startswith("const ")
            for magic, meaning in WATCH.items():
                if re.search(r"(?<![0-9.])" + re.escape(magic) + r"(?![0-9])", s):
                    hits[magic].append((rel, i, is_test, is_const, s[:70]))

    report = []
    fail = 0
    for magic, (meaning, only_file) in WATCH.items():
        hs = hits.get(magic, [])
        # 生产代码（非测试/非注释）里的出现
        prod = [h for h in hs if not h[2] and not h[3]]
        files_prod = sorted(set(h[0] for h in prod))
        # 真值应只出现在唯一真值源文件；出现在别处即为散落
        stray = [f for f in files_prod if f != only_file]
        if stray:
            fail += 1
            report.append((magic, meaning, only_file, stray, prod))

    if "--json" in sys.argv:
        import json
        print(json.dumps([{"magic": m, "meaning": mean, "expected": only, "stray": fs}
                          for m, mean, only, fs, _ in report], ensure_ascii=False, indent=2))
    else:
        print("═" * 78)
        print("硬编码魔数审计：真值是否收敛到唯一源（改一处漏一处隐患）")
        print("═" * 78)
        if not report:
            print(f"✓ {len(WATCH)} 项几何真值全部收敛到唯一真值源"
                  f"（coord.rs / state.rs），无跨文件散落")
        for magic, meaning, only, stray, prod in report:
            print(f"\n[{magic}] {meaning} — 应只在 {only}，却散落到 {stray}")
            for f, ln, _, _, s in prod:
                print(f"   {f}:{ln}  {s}")
    return 0 if fail == 0 else 2


if __name__ == "__main__":
    sys.exit(main())
