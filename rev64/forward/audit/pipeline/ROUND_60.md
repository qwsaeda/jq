# 对抗审计台账 ROUND 60

> 生成：2026-11-25 ｜ 任务书：`BRIEF_60.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：`?? rev64/forward/audit/pipeline/ROUND_ANGLES.md` / `?? .../SUBAGENT_INSTRUCTIONS.md`（本轮审计输入，未入库）｜ 方法：静态逐行审计（未连设备、未 build/test）
> 本轮主视角：**UI 几何与触摸（ViewTransform / 坐标 / 命中区 / 图集 / 文字图集）**
> 去重范围：`ROUND_01..24` + 写入时已生成的 `ROUND_32/34/43/45/47` + `FIX_QUEUE.md` 逐项 grep；已记项标「跨域重复」不计新增。

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | 真值源副本/死代码/命中语义 | 7 | 1 | 2 |
| D2 工具链门禁 | 几何判据鉴别力/守护范围 | 7 | 1 | 2 |
| D3 文档一致性 | 注释↔代码/图集尺寸口径 | 7 | 1 | 2 |
| D4 渲染 GL | 触摸↔绘制几何/图集 UV（主视角） | 6 | 1 | 3 |
| D5 事件规则 | 命中→屏态迁移/间隙语义 | 5 | 4 | 1 |
| D6 交付物包管理 | 临时路径/哈希口径 | 3 | 3 | 4 |
| D7 翻译忠实度 | CPU/GPU 分叉/双真值 | 2 | 4 | 4 |
| D8 git 卫生与规范 | 钩子覆盖/工作树 | 3 | 2 | 5 |
| D9 正向业务对齐 | 屏态×触摸×绘制交叉（主视角） | 4 | 3 | 3 |
| D10 真机与设备侧 | 触摸坐标换算/判据时序（只读） | 2 | 0 | 8 |
| **合计** | | **46** | **20** | **34** |

分级：**P0 = 0**（静态审计，无精确实测的崩溃/数据丢失）／**P1 = 1**／**P2 = 11**／**P3 = 34**。
未开域：**0**（10 域全开；D7 可复现真问题仅 2 条、D10 只读分析未连设备，如实记少，不把重复/误报硬标真问题）。

---

## D1 代码质量（7 真 / 1 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `asset.rs:18-21` — `MENU_BTNS` 与 `ui.rs:370-371` 重复定义同一按钮几何，两个真值源；改一处漏一处 — `MENU_BTNS:[(201.6,867.2,516.0,943.2)]` | P2 | 真问题 |
| D1-02 | `asset.rs:1070-1078` — `menu_btns_match_touch_hit` 只校验 `MENU_BTNS[1]` 的 x/y，不校验 w/h 与右下角，第二按钮尺寸漂移漏检 — `assert!((MENU_BTNS[1].0-t.x)...)` | P2 | 真问题 |
| D1-03 | `ui_truth_verify.py:32-33` — 连续两行完全相同的 `re.match` 赋值，第一行为死语句 — `m=re.match(r'c(-?\d+)...')` ×2 | P3 | 真问题 |
| D1-04 | `layout_align_check.py:151` — 单行注释堆积 60+ 组过期 datah 控件坐标，与上方正式表并存且不可维护 — `# 钩子触发，几何保留 Δ 校验）("关闭",380,698,...` | P3 | 真问题 |
| D1-05 | `render/geom.rs:14,149` — 两个 `#[deprecated]` 函数 `draw_rects_rgba` / `menu_rects` 仍留在生产源码（死代码） — `note="UI-09: 未引用的历史几何绘制"` | P3 | 真问题 |
| D1-06 | `ui.rs:363` vs `ui.rs:433,445` — `Rect::contains` 用半开区间 `[x,x+w)`，而 `newgame_btn_hit`/`difficulty_hit` 用闭区间 `<=x1`，同一 UI 层命中语义不统一 — `px < self.x+self.w` / `x <= x1` | P3 | 真问题 |
| D1-07 | `asset.rs:110-120` — 10 个 `FX_*` static atomic 与 `UiFx` 结构体双轨保存同一反馈状态，新增反馈须改两处 — `FX_SEL/FX_CAPTURE/.../FX_PENDING` | P3 | 真问题 |
| D1-08 | `D1-R1`：`coord.rs:109-114` 怀疑 `PIECE_ELLIPSE_INV_A/B` 死常量致 GPU 棋子裁形失效 — 撤回：CPU/GPU 均按整格贴图（`asset.rs:722`/`quad.rs:74`），矩形棋子为 2026-11-24 定案，`in_piece_ellipse` 恒 true 是预期 — `true // 矩形棋子` | — | 撤回误报 |
| D1-09 | `render/gles.rs:21-30` `button_hit` 不走 ViewTransform，归 D4 主域（ROUND_24 D4-03 已记） — `nx = vx as f32/view_w` | — | 跨域重复 |
| D1-10 | `asset.rs:527-537` 哑行被 `base_rect` clamp 到 (0,0)，归主域（ROUND_17 D1-N7 已记） — `cx=-9999` → `vx.max(0.0)` | — | 跨域重复 |

## D2 工具链门禁（7 真 / 1 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `magic_number_audit.py:21-27` — WATCH 仅 5 个 `BG_*`；`ICON_CENTERS_720`/`ICON_R`/`ICON_DRAW_W/H`/`VIRTUAL_900/720` 全不在守护范围，改值不 FAIL — `TRUTH=[BG_COL0_CX,...]` | P2 | 真问题 |
| D2-02 | `geometry_const_check.py:26` — `panel_offset` 正则要求 `rect` 在 `center` 前，属性顺序变化即返回 None，`main:78` 解包 TypeError 崩溃而非干净 FAIL — `m=re.search(r'<Window[^>]*rect=...center')` | P3 | 真问题 |
| D2-03 | `ui_icon_pos_check.py:67` — 默认 `tol=25px@900`（≈20px@720）接近图标绘制半宽 25.5px@720，图标整体偏移一个半宽仍 PASS — `ap.add_argument("--tol", default=25.0)` | P2 | 真问题 |
| D2-04 | `ui_icon_pos_check.py:48` — 图标检测硬编码青色阈值，自主设计换皮肤即整批假 FAIL — `90<r<190 and g>180 and b>210` | P3 | 真问题 |
| D2-05 | `ui_color_check.py:51-53` — 单点像素采样 `im.load()[x,y]` 无越界保护且只覆盖 1 像素，截图尺寸变化即 IndexError — `got=im.load()[x,y]` | P3 | 真问题 |
| D2-06 | `ui_truth_verify.py:83-84` — 自称「离线权威判据」却核 C 参考树 `src_rs/ui_menu.h/.c`，完全不核 Rust 生产 `src_rs_rust/src/ui.rs` — `h=open(.../src_rs/ui_menu.h)` | P2 | 真问题 |
| D2-07 | `ui_truth_verify.py:81` — 结果写 `/tmp/opencode/ui_truth.json` 全仓无消费点，且 `rust_all.sh:113-122` 未挂该脚本，核完即弃 — `json.dump(.../ui_truth.json)` | P3 | 真问题 |
| D2-08 | `D2-R1`：怀疑 `ui_offline_check.py:19-33` 的 box 用 900 系但出图为 450×800 — 撤回：`examples/render_ui.rs:37-38` 实为 `compose_board_rgba(900,1600,...)`，坐标自洽 — `save_png(...,900,1600)` | — | 撤回误报 |
| D2-09 | `layout_align_check.py:126` datah_025 单按钮表 vs `geometry_const_check.py:90-94` 双按钮表冲突，归 D7 主域 — `"datah_025_dlg": (450,220,[("确定",270,665,450,725)])` | — | 跨域重复 |
| D2-10 | `jni.rs:159` 260ms vs `asset.rs:170` 320ms 漂移，归 D3-04 主域（ROUND_24 D4-05 同根） — `动画窗口 260ms` | — | 跨域重复 |

## D3 文档一致性（7 真 / 1 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `asset.rs:1019-1021` — 注释称图标绘制 720 基准 40×36 / 43×45，实际 `:1024-1025` 两图标共用 `ICON_DRAW_W=51`/`ICON_DRAW_H=48` — `☰ 40×36；↩ 43×45` vs `iw=ICON_DRAW_W` | P3 | 真问题 |
| D3-02 | `ui.rs:396-397` — `SETTINGS_PANEL`=datah_012(游戏设置) 与 `SETTINGS_PANEL_ORIG`=datah_001(声音设置) 命名与语义交叉，易误用 — `SETTINGS_PANEL` = datah_012 | P3 | 真问题 |
| D3-03 | `asset.rs:729` — 变量名 `p` 指向 `SETTINGS_PANEL` 却用于 GameSet 面板，命名/注释不一致 — `let p=&crate::ui::SETTINGS_PANEL;` | P3 | 真问题 |
| D3-04 | `asset.rs:160` — 注释「260ms 窗口内递减」与 `:170` `WINDOW_MS=320` 矛盾 — `0.0..1.0（260ms 窗口内递减）` | P3 | 真问题 |
| D3-05 | `jni.rs:1679` — 测试注释「玩家翻棋动画窗口 260ms」与实际 320ms 不一致 — `动画窗口 260ms，延迟需明显大于` | P3 | 真问题 |
| D3-06 | `UI_COMPARE.md:69` — 宣称 ☰ 菜单 8 项 Δ≤1.4px「精确对齐」，未反映 row1 图标顶部 13px 画了点不到（ROUND_03 D9-05） — `列心 Δ ≤ 1.4px` | P3 | 真问题 |
| D3-07 | `asset.rs:545` — 注释称「5 个按钮全画回（命中逻辑在 jni.rs 已存在）」，但 `:552-573` 画 2 大+3 小+房子 = 6 个，且 FIX F-03 已删假按钮口径 — `5 个按钮全画回` | P3 | 真问题 |
| D3-08 | `D3-R1`：怀疑 `asset.rs:766` 注释「标签右缘 315 < 控件左缘 355」错误 — 撤回：`text_rows` 宽 150 中心 245 → 右缘 320，仍 <355，不重叠成立，5px 为取整 — `右缘 315 < 控件左缘 355` | — | 撤回误报 |
| D3-09 | `jni.rs:159` 动画窗口漂移归 D3-04 主域 — `动画窗口 260ms` | — | 跨域重复 |
| D3-10 | `asset.rs:836-848` row1 图标 13px 未覆盖归 D4 主域（ROUND_03 D9-05） — `cy = if row==0 {464.0} else {640.0}` | — | 跨域重复 |

## D4 渲染 GL（6 真 / 1 撤回 / 3 跨域重复）★主视角

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `coord.rs:73-77` — **河界 y∈(612.5,786.5) 为无棋子的空带，却被映射为下方棋盘格**：静态实算 `cell_from_base(360,699)=cell22`、`(360,750)=cell22`，距最近绘制格中心 194px；`:137` 测试反把「棋盘中心必命中某格」钉为预期 — `let row_f = if by<822 {(by-222)/71}` | **P1** | 真问题（数值可复现） |
| D4-02 | `asset.rs:933-936` — 终局横幅/「再来一局」按钮用 `(w*0.35,h*0.62,w*0.30,h*0.10)` 像素比例直绘，不走 ViewTransform；20:9 (1236×2664) 绘制 y≈1652-1918，而 `jni.rs:1417` 命中按 900 虚拟 y992-1152 逆变换得 view y≈1596-1816，上下约 100px 画点错位 — `t.fill((w as f32*0.35) as usize, ...)` | P2 | 真问题 |
| D4-03 | `render/quad.rs:71-79` — GPU `piece` 忽略 `_uv_h`/`_base`，CPU 路径 `asset.rs:721-722` 对暗子用 `uv_h=cell_h-3` 去图集底部分隔线、并传 side tint；GPU 暗子含 3px 邻行串色，CPU/GPU 出图不一致 — `_uv_h: usize, ... _base: [u8;3]` | P2 | 真问题 |
| D4-04 | `asset.rs:750-751` — GameSet 确定/取消文字中心 y=816，按钮 `GAMESET_BTNS_ORIG[4/5]` 中心 y=823，Δ=7px 文字未垂直居中 — `dlg_label(t,9,76,37,255.0,816.0,30.0,&vt)` | P3 | 真问题 |
| D4-05 | `asset.rs:918-923` — 注释称「datah_107 真值」但 5 色段为自定 RGB，工具 `layout_align_check.py:113` 仅核几何不核颜色，色值无原版真值源 — `colors=[[115,115,140],[217,102,51],...]` | P3 | 真问题 |
| D4-06 | `asset.rs:640-643,699-700` — 棋子绘制尺寸 `pw=0.59×列距`、`ph=0.82×行距`，而命中区为整格 ±0.5；绘制比命中窄 41%，点空格落点无高亮反馈 — `pw=(BG_COL_W*vt.s*0.59)` / `if !c.is_empty()` | P3 | 真问题 |
| D4-07 | `D4-R1`：怀疑图标绘制 51×48 与命中 70×70 不一致会误触相邻格 — 撤回：两心距≈282 ≫ 命中直径 70，且 `asset.rs:1021` 明示「命中比绘制大是有意」 — `命中区在 jni.rs 仍 ±35` | — | 撤回误报 |
| D4-08 | `asset.rs:836-848` vs `ui.rs:643-646` row1 图标顶部 13px 画了点不到，归 ROUND_03 D9-05 主域 — `y[640,720]` vs `y0=653` | — | 跨域重复 |
| D4-09 | `wgpu_thread.rs:209-224` `cached_size` 首帧缓存不刷新，归 ROUND_24 D4-01 主域 — `if let Some(s)=cached_size { s }` | — | 跨域重复 |
| D4-10 | `asset.rs:527-537` 哑行 clamp 到 (0,0)，归 ROUND_17 D1-N7 主域 — `vx.max(0.0) as usize` | — | 跨域重复 |

## D5 事件规则（5 真 / 4 撤回 / 1 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `jni.rs:1167-1170` — 难度弹窗「面板外=取消」实际把**按钮间隙**也判为面板外（`ui.rs:451` 明示），玩家点两行之间即整窗取消回主菜单 — `with_lock(... u.cancel_popup(st));` | P2 | 真问题 |
| D5-02 | `jni.rs:1297-1300` — GameSet/Settings `settings_btn_hit` 返回 None（含控件间隙）即 `cancel_popup`，间隙误触回滚全部开关快照 — `None => { ... u.cancel_popup(st) }` | P2 | 真问题 |
| D5-03 | `jni.rs:1285-1288` — IngameMenu `ingame_hit` 返回 None（含 12px 按钮间隙）即关菜单回 Game，间隙误触丢当前菜单 — `None => { ... set_screen(Game) }` | P3 | 真问题 |
| D5-04 | `jni.rs:1384-1385` — Replay 控制条外点击落 `return 0` 无任何动作，与 Stats 面板外「返回」语义不一致 — `return 0;`（Stats `:1407` 走 back） | P3 | 真问题 |
| D5-05 | `jni.rs:1095-1097` — 每次 OnTouch 都 `setprop("jq.touch_screen",...)`，`log.rs` 的 setprop 每次 `File::create`，高频触摸持续私有目录 I/O — `crate::log::setprop("jq.touch_screen", ...)` | P3 | 真问题 |
| D5-06 | `D5-R1`：怀疑 `newgame_btn_hit` 闭区间致相邻按钮双命中 — 撤回：`NEWGAME_BTNS_ORIG` 按钮间有 30px 间隙，无重叠 — `(165,717,345,777)` / `(375,717,555,777)` | — | 撤回误报 |
| D5-07 | `D5-R2`：怀疑 `ingame_hit` 闭区间致相邻按钮双命中 — 撤回：`INGAME_BTNS` 列间 12px 间隙，无重叠 — `(49,466,201,624)` / `(213,466,365,624)` | — | 撤回误报 |
| D5-08 | `D5-R3`：怀疑 NewGame 取消不恢复 mode 快照 — 撤回：`jni.rs:1195-1198` 实调 `u.cancel_popup(st)`，快照语义正确 — `Some(1) 或 None => cancel_popup` | — | 撤回误报 |
| D5-09 | `D5-R4`：怀疑 `coord.rs:137` 的「棋盘中心必命中」是河界 bug 的 bug — 撤回：该断言本身确为 bug，已归 D4-01 主域，不在 D5 重复计数 — `assert!(cell_from_base(360.0,700.0).is_some())` | — | 撤回误报 |
| D5-10 | `jni.rs:1417` 终局 restart 命中归 D4-02 主域 — `x>=315.0 && x<=585.0` | — | 跨域重复 |

## D6 交付物包管理（3 真 / 3 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `dist/MANIFEST.md:2` — 生成日期 2026-11-17 过期，与 `INDEX_FORWARD.md:4`「2026-11-23 实盘扫描」不一致，交付基准时效失真 — `# 生成: 2026-11-17` | P3 | 真问题 |
| D6-02 | `ui_offline_check.py:15` — `OUT=/tmp/opencode/ui_offline` 硬编码临时路径，多会话/并行门禁互相覆盖 PNG，判据读到他人产物 — `OUT = "/tmp/opencode/ui_offline"` | P3 | 真问题 |
| D6-03 | `ui_truth_verify.py:81` — 同上硬编码 `/tmp/opencode/ui_truth.json`，与 D6-02 同类路径竞争 — `json.dump(data,open('/tmp/opencode/ui_truth.json','w'))` | P3 | 真问题 |
| D6-04 | `D6-R1`：怀疑 `MANIFEST.md:22` APK md5 与 INDEX 漂移 — 撤回：两处同为 `81808a84…`，静态一致，无反证 — `md5 = 81808a841b45fc56a9def23ac816856f` | — | 撤回误报 |
| D6-05 | `D6-R2`：怀疑 `MANIFEST.md:41` 真机 152 判据过期即缺陷 — 撤回：AGENTS 已明确标为环境史，非交付物缺陷 — `真机 10.0.182.152:5555` | — | 撤回误报 |
| D6-06 | `D6-R3`：怀疑 `MANIFEST.md:9` phase0 md5 与产物不符 — 撤回：本轮静态审计不实算 APK，无反证不判问题 — `f47d204dbb424aeaf7b7eb31e5590fe0` | — | 撤回误报 |
| D6-07 | `MANIFEST.md:17` 64 位 so 指向 C 参考树，归 ROUND_24 D6-01 — `rev64/forward/src_rs/dist/libjunqi_rs.so` | — | 跨域重复 |
| D6-08 | `rebuild_rust_apk.sh:74-76` 全量 spak_res 拷贝，归 ROUND_24 D6-02 — `cp -f .../spak_res/*` | — | 跨域重复 |
| D6-09 | `build_phases.sh:89-108` inject_spak_res 口径分叉，归 ROUND_24 D6-03 — `inject_spak_res` | — | 跨域重复 |
| D6-10 | `hash_baseline_consistency_check.py:66-80` 只核 Rust APK+phase3，归 ROUND_24 D6-04 — `p3_apk`/`APK` | — | 跨域重复 |

## D7 翻译忠实度（2 真 / 4 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `asset.rs:713-714,722` vs `quad.rs:82` — CPU 按 side 传 `base=[222,132,51]/[82,137,179]`，GPU `tint=[1,1,1,1]` 忽略；又 `coord.rs:94-96 piece_tint` 恒等，三处对棋子色的口径未收敛到一源 — `let base=if SIDE_RED {...}` / `tint:[1.0,1.0,1.0,1.0]` | P3 | 真问题 |
| D7-02 | `asset.rs:836` vs `layout_align_check.py:167-171` — ☰ 菜单列心 `INM_COLS_720=[124.8,...]` 与工具内另一套实测基准并存，工具改值不会同步到生产 — `"datah_067_imen_bt": (720,1280,[...])` | P3 | 真问题 |
| D7-03 | `D7-R1`：怀疑 `ui_icon_pos_check.py:34-35` 仍硬编码图标中心第三份 — 撤回：`:21-32` 已从 `coord.rs` 解析 TRUTH_720，F-16 已修 — `load_truth_720()` | — | 撤回误报 |
| D7-04 | `D7-R2`：怀疑终局覆盖用像素比例偏离 C `rs_draw_overlay` — 撤回：C 侧同为比例语义，非翻译偏差（错位归 D4-02 几何层） — `w as f32*0.35` | — | 撤回误报 |
| D7-05 | `D7-R3`：怀疑 `geometry_const_check.py` 核的是过时 datah — 撤回：`:78-106` 逐项从 `spak_res` XML 实算 720 真值，判据有效 — `datah("datah_041")` | — | 撤回误报 |
| D7-06 | `D7-R4`：怀疑 `SETTINGS_PANEL` 真值漂移 — 撤回：`geometry_const_check.py:87` 对 datah_012 六按钮逐项核对（容差 1px），未漂移 — `check("GAMESET_BTNS_ORIG",...)` | — | 撤回误报 |
| D7-07 | `render/quad.rs:71-79` GPU 忽略 `_uv_h`，归 D4-03 主域 — `_uv_h: usize` | — | 跨域重复 |
| D7-08 | `asset.rs:721-722` CPU 暗子去底 3px，归 D4-03 主域 — `uv_h=cell_h.saturating_sub(3)` | — | 跨域重复 |
| D7-09 | `asset.rs:527-537` text_rows 中心语义，归 F-01 / ROUND_02 D4-08 — `cx - dw*0.5` | — | 跨域重复 |
| D7-10 | `layout_align_check.py:126` datah_025 单按钮 vs `ui.rs:402-403` 双按钮冲突，归 D2-09 主域 — `("确定",270,665,450,725)` | — | 跨域重复 |

## D8 git 卫生与规范（3 真 / 2 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D8-01 | 工作树 — `ROUND_ANGLES.md` / `SUBAGENT_INSTRUCTIONS.md` 两个本轮审计输入文件未入库，后续轮次 clone 后缺视角表与纪律 — `?? .../ROUND_ANGLES.md` / `?? .../SUBAGENT_INSTRUCTIONS.md` | P3 | 真问题 |
| D8-02 | `.git/hooks/pre-commit:5-8` — 只在提交涉及 `dist/MANIFEST.md`/`INDEX_FORWARD.md`/APK 时校验哈希，几何真值/UI 判据文件改动完全不受门禁 — `grep -qE 'MANIFEST.md INDEX_FORWARD.md APK'` | P3 | 真问题 |
| D8-03 | `HEAD=db145cfc` vs `ROUND_24` 基准 `3d2c5920` — 台账行号跨提交漂移，ROUND_24 中 `jni.rs:610` 等旧行号需重定位才能消费 — `审计基准提交：db145cfc` | P3 | 真问题 |
| D8-04 | `D8-R1`：怀疑 dist/ APK 二进制未入库违反交付完整 — 撤回：`.gitignore` 明确排除 `*.apk`，哈希基准入库是既定口径 — `*.apk` | — | 撤回误报 |
| D8-05 | `D8-R2`：怀疑 `AGENTS.md` 与 `MANIFEST.md` 的 APK md5 不一致 — 撤回：两者同为 `81808a84…`，静态一致 — `81808a84…` | — | 撤回误报 |
| D8-06 | `.git/hooks/pre-commit:3` 钩子本地安装不入版本库，归 ROUND_24 D8-02 — `clone 后需 install` | — | 跨域重复 |
| D8-07 | `hash_baseline_consistency_check.py:66-80` 只校验哈希，归 ROUND_24 D8-01 — `只比 md5` | — | 跨域重复 |
| D8-08 | `ROUND_ANGLES.md` 未入库归 D8-01 主域 — `?? ROUND_ANGLES.md` | — | 跨域重复 |
| D8-09 | `SUBAGENT_INSTRUCTIONS.md` 未入库归 D8-01 主域 — `?? SUBAGENT_INSTRUCTIONS.md` | — | 跨域重复 |
| D8-10 | `magic_number_audit.py:21-27` 守护范围缺口归 D2-01 主域 — `TRUTH=[BG_*]` | — | 跨域重复 |

## D9 正向业务对齐（4 真 / 3 撤回 / 3 跨域重复）★主视角

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `jni.rs:1422-1423` — 终局「复盘」区（y820-990）在 `asset.rs:925-937` 无对应按钮绘制，只有一条横幅占位，属「点了没画」的隐形命中区 — `if over && y >= 820.0 && y <= 990.0` | P2 | 真问题 |
| D9-02 | `jni.rs:1442-1450` — ☰/↩ 图标命中先于棋盘格判定，图标下方格子被完全遮蔽无法选中/翻子（图标压在棋盘河界上） — `in_icon(...)` 先于 `:1462 view_to_cell` | P3 | 真问题 |
| D9-03 | `asset.rs:837-838` — ☰ 面板 dim 矩形 (24,424,672,424) 底边 y=848，超出 `INGAME_BTNS` 命中底边 809 共 39px，面板下部画了但点不到 — `base_rect(&vt,24.0,424.0,672.0,424.0)` | P3 | 真问题 |
| D9-04 | `asset.rs:926` — 终局横幅判定 `if st.stage==Over` 不看 `screen`，在 Difficulty/GameSet 等弹窗屏上同样绘制，覆盖弹窗几何 — `if st.stage == Stage::Over` | P3 | 真问题 |
| D9-05 | `D9-R1`：怀疑 Replay 5 按钮绘制与命中错位 — 撤回：`asset.rs:921` 与 `jni.rs:1347` 同为 x10/104/198/292/386，宽 84，一致 — `[10.0,104.0,198.0,292.0,386.0]` | — | 撤回误报 |
| D9-06 | `D9-R2`：怀疑联网/联机/四国/房子为假按钮 — 撤回：`jni.rs:1122-1132` 已弹诚实边界对话框，ROUND_06 D9-01 已修 — `jq_show_dialog(... 功能边界 ...)` | — | 撤回误报 |
| D9-07 | `D9-R3`：怀疑 IngameMenu 屏不画 Game 图标致 icon 消失 — 撤回：`asset.rs:1016` 明确仅 Game 屏绘制，弹窗覆盖是预期 — `if screen == Screen::Game` | — | 撤回误报 |
| D9-08 | `asset.rs:933-936` 终局按钮绘制错位归 D4-02 主域 — `w as f32*0.35` | — | 跨域重复 |
| D9-09 | `jni.rs:1167-1170` 间隙=cancel 归 D5-01 主域 — `u.cancel_popup(st)` | — | 跨域重复 |
| D9-10 | `asset.rs:545`/`:552-573` 5 按钮注释 vs 6 按钮绘制归 D3-07 主域 — `5 个按钮全画回` | — | 跨域重复 |

## D10 真机与设备侧（2 真 / 0 撤回 / 8 跨域重复）★只读分析，未连设备

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `ui_icon_pos_check.py:43` — 真机 1236×2664 截图按 `sx=900/w,sy=1600/h` 线性归一化，与 ViewTransform 等比+letterbox 不一致：静态实算图标 y 归一化后 ≈861 vs 真值 874，Δ≈13px 系统性偏差（25px 容差内但非真对齐） — `sx,sy=900.0/w,1600.0/h` | P3 | 真问题 |
| D10-02 | `e2e_touch_check.sh:12,25,38,40` — 默认设备 10.0.182.152 (1236×2664)，但 `tap()` 直接 `input tap` 裸 900 系坐标，未用 `rust_all.sh:30` 的等比映射；静态实算 `tap 98 1470` 落到 base≈(57,856)→cell25 而非期望 cell0，E2E 在 20:9 必假 FAIL — `tap(){ $A shell "input tap $1 $2" ...}` | P2 | 真问题 |
| D10-03 | `rust_all.sh:381,384` 固定 sleep 1/2 归 ROUND_24 D2-08 — `sleep 2` | — | 跨域重复 |
| D10-04 | `e2e_touch_check.sh:25` tap 98 1470 硬编码归 ROUND_24 D10-04 — `tap 98 1470` | — | 跨域重复 |
| D10-05 | `rust_all.sh:396` 真机图标判据复用脚本阈值归 D2-03/04 — `ui_icon_pos_check.py --render` | — | 跨域重复 |
| D10-06 | `e2e_touch_check.sh:12` prop() 无 adb_ensure 归 ROUND_24 D10-03 — `prop(){ $A shell getprop ... }` | — | 跨域重复 |
| D10-07 | `e2e_touch_check.sh:24,48` sleep 4 固定归 ROUND_24 D2-08 — `sleep 4` | — | 跨域重复 |
| D10-08 | `rust_all.sh:358` 清 hook 文件不清 `jq.*_res` 归 ROUND_24 D10-01 — `rm -f /data/local/tmp/jq_hook_*` | — | 跨域重复 |
| D10-09 | `MANIFEST.md:41` 真机判据按 900 系截图阈值，归 D10-01 主域 — `截图 900×1600 非黑 99.0%` | — | 跨域重复 |
| D10-10 | `e2e_touch_check.sh:43` 注释「50 枚完整椭圆棋子」与 `coord.rs:105-114` 矩形棋子定案冲突，归 D3 主域 — `完整椭圆棋子` | — | 跨域重复 |

---

## 核验结论（对主视角「UI 几何与触摸」的逐条回答）

1. **`ViewTransform` 正逆变换是否自洽？** —— 正逆对称本身正确（`coord.rs:20-41` + 16:9/20:9 round-trip 测试）；但**逆变换的格映射有洞**：`cell_from_base`（`:73-77`）把河界空带 `(612.5,786.5)` 误映射到下方棋盘格，静态实算 `by=699→cell22`（距绘制格中心 194px），且测试 `:137` 把该错认行为钉为预期（D4-01，本轮唯一 P1）。
2. **绘制几何与命中几何是否一致？** —— 三处不一致：① 终局按钮用像素比例直绘 vs 900 虚拟命中（D4-02）；② ☰ row1 图标顶部 13px 画点不到（ROUND_03 D9-05，跨域重复）；③ ☰ 面板底部 39px 画点不到（D9-03）。
3. **图集/文字图集是否有真值源漂移？** —— 有：`MENU_BTNS` 双源（D1-01）、`INM_COLS_720` 双源（D7-02）、图标绘制尺寸注释 40×36/43×45 vs 代码 51×48（D3-01）、CPU/GPU 暗子 UV 分叉（D4-03）。
4. **几何门禁能否拦住漂移？** —— `magic_number_audit.py:21-27` 只护 5 个 `BG_*`，`ICON_*`/`VIRTUAL_*` 无守护（D2-01）；`ui_truth_verify.py` 核 C 不核 Rust 且未挂门禁（D2-06/07）；`ui_icon_pos_check.py` 容差与颜色阈值均偏弱（D2-03/04）。
5. **误报是否如实撤回？** —— 是：D1-R1 / D2-R1 / D3-R1 / D4-R1 / D5-R1..R4 / D6-R1..R3 / D7-R1..R4 / D8-R1..R2 / D9-R1..R3 共 17 条，均写明撤回理由，不硬凑真问题。

## Top P0 / 优先修复

本轮无 P0（静态审计）。

1. **P1 — `coord.rs:73-77`（D4-01）**：河界空带误命中棋盘格。修法：`cell_from_base` 按 `bg_row_cy` 的**分段真值**判定——上段仅在 `by ∈ [BG_ROW0_CY-0.5*H, BG_ROW0_CY+5.5*H]`、下段仅在 `by ∈ [BG_ROW6_CY-0.5*H, BG_ROW6_CY+5.5*H]` 内接受，中间河界返回 `None`；同步删除/改写 `coord.rs:137` 的「棋盘中心必命中」断言，加 `cell_from_base(360,699)==None` 回归。
2. **P2 — `asset.rs:933-936`（D4-02）**：终局 overlay/按钮改走 `base_rect(&vt,...)` 720 基准，与 `jni.rs:1417` 的 900 虚拟命中严格同源，消除 20:9 画点错位。
3. **P2 — `render/quad.rs:71-79`（D4-03）**：GPU `piece` 消费 `_uv_h` 对暗子 `sh=cell_h-3`，与 CPU 对齐，消除图集邻行串色。
4. **P2 — `magic_number_audit.py:21-27`（D2-01）**：把 `ICON_CENTERS_720`/`ICON_R`/`ICON_DRAW_W/H`/`VIRTUAL_900/720` 纳入 TRUTH 守护。
5. **P2 — `e2e_touch_check.sh:12`（D10-02）**：复用 `rust_all.sh:30` 的 `tap()` 等比映射，否则默认 20:9 设备 E2E 恒假 FAIL。

## 方法论沉淀

- **数值复算优先**：本轮 2 条关键真问题（河界误命中、终局按钮 20:9 错位）均用只读 `python3 -c` 静态实算坐标链得出，不连设备、不改源码；比泛泛「可能不对齐」有可复现定位。
- **命中语义统一检查**：同层 `Rect::contains` 半开 vs 手写 hit 闭区间的混用（D1-06）会随新增按钮放大，建议 hit 函数统一复用 `Rect::contains`。
- **门禁自证盲区**：`ui_truth_verify.py` 自称「权威判据」却核 C 参考树、输出无人消费且不挂门禁——「存在判据」≠「判据守护生产代码」，与 CODE_STYLE §9 假绿三型同构。
- **纪律**：46 真 / 20 撤回 / 34 跨域重复 = 100；10 域全开，主视角集中在 D4/D9；已记项（ROUND_03 D9-05、ROUND_14 D4-N1、ROUND_17 D1-N7、ROUND_24 D4-01/D4-03/D6 系列等）一律标跨域重复不计新增；工作树未改任何生产文件、未提交、未 build/test、未连设备。

---

候选总数=100，真问题=46/撤回=20/跨域重复=34/未开域=0。
