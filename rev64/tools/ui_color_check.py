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

def is_light_gray(r, g, b):
    # ★ 2026-12-08 资源证据定案（用户"自己分析 APK"）：StyleSet Dialog → dlg.cfg → dlg.png
    #   （datah_216）24×67 浅灰渐变体 237→184（顶部→底部），R≈G≈B。旧"深炭灰"系已作废
    #   sound.png 误判 + "白字可读性"推断，撤销。判真=浅灰 170..245 且 R≈G≈B。
    return abs(r - g) <= 6 and abs(g - b) <= 6 and 170 < r < 245

def is_switch_blue(r, g, b):
    # ★ 2026-12-08 用户"取消按钮是灰的 说明你不对"追查中重新读 datah XML，纠正**类型误判**：
    #   datah_001 Sound/BtnSound、datah_012 Draw/Command/BingLei/BingQi **全部 style="Button"**
    #   （非开关 Toggle），StyleSet Button 默认 image="btn.cfg" 蓝渐变。旧"平坦灰 (130,130,141)"
    #   判据唯一依据是已作废的自渲染 sound.png，已纠正为蓝按钮。
    return is_blue(r, g, b)

def is_thumb_white(r, g, b):
    # ★ slider_thumb.png（datah_244）= 不透明白圆 (202,202,202)：灰且亮
    #   （排除面板深炭灰 / 按钮蓝 / 轨道蓝）
    return abs(r - g) <= 8 and abs(g - b) <= 8 and 175 < r < 230

def panel_wood_count(im, x0, y0, x1, y1):
    """面板区域内"木透过面板"=深炭灰 (45,41,38) 像素计数（半透明面板，板上木色透出）。
    ≥3000 判 PASS（防：不透明纯黑/米色/白 → 0；防半透明但基色错 → 也接近 0）。"""
    n = 0
    for y in range(y0, y1, 2):
        for x in range(x0, x1, 2):
            if is_deep_charcoal(*im.getpixel((x, y))):
                n += 1
    return n

def panel_light_count(im, x0, y0, x1, y1):
    """Dialog（dlg.cfg）浅灰面板区域内浅灰渐变像素计数。≥6000 判 PASS
    （防：深炭灰/米色/纯黑 → 0；防渐变端点色错 → 也接近 0）。"""
    n = 0
    for y in range(y0, y1, 2):
        for x in range(x0, x1, 2):
            if is_light_gray(*im.getpixel((x, y))):
                n += 1
    return n

def text_black_count(im, x0, y0, x1, y1):
    """区域内近黑像素计数（标题 color="black" → tint 黑；白标签的黑描边）。
    面板最暗浅灰 184 > 80 → 面板不计入；蓝按钮不计入（r 不低）。"""
    n = 0
    for y in range(y0, y1, 2):
        for x in range(x0, x1, 2):
            r, g, b = im.getpixel((x, y))
            if r < 80 and g < 80 and b < 80:
                n += 1
    return n

def bright_white_count(im, x0, y0, x1, y1):
    """全采样（步长 1）纯白像素计数：字形抗锯齿边缘阈值敏感，状态字可见性判据须全采样。"""
    n = 0
    for y in range(y0, y1):
        for x in range(x0, x1):
            r, g, b = im.getpixel((x, y))
            if r >= 250 and g >= 250 and b >= 250:
                n += 1
    return n

def text_white_count(im, x0, y0, x1, y1):
    """区域内纯白像素计数（标签 color="white" → tint 白）。
    ★ 阈值 r>=250：纯白字形 254，面板最亮浅灰 237 —— 必须区分，否则面板顶会被误计为白字。"""
    n = 0
    for y in range(y0, y1, 2):
        for x in range(x0, x1, 2):
            r, g, b = im.getpixel((x, y))
            if r >= 250 and g >= 250 and b >= 250:
                n += 1
    return n

def panel_dark_count(im, x0, y0, x1, y1):
    """☰菜单 dim 深色半透明面板（t.dim 0.784 压暗，透出棋盘）近黑像素计数。
    ≥3000 判 PASS（防：浅灰/米色面板/无 dim → 0）。"""
    n = 0
    for y in range(y0, y1, 2):
        for x in range(x0, x1, 2):
            r, g, b = im.getpixel((x, y))
            if r < 60 and g < 60 and b < 60:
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
    # ★ 2026-12-08 资源证据定案（用户"自己分析 APK"）：datah_001/012 style="Dialog" 无 image 覆盖
    #   → StyleSet Dialog image="dlg.cfg" → dlg.png（datah_216）**浅灰渐变体 237→184**。
    #   旧"深炭灰(白字多数决)"唯一依据=已作废 sound.png + "白字可读性"推断，撤销。
    ("gameset",    (250, 700), lambda r, g, b: panel_light_count(_IMG["gameset"], 130, 440, 750, 1110) >= 6000,
     "游戏设置面板=原版浅灰渐变(dlg.cfg→dlg.png,237→184)"),
    ("settings",   (250, 700), lambda r, g, b: panel_light_count(_IMG["settings"], 130, 440, 750, 1110) >= 6000,
     "声音设置面板=原版浅灰渐变(dlg.cfg→dlg.png,237→184)"),
    # ★ 2026-12-08 重新读 datah XML 纠正**类型误判**：datah_001 Sound/BtnSound、datah_012
    #   Draw/Command/BingLei/BingQi **全部 style="Button"**（非开关 Toggle），StyleSet Button
    #   默认 image="btn.cfg" 蓝渐变。旧"平坦灰(130,130,141)"判据唯一依据是已作废的自渲染 sound.png。
    ("gameset",    (450, 640),  is_switch_blue, "游戏设置开关=原版蓝按钮(datah_012 style=Button)"),
    # ★ 2026-12-10 用户"UI渲染都有问题"：开关上的「开/关」状态字必须可见。
    #   旧 TOGGLE_TEXT_H=14（唯一依据=已作废 sound.png）→ 纯白像素 32 = 几乎不可见；
    #   与同控件类的确定/取消同字号 24 → 61。阈值 45（全采样 th250）：14px 时 FAIL。
    ("gameset",    (450, 640),  lambda r, g, b: bright_white_count(_IMG["gameset"], 431, 603, 693, 678) >= 45,
     "游戏设置开关状态字=可见白字(24px,同确定/取消字号)"),
    ("settings",   (500, 686),  is_switch_blue, "声音设置开关=原版蓝按钮(datah_001 style=Button)"),
    # ★ 滑轨真纹理：datah_241 蓝胶囊轨道（slider.cfg=datah_240）+ datah_244 不透明白圆滑块（slider_thumb.cfg=datah_243）
    ("settings",   (340, 875),  is_blue,        "音量滑轨=slider.cfg蓝胶囊(datah_241)"),
    ("settings",   (660, 873),  is_thumb_white, "音量滑块=slider_thumb白圆(datah_244)"),
    ("gameset",    (255, 1028), is_blue, "游戏设置确定=原版蓝渐变皮肤(btn.cfg)"),
    # ★ 2026-12-08 用户"取消按钮是灰的 说明你不对"实锤：datah_012 Ok/Cancel 均 style="Button" 无自定义
    #   image → StyleSet Button 默认 image="btn.cfg" **蓝色**，确定/取消同为蓝渐变（旧 BtnGray 已纠正）。
    ("gameset",    (581, 1028), is_blue, "游戏设置取消=原版蓝渐变(与确定同色,XML未覆盖image)"),
    ("settings",   (362, 974),  is_blue, "声音设置确定=原版蓝渐变皮肤(btn.cfg)"),
    ("settings",   (629, 974),  is_blue, "声音设置取消=原版蓝渐变(与确定同色,XML未覆盖image)"),
    # ★ 2026-12-09 补门禁缺口：原 13 项只覆盖面板/按钮/滑轨，**文字色无回归判据** ——
    #   ROUND_62 stats 数值白字描边遗漏正因该缺口（面板改浅灰后白字不可读却无门禁报警）。
    #   资源证据：Title color="black" → 染黑；标签 color="white" + 黑描边（TransLabel 惯例）。
    ("settings", (477, 594), lambda r, g, b: text_black_count(_IMG["settings"], 380, 570, 580, 620) >= 100,
     "声音设置标题=黑字(Title color=black,浅灰面板上可见)"),
    ("settings", (296, 688), lambda r, g, b: (text_white_count(_IMG["settings"], 250, 660, 420, 720) >= 40
                                              and text_black_count(_IMG["settings"], 250, 660, 420, 720) >= 30),
     "声音设置标签=白字+黑描边(color=white,浅灰上可读)"),
    ("gameset",  (450, 541), lambda r, g, b: text_black_count(_IMG["gameset"], 380, 510, 580, 580) >= 100,
     "游戏设置标题=黑字(Title color=black)"),
    ("gameset",  (294, 641), lambda r, g, b: (text_white_count(_IMG["gameset"], 250, 610, 420, 680) >= 40
                                              and text_black_count(_IMG["gameset"], 250, 610, 420, 680) >= 30),
     "游戏设置标签=白字+黑描边"),
    ("stats",    (375, 700), lambda r, g, b: (text_white_count(_IMG["stats"], 300, 675, 450, 725) >= 40
                                              and text_black_count(_IMG["stats"], 300, 675, 450, 725) >= 30),
     "对局信息数据标签=白字+黑描边"),
    ("stats",    (450, 591), lambda r, g, b: text_black_count(_IMG["stats"], 300, 560, 600, 620) >= 100,
     "对局信息标题=黑字(Title color=black)"),
    # ★ 2026-12-09 补面板色门禁缺口：原仅 settings/gameset/difficulty 有面板判据，
    #   newgame/exitconfirm/stats（Dialog→dlg.cfg 浅灰）+ ☰菜单（dim 深色）此前只靠临时像素扫描。
    ("newgame",     (300, 900), lambda r, g, b: panel_light_count(_IMG["newgame"], 200, 620, 700, 980) >= 6000,
     "新局面板=原版浅灰渐变(dlg.cfg)"),
    ("exitconfirm", (200, 800), lambda r, g, b: panel_light_count(_IMG["exitconfirm"], 200, 680, 700, 920) >= 6000,
     "退出确认面板=原版浅灰渐变(dlg.cfg)"),
    ("stats",       (300, 700), lambda r, g, b: panel_light_count(_IMG["stats"], 220, 580, 680, 1010) >= 6000,
     "对局信息面板=原版浅灰渐变(dlg.cfg)"),
    ("ingame",      (450, 800), lambda r, g, b: panel_dark_count(_IMG["ingame"], 300, 500, 600, 1100) >= 3000,
     "☰菜单面板=深色半透明(t.dim 0.784,orig_ingame_menu α0.786)"),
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
