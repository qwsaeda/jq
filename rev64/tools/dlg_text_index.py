#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""★ 原版共用文字图集行号索引（正向开发：从原版资源自身推导，不用逆向清单）

原版 APK 的所有弹窗按钮文字烘焙在【共用图集 dlg_batch_text.png】（460×15000，行高 40），
烘焙顺序 = 各 datah 界面（按编号升序）内的控件顺序（Button/Slider 的 name 或 text）。

本脚本按该规则从【原版 datah XML】推导每个控件对应共用图集的行号，并打印索引表。
依据全部是原版解包资源（业务第一手），不依赖任何逆向产物。

用法: python3 rev64/tools/dlg_text_index.py [datah编号...]
"""
import glob, os, re, sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SPAK = os.path.join(ROOT, "rev64/dist/spak_res")


def load_datah(num):
    hits = glob.glob(os.path.join(SPAK, f"datah_{num:03d}_*.bin"))
    if not hits:
        return None
    raw = open(hits[0], "rb").read()
    for enc in ("gbk", "gb18030", "utf-8"):
        try:
            return raw.decode(enc)
        except UnicodeDecodeError:
            continue
    return None


def buttons_of(xml):
    """该界面的 Button/Slider 控件（name 优先，其次 text）——共用图集按此顺序烘焙"""
    out = []
    for w in re.findall(r"<Window[^>]*/?>", xml):
        st = re.search(r'style="([^"]*)"', w)
        style = st.group(1) if st else ""
        if style not in ("Button", "Slider"):
            continue
        nm = re.search(r'name="([^"]*)"', w)
        tx = re.search(r'text="([^"]*)"', w)
        label = tx.group(1) if (tx and tx.group(1)) else (nm.group(1) if nm else "")
        out.append((style, nm.group(1) if nm else "", label))
    return out


def titles_of(xml):
    """该界面的 Title（TransLabel 标题文字）——也烘焙进共用图集"""
    for w in re.findall(r"<Window[^>]*/?>", xml):
        st = re.search(r'style="([^"]*)"', w)
        nm = re.search(r'name="([^"]*)"', w)
        tx = re.search(r'text="([^"]*)"', w)
        if st and st.group(1) == "TransLabel" and nm and nm.group(1) == "Title" and tx:
            return tx.group(1)
    return None


def main():
    nums = [int(a) for a in sys.argv[1:] if a.isdigit()]
    if not nums:
        nums = sorted(int(os.path.basename(p)[6:9]) for p in glob.glob(os.path.join(SPAK, "datah_*.bin")))
    row = 0
    for n in nums:
        xml = load_datah(n)
        if xml is None:
            continue
        title = titles_of(xml)
        btns = buttons_of(xml)
        if title:
            print(f"行 {row:>3}  datah_{n:03d}  Title      「{title}」")
            row += 1
        for style, nm, label in btns:
            print(f"行 {row:>3}  datah_{n:03d}  {style:<7} name={nm or '-':<12} 「{label}」")
            row += 1


if __name__ == "__main__":
    main()
