#!/usr/bin/env python3
"""ui_color_check.py — 弹窗配色与原版真值逐色校验（防自创色值假对齐）

原版色值来源：uicmp/{difficulty,gameset}_orig_vs_fw.png 左半（原版 datah 渲染）像素统计真值。
校验 render_ui 离线渲染的弹窗按钮/面板像素 == 原版色值（容差 ≤6/通道）。
用法：python3 rev64/tools/ui_color_check.py
"""
import sys
from PIL import Image

OUT = "/tmp/opencode/ui_offline"
# (屏, 采样点, 期望RGB原版真值, 说明)
CHECKS = [
    ("difficulty", (390, 658), (58, 103, 189), "难度布局按钮=原版蓝"),
    ("difficulty", (570, 658), (128, 80, 190), "难度翻棋按钮=原版紫"),
    ("difficulty", (250, 700), (207, 180, 132), "难度面板=原版米色渐变(中段)"),
    ("gameset", (650, 620), (80, 190, 140),     "游戏设置开关=原版绿"),
    ("gameset", (255, 1028), (58, 103, 189),    "游戏设置确定=原版蓝"),
    ("gameset", (581, 1028), (160, 160, 160),   "游戏设置取消=原版灰"),
    ("gameset", (250, 700), (207, 180, 132),    "游戏设置面板=原版米色渐变(中段)"),
]
TOL = 6


def check_menu_icons():
    """★ 正向判据：对局态 ☰/↩ 图标【像素位置】与原版截图真值对齐（Δ≤25px @900基准）。
    取代旧的"色阶≥6"判据——后者只证用了真图标、不证画对位置，
    图标压到棋子上（y 偏 250px）照样 PASS（CODE_STYLE §15 第四型假绿，用户实锤）。
    位置判据在 900×1600 与 1236×2664 上都能抓错位。"""
    import subprocess
    r = subprocess.run(
        ["python3", "/disk/workspaces/jq/rev64/tools/ui_icon_pos_check.py",
         "--render", f"{OUT}/game.png"],
        capture_output=True, text=True)
    print(r.stdout.strip())
    return r.returncode


def main():
    failed = check_menu_icons()
    for screen, (x, y), want, label in CHECKS:
        im = Image.open(f"{OUT}/{screen}.png").convert("RGB")
        got = im.load()[x, y]
        ok = all(abs(g - w) <= TOL for g, w in zip(got, want))
        print(f"{'PASS' if ok else 'FAIL'} {label}: got={got} want={want}")
        if not ok:
            failed += 1
    print(f"判定: {'FAIL' if failed else 'PASS'}（{len(CHECKS)-failed}/{len(CHECKS)} 配色对齐原版）")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
