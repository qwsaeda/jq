#!/usr/bin/env python3
"""ui_icon_pos_check.py — 对局态 ☰/↩ 图标【自洽性】判据（完全正向自主设计）

★ 2026-11-23 重写：旧版真值来自来源存疑的 orig_game_real.png 像素实测。
  自主设计下，判据不再依赖任何截图，改为验证【图标画在其触摸命中区中心】——
  即渲染几何与触摸几何自洽（CODE_STYLE 单一真值源 / AUDIT_CHECKLIST §7 屏态×触摸×绘制交叉）。

真值来源 = jni.rs 的图标命中中心 720 基准 (217.6,699.2)/(500,698.4)，×1.25 → 900 基准
(272,874)/(625,873)。这同时是 asset.rs 的绘制中心——判断据验证两者一致（自洽），不是跟截图比。

用法:
  python3 ui_icon_pos_check.py --render /tmp/real_900.png
"""
import argparse
import sys
from PIL import Image

# ★ 自洽真值：720 基准命中中心 ×1.25 = 900 基准（与 jni.rs in_icon / asset.rs base_rect 同源）
TRUTH_720 = [(217.6, 699.2), (500.0, 698.4)]
TRUTH = [(x * 1.25, y * 1.25) for x, y in TRUTH_720]  # [(272,874),(625,873)]


def detect_icons(path):
    """检测对局态两个青色图标中心，归一化到 900×1600 基准。"""
    im = Image.open(path).convert("RGB")
    w, h = im.size
    px = im.load()
    sx, sy = 900.0 / w, 1600.0 / h
    pts = []
    for y in range(int(h * 0.50), int(h * 0.68), 2):
        for x in range(0, w, 2):
            r, g, b = px[x, y]
            if 90 < r < 190 and g > 180 and b > 210 and b - r > 50 and g - r > 30:
                pts.append((x * sx, y * sy))
    if not pts:
        return []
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
    ap.add_argument("--tol", type=float, default=25.0)
    a = ap.parse_args()

    got = detect_icons(a.render)
    if len(got) < 2:
        print(f"FAIL 只检测到 {len(got)} 个图标（期望 2）: {got}")
        return 1
    print(f"渲染图标中心(900基准): {[(round(x), round(y)) for x, y in got]}")
    print(f"自洽真值(命中区中心)  : {[(round(x), round(y)) for x, y in TRUTH]}")
    worst = 0.0
    ok = True
    for (gx, gy), (tx, ty) in zip(got, TRUTH):
        d = ((gx - tx) ** 2 + (gy - ty) ** 2) ** 0.5
        worst = max(worst, d)
        flag = "✓" if d <= a.tol else "✗"
        print(f"  {flag} 实测({gx:.0f},{gy:.0f}) vs 命中中心({tx:.0f},{ty:.0f}) Δ={d:.1f}px (tol={a.tol})")
        if d > a.tol:
            ok = False
    if ok:
        print(f"PASS 图标落在命中区中心（渲染/触摸自洽，最大偏差 {worst:.1f}px）")
        return 0
    print(f"FAIL 图标偏离命中区中心（最大 {worst:.1f}px > {a.tol}px）— 渲染/触摸几何不一致")
    return 1


if __name__ == "__main__":
    sys.exit(main())
