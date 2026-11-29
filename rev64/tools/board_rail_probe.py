#!/usr/bin/env python3
"""board_rail_probe.py — 从【运行时棋盘底图】逐段判定铁路线，产出可复现判据。

背景（ROUND_35）：
  `board.rs` 声称铁路拓扑真值来自 `spak_res/d095_aligned.png` 实测，但**运行时渲染用的是
  `src_rs_rust/assets/board_bg.png`**（= 原版 datax_177 的无损 PNG 重编码，见
  docs_rs/ASSET_PROVENANCE.md）。两者 md5 不同、行距不同（d095_aligned 行距 ~63px，
  board_bg 行距 71px，与 coord.rs 常量 BG_ROW_H=71 精确吻合）。
  → 拓扑必须以**运行时底图**为准，否则"实测真值"取错了对象。

用法：
  python3 rev64/tools/board_rail_probe.py            # 打印判定表
  python3 rev64/tools/board_rail_probe.py --json     # 机器可读
  python3 rev64/tools/board_rail_probe.py --check     # 与 board.rs 声明比对，退出码 0/1

判据（不靠肉眼）：
  铁路 = 粗黑墨线（连续深色像素游程宽度 >= 阈值）
  公路 = 细线（游程宽度小）
  采样点取【相邻两格之间的中点】，避开节点圆（节点圆直径 ~30px 会污染读数）。
"""
from __future__ import annotations

import json
import struct
import sys
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
BG_PNG = ROOT / "rev64/forward/src_rs_rust/assets/board_bg.png"

# ---- 棋盘几何（与 src/render/coord.rs 同源，720×1280 基准）----
BG_COL0_CX = 78.5
BG_COL_W = 140.5
BG_ROW0_CY = 222.0
BG_ROW_H = 71.0
BG_ROW6_CY = 822.0
BOARD_ROWS = 12
BOARD_COLS = 5

# 深色墨线阈值（灰度）与"粗黑"最小游程宽度
INK_LUMA = 70
RAIL_MIN_WIDTH = 8


def col_cx(c: int) -> float:
    return BG_COL0_CX + c * BG_COL_W


def row_cy(r: int) -> float:
    return BG_ROW0_CY + r * BG_ROW_H if r < 6 else BG_ROW6_CY + (r - 6) * BG_ROW_H


def decode_png(path: Path) -> tuple[int, int, int, bytes]:
    d = path.read_bytes()
    pos, idat, w, h, ct = 8, b"", 0, 0, 0
    while pos < len(d):
        ln = struct.unpack(">I", d[pos : pos + 4])[0]
        typ = d[pos + 4 : pos + 8]
        data = d[pos + 8 : pos + 8 + ln]
        if typ == b"IHDR":
            w, h = struct.unpack(">II", data[:8])
            ct = data[9]
        elif typ == b"IDAT":
            idat += data
        pos += 12 + ln
    raw = zlib.decompress(idat)
    bpp = 4 if ct == 6 else 3
    stride = w * bpp
    out = bytearray(h * stride)
    prev = bytearray(stride)
    i = 0
    for y in range(h):
        f = raw[i]
        i += 1
        line = bytearray(raw[i : i + stride])
        i += stride
        if f == 1:
            for x in range(bpp, stride):
                line[x] = (line[x] + line[x - bpp]) & 255
        elif f == 2:
            for x in range(stride):
                line[x] = (line[x] + prev[x]) & 255
        elif f == 3:
            for x in range(stride):
                a = line[x - bpp] if x >= bpp else 0
                line[x] = (line[x] + ((a + prev[x]) >> 1)) & 255
        elif f == 4:
            for x in range(stride):
                a = line[x - bpp] if x >= bpp else 0
                b = prev[x]
                c = prev[x - bpp] if x >= bpp else 0
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                pr = a if (pa <= pb and pa <= pc) else (b if pb <= pc else c)
                line[x] = (line[x] + pr) & 255
        out[y * stride : (y + 1) * stride] = line
        prev = line
    return w, h, bpp, bytes(out)


class Board:
    def __init__(self, path: Path):
        self.w, self.h, self.bpp, self.raw = decode_png(path)

    def luma(self, x: int, y: int) -> int:
        o = (y * self.w + x) * self.bpp
        r, g, b = self.raw[o], self.raw[o + 1], self.raw[o + 2]
        return (r * 299 + g * 587 + b * 114) // 1000

    def is_ink(self, x: int, y: int) -> bool:
        return self.luma(x, y) < INK_LUMA

    def run_width_h(self, y: int, cx: float, half: int = 18) -> int:
        """沿 x 方向的最长连续墨游程（用于量【竖线】的宽度）。"""
        best = cur = 0
        for x in range(int(cx) - half, int(cx) + half + 1):
            if 0 <= x < self.w and self.is_ink(x, y):
                cur += 1
                best = max(best, cur)
            else:
                cur = 0
        return best

    def run_width_v(self, x: int, cy: float, half: int = 18) -> int:
        """沿 y 方向的最长连续墨游程（用于量【横线】的宽度）。"""
        best = cur = 0
        for y in range(int(cy) - half, int(cy) + half + 1):
            if 0 <= y < self.h and self.is_ink(x, y):
                cur += 1
                best = max(best, cur)
            else:
                cur = 0
        return best

    def dark_bands(self, seq: list[int], min_w: int = 2) -> list[tuple[int, int, int]]:
        """把一维墨色序列切成连续暗带 [(起,止,宽)]（阈值 110，含双细带）。"""
        out: list[tuple[int, int, int]] = []
        start = -1
        for i, v in enumerate(seq + [255]):
            if v < 110:
                if start < 0:
                    start = i
            else:
                if start >= 0 and i - start >= min_w:
                    out.append((start, i - 1, i - start))
                start = -1
        return out


def probe(b: Board) -> dict:
    """逐段判定：竖段 (col, r->r+1) 与横段 (row, c->c+1)。"""
    vert: dict[tuple[int, int], dict] = {}
    horiz: dict[tuple[int, int], dict] = {}
    for c in range(BOARD_COLS):
        for r in range(BOARD_ROWS - 1):
            my = int((row_cy(r) + row_cy(r + 1)) / 2)
            w = b.run_width_h(my, col_cx(c))
            # 竖铁路 = 单条粗黑带（col0/col4 的 14px）；公路 = 2-3px 细带
            vert[(c, r)] = {"width": w, "rail": w >= RAIL_MIN_WIDTH}
    for r in range(BOARD_ROWS):
        for c in range(BOARD_COLS - 1):
            mx = int((col_cx(c) + col_cx(c + 1)) / 2)
            cy = row_cy(r)
            # 横铁路 = **双细带**（row1/5/6/10 的两条 3-4px 轨道）；公路 = 单细带
            seq = [b.luma(mx, y) for y in range(int(cy) - 22, int(cy) + 23)]
            bands = [x for x in b.dark_bands(seq) if x[2] >= 2]
            horiz[(r, c)] = {"width": len(bands), "rail": len(bands) >= 2}
    return {"vert": vert, "horiz": horiz}


def board_rs_claim() -> dict:
    """board.rs 的声明语义（ROUND_36 已按段修正）。

    规格见 SPEC_RULES §1.2：
      横铁路 = row1/5/6/10 的相邻列对；
      竖铁路 = col0/col4 的 row1↔2 … row4↔5 与 row6↔7 … row9↔10；
               row0↔1、row5↔6、row10↔11 不是铁路边；col2 全高无竖向铁路边。
    """
    def rail_edge_v(r: int, c: int) -> bool:
        return (c == 0 or c == 4) and r in (1, 2, 3, 4, 6, 7, 8, 9)

    def rail_edge_h(r: int, c: int) -> bool:
        return r in (1, 5, 6, 10)

    vert = {(c, r): rail_edge_v(r, c) for c in range(BOARD_COLS) for r in range(BOARD_ROWS - 1)}
    horiz = {(r, c): rail_edge_h(r, c) for r in range(BOARD_ROWS) for c in range(BOARD_COLS - 1)}
    return {"vert": vert, "horiz": horiz}


def main() -> int:
    args = set(sys.argv[1:])
    b = Board(BG_PNG)
    got = probe(b)
    claim = board_rs_claim()

    if "--json" in args:
        out = {
            "image": str(BG_PNG),
            "ink_luma": INK_LUMA,
            "rail_min_width": RAIL_MIN_WIDTH,
            "measured": {
                "vert": {f"{c},{r}": v for (c, r), v in got["vert"].items()},
                "horiz": {f"{r},{c}": v for (r, c), v in got["horiz"].items()},
            },
        }
        print(json.dumps(out, ensure_ascii=False, indent=1))
        return 0

    print(f"底图: {BG_PNG}")
    print(f"墨线阈值 luma<{INK_LUMA}，铁路判定 游程宽度>={RAIL_MIN_WIDTH}px\n")
    print("=== 竖段（列 c，行 r→r+1）：宽度 / 是否铁路 ===")
    for c in range(BOARD_COLS):
        cells = []
        for r in range(BOARD_ROWS - 1):
            v = got["vert"][(c, r)]
            mark = "██" if v["rail"] else "··"
            ok = "=" if v["rail"] == claim["vert"][(c, r)] else "≠"
            cells.append(f"{r}→{r+1}:{v['width']:2d}{mark}{ok}")
        print(f"  col{c}: " + "  ".join(cells))

    print("\n=== 横段（行 r，列 c→c+1）：宽度 / 是否铁路 ===")
    for r in range(BOARD_ROWS):
        cells = []
        for c in range(BOARD_COLS - 1):
            v = got["horiz"][(r, c)]
            mark = "██" if v["rail"] else "··"
            ok = "=" if v["rail"] == claim["horiz"][(r, c)] else "≠"
            cells.append(f"{c}→{c+1}:{v['width']:2d}{mark}{ok}")
        print(f"  row{r}: " + "  ".join(cells))

    diffs = []
    for (c, r), v in got["vert"].items():
        if v["rail"] != claim["vert"][(c, r)]:
            diffs.append(f"竖 col{c} row{r}→{r+1}: 实测{'铁路' if v['rail'] else '公路'}({v['width']}px) vs 声明{'铁路' if claim['vert'][(c, r)] else '公路'}")
    for (r, c), v in got["horiz"].items():
        if v["rail"] != claim["horiz"][(r, c)]:
            diffs.append(f"横 row{r} col{c}→{c+1}: 实测{'铁路' if v['rail'] else '公路'}({v['width']}px) vs 声明{'铁路' if claim['horiz'][(r, c)] else '公路'}")

    print(f"\n=== 与 board.rs 声明差异：{len(diffs)} 处 ===")
    for d in diffs:
        print("  ≠", d)
    if "--check" in args:
        return 1 if diffs else 0
    return 0


if __name__ == "__main__":
    sys.exit(main())
