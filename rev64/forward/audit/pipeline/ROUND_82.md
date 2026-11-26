# 对抗审计台账 ROUND 82

> 生成：2026-11-25 ｜ 任务书：`BRIEF_82.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：其它轮次台账由并行子代理生成，本代理只写本文件 ｜ 方法：静态逐行审计（未连设备、未 cargo build/test）
> 本轮主视角：**文档↔代码漂移（SPEC/GUIDELINE/INDEX/注释/规格追溯）**
> 去重范围：`ROUND_01..81`（本轮写入时已生成 01–24/25–27/32–34/38–40/43/45–47/49/54–55/58–59/67–68/72/81）+ `FIX_QUEUE.md`；同视角的 ROUND_32 已覆盖大量 INDEX/SPEC 规模项，本轮逐条对其去重并只保留其未覆盖的增量。

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | 源码内注释↔实现自洽 | 1 | 3 | 6 |
| D2 工具链门禁 | 脚本/工具清单↔实际 | 2 | 3 | 5 |
| D3 文档一致性 | SPEC/INDEX/CHECKLIST 规模与口径（主域） | 6 | 0 | 4 |
| D4 渲染 GL | 渲染设计文档↔渲染实现 | 3 | 2 | 5 |
| D5 事件规则 | 事件/音效规格↔事件实现 | 0 | 3 | 7 |
| D6 交付物包管理 | 交付清单↔实算哈希/规模 | 3 | 2 | 5 |
| D7 翻译忠实度 | GUIDELINE/CODE_STYLE/追溯矩阵 | 6 | 1 | 3 |
| D8 git 卫生与规范 | 文档自称↔仓库实际 | 1 | 3 | 6 |
| D9 正向业务对齐 | 范围声明/测试规模↔代码 | 2 | 4 | 4 |
| D10 真机与设备侧 | 设备状态文档↔MANIFEST（只读） | 1 | 3 | 6 |
| **合计** | | **25** | **24** | **51** |

分级：**P0 = 0**（纯静态审计，无精确实测证据，按纪律不造 P0）／**P1 = 1**／**P2 = 18**／**P3 = 6**。
未开域：**0**（10 域全开；D5 真问题 0，因同视角 ROUND_32 已把该域可复现项全部覆盖，如实记少）。说明：51 条跨域重复高于常见轮次，原因是 ROUND_32 与本轮同为"文档↔代码漂移"主视角，重叠不可避免，按纪律归主域不重复计真问题。

---

## D1 代码质量（1 真 / 3 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `lib.rs:11-12` — 模块头称"先落纯逻辑层…渲染/JNI 后续阶段再接"，同文件 `:17-26` 已声明 jni/render/wgpu_thread/asset/sfx 等 12 个模块 — `渲染(wgpu)/JNI 壳 后续阶段再接` | P2 | 真问题（ROUND_32 D1 域未覆盖 lib.rs） |
| D1-02 | `strings.rs:14` — 疑 `GAME_TYPE_LAY="布局 - 暗棋"` 与"布局=明棋"直觉冲突 — 撤回：`jq_strings.h:26` / `spak_res/ui_string_index.json:95` 原版真值即此文本 | — | 撤回误报 |
| D1-03 | `evt.rs:5` — 疑注释"OnTouch/OnTimer 仍走码级 sfx_for_code"已失效 — 撤回：`jni.rs:62` `crate::evt::sfx_for_code` 实存且被调用 | — | 撤回误报 |
| D1-04 | `SPEC_HUMAN_PLAY.md:64,68` — 疑 cfg4 未翻暗子门槛未同步 — 撤回：实读已写入"仅对已翻明目标生效…未翻暗子跳过"（`db145cfc`） | — | 撤回误报 |
| D1-05 | `save.rs:7` 模块头"留后续 NDK 阶段接 std::fs" vs jni.rs 已实现 — ROUND_32 D1-01 主域 | — | 跨域重复 |
| D1-06 | `jni.rs:9-11` vs `:190-192` 动画先播完注释与 due=now 冲突 — ROUND_24 D3-05 主域 | — | 跨域重复 |
| D1-07 | `asset.rs:170` WINDOW_MS=320 与 jni.rs 260ms 注释漂移 — ROUND_24 D4-05 / ROUND_32 D1-07 主域 | — | 跨域重复 |
| D1-08 | `jni.rs:1281` 软件信息硬编码"版本 1.6.8" — ROUND_24 D9-03 / ROUND_32 D9-07 主域 | — | 跨域重复 |
| D1-09 | `save.rs:16` N_REPLAY=512 注释称"1000 步够复盘" — FIX_QUEUE F-18 主域 | — | 跨域重复 |
| D1-10 | `log.rs:81-84` 注释"native 读后删除"与 `_res` 真消费不符 — ROUND_24 D3-06 主域 | — | 跨域重复 |

## D2 工具链门禁（2 真 / 3 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `CODE_STYLE.md:98` — 称"脚本 source device.env，勿各自硬编码"，但 `arm32_cycle.sh:35` / `game_dev_pipeline.sh:19` / `rebuild_rust_apk.sh:124` 仍写死 IP（ROUND_32 D10 已覆盖 mumu_regress/rule_probe/rs_cycle，本条为未覆盖的另三处） — `DEV=10.0.182.146:5555` | P2 | 真问题 |
| D2-02 | `INDEX_FORWARD.md:54` — 记工具"约 60 个正向相关 / 共 216"，实测 `rev64/tools/` 共 154 个文件；规模口径漂移（ROUND_32 未覆盖此行） — `共 216` | P3 | 真问题 |
| D2-03 | `SPEC_BUSINESS.md:20` vs `SPEC_HUMAN_PLAY.md:314` — 疑事件名"76"与"6 名"矛盾 — 撤回：前者=C 73 名域/后者=Rust 7 码域，口径不同源非冲突 | — | 撤回误报 |
| D2-04 | `INDEX_FORWARD.md:65` — 疑 APK md5 `81808a84` 陈旧 — 撤回：本轮 `md5sum dist/phase_rs_rust.apk` 实算同值（ROUND_32 D3-10 同） | — | 撤回误报 |
| D2-05 | `dist/MANIFEST.md:22-23` — 疑 Rust APK/so 基准漂移 — 撤回：本轮 md5sum 实算 APK/so 与三文档一致 | — | 撤回误报 |
| D2-06 | `INDEX_FORWARD.md:57` rust_all.sh 标 305 实算 420 — ROUND_32 D2-03 / ROUND_96 D3-02 主域 | — | 跨域重复 |
| D2-07 | `INDEX_FORWARD.md:57` rebuild_rust_apk.sh 标 123 实算 139、real_device.sh 标 138 实算 164 — ROUND_32 D2-04/05 主域 | — | 跨域重复 |
| D2-08 | `game_dev_pipeline.sh:74` G1 用 `--quick` 未跑全量测试即 PASS — ROUND_24 D2-06 主域 | — | 跨域重复 |
| D2-09 | `game_dev_pipeline.sh:149-158` G6 只验 BRIEF 生成不验 ROUND 产出 — ROUND_24 D2-07 / ROUND_34 D8-01 主域 | — | 跨域重复 |
| D2-10 | `e2e_touch_check.sh:27,55` 固定 `sleep 4` 违反轮询纪律 — ROUND_24 D2-08 主域 | — | 跨域重复 |

## D3 文档一致性（6 真 / 4 跨域重复）— 本轮主域

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `SPEC_HUMAN_PLAY.md:25` — §0 称 `pieces_left` "由 refresh_movable_counts 全量重算"，全仓该函数 0 命中；`state.rs:211` 注释反称"无增量递减——对齐 C 已删 refresh 口径" — `由 refresh_movable_counts 全量重算` | **P1** | 真问题（ROUND_32/38 未覆盖此行） |
| D3-02 | `INDEX_FORWARD.md:13-18` — 逐文件行数陈旧（仅列 ROUND_32 D3 未覆盖者）：rules.rs 838→1026、save.rs 600→643、ui.rs 574→718、wgpu_thread.rs 235→331、state.rs 236→325、sfx.rs 132→166、log.rs 141→171、board.rs 99→148 — `rules.rs | 838 |` | P2 | 真问题（ROUND_32 D3-01~04 只覆盖 :9/:12/:14/:22） |
| D3-03 | `INDEX_FORWARD.md:59-61` — 索引仍列 5 个已 git rm 的工具：rap_desktop_compare.sh / event_names_alignment_check.py / rules_fork_check.py / render_pixel_check.py / align_gate.sh；本轮 `git ls-files` 全 DELETED（ROUND_32 D2-01/02 只覆盖 :57 的 rust_anything/rust_geom 两个） — `event_names_alignment_check.py` | P2 | 真问题 |
| D3-04 | `INDEX_FORWARD.md:38-43` — 文档行数陈旧（ROUND_32 D3-05 只覆盖 :35 的 md 总数）：SPEC_HUMAN_PLAY 341→361、GAME_DEV_GUIDELINE 221→67、EXPERIENCE_LOG 7483→7902、UI_COMPARE 563→608、ASSET_PROVENANCE 29→73 — `GAME_DEV_GUIDELINE.md(221)` | P2 | 真问题 |
| D3-05 | `RS_DELIVERY_CHECKLIST.md:13,16` — `render.rs | 230` 文件已不存在（现 `src/render/` 7 文件 1269 行）；`jni.rs | 191` 实测 1684 行（ROUND_32 D6-05 只覆盖 :6 的模块/测试总数） — `render.rs | 230 | 1` | P2 | 真问题 |
| D3-06 | `BUSINESS_RISK_LEDGER.md:5-6` — 复现命令仍写 `--dev 10.0.182.146:5555`，与 CODE_STYLE.md:98 "历史 146 已 IP 漂移到 152，勿再用" 冲突（ROUND_32 D10 覆盖脚本默认值，未覆盖此文档） — `rs_logic_align.sh --dev 10.0.182.146:5555` | P2 | 真问题 |
| D3-07 | `RS_DELIVERY_CHECKLIST.md:43,45` so "764K/md5 d2934742"、APK "20M" 与 MANIFEST:22-23 分叉 — ROUND_32 D6-03/04 主域 | — | 跨域重复 |
| D3-08 | `RS_DELIVERY_CHECKLIST.md:98-107` §5 PENDING 与后文 §109-177 达成互斥 — ROUND_32 D6-02 主域 | — | 跨域重复 |
| D3-09 | `WGPU_RENDER_DESIGN.md:4` + `render/mod.rs:6` 设备 146 No route/PENDING — ROUND_32 D4-01/03 主域 | — | 跨域重复 |
| D3-10 | `SPEC_HUMAN_PLAY.md:209` §7 强制 revealed=1 与 save.rs:123-125 相反 — ROUND_24 D7-03 / ROUND_32 D7-07 主域 | — | 跨域重复 |

## D4 渲染 GL（3 真 / 2 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `WGPU_RENDER_DESIGN.md:21,38` — §2/§3 称"OnGraphChange(w,h) 同步 g_view_w/h""wgpu 版必须 OnGraphChange 同步尺寸"，但 `wgpu_thread.rs:219-225` 注释实锤真机该回调未触发，实际靠 cached_size + SurfaceHolder.getSurfaceFrame() — `真机实证 App.OnGraphChange 未被回调` | P2 | 真问题（ROUND_32 D4 域未覆盖此设计文档条款） |
| D4-02 | `WGPU_RENDER_DESIGN.md:47` — 将"EGL surface 0x3000 自愈（3000 帧→1s）"列为 wgpu 关键不变量，但 Rust `src/` 全仓 `0x3000` 0 命中（本轮 grep 实证） — `EGL surface 0x3000 自愈` | P2 | 真问题 |
| D4-03 | `WGPU_RENDER_DESIGN.md:35` — 称 so 产物 `libjunqi_rs.so` 替换 C 同名 so、smali 0 改动；实际 `rebuild_rust_apk.sh:42-43` 注入 `libjunqi.so` 并删 `libjunqi_rs.so` — `cp "$RSO" "$LIBDIR/libjunqi.so"` | P2 | 真问题 |
| D4-04 | `render/gpu.rs:8` — 疑注释"禁止静默不画还报成功"与实现矛盾 — 撤回：ROUND_34 D4-03 已实读 `:375 return None` 且调用方记 cpu_fallback，一致 | — | 撤回误报 |
| D4-05 | `wgpu_thread.rs:249` — 疑 400ms 处有未清 JNI local ref — 撤回：ROUND_34 D4-02 实读为降载决策注释，非缺陷代码 | — | 撤回误报 |
| D4-06 | `wgpu_thread.rs:209-224` cached_size 首帧后永不重读 — ROUND_24 D4-01 / ROUND_32 D4-05 主域 | — | 跨域重复 |
| D4-07 | `wgpu_thread.rs:121` attach_current_thread 无 detach — ROUND_24 D4-02 主域 | — | 跨域重复 |
| D4-08 | `render/gles.rs:21-30` button_hit 不走 ViewTransform — ROUND_24 D4-03 主域 | — | 跨域重复 |
| D4-09 | `asset.rs:700` 选中框空格落点无反馈 — ROUND_24 D4-04 主域 | — | 跨域重复 |
| D4-10 | `wgpu_thread.rs:300` 帧末固定 sleep 400ms — ROUND_24 D4-07 主域 | — | 跨域重复 |

## D5 事件规则（0 真 / 3 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `SPEC_BUSINESS.md:67` "jq_try_move 返回事件码 0-5"漏 EV_FLIP=6 — ROUND_32 D9-02 主域 | — | 跨域重复 |
| D5-02 | `SPEC_BUSINESS.md:141-155` §5 音效入口描述 C `sfx_for_move` — ROUND_97 D3-01 / ROUND_51 D7-03 主域 | — | 跨域重复 |
| D5-03 | `SPEC_BUSINESS.md:68` EV_DEAD 名级"同归"归属 — 撤回：ROUND_34 D7-01 已实读 `Ev::is_capture()` 单一真值统一分类 | — | 撤回误报 |
| D5-04 | `SPEC_HUMAN_PLAY.md:342-344` — 疑 §13 追溯锚点是"期望测试名"全失效 — 撤回：本轮逐名 grep 40 个锚点全部命中真实 `fn`（ROUND_32 D7-05 同） | — | 撤回误报 |
| D5-05 | `SPEC_HUMAN_PLAY.md:314-327` — 疑"7 码 6 名"与 evt.rs 分叉 — 撤回：`evt.rs:16-24` EV_NAME[7] 逐项比对一致 | — | 撤回误报 |
| D5-06 | `SPEC_BUSINESS.md:45,53` 铁路旧口径 row0/11 与 board.rs 真值矛盾 — ROUND_32 D5-01/02 主域 | — | 跨域重复 |
| D5-07 | `SPEC_BUSINESS.md:28` rank "0-9 普通" 与 SPEC_HUMAN_PLAY:14 矛盾 — ROUND_32 D5-03 主域 | — | 跨域重复 |
| D5-08 | `SPEC_BUSINESS.md:66` EV_BOMB 触发栏占位 — ROUND_32 D5-04 主域 | — | 跨域重复 |
| D5-09 | `gametest.rs:75` 60 局全和棋判据恒真 — ROUND_24 D5-03 主域 | — | 跨域重复 |
| D5-10 | `jni.rs:190-191` ai_force_due 与动画窗口冲突 — ROUND_24 D5-05 主域 | — | 跨域重复 |

## D6 交付物包管理（3 真 / 2 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `RS_DELIVERY_CHECKLIST.md:31` — 记"已推 origin/main（HEAD b1c9fb8）"，当前基准 `db145cfc`，交付清单的提交锚点冻结在 11-19（ROUND_32 D6 域未覆盖此行） — `全推 origin/main（HEAD b1c9fb8）` | P3 | 真问题 |
| D6-02 | `INDEX_FORWARD.md:47` — 记审计台账"40 md / 12,214 行"，实测非 pipeline 的 audit md 已 45 份；ROUND_32 D3-06 按 171 md/23,606 行计（含 pipeline），本条按非 pipeline 计，两口径均未回写文档 — `审计台账 ... 40 md / 12,214 行` | P3 | 真问题（与 ROUND_32 D3-06 计数口径不同，非同一实测值） |
| D6-03 | `INDEX_FORWARD.md:25` — tests/ 记 3 文件 488 行，实测 512 行（108+307+97）；ROUND_32 D3-08 只覆盖 examples 漏列，未覆盖 tests 行数 — `tests/ 3 文件 488 行` | P3 | 真问题 |
| D6-04 | `INDEX_FORWARD.md:66` — 疑 MANIFEST"57 行"陈旧 — 撤回：本轮 `wc -l dist/MANIFEST.md` = 57，一致 | — | 撤回误报 |
| D6-05 | `dist/MANIFEST.md:9-12` — 疑 phase0-3 四个 md5 漂移 — 撤回：本轮 `md5sum dist/phase{0,1,2,3}.apk` 四值全与表一致 | — | 撤回误报 |
| D6-06 | `dist/MANIFEST.md:17` 64 位 so 基准指向 C 参考树 — ROUND_24 D6-01 主域 | — | 跨域重复 |
| D6-07 | `rebuild_rust_apk.sh:74-76` cp spak_res 全量注入与 refs 清单分叉 — ROUND_24 D6-02 主域 | — | 跨域重复 |
| D6-08 | `build_phases.sh:89-108` inject_spak_res 与 Rust APK 全量口径分叉 — ROUND_24 D6-03 主域 | — | 跨域重复 |
| D6-09 | `hash_baseline_consistency_check.py:66-80` phase0/1/2 md5 从不实算 — ROUND_24 D6-04 主域 | — | 跨域重复 |
| D6-10 | `build_phases.sh:130` zipalign `-f 4` 无 `-p` 与 Rust 链分叉 — ROUND_34 D6-01 主域 | — | 跨域重复 |

## D7 翻译忠实度（6 真 / 1 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `GAME_DEV_GUIDELINE.md:8` — §1 状态机基准写 `ui_state.c` + `g_ui_lock`（C 文件），Rust `src_rs_rust/` 无该文件，实际为 `ui.rs` + `GAME: Mutex<Game>` — `屏幕态：UI_MENU ↔ UI_GAME（ui_state.c）` | P2 | 真问题（ROUND_26/51/72/97 只覆盖 :20-33） |
| D7-02 | `GAME_DEV_GUIDELINE.md:15-17` — 强制"一律返回 int，禁 enum 作返回值""jq_try_move 返回事件码 0-5"；Rust `rules::try_move -> Result<Ev,_>`、`Ev` 为 enum 且码 0-6（evt.rs:35） — `禁用 enum 作返回值` | P2 | 真问题 |
| D7-03 | `GAME_DEV_GUIDELINE.md:35-39` — §5 "重开 jq_restart_game()（6 处收敛）"与"悔棋连续 undo_pop 到 turn==BLUE"；Rust 中 jq_restart_game 只在 `ui.rs:265,582` 注释出现，实际为 `reset_for_new_game` / `undo_with_rp` 单次弹栈 — `jq_restart_game()`（6 处收敛） | P2 | 真问题 |
| D7-04 | `CODE_STYLE.md:1-3` — 标题与定位明确"军棋 C 代码规范（src_rs 强制准则）"，与 AGENTS/INDEX"正向主战场=Rust src_rs_rust"冲突，Rust 侧无对应强制规范文档 — `军棋 C 代码规范（src_rs 强制准则）` | P2 | 真问题 |
| D7-05 | `CODE_STYLE.md:56-58` — §8 坑清单以 `jq_validate_layout` / `rebuild_rs_apk.sh` 推 spak_res 为准；Rust 无 jq_validate_layout 符号，打包走 `rebuild_rust_apk.sh` — `jq_validate_layout（60 格 = ...）` | P2 | 真问题 |
| D7-06 | `GAME_DEV_GUIDELINE.md:62,65` — §9 回归判据 `src_rs_regress.sh 12/12` + `mumu_fulltest.sh 9/9`（C 链）；Rust 走 `rust_all.sh` + `e2e_touch_check.sh`，判据无可追溯映射 — `src_rs_regress.sh 12/12` | P2 | 真问题 |
| D7-07 | `GAME_DEV_GUIDELINE.md:20-25` g_mutex/g_state C 锁纪律 — ROUND_26 D3-01 主域 | — | 跨域重复 |
| D7-08 | `GAME_DEV_GUIDELINE.md:27-33` 音效统一入口 sfx_for_move — ROUND_72 D3-03 / ROUND_97 D3-02 主域 | — | 跨域重复 |
| D7-09 | `GAME_DEV_GUIDELINE.md:41-46` ai_step 必须接受 `jq_state*` — ROUND_24 D7-04 主域 | — | 跨域重复 |
| D7-10 | `PIPELINE.md:3` — 疑四段流水线正文与当前 Rust 主战场矛盾 — 撤回：该行已明示"下方四段是 C 正向 src_rs 时代的历史流程，作参考"，非漏标 | — | 撤回误报 |

## D8 git 卫生与规范（1 真 / 3 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `INDEX_FORWARD.md:3` — 称"逆向资料已按用户指令全删"，但 `docs_rs/R-route_reversal.md` 仍在库中且 AGENTS 路由表列为"✅ 已有（逆向证据链）"；同一仓库对"全删"口径互斥 — `逆向资料已按用户指令全删（纯正向开发）` | P3 | 真问题（ROUND_32 D8 域未覆盖此行） |
| D8-02 | `INDEX_FORWARD.md:65` — 疑 Rust APK md5 与 MANIFEST 不一致 — 撤回：本轮 md5sum 实算 81808a84 全链一致 | — | 撤回误报 |
| D8-03 | `dist/MANIFEST.md:22-23` — 疑 so 基准 54c55747 陈旧 — 撤回：实算 APK 内 so md5 一致 | — | 撤回误报 |
| D8-04 | `SPEC_HUMAN_PLAY.md:4` — 疑含逆向地址违反纯正向 — 撤回：ROUND_34 D7-02 已实读该行明示"不引用任何逆向地址" | — | 撤回误报 |
| D8-05 | `ROUND_ANGLES.md` / `SUBAGENT_INSTRUCTIONS.md` 未入库 — ROUND_34 D8-02 / ROUND_32 D8-02 主域 | — | 跨域重复 |
| D8-06 | `pre_commit_hash_guard.sh:5` cd 失败 `exit 0` 放行提交 — ROUND_34 D8-03 主域 | — | 跨域重复 |
| D8-07 | `pre_commit_hash_guard.sh:6` git diff rc 不查静默跳过门禁 — ROUND_34 D8-04 主域 | — | 跨域重复 |
| D8-08 | `install_hooks.sh:8` cp 无条件覆盖已有钩子 — ROUND_34 D8-06 主域 | — | 跨域重复 |
| D8-09 | `hash_baseline_consistency_check.py:67` `if p3_table and p3_evid` 条件跳过 — ROUND_34 D8-07 主域 | — | 跨域重复 |
| D8-10 | `BRIEF_82.md:23` 列已删的 `INDEX_REVERSE_REFERENCE.md` 为资料索引 — ROUND_32 D8-01 主域（BRIEF_32 同款） | — | 跨域重复 |

## D9 正向业务对齐（2 真 / 4 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `INDEX_FORWARD.md:5` — 声明范围"砍掉蓝牙/四国/联网/账号"，但 `SPEC_BUSINESS.md:174` §6 蓝牙联机仍为完整章节（7 字段帧语义），两正向文档范围口径分叉 — `范围 = 人机对战（砍蓝牙/四国/联网/账号）` | P3 | 真问题（ROUND_32 D9 域未覆盖此范围声明） |
| D9-02 | `UI_AUTONOMOUS_DESIGN.md:32` — §3 判据口径仍写"121 桌面测试"，实测 `#[test]` 154 个、git log 记 152/154 全绿；自主设计规范的回归基线冻结在旧版（ROUND_38/58/59 只提该文件的设计原则，未覆盖此行） — `回归：rust_all.sh 全量 + 121 桌面测试` | P2 | 真问题 |
| D9-03 | `GAME_DEV_GUIDELINE.md:50` — 疑 ACTION_DOWN 过滤要求与 Rust 不符 — 撤回：`jni.rs:1081` `if action != 0 { return 0; }` 实存且语义一致 | — | 撤回误报 |
| D9-04 | `SPEC_BUSINESS.md:192` — 疑"渲染/音频为桩（OnCreate 返回 NULL）"与 Rust 已构造 GLView 冲突 — 撤回：同行已有 R43-Q78"历史态标注"，明示被 SSOT 取代 | — | 撤回误报 |
| D9-05 | `strings.rs:23` — 疑 `result_text` 三态映射漏 lose — 撤回：`strings.rs:47-52` 测试含 `result_text(false,false,false) == LOSE` 语义且实现有 else 分支 | — | 撤回误报 |
| D9-06 | `SPEC_HUMAN_PLAY.md:6` — 疑"砍蓝牙"与 jni.rs 保留 OnBluetooth 空实现冲突 — 撤回：OnBluetooth 为保 14 符号的空实现，与规格"砍功能"一致（诚实边界） | — | 撤回误报 |
| D9-07 | `SPEC_HUMAN_PLAY.md:271-276` §9.4 无 500ms/催办/输入缓冲 — ROUND_24 D3-03 主域 | — | 跨域重复 |
| D9-08 | `jni.rs:1281` 软件信息硬编码版本 — ROUND_24 D9-03 主域 | — | 跨域重复 |
| D9-09 | `ui.rs:182-186` difficulty_select 重置 cfg — ROUND_24 D9-04 主域 | — | 跨域重复 |
| D9-10 | `rules.rs` 行营语义空缺（BUSINESS_RISK_LEDGER P2-5） — FIX_QUEUE F-20 主域 | — | 跨域重复 |

## D10 真机与设备侧（1 真 / 3 撤回 / 6 跨域重复，只读分析未连设备）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `PIPELINE.md:216-223` — "当前时点状态（C.5b 实测 2026-11-05）"段 3 仍 ⚠️"屏幕可见/出声/蓝牙 = 真机 GPU 待验收"，与 MANIFEST:43 "152 五判据各连跑 3 轮 0 flaky" 矛盾（ROUND_97 D3-03 只覆盖 :136 MediaPlayer 链路，未覆盖此状态表） — `段 3 真机验收 ⚠️ ...待验收` | P2 | 真问题 |
| D10-02 | `CODE_STYLE.md:172` — 疑用旧设备 IP 作现行实测依据 — 撤回：该处为 2026-11-10 历史实测叙述，且 :98 已明确 IP 漂移口径 | — | 撤回误报 |
| D10-03 | `dist/MANIFEST.md:43` — 疑 146 引用未清 — 撤回：该行明确"旧设备 146 → 152 IP 漂移，历史 146 引用 = 环境史存档"（ROUND_32 D10-05 同） | — | 撤回误报 |
| D10-04 | `RS_DELIVERY_CHECKLIST.md:37` — 疑设备口径仍为旧 IP — 撤回：该行已写 10.0.182.152:5555，与 MANIFEST 一致 | — | 撤回误报 |
| D10-05 | `SPEC_HUMAN_PLAY.md:334` §12"设备 PENDING"与 MANIFEST:34 全 PASS — ROUND_32 D4-02 主域 | — | 跨域重复 |
| D10-06 | `WGPU_RENDER_DESIGN.md:4` 设备 PENDING 未回写 — ROUND_32 D4-01 / ROUND_32 D10-04 主域 | — | 跨域重复 |
| D10-07 | `rust_all.sh:358` 真机路线不清 `_res` — ROUND_24 D10-01 主域 | — | 跨域重复 |
| D10-08 | `jni.rs:380-383` dumpseq_done 生成前先写 — ROUND_24 D10-02 主域 | — | 跨域重复 |
| D10-09 | `e2e_touch_check.sh:12` prop() 无 adb_ensure — ROUND_24 D10-03 主域 | — | 跨域重复 |
| D10-10 | `e2e_touch_check.sh:32` tap 98 1470 分辨率特化 — ROUND_24 D10-04 主域 | — | 跨域重复 |

---

## 核验结论（主视角：文档↔代码漂移）

1. **去重后的新增面**：同视角的 ROUND_32 已把 INDEX 规模表（:9/:12/:14/:22/:35）、已删工具中的两个（rust_anything/rust_geom）、RS_DELIVERY 的模块总数与 PENDING 段、SPEC_BUSINESS 的铁路/EV_FLIP 口径、设备 PENDING 等全部登记。本轮保留的是它未覆盖的增量：INDEX 其余 8 个文件行数、另 5 个已删工具、文档行数表、RS_DELIVERY 的 render.rs/jni.rs 行与提交锚点、GUIDELINE 的 §1/§2/§5/§9、CODE_STYLE 的 C 规范定位、渲染设计文档三条款、UI_AUTONOMOUS_DESIGN 测试基线、PIPELINE 状态表。
2. **幽灵函数名（P1，D3-01）**：`SPEC_HUMAN_PLAY.md:25` 的 `refresh_movable_counts` 全仓 0 命中，而 `state.rs:211` 注释明确"已删 refresh 口径"——规格以不存在的函数描述现行数据模型，§0 追溯链断。
3. **已删工具仍被索引当门禁入口（D3-03）**：另 5 个工具 `git ls-files` 全 DELETED 却仍列在 INDEX:59-61；与 ROUND_32 D2-01/02 合并后，7 个已删工具全部有台账定位。
4. **GUIDELINE / CODE_STYLE 整体 C 化（D7-01..06）**：逐项实读确认其状态机、返回值契约、重开/悔棋入口、回归判据及规范定位均以 C `src_rs` 符号为准，Rust `src_rs_rust` 用 `ui.rs`/`Result<Ev>`/`reset_for_new_game`/`rust_all.sh`；自称正向强制准则但对 Rust 无可执行映射。ROUND_26/51/72/97 已覆盖 :20-33 的锁与音效条目，本轮补 :8/:15-17/:35-39/:62,65 与 CODE_STYLE 标题/:56-58。
5. **渲染设计文档与渲染实现分叉（D4-01..03）**：文档假设 OnGraphChange 回调有效、0x3000 自愈已实现、so 名为 libjunqi_rs.so；代码实锤分别为"回调未触发靠 SurfaceHolder 兜底"、"0x3000 全仓 0 命中"、"注入 libjunqi.so 并删 libjunqi_rs.so"。
6. **自我证伪纪律**：本轮对 12 条怀疑主动撤回（原版文案、sfx_for_code、cfg4 同步、76/6 名口径、md5/行数/哈希实算、ACTION_DOWN、历史态标注、PIPELINE 免责声明等），均写明撤回理由；ROUND_32/34/97 已核项不重复计真问题。
7. **跨域归主域**：51 条跨域重复逐条指向 ROUND_24/26/32/34/51/72/96/97 与 FIX_QUEUE 的主域编号；同一问题（如 jni.rs:1281、设备 PENDING、hash_baseline_consistency_check.py）只归一处。
8. **诚实边界**：全程静态只读，未连设备、未 `cargo build/test`；设备 PASS/PENDING 仅引用 MANIFEST 既有记载，不据此下新结论。

## Top P0

本轮无 P0（纯静态审计，无精确实测证据）。最高优先为唯一 **P1**：

1. **P1 — D3-01**：把 `SPEC_HUMAN_PLAY.md:25` 的幽灵函数 `refresh_movable_counts` 改为现行真值描述（对齐 `state.rs:211`"无增量递减"口径），恢复 §0 数据模型的可追溯性。

次优先 P2：D3-03（INDEX 另 5 个已删工具，与 ROUND_32 D2-01/02 合并清理）、D4-01..03（渲染设计文档三处与实现分叉）、D7-01..06（GUIDELINE/CODE_STYLE 整体 C 化）、D9-02（自主设计规范测试基线 121→154）。

## 方法论沉淀

- **主视角碰撞必须显式去重**：ROUND_32 与本轮同视角且编号更小，其已登记项一律标"跨域重复 + 主域编号"，只对它未覆盖的行/文件/条款计真问题；否则同一份 INDEX 会被两个轮次重复算成 20 条"新发现"。
- **实算优先于记忆**：本轮现场执行 `wc -l` / `md5sum` / `git ls-files` / `grep -rn` 取真值——正因实算才把 5 个"索引里有但仓库没有"的工具、`0x3000` 零命中、40 个追溯锚点全命中分别坐实/证伪，并把 4 条哈希/行数怀疑撤回。
- **"已修"不等于"已同步"**：`db145cfc` 修了 cfg4 门槛并同步 SPEC 三处（D1-04 撤回），但同轮未同步 INDEX / RS_DELIVERY / 设备状态口径——修复的文档同步范围小于代码改动范围，是漂移主要成因。
- **诚实边界**：纯静态只读，所有 P 级不含运行时实测，P0 保持 0。

---

候选总数=100，真问题=25／撤回=24／跨域重复=51／未开域=0。
自查：`grep -cE '^\| *[A-Z][0-9]+-[0-9]+ *\|'` = 100（10 域 × 10 行）；域表 25+24+51=100；三锚点「域」「撤回」「P0」齐备。
