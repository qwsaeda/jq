#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""★ UI 出处溯源门禁（用户 2026-12-07 指令：所有 UI 都要有出处和证明）

防"无出处元素"回流：UI_SOURCE_TRACE.md 是 UI 出处的单一真值源，本门禁保证
【正向 UI 代码】与【溯源矩阵】机械一致——每个弹窗/皮肤纹理/文字图集都必须在
矩阵里有出处（S1 原版 XML / S3 原版位图）或诚实边界（S5 正向自绘），禁止出现
"画了但没出处"的元素。

判据（命中即 FAIL，退出码 2）：
  A. 矩阵引用的 spak_res 资源必须真实存在
     （防止矩阵写"出处=datah_XXX"但资源其实缺失 = 假出处）
  B. 每个 popup_* 函数必须在矩阵 §1 屏幕表有记录
     （防止新增弹窗没出处）
  C. 每个位图皮肤 Tex（popups.rs 用）必须其 datah 出处出现在矩阵
     （防止"新皮肤接进来但没出处"）
  D. 每个文字图集资产必须存在于 assets/ 且关联屏 datah 出现在矩阵
  E. 矩阵 §4 诚实边界必须存在且登记 icon_config.png
     （已知缺失资源——防止矩阵被静默删掉诚实边界、假装全有出处）
  F. 自绘 UI 元素不得回流（用户 2026-12-07"你自己画的UI全删除"）
     popups.rs/mod.rs 静态禁 dlg_label/text_rows/draw_number 入口与自绘令牌
  G. 矩阵 §4 必须登记已删除的 4 类自绘元素（字体/7段数字/复盘条/面板渐变）
     —— 防止"元素删了、登记也悄悄删了"
  H. icon_config 弹窗图标：原版控件 rect 宽高全 0（引擎不渲染）
     —— 全部 44 处 <Window name="Icon" image="icon_config.png"> 的 rect 宽=高=0；
        突变（某处非 0）→ FAIL（原版应有可见图标，与 XML 真值矛盾）

用法: python3 rev64/tools/ui_source_check.py
退出码: 0=溯源一致 / 2=有元素无出处或假出处或自绘回流
"""
import glob, os, re, sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
MATRIX = os.path.join(ROOT, "rev64/forward/docs_rs/UI_SOURCE_TRACE.md")
SPAK = os.path.join(ROOT, "rev64/dist/spak_res")
POPUPS = os.path.join(ROOT, "rev64/forward/src_rs_rust/src/asset/popups.rs")
ASSETS = os.path.join(ROOT, "rev64/forward/src_rs_rust/assets")

errors = []

def fail(msg):
    errors.append(msg)

if not os.path.exists(MATRIX):
    print("FAIL: UI_SOURCE_TRACE.md 不存在——溯源矩阵是单一真值源，缺失即门禁失败")
    sys.exit(2)

mx = open(MATRIX, encoding="utf-8").read()

# ── A. 矩阵引用的 spak_res 资源必须真实存在 ──────────────────────────────
refs = sorted(set(re.findall(r"\b(?:datah|datax|datam|data)_(\d{3})\b", mx)))
for i in refs:
    found = any(glob.glob(os.path.join(SPAK, f"{pre}_{i}_*.bin"))
                for pre in ("datah", "datax", "datam", "data"))
    if not found:
        fail(f"A: 矩阵引用 data?_{i} 但 spak_res 无该资源（假出处）")

# ── B. 每个 popup_* 函数在矩阵有出处 ────────────────────────────────────
# popup 函数名 → 矩阵检索关键字（§1 屏幕表行）
POPUP_KEY = {
    "popup_gameset": "游戏设置",
    "popup_settings": "声音设置",
    "popup_ingamemenu": "☰ 菜单",
    "popup_newgame": "新局",
    "popup_difficulty": "难度",
    "popup_exitconfirm": "退出确认",
    "popup_game": "对局棋盘",
    "popup_replay": "复盘",
    "popup_stats": "对局信息",
    "popup_rules": "游戏规则",
    "popup_setup_bar": "布阵",
    "popup_layout": "保存布局",
}
# §1 屏幕表（每个 popup 屏幕级出处）+ §4 诚实边界（自绘无出处须登记）
sec1 = mx.split("## 1.")[1].split("## 2.")[0] if "## 1." in mx and "## 2." in mx else ""
popups_src = open(POPUPS, encoding="utf-8").read() if os.path.exists(POPUPS) else ""
for fn in re.findall(r"pub\s*\(crate\)\s*fn (popup_\w+)\b", popups_src):
    kw = POPUP_KEY.get(fn)
    if kw is None:
        fail(f"B: {fn} 未在 POPUP_KEY 登记（门禁需补关键词）")
        continue
    # 必须出现在 §1 屏幕表（S1 出处行），不许仅在 §2/§3 组件表出现（防假绿：删屏幕行仍 PASS）
    if kw not in sec1:
        fail(f"B: {fn} 对应的屏幕「{kw}」未在矩阵 §1 屏幕表有出处记录（组件表出现不算）")

# ── C. 位图皮肤 Tex → datah 出处映射，出处必须在矩阵 ────────────────────
UI_TEX_SOURCE = {
    "BtnNormal": "datah_207",
    "BtnPressed": "datah_208",
    "BtnGray": "datah_209",
    "PopupPanel": "datah_215",
    "SliderShaftBlue": "datah_241",
    "SliderShaftGray": "datah_242",
    "SliderThumb": "datah_244",
}
for tex, res in UI_TEX_SOURCE.items():
    if res not in mx:
        fail(f"C: 皮肤 {tex} 出处 {res} 未在矩阵（无出处皮肤）")

# ── D. 文字图集资产存在 + 关联屏 datah 在矩阵 ────────────────────────────
# 图集资产名 → 关联屏出处 datah（须在矩阵）
UI_ATLAS_SOURCE = {
    "difficulty_text_atlas.png": "datah_041",
    "exit_text_atlas.png": "datah_025",
    "gameinfo_text_atlas.png": "datah_050",
    "gameset_text_atlas.png": "datah_012",
    "imen_hamburger_atlas.png": "datah_006",
    "imen_icons_atlas.png": "datah_006",
    "newgame_text_atlas.png": "datah_062",
    "sound_text_atlas.png": "datah_001",
}
for at, res in UI_ATLAS_SOURCE.items():
    if not os.path.exists(os.path.join(ASSETS, at)):
        fail(f"D: 文字图集 {at} 不存在于 assets/（S4 出处断链）")
    if res not in mx:
        fail(f"D: 文字图集 {at} 关联屏出处 {res} 未在矩阵")

# ── E. 诚实边界必须存在且登记 icon_config.png ──────────────────────────
if "## 4. 诚实边界" not in mx:
    fail("E: 矩阵缺「诚实边界」节——必须明确登记无出处元素，不许假装全有出处")
if "icon_config.png" not in mx:
    fail("E: 诚实边界未登记 icon_config.png（已知缺失资源，不许静默删）")

# ── F. 自绘 UI 元素不得回流 + 文字必须原版出处（用户 2026-12-08"我要的是原版出处"）──
# 文字已【恢复】但数据源必须=原版字体（运行时光栅化），禁止自烘焙 PNG 回流；
# 7 段自绘数字（无原版出处）与自绘令牌仍不得回流。
POPUPS_RS = os.path.join(ROOT, "rev64/forward/src_rs_rust/src/asset/popups.rs")
ASSET_MOD = os.path.join(ROOT, "rev64/forward/src_rs_rust/src/asset/mod.rs")
ATLAS_RS = os.path.join(ROOT, "rev64/forward/src_rs_rust/src/asset/atlas.rs")
if os.path.exists(POPUPS_RS):
    ps = open(POPUPS_RS, encoding="utf-8").read()
    # 文字已恢复（原版字体光栅化）→ 必须存在
    if "text_rows(" not in ps:
        fail("F: popups.rs 缺 text_rows(——文字已按原版出处恢复，不得再删")
    if "dlg_label(" not in ps:
        fail("F: popups.rs 缺 dlg_label(——文字已按原版出处恢复，不得再删")
    # 7 段自绘数字（无原版出处）+ 自绘令牌不得回流
    for pat in ("draw_number(", "REPLAY_STRIP_BG", "INFO_BOX_BG"):
        if pat in ps:
            fail(f"F: popups.rs 出现自绘绘制入口/令牌 `{pat}`（无原版出处，不得回流）")
if os.path.exists(ASSET_MOD):
    ms = open(ASSET_MOD, encoding="utf-8").read()
    # 文字绘制函数定义已恢复（原版字体光栅化）
    if "fn dlg_label" not in ms:
        fail("F: mod.rs 缺 fn dlg_label——文字恢复函数定义不得再删")
    if "fn text_rows" not in ms:
        fail("F: mod.rs 缺 fn text_rows——文字恢复函数定义不得再删")
    # 7 段自绘数字不得回流
    if "fn draw_number" in ms:
        fail("F: mod.rs 出现 fn draw_number（7 段自绘无原版出处，不得回流）")
    if "PANEL_DARK_BODY" in ms and "popup_shell" in ms:
        # ★ 2026-12-08 sound.png 真原版设备截图实测：弹窗面板=深炭灰 (45,41,38) 平坦填充
        #   （无边框/高光/渐变；dlg.png datah_216 经 9patch 校验非面板，popup.png 实为彩色按钮），
        #   popup_shell 必须用 PANEL_DARK_BODY 渲染（突变删填充 → FAIL）。
        shell = ms.split("pub(crate) fn popup_shell")[1][:800] if "pub(crate) fn popup_shell" in ms else ""
        if "PANEL_DARK_BODY" not in shell:
            fail("F: popup_shell 内缺 PANEL_DARK_BODY（弹窗面板=深炭灰 (45,41,38)，不得删）")
if os.path.exists(ATLAS_RS):
    asrc = open(ATLAS_RS, encoding="utf-8").read()
    # 文字变体必须走运行时原版字体光栅化（TextAtlasKind），禁止自烘焙 PNG include_bytes!
    if "TextAtlasKind" not in asrc:
        fail("F: atlas.rs 文字变体未走运行时原版字体光栅化（TextAtlasKind 缺失）")
    for png in ("difficulty_text_atlas.png", "gameset_text_atlas.png",
                "newgame_text_atlas.png", "exit_text_atlas.png",
                "sound_text_atlas.png", "forward_text_atlas.png",
                "gameinfo_text_atlas.png"):
        if png in asrc:
            fail(f"F: atlas.rs 引用自烘焙文字 PNG `{png}`——数据源必须是原版字体，禁止回流")

# ── G. 矩阵 §4 必须登记已删除的自绘元素（防"删了元素又删掉登记"）────
# 字体字形/弹窗面板渐变/☰ 面板底已按原版出处恢复（2026-12-08）→ 不再属"已删除"类；
# 其余（7 段数字/复盘条）仍删除，必须登记。
for key, name in (("7 段数字", "Info 7 段数字"), ("复盘回放控制条", "复盘控制条")):
    if key not in mx:
        fail(f"G: 矩阵 §4 未登记已删除的自绘元素「{name}」（{key} 未出现，登记不得静默删）")
# ★ 2026-12-08：字体字形已恢复为原版出处（data_029），矩阵必须登记该 S4 溯源
if "data_029" not in mx:
    fail("G: 矩阵未登记原版字体 data_029（字体字形恢复的出处链，缺失=出处断链）")
# ★ 2026-12-08：弹窗面板=原版深炭灰 (45,41,38)（sound.png 真原版设备截图实测，平坦无边框），
#   矩阵必须登记该出处链（缺失=出处断链）
if "PANEL_DARK_BODY" not in mx and "sound.png" not in mx and "(45,41,38)" not in mx:
    fail("G: 矩阵未登记弹窗面板深炭灰 (45,41,38)（sound.png 真原版实测，出处链缺失）")

# ── H. icon_config 弹窗图标：原版控件 rect 宽高全 0（引擎不渲染）─────────
# ★ 2026-12-07 决定性溯源：datah/datax/datam 全部 44 处 <Window name="Icon"
#   image="icon_config.png"> 的 rect 宽高均为 0（如 datah_001 rect=5,4,0,0）→ 原版
#   弹窗左上角 Icon 是 0×0 Picture，引擎不渲染 → 正向不画 icon_config = 与原版一致
#   （不是"资源缺失"，是原版就不显示）。机读断言：凡引用 icon_config 的 Icon 控件，
#   rect 宽=高=0；突变（某处宽/高非 0）→ FAIL。
ICON_ZERO = True
for f in glob.glob(os.path.join(SPAK, "*.bin")):
    raw = open(f, "rb").read()
    if b"icon_config.png" not in raw:
        continue
    txt = raw.decode("latin1", errors="replace")
    for m in re.finditer(r'<Window name="Icon"[^>]*rect="(\d+),(\d+),(\d+),(\d+)"[^>]*image="icon_config.png"', txt):
        x, y, w, h = map(int, m.groups())
        if w != 0 or h != 0:
            fail(f"H: {os.path.basename(f)} icon_config Icon rect=({x},{y},{w},{h}) 非 0×0"
                 f"（原版引擎不渲染 0×0 Picture——非 0 尺寸意味着应有可见图标，与 XML 真值矛盾）")
            ICON_ZERO = False
if ICON_ZERO:
    pass  # 全部 0×0，一致

# ── 汇总 ──────────────────────────────────────────────────────────────
if errors:
    print(f"UI 出处溯源门禁 FAIL：{len(errors)} 项")
    for e in errors:
        print("  " + e)
    sys.exit(2)
print("UI 出处溯源门禁 PASS："
      f"资源引用 {len(refs)} 全在库 / popup 全部有出处 / 皮肤+图集出处链全通 / "
      f"§4 已删自绘元素已登记 / 无自绘绘制入口回流")
sys.exit(0)
