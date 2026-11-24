#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""★ 正向 crate 硬编码/魔数审计（用户 2026-11-24 问"是不是写了很多硬代码"）

两道判据（ROUND_17 负向自检补强——旧版只查判据①导致改真值源仍 PASS=假绿）：
  ① 【唯一真值源】每个几何真值只在 coord.rs 定义一次（散落多文件=改一处漏一处）
  ② 【真值正确】coord.rs 里的常量值必须等于原版实测基准（改 78.5→77.5 必须 FAIL）

依据 = 原版 datah 棋盘图实测几何（正向业务资源），不依赖逆向产物。

用法: python3 rev64/tools/magic_number_audit.py [--json]
退出码: 0=通过 / 2=散落或真值漂移
"""
import glob, os, re, sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
CRATE = os.path.join(ROOT, "rev64/forward/src_rs_rust/src")

# (常量名, 期望值, 含义) — 期望值来自原版 datah 棋盘图实测（单一真值源 coord.rs）
# ROUND_17 负向自检：加期望值校验，真值被改即 FAIL。
TRUTH = [
    ("BG_COL0_CX", "78.5", "棋子col0中心X"),
    ("BG_COL_W", "140.5", "棋子列间距"),
    ("BG_ROW0_CY", "222.0", "image_row0中心Y"),
    ("BG_ROW_H", "71.0", "棋子行间距"),
    ("BG_ROW6_CY", "822.0", "image_row6中心Y"),
]
COORD = "render/coord.rs"


def main():
    coord_path = os.path.join(CRATE, COORD)
    coord_src = open(coord_path, encoding="utf-8").read() if os.path.exists(coord_path) else ""
    files = sorted(glob.glob(os.path.join(CRATE, "**", "*.rs"), recursive=True))
    diffs = []

    for const, expected, meaning in TRUTH:
        # 判据②：真值本身是否正确（coord.rs 中 pub const <const>: f32 = <expected>;）
        m = re.search(r"pub const\s+" + re.escape(const) + r":\s*f32\s*=\s*([0-9.]+)\s*;", coord_src)
        if not m:
            diffs.append(f"[{const}] {meaning}：coord.rs 未定义该常量")
        elif m.group(1) != expected:
            diffs.append(f"[{const}] {meaning}：真值漂移！coord.rs={m.group(1)} 期望={expected}（原版基准）")

        # 判据①：该真值是否散落到其他文件（生产代码，非注释/测试/const 定义）
        pat = re.compile(r"(?<![0-9.])" + re.escape(expected) + r"(?![0-9])")
        stray = []
        for f in files:
            rel = os.path.relpath(f, CRATE)
            for i, line in enumerate(open(f, encoding="utf-8").read().split("\n"), 1):
                s = line.strip()
                if s.startswith("//") or "pub const" in s or "assert" in s or rel.endswith("tests"):
                    continue
                if pat.search(s):
                    stray.append(f"{rel}:{i}")
        # coord.rs 里的使用（cell_from_base）是合法的唯一源内部引用，不算散落
        stray = [x for x in stray if not x.startswith(COORD)]
        if stray:
            diffs.append(f"[{const}] {meaning}：真值散落到其他文件 {stray[:5]}")

    if not diffs:
        print(f"✓ {len(TRUTH)} 项几何真值：唯一源=coord.rs 且值全部等于原版基准，无漂移/散落")
        return 0

    print("═" * 78)
    print("魔数审计 FAIL")
    print("═" * 78)
    for d in diffs:
        print("   ✗", d)
    return 2


if __name__ == "__main__":
    sys.exit(main())
