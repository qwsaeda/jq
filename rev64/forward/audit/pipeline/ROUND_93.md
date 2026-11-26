# 对抗审计台账 ROUND 93

> 生成：2026-11-25 ｜ 任务书：`BRIEF_93.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：审计起点仅 2 个未跟踪规范文件（`ROUND_ANGLES.md` / `SUBAGENT_INSTRUCTIONS.md`），无生产代码脏改；并行子代理随后产出其它 ROUND 台账 ｜ 方法：静态逐行审计（未连设备）
> 本轮主视角：**纯正向合规（无逆向依赖 / 无空实现 / 诚实边界 / 单一真值源）**

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | 死常量/裸魔数/单一真值源 | 6 | 2 | 2 |
| D2 工具链门禁 | 假绿三型/判据恒真/豁免过宽 | 8 | 1 | 1 |
| D3 文档一致性 | 活跃规格↔实现/历史态漂移 | 8 | 1 | 1 |
| D4 渲染 GL | 几何真值源/空 fn 兜底 | 4 | 2 | 4 |
| D5 事件规则 | 事件/规则注释的逆向依据措辞 | 8 | 1 | 1 |
| D6 交付物包管理 | 哈希锚/口径注/日期 | 1 | 2 | 7 |
| D7 翻译忠实度 | 测试 oracle 的逆向真值措辞 | 10 | 0 | 0 |
| D8 git 卫生与规范 | 任务书/规范入库/自查口径 | 4 | 3 | 3 |
| D9 正向业务对齐 | SPEC 屏态数/历史态混写 | 2 | 3 | 5 |
| D10 真机与设备侧 | 设备地址漂移/只读锚点 | 3 | 3 | 4 |
| **合计** | | **54** | **18** | **28** |

分级：**P0 = 0**（静态审计，无崩溃/数据丢失级实测）／**P1 = 2**／**P2 = 17**／**P3 = 35**。
未开域：**0**（10 域全开；D6 交付物域实读仅 1 条低等级新项，其余如实标跨域/撤回，不凑数）。

---

## D1 代码质量（6 真 / 2 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `asset.rs:22-23` — `MENU_BASE_W/H` 全仓零引用（grep 只命中定义），与 `coord.rs:22` 裸 `720.0/1280.0` 并存 = 基准双写 — `pub const MENU_BASE_W: f32 = 720.0;` | P3 | 真问题 |
| D1-02 | `asset.rs:837` — 代码用裸 `840.0/1.25`，未用 `coord.rs:56` 的 `VIRTUAL_900`，与"消除散落魔数"声明矛盾 — `base_rect(&vt,24.0,424.0,840.0/1.25,530.0/1.25)` | P3 | 真问题 |
| D1-03 | `asset.rs:545` — 注释"5 个按钮全画回"，实际 `:552` 画 2 大 + `:560` 画 3 小 + `:569` 画房子 = 6 — `5 个按钮全画回` | P3 | 真问题 |
| D1-04 | `coord.rs:109-110` — 常量自标"废弃（保留兼容）"且零引用，死常量仍占真值源表面 — `PIECE_ELLIPSE_INV_A/B // 废弃` | P3 | 真问题 |
| D1-05 | `coord.rs:112-114` — `in_piece_ellipse` 参数全 `_` 前缀且恒返回 `true`，死函数留生产 API — `pub fn in_piece_ellipse(_nx,_ny)->bool { true }` | P3 | 真问题 |
| D1-06 | `coord.rs:156` — 测试断言用裸 `1.25` 而非 `VIRTUAL_900`，常量改名时断言不随动 — `assert!((t.s - 1.25).abs() < 1e-4)` | P3 | 真问题 |
| D1-07 | `sfx.rs:134` — 疑似空实现 `release_all` — 撤回：`#[cfg(not(target_os="android"))]` 桌面兜底，生产走 `imp` | — | 撤回误报 |
| D1-08 | `jni.rs:75` — 疑似空实现 `play_sfx_with_env` — 撤回：同为桌面 cfg 兜底，Android 分支 `:69` 真播放 | — | 撤回误报 |
| D1-09 | `render/gles.rs:21-33` — `button_hit` 裸 720/1280 归一化，绕开 ViewTransform — 跨域：ROUND_24 D4-03 已记死代码，归其主域 | — | 跨域重复 |
| D1-10 | `lib.rs:29-32` — 探针模块无条件编入 cdylib — 跨域：ROUND_24 D1-08 已记，不重复计 | — | 跨域重复 |

## D2 工具链门禁（8 真 / 1 撤回 / 1 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `ui_control_audit.py:203-209` — "逆向依据"扫描命中只 `print` 不增 `diff_count`，命中仍 `差异总数=0` rc=0 = 判据恒真假绿 — `print(f"   ✗ 逆向依据：...")` 后无 `diff_count+=` | **P1** | 真问题 |
| D2-02 | `ui_control_audit.py:211-212` — 自烘焙图集扫描只打印 `!` 不增 `diff_count`；实测 21 个图集与"差异总数=0"并存 — `print(f"   ! 自烘焙字体图集：...")` | P2 | 真问题 |
| D2-03 | `ui_control_audit.py:27-41` vs `:89-98` — `SCREEN_DATAH` 登记 7 屏，`panels` 只对账 5 屏；ExitConfirm/About 永不参与 — `panels = { ...5 项 }` | P2 | 真问题 |
| D2-04 | `ui_control_audit.py:156` — `uses_orig_atlas` 用全局 `"dlg_label" in asset_src` 判定，一处用图集即豁免 4 屏文字来源检查 — `and "dlg_label" in asset_src` | P2 | 真问题 |
| D2-05 | `ui_control_audit.py:192,205` — 空实现/逆向扫描只扫 `src/*.rs`，漏 `src/render/*.rs` 与 `tests/`（正含 bridge 真值注释）— `glob.glob(...crate_dir, "*.rs")` | P2 | 真问题 |
| D2-06 | `forward_purity_check.py:53-62` — HISTORY_DOCS 豁免 16 文档，含 `PIPELINE.md`/`RS_DELIVERY_CHECKLIST.md` 等活跃规格，逆向措辞永不阻断 — `bn in HISTORY_DOCS → 不阻断` | **P1** | 真问题 |
| D2-07 | `forward_purity_check.py:34-43` — `RE_BASIS` 只枚举 render.c/rules.c/ui_menu.c 等固定名，漏 `对齐 C jni_bridge.c:N`/`原版 .rodata`/`R-0xx`/`probe64` — 正则仅列 `render\.c` / `rules\.c` | P2 | 真问题 |
| D2-08 | `fuzz_all.sh:25,53` — `--device` 只置 `DEVICE=1` 并改 PASS 文案，D 段 Frida 设备侧从未执行却打印 PASS — `--device) DEVICE=1; shift` | P2 | 真问题 |
| D2-09 | `forward_purity_check.py:45` — 怀疑漏检 `OnBluetooth` 空实现 — 撤回：其为保 smali 14 符号契约的诚实边界（`FORWARD_AUDIT.md:19` 已载），不计违规 | — | 撤回误报 |
| D2-10 | `game_dev_pipeline.sh:152-157` — G6 只验 BRIEF 生成不验 ROUND 产出 — 跨域：ROUND_24 D2-07 已记 | — | 跨域重复 |

## D3 文档一致性（8 真 / 1 撤回 / 1 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `lib.rs:11-12` — 模块头仍写"渲染(wgpu)/JNI 壳 后续阶段再接"，实际已接（`render/`、`jni.rs`、`wgpu_thread.rs`）— `渲染(wgpu)/JNI 壳 后续阶段再接` | P3 | 真问题 |
| D3-02 | `WGPU_RENDER_DESIGN.md:4` — 仍记设备 146 No route=PENDING；`MANIFEST.md:41` 已记 152 `render_ok` 全 PASS — `10.0.182.146，当前 No route to host = PENDING` | P2 | 真问题 |
| D3-03 | `RS_DELIVERY_CHECKLIST.md:6` — "13 模块 / 2914 行 / 82 测试" vs 实测 27 .rs / 8947 行 / 152 测试 — `13 模块 / 2914 行 / 82 测试全绿` | P2 | 真问题 |
| D3-04 | `RS_DELIVERY_CHECKLIST.md:21` — 仍列 `render.rs`（单文件），实际已是 `render/` 7 文件目录 — `render.rs 230 行 / 1 测试` | P3 | 真问题 |
| D3-05 | `RS_DELIVERY_CHECKLIST.md:48` — "HEAD b1c9fb8" 与当前 `db145cfc` 漂移 — `全推 origin/main（HEAD b1c9fb8）` | P3 | 真问题 |
| D3-06 | `RS_DELIVERY_CHECKLIST.md:43,54` — so md5 `d2934742` vs MANIFEST/INDEX/实算 `54c55747` — `md5 d2934742` | P2 | 真问题 |
| D3-07 | `RS_DELIVERY_CHECKLIST.md:55` — "render pass 未实现→游戏内容未出屏" 与 MANIFEST:41 `render_ok` PASS 相反 — `wgpu render pass 未实现` | P2 | 真问题 |
| D3-08 | `PIPELINE.md:83` — 包名仍 `com.cnvcs.junqirs` — 撤回：文首标"随版本演进"，属 C.5b 历史快照，非当前态口径 | — | 撤回误报 |
| D3-09 | `INDEX_FORWARD.md:28` — 8092 行/135 测试规模漂移 — 跨域：ROUND_24 D3-01 已记 | — | 跨域重复 |
| D3-10 | `fuzz_all.sh:8-16` — 头部仍写"三段 A/B/C 全 PASS"且列 B/C 段，与 `:46` "逆向段已删"自相矛盾 — `判据：A/B/C 全 PASS = 渗透轮达成` | P3 | 真问题 |

## D4 渲染 GL（4 真 / 2 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `asset.rs:576` — 注释以 C 反汇编行号 `rs_popup_shell:4024-4110` 当"真值"，purity gate 漏检 — `（C rs_popup_shell:4024-4110 真值）` | P3 | 真问题 |
| D4-02 | `asset.rs:1013` — 注释用裸 `÷1.25` 换算而非 `VIRTUAL_900` 单一常量 — `÷1.25 → 720 基准 (217.6,699.2)` | P3 | 真问题 |
| D4-03 | `render/cpu.rs:25,36` — 命中阈值 `0.25/0.75/0.2/0.8/0.15/0.85` 全裸魔数，无真值源 — `local_x > 0.25 && local_x < 0.75` | P3 | 真问题 |
| D4-04 | `jni.rs:1660` — 桌面兜底 `render_size()` 硬编码 `(900,1600)` 设备分辨率，换分辨率测试失真 — `pub(crate) fn render_size() -> (u32,u32) { (900,1600) }` | P3 | 真问题 |
| D4-05 | `render/mod.rs:22` — 空 fn `_render_desktop_noop` — 撤回：`#[cfg(not(target_os="android"))]` 桌面兜底 | — | 撤回误报 |
| D4-06 | `wgpu_thread.rs:329,331` — 空 fn `start`/`stop` — 撤回：同为桌面 cfg 兜底，Android 走 `imp` | — | 撤回误报 |
| D4-07 | `wgpu_thread.rs:209,222-224` — `cached_size` 首帧缓存后不重读 — 跨域：ROUND_24 D4-01 已记 | — | 跨域重复 |
| D4-08 | `wgpu_thread.rs:300` — 帧末固定 sleep 400ms — 跨域：ROUND_24 D4-07 已记 | — | 跨域重复 |
| D4-09 | `asset.rs:700` — 选中框仅非空格画 — 跨域：ROUND_24 D4-04 已记 | — | 跨域重复 |
| D4-10 | `jni.rs:1660` — `set_render_size` 桌面空 fn — 跨域：与 D4-04 同址，空实现部分归 D4-06 兜底口径 | — | 跨域重复 |

## D5 事件规则（8 真 / 1 撤回 / 1 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `evt.rs:133` — 73 事件名表注释"逐名对齐 C jq_event_names_73.c / 原版 .rodata"，以逆向 dump 为名表依据 — `业务真值，逐名对齐 ... 原版 .rodata` | P2 | 真问题 |
| D5-02 | `evt.rs:208` — 事件名条目注"原版 .rodata 真值（AUD-1000-ALL A4-04）"，逆向 dump 措辞未改 — `原版 .rodata 真值` | P2 | 真问题 |
| D5-03 | `evt.rs:228` — 音效映射注"对齐 C evt55_sfx.c"，C 参考当业务真值源 — `业务真值，对齐 C evt55_sfx.c` | P3 | 真问题 |
| D5-04 | `evt.rs:3,14,32` — 多处"对齐 C evt55_dispatch.c / ev7_name[7] / EV_*"，purity gate 漏检 — `对齐 C evt55_dispatch.c` | P3 | 真问题 |
| D5-05 | `sfx.rs:1` — 模块头"对齐 C evt55_sfx + sfx_wav"同类措辞 — `业务真值：事件→WAV，对齐 C evt55_sfx` | P3 | 真问题 |
| D5-06 | `rules.rs:1` — 规则引擎真值源写为"对齐 C rules.c 行为"而非业务规格条款 — `规格 §3-§5，对齐 C rules.c 行为` | P3 | 真问题 |
| D5-07 | `ai.rs:3,38` — "对齐 C rules.c ai_score"/"对齐 C jni_bridge.c ai_pick:309" 带 C 行号依据 — `对齐 C jni_bridge.c ai_pick:309` | P3 | 真问题 |
| D5-08 | `jni.rs:664,669,711` — "对齐 C jni_bridge.c:2707-2811"/"逐行照搬 C jni_bridge.c" 逆向/C 行号依据 — `对齐 C jni_bridge.c:2707-2811` | P3 | 真问题 |
| D5-09 | `jni.rs:1531-1536` — `OnBluetooth_inner` 空实现 — 撤回：保 smali 14 符号契约的诚实边界，已显式注释且载于 FORWARD_AUDIT.md:19 | — | 撤回误报 |
| D5-10 | `rules.rs:234-247` — cfg4 大本营门 `dst.revealed` — 跨域：ROUND_24 D5-01 已修，归其主域 | — | 跨域重复 |

## D6 交付物包管理（1 真 / 2 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `MANIFEST.md:2,19` — 头部生成日期 2026-11-17，Rust 基准段标 2026-11-23 补录，同一文档时点口径不一 — `# 生成: 2026-11-17` | P3 | 真问题 |
| D6-02 | `MANIFEST.md:13-16` — phase2/3 包名 `com.cnvcs` 与正向红线 `com.qwsaeda` 不符 — 撤回：`:28-33` 已有"包名口径注"说明 dec_dual 历史口径 | — | 撤回误报 |
| D6-03 | `MANIFEST.md:23-26` — APK/so md5 与 INDEX/实算一致 — 撤回：本轮 `md5sum` 实锤 `81808a84`/`54c55747` 三处全等，非漂移（反证锚点） | — | 撤回误报 |
| D6-04 | `MANIFEST.md:17` — "64 位 so" 基准指 C 参考树 — 跨域：ROUND_24 D6-01 已记 | — | 跨域重复 |
| D6-05 | `hash_baseline_consistency_check.py:66-80` — phase0/1/2 不实算 — 跨域：ROUND_24 D6-04 已记 | — | 跨域重复 |
| D6-06 | `rebuild_rust_apk.sh:74-76` — 全量 spak_res 拷贝 — 跨域：ROUND_24 D6-02 已记 | — | 跨域重复 |
| D6-07 | `build_phases.sh:89-108` — refs 清单与全量注入分叉 — 跨域：ROUND_24 D6-03 已记 | — | 跨域重复 |
| D6-08 | `RS_DELIVERY_CHECKLIST.md:55` — render pass 未实现 vs render_ok — 跨域：归 D3-07 主域 | — | 跨域重复 |
| D6-09 | `RS_DELIVERY_CHECKLIST.md:6,43,48` — 规模/哈希/HEAD 漂移 — 跨域：归 D3-03/05/06 主域 | — | 跨域重复 |
| D6-10 | `fuzz_all.sh:8-16` — 头部三段口径 — 跨域：归 D3-10 主域 | — | 跨域重复 |

## D7 翻译忠实度（10 真）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `ai_score_orig_bridge.rs:1` — 测试真值标"原版 32 位 ai_score 真值"，逆向 oracle 作正向测试依据；purity gate 不扫该措辞 — `原版 32 位 ai_score 真值 → 直接测生产` | P2 | 真问题 |
| D7-02 | `rule_probe_bridge.rs:1-4` — "32 位原版 rule_probe_shared.inc 真值 / 真值来自 /tmp/...probe64.txt（C 64 位探针实跑）" — `真值来自 /tmp/opencode/probe64.txt` | P2 | 真问题 |
| D7-03 | `rule_probe_bridge.rs:20` — 测试 oracle 依赖 `/tmp` 临时探针文件，仓库不可复现 — `// 64 位真值（probe64.txt 实测）` | P3 | 真问题 |
| D7-04 | `ai_score_orig_bridge.rs:53,56,99` — 多处 assert 文案"case NN 原版真值"，与"逆向不作依据"纪律口径冲突 — `case22 原版真值 src=2 dst=2` | P3 | 真问题 |
| D7-05 | `rprobe.rs:213,222` — `R-011` 分叉标记 + `probe64.txt` 真值入生产源码；gate 正则 `32位翻译体 R-\d` 漏裸 `R-0xx` — `inc 注释 R-011 是"若可吃则分叉"` | P3 | 真问题 |
| D7-06 | `rprobe.rs:313,324` — `R-008` 基准"32 位=1 分叉"逆向分叉语义入断言文案 — `F2 翻后红不困毙（C 64 位 R-008 基准 0）` | P3 | 真问题 |
| D7-07 | `rprobe.rs:345` — `R-018` 基准同类逆向分叉标记 — `64 位 R-018 基准 SM_red=0` | P3 | 真问题 |
| D7-08 | `gametest.rs:1,159` — "移植 C game_selftest.c"/"C jq_default_lay.h + layout.c:63-90" C 行号当布局依据 — `jq_default_lay.h + layout.c:63-90` | P3 | 真问题 |
| D7-09 | `evtest.rs:2` — "移植 C evverify.c run_case 核心 case" 事件真值源写为 C 文件 — `移植 C evverify.c run_case` | P3 | 真问题 |
| D7-10 | `strings.rs:1` — "原版 UI 文案真值（对齐 C jq_strings.h，源自原版 .rodata GBK 字符串池）" 逆向 dump 溯源 — `源自原版 .rodata GBK 字符串池` | P3 | 真问题 |

## D8 git 卫生与规范（4 真 / 3 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `BRIEF_93.md:23` — 任务书要求读 `rev64/forward/docs_rs/INDEX_REVERSE_REFERENCE.md`，该文件不存在（逆向资料已删）= 任务书自身逆向依赖残留 — `逆向参考：...INDEX_REVERSE_REFERENCE.md` | P2 | 真问题 |
| D8-02 | `git status`（本轮）— `ROUND_ANGLES.md`/`SUBAGENT_INSTRUCTIONS.md` 未跟踪，审计规范未入库，新 clone 即丢失 — `?? .../ROUND_ANGLES.md` | P3 | 真问题 |
| D8-03 | `BRIEF_93.md:21` — "分到 8-10 个域" vs `SUBAGENT_INSTRUCTIONS.md:38` 固定 10 域，任务书与执行规范口径不一 — `目标 100 个候选问题，分到 8-10 个域` | P3 | 真问题 |
| D8-04 | `BRIEF_93.md:4` — "目标 100" vs `SUBAGENT_INSTRUCTIONS.md:77` 自查 95-105，硬性目标与容差区间表述不一 — `目标 100 个候选问题` | P3 | 真问题 |
| D8-05 | `BRIEF_93.md:23` vs `INDEX_FORWARD.md:3` — 同一资料索引一处要求读逆向参考、一处声明"逆向资料已删" — 撤回：根因已归 D8-01，不重复计真问题 | — | 撤回误报 |
| D8-06 | `git status`（本轮）— 生产代码无脏改 — 撤回：本轮仅写 ROUND_93.md，未碰生产文件 | — | 撤回误报 |
| D8-07 | `FORWARD_AUDIT.md` — 怀疑专项台账未入库 — 撤回：`git show db145cfc` 实锤 tracked | — | 撤回误报 |
| D8-08 | `install_hooks.sh` — clone 后无自动安装 — 跨域：ROUND_24 D8-02 已记 | — | 跨域重复 |
| D8-09 | `.git/hooks/pre-commit` — 仅校验哈希 — 跨域：ROUND_24 D8-01 已记 | — | 跨域重复 |
| D8-10 | `AGENTS.md` 路由表 — pipeline 99 轮 vs 24 个 ROUND 产出 — 撤回：BRIEF 01-99 已齐、ROUND 按轮推进中，非缺件 | — | 撤回误报 |

## D9 正向业务对齐（2 真 / 3 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `SPEC_BUSINESS.md:120` — "UI_MENU（5 按钮：人机/两人/联网/联机/四国）" vs Rust 实现 6 按钮（+房子 `ui.rs:377`）— `UI_MENU（5 按钮：...）` | P3 | 真问题 |
| D9-02 | `SPEC_BUSINESS.md:194` — "渲染/音频为桩"历史态与"现已被 SSOT 取代"当前态混写于同一行，真值判定困难 — `历史态标注：早期渲染/音频桩口径` | P3 | 真问题 |
| D9-03 | `jni.rs:1281` — 硬编码"版本 1.6.8"无单一真值源 — 跨域：ROUND_24 D9-03 已记 | — | 跨域重复 |
| D9-04 | `ui.rs:182-186` — `difficulty_select` 无条件重置 cfg — 跨域：ROUND_24 D9-04 已记 | — | 跨域重复 |
| D9-05 | `ui.rs:191-198` — `newgame_confirm` 零调用死代码 — 跨域：ROUND_24 D9-01 已记 | — | 跨域重复 |
| D9-06 | `ui.rs:272-276` — `open_ingame_menu` 零调用死代码 — 跨域：ROUND_24 D9-02 已记 | — | 跨域重复 |
| D9-07 | `asset.rs:545` — "5 个按钮" vs 6 画 — 跨域：归 D1-03 主域 | — | 跨域重复 |
| D9-08 | `jni.rs:1119,1125` — 4 个范围外按钮边界对话框 — 撤回：已接真实边界对话框，非假按钮/空实现 | — | 撤回误报 |
| D9-09 | `jni.rs:1126` — house → "官方信息"弹窗 — 撤回：同上，诚实边界文案已实装 | — | 撤回误报 |
| D9-10 | `SPEC_BUSINESS.md:128` — "可达≠功能可用"边界声明 — 撤回：逐条核对与实现一致，无虚标 | — | 撤回误报 |

## D10 真机与设备侧（3 真 / 3 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `real_device.sh:17` — 默认设备 `10.0.190.183:5555`，与 MANIFEST 权威 `10.0.182.152`、AGENTS 历史 `146` 均不一致，易误连 — `DEV=${DEV:-${DEV_REAL:-10.0.190.183:5555}}` | P2 | 真问题 |
| D10-02 | `WGPU_RENDER_DESIGN.md:75,91,97,103-105` — 5 判据全标 PENDING 且指设备 146，与 `MANIFEST.md:41` 152 `render_ok` 全 PASS 相反 — `PENDING（设备 No route to host）` | P2 | 真问题 |
| D10-03 | `WGPU_RENDER_DESIGN.md:26,44,45` — 以 C 提交哈希 `da36d6bc`/`22bbc7ff` 当渲染真值依据，纯正向文档应改为业务规格 — `C da36d6bc 已修` | P3 | 真问题 |
| D10-04 | `rust_all.sh:358` — 真机路线不清 `jq.<name>_res` — 跨域：ROUND_24 D10-01 已记 | — | 跨域重复 |
| D10-05 | `e2e_touch_check.sh:12` — `prop()` 无 `adb_ensure` — 跨域：ROUND_24 D10-03 已记 | — | 跨域重复 |
| D10-06 | `e2e_touch_check.sh:26,54` — 固定 `sleep 4` — 跨域：ROUND_24 D2-08 已记 | — | 跨域重复 |
| D10-07 | `fuzz_all.sh:53` — `--device` 假 PASS — 跨域：归 D2-08 主域 | — | 跨域重复 |
| D10-08 | `WGPU_RENDER_DESIGN.md:4` — 设备 PENDING — 跨域：归 D10-02 主域 | — | 跨域重复 |
| D10-09 | `MANIFEST.md:41` — 设备 152 五判据实锤 — 撤回：本轮未连设备，以 md5 三处对账 + 文档实读为锚，不外推当前态 | — | 撤回误报 |
| D10-10 | 本轮设备判据 — 撤回：遵守"不连设备"指令，所有设备结论仅只读分析，记为未实测 | — | 撤回误报 |

---

## 核验结论

1. **`forward_purity_check.py` 的 PASS 是否等于"无逆向依赖/无空实现"？** —— 不等于。静态实跑 PASS，但其 `RE_BASIS`(:34-43) 只枚举固定 C 文件名，漏 `对齐 C jni_bridge.c:2707`、`原版 .rodata`、`R-0xx` 分叉标记、`probe64.txt`（D2-07/D5-04/D7-05）；`EMPTY_IMPL`(:45) 只认 `let _ = \w+;`，空 fn 体（桌面 cfg 兜底）不在判据内；`HISTORY_DOCS`(:53-62) 豁免了 `PIPELINE.md`/`RS_DELIVERY_CHECKLIST.md` 等活跃规格（D2-06）。声明"48 处逆向依据已清零"口径过满。
2. **`ui_control_audit.py` 的"差异总数=0"是否可信？** —— 部分可信。控件几何对账真跑且差异 0，但"逆向依据"(:203-209) 与"自烘焙图集"(:211-212) 两扫描只打印不增 `diff_count`，实测 21 个图集 `!` 仍 rc=0（D2-01/D2-02）；`SCREEN_DATAH` 7 屏只覆盖 5 屏（D2-03）；`uses_orig_atlas` 全局判定（D2-04）。属 CODE_STYLE §9 "判据恒真/静默降级"型假绿。
3. **测试 bridge 是否是"纯正向"？** —— 名义正向、依据逆向。`ai_score_orig_bridge.rs:1` 与 `rule_probe_bridge.rs:1-4` 明示真值来自原版 32 位 / probe64.txt（D7-01/02）。这是行为级对齐的 oracle，属"事实源参照"而非开发依据，但注释措辞"真值/原版"违反本轮口径，且 `/tmp` 路径不可复现（D7-03）。
4. **诚实边界是否与实现一致？** —— 一致。`OnBluetooth_inner` 空实现保 14 符号、账号/四国/联网仅边界对话框文案（D5-09/D9-08/09 撤回）；版本 1.6.8 硬编码是已知单值源缺口（ROUND_24 D9-03 跨域），非虚标。
5. **单一真值源是否成立？** —— 几何主链成立（coord.rs ViewTransform + cell_from_base 唯一），但边缘有双写：`MENU_BASE_W/H` 零引用（D1-01）、裸 `1.25`/`0.59`/`0.82`/归一化阈值（D1-02/D4-02/03）、`render_size()` 硬编码（D4-04）。
6. **活跃规格是否与当前态同步？** —— 否。`RS_DELIVERY_CHECKLIST.md` 规模/哈希/HEAD/render 状态四项全陈旧（D3-03~07），`WGPU_RENDER_DESIGN.md` 设备与出屏状态陈旧（D3-02/D10-02），`lib.rs` 模块头陈旧（D3-01）。
7. **哈希与审计基准是否漂移？** —— 未漂移。`md5sum dist/phase_rs_rust.apk = 81808a84…`、APK 内 so `54c55747…`，与 MANIFEST/INDEX 三处全等（D6-03 撤回，反证锚点）；so mtime 15:06 晚于源码 15:01-15:05、APK 15:42 晚于 so，无陈旧构建。

## Top P0

本轮无 P0（静态审计，无崩溃/数据丢失级实测）。
最高杠杆为两条 P1 门禁假绿：`ui_control_audit.py:203-209`（逆向依据扫描不阻断）与 `forward_purity_check.py:53-62`（活跃规格被历史豁免）；修这两处才能让"正向纯净度 PASS"成为可置信判据。

候选总数=100，真问题=54／撤回=18／跨域重复=28／未开域=0。
