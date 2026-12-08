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
def is_deep_charcoal(r, g, b):
    # ★ 2026-12-08 sound.png 真原版设备截图 P2 实测：面板**半透明**——板透出，
    #   面板体随底变化：板后木 (133,115,82)→(45,41,38)；基色 (23,22,27)@alpha204。
    #   本判据对"木透过面板"色 (45,41,38) 判真。dlg.png 经 9patch 校验非面板。
    return abs(r - 45) <= 8 and abs(g - 41) <= 8 and abs(b - 38) <= 8

def is_switch_gray(r, g, b):
    # ★ 2026-12-08 sound.png 真原版实测：开关'开'/'关'均为平坦灰 (130,130,141)。
    return abs(r - 130) <= 12 and abs(g - 130) <= 12 and abs(b - 141) <= 12

def is_dialog_light(r, g, b):
    # ★ 2026-12-08 军棋.apk 资源证据：声音设置/游戏设置 = StyleSet `Dialog` → dlg.cfg
    #   (datah_215 = dlg.png 24×67 浅灰渐变 237→184)。取渐变中位 (210,210,210) 平坦填充。
    #   判据：面板体落在浅灰区间（非深炭灰/非米色/非纯白）。
    return 195 <= r <= 225 and 195 <= g <= 225 and 195 <= b <= 225

def panel_light_count(im, x0, y0, x1, y1):
    """浅色 dlg.cfg 面板像素计数（dlg.png 浅灰中位 210）。≥3000 判 PASS。
    防：深色半透明 (45,41,38) → 0；防米色/纯白/纯黑回流。"""
    n = 0
    for y in range(y0, y1, 2):
        for x in range(x0, x1, 2):
            if is_dialog_light(*im.getpixel((x, y))):
                n += 1
    return n

def panel_wood_count(im, x0, y0, x1, y1):
    """面板区域内"木透过面板"=深炭灰 (45,41,38) 像素计数（半透明面板，板上木色透出）。
    ≥3000 判 PASS（防：不透明纯黑/米色/白 → 0；防半透明但基色错 → 也接近 0）。"""
    n = 0
    for y in range(y0, y1, 2):
        for x in range(x0, x1, 2):
            if is_deep_charcoal(*im.getpixel((x, y))):
                n += 1
    return n

CHECKS = [
    # 难度按钮：原版九宫格蓝渐变（布局/翻棋列统一用 btn.png 蓝，无自创紫）
    ("difficulty", (390, 658), is_blue,  "难度布局按钮=原版蓝渐变皮肤"),
    ("difficulty", (570, 658), is_blue,  "难度翻棋按钮=原版蓝渐变皮肤"),
    # ★ 2026-12-08 sound.png 真原版实测：弹窗面板=深炭灰半透明（板上木色透出 (45,41,38)）。
    #   区域扫描计数（防单点落在棋子/暗轨上误判；防 dlg.png 浅灰/米色/纯黑/纯白回流）。
    ("difficulty", (250, 700), lambda r, g, b: panel_wood_count(_IMG["difficulty"], 130, 440, 750, 1110) >= 3000,
     "难度面板=原版深炭灰半透明(popup.cfg,木透(45,41,38))"),
    # ★ 2026-12-08 军棋.apk 资源证据：声音设置 datah_001 / 游戏设置 datah_012 均 style="Dialog"
    #   → dlg.cfg（dlg.png 浅灰渐变），且 Title `color="black"` 要求浅色面板（黑字须可见）。
    #   旧断言"深炭灰半透明"系已作废的自渲染 sound.png 误判，已纠正。
    ("gameset",    (250, 700), lambda r, g, b: panel_light_count(_IMG["gameset"], 130, 440, 750, 1110) >= 3000,
     "游戏设置面板=dlg.cfg浅色(dlg.png中位210,Title黑字可见)"),
    ("settings",   (250, 700), lambda r, g, b: panel_light_count(_IMG["settings"], 130, 440, 750, 1110) >= 3000,
     "声音设置面板=dlg.cfg浅色(dlg.png中位210,Title黑字可见)"),
    # ★ 2026-12-08 sound.png 真原版实测：开关'开'/'关'均为平坦灰 (130,130,141)，仅状态字区分。
    #   旧"开=纯绿 (80,190,140)"系 gameset_orig_vs_fw 左半（自渲染冒充）误判，已纠正。
    ("gameset",    (650, 620), is_switch_gray, "游戏设置开关=原版平坦灰(130,130,141)"),
    ("gameset",    (255, 1028), is_blue, "游戏设置确定=原版蓝渐变皮肤"),
    # ★ 2026-12-08 原版截图实测：取消=灰（BtnGray）；"datah_012 双蓝实证"系误判（XML 无颜色）。
    ("gameset",    (581, 1028), is_gray, "游戏设置取消=原版灰(BtnGray)"),
]

_IMG = {}


def check_menu_icons():
    """对局态 ☰/↩ 图标像素位置与原版截图真值对齐（Δ≤25px @900基准）"""
    r = subprocess.run(
        ["python3", "/disk/workspaces/jq/rev64/tools/ui_icon_pos_check.py",
         "--render", f"{OUT}/game.png"],
        capture_output=True, text=True)
    print(r.stdout.strip())
    return r.returncode


def main():
    global _IMG
    _IMG = {screen: Image.open(f"{OUT}/{screen}.png").convert("RGB")
            for screen, _, _, _ in CHECKS}
    failed = check_menu_icons()
    for screen, (x, y), pred, label in CHECKS:
        im = _IMG[screen]
        got = im.load()[x, y]
        ok = pred(*got)
        print(f"{'PASS' if ok else 'FAIL'} {label}: got={got}")
        if not ok:
            failed += 1
    print(f"判定: {'FAIL' if failed else 'PASS'}（{len(CHECKS)-failed}/{len(CHECKS)} 皮肤/配色对齐原版）")
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
