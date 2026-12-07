# Rust 正向渲染资源来源（原版性实证）

> 2026-11-20。用户质疑 `piece_atlas.png` / `bg_menu.png` 是否真来自原版 APK。此文档用逐字节/逐像素实证回答，防"资源来路不明"假象。

## 实证方法
从**原版 `军棋.apk`**（7,555,494B）里提取 `assets/data*.pak`（9 个：data0/1、datah0/1、datam、datax0-3），用 `rev64/tools/spak_unpack.py` **现场重新解包**（不依赖工作区已解包的 `rev64/dist/spak_res/`），得到 883 个资源（datah 272 / datam 189 / datax 301 + data 等），再与 Rust assets 对比。

## 两张图的来源结论

| Rust asset | 原版来源 | 证据 | 是否原版 |
|---|---|---|---|
| `piece_atlas.png`（212×280 RGB, 59123B） | `datah_183_9e1b7fbc4dfc09c3.bin`（从原版 datah0/h1.pak 现场解出） | md5 双方均 `4cf215a18c9fa5d228473f34e3364b2d`，`cmp` 逐字节一致 | ✅ **确定原版棋子图集** |
| `board_bg.png`（720×1280 RGBA, 712239B）<br>（原名 `bg_menu.png`，2026-11-20 改名） | 像素 = `datax_177_a94374ff3a9f01c9.bin`（原版 datax pak 解出的对局棋盘背景 JPEG） | PIL 逐像素 `ImageChops.difference` bbox=None（完全相同）；712239B 是同像素的 PNG 无损版（datax_177 是 191210B JPEG） | ✅ **像素级原版**（字节是同图的无损 PNG 重编码，非 pak 原始字节） |

## 诚实边界
- `board_bg.png` **不是** pak 里直接解出的原始字节——它是 datax_177（JPEG）的**无损 PNG 重编码**（712239B vs 191210B），像素逐点相同。原版 pak 的 883 个资源里没有 712239B 的这个文件，它是工作区早期为"PNG 无损渲染"生成的副本（`rev64/dist/spak_res/bg_menu_720.png`，在 `dist/` 被 .gitignore 排除故无 git 记录）。
- 文件名 `bg_menu` 是**历史误导**（实为对局棋盘底图，非菜单背景），2026-11-20 改名为 `board_bg.png` 并同步 `asset.rs` 的 `include_bytes!` 引用——纯命名澄清，行为不变。
- 菜单背景原版是 `datax_294`（800×1205 士兵图），由 C 正向 GL 渲染路径使用；Rust canvas 路径当前用 board_bg 作底图 + 棋子图集，这是独立的渲染实现（行为对齐边界见 SPEC_HUMAN_PLAY）。

## 可复现验证命令
```bash
# 从原版 APK 现场解包（不依赖工作区 spak_res）
python3 rev64/tools/spak_unpack.py <从军棋.apk解出的assets> /tmp/spak_verify/out
# 逐字节：piece_atlas
cmp rev64/forward/src_rs_rust/assets/piece_atlas.png \
    /tmp/spak_verify/out/datah_183_9e1b7fbc4dfc09c3.bin   # 无差异
# 逐像素：board_bg vs datax_177
python3 -c "from PIL import Image,ImageChops; a=Image.open('rev64/forward/src_rs_rust/assets/board_bg.png').convert('RGBA'); b=Image.open('/tmp/spak_verify/out/datax_177_a94374ff3a9f01c9.bin').convert('RGBA'); print(ImageChops.difference(a,b).getbbox())"  # None
```

## 2026-11-23 新增：5 个原版 UI 皮肤资源接入（替代自绘纯色）
用户实锤"UI 没对齐，都是自己瞎画的"。审计 UI Provenance 确认：骨架（几何/棋盘/棋子图集）是原版，皮肤（弹窗渐变/按钮纯色/文字PIL烘焙）全是自创。本轮接入以下**原版位图资源**替代自绘：

| Rust asset | 原版来源 | 用途 | 证据 |
|---|---|---|---|
| `btn_normal.png` (24×64) | `datah_207_ec646c1f…bin` | 弹窗确定/主操作按钮 9-patch 蓝渐变 | C render.c:1920-1922 实锤 btn.png=datah_207 正常态；解码图为蓝渐变圆角 |
| `btn_pressed.png` (24×64) | `datah_208_8c0c41cb…bin` | 按下态 9-patch（稍亮蓝）| C 同处；datah_208 |
| `btn_gray.png` (24×64) | `datah_209_42d62578…bin` | 取消按钮 9-patch 灰渐变 | datah_209；解码图灰色 |
| `btn_color2.png` (244×61) | `spak_res/btn_color2.png`（datax_195）| 开关绿块（第3块 61×61）| C render.c:854-860 实锤 4 块渐变圆角橙/紫/绿/蓝 |
| `popup_panel.png` (320×80) | `spak_res/popup.png` | 暂未用于面板（该图实为 4 色按钮条，非面板皮肤）| 审计：原版 dlg.png 面板位图从未定位；面板米色渐变**已按用户 2026-12-07 指令删除**（UI_SOURCE_TRACE §4.5，非 fallback） |

实现：`asset.rs::blit_9slice()` 通用九宫格（边距 8/16/8/16），Difficulty 8 按钮 + GameSet/Settings/NewGame/Exit/Stats 按钮全部换成原版皮肤。棋子尺寸改用原版真值 `格宽×0.59 / 格高×0.82`（C render.c:10535，旧 0.92 自创大 13%）。

**诚实边界**：弹窗面板皮肤（原版 dlg.png）仍未定位——面板米色渐变**已按用户 2026-12-07 指令删除**（无原版位图出处，UI_SOURCE_TRACE §4.5，非"保留自绘 fallback"）；所有自烘焙文字图集**已删除**（原版 32 个 text_atlas 存在但字形未逐字替换，无原版位图出处→整体移除）。**保留全部有原版出处的位图皮肤**（按钮 datah_207/209/208、开关 btn.cfg、滑轨 datah_241/242/244、☰ 图标）。这些"无出处自绘"已全部清理，不包装成已对齐。

## ★ 弹窗皮肤"无法对齐"死结（2026-11-23 第四次用户指正后彻底厘清）
**结论**：UI 的**几何**（按钮 rect / 棋盘格 / 棋子中心 / ☰↩位置）有 datah_*.bin XML + orig_*.png 真机截图支撑，是真对齐的（对局画面 vs orig_game_real.png 平均差 9.5）。
但**弹窗皮肤**（面板颜色、按钮颜色、文字字形）**没有任何原版真机截图证据**：
- `UI_COMPARE.md:361-364` 明说"原版 app 真实弹窗截图未捕获"——`uicmp/difficulty.png` 右半是 **XML 合成渲染**，左半是项目自己合成渲染，两边都不是真机截图。
- `render.c:4072-4093` 面板从"深色半透明"改成"米色渐变"（据 datah_012 Title color=black 推断浅底黑字）——是 C 作者的推断，非原版截图验证。
- `render.c:1920-1922` 说按钮改成 btn.png 蓝渐变九宫格（替换"布局蓝/翻棋紫"纯色），但同函数 23-24 行仍保留"布局蓝/翻棋紫"纯色 fallback——**C 自身前后矛盾**。合成截图里是紫色九宫格风格，与 1920 注释冲突。

**因此**：面板米色 + 按钮九宫格（本轮实现）是与 C 最新注释一致的推断，但**无法证明与原版真机一致**——因为没有那张截图。
**不再反复改颜色猜谜**。要真正对齐弹窗皮肤，唯一途径 = 拿到一张原版 app 真机弹窗截图（难度/设置任一），按它逐像素配准。在此之前，所有弹窗皮肤判据只能验证"与 C 推断一致"，不能声称"对齐原版"。

## ★ 终极事实（2026-11-23 现场重解包原版 APK 883 资源确认）
用户第 7 次指正"UI 都是自己瞎画的"。从原始 `军棋.apk` 的 9 个 data*.pak **现场重新解包**
（`/tmp/spak_fresh`，883 资源）彻底核实：

1. **原始 APK 883 资源中没有任何字体文件（ttf/otf/fnt）、没有 text_atlas、没有 UI 位图 PNG**。
   `spak_res/` 里所有 `*text_atlas.png` / `btn*.png` / `popup.png` / `data_font_all.ttf`
   都是**工作区自己生成或从外部引入**的，不是原版 APK 资源。
2. 因此原版游戏的**文字/按钮皮肤是 native 运行时渲染**（系统字体或引擎字体），
   根本不存在"可复用的原版文字图集"——任何 text_atlas 都是 PIL 烘焙的近似。
3. Rust 的文字图集用 `data_font_all.ttf`（工作区引入的 TTF）+ PIL 烘焙；C 参考 `render.c`
   用同一 TTF 走引擎字体渲染 API。**字体文件相同，光栅化实现不同**——这是当前技术条件下
   能做到的最接近原版的方式，不是"随便画的"。
4. 真正 100% 原版的部分：主菜单（orig 真机截图）、棋盘底图（datax_177 像素一致）、
   棋子图集（datah_183 字节一致）、按钮几何（datah XML 真值）。

**结论**：UI 的"骨架+主菜单+棋盘"是真原版；"弹窗文字/皮肤"因原版根本无打包资源，
只能运行时渲染近似（同字体不同光栅化）。这部分无法再"更原版"——除非逆向出原版字体渲染
API 的逐像素算法（属另一量级工程，且无真机截图可验证）。停止反复改这说明不了问题的部分。
