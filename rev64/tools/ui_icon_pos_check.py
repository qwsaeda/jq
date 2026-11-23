#!/usr/bin/env python3
"""ui_icon_pos_check.py — 对局态 ☰/↩ 图标像素级位置判据（真机/模拟器通用）

★ 为什么需要（CODE_STYLE §15 第四型假绿教训）：
  旧判据"非黑比>85% + 色彩数≥8"只证"有画面"，图标压到棋子上照样 PASS。
  此判据从图像里检测青色图标中心，归一化到 900×1600 基准后与原版真值比，
  Δ 超阈值即 FAIL——能抓住"y 误用宽度缩放系数"这类在 9:16 模拟器上不可见、
  在非 9:16 真机（1236×2664）上暴露的 bug。

用法:
  python3 ui_icon_pos_check.py --render /tmp/real_900.png
  python3 ui_icon_pos_check.py --render /tmp/real_900.png --orig <path> --tol 25
"""
import argparse
import sys
from PIL import Image

ORIG = "/disk/workspaces/jq/rev64/forward/docs_rs/uicmp/orig_game_real.png"
# 原版真值（900×1600 基准，像素检测实测）：☰(272,874) ↩(625,873)
TRUTH = [(272.0, 874.0), (625.0, 873.0)]


def detect_icons(path):
    """检测对局态两个青色图标中心（☰/↩），归一化到 900×1600 基准。"""
    im = Image.open(path).convert("RGB")
    w, h = im.size
    px = im.load()
    sx, sy = 900.0 / w, 1600.0 / h
    # 青色图标：亮蓝绿、高饱和、非木色背景。限定棋盘中部 y 0.45~0.62（900系上半盘底）
    pts = []
    for y in range(int(h * 0.50), int(h * 0.68), 2):
        for x in range(0, w, 2):
            r, g, b = px[x, y]
            if 90 < r < 190 and g > 180 and b > 210 and b - r > 50 and g - r > 30:
                pts.append((x * sx, y * sy))
    if not pts:
        return []
    # 按 x 聚成两簇（左☰ 右↩）
    left = [p for p in pts if p[0] < 450]
    right = [p for p in pts if 450 <= p[0] < 750]
    out = []
    for grp in (left, right):
        if len(grp) < 8:
            continue
        xs = [p[0] for p in grp]
        ys = [p[1] for p in grp]
        out.append(((min(xs) + max(xs)) / 2, (min(ys) + max(ys)) / 2))
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--render", required=True)
    ap.add_argument("--orig", default=ORIG)
    ap.add_argument("--tol", type=float, default=25.0)
    a = ap.parse_args()

    got = detect_icons(a.render)
    if len(got) < 2:
        print(f"FAIL 只检测到 {len(got)} 个图标（期望 2）: {got}")
        return 1
    print(f"渲染图标中心(900基准): {[(round(x), round(y)) for x, y in got]}")
    print(f"原版真值            : {[(round(x), round(y)) for x, y in TRUTH]}")
    worst = 0.0
    ok = True
    for (gx, gy), (tx, ty) in zip(got, TRUTH):
        d = ((gx - tx) ** 2 + (gy - ty) ** 2) ** 0.5
        worst = max(worst, d)
        flag = "✓" if d <= a.tol else "✗"
        print(f"  {flag} 实测({gx:.0f},{gy:.0f}) vs 真值({tx:.0f},{ty:.0f}) Δ={d:.1f}px (tol={a.tol})")
        if d > a.tol:
            ok = False
    if ok:
        print(f"PASS 图标位置对齐（最大偏差 {worst:.1f}px）")
        return 0
    print(f"FAIL 图标位置偏差过大（最大 {worst:.1f}px > {a.tol}px）")
    return 1


if __name__ == "__main__":
    sys.exit(main())
