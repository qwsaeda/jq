# 新军棋 UI 设计 SDD（★ 2026-12-07 用户"UI 都没有设计，没有规范，去做"指令）

> 回答"有没有 UI 设计规范"= **有（本 SDD）**。这是 UI 层（弹窗/按钮/开关/滑轨/标签/图标）的
> **系统化设计说明**，仿 `AI_SDD.md`/`BUSINESS_RULES_SDD.md`/`MOVE_ANIM_SDD.md` 结构：
> 问题定义 → 设计框架（原则/令牌/组件/布局/交互）→ 实现方案 → 验收判据 → 诚实边界 → 实施结果。
>
> **起因**：用户 2026-12-07 指正"04_newgame 这个截图UI就是自己画的""声音设置UI到现在都没有改"
> "settings_fw_2026-12-07.png 这都不是原版的UI"。多轮 UI 反复出错的**机制性根因** =
> **设计决定散落**（颜色/皮肤/文字行号/图标魔数散在 popups.rs/coord.rs/各弹窗函数），
> 每次"凭感觉画一屏"→ 缺乏可复用的组件规范 → 逐屏错位/叠影/错字，修一屏漏一屏。
> 本 SDD 把散落决定**收敛为设计令牌 + 组件原语**，并挂突变可杀伤判据防复发。

---

## 0. 问题定义

| 症状（用户指正） | 散落根因 | 落点 |
|---|---|---|
| 04_newgame"自己画的"（文字逐行叠影） | `text_rows` 按图集高度反推行距（322/5=64，真值 46）→ 行 1 起取错字串 | ✅ 已修（ATLAS_ROW_STRIDE=46 常量，commit dc9d1b09） |
| 声音设置"没改/不是原版"（两轮） | ① 按钮文字英文 Sound/BtnSound vs 原版中文"开/关"（datah_012 实证）② 滑轨自绘无原版依据 | ✅ 已修（commit d7378546，开/关中文）⚠ 滑轨 slider.cfg 未解包（诚实边界） |
| 弹窗皮肤/颜色逐屏不一致 | 面板三段色/边框/轨道/滑块/Info 框色散在 popups.rs 各函数魔数 | ❌ 待收敛（本 SDD §2.1 设计令牌） |
| 按钮文字行号散落（9/10/24/25/26/27…） | `dlg_label` row 参数散在各弹窗，无集中表 | ❌ 待收敛（§2.2 按钮文字表） |
| 图标尺寸/中心魔数 | coord.rs `ICON_CENTERS_720`/`ICON_DRAW_*` 已集中（✅ 已闭环），但弹窗内小图标无规范 | ⚠ 部分 |
| 自绘 vs 原版字混用 | 标签=自烘焙（text_rows）、按钮字=原版图集（dlg_label）双轨，无统一规范 | ⚠ 需规范声明（§1.3 LBL/§2.2） |

## 1. 设计框架

### 1.1 设计原则（继承 UI_AUTONOMOUS_DESIGN §2，组件化强化）

- **P1 单一几何真值源**：720×1280 基准 + `render/coord.rs::ViewTransform`（等比+居中）。
  渲染走 `base_rect`，触摸走 `to_base`，严格对称（画在哪就能点哪）。
- **P2 原版资源优先**：能取原版解包资源（spak_res）的用原版（按钮皮肤 datah_207/208/209、
  原版图集字形 dlg_batch 裁剪、标签 sound_text_atlas 等）；确无原版资源的才正向自绘（并声明诚实边界）。
- **P3 组件单一实现**：同型组件（按钮/开关/滑轨/弹窗）**只允许一个实现函数**，
  各屏调用而非各自重画（杜绝"一屏一套"）。
- **P4 设计令牌集中**：颜色/尺寸/间距/圆角/字体尺寸**只定义一次**（`ui_token.rs`），
  组件与判据都引用令牌，杜绝魔数散落。
- **P5 自洽判据防假绿**：每条组件规范挂**突变可杀伤**测试（删/改令牌 → FAIL），
  不挂"截图非黑%"（防"画了但错位"）。

### 1.2 设计令牌（Design Tokens，★ 本 SDD 新增集中定义点）

**调色板**（`ui_token::Palette`，全部 u8 三元组，语义命名）：

| 令牌 | 值 | 用途 | 来源 |
|---|---|---|---|
| `PANEL_BEIGE_TOP` | (228,212,183) | 弹窗面板 0-15% 顶段 | popup_shell 现状 |
| `PANEL_BEIGE_MID` | (207,180,132) | 弹窗面板 15-85% 中段 | 同上 |
| `PANEL_BEIGE_BOT` | (176,151,113) | 弹窗面板 85-100% 底段 | 同上 |
| `PANEL_BORDER` | (89,71,46) | 弹窗面板深色细边框 | 同上 |
| `MODAL_DIM_DIV` | 65（百分数分母） | 全屏模态遮罩压暗（RGB×65/100） | popup_shell dim 65% |
| `BTN_NORMAL`/`BTN_GRAY` | 纹理 | 9-patch 按钮正常蓝渐变/禁用灰 | 原版 datah_207/209 |
| `BTN_COLOR2` | 纹理 | 开关绿块（btn_color2 122,0,61,61） | 原版 datax_195 |
| `TRACK_GRAY` | (90,90,90) | 音量滑轨轨道 | popup_settings 现状 |
| `KNOB_LIGHT` | (235,235,245) | 滑轨滑块手柄 | 同上 |
| `KNOB_EDGE` | (160,160,170) | 滑块手柄上沿高光 | 同上 |
| `INFO_BOX_BG` | (30,30,30) | 对局信息数值框底色 | popup_stats 现状 |
| `REPLAY_STRIP_BG` | (26,26,36) | 复盘条底 | popup_replay 现状 |
| `TURN_HIGHLIGHT` | 24 | 行动方棋子每通道提亮 | ROUND_52d 已实现 |
| `HL_LAST_MOVE` | (255,211,0,90) | 上一步 from/to 淡黄叠层 | ROUND_52d 已实现 |
| `TEXT_WHITE` | (255,255,255) | 标签/按钮字主色 | 现状 |

**尺寸/间距**（`ui_token::Metrics`）：

| 令牌 | 值 | 用途 |
|---|---|---|
| `ATLAS_ROW_STRIDE` | 46 | 文字图集行距（烘焙真值，text_rows 默认） |
| `BTN_9PATCH` | (8,16,8,16) | 9-patch 按钮边距（原版 datah_207 实测） |
| `DLG_TITLE_H` | 30 | 弹窗标题字高（dlg_label target_h） |
| `DLG_BTN_TEXT_H` | 30 | 弹窗按钮文字字高 |
| `TOGGLE_TEXT_H` | 22 | 开关状态字高（约按钮 1/3，datah_012 实证） |
| `PANEL_BORDER_W` | 2 | 弹窗面板边框宽（×vt.s） |
| `MENU_BTN_H` | 60 | 弹窗按钮高（datah XML 60 真值） |
| `PAD_DIALOG_X` | 135 | 450 宽弹窗在 720 基准的水平偏移（居中） |

**字体**（`ui_token::Type`，双轨声明）：

| 轨道 | 载体 | 用途 | 诚实边界 |
|---|---|---|---|
| 原版图集字形 | `dlg_label`（Tex::DlgBatchText 28 行裁剪） | 按钮文字/标题/值（确定/取消/布局/翻棋/…） | 原版共用图集，第一手 |
| 自烘焙标签 | `text_rows`（`*_text_atlas.png`，data_font_all.ttf） | 中文标签（静音模式:/新手区:…）+ 无原版字形的值 | 字体为工作区引入（非 APK 原版），§4 |

### 1.3 组件规范（Component Spec）

| 组件 | 规范（设计决定） | 实现入口 | 状态 |
|---|---|---|---|
| **Dialog 弹窗面板** | `popup_shell`：①全屏模态遮罩（alpha 0.35）②米色渐变三段+深色边框**已按用户 2026-12-07 指令删除**（UI_SOURCE_TRACE §4.5，防回流 `popup_shell_draws_no_beige_panel`）。几何经 vt 统一变换。 | `asset::popup_shell` | ✅ 已有，★ 渐变/边框已移除 |
| **Button 按钮** | 9-patch 皮肤（BtnNormal 蓝渐变 / BtnGray 灰 / BtnColor2 绿块），边距 8/16/8/16；文字用原版图集 `dlg_label` 居中。**语义：正常=蓝、取消/关闭=灰、开关=状态色**。 | `blit_9slice` + `dlg_label` | ✅ 已有，★ 语义三态集中声明（§2.2） |
| **Toggle 开关** | 皮肤 开=BtnNormal 蓝 / 关=BtnGray 灰（状态可视）；状态字"开/关"（gameset 行5/6，data_font_all.ttf）居中，target_h=TOGGLE_TEXT_H(22)。**不画英文控件名**（datah_012 实证）。 | `popup_settings`/`popup_gameset` 开/关分支 | ✅ 已修（d7378546），★ 收敛到 `draw_toggle` 组件函数 |
| **Slider 滑轨** | 轨道 TRACK_GRAY + 滑块 KNOB_LIGHT（上沿 KNOB_EDGE 高光）；滑块 x 按 volume 定位；无文字（原版 Slider 无 text）。 | `popup_settings` Volume 分支 | ⚠ 已有，★ 收敛到 `draw_slider` + Palette 令牌；slider.cfg 未解包（§4） |
| **Label 标签** | 左标签（自烘焙 text_rows 图集）+ 值区（右，原版图集字形）；标签右缘对齐（如 290）、值区不与标签重叠（值区左缘 > 标签右缘）。行距 = ATLAS_ROW_STRIDE(46)。 | `text_rows` | ✅ 已有，★ 行距规范集中 |
| **Icon 图标** | ☰/↩ 中心与绘制尺寸 = `coord.rs ICON_CENTERS_720`/`ICON_DRAW_W/H`（渲染与触摸同源）。弹窗小图标（config/stat/about）用原版 imen 图集切片。 | `coord.rs` + `popup_ingamemenu` | ✅ 图标常量已集中；弹窗图标切片规范待补（§2.3） |
| **TextBox 数值框** | 深色底（INFO_BOX_BG）+ 7 段数字 `draw_number`（原版图集仅 0/1/2/3，任意计数需自绘）。 | `popup_stats` | ✅ 已有，★ 底色收敛 Palette |

### 1.4 布局规范

- **基准**：720×1280（`ViewTransform::new(w,h)` 等比 s + letterbox 居中），唯一变换。
- **弹窗几何**：datah XML 真值 → `ui::*_ORIG` 常量（DIFF_BTNS_ORIG/GAMESET_BTNS_ORIG/
  SETTINGS_BTNS_ORIG/NEWGAME_BTNS_ORIG/EXIT_BTN_*/SETTINGS_PANEL_ORIG/DIFFICULTY_PANEL），
  450 宽弹窗 720 偏移 +135（居中）。**按钮坐标=中心语义**（dlg_label 传中心，非左上角）。
- **触摸=渲染**：`base_rect`（渲染）/`to_base`（触摸）严格对称，`ui_icon_pos_check.py` 验证。

### 1.5 交互反馈（已实现，非本 SDD 新增）

- 按压态（9-patch BtnNormal/BtnGray，按下视觉）、选中高亮（fx.sel 青色框）、
  走子滑行动效（MOVE_ANIM_SDD，路径插值）、吃子/翻棋动效（FX_*）、回合指示（行动方微亮）、
  合法落点提示（点/环）、上一步高亮（淡黄叠层）、脏帧跳过（UI_AUTONOMOUS_DESIGN §5）。

## 2. 实现方案

### 2.1 设计令牌模块 `ui_token.rs`（★ 本 SDD 新增）

把 §1.2 全部令牌收敛为 `pub mod ui_token { pub struct Palette; pub struct Metrics; }` 常量，
popups.rs/coord.rs 引用令牌而非魔数。**单一真值**：改令牌 = 全 UI 生效，判据挂令牌值。

### 2.2 组件函数收敛（★ 本 SDD 新增）

- `draw_toggle(t, vt, rect, on)`：开=BtnNormal+开字 / 关=BtnGray+关字（settings/gameset 共用，
  删两处重复分支）。
- `draw_slider(t, vt, rect, vol)`：轨道+滑块（settings Volume 分支独立成函数）。
- 按钮文字行号集中表 `DLG_TEXT_ROWS`（弹窗名 → (row,w,h)），popups.rs 引用，杜绝散落魔数。

### 2.3 图标切片规范（弹窗小图标）

`popup_ingamemenu` 4×2 图标切片（imen 图集）规范：每切片 = 图集宽/4 × 高/2，按 (col,row) 寻址，
中心列 124.8/288.8/447.2/606.4、行中心 464/640（720 基准）。集中为常量表。

## 3. 验收判据（每条突变可杀伤）

| 判据 | 覆盖 | 突变 |
|---|---|---|
| `popup_settings_toggle_shows_zh_state` | 声音设置开关显示"开/关"中文（非英文） | 改回英文 dlg_label → FAIL |
| `popup_shell_palette_from_tokens` | 面板三段色/边框 == Palette 令牌 | 改色魔数 → FAIL |
| `slider_uses_token_colors` | 轨道/滑块色 == Palette 令牌 | 改色 → FAIL |
| `toggle_draw_single_impl` | settings/gameset 开关共用 draw_toggle（grep 单实现） | 复制分支 → FAIL |
| `dlg_text_rows_centralized` | 按钮文字行号 == DLG_TEXT_ROWS 表 | 散落行号 → FAIL |
| `text_rows_stride_is_46` | 行距 == ATLAS_ROW_STRIDE | 改反推 → FAIL（已有 popup_newgame_row_tests 强化） |
| `button_text_centered_on_rect` | dlg_label 中心 == 按钮几何中心 | 偏移 → FAIL |

> 判据挂 `asset::tests` 或 `tests/ui_design.rs`，全部 `cargo test` 可复算；
> 不挂"截图非黑%"（防假绿三型，CODE_STYLE §9）。

## 4. 诚实边界

- **字体**：自烘焙标签用 `data_font_all.ttf`（工作区引入，非 APK 原版字体）——原版文字是运行时渲染、
  APK 无打包字体，自主设计合理实现，不声称像素级复刻。
- **音量滑轨**：原版 `image="slider.cfg"` 资源**未解包**（spak_res 无 slider.cfg/png）→
  滑轨为正向自绘（灰轨+白滑块），待 slider 资源补齐或原版真机截图再核对。
- **不输出"vs orig_*.png 平均差"**：orig_*.png 来源存疑（UI_COMPARE §存疑声明），指标无意义。
- **datah_001 精确截图未取到**：原版房子图标设置入口（datah_003）在 MuMu 触摸不响应（环境限制），
  "开/关"判定依据 datah_012 同型开关实证截图。

## 5. 实施结果（本 SDD 落地范围）

| 项 | 状态 |
|---|---|
| UI_DESIGN_SDD.md 成文 | ✅ 本 SDD |
| 设计令牌收敛（§2.1 ui/token.rs） | ✅ 已落地：`ui/token.rs`（palette/metrics 常量），popup_shell 面板三段色/边框/遮罩、popup_settings 轨道/滑块、popup_stats Info 框、popup_replay 条底全部引用令牌（删裸色魔数） |
| 组件函数收敛（§2.2 draw_toggle/draw_slider） | ✅ 已落地：`popups.rs` `draw_toggle`（★ 2026-12-08 开=原版纯绿 (80,190,140)+开 / 关=灰+关，settings+gameset 共用，删两处重复分支）+ `draw_slider`（轨道+滑块，颜色走令牌）；`popup_gameset` 签名加 `cfg`，4 规则开关按 cfg 状态（**修复旧 bug：绿块 + 恒"开"不反映状态**） |
| 按钮文字行号集中表（§2.2 DLG_TEXT_ROWS） | ✅ 已落地：`ui/token.rs dlg_rows`（OK_001/CANCEL_001/OK_012/CANCEL_012/LAYOUT/FLIP/STATS_TITLE/REPLAY/DELETE/BACK/INGAME_MENU_8 单一真值）；popups.rs 全部 `dlg_label` 行号改查表，裸写行号清零（判据 `popups_no_literal_dlg_row` 防回退） |
| 图标切片规范（§2.3） | ✅ 已落地：`ui/token.rs ingame_menu`（ICON_COLS_720/ICON_ROWS_720/ICON_DRAW_W/H/TEXT_ROWS_720/PANEL_RECT_720 集中）；popup_ingamemenu 引用，删函数内魔数 |
| 判据（§3 突变可杀伤） | ✅ 已落地：`asset::tests` 6 条（popup_toggle_slider_tests 3 + popup_design_tokens_tests 3）——突变恒开→gameset 判据 FAIL（实测 [33,130,202] 蓝 vs 断言灰）、突变集中表值→dlg_rows_centralized_values FAIL，均实锤，还原 PASS；**227 lib 测试全绿** |
| ★ 2026-12-07 用户"声音设置UI是傻逼你自己画的"→ 原版皮肤实证修正 | ✅ 已落地：datah_001/datah_012 XML 一手真值核验几何全对（GAMESET_BTNS_ORIG/SETTINGS_BTNS_ORIG = XML rect 换算一致）；实锤视觉 3 处错→修：①**取消按钮灰色→蓝渐变**（★ 2026-12-08 更正：原版截图实测取消=**灰** (160,160,160)，此前"双蓝"系误判——XML 不含颜色）②**滑轨→原版真纹理**（slider.cfg datah_240/243 9patch 内边距 + 纹理 datah_241/242/244 蓝/灰胶囊+白圆，取代自绘灰条）③标签/面板/开关皮肤确认已对（面板=深灰 (45,45,45)/开关开=绿 (80,190,140)）。判据 +2（cancel 灰突变→FAIL）+ 滑轨判据改查原版纹理像素（突变→FAIL）；**236 lib 测试全绿**。诚实边界：icon_config.png 控件 rect 全 0×0→原版引擎不渲染（**已溯源**，非"资源缺失"）；datah_001 原版截图不可得（房子图标触摸不响应） |
| ★ 2026-12-07 用户"所有的UI都要有出处和证明"→ UI 出处溯源矩阵 | ✅ 已落地：**UI_SOURCE_TRACE.md**（溯源矩阵：每屏每组件 → 出处 S1-S5 → 证明 P1-P5）；滑轨从诚实边界升级为**有出处**（原版纹理）；判据 8 条突变可杀伤；229 全绿 + clippy 0 + 交叉编译 0 错 |
| ★ 2026-12-07 用户"你自己画的UI全删除"→ 4 类无出处自绘元素全移除 | ✅ 已落地：删除弹窗面板米色渐变（popup_shell 渐变三段+边框，保留模态遮罩）/ Info 7 段数字（draw_number+SEG_DIGITS 函数移除）/ 复盘回放控制条（popup_replay 清空）/ 全部文字字形（dlg_label/dlg_label_tex/text_rows 函数移除，popups.rs 文字调用清零）/ ☰ 深色面板底。**保留全部有原版出处的位图皮肤**（按钮 datah_207/209/208、开关 btn.cfg、滑轨 datah_241/242/244、☰ 图标）；编译期强制（函数本体已删）+ 4 条防回流判据 + ui_source_check Check F/G；231 全绿 + clippy 0 + 交叉编译 0 错 |
| ★ 2026-12-08 UI 删除连锁回归修复 + icon_config 决定性溯源 | ✅ 已闭环：G0-G7 全流程 PASS。修复 8 处（popups.rs 空实现 `let _ = stats;` / G1 cargo fix 61 未用 import + clippy 39 警（含测试目标 17）/ geometry_const+ui_color+ui_offline+ui_control_audit+fx_clear_gate_check 五脚本过期路径与判据 / icon_config 溯源）；**299 lib 测试全绿** + clippy --all-targets -D warnings 0 警 + android 0 警 + 14 符号。icon_config：全部 44 处控件 rect 宽高全 0→原版不渲染（非缺失）；ui_source_check 新增 Check H 机读断言 |

