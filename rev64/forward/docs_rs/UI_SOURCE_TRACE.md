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
| 开关状态字"开/关" | ~~gameset 图集行 5/6~~ **★ 2026-12-07 已删除**（自烘焙字形无出处，用户"你自己画的UI全删除"）；开关皮肤（btn.cfg 原版蓝/灰）**保留** | P4（`settings_toggle_skin_reflects_state` 只锁皮肤） |
| 音量滑轨 | **slider.cfg** = `datah_240`（`slider_shaft.png,16,0,32,48`）+ `datah_243`（`slider_thumb.png,0,0,48,48`）；纹理 **datah_241**(蓝胶囊)/**datah_242**(灰胶囊)/**datah_244**(白圆)（**S3**，2026-12-07 溯源接入） | P3（48×48 拉伸区 0 垂直不切）+ P4（slider 判据查原版纹理像素 (91,196,244)/(205,205,205)） |
| 小按钮 sbtn | **sbtn.cfg** = `datah_228`（`sbtn.png,8,19,16,20`）+ `datah_229/233`（sbtn1/sbtn2） | P3 |
| ☰ 菜单 8 图标 | 原版 `imen_icons_atlas.png`（datax 图标组，S3）；图标文字 = 原版图集行 13-20（S4） | P4（ingame_menu 几何自洽判据） |
| 对局信息数值框 | Info TransTextBox（datah_050 rect 30,75,390,285）——**★ 2026-12-07 数值 7 段自绘已删除**（原版系统字体不可得，自绘无出处，用户"你自己画的UI全删除"）；3 按钮皮肤（datah_207）**保留** | P1（布局 rect）+ P4（`no_self_drawn_draw_calls_or_tokens_in_popups` 静态锁无回流） |
| 弹窗标题/标签文字 | ~~原版图集行（S4）+ datah XML text=~~ **★ 2026-12-07 全部文字绘制已删除**（自烘焙字形无原版位图出处；仅 datah XML 文本内容有出处，字形无出处 → 按指令不画） | P4（`no_self_drawn_draw_calls_or_tokens_in_popups` 禁 text_rows/dlg_label 调用回流） |
| 对话框 9patch | **popup.cfg** = `data_114`（`popup.png,8,8,16,16`，datah_006/041 用） | P3 |

## 3. 溯源落地记录（本轮新增出处）

| 元素 | 此前（无出处/自绘） | 本轮溯源后（出处 + 证明） |
|---|---|---|
| 音量滑轨 | 自绘灰条 + 白方块（**无出处**，被用户指"自己画的"） | **原版真纹理**：slider.cfg `datah_240/243` 9patch 内边距 + 纹理 `datah_241/242/244`（蓝/灰胶囊+白圆）。draw_slider 改 blit_9slice 原版纹理；判据 `slider_uses_token_colors` 改查原版纹理像素（突变改回自绘→FAIL 实测） |
| 取消按钮 | 灰色 BtnGray（**与原版不符**） | **原版实证双蓝**：datah_012 截图采样 确定+取消 = (69,161,230) 蓝；gameset/settings 取消统一 BtnNormal（datah_207）；判据 `settings/gameset_cancel_is_blue_not_gray`（突变→FAIL） |
| 开关按钮 | BtnColor2 绿块 + 恒"开"（**无出处+不反映状态**） | **btn.cfg(datah_205)+纹理(datah_207) 蓝渐变 + 按 cfg 状态开/关**；判据 `gameset_toggle_reflects_cfg_state`（突变恒开→FAIL） |
| 按钮文字行号 | 各弹窗裸写 9/10/3/4/24…（**散落魔数**） | **dlg_rows 集中表**（ui/token.rs，行号=原版图集行）+ 判据 `dlg_rows_centralized_values`/`popups_no_literal_dlg_row`（突变改值→FAIL） |
| ☰ 图标几何 | 函数内魔数 | **ingame_menu 集中表**（ui/token.rs）+ 判据 `ingame_menu_icon_geometry_self_consistent` |

## 4. 诚实边界（无出处自绘元素）—— ★ 2026-12-07 用户"你自己画的UI全删除"已全部移除

> 用户指令原文：**"你自己画的UI全删除"**。以下 4 类元素（+1 类）此前为**无原版出处的自绘**
> （S5），按指令**全部从渲染器删除**。删除后 UI 仅保留**有原版出处**的位图皮肤
> （按钮 datah_207/209、开关 btn.cfg、滑轨 datah_241/242/244、☰ 图标 imen_icons、☰/↩ 图标）。
> 防回流由 `asset::tests::self_drawn_ui_removed_tests`（4 判据）+ 编译期强制（函数本体已删）承担。

### 4.1 `icon_config.png`（弹窗左上角小图标）—— ★ 已溯源：原版控件 0×0 不渲染
- 出处：datah_001/012/038/062/050 等 XML 均 `image="icon_config.png"`（S1 引用存在）。
- **★ 2026-12-07 决定性溯源**：datah/datax/datam **全部 44 处** `<Window name="Icon" image="icon_config.png">` 的
  `rect` 宽高均为 **0**（如 datah_001 `rect="5,4,0,0"`、datah_007 `rect="5,3,0,0"`）——原版引擎
  对 0×0 Picture **不渲染**，弹窗左上角**无可见图标**。
- 结论：**不画 icon_config = 与原版一致**（不是"资源缺失"，是原版就不显示）。正向渲染器无此元素是**正确的**。
- 机读证明：`ui_source_check.py` **Check H**（遍历全部引用，断言 Icon rect 宽=高=0；突变某处非 0 → FAIL）。
- 诚实边界：`icon_config.png` 独立文件仍不在 spak_res（但**无影响**——0×0 控件即使有资源也不渲染）。

### 4.2 字体字形（全部 UI 文字）—— ★ 已删除
- 原出处状态：字形为**自烘焙图集**（data_font_all.ttf 非 APK 内资源），仅 datah XML 文本**内容**有出处，**字形无原版位图出处**。
- **删除内容**：`dlg_label` / `dlg_label_tex` / `text_rows` 三个绘制函数**整体移除**（mod.rs）；popups.rs 全部文字调用清零。
- **影响**：弹窗标题/标签/确定·取消按钮文字/☰ 8 项菜单文字/开关"开/关"状态字全部不再绘制。
- 防回流判据：`no_self_drawn_draw_calls_or_tokens_in_popups`（静态禁 text_rows/dlg_label 调用与函数定义回流）。
- 突变验证：加回任一文字绘制调用 → **FAIL**（实测）。

### 4.3 对局信息 Info 数值（7 段数字）—— ★ 已删除
- 原出处状态：datah_050 `Info` TransTextBox（运行时系统字体渲染），Rust 侧无字体渲染能力 → 7 段数字自绘。
- **删除内容**：`draw_number` 函数 + `SEG_DIGITS` 段位表**整体移除**；popup_stats 的 Info 数值框背景块（INFO_BOX_BG 半透明深色自绘）一并删除。
- 防回流判据：`no_self_drawn_draw_calls_or_tokens_in_popups`（禁 draw_number 调用/定义、INFO_BOX_BG 令牌回流）。

### 4.4 复盘回放控制条 —— ★ 已删除
- 原出处状态：无对应 datah XML 独立弹窗（回放条为对局态内置控件，纯自绘）。
- **删除内容**：`popup_replay` 函数体清空（条底 REPLAY_STRIP_BG + 5 色块全部移除），仅保留 DrawTarget 签名兼容。
- 防回流判据：`popup_replay_draws_nothing`（渲染后 buf 全 0）+ 静态令牌检查。
- 突变验证：加回控制条 fill → **FAIL**（实测）。

### 4.5 弹窗面板米色渐变 + 深色边框 —— ★ 已删除
- 原出处状态：dlg.cfg（datah_215 9patch 内边距）存在，但 dlg.png **纹理未解出为独立 PNG**，面板米色渐变由引擎自绘（色值采样原版 (207,180,133)）。
- **删除内容**：`popup_shell` 的面板渐变三段 + 深色细边框（draw_glow_border）**移除**；**保留**①全屏模态遮罩（黑 alpha 0.35）。
- **影响**：弹窗无背景，直接叠在棋盘上（遮罩仍在）。
- 防回流判据：`popup_shell_draws_no_beige_panel`（面板区无米色三段像素）。
- 突变验证：加回米色渐变 → **FAIL**（实测命中 (207,180,132) 于 (135,482)）。

### 4.6 ☰ 菜单深色面板底 —— ★ 已删除
- 原出处状态：`t.dim` 半透明黑面板底（自绘，无原版位图出处）。
- **删除内容**：`popup_ingamemenu` 的 `t.dim` 移除；**保留**8 个 ☰ 图标位图（imen_icons_atlas 原版）。
- 防回流判据：`ingamemenu_has_no_self_drawn_overlay`（GPU 路径无半透明黑 quad）+ `ingamemenu_keeps_original_icon_bitmaps`（防过度删除，图标位图必须在）。

### 4.7 保留清单（有原版出处，不许删）
| 元素 | 出处 | 判据 |
|---|---|---|
| 按钮（蓝/灰/按下） | datah_207/209/208（S3） | `slider_uses_token_colors` / cancel 双蓝判据 |
| 开关皮肤（开=蓝/关=灰） | btn.cfg datah_205 + datah_207/209 | `settings_toggle_skin_reflects_state` / `gameset_toggle_reflects_cfg_state` |
| 音量滑轨（蓝/灰胶囊+白圆） | datah_241/242/244 + slider.cfg datah_240/243 | `slider_uses_token_colors` |
| ☰ 8 图标 + ☰/↩ 图标 | imen_icons_atlas / imen_hamburger_atlas（S3） | `ingamemenu_keeps_original_icon_bitmaps` |
| 主菜单（背景/按钮/房子） | datax_294 / menu_btn_big / menu_btn_small / icon_house（S3） | `menu_compose_tests` |

## 5. 判据清单（出处溯源的"证明"侧，突变可杀伤）

| 判据（asset::tests） | 锁定内容 | 突变验证 |
|---|---|---|
| `slider_uses_token_colors` | 滑轨 = 原版蓝胶囊/白圆纹理 | 改自绘灰条→FAIL（实测 [90,90,90] 命中失败） |
| `gameset_toggle_reflects_cfg_state` | gameset 开关按 cfg 开/关（皮肤） | 恒开→FAIL（实测 [33,130,202] 蓝 vs 灰断言） |
| `settings_toggle_skin_reflects_state` | settings 开关皮肤按状态蓝渐变（★ 2026-12-07 由"中文状态字"判据改写，状态字已删） | 改恒灰→FAIL |
| `settings_cancel_is_blue_not_gray` | settings 取消 = 蓝渐变 | 改 BtnGray→FAIL（实测 [170,170,170]） |
| `gameset_cancel_is_blue_not_gray` | gameset 取消 = 蓝渐变 | 改 BtnGray→FAIL |
| `dlg_rows_centralized_values` | 按钮文字行号集中表值（★ 文字已删，集中表仅留数据真值，防将来误改行号） | 改集中表值→FAIL |
| `ingame_menu_icon_geometry_self_consistent` | ☰ 图标几何自洽（列/行/尺寸递增与面板覆盖） | 改列中心/尺寸→FAIL |
| `ingamemenu_keeps_original_icon_bitmaps` | ★ 防**过度**删除：☰ 原版图标位图必须在 | 删图标位图→FAIL |
| `popup_shell_draws_no_beige_panel` | ★ 防回流：弹窗面板米色渐变已删 | 加回渐变→FAIL（实测命中 (207,180,132)） |
| `popup_replay_draws_nothing` | ★ 防回流：复盘控制条已删（渲染零像素） | 加回控制条→FAIL（实测） |
| `no_self_drawn_draw_calls_or_tokens_in_popups` | ★ 防回流：禁 text_rows/dlg_label/draw_number/自绘令牌回流 | 加回令牌/调用→FAIL（实测） |
| `ingamemenu_has_no_self_drawn_overlay` | ★ 防回流：☰ 自绘半透明黑面板底已删（GPU 路径） | 加回 t.dim→FAIL |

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
  - 声音设置面板区像素机读：**米色三段命中 0**（面板渐变已删）/ 蓝按钮皮肤 7438 像素（保留）/ 滑轨蓝胶囊 1083 + 白圆滑块 292（原版纹理保留）
  - 近白像素仅 55 个、集中 y=850-872 共 23 行且单行 ≤14px（= 白圆滑块高光，**非文字行宽**）→ 文字已删净
  - 新局面板区：米色 0 / 蓝按钮 7627 / 近白 0 → 无面板无文字
  - pid 存活 + **0 Fatal signal**
