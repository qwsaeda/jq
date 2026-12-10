# 新军棋 UI 完整方案（Complete UI Plan）

> ★ 2026-12-08 用户指令"UI 出完整方案"——本文件是**正向 UI 的单一完整方案**：
> 全部屏态 × 全部元素 ×（几何 + 出处 + 渲染 + 交互）逐项落地，供实现/审计/回归对账。
> 出处矩阵的机械门禁见 `UI_SOURCE_TRACE.md` + `ui_source_check.py`；本文件是**方案层**（做什么/在哪/怎么画/怎么点），
> 溯源矩阵是**出处层**（每个元素的原版一手依据），二者配套：方案引用出处，出处锁住方案。
>
> 范围：正向开发（`com.qwsaeda.junqirs` 新军棋），**纯正向**，依据仅三类（spak_res 业务资源 / docs_rs 规格 / src_rs_rust 源码）。
> 四国/联网/账号/蓝牙 UI = 诚实边界（不实现，见 §9）。

---

## 0. 设计基准（单一几何真值源）

| 项 | 值 | 说明 |
|---|---|---|
| 虚拟基准 | **720×1280** | 全部几何常量以 720×1280 表达（非 900 系原始，900 系 ÷1.25 = 720 系） |
| 变换 | `ViewTransform`（`render/coord.rs`） | 唯一变换：`base(720) → canvas` 等比缩放 `s` + letterbox；渲染与触摸共用 `to_view`/`to_base`，杜绝"画点≠触点" |
| 原版 900 系换算 | `VIRTUAL_900=1.25` / `VIRTUAL_720=0.8` | 原版真机截图 900×1600 → 720×1280 基准 ÷1.25 |
| 棋盘格 | `BG_COL0_CX=78.5` `BG_COL_W=140.5` `BG_ROW0_CY=222` `BG_ROW_H=71` `BG_ROW6_CY=822` | 12×5 棋盘（每方 25 子，60 格）；行 0-5 上半区 / 行 6-11 下半区（`bg_row_cy` 双段） |
| 触摸命中半径 | ☰/↩ `ICON_R=35`；格子由 `cell_from_base` | 命中比绘制大（有意，易点性） |

> 唯一几何真值 = `render/coord.rs`（棋盘）+ `ui/mod.rs`（菜单/弹窗按钮 rect）+ `ui/token.rs`（图标/文字几何集中表）。
> 渲染与触摸**必须引用同一常量**，禁止函数内裸魔数（判据 `ingame_menu_icon_geometry_self_consistent`/`popups_no_literal_dlg_row`）。

---

## 1. 渲染管线（GPU 优先 → CPU 回退）

| 路径 | 入口 | 说明 |
|---|---|---|
| GPU | `wgpu_thread.rs` + `render/gpu.rs` | wgpu 30 gles 后端；`scene_quads` 收集 `asset::build_scene` 全部指令 → 一次性上传/绘制。**MuMu 转译层 GPU 直出屏到不了屏幕**（实测黑屏），设备实际走 CPU 回退 |
| CPU | `asset::compose_board_rgba` | 每帧全量像素合成（`CpuTarget`），供 `screencap`/验证/回退。**当前验证路径** |
| 共同 | `asset::build_scene` | **布局单一真值**：GPU/CPU 都从 build_scene 取指令，只差后端（quad 收集 vs 像素合成），CODE_STYLE §13 |

> 屏态分发：`build_scene` 按 `Screen` 分支。`Menu` 早退（仅主菜单）；其余屏态先画棋盘背景+棋子（**弹窗覆盖在实时棋盘之上**，背景棋子保留——原版语义），再叠弹窗覆盖层。

---

## 2. 共享组件（P3 组件单一实现原则）

| 组件 | 实现 | 出处 | 几何/渲染 |
|---|---|---|---|
| 按钮（蓝渐变） | `blit_9slice(Tex::BtnNormal)` | btn.cfg `datah_205` + 纹理 `datah_207`（24×64，蓝 (69,161,230)） | 9patch (8,16,8,16) |
| 按钮按下态 | `blit_9slice(Tex::BtnPressed)` | btn1.cfg `datah_206` + `datah_208` | 同上 |
| 灰按钮 | `blit_9slice(Tex::BtnGray)` | 纹理 `datah_209`（24×64 灰） | 同上 |
| 开关（开/关） | `draw_toggle` | 皮肤 btn.cfg `datah_205`（★ 2026-12-08 重新读 datah_001/012：`Sound`/`BtnSound`/`Draw`/`Command`/`BingLei`/`BingQi` **全 `style="Button"` 非开关 Toggle**，StyleSet Button 默认 `image="btn.cfg"` 蓝渐变）；状态字=原版字体，居中 | 设置项=原版蓝按钮 + "开"/"关"白字居中（旧"平坦灰"系已作废 sound.png 误判） |
| 滑轨（音量） | `draw_slider` | slider.cfg `datah_240/243`；★ 2026-12-08 终审：**轨道=datah_241 蓝胶囊（9patch 拉伸）+ 滑块=datah_244 白圆（0,0,48,48 不拉伸，中心 clamp 轨道内）**，旧"平坦灰+电平字"系已作废 sound.png 误判 | 轨道蓝胶囊 + 白圆滑块中心=值位置（vol%，clamp 轨道内） |
| 弹窗遮罩 | `popup_shell` → `t.dim` | 模态交互遮罩（黑 alpha 0.35，`MODAL_DIM_DIV=65`） | 全屏 dim |
| 弹窗面板 | **浅灰渐变主体**（★ 2026-12-08 深夜终审：`StyleSet Dialog image="dlg.cfg"`（datam_088）+ `datah_215` `dlg.png,8,55,16,59` + `datah_216` 24×67 体渐变 237→184 + 灰边 105 + 深底边 10；**绝大多数 `style="Dialog"` 弹窗**。旧"深炭灰半透明"系已作废 sound.png + "白字可读性"推断，撤销） | dlg.cfg（datah_215 → datah_216） | `popup_shell` Dialog 分支：逐行体渐变 237→184 + 灰边 105 + 深底边 10；Title 染黑（`dlg_label_black`）、白标签+黑描边（`text_rows shadow=true`） |
| 文字（标题/标签/按钮） | `text_rows`/`dlg_label` | 字形=原版字体 `data_029`（运行时光栅化）；字串=原版 datah XML `text=` | `dlg_label`：按该行字形真实像素宽等比缩放至 `target_h`（`DLG_BTN_TEXT_H=30`）；`text_rows`：竖排行距 `ATLAS_ROW_STRIDE=46`（sound 40） |

---

## 3. 屏幕方案总表（11 屏）

| # | Screen | datah 出处 | 主要元素 | 状态 |
|---|---|---|---|---|
| 1 | Menu 主菜单 | orig_menu 真机实测（datax_294 背景） | 背景 + 人机/两人大按钮 + 联网/联机/四国小按钮 + 房子 | ✅ |
| 2 | Game 对局棋盘 | `datah_187/188`（棋盘）、`datah_183`（棋子） | 棋盘格 + 50 子 + ☰/↩ 图标 + 走子滑行动效 + 上一步高亮 + 回合指示 + 行动方微亮 | ✅ |
| 3 | IngameMenu ☰ 菜单 | `datah_006`（450×285，8 IconBtn） | 8 图标位图 + 8 文字 + 深色面板底（已删） | ✅ |
| 4 | Difficulty 难度 | `datah_041` | 面板 + 8 难度按钮（4 区×布局/翻棋）+ 区域标签 + 布局/翻棋 | ✅ |
| 5 | NewGame 新局 | `datah_062` | 面板 + Title"新局" + 玩法:/明暗棋: + 布局明棋/翻棋暗棋 + 确定/取消 | ✅ |
| 6 | GameSet 游戏设置 | `datah_012` | 面板 + Title + 4 规则开关（和棋/大本营/吃地雷/吃军旗）+ 确定/取消 | ✅ |
| 7 | Settings 声音设置 | `datah_001` | 面板 + Title"声音设置" + 静音/按键声音开关 + 音量滑轨 + 确定/取消 | ✅ |
| 8 | ExitConfirm 退出确认 | `datah_025` | 面板 + 问句 + 确定/取消 | ✅ |
| 9 | Replay 复盘 | datah_107 控制条 | 棋盘（历史局面，无当前局动画反馈）；控制条 5 按钮（菜单/回退/前进/跳转/返回）蓝渐变+原版字体 | ✅ |
| 10 | Stats 战况统计 | `datah_050` | 面板 + Title"对局信息" + 蓝方/红方/步数/回合标签+数值 + 复盘/删除/返回 | ✅ |
| 11 | Login 登录 | `datah_038`（诚实边界，**无 Screen 变体**） | 非顶层屏态；datah_038 XML 对齐 + 游客=本地单机唯一真路径；无渲染实现（诚实边界） | ✅（边界） |

---

## 4. 逐屏详细方案

### 4.1 Menu 主菜单（`build_menu`）

| 元素 | 几何（720 基准） | 出处 | 渲染 | 交互 |
|---|---|---|---|---|
| 背景士兵 | 铺满画布（不参与基准几何） | datax_294 `menu_bg.png`（S3） | `blit(MenuBg)` 满铺 | — |
| 人机 | `MENU_BTN_HUMAN` (202,867,314,76) | orig_menu 实测 / `menu_btn_big.png`（S3） | `blit(MenuBig)` 前半 | 点→难度（`menu_human`） |
| 两人 | `MENU_BTN_TWOPLAYER` (202,982,314,76) | 同上 / MenuBig 后半 | 同上 | 点→新局（`menu_two_player`） |
| 联网 | `MENU_BTN_NET` (172,1097,171,86) | `menu_btn_small.png`（S3） | `blit(MenuSmall)` seg0 | 点→诚实边界对话框（联网未实现） |
| 联机 | `MENU_BTN_LOCAL` (375,1097,171,86) | 同上 seg1 | 同上 | 点→诚实边界（蓝牙联机未实现） |
| 四国 | `MENU_BTN_FOUR` (582,1097,104,86) | 同上 seg2 | 同上 | 点→诚实边界（四国未实现） |
| 房子 | `MENU_BTN_HOUSE` (48,1064,84,124) | `icon_house.png`（S3） | `blit(House)` | tap 不跳转（用户指令） |

> 按钮几何 = 原版真机截图实测（UI_COMPARE §1，900 系 ÷1.25）。无文字（按钮位图自带）。

### 4.2 Game 对局棋盘（`build_scene` 主分支 + `popup_game`）

| 元素 | 几何 | 出处 | 渲染 | 交互 |
|---|---|---|---|---|
| 棋盘背景 | 铺满 | `datah_187`(480×490)/`datax_187`(720×736)/`datah_188`(737×751)（S3） | `blit(BoardBg)` 满铺 | — |
| 棋盘格 60 格 | `BG_COL0_CX/W/ROW0_CY/H/ROW6_CY` | coord.rs 真值 | 格线由棋盘背景位图承载 | `cell_from_base` 命中 |
| 50 棋子 | 每格中心，占格 0.59×0.82 | `datah_183`(212×280) `PieceFront/Back`（S3） | `t.piece(hidden,sc,sr,…)` 椭圆正面/方块背面 | 选中→走子/吃子/翻棋 |
| 走子滑行动效 | 路径插值（MOVE_ANIM_SDD M0-M5） | 规则 `move_path` 同源（INV-1） | 移动子画在 from→to 弧长插值（置顶），时长 `clamp(160+60×(格数-1),160,420)` | — |
| 上一步高亮 | from/to 两格淡黄（`HL_LAST_MOVE` [255,211,0,90]，320ms 渐隐） | MOVE_ANIM 描述符同源 | 画在棋子之下 | — |
| 吃子/同归/翻棋反馈 | 滑行结束延迟（FX_CAPTURE/MUTUAL_FROM/FLIP/AI_FLIP 320ms） | 原版事件语义 | 光圈/涟漪/渐缩 | — |
| 回合指示 | 行动方微亮 `TURN_HIGHLIGHT=24` | 原版 turn 语义 | 行动方棋子 `lighten` | — |
| ☰ 图标 | `ICON_CENTERS_720[0]` (217.6,699.2)，绘制 51×48，命中 R35 | `imen_hamburger_atlas`（S3） | `blit(ImenHamburger)` seg0 | 点→IngameMenu |
| ↩ 图标 | `ICON_CENTERS_720[1]` (500,698.4) | 同上 seg1 | 同上 | 点→返回（BACK/关闭弹窗） |

### 4.3 IngameMenu ☰ 菜单（`popup_ingamemenu`）

| 元素 | 几何 | 出处 | 渲染 | 交互 |
|---|---|---|---|---|
| 深色面板底 | `PANEL_RECT_720` (24,424,672,424)，`t.dim(panel,55,255)`（≈0.78 压暗=深色半透明，透出棋盘微光） | **★ 2026-12-08 恢复**：orig_ingame_menu.png 截图实锤（P5）+ P2 采样内 (22,31,0)/边 (105,105,105)；datah_006 `image="popup.cfg" modal` | `t.dim` 深色半透明 | 命中区 `INGAME_BTNS`（±更大，有意） |
| 8 图标（4 列×2 行） | `ingame_menu::ICON_COLS_720` [124.8,288.8,447.2,606.4] × `ICON_ROWS_720` [464,640]，绘制 88×80 | `imen_icons_atlas`（S3 派生：截图裁剪，非原版资源） | `blit(ImenIcons)` 切片 | 命中区 `INGAME_BTNS`（±更大，有意） |
| 8 文字 | `TEXT_ROWS_720` [576,752]，`DLG::INGAME_MENU_8` 行号 | 原版图集行 13-20（S4 原版字体） | `dlg_label`（每项字形宽高实测：重新开始151/悔棋75/电脑变着148/游戏规则150/功能设置152/战况统计150/软件信息150/退出程序151，target_h 30.4） | — |

8 项 = 重新开始/悔棋/电脑变着/游戏规则/功能设置/战况统计/软件信息/退出程序（datah_006 顺序）。
交互（touch.rs IngameMenu 分支）：悔棋→pop 步数（人机 2/AI 步 + 玩家步；两人 1 步）；电脑变着→AI 走红；功能设置→Settings；战况统计→Stats；游戏规则/软件信息→AlertDialog（原生）；退出程序→ExitConfirm；重新开始→确认重开。

### 4.4 Difficulty 难度（`popup_difficulty`）

| 元素 | 几何（720 基准） | 出处 | 渲染 |
|---|---|---|---|
| 面板 | `DIFFICULTY_PANEL` (135,472,450,335) | `datah_041`（450×335 popup.cfg） | `popup_shell`（遮罩） |
| 8 按钮 | `DIFF_BTNS_ORIG`：4 区（新手/中级/高级/好友）y 497/572/647/722 ×（布局 x290-410 / 翻棋 x435-555），高 60 | `datah_041` + `datah_207`（S3） | `blit_9slice(BtnNormal)` |
| 区域标签 | `text_rows(DiffText)` 行 0-3（新手区:/中级区:/高级区:/好友区:），cx=225，y=527+75r，120×46 | 原版字体 S4 | `text_rows` |
| 布局 | `DLG::LAYOUT` 行12，cx=350，y=527+75r，30px | 原版图集行 12 | `dlg_label` |
| 翻棋 | `DLG::FLIP` 行11，cx=495，y=527+75r | 原版图集行 11 | `dlg_label` |

交互：点 8 按钮之一 → 开新局（mode=布局/翻棋 × level=区），进 Game。面板外→取消回 Menu。

### 4.5 NewGame 新局（`popup_newgame`）

| 元素 | 几何 | 出处 | 渲染 |
|---|---|---|---|
| 面板 | (135,482,450,315) | `datah_062` | `popup_shell` |
| Title"新局" | `text_rows(NewGameText)` 行0，cx=360，y=508，200×46 | S4 | `text_rows` |
| 玩法: | 行1，cx=230，y=563，130×46（右缘对齐 290） | S4 | `text_rows` |
| 明暗棋: | 行2，cx=230，y=638，130×46 | S4 | `text_rows` |
| 布局明棋 | 行3，cx=455，y=580，200×46 | S4 | `text_rows` |
| 翻棋暗棋 | 行4，cx=455，y=655，200×46 | S4 | `text_rows` |
| 确定 | `DLG::OK_012` 行9，cx=255，y=741，30px | S4 | `dlg_label` |
| 取消 | `DLG::CANCEL_012` 行10，cx=465，y=741 | S4 | `dlg_label` |
| Lay/Show 玩法按钮 | `NEWGAME_BTNS_ORIG[2]` (355,557,555,617) / `[3]` (355,632,555,692) | `datah_062`（同一列上下两行） | `blit_9slice(BtnNormal)` |

交互：Lay=玩法（布局明棋/翻棋暗棋切换）、Show=明暗棋（值切换）、确定=开两人局、取消=回 Menu；面板外→回滚快照回 Menu。

### 4.6 GameSet 游戏设置（`popup_gameset`）

| 元素 | 几何 | 出处 | 渲染 |
|---|---|---|---|
| 面板 | (135,407,450,465) | `datah_012`（450×465） | `popup_shell` |
| Title"游戏设置" | `text_rows(GameSetText)` 行0，cx=360，y=433，200×46 | S4 | `text_rows` |
| 4 冒号标签（和棋:/大本营:/吃地雷:/吃军旗:） | 行1-4，cx=235，y=490+75r+23，140×46（右缘 290） | S4 | `text_rows` |
| 4 开关 | `GAMESET_BTNS_ORIG[0-3]` (345,483/558/633/708,555,高60) | btn.cfg+datah_207/209 | `draw_toggle(cfg[i]==1)` |
| 确定 | `DLG::OK_012` 行9，cx=255，y=816 | S4 | `dlg_label` |
| 取消 | `DLG::CANCEL_012` 行10，cx=465，y=816 | S4 | `dlg_label` |
| 确定/取消按钮皮肤 | `GAMESET_BTNS_ORIG[4]` (165,793,345,853)/`[5]` (375,793,555,853) | `datah_207`(确定蓝)/`datah_209`(取消灰，★ 2026-12-08 原版实测) | `blit_9slice(确定=BtnNormal/取消=BtnGray)` |

交互：4 开关切换 cfg[i]；确定=持久化+回 Menu；取消/面板外=回滚快照+回 Menu。

### 4.7 Settings 声音设置（`popup_settings`）

| 元素 | 几何 | 出处 | 渲染 |
|---|---|---|---|
| 面板 | `SETTINGS_PANEL_ORIG` (135,445,450,390) | `datah_001` | `popup_shell` |
| Title"声音设置" | `text_rows(SoundText)` 行0，cx=382，y=475，220×40（黑字） | S4（`with_color` 黑） | `text_rows` |
| 静音模式: | 行1，cx=245，y=550，150×40 | S4 | `text_rows` |
| 按键声音: | 行2，cx=245，y=625 | S4 | `text_rows` |
| 音量: | 行3，cx=212，y=700 | S4 | `text_rows` |
| 静音开关 | `SETTINGS_BTNS_ORIG[0]` (355,520,555,580) | btn.cfg | `draw_toggle(sound_on)` |
| 按键声音开关 | `[1]` (355,595,555,655) | btn.cfg | `draw_toggle(btn_sound_on)` |
| 音量滑轨 | `[2]` (255,677,562,725) | slider.cfg（渲染=datah_241 蓝胶囊轨道 + datah_244 白圆滑块，★ 2026-12-08 终审） | `draw_slider(volume)` |
| 确定 | `DLG::OK_001` 行3，cx=255，y=780 | S4 | `dlg_label` |
| 取消 | `DLG::CANCEL_001` 行4，cx=465，y=780 | S4 | `dlg_label` |
| 确定/取消皮肤 | `[3]` (165,750,345,810)/`[4]` (375,750,555,810) | datah_207(确定蓝)/datah_209(取消灰，★ 原版实测) | `blit_9slice(确定=BtnNormal/取消=BtnGray)` |

交互：开关/滑轨调设置；确定=持久化（`sfx_sound_load/save`，g_files_dir）；取消/面板外=回滚+回 Menu。

### 4.8 ExitConfirm 退出确认（`popup_exitconfirm`）

| 元素 | 几何 | 出处 | 渲染 |
|---|---|---|---|
| 面板 | datah_025（450×220 居中） | `datah_025` | `popup_shell` |
| 问句 | `text_rows(ExitText)` 行0（真的要退出吗？/您真的要悔棋吗？/您真的要认输吗？），cx=360，y=593，320×46 | S4 | `text_rows` |
| 确定 | `DLG::OK_001` 行3，cx=255，y=688 | S4 | `dlg_label` |
| 取消 | `DLG::CANCEL_001` 行4，cx=465，y=688 | S4 | `dlg_label` |

问句内容随入口（退出/悔棋/认输）：`popup_exitconfirm` 由调用方传不同行/文案。交互：确定→执行动作；取消→关闭回 Game。

### 4.9 Replay 复盘（`popup_replay`）

| 元素 | 几何 | 出处 | 渲染 |
|---|---|---|---|
| 棋盘历史局面 | 与 Game 同棋盘+棋子（`board`） | datah_187/183 | 画（**无当前局动画反馈**：MOVE_ANIM/FX/selected 抑制，判据 `replay_screen_suppresses_anim_feedback`） |
| 回放控制条 | 5×Button 84×60 + 标签（菜单/回退/前进/跳转/返回） | **datah_107**（BackDlg image="" 无底）+ StyleSet Button | `popup_replay` 蓝渐变 9patch + 原版字体 |
| 回放进度条 | 460×88 面板 + CurMov 步数 + Move 滑轨 | **datah_111**（popup.cfg 深色） | `popup_replay` 深色面板 + `draw_slider`；触摸点哪跳哪（`slider_vol_from_x`） |

### 4.10 Stats 战况统计（`popup_stats`）

| 元素 | 几何 | 出处 | 渲染 |
|---|---|---|---|
| 面板 | (150,450,420,380) | `datah_050`（420×380） | `popup_shell` |
| Title"对局信息" | `DLG::STATS_TITLE` 行24，cx=360，y=473，30px | S4 | `dlg_label` |
| 蓝方/红方/步数/回合标签 | `text_rows(GameInfoText)` 行1/2/3/4，cx=300，y=560/620/680/718，150×46 | S4 | `text_rows` |
| 数值 | 标签右侧 x≈410，`render_string` 原版字体 30px | 原版字体 data_029（替代 7 段自绘） | `blit_rgba` |
| 复盘/删除/返回按钮 | (175,745,285,805)/(305,745,415,805)/(435,745,545,805) | datah_207 | `blit_9slice(BtnNormal)` |
| 按钮文字 | `DLG::REPLAY` 行25 / `DELETE` 行26 / `BACK` 行27，cx=230/360/490，y=775，30px | S4 | `dlg_label` |

数值定义：蓝方=Move+Eat、红方=Bomb+Dead、步数=total、回合=Flip。Info 数值框背景（`INFO_BOX_BG` 自绘）**已删**（无原版出处）。交互：复盘→Replay；删除→删档确认；返回→IngameMenu。

### 4.11 Login 登录（诚实边界，无 Screen 变体）

| 项 | 值 |
|---|---|
| 出处 | `datah_038`（432×285 居中，Δ=0，P1 登录弹窗对齐） |
| 状态 | **非顶层 Screen**（`Screen` 枚举仅 10 变体，无 Login）；datah_038 XML 对齐已做，**无渲染实现**（诚实边界） |
| 语义 | 游客 = 本地单机唯一真生效路径（`g_vs_ai=0` 两人热座开局）；登录/注册 → 诚实边界对话框 + 回主菜单 |
| 入口 | datah_072 联机方式弹窗"个人资料"（jq.login 旧 C 版钩子已文档过期，AGENTS.md 核销） |

> 诚实边界：账号系统/登录注册服务器协议未逆向；输入框简化为占位标签。不参与 10 屏态渲染。

---

## 5. 文字渲染（原版字体，ROUND_59 定案）

| 项 | 值 | 出处 |
|---|---|---|
| 字体 | `data_font_all.ttf`（1,578,092B）= SPAK **data_029**，`data_font_mb`=data_030 / `data_font_sb`=data_031，均**逐字节一致**（cmp 实锤） | 原版字体，S4 |
| 光栅化 | `asset::text::render_string`（ab_glyph，OnceLock 缓存字体解析，缩放 k=font_px/units_per_em） | 运行时 |
| 图集 | `TextAtlasKind`（7 种：DlgBatch 28 行/Difficulty 6/GameSet 9/NewGame 7/Exit 5/Sound 4/GameInfo 8），行高 40/46，字号 30/38 | 原版 datah XML `text=` + 原版字号实测 |
| 行号契约 | `dlg_rows`（OK_001=(3,75,36)/CANCEL_001=(4,74,37)/OK_012=(9,76,37)/CANCEL_012=(10,76,37)/LAYOUT=(12,75,37)/FLIP=(11,75,37)/STATS_TITLE=(24,150,37)/REPLAY=(25,74,37)/DELETE=(26,76,37)/BACK=(27,74,37)/INGAME_MENU_8=[13-20]） | 原版图集行（gen_forward_text_atlas 裁剪后新行序） |
| 对齐 | `Align::{Left,Center,Right}` 逐行（sound=标题居中+标签左；newgame=标题居中+标签右；gameset=标签右；其余居中） | 原版 datah align= 同源 |
| 数值 | `render_string(v.to_string())` → `blit_rgba` | 原版字体 |
| 开关状态字 | `draw_toggle` 内 `render_string("开"/"关", 22)` | 原版 datah_012 text= |

> 禁止自烘焙文字 PNG（`*_text_atlas.png`）回流——判据 `text_rendered_from_original_font_not_selfbaked`（突变引用 PNG → FAIL）。

---

## 6. 出处溯源（摘要，机械门禁见 ui_source_check.py）

| 出处类 | 定义 | 证明 |
|---|---|---|
| S1 原版 XML | datah_XXX.bin GBK 解码（控件 rect/text/style 逐条） | P1 |
| S2 原版皮肤配置 | datah_XXX 切片定义（9patch 内边距）+ datam_088 StyleSet | P3 |
| S3 原版位图 | datax/datah/datam PNG（SPAK 解包） | P2 采样 / P5 设备 |
| S4 原版字体/文字 | data_029 字体 + datah XML text= | P1 / cmp 字节级 |
| S5 正向自绘 | 无原版出处（**必须标诚实边界**） | — |

> 逐元素完整矩阵见 `UI_SOURCE_TRACE.md` §1/§2/§3；诚实边界见 §9 与 `UI_SOURCE_TRACE.md` §4。

---

## 7. 交互契约（jni/touch.rs 按 Screen 分发）

| Screen | 命中 | 行为 |
|---|---|---|
| Menu | MENU_BTN_HUMAN/TWOPLAYER/NET/LOCAL/FOUR/HOUSE | 人机→Difficulty；两人→NewGame；联网/联机/四国→诚实边界；房子→无 |
| Game | ☰/↩（R35）、cell_from_base | ☰→IngameMenu；↩→返回；走子/吃子/翻棋（`can_move`/`can_flip` 回合校验） |
| IngameMenu | INGAME_BTNS[8] | 8 项分发（悔棋 pop / 电脑变着 / 功能设置→Settings / 战况统计→Stats / 退出→ExitConfirm） |
| Difficulty | DIFF_BTNS_ORIG[8] | 开新局（level×mode）→Game；面板外→Menu |
| NewGame | NEWGAME_BTNS_ORIG[4] | Lay/Show 切换；确定→Game；取消/面板外→Menu |
| GameSet/Settings | 开关/滑轨/确定/取消 | 切换 cfg / 持久化 / 回滚快照 |
| ExitConfirm | 确定/取消 | 执行动作 / 关闭 |
| Stats | 复盘/删除/返回 | →Replay / 删档 / →IngameMenu |
| Replay | 面板外 | →IngameMenu |

> 命中几何与渲染几何**同一常量**（§0 唯一真值）。BACK 键：Game→ExitConfirm、弹窗→关闭、Menu→不退出。

---

## 8. 验证判据（突变可杀伤，不挂"截图非黑%"）

| 判据 | 锁什么 | 突变验证 |
|---|---|---|
| `text_rendered_from_original_font_not_selfbaked` | 文字必须存在 + 禁自烘焙 PNG 回流 + draw_number/自绘令牌仍禁 | 删文字调用/引用 PNG→FAIL |
| `text_rasterizer_tests`（5 条） | 原版字体尺寸/中文光栅化/图集行布局/7 图集有像素/行号契约 | 改字号/行号→FAIL |
| `popup_shell_draws_dark_panel` | popup.cfg 弹窗（☰菜单/难度）深炭灰半透明主体已恢复（popup.cfg data_114 + orig_ingame_menu 颜色代数 α0.786） | 删深炭灰填充/改不透明→FAIL |
| `popup_shell_draws_dialog_light_panel` | dlg.cfg Dialog 弹窗（settings/gameset/newgame/exit/stats）浅灰渐变主体（StyleSet Dialog→dlg.cfg→dlg.png 237→184） | 改深色/米色→FAIL |
| `popup_replay_draws_control_bar_from_datah107` | 复盘控制条按 datah_107 渲染（5 按钮 + 标签） | 删渲染→FAIL |
| `replay_screen_suppresses_anim_feedback` | Replay 屏抑制当前局动画 | 删抑制→FAIL |
| `ingamemenu_keeps_original_icon_bitmaps` | ☰ 图标位图必须保留（防过度删除） | 删图标→FAIL |
| `ingamemenu_has_original_panel_background` | ☰ 深色面板底已恢复（orig_ingame_menu 实锤） | 删 t.dim→FAIL |
| `settings_cancel_is_blue` / `gameset_cancel_is_blue` | 取消=灰（原版实测 (160,160,160)） | 改蓝→FAIL |
| `gameset_toggle_reflects_cfg_state` / `settings_toggle_skin_reflects_state` | 开关反映 cfg 状态 | 恒开→FAIL |
| `slider_uses_token_colors` | 滑轨 = 原版平坦灰 (130,130,141) + 电平白字 | 改蓝胶囊/白圆→FAIL |
| `ingame_menu_icon_geometry_self_consistent` | 图标几何集中表（无裸魔数） | 改魔数→FAIL |
| `menu_compose_tests` | 主菜单元素（背景/2 大/3 小/房子） | 删元素→FAIL |

> 机器门禁：`ui_source_check.py`（资源引用/屏幕出处/皮肤图集出处/诚实边界登记，Check A-H）+ `forward_purity_check.py` + `reverse_purity_check.py`。设备验证：`rust_all.sh --device`（G5 五判据）+ `e2e_touch_check.sh` + `game_dev_pipeline.sh G0-G7`。

---

## 9. 诚实边界（无原版出处，不伪装）

| 元素 | 状态 | 依据 |
|---|---|---|
| 弹窗面板浅灰渐变主体 | **已启用**（StyleSet Dialog→dlg.cfg→dlg.png（datah_216）体渐变 237→184，2026-12-08 深夜终审；旧"深炭灰"系已作废 sound.png 推断） | UI_SOURCE_TRACE §4.5 |
| Info 数值框背景（INFO_BOX_BG） | **已删**（自绘半透明深色） | §4.3 |
| 复盘回放控制条 | **已按 datah_107 恢复**（2026-12-09） | §4.4 |
| ☰ 菜单深色面板底 | **已恢复**（orig_ingame_menu 截图实锤 + P2 采样，2026-12-08） | §4.6 |
| draw_number（7 段数字） | **已删**（无原版出处；数值改用原版字体） | §4.3 |
| icon_config.png 弹窗图标 | 不画（原版 0×0 控件不渲染，44 处全 0×0 实锤） | §4.1 |
| 联网/联机/四国 | 主菜单小按钮 → 诚实边界对话框（不实现对局） | 用户口径 |
| 账号/登录服务器协议 | 游客=本地单机唯一真生效路径；登录/注册→边界对话框 | P1 登录弹窗对齐 |
| GPU `blit_rgba` | 无动态纹理通道（GPU 直出屏未验证；MuMu 回退 CPU 合成） | WGPU_RENDER_DESIGN |
| 全面屏/沉浸式 | manifest 写法新系统自动接管；真卡点 minSdk | 阶段 0-3 |

---

## 10. 文档路由

| 文件 | 职责 |
|---|---|
| **UI_COMPLETE_PLAN.md（本文件）** | 完整方案（做什么/在哪/怎么画/怎么点） |
| UI_SOURCE_TRACE.md | 出处矩阵（每元素原版一手依据）+ 判据清单 |
| UI_AUTONOMOUS_DESIGN.md | 自主设计基准 + 回合机制/动效设计参数 |
| UI_COMPARE.md | 逐项比对报告（原版参照 vs 设备截图 + 几何 Δ） |
| ui_source_check.py | 出处门禁（机械，Check A-H） |

> 单一文档原则：新增闭环事实 → 写对应单一文档，AGENTS.md 只更新路由。
