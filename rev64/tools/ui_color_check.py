#!/usr/bin/env python3
"""ui_color_check.py — 正向 UI 配色/皮肤判据（真值来自原版资源，非自创色）

★ 2026-11-23 重写：旧的固定 RGB 判据（蓝58,103,189 / 紫128,80,190）是拿
  项目自己合成的 difficulty_orig_vs_fw.png 左半当"原版真值"（审计 UI Provenance 实锤），
  循环自证。按钮现已换成【原版 datah_207/208/209 九宫格皮肤 + btn_color2 绿块】，
  故改为色调类别判据（渐变蓝/灰/绿），验证真皮肤生效而非固定色。

判据两类：
  ① check_menu_icons: ☰/↩ 图标落在触摸命中区中心（ui_icon_pos_check，自洽性，不依赖截图）
  ② CHECKS: 色调类别（blue/gray/green/beige），不用固定 RGB
"""
import os
import subprocess
from PIL import Image

OUT = "/tmp/opencode/ui_offline"

# (屏, 采样点, 判定函数, 标签)
def is_blue(r, g, b):    return b > 150 and b > r + 60 and b > g + 30
def is_gray(r, g, b):    return abs(r - g) < 30 and abs(g - b) < 30 and 100 < r < 200
def is_green(r, g, b):   return g > 130 and g > r + 40 and g > b + 20
def is_beige(r, g, b):   return r > 180 and 150 < g < 210 and 100 < b < 170
def is_dark_panel(r, g, b): return abs(r - 45) < 15 and abs(g - 45) < 15 and abs(b - 45) < 15

CHECKS = [
    # 难度按钮：原版九宫格蓝渐变（布局/翻棋列统一用 btn.png 蓝，无自创紫）
    ("difficulty", (390, 658), is_blue,  "难度布局按钮=原版蓝渐变皮肤"),
    ("difficulty", (570, 658), is_blue,  "难度翻棋按钮=原版蓝渐变皮肤"),
    # ★ 2026-12-08 原版截图实测：弹窗面板=深灰 (45,45,45)（gameset_orig_vs_fw/difficulty_orig_vs_fw 左半），
    #   非米色。改判 is_dark_panel（防米色回流，加回米色→FAIL）。
    ("difficulty", (250, 700), is_dark_panel, "难度面板=原版深灰(45,45,45)"),
    ("gameset",    (250, 700), is_dark_panel, "游戏设置面板=原版深灰(45,45,45)"),
    # ★ 2026-12-08 原版 gameset 弹窗 P2 实测：开关「开」=纯绿 (80,190,140)，非蓝渐变。
    ("gameset",    (650, 620), is_green, "游戏设置开关=原版纯绿(80,190,140)"),
    ("gameset",    (255, 1028), is_blue, "游戏设置确定=原版蓝渐变皮肤"),
    # ★ 2026-12-08 原版截图实测：取消=灰 (160,160,160)（gameset_orig_vs_fw 左半）；
    #   此前"datah_012 双蓝实证"系误判（XML 不含颜色，颜色来自皮肤 btn.cfg）。
    ("gameset",    (581, 1028), is_gray, "游戏设置取消=原版灰(BtnGray)"),
]


def check_menu_icons():
    """对局态 ☰/↩ 图标像素位置与原版截图真值对齐（Δ≤25px @900基准）"""
    r = subprocess.run(
        ["python3", "/disk/workspaces/jq/rev64/tools/ui_icon_pos_check.py",
         "--render", f"{OUT}/game.png"],
        capture_output=True, text=True)
    print(r.stdout.strip())
    return r.returncode


def main():
    failed = check_menu_icons()
    for screen, (x, y), pred, label in CHECKS:
        im = Image.open(f"{OUT}/{screen}.png").convert("RGB")
        got = im.load()[x, y]
        ok = pred(*got)
        print(f"{'PASS' if ok else 'FAIL'} {label}: got={got}")
        if not ok:
            failed += 1
    print(f"判定: {'FAIL' if failed else 'PASS'}（{len(CHECKS)-failed}/{len(CHECKS)} 皮肤/配色对齐原版）")
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
