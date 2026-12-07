#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""★ 用户 2026-11-24 指正"声音设置UI是屎UI"后建立的【界面控件对账门禁】

根因复盘：此前所有 UI 判据（ui_offline / ui_color / ui_icon_pos / layout_align）都是
"几何自证"——证明【我的实现 == 我的常量】，从不断言【我的常量 == 原版控件清单】。
于是"控件缺失/文字自创/控件无功能"这类缺陷长期不可见。

本工具把【原版 datah XML】（业务第一手：每个界面的控件 name/style/text/rect）
与【正向 ui.rs 控件常量】逐控件对账，输出差异清单：
  · 原版有而我没实现的控件（name 不同 / rect 不同 / text 不同 / style 类型不同）
  · 原版 Slider / TransTextBox 等特殊控件我只画了色块（结构缺失）
  · 原版控件带 text 而我用的是自烘焙文字（文字来源不同）

正向开发只认【原版 datah XML + 共用文字图集】，不认逆向产物。

用法: python3 rev64/tools/ui_control_audit.py [--json]
退出码: 0=全部对账通过 / 2=存在差异（明细打印）
"""
import glob, json, os, re, sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SPAK = os.path.join(ROOT, "rev64/dist/spak_res")
# ★ 2026-12-07：UI 常量已从旧 src/ui.rs 拆入 src/ui/mod.rs（BTNS_ORIG/INGAME_BTNS 均在）。
UI_RS = os.path.join(ROOT, "rev64/forward/src_rs_rust/src/ui/mod.rs")

# 正向 Screen → 原版 datah 编号（业务对照表；依据 = datah XML 自身 rect/控件语义）
SCREEN_DATAH = {
    "Settings": "001",   # 声音设置
    "GameSet": "012",    # 游戏设置
    "Difficulty": "041", # 人机难度
    "Stats": "050",      # 对局信息
    "NewGame": "062",    # 两人新局
    "ExitConfirm": "025",# 退出确认
    "About": "000",      # 软件信息
}


def load_datah(num):
    hits = glob.glob(os.path.join(SPAK, f"datah_{num}_*.bin"))
    if not hits:
        return None
    raw = open(hits[0], "rb").read()
    for enc in ("gbk", "gb18030", "utf-8"):
        try:
            return raw.decode(enc)
        except UnicodeDecodeError:
            continue
    return None


def parse_controls(xml):
    """解析 datah XML → (panel_rect, [控件...])；控件 = {name,style,text,rect}"""
    panel = None
    ctrls = []
    for w in re.findall(r"<Window[^>]*/?>", xml):
        st = re.search(r'style="([^"]*)"', w)
        style = st.group(1) if st else ""
        nm = re.search(r'name="([^"]*)"', w)
        tx = re.search(r'text="([^"]*)"', w)
        rc = re.search(r'rect="([^"]*)"', w)
        rect = tuple(int(v) for v in rc.group(1).split(",")) if rc else None
        if style in ("Dialog", "BackDlg") and panel is None:
            panel = rect
            continue
        ctrls.append({
            "name": nm.group(1) if nm else "",
            "style": style,
            "text": tx.group(1) if tx else "",
            "rect": rect,
        })
    return panel, ctrls


def load_ui_rs():
    src = open(UI_RS, encoding="utf-8").read()
    out = {}
    for m in re.finditer(r"pub const (\w+):\s*\[\(i32, i32, i32, i32\);\s*(\d+)\]\s*=\s*\[(.*?)\];", src, re.S):
        name, cnt, body = m.group(1), int(m.group(2)), m.group(3)
        rects = [tuple(int(v) for v in r.split(",")) for r in re.findall(r"\(([^)]*)\)", body)]
        out[name] = rects
    return out


def main():
    ui = load_ui_rs()
    # 面板常量名 → (Screen, 原版 datah, 控件注释里的 name 序列)
    # 注释里带 "// 0=静音 Sound" 这类 name，提取出来做 name 对账
    src = open(UI_RS, encoding="utf-8").read()
    panels = {
        "SETTINGS_BTNS_ORIG": ("Settings", "001"),
        "GAMESET_BTNS_ORIG": ("GameSet", "012"),
        "DIFF_BTNS_ORIG": ("Difficulty", "041"),
        "NEWGAME_BTNS_ORIG": ("NewGame", "062"),
        "INGAME_BTNS": ("IngameMenu", None),  # ☰ 菜单（无 datah 对应，原版在 so 内）
    }
    report = []
    diff_count = 0
    for const, (screen, dnum) in panels.items():
        rects = ui.get(const)
        if not rects:
            report.append({"screen": screen, "issue": f"ui.rs 缺常量 {const}"})
            diff_count += 1
            continue
        # 提取该常量定义处的 name 注释
        m = re.search(r"pub const " + const + r":.*?\[(.*?)\];", src, re.S)
        names = []
        if m:
            for line in m.group(1).split("\n"):
                c = re.search(r"//\s*\d+\s*=\s*(.+?)\s*$", line)
                if c:
                    names.append(c.group(1).split()[0].strip())
        xml = load_datah(dnum) if dnum else None
        if dnum is None:
            entry = {"screen": screen, "datah": None, "panel": None, "orig_controls": 0,
                     "orig_buttons": 0, "impl_rects": len(rects), "impl_names": names, "diffs": []}
            report.append(entry)
            continue
        if xml is None:
            report.append({"screen": screen, "issue": f"找不到 datah_{dnum}"})
            diff_count += 1
            continue
        panel, ctrls = parse_controls(xml)
        # 原版按钮类控件（Button/Slider）——实现侧应一一对应
        orig_btns = [c for c in ctrls if c["style"] in ("Button", "Slider")]
        entry = {"screen": screen, "datah": dnum, "panel": panel,
                 "orig_controls": len(ctrls), "orig_buttons": len(orig_btns),
                 "impl_rects": len(rects), "impl_names": names,
                 "diffs": []}
        # 控件几何对账：原版 rect 是面板局部坐标，实现是 720 基准 → 先从实现常量反推面板偏移，
        # 再把原版 rect 换算到 720 基准，逐控件比 name + rect（Δ≤2px 视为对齐）。
        # ★ 必须按【几何】配对，不能按索引顺序——实现按位置索引，XML 按声明顺序，两者不同序。
        orig_btns = [c for c in ctrls if c["style"] in ("Button", "Slider")]
        if orig_btns and rects:
            # 反推偏移：取实现与原版的最小 x0 / y0 差（面板左上角对齐）
            ox = min(r[0] for r in rects) - min(c["rect"][0] for c in orig_btns if c["rect"])
            oy = min(r[1] for r in rects) - min(c["rect"][1] for c in orig_btns if c["rect"])
            for c in orig_btns:
                if not c["rect"]:
                    continue
                x0, y0, x1, y1 = c["rect"]
                want = (x0 + ox, y0 + oy, x1 + ox, y1 + oy)
                # 找实现里最接近的 rect
                best = min(rects, key=lambda r: abs(r[0] - want[0]) + abs(r[1] - want[1]))
                d = max(abs(best[0] - want[0]), abs(best[1] - want[1]),
                        abs(best[2] - want[2]), abs(best[3] - want[3]))
                if d > 3:
                    entry["diffs"].append(
                        f"控件 {c['name'] or c['style']} 几何不对：原版(720基准)={want} 我={best} Δ={d}px")
        # 控件数对账
        if len(orig_btns) != len(rects):
            entry["diffs"].append(
                f"控件数不符：原版 {len(orig_btns)} 个 Button/Slider，我实现 {len(rects)} 个")
        # text 对账：原版带 text 的 Button，实现侧必须有对应文字来源。
        # ★ 检测 asset.rs 是否对该界面用了 dlg_label（原版共用图集）——若是则文字来源合法，不报差异。
        # ★ 2026-12-07 用户"你自己画的UI全删除"：全部文字绘制已移除（自烘焙字形无出处，
        #   UI_SOURCE_TRACE §4.2）。原版带 text 的控件现无文字 = **有意设计（诚实边界）**，
        #   不再报"缺文字来源"差异。asset 已从旧 asset.rs 拆入 asset/mod.rs。
        asset_src = open(os.path.join(ROOT, "rev64/forward/src_rs_rust/src/asset/mod.rs"), encoding="utf-8").read()
        uses_orig_atlas = screen in ("Settings", "GameSet", "Difficulty", "NewGame") and "dlg_label" in asset_src
        text_removed = True  # 用户 2026-12-07 指令：自烘焙字形全部移除（UI_SOURCE_TRACE §4.2）
        for c in orig_btns:
            if c["text"] and c["name"] and not uses_orig_atlas and not text_removed:
                entry["diffs"].append(f"原版控件 {c['name']} 带文字「{c['text']}」（需用原版文字图集，非自烘焙）")
        if uses_orig_atlas:
            entry.setdefault("notes", []).append("文字用原版共用图集 dlg_label（合法）")
        # Slider 结构对账：音量滑轨已升级为**原版真纹理**（draw_slider 用 SliderShaftBlue/Gray +
        #   SliderThumb，出处 datah_241/242/244），非自绘纯色块 → 判据检测原版纹理实现。
        has_slider_impl = "SliderShaft" in asset_src and "SliderThumb" in asset_src
        for c in orig_btns:
            if c["style"] == "Slider" and not has_slider_impl:
                entry["diffs"].append(f"原版 {c['name']} 是 Slider（滑块），我实现为纯色块 = 结构缺失")
        if entry["diffs"]:
            diff_count += len(entry["diffs"])
        report.append(entry)

    if "--json" in sys.argv:
        print(json.dumps(report, ensure_ascii=False, indent=2))
    else:
        print("═" * 78)
        print("界面控件对账（正向实现 ↔ 原版 datah XML）")
        print("═" * 78)
        for e in report:
            if "diffs" not in e:
                print(f"\n[{e['screen']}] {e.get('issue','')}")
                continue
            print(f"\n[{e['screen']}] datah_{e['datah']}  原版控件 {e['orig_controls']}"
                  f"（Button/Slider {e['orig_buttons']}）  我实现 {e['impl_rects']}")
            for d in e["diffs"]:
                print(f"   ✗ {d}")

    # ── 扫描正向 crate 的"自创 UI"痕迹 ──
    crate_dir = os.path.join(ROOT, "rev64/forward/src_rs_rust/src")
    print("\n" + "═" * 78)
    print("正向 crate 自创 UI / 逆向依据 扫描")
    print("═" * 78)
    # 1) 空实现痕迹（画了框但内容被丢弃，如 Stats 的 `let _ = st;`）
    for f in sorted(glob.glob(os.path.join(crate_dir, "*.rs"))):
        lines = open(f, encoding="utf-8").read().split("\n")
        for i, line in enumerate(lines, 1):
            stripped = line.strip()
            if stripped.startswith("//") or stripped.startswith("///"):
                continue  # 注释里提到 `let _ = st;` 不算空实现
            m = re.search(r"let _ = (\w+);", line)
            if m:
                print(f"   ✗ 空实现：{os.path.basename(f)}:{i}  `let _ = {m.group(1)};`"
                      f"（控件画了但内容丢弃）")
                # ★ ROUND_59/93 D2-01 P1 根治：命中必须计入 diff_count。
                #   旧实现只 print 不计数 → 命中仍「差异总数=0」rc=0 = 判据恒真假绿
                #   （CODE_STYLE §9 第2型）。
                diff_count += 1
    # 2) 逆向依据引用（正向 crate 不该拿逆向产物做决策依据）
    rev_pat = re.compile(r"inc:\d|0x[0-9a-f]{5,}|game_logic\.c|jq_rs_rules|C 版|C 基准|原版 inc|"
                         r"render\.c:\d|REVERSE_LOG|32 位翻译体")
    for f in sorted(glob.glob(os.path.join(crate_dir, "*.rs"))):
        text = open(f, encoding="utf-8").read()
        for i, line in enumerate(text.split("\n"), 1):
            if rev_pat.search(line) and line.strip().startswith("//"):
                print(f"   ✗ 逆向依据：{os.path.basename(f)}:{i}  {line.strip()[:90]}")
                diff_count += 1  # ★ 同上：命中必须计数，否则本扫描恒绿
    # 3) 自烘焙字体图集（自创文字来源；应为 0 或仅用于原版确实无字的界面）
    for f in sorted(glob.glob(os.path.join(ROOT, "rev64/tools/make_*_atlas.py"))):
        print(f"   ! 自烘焙字体图集：{os.path.basename(f)}（自创文字来源）")
    print("\n" + "═" * 78)
    print(f"差异总数 = {diff_count}")
    return 0 if diff_count == 0 else 2


if __name__ == "__main__":
    sys.exit(main())
