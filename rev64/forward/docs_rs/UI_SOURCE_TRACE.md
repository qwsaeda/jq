# UI 出处溯源矩阵（UI Source Traceability Matrix）

> ★ 2026-12-07 用户指令：**"所有的UI都要有出处和证明"**。
> 本矩阵回答：正向实现的**每一个 UI 元素**，其 **出处**（原版一手资源）与 **证明**（验证方式）是什么。
> 凡无出处的元素，明确标注为**诚实边界**（不伪装"有出处"）。
>
> 出处类别（按可信度降序）：
> - **S1 原版 XML 布局**：`datah_XXX.bin`（GBK 解码全文，控件 rect/text/style 逐条）——布局/控件/文字的一手真值。
> - **S2 原版皮肤配置**：`datah_XXX.bin` 切片定义（`image,left,top,right,bottom` 9patch 内边距）+ `datam_088` StyleSet（style→image 映射）。
> - **S3 原版位图**：`datah_/datax_/datam_` PNG（SPAK 解包，字节级原版资源）。
> - **S4 原版文字图集**：`forward_text_atlas/gameset_text_atlas/sound_text_atlas/...`（从原版字体烘焙，行号对应原版图集行）。
> - **S5 正向自绘**：无原版位图可引，按 S1/S2 几何+语义自行绘制（**必须标诚实边界**）。
>
> 证明类别：
> - **P1 XML 解码**：datah_XXX.bin GBK 解码全文可读，控件 rect 逐条核对。
> - **P2 像素采样**：原版实证截图（datah_012 `orig_settings_zoom.png`）采样色值（如按钮蓝 (69,161,230) 双蓝）。
> - **P3 9patch 内边距**：切片定义 `image,l,t,r,b` 与纹理尺寸匹配（拉伸区 ≥0）。
> - **P4 突变判据**：`asset::tests` 挂组件/颜色/行号，突变删改→FAIL（判据非空转）。
> - **P5 设备视觉验证**：装机后 `screencap` 截图人工/像素核对，pid 存活 + 0 Fatal。

---

## 1. 屏幕级出处（每个屏幕的 XML 一手依据）

| 正向屏（Screen） | 出处 | 证明 |
|---|---|---|
| 主菜单 Menu | 原版 `menu_bg.png`(datax_294)/`menu_btn_big.png`/`menu_btn_small.png`/`icon_house.png`（S3 位图，UI_AUTONOMOUS_DESIGN §1 定案） | P5 设备截图对齐 + P4 触摸命中判据 |
| 对局棋盘 Game | 原版棋盘 `datah_187`(480×490)/`datax_187`(720×736)/`datah_188`(737×751)、棋子 `datah_183`(212×280)（S3） | P5 出屏 + P4 走子/翻棋判据 |
| ☰ 菜单 IngameMenu | **datah_006** XML（450×285，8 IconBtn：重新开始/悔棋/电脑变着/游戏规则/功能设置/战况统计/软件信息/退出程序，icon=new/regret/change/rule/config/stat/about/exit.png）（S1） | P1 解码全文 + P5 截图 |
| 新局 NewGame | **datah_062** XML（450×315，icon_file.png+Title"新局"+玩法:/明暗棋:+Lay/Show+Ok/Cancel）（S1） | P1 + P5 截图（`dev_ng_final_c.png` 各行独立） |
| 难度 Difficulty | **datah_041** XML（450×335 popup.cfg，新手/中级/高级/好友 4 区 × 布局/翻棋 8 按钮）（S1） | P1 + P5 |
| 游戏设置 GameSet | **datah_012** XML（450×465，icon_config.png+Title"游戏设置"+和棋:/大本营:/吃地雷:/吃军旗:+Draw/Command/BingLei/BingQi+Ok/Cancel）（S1） | P1 + P2（orig_settings_zoom 双蓝） + P5 |
| 声音设置 Settings | **datah_001** XML（450×390，icon_config.png+Title"声音设置"+静音模式:/按键声音:/音量:+Sound/BtnSound/Volume(Slider)+Ok/Cancel）（S1） | P1 + P5 |
| 退出确认 ExitConfirm | **datah_025** XML（450×220，Msg+Ok/Confirm/Cancel，visible 切换）（S1） | P1 |
| 对局信息 Stats | **datah_050** XML（420×380，icon_info.png+Title"对局信息"+Info TransTextBox+复盘/删除/返回）（S1） | P1 |
| 复盘 Replay | datah_XXX 回放条（自绘，诚实边界见 §4.4） | — |
| 登录 Login | **datah_038** XML（432×285，icon_file.png+Title"登录"+用户名:/密码:+User/Password EditLabel+登录/注册/游客/返回）（S1） | P1（P1 登录弹窗对齐） |

## 2. 组件级出处（皮肤/控件）

| 组件 | 出处（皮肤配置 + 纹理） | 证明 |
|---|---|---|
| 弹窗面板（米色） | **dlg.cfg** = `datah_215`（`dlg.png,8,55,16,59` 9patch 内边距）；StyleSet datam_088 `Dialog→dlg.cfg`；面板米色渐变（引擎绘制，色值采样原版 (207,180,133)） | P2 采样 (187,167,131)/(207,180,133) + P3 |
| 按钮（蓝渐变） | **btn.cfg** = `datah_205`（`btn.png,8,29,16,30`）；纹理 **datah_207**（24×64 蓝渐变圆角 9patch）；StyleSet `Button→btn.cfg` | P3（24×64 ≥ 29+30）+ P2（蓝 (69,161,230)） |
| 按钮按下态 | **btn1.cfg** = `datah_206`（`btn1.png,8,31,16,32`）；纹理 **datah_208**（24×64） | P3 |
| 灰按钮 | 纹理 **datah_209**（24×64 灰） | P3 + P2 |
| 开关状态字"开/关" | gameset 图集行 5=开/6=关（**S4**，原版字体烘焙） | P1（datah_012 实证截图"开"）+ P4（toggle 判据） |
| 音量滑轨 | **slider.cfg** = `datah_240`（`slider_shaft.png,16,0,32,48`）+ `datah_243`（`slider_thumb.png,0,0,48,48`）；纹理 **datah_241**(蓝胶囊)/**datah_242**(灰胶囊)/**datah_244**(白圆)（**S3**，2026-12-07 溯源接入） | P3（48×48 拉伸区 0 垂直不切）+ P4（slider 判据查原版纹理像素 (91,196,244)/(205,205,205)） |
| 小按钮 sbtn | **sbtn.cfg** = `datah_228`（`sbtn.png,8,19,16,20`）+ `datah_229/233`（sbtn1/sbtn2） | P3 |
| ☰ 菜单 8 图标 | 原版 `imen_icons_atlas.png`（datax 图标组，S3）；图标文字 = 原版图集行 13-20（S4） | P4（ingame_menu 几何自洽判据） |
| 对局信息数值框 | Info TransTextBox（datah_050 rect 30,75,390,285）——**数字自绘 7 段**（诚实边界，原版系统字体不可得，见 §4.3） | P1（布局 rect）+ 诚实边界 |
| 弹窗标题/标签文字 | 原版图集行（S4）+ datah XML text= + color=black/white（S1） | P1 + P4（dlg_rows 集中表判据） |
| 对话框 9patch | **popup.cfg** = `data_114`（`popup.png,8,8,16,16`，datah_006/041 用） | P3 |

## 3. 溯源落地记录（本轮新增出处）

| 元素 | 此前（无出处/自绘） | 本轮溯源后（出处 + 证明） |
|---|---|---|
| 音量滑轨 | 自绘灰条 + 白方块（**无出处**，被用户指"自己画的"） | **原版真纹理**：slider.cfg `datah_240/243` 9patch 内边距 + 纹理 `datah_241/242/244`（蓝/灰胶囊+白圆）。draw_slider 改 blit_9slice 原版纹理；判据 `slider_uses_token_colors` 改查原版纹理像素（突变改回自绘→FAIL 实测） |
| 取消按钮 | 灰色 BtnGray（**与原版不符**） | **原版实证双蓝**：datah_012 截图采样 确定+取消 = (69,161,230) 蓝；gameset/settings 取消统一 BtnNormal（datah_207）；判据 `settings/gameset_cancel_is_blue_not_gray`（突变→FAIL） |
| 开关按钮 | BtnColor2 绿块 + 恒"开"（**无出处+不反映状态**） | **btn.cfg(datah_205)+纹理(datah_207) 蓝渐变 + 按 cfg 状态开/关**；判据 `gameset_toggle_reflects_cfg_state`（突变恒开→FAIL） |
| 按钮文字行号 | 各弹窗裸写 9/10/3/4/24…（**散落魔数**） | **dlg_rows 集中表**（ui/token.rs，行号=原版图集行）+ 判据 `dlg_rows_centralized_values`/`popups_no_literal_dlg_row`（突变改值→FAIL） |
| ☰ 图标几何 | 函数内魔数 | **ingame_menu 集中表**（ui/token.rs）+ 判据 `ingame_menu_icon_geometry_self_consistent` |

## 4. 诚实边界（无出处/不可得，明确标注不伪装）

### 4.1 `icon_config.png`（弹窗左上角小图标）
- 出处：datah_001/012/038/062/050 等 XML 均 `image="icon_config.png"`（S1 引用存在）。
- **但资源不可得**：spak_res 全量无 `icon_config.png` 独立文件；datah/datax 图标集（72×72/48×48/40×40）逐一目视核验**无配置齿轮图标**；原始 pak 亦未解出。
- 结论：**无法画（缺资源）**。不伪造图标。若后续从原 APK 更深层解出，再接入。

### 4.2 `slider.cfg` 位图（已解决 → §2/§3）
- ~~自绘灰条~~ → 已溯源：datah_240/243 切片定义 + datah_241/242/244 纹理，draw_slider 已接原版纹理。**不再是诚实边界**。

### 4.3 对局信息数值（Info 框 7 段数字）
- 出处：datah_050 `Info` TransTextBox（运行时系统字体渲染原版）。
- **Rust 侧无字体渲染能力**；原版共用文字图集仅含数字 0-3（不足以画任意计数）→ 用 7 段数字自绘。
- 结论：**值来自真实 EventCounter**（非假数据），但**字形自绘**（诚实边界）。

### 4.4 复盘回放控制条
- 出处：无对应 datah XML 独立弹窗（回放条为对局态内置控件）。
- 结论：**正向自绘**（按 UI_AUTONOMOUS_DESIGN §5 走子动画语义，诚实边界）。

### 4.5 弹窗面板渐变
- 出处：dlg.cfg（datah_215 9patch 内边距）+ StyleSet datam_088。
- 纹理 dlg.png 未解出为独立 PNG（datah 组无 ≥24×114 的 beige 面板纹理，板面渐变由引擎绘制）。
- 结论：**面板米色渐变自绘**，色值采样原版 (207,180,133)（P2），非伪造。

### 4.6 字体
- 出处：原版字体（data_font_all.ttf 工作区引入，**非 APK 内资源**）。
- 结论：**自烘焙图集**（forward/gameset/sound_text_atlas），字形对齐原版字体但非原版位图（诚实边界）。

## 5. 判据清单（出处溯源的"证明"侧，突变可杀伤）

| 判据（asset::tests） | 锁定内容 | 突变验证 |
|---|---|---|
| `settings_toggle_shows_zh_state_not_english` | settings 开关中文状态字（非英文） | 改英文→FAIL |
| `slider_uses_token_colors` | 滑轨 = 原版蓝胶囊/白圆纹理 | 改自绘灰条→FAIL（实测 [90,90,90] 命中失败） |
| `gameset_toggle_reflects_cfg_state` | gameset 开关按 cfg 开/关 | 恒开→FAIL（实测 [33,130,202] 蓝 vs 灰断言） |
| `settings_cancel_is_blue_not_gray` | settings 取消 = 蓝渐变 | 改 BtnGray→FAIL（实测 [170,170,170]） |
| `gameset_cancel_is_blue_not_gray` | gameset 取消 = 蓝渐变 | 改 BtnGray→FAIL |
| `dlg_rows_centralized_values` | 按钮文字行号集中表值 | 改集中表值→FAIL |
| `popups_no_literal_dlg_row` | 禁裸写 dlg_label 行号 | 裸写行号→FAIL |
| `ingame_menu_icon_geometry_self_consistent` | ☰ 图标几何自洽 | 改列中心/尺寸→FAIL |

> 全部判据不挂"截图非黑%"（防假绿三型：管道吞码/判据恒真/静默降级），挂像素/颜色/值断言。

## 6. 门禁

- `cargo test --lib` **229 全绿**（含上述 8 判据）
- `cargo clippy --lib` 0 error
- `cargo build --lib --target aarch64-linux-android --release` 0 错
- `rebuild_rust_apk.sh` 装机（so 哈希对账 PASS）+ 设备视觉验证（声音设置/游戏设置/新局/☰ 菜单）pid 存活 0 Fatal
