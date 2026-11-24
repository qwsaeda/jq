#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""正向界面文字图集（从原版共用图集 dlg_batch_text.png 裁剪 + 重排）

★ 目的：正向界面的按钮文字统一用【原版图集字形】，不再用自烘焙字体（用户"屎UI"指正）。
  原版共用图集 460×15000（375 行，行高 40）包含所有弹窗按钮字，但整张编进 so 太大
  （27MB→纹理超限黑屏），故按正向实际需要的字裁剪成小图集。

裁剪规则：从原版图集按【视觉确认的行号】抽取，重排为固定行序。
行号映射（正向代码 dlg_label 的 row 参数）见下方 ROWS 表，与 gen 出的图集严格对应。

依据全部是原版解包资源（业务第一手），不用逆向产物。

用法: python3 rev64/tools/gen_forward_text_atlas.py
输出: rev64/forward/src_rs_rust/assets/forward_text_atlas.png
"""
import os
from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SRC = os.path.join(ROOT, "rev64/dist/spak_res/dlg_batch_text.png")
OUT = os.path.join(ROOT, "rev64/forward/src_rs_rust/assets/forward_text_atlas.png")

# (原版行号, 文字) → 新图集行号 = 列表下标
# 视觉确认（读原版图集黑底合成）：
#   0=Sound 1=BtnSound 2=Volume 3=确定 4=取消  (datah_001)
#   38=Draw 39=Command 40=BingLei 41=BingQi 42=确定 43=取消 (datah_012)
#   118=翻棋 282=布局 (Difficulty 复用)
#   17-24=☰菜单8项 29/30/31=确定/确定/取消
ROWS = [
    # ★ 原版行号实测（黑底合成视觉确认）：行0=反馈 行1=关闭（datah_000），
    #   Sound/BtnSound/Volume/确定/取消 = 原版行 2/3/4/5/6（datah_001）。
    (2, "Sound"), (3, "BtnSound"), (4, "Volume"), (5, "确定"), (6, "取消"),
    (38, "Draw"), (39, "Command"), (40, "BingLei"), (41, "BingQi"), (42, "确定"), (43, "取消"),
    (118, "翻棋"), (282, "布局"),
    (17, "重新开始"), (18, "悔棋"), (19, "电脑变着"), (20, "游戏规则"),
    (21, "功能设置"), (22, "战况统计"), (23, "软件信息"), (24, "退出程序"),
    (29, "确定"), (30, "确定"), (31, "取消"),
    # 对局信息 datah_050：标题 + 3 按钮（视觉确认原版行号）
    (220, "对局信息"), (112, "复盘"), (50, "删除"), (90, "返回"),
]


def main():
    src = Image.open(SRC).convert("RGBA")
    w = src.width
    out = Image.new("RGBA", (w, 40 * len(ROWS)), (0, 0, 0, 0))
    for i, (orig_row, label) in enumerate(ROWS):
        row = src.crop((0, orig_row * 40, w, orig_row * 40 + 40))
        out.alpha_composite(row, (0, i * 40))
    out.save(OUT)
    print(f"Wrote {OUT} {out.size} ({len(ROWS)} 行)")
    for i, (orig, label) in enumerate(ROWS):
        print(f"  新行 {i:>2} ← 原版行 {orig:>3}  {label}")


if __name__ == "__main__":
    main()
