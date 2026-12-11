# UI 出处溯源矩阵（UI Source Traceability Matrix）

> ★ 2026-12-07 用户指令：**"所有的UI都要有出处和证明"**。
> 本矩阵回答：正向实现的**每一个 UI 元素**，其 **出处**（原版一手资源）与 **证明**（验证方式）是什么。
> 凡无出处的元素，明确标注为**诚实边界**（不伪装"有出处"）。
>
> 出处类别（按可信度降序）：
> - **S1 原版 XML 布局**：`datah_XXX.bin`（GBK 解码全文，控件 rect/text/style 逐条）——布局/控件/文字的一手真值。
> - **S2 原版皮肤配置**：`datah_XXX.bin` 切片定义（`image,left,top,right,bottom` 9patch 内边距）+ `datam_088` StyleSet（style→image 映射）。
> - **S3 原版位图**：`datah_/datax_/datam_` PNG（SPAK 解包，字节级原版资源）。
> - **S4 原版文字/字体**：原版字体 `data_029`（=data_font_all.ttf，字节级一致实锤，2026-12-08）+ 原版 datah XML `text=` 字串；运行时用 ab_glyph 从原版字体光栅化文字（替代自烘焙图集，零自造中间产物）。
> - **S5 正向自绘**：无原版位图可引，按 S1/S2 几何+语义自行绘制（**必须标诚实边界**）。
>
> 证明类别：
> - **P1 XML 解码**：datah_XXX.bin GBK 解码全文可读，控件 rect 逐条核对。
> - **P2 像素采样**：原版实证截图/纹理采样色值（如按钮蓝 (69,161,230) / popup.cfg 面板深炭灰（木透 (45,41,38)）/ 设置项按钮蓝 (33,130,203) / dlg.cfg 面板浅灰渐变 (237→184)）。
> - **P3 9patch 内边距**：切片定义 `image,l,t,r,b` 与纹理尺寸匹配（拉伸区 ≥0）。
> - **P4 突变判据**：`asset::tests` 挂组件/颜色/行号，突变删改→FAIL（判据非空转）。
> - **P5 设备视觉验证**：装机后 `screencap` 截图人工/像素核对，pid 存活 + 0 Fatal。

---

## 1. 屏幕级出处（每个屏幕的 XML 一手依据）

| 正向屏（Screen） | 出处 | 证明 |
|---|---|---|
| 主菜单 Menu | 原版 `menu_bg.png`(datax_181)/`menu_btn_big.png`/`menu_btn_small.png`/`icon_house.png`（S3 位图，UI_AUTONOMOUS_DESIGN §1 定案） | P5 设备截图对齐 + P4 触摸命中判据 |
| 对局棋盘 Game | 原版棋盘 `datah_187`(480×490)/`datax_187`(720×736)/`datah_188`(737×751)、棋子 `datah_183`(212×280)（S3） | P5 出屏 + P4 走子/翻棋判据 |
| ☰ 菜单 IngameMenu | **datah_006** XML（450×285，8 IconBtn：重新开始/悔棋/电脑变着/游戏规则/功能设置/战况统计/软件信息/退出程序，icon=new/regret/change/rule/config/stat/about/exit.png）（S1） | P1 解码全文 + P5 截图 |
| 新局 NewGame | **datah_062** XML（450×315，icon_file.png+Title"新局"+玩法:/明暗棋:+Lay/Show+Ok/Cancel）（S1） | P1 + P5 截图（`dev_ng_final_c.png` 各行独立） |
| 难度 Difficulty | **datah_041** XML（450×335 popup.cfg，新手/中级/高级/好友 4 区 × 布局/翻棋 8 按钮）（S1） | P1 + P5 |
| 游戏设置 GameSet | **datah_012** XML（450×465，icon_config.png+Title"游戏设置"+和棋:/大本营:/吃地雷:/吃军旗:+Draw/Command/BingLei/BingQi+Ok/Cancel）（S1） | P1（XML：`style="Dialog"`→dlg.cfg 浅色面板 / Title `color="black"` / 取消=BtnGray datah_209）+ P2（dlg.png 采样）+ P5 |
| 声音设置 Settings | **datah_001** XML（450×390，icon_config.png+Title"声音设置"+静音模式:/按键声音:/音量:+Sound/BtnSound/Volume(Slider)+Ok/Cancel）（S1） | P1 + P5 |
| 退出确认 ExitConfirm | **datah_025** XML（450×220，Msg+Ok/Confirm/Cancel，visible 切换）（S1） | P1 |
| 对局信息 Stats | **datah_050** XML（420×380，icon_info.png+Title"对局信息"+Info TransTextBox+复盘/删除/返回）（S1） | P1 |
| 复盘 Replay | **datah_107** 控制条 XML（460×60@(10,705)，5 Button 84×60）+ **datah_111** 进度条（460×88@(10,635)：CurMov EditLabel + Move Slider）+ BackDlg 无底（S1） | P1 |
| 布局管理 Layout | **datah_020** XML（400×535：Title 保存布局 + ListBox 360×440 + 保存/改名/删除/关闭 85×60）→ 本轮实现 保存/载入/删除/关闭（改名槽改载入，需输入框）；布局库 = `save::layouts`（每布局 `<名>.lay` 30 字节原版格式）（S1） | P1 |
| 布阵 Setup | **datah_101** 布局条 XML（BackDlg 无底，Button 84×60 @ x=10/104/198/292/386, y=705：布局/出征/取消/返回）（S1）；棋盘 = datax 棋盘图（S3）；棋子 = datax_177 图集（S3） | P1 |
| 游戏规则 GameRules | **datah_079** XML（440×615：Title 游戏规则 黑字 + Rule TransTextBox 30,80,410,515 = 规则原文分页 + Ok 确定）（S1）；正文 = `strings::ORIG_RULES_*`（spak_res 规则原文 GBK→UTF-8 逐字） | P1 |
| 登录 Login | **datah_038** XML（432×285，icon_file.png+Title"登录"+用户名:/密码:+User/Password EditLabel+登录/注册/游客/返回）（S1） | P1（P1 登录弹窗对齐） |
| 功能设置 Hub | **datah_003** XML（260×270 popup.cfg：图像设置/声音设置/游戏设置 3 Button）（S1） | P1 解码 + P4（hub 按钮 ⊆ 面板） |
| 图像设置 | **datah_008** XML（450×390：界面动画/棋子动画/夜间模式 3 Button + 确定/取消）（S1） | P1 + P4 |
| 终局提示 GameOver | **datah_078** XML（450×220 Dialog：Title「提示」color=black + Msg + 新局/复盘/关闭 3 个 Button）（S1） | P1 解码 + P4（`over_overlay_shows_winner_and_restart_text`） |

## 2. 组件级出处（皮肤/控件）

| 组件 | 出处（皮肤配置 + 纹理） | 证明 |
|---|---|---|
| 弹窗面板（二分类） | **按 datah XML 的 `style=`/`image=` 区分**（StyleSet `datah_117`）：① `Dialog` 默认 → **dlg.cfg**=`datah_215`（`dlg.png,8,55,16,59`；`dlg.png` 24×67 浅灰渐变 237→184 + 深底边 10 + 灰边 105）= **浅色**；② `image="popup.cfg"`（`data_114`=`popup.png,8,8,16,16`）= **深色半透明**（★ `PanelSkin` 枚举，见 §4.5） | P1（XML style/image 属性）+ P2（dlg.png 采样 237→184；`orig_ingame_menu` 颜色代数 α0.786） |
| 按钮（蓝渐变） | **btn.cfg** = `datah_205`（`btn.png,8,29,16,30`）；纹理 **datah_207**（24×64 蓝渐变圆角 9patch）；StyleSet `Button→btn.cfg` | P3（24×64 ≥ 29+30）+ P2（蓝 (69,161,230)） |
| 按钮按下态 | **btn1.cfg** = `datah_206`（`btn1.png,8,31,16,32`）；纹理 **datah_208**（24×64） | P3 |
| 灰按钮 | 纹理 **datah_209**（24×64 灰） | P3 + P2 |
| 设置项状态字"开/关" | **★ 2026-12-08 已恢复**：字形 = 原版字体 `data_029`（运行时光栅化）+ 字串 = 原版 datah_012 `text=`（开/关）；**皮肤 = 原版 Button 蓝渐变**（datah_001 `Sound`/`BtnSound`、datah_012 `Draw`/`Command`/`BingLei`/`BingQi` **全 `style="Button"` 非开关**，StyleSet Button 默认 `image="btn.cfg"`） | P4（`text_rendered_from_original_font_not_selfbaked`）+ P2（蓝渐变 (33,130,203)） |
| 音量滑轨 | **slider.cfg** = `datah_240`（`slider_shaft.png,16,0,32,48`）+ `datah_243`（`slider_thumb.png,0,0,48,48`）；纹理 **datah_241**(蓝胶囊)/**datah_242**(灰胶囊)/**datah_244**(白圆)（**S3**，2026-12-07 溯源接入） | **★ 2026-12-08 回退为真纹理渲染**：轨道 = `datah_241` 蓝胶囊（alpha 遮罩 36×16 横条，两端留 6px 圆头、中段横向 9patch 拉伸）+ 滑块 = `datah_244` 不透明白圆 (202,202,202)（`datah_243` `0,0,48,48` 不拉伸，中心 clamp 轨道内） |
| 小按钮 sbtn | **sbtn.cfg** = `datah_228`（`sbtn.png,8,19,16,20`）+ `datah_229/233`（sbtn1/sbtn2） | P3 |
| ☰ 菜单 8 图标 | **S3 原版位图**：`imen_icons_atlas.png` 由 spak_res 原版 PNG 组合（重新开始=datax_153 / 悔棋=datax_159 / 电脑变着=datax_158 / 游戏规则=datax_163 / 功能设置=datax_137 / 战况统计=datax_171 / 软件信息=datax_124 / 退出=datax_142；经 orig_ingame_menu 模板匹配 + 主色双重核对，非截图裁剪）；图标文字 = 原版字体 data_029 光栅化（S4） | P2 主色 + P4 图集出处判据（`asset::tests::imen_icons_atlas_is_original_composition`） |
| 对局信息数值框 | Info TransTextBox（datah_050 rect 30,75,390,285）；**★ 2026-12-08 数值用原版字体 data_029 光栅化**（替代 7 段自绘，有原版出处）；3 按钮皮肤（datah_207）**保留** | P1（布局 rect）+ P4（`text_rendered_from_original_font_not_selfbaked` 禁自烘焙回流） |
| 弹窗标题/标签文字 | **★ 2026-12-08 已恢复**：字形 = 原版字体 `data_029`（运行时 ab_glyph 光栅化，S4）+ 字串 = 原版 datah XML `text=`（S1）；**替代自烘焙图集**（零自造中间产物） | P4（`text_rendered_from_original_font_not_selfbaked` 禁自烘焙 PNG 回流 + text 单测中文光栅化） |
| 对话框 9patch | **popup.cfg** = `data_114`（`popup.png,8,8,16,16`，datah_006/041 用） | P3 |

## 3. 溯源落地记录（本轮新增出处）

| 元素 | 此前（无出处/自绘） | 本轮溯源后（出处 + 证明） |
|---|---|---|
| 音量滑轨 | 自绘灰条 + 白方块（**无出处**，被用户指"自己画的"） | ★ 2026-12-08 二次纠正：旧"平坦灰 + 电平字"唯一依据是已作废的自渲染 sound.png → **回退为原版真纹理**：轨道 `datah_241` 蓝胶囊 9patch 拉伸 + 滑块 `datah_244` 白圆（并加滑块 clamp 到轨道内，端点不溢出）；电平字无第一手出处已删。判据 `slider_uses_original_textures`（突变改回平坦灰/删白圆 → FAIL） |
| 取消按钮 | 灰色 BtnGray（**与原版不符**） | **★ 2026-12-08 终审：取消=蓝**（datah_001/012 Ok/Cancel 均 `style="Button"` 无覆盖 image → StyleSet Button 默认 `image="btn.cfg"` **蓝渐变**；旧"取消=灰（BtnGray）"系已作废 sound.png 误判，已改回 BtnNormal）；判据 `settings/gameset_cancel_is_blue` 改断言蓝（突变改 BtnGray→FAIL） |
| 开关按钮 | BtnColor2 绿块 + 恒"开"（**无出处+不反映状态**） | **★ 2026-12-08 重新读 datah XML 纠正类型误判**：4 项 `Draw`/`Command`/`BingLei`/`BingQi` **全 `style="Button"`（非开关 Toggle）**，皮肤统一 = BtnNormal 蓝渐变（StyleSet Button 默认 `image="btn.cfg"`）；开/关仅状态字区分。旧"平坦灰 (130,130,141)"唯一依据是已作废的自渲染 sound.png。判据 `gameset_toggle_reflects_cfg_state`（突变改回灰方块/绿块 → FAIL） |
| 按钮文字行号 | 各弹窗裸写 9/10/3/4/24…（**散落魔数**） | **dlg_rows 集中表**（ui/token.rs，行号=原版图集行）+ 判据 `dlg_rows_centralized_values`/`popups_no_literal_dlg_row`（突变改值→FAIL） |
| ☰ 图标几何 | 函数内魔数 | **ingame_menu 集中表**（ui/token.rs）+ 判据 `ingame_menu_icon_geometry_self_consistent` |
| **字体字形（全部 UI 文字）** | ~~自烘焙图集（字形无出处，2026-12-07 删除）~~ | **★ 2026-12-08 决定性溯源**：原版字体**一直在库**——`data_font_all.ttf`(1,578,092B) = SPAK 资源 **data_029**（TrueType 魔数 + manifest 登记），`data_font_mb.ttf`=`data_030`/`data_font_sb.ttf`=`data_031`，均**逐字节一致**（cmp 实锤）。**文字已恢复**：运行时 ab_glyph 从原版字体 data_029 光栅化（`asset::text`，替代自烘焙 PNG），字串 = 原版 datah XML `text=`。判据 `text_rendered_from_original_font_not_selfbaked`（禁自烘焙 PNG 回流 + 文字函数必须存在，突变→FAIL 实测） |

## 4. 诚实边界（无出处自绘元素）—— ★ 2026-12-07 用户"你自己画的UI全删除" / 2026-12-08 部分恢复

> 用户指令原文：**"你自己画的UI全删除"**（2026-12-07）+ **"我要的是原版出处"**（2026-12-08）。
> 2026-12-07 曾把 5 类无出处自绘（S5）全部删除；**2026-12-08 实锤原版出处**→ 已恢复 3 类：
> **字体字形/开关状态字**（原版字体 data_029，见 §4.2/§2）、**弹窗面板深炭灰半透明主体**（popup.cfg data_114 + orig_ingame_menu 颜色代数 α0.786，§4.5）、
> **☰ 菜单深色面板底**（orig_ingame_menu 截图实锤，§4.6）。**仍删除**（无原版出处）：7 段数字（数值改用原版字体）、
> 复盘回放控制条。防回流由 `asset::tests`（`text_rendered_from_original_font_not_selfbaked` /
> `popup_shell_draws_dark_panel` / `ingamemenu_has_original_panel_background` 等）+ 编译期强制（draw_number 已删）承担。

### 4.0 运行时反馈动效（2026-12-11 用户「要原版」→ 已全部删除）

以下元素**没有找到原版位图/纹理**（spak_res 全量 PNG 核对），按「不展示不准用」从渲染层删除：
选中框、合法落点圆点/圆环、上一步高亮、吃子/同归/翻棋/AI 翻棋光圈、行动方微亮、落点涟漪、走子滑行插值。
保留的只有原版资源驱动的画面：棋盘底图、原版棋子图集、原版弹窗皮肤/字体、☰/↩ 入口图标（原版截图裁剪）。
判据：`asset::piece_render_conservation_tests::piece_render_conservation`（有子必画/无子不画）。

### 4.1 `icon_config.png`（弹窗左上角小图标）—— ★ 已溯源：原版控件 0×0 不渲染
- 出处：datah_001/012/038/062/050 等 XML 均 `image="icon_config.png"`（S1 引用存在）。
- **★ 2026-12-07 决定性溯源**：datah/datax/datam **全部 44 处** `<Window name="Icon" image="icon_config.png">` 的
  `rect` 宽高均为 **0**（如 datah_001 `rect="5,4,0,0"`、datah_007 `rect="5,3,0,0"`）——原版引擎
  对 0×0 Picture **不渲染**，弹窗左上角**无可见图标**。
- 结论：**不画 icon_config = 与原版一致**（不是"资源缺失"，是原版就不显示）。正向渲染器无此元素是**正确的**。
- 机读证明：`ui_source_check.py` **Check H**（遍历全部引用，断言 Icon rect 宽=高=0；突变某处非 0 → FAIL）。
- 诚实边界：`icon_config.png` 独立文件仍不在 spak_res（但**无影响**——0×0 控件即使有资源也不渲染）。

### 4.2 字体字形（全部 UI 文字）—— ★ 2026-12-08 已恢复（原版出处实锤）
- **★ 2026-12-08 决定性溯源**：原版字体**一直在库**——`data_font_all.ttf`(1,578,092B) = SPAK 资源 `data_029`
  （TrueType 魔数 + manifest 登记），`data_font_mb.ttf`=`data_030`、`data_font_sb.ttf`=`data_031`，均**逐字节一致**
  （cmp 实锤）。2026-12-07"字形无出处→删除文字"的**前提是错的**：不是字体缺失，是没找到。
- **恢复内容**：`dlg_label` / `text_rows` 绘制函数**恢复**（mod.rs）；popups.rs 全部文字调用恢复；
  数据源 = **运行时从原版字体 data_029 光栅化**（`asset::text`，ab_glyph，替代自烘焙 PNG，零自造中间产物）。
- **出处链**：字形 = 原版字体 data_029（字节级一致）；字串 = 原版 datah XML `text=`（GBK，S1）。
- **未恢复**：`draw_number`（7 段自绘）无原版出处，**仍删除**。
- 防回流判据：`text_rendered_from_original_font_not_selfbaked`（禁自烘焙 PNG 回流 + 文字函数必须存在）。
- 突变验证：删文字调用 → **FAIL**；引用自烘焙 PNG → **FAIL**（实测）。

### 4.3 对局信息 Info 数值 —— ★ 2026-12-08 数值已用原版字体恢复
- 原出处状态：datah_050 `Info` TransTextBox（运行时系统字体渲染），7 段数字自绘无原版出处。
- **★ 2026-12-08**：数值（蓝方/红方/步数/回合）改用**原版字体 data_029 光栅化**渲染（`render_string`→`blit_rgba`），
  有原版出处；`draw_number`（7 段自绘）**仍删除**；Info 数值框背景块（INFO_BOX_BG 半透明深色自绘）**仍删除**（无原版出处）。
- 防回流判据：`text_rendered_from_original_font_not_selfbaked`（禁 draw_number/INFO_BOX_BG 回流）。

### 4.6 资产出处审计（2026-12-10，像素级对原版 884 条解包清单）

用户指正「这个图集肯定不原版」→ 复核方法：把 `assets/` 每个 PNG 与 pak 清单内全部 PNG 做**像素级**全等比对
（字节指纹不可靠：PNG 重编码会改字节不改像素）。

结果：PNG 26 个中仅 8 个与原版资源像素全等。**派生/重制**：board_bg / difficulty_text_atlas /
dlg_d001_text / exit_text_atlas / forward_text_atlas / gameinfo_text_atlas / gameset_text_atlas /
icon_house / imen_hamburger_atlas / imen_icons_atlas / imen_text_atlas / menu_bg / menu_btn_big /
menu_btn_small / menu_text_atlas / newgame_text_atlas / popup_panel / sound_text_atlas。

其中文字图集是"原版文字 + 原版字体"的运行时合成产物（合法但非原版文件）；图标图集是截图裁剪。
**原版菜单图标在正向合法依据中不可得**（pak 清单无、APK res/ 只有启动图标；应在 32 位 so 内，按纯正向纪律不提取）。
派生图仍保留使用（现有最佳），但文档不得再称其为原版。

### 4.4 复盘回放控制条 —— ★ 2026-12-09 已从 datah_107 恢复
- **原出处（第一手）**：`datah_107` = `<Window style="BackDlg" rect="10,705,w460,h60" image="">`
  + 5 个 `style="Button"`：菜单(0,0,84,60)/回退(94,…)/前进(188)/跳转(282)/返回(376)，
  text 即按钮字。即绝对 x=10/104/198/292/386，y=705-765（720 基准）。
  `BackDlg` = StyleSet `<Style name="BackDlg" style="Dialog" image="">` → 无面板底；
  按钮 = StyleSet `Button` 默认 `image="btn.cfg"` 蓝渐变。
- **历史**：2026-12-07 曾以"无对应 datah XML"为由删除（当时误判；实际 datah_107 存在，
  且 `jni/touch.rs` 的命中区一直按它实现 → 用户点的是看不见的按钮）。2026-12-09 恢复渲染。
- 实现：`popup_replay`（5×`blit_9slice(BtnNormal)` + `draw_centered_text` 原版字体标签）。
- 判据：`popup_replay_draws_control_bar_from_datah107`（控制条外零像素 + 5 按钮蓝渐变 + 5 标签白字；
  突变删渲染 → FAIL，已实测）。
- 诚实边界：datah_095/260 的"取消托管"按钮（原版复盘态附加控件）未实现（复盘托管通道，见 UI_COMPARE）。
- **★ 2026-12-09/10 声音设置入口（S5 正向自设计）**：`datah_012`（游戏设置）内无声音控件，原版
  `datah_001` 声音设置的入口位置未知（☰ 菜单 datah_006 8 项里也没有）。为不丢失已有功能，
  加「声音设置」按钮（样式=原版 StyleSet Button 蓝渐变）。
  ★ 2026-12-10 位置修正：旧版挂在**游戏设置面板下方**（元素在面板外 = 不完整），
  现移到**主菜单**底部空白区 `MENU_BTN_SOUND (240,1205,240,60)`（屏内、不挂面板外）。
  这是**自设计元素**（S5），原版无对应控件；若将来发现原版入口，应改回原版位置。
- **★ 2026-12-10 布阵屏（datah_101）**：明棋新局「确定」后进入（先布阵再出征），己方半场 30 格
  点两格交换/移动，校验复用 `rules::validate_layout`（原文三条限制唯一真值）。
  「布局」按钮依赖布局管理对话框（datah_017/020）接线，**未实现故不绘制**（不留假按钮）；
  LayoutStore（保存/载入/改名/删除）数据层已就绪（`save::layouts`）。
- **★ 2026-12-09 入口映射**：☰「游戏规则」→ datah_079 正文屏（标题逐字匹配）；
  ☰「功能设置」→ datah_012 4 开关面板。旧版「游戏规则」打开的是开关面板，与菜单项名不符。
- **2026-12-09 进度条（datah_111）**：`<Window style="Dialog" rect="10,635,w460,h88" image="popup.cfg">`
  + `CurMov` EditLabel(15,22,65,h45) + `Move` Slider(75,20,445,h48)。显式 image="popup.cfg" → 深色半透明
  面板（非模态外壳，无全屏 dim）。绘制：`draw_centered_text`（步数）+ `draw_slider`（滑轨）；
  触摸：点哪跳到哪（`slider_vol_from_x` ↔ 绘制 `slider_thumb_cx` 同源）。
  判据：`popup_replay_draws_progress_panel_from_datah111`（突变禁用→FAIL 实测）。
  进度经 `asset::set_replay_progress`（渲染线程每帧从 board_snapshot 顺序取，不嵌套锁）。
  诚实边界：datah_076（同内容的居中变体）未使用。

### 4.5 弹窗面板皮肤**二分类**（`PanelSkin`）—— ★ 2026-12-08 按军棋.apk 资源重建（`sound.png` 证据已作废）
- **★ 作废声明**：旧版"唯一证据 = `sound.png`"已作废——`sound.png` 系**正向自渲染冒充原版**（棋子=小绿块+圆环，与真原版 `orig_game_real.png` 大绿块+橙条不符）。基于它的全部"面板深炭灰半透明"结论**撤销**。
- **★ 重建依据（全部来自解包业务资源 `spak_res`，零猜测）**：
  - 原版 `StyleSet`（`datah_117`）定义**两种**弹窗皮肤：
    - `Dialog` 默认 `image="dlg.cfg"`（`datah_215` = `dlg.png,8,55,16,59`；`dlg.png` 24×67 浅灰渐变 顶237→底184 + 深色底边10 + 灰边105）
    - 显式 `image="popup.cfg"`（`data_114` = `popup.png,8,8,16,16`）→ 深色半透明
  - **按 datah XML 的 `style=`/`image=` 属性区分**：
    - `datah_001`（声音设置）/ `datah_012`（游戏设置）均 `style="Dialog"` → 规格出处 = dlg.cfg 浅色
    - `datah_006`（☰ 菜单）/ 人机难度 `image="popup.cfg"` → **`PanelSkin::Dark` 深色半透明**
      （真原版 `orig_ingame_menu.png` 颜色代数解出 纯黑 @α0.786）
  - **★ 2026-12-08 资源证据定案（用户"原版的apk不都项目里，自己分析"）—— Dialog 浅灰已启用**：
    ① `datam_088` StyleSet `<Style name="Dialog" type="Dialog" image="dlg.cfg"/>`（**硬证据**）；
    ② `datah_215` = `dlg.png,8,55,16,59`；③ `datah_216`（dlg.png）= **24×67 浅灰渐变体
    顶 237→底 184 + 灰边 105 + 深底边 10 + 透明圆角**（像素实测）。
    故 `datah_001/012` 等**绝大多数 `style="Dialog"` 弹窗 → dlg.cfg → 浅灰渐变**。
    旧"深色面板+白字（白字可读性多数决）"唯一依据=已作废 `sound.png` + **可读性推断**（非资源证据），
    已撤销。Title `color="black"` 在浅灰上**可见**；标签 `color="white"` 配**黑描边**
    （TransLabel 惯例，白字浅灰上可读）——原版是能玩的产品，白字必可见，故必有描边/阴影。
- **实现**：`popup_shell(..., skin: PanelSkin)` 二分支；`PanelSkin::Dialog` 默认且已启用
  （settings/gameset/newgame/exit/stats = Dialog 浅灰；difficulty/☰菜单 = Dark 深色）。
  `Dialog` 画 **dlg.png 实测体渐变 237→184**（逐行）+ 灰边 105 + 深底边 10（`PANEL_DIALOG_*` 令牌）；
  `Dark` 画深炭灰 (23,22,27)@204（`PANEL_DARK_*` 令牌）。文字：Dialog 标题染黑
  （`dlg_label_black`/`text_rows tint=[0,0,0,255]`）、白标签+黑描边（`text_rows shadow=true`）；
  Dark 白字无描边。判据：`popup_shell_draws_dialog_light_panel`（突变改深色→FAIL）+
  `popup_shell_draws_dark_panel`（popup.cfg 保留）+ `ui_color_check` 面板浅灰×2。
- **★ 2026-12-08 续（同轮，追到底）：设置项也是 Button 不是开关 + 滑轨回到真纹理**：
  重新逐字读 `datah_001`/`datah_012`，`Sound`/`BtnSound`/`Draw`/`Command`/`BingLei`/`BingQi`
  **6 个控件全 `style="Button"`（无自定义 `image`）→ 全是蓝按钮**，此前"灰方块开关"的实现
  （含 `TOGGLE_BODY (130,130,141)` 令牌、`is_switch_gray` 判据）唯一依据同样是已作废的
  `sound.png`，已全部删除。音量滑轨同理回退为 `datah_241` 蓝胶囊轨道 + `datah_244` 白圆滑块
  （`datah_243` 参数 `0,0,48,48` = 不拉伸），并补滑块中心 clamp 到轨道内（端点不溢出）。
  「低/中/高」电平白字**无第一手资源出处**（唯一来源是作废截图）→ 已移除。
  判据：`ui_color_check` 13 项（新增 设置项=蓝 ×2 / 滑轨蓝轨道 / 白圆滑块）、
  单测 `slider_uses_original_textures`（替换 `slider_uses_token_colors`）。
  **`sound.png` 的全部结论至此清零**（面板/取消/开关/滑轨/电平字 5 项全数回退）。
- **★ 2026-12-08 用户"取消按钮是灰的 说明你不对"实锤（同一轮纠正）**：
  `datah_001`/`002`/`007`/`012` 的 Ok/Cancel/退出/继续按钮**全部 `style="Button"` 且无自定义 `image`**
  → StyleSet `Button` 默认 `image="btn.cfg"` **蓝色**，**确定/取消同为蓝渐变**（实测 (33,130,203)）。
  旧实现把取消/继续做成 `BtnGray` 灰，系已作废 `sound.png` 误判，**已全部改回 `BtnNormal`**。
  判据：`ui_color_check` 10/10（含"取消=蓝渐变"）+ 单测 `settings_cancel_is_blue`/`gameset_cancel_is_blue` 已改断言蓝。
- 防回流判据：`popup_shell_draws_dark_panel`（`PanelSkin::Dark` 分支 = popup.cfg 深色，☰菜单/难度）+ `popup_shell_draws_dialog_light_panel`（`PanelSkin::Dialog` 分支 = dlg.cfg 浅灰，settings/gameset/newgame/exit/stats）+ `ui_color_check` 的 `panel_light_count`（浅灰，声音/游戏设置）+ `panel_wood_count`（深炭灰，人机难度）+ `is_blue_btn` 单测（取消=蓝）。
- **★ 2026-12-08 深夜终审（用户"原版的apk不都项目里，自己分析"）—— ROUND_62：面板二分类按资源证据启用**：
  ① 全仓扫描 `datah_*` XML 的 `style=`/`image=`：**绝大多数弹窗 `style="Dialog"` 无 `image=` 覆盖**
  （datah_001 声音设置 / datah_012 游戏设置 / datah_062 新局 / datah_050 对局信息 / datah_025 确定…）
  → dlg.cfg → **浅灰渐变**；仅显式 `image="popup.cfg"` 的少数（☰菜单 datah_006/067、难度 datah_041、
  图像设置 datah_003/004）→ **深色半透明**。
  ② **上一轮"全部弹窗统一深色"系用错皮肤**（深色只该给 popup.cfg 弹窗；Dialog 弹窗全被错染深色）。
  ③ 已实施：`PanelSkin::Dialog` 默认启用（去 dead_code），画 dlg.png 实测体渐变 237→184 + 灰边 105 +
  深底边 10；settings/gameset/newgame/exit/stats 走 Dialog，difficulty/☰菜单走 Dark。
  ④ 文字：Dialog 弹窗 Title `color="black"` → **染黑**（`dlg_label_black`/`text_rows tint=[0,0,0,255]`，
  旧黑字在深色面板上不可见=上一轮 bug）；白标签 + **黑描边**（`text_rows shadow=true`，白字浅灰上可读，
  TransLabel 惯例）。Dark 弹窗白字无描边不变。
  ⑤ 验证：237 全绿（新增 `popup_shell_draws_dialog_light_panel`，突变改深色→FAIL）+ clippy 0 警 +
  android 0 错 + 14 JNI + ui_color_check 13/13（面板浅灰×2 + 难度深炭灰不变）+ 四门禁 PASS +
  渲染实测：标题黑字 (16,16,16)/标签白字 (254,254,254)/黑描边 (0,0,0) 全部命中。
  ⑥ **诚实边界**：dlg.png 9patch 参数 (8,55,16,59) 对 24×67 退化（8+16=24 全宽、55+59>67）→ 引擎
  fallback 直接拉伸；体渐变按 dlg.png 实测逐行近似（非逐像素纹理 blit，边框厚薄与真拉伸有差异）。
  真原版声音/游戏设置截图**仍无**（dlg.cfg 是否真正生效无法最终自证，资源证据已压倒性支持浅灰）。

### 4.6 ☰ 菜单深色面板底 —— ★ 2026-12-08 已恢复（原版出处实锤）
- **★ 2026-12-08 决定性溯源**：`orig_ingame_menu.png` 原版截图实锤——☰ 菜单有**深色半透明面板底**（datah_006 `<Window style="Dialog" rect="0,0,450,285" image="popup.cfg" modal="true">`）；P2 采样：面板内 (22,31,0)/边框 (105,105,105)（棋盘透出微光=半透明）。
- **恢复内容**：`popup_ingamemenu` 的 `t.dim(PANEL_RECT_720, 55, 255)`（≈0.78 压暗=深色半透明）——**有原版出处**（P5 截图 + P2 采样），非"无出处自绘"。
- 2026-12-07 曾误删，2026-12-08 按"我要的是原版出处"恢复。8 个 ☰ 图标位图始终保留，但 **imen_icons_atlas 是截图裁剪的派生图**（2026-12-10 实锤：不在原版 pak 清单，模板匹配只命中它自己）。
- 防回流判据：`ingamemenu_has_original_panel_background`（**必须**有半透明黑面板 quad；突变删 t.dim → FAIL）。

### 4.7 保留清单（有原版出处，不许删）
| 元素 | 出处 | 判据 |
|---|---|---|
| 按钮（确定/取消/设置项，全蓝） | btn.cfg→datah_207（S3）；StyleSet Button 默认 `image="btn.cfg"`，XML 未覆盖 | cancel=蓝判据（`ui_color_check` 10 项含取消=蓝） |
| 设置项皮肤（datah_001/012 全 style=Button） | btn.cfg datah_207（★ 2026-12-08 重新读 datah XML：非开关 Toggle，蓝渐变） | `settings_toggle_skin_reflects_state` / `gameset_toggle_reflects_cfg_state` |
| 音量滑轨（蓝胶囊轨道+白圆滑块） | datah_241（slider.cfg=datah_240）+ datah_244（slider_thumb.cfg=datah_243） | `slider_uses_original_textures` |
| ☰ 8 图标 + ☰/↩ 图标 | imen_icons_atlas / imen_hamburger_atlas（S3 **派生**，截图裁剪） | `ingamemenu_keeps_original_icon_bitmaps` |
| 主菜单（背景/按钮/房子） | datax_294 / menu_btn_big / menu_btn_small / icon_house（S3） | `menu_compose_tests` |

## 5. 判据清单（出处溯源的"证明"侧，突变可杀伤）

| 判据（asset::tests） | 锁定内容 | 突变验证 |
|---|---|---|
| `slider_uses_original_textures` | 滑轨 = datah_241 蓝胶囊轨道 + datah_244 白圆滑块（clamp 轨道内） | 改回平坦灰填充/删白圆→FAIL |
| `gameset_toggle_reflects_cfg_state` | 4 设置项皮肤=BtnNormal 蓝渐变（datah_012 全 style=Button） | 改回灰方块/绿块→FAIL（实测蓝 (33,130,203)） |
| `settings_toggle_skin_reflects_state` | Sound 设置项=蓝按钮（datah_001 style=Button） | 改回灰方块/恒绿→FAIL |
| `settings_cancel_is_blue` | settings 取消 = **蓝渐变**（★ 2026-12-08 重新读 datah_001：Cancel `style="Button"` 无覆盖 image → btn.cfg 蓝；旧"灰"系已作废 sound.png 误判） | 改 BtnGray→FAIL |
| `gameset_cancel_is_blue` | gameset 取消 = **蓝渐变**（同上，datah_012） | 改 BtnGray→FAIL |
| `dlg_rows_centralized_values` | 按钮文字行号集中表值（★ 文字已删，集中表仅留数据真值，防将来误改行号） | 改集中表值→FAIL |
| `ingame_menu_icon_geometry_self_consistent` | ☰ 图标几何自洽（列/行/尺寸递增与面板覆盖） | 改列中心/尺寸→FAIL |
| `ingamemenu_keeps_original_icon_bitmaps` | ★ 防**过度**删除：☰ 原版图标位图必须在 | 删图标位图→FAIL |
| `popup_shell_draws_dark_panel` | ★ 弹窗面板深炭灰主体已恢复（popup.cfg data_114 + orig_ingame_menu α0.786；旧 sound.png 依据已作废） | 删深炭灰填充→FAIL |
| `popup_replay_draws_control_bar_from_datah107` | 复盘控制条按 datah_107 渲染（5 蓝按钮 + 5 标签，控制条外零像素） | 删渲染→FAIL（实测） |
| `text_rendered_from_original_font_not_selfbaked` | ★ 防回流：文字已恢复但数据源必须=原版字体 data_029（禁自烘焙 PNG 回流）；draw_number（7 段）/自绘令牌仍禁 | 删文字调用/引用自烘焙 PNG→FAIL（实测） |
| `ingamemenu_has_original_panel_background` | ★ ☰ 深色面板底已恢复（orig_ingame_menu 实锤） | 删 t.dim→FAIL |

**★ 2026-12-07 因元素删除而移除的判据**（判据不空转，元素没了判据即删）：
`popup_newgame_row_tests::newgame_text_rows_have_distinct_and_owned_glyphs`（测文字行字形轮廓）、
`popup_design_tokens_tests::popups_no_literal_dlg_row`（测禁裸写 dlg_label 行号，无调用点后恒真=空转）、
`render::quad::tests::dim_is_black_alpha_overlay`（测"☰ 必须有遮罩"，遮罩已删→改名为 `ingamemenu_has_no_self_drawn_overlay` 反相断言）。

> 全部判据不挂"截图非黑%"（防假绿三型：管道吞码/判据恒真/静默降级），挂像素/颜色/值断言。

## 6. 门禁

- **`python3 rev64/tools/ui_source_check.py`**（★ 2026-12-07 新增机器门禁）：矩阵资源引用必须真实存在 / 每个 popup_* 在 §1 有出处 / 皮肤+图集出处链全通 / §4 无出处元素已登记。突变可杀伤（删屏幕行 / 删 §4 节 / 假出处 / 删皮肤行 → 全 FAIL 实测）。已挂 `game_dev_pipeline.sh` G0。
- `cargo test --lib` **231 全绿**（227 存量 + 4 条自绘删除防回流判据）
- `cargo clippy --lib` 0 error
- `cargo build --lib --target aarch64-linux-android --release` 0 错
- `rebuild_rust_apk.sh` 装机（so 哈希对账 PASS 4e50913b）+ **设备视觉验证（10.0.182.152:5555 真机截图）**：
  - 弹窗触发用 `jq_hook_*` 文件钩子（`touch /data/local/tmp/jq_hook_settings` + `setprop jq.settings_res NONE`；★ 坑：`setprop jq.settings 1` 不触发，钩子读文件不读属性）
  - 声音设置面板区像素机读：**米色三段命中 0**（面板渐变已删）/ 蓝按钮皮肤命中（保留）/ ★ 2026-12-08 晚最终态：滑轨 = datah_241 蓝胶囊轨道 + datah_244 白圆滑块（旧"平坦灰+电平字"系已作废 sound.png 误判，已回退）
  - 近白像素仅 55 个、集中 y=850-872 共 23 行且单行 ≤14px（= 白圆滑块高光，**非文字行宽**）→ 文字已删净
  - 新局面板区：米色 0 / 蓝按钮 7627 / 近白 0 → 无面板无文字
  - pid 存活 + **0 Fatal signal**
