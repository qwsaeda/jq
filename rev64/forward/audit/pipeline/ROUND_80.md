# 对抗审计台账 ROUND 80

> 生成：2026-11-25 ｜ 任务书：`BRIEF_80.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：58 行 `??`（并发子代理写入的 `ROUND_25..79.md` + `ROUND_ANGLES.md` + `SUBAGENT_INSTRUCTIONS.md`；本轮仅新增本文件）｜ 方法：静态逐行审计（未连设备、未 cargo build/test）
> 本轮主视角：**API/ABI 契约（JNI 14 符号 / smali 声明 / 签名 / 导出对齐）**

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | JNI FFI 边界/global ref/panic 兜底 | 0 | 3 | 7 |
| D2 工具链门禁 | 14 符号计数/签名对账/守卫补丁 | 0 | 2 | 8 |
| D3 文档一致性 | 契约注释/规模口径/构建树路径 | 1 | 2 | 7 |
| D4 渲染 GL | native↔Java View 契约/方法描述符 | 0 | 3 | 7 |
| D5 事件规则 | OnEvent 导出消费/事件码 | 1 | 2 | 7 |
| D6 交付物包管理 | so 导出基准/前缀门/APK 对账 | 1 | 2 | 7 |
| D7 翻译忠实度 | C↔Rust JNI 逐参数对照 | 0 | 3 | 7 |
| D8 git 卫生与规范 | 审计资料入库/基准一致性 | 0 | 2 | 8 |
| D9 正向业务对齐 | 导出桩消费点/smali 调用链 | 0 | 4 | 6 |
| D10 真机与设备侧 | ABI 失败可观测性/属性判据 | 0 | 3 | 7 |
| **合计** | | **3** | **26** | **71** |

分级：**P0 = 0**（静态审计，无设备实测，按纪律不造 P0）／**P1 = 0**／**P2 = 2**／**P3 = 1**。
未开域：**0**（10 域全部开；本视角与 ROUND_30/55 同源，79 轮已把可复现池扫至极薄，真问题仅 3 条 NEW，其余如实记跨域重复/撤回，绝不把误报硬标真问题）。

> 去重口径：`↔ROUND_X` = 往轮已记录（含同视角 ROUND_55），标跨域重复不计新增真问题；四类之和严格 = 100。
> 本轮真问题 3 条均为 ROUND_55 之后新定位（OnEvent 零调用点、jni.rs 陈旧测试数、正向 APK 无前缀对账门）。

---

## D1 代码质量（0 真 / 3 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `jni.rs:604`/`:629`/`:633` — `board_snapshot` 三次独立 `with_lock`，sel/pending/棋盘来自不同临界区，渲染可拿撕裂快照 | — | 跨域重复（↔ROUND_24 D1-01） |
| D1-02 | `log.rs:157-158` — 同一函数连续两行 `#[cfg(target_os="android")]` 属性 | — | 跨域重复（↔ROUND_24 D1-03） |
| D1-03 | `log.rs:70` — `setprop()` 每次 `File::create` 私有目录探针，渲染循环每帧多次 I/O | — | 跨域重复（↔ROUND_24 D1-05） |
| D1-04 | `jni.rs:31-50` — `jni_guard!` panic 臂只 setprop + 返回默认值，不清 pending Java 异常 | — | 跨域重复（↔ROUND_55 D1-01） |
| D1-05 | `jni.rs:119-123` — `JNI_OnLoad` 保存 `G_VM` 无 `vm.is_null()` 校验；panic 臂返 0 | — | 跨域重复（↔ROUND_55 D1-02） |
| D1-06 | `jni.rs:712-714` — `call_clear()` 返回 bool 全丢弃，`setEGLContextClientVersion` 失败仍 return view | — | 跨域重复（↔ROUND_55 D1-03） |
| D1-07 | `jni.rs:303-308`/`:346-351` — `with_lock`/`with_game` 各复制一份 `Game` 懒初始化 | — | 跨域重复（↔ROUND_24 D1-09） |
| D1-08 | `jni.rs:747-758` 疑 OnDestroy 不删 global ref — 撤回：实读 `G_VIEW.swap(0)`+`G_ACTIVITY.swap(0)` 后经函数表 `DeleteGlobalRef` 双删，配对正确 | — | 撤回误报 |
| D1-09 | `jni.rs:31-50` 疑 `jni_guard!` 漏臂致某导出裸奔 — 撤回：jobject/jboolean/jint/void 四臂齐全，14 导出 + OnLoad 全覆盖 | — | 撤回误报 |
| D1-10 | `jni.rs:638`/`:736`/`:972` 疑 `_inner` 误带 `#[no_mangle]` 破坏 14 符号语义 — 撤回：14 个 `_inner` 均为私有 `fn`，`#[no_mangle]` 仅在 wrapper 层 | — | 撤回误报 |

## D2 工具链门禁（0 真 / 2 撤回 / 8 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D2-01 | `rust_all.sh:79-81` `[ "$S" = 14 ]` vs `rebuild_rust_apk.sh:35` `[ "$NSYM" -ge 14 ]` — ABI 契约两门禁口径漂移 | — | 跨域重复（↔ROUND_55 D2-01） |
| D2-02 | `rust_all.sh:79`/`rebuild_rust_apk.sh:34`/`build_phase23_so.sh:35` — 三道门只 `grep -c` 前缀行数，无逐名/签名对账 | — | 跨域重复（↔ROUND_55 D2-02） |
| D2-03 | `text_static_check.py:31` — 注释仍写「原版 32 位 15 个 On* 符号」，AGENTS 已改 14 口径 | — | 跨域重复（↔ROUND_55 D2-03） |
| D2-04 | `patch_rust_app_guards.sh:82-84` — 幂等判断「出现任一 `native_ok_guard_fixed` 即整段跳过」，部分打补丁永不补齐 | — | 跨域重复（↔ROUND_55 D2-04） |
| D2-05 | `rust_all.sh:337-339` — loadsave/undotest/replaytest 结果属性 `"fail"` 也算 PASS | — | 跨域重复（↔ROUND_24 D2-01） |
| D2-06 | `rust_all.sh:59` — 测试门禁「至少 1 条 ok」即可，不校验总数 | — | 跨域重复（↔ROUND_24 D2-02） |
| D2-07 | `rust_all.sh:244-253` — gametest 只验 `ok:*\|dark:*` 格式，全和棋也 PASS | — | 跨域重复（↔ROUND_24 D2-03） |
| D2-08 | `game_dev_pipeline.sh:74` — G1 走 `--quick` 不代表全量测试通过 | — | 跨域重复（↔ROUND_24 D2-06） |
| D2-09 | 疑 `jni_export_align_check.py` 覆盖正向 Rust so — 撤回：实读该文件 `ORIG=/tmp/orig/.../armeabi`、`TRANS=rev64/dist/libjunqi_arm32_aligned.so`，用 `Java_com_cnvcs_App_*`，纯 32 位逆向侧，与 qwsaeda 无关 | — | 撤回误报 |
| D2-10 | 疑 `build_phase23_so.sh:35` `grep -c` 假绿 — 撤回：实读 `CN=14`（`_App_` 精确）+ `QW=0` 双条件同时成立（↔ROUND_55 D2-05） | — | 撤回误报 |

## D3 文档一致性（1 真 / 2 撤回 / 7 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D3-01 | `jni.rs:4` — 注释称「桌面 cargo test 不链接 jni（纯逻辑层 **41 测试**不受影响）」，实仓已 152 测试；ROUND_24/55 只修 `INDEX_FORWARD.md:28` 的 135，未覆盖此文件内嵌陈旧数字 | P3 | **真问题（NEW）** |
| D3-02 | `jni.rs:1` 称「smali 侧 0 改动」，但 `patch_rust_app_guards.sh:74-124` 明确改写 `App.smali` + manifest | — | 跨域重复（↔ROUND_55 D3-01） |
| D3-03 | AGENTS 指定树 `/tmp/opencode/jq_apk/rs_a64/dec_rs`，`rebuild_rust_apk.sh:12` 用 `$WORK/dec_rs`；两树分叉 | — | 跨域重复（↔ROUND_55 D3-02） |
| D3-04 | `jni.rs:6`/`:11` 称「其余 13 个内部调纯逻辑层」，但 OnInput/OnResult/OnGraphCreate 为空转 | — | 跨域重复（↔ROUND_55 D3-03） |
| D3-05 | `INDEX_FORWARD.md:28` 记「8,092 行 / 135 测试」，实为 ~10k 行 / 152 测试 | — | 跨域重复（↔ROUND_24 D3-01） |
| D3-06 | `EXPERIENCE_LOG.md:7857` 记 150 测试 vs `INDEX_FORWARD.md:28` 仍 135，互矛盾 | — | 跨域重复（↔ROUND_24 D3-02） |
| D3-07 | `SPEC_HUMAN_PLAY.md:271-276` §9.4 未写 500ms 应着延迟 / 催办 / 输入缓冲 | — | 跨域重复（↔ROUND_24 D3-03） |
| D3-08 | `save.rs:3` 模块头称「重建强制 revealed=1」vs `:123` 实现「删掉强制全翻开」 | — | 跨域重复（↔ROUND_24 D3-04） |
| D3-09 | 疑 `MANIFEST.md:23` so 符号前缀与 APK 包名 `com.qwsaeda` 不符 — 撤回：ROUND_55 D3-04 python zipfile 实读 so 含 qwsaeda + JNI_OnLoad、无 cnvcs | — | 撤回误报 |
| D3-10 | 疑 `Cargo.toml:9-10` 设 `panic="abort"` 致 catch_unwind 失效 — 撤回：实读仅 `opt-level=3`，默认 unwind，jni_guard 生效 | — | 撤回误报 |

## D4 渲染 GL（0 真 / 3 撤回 / 7 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D4-01 | `wgpu_thread.rs:209`/`:222` — `cached_size` 首帧缓存后永不重读，surface 重建/旋转后按旧尺寸渲染 | — | 跨域重复（↔ROUND_24 D4-01） |
| D4-02 | `wgpu_thread.rs:121` — `attach_current_thread()` 无对应 detach，Activity 重建新增永久 attach 线程 | — | 跨域重复（↔ROUND_24 D4-02） |
| D4-03 | `render/gles.rs:21-30` — `button_hit` 仍 `vx/view_w` 朴素归一化，不走唯一真值 ViewTransform | — | 跨域重复（↔ROUND_24 D4-03） |
| D4-04 | `asset.rs:699` — 选中框只在 `!c.is_empty()` 时画，点空格（合法落点）无反馈 | — | 跨域重复（↔ROUND_24 D4-04） |
| D4-05 | `asset.rs:170` `WINDOW_MS=320` vs `jni.rs:9-11` 注释 260ms，口径漂移 | — | 跨域重复（↔ROUND_24 D4-05） |
| D4-06 | `render/gpu.rs:375` — `quads.is_empty()` 直接 `None` → 记 `cpu_fallback`，合法空场景误判 | — | 跨域重复（↔ROUND_24 D4-06） |
| D4-07 | `wgpu_thread.rs:300` — 帧末固定 `sleep(400ms)`（≈2.5fps） | — | 跨域重复（↔ROUND_24 D4-07） |
| D4-08 | 疑 native `setEGLContextClientVersion` 在 Java 侧缺方法 → NoSuchMethodError — 撤回：实读 `GLView.smali:494` `.method public setEGLContextClientVersion(I)V`，与 `jni.rs:712` 一致 | — | 撤回误报 |
| D4-09 | 疑 `jq_show_dialog` 调 `showInfo` 签名不匹配 — 撤回：实读 `App.smali:100` `.method public static showInfo(Ljava/lang/String;Ljava/lang/String;)V` 与 `jni.rs:89` `(Ljava/lang/String;Ljava/lang/String;)V` 一致 | — | 撤回误报 |
| D4-10 | 疑 `canvas.rs:43-45` `createBitmap` 描述符错 — 撤回：`([IIILandroid/graphics/Bitmap$Config;)Landroid/graphics/Bitmap;` 为 Android 标准公开 API 描述符 | — | 撤回误报 |

## D5 事件规则（1 真 / 2 撤回 / 7 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D5-01 | `jni.rs:972-1004` + `App.smali:65` — OnEvent 是 14 导出之一且内部实现完整（73 名查表/EventCounter/sfx），但全仓 smali 仅 `:65` 一处 native **声明、零调用点**（`grep -rn 'App;->OnEvent' smali/` 无命中）；`jni.rs:980` 注释亦自承「smali 声明但未主动调用」。→ 73 名表/事件计数的「生产消费者」实际不可达，ABI 契约上的 export-without-caller | P2 | **真问题（NEW）** |
| D5-02 | `jni.rs:976` — OnEvent 形参 `_value` 全函数零消费，C `jni_bridge.c:3864-3878` 传入 value → 同签名不同语义 | — | 跨域重复（↔ROUND_55 D5-01/D7-01） |
| D5-03 | `jni.rs:987-989` — 任意 jstring 命中 `name_to_73_index` 并写 EventCounter，无格式校验 | — | 跨域重复（↔ROUND_55 D5-02） |
| D5-04 | `gametest.rs:75-106` — 双 AI 60 局全收束和棋，胜/困毙分支零覆盖 | — | 跨域重复（↔ROUND_24 D5-03） |
| D5-05 | `jni.rs:1479` — 连点只保留最后 cell（`set_pending(Some(cell))` 覆盖） | — | 跨域重复（↔ROUND_24 D5-04） |
| D5-06 | `jni.rs:190` — `ai_force_due` 把 due 设 now，AI 可早于 320ms 动画落子 | — | 跨域重复（↔ROUND_24 D5-05） |
| D5-07 | `jni.rs:952-953` — `ai_pick=None` 时 `my_turn` 恒 false，pending_cell 永不兑现也不清空 | — | 跨域重复（↔ROUND_24 D5-06） |
| D5-08 | `jni.rs:884` — 第二步 `take_selected()` 先消费选中态，`can_move` 失败须重选起点 | — | 跨域重复（↔ROUND_24 D5-07） |
| D5-09 | 疑 OnEvent 仍是 with_lock 空实现、73 名表仅自证 — 撤回：实读 `:987-989` 已接 `name_to_73_index`/`code_for_event_name`/`sfx_for_name`（调用点缺失单列 D5-01，不重复） | — | 撤回误报 |
| D5-10 | 疑 `OnKey` 的 `getAction`/`getKeyCode` 描述符错 — 撤回：`jni.rs:1032-1033` 用 `()I`，与 Android `KeyEvent` API 一致 | — | 撤回误报 |

## D6 交付物包管理（1 真 / 2 撤回 / 7 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D6-01 | `phase_jni_prefix_check.py:22-27` `EXPECT` 仅列 phase0-3（dex=`com/cnvcs/` + so=`Java_com_cnvcs_App_*`）；正向 APK `dist/phase_rs_rust.apk`（`com.qwsaeda.junqirs`）**不在任何 dex↔so 前缀/符号对账门内**，仅靠 `rust_all.sh:79`/`rebuild_rust_apk.sh:34` 的前缀计数 → 正向 APK 包名/导出漂移无门禁 | P2 | **真问题（NEW）** |
| D6-02 | `MANIFEST.md:17` 64 位 so 基准仍指 C 树 `src_rs/dist/libjunqi_rs.so`，Rust 交付 so 实为 `target/aarch64-linux-android/release/` | — | 跨域重复（↔ROUND_24 D6-01） |
| D6-03 | `rebuild_rust_apk.sh:74-76` 全量拷贝 spak_res（含非纹理素材）入 assets，与 63 张 refs 清微分叉 | — | 跨域重复（↔ROUND_24 D6-02） |
| D6-04 | `build_phases.sh:89-108` `inject_spak_res` 按 refs 注入，与 Rust APK 全量口径分叉 | — | 跨域重复（↔ROUND_24 D6-03） |
| D6-05 | `hash_baseline_consistency_check.py:66-80` 只核 Rust APK 三处 + phase3 两处，phase0/1/2 md5 从不实算 | — | 跨域重复（↔ROUND_24 D6-04） |
| D6-06 | 三道符号门（`rust_all.sh:79`/`rebuild:34`/`build_phase23_so.sh:35`）无一处校验第 15 导出 `JNI_OnLoad` | — | 跨域重复（↔ROUND_55 D6-01） |
| D6-07 | `hash_baseline_consistency_check.py:66-80` 哈希门不校验 so 导出集合，改名并同步 md5 仍 PASS | — | 跨域重复（↔ROUND_55 D6-02） |
| D6-08 | `Cargo.toml:16-20` jni/wgpu 仅 android target，桌面 `cargo test` 不链接 JNI，14 导出无测试覆盖 | — | 跨域重复（↔ROUND_01 D6-07） |
| D6-09 | 疑 `phase_rs_rust.apk` 内 so 为 cnvcs 前缀 — 撤回：ROUND_55 D6-03 python zipfile 实读含 qwsaeda 符号、无 cnvcs | — | 撤回误报 |
| D6-10 | 疑 `rebuild_rust_apk.sh` STORE 前置缺压缩检查 — 撤回：实读 `:66-85` 已有 BAD_STORE 校验（ROUND_55 D6-09） | — | 撤回误报 |

## D7 翻译忠实度（0 真 / 3 撤回 / 7 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D7-01 | `jni.rs:976` vs `src_rs/jni_bridge.c:3864-3878` — `OnEvent.value` 参数语义分叉（Rust 忽略） | — | 跨域重复（↔ROUND_55 D7-01） |
| D7-02 | `SPEC_HUMAN_PLAY.md:358-359` §13 追溯矩阵未列新增回归 | — | 跨域重复（↔ROUND_24 D7-01） |
| D7-03 | `SPEC_BUSINESS.md:68` vs `state.rs:158` — 「同归」EV_DEAD/Eat 归属不一致 | — | 跨域重复（↔ROUND_24 D7-02） |
| D7-04 | `SPEC_HUMAN_PLAY.md:209` §7 仍写「重建强制 revealed=1」，与 `save.rs:123-125` 相反 | — | 跨域重复（↔ROUND_24 D7-06） |
| D7-05 | `gametest.rs:11-16` — `ai_step(_me)` 忽略参数，与 C `ai_step(me)` 语义漂移 | — | 跨域重复（↔ROUND_24 D7-04） |
| D7-06 | `save.rs:3` 模块头与 `:123` 实现矛盾 | — | 跨域重复（↔ROUND_24 D3-04） |
| D7-07 | `rules.rs:225` `mines_cleared[me as usize]` 依赖 Side 判别值无 `#[repr(u8)]`，隐式 ABI 假设 | — | 跨域重复（↔ROUND_01 D5-02） |
| D7-08 | 疑 Rust 14 导出名与 C `jni_bridge.c` 不一致 — 撤回：实读两源 `grep` 14 名逐一同源（ROUND_55 D7-02） | — | 撤回误报 |
| D7-09 | 疑 `OnCreate` 返回 `Lcom/qwsaeda/GLView;` 与 Rust jobject 不匹配 — 撤回：`App.smali:59` ↔ `jni.rs:688` `VIEW_CLASS` ↔ `:732` `view.into_raw()` 三方一致 | — | 撤回误报 |
| D7-10 | 疑 so 含重复/多出口 `Java_com_qwsaeda_App_*` — 撤回：`nm -D --defined-only target/aarch64-linux-android/release/libjunqi_rs.so` 实读 14 个唯一名 + `JNI_OnLoad`，无重复 | — | 撤回误报 |

## D8 git 卫生与规范（0 真 / 2 撤回 / 8 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D8-01 | `git status --short` 实跑 58 行 `??`（并发子代理 ROUND_25..79 + 视角表/纪律文件未入库），新 clone 无纪律/台账可依 | — | 跨域重复（↔ROUND_55 D8-01 同型，规模扩大） |
| D8-02 | `.git/hooks/pre-commit` 仅校验三处哈希，不校验 `INDEX_FORWARD.md:28` 测试数/行数 | — | 跨域重复（↔ROUND_24 D8-01） |
| D8-03 | `install_hooks.sh`/`.git/hooks/pre-commit:3` — 钩子装本地不入版本库，clone 后需手动安装 | — | 跨域重复（↔ROUND_24 D8-02） |
| D8-04 | `git log` 提交 message 含「G0-G7 PASS」，FIX_QUEUE 待修队列需并列标注 | — | 跨域重复（↔ROUND_16-23 D8-01） |
| D8-05 | `ROUND_01.md:249` — `CODE_STYLE 口径更新**` 双星号未闭合 | — | 跨域重复（↔ROUND_16-23 D8-02） |
| D8-06 | `ROUND_02.md:25` 台账自称候选数与状态正则实计不一致 | — | 跨域重复（↔ROUND_16-23 D8-03） |
| D8-07 | `rev64/forward/audit/pipeline/` — BRIEF_01~99 共 99 个同模板任务书 tracked，ROUND 远少于 99 | — | 跨域重复（↔ROUND_16-23 D8-04） |
| D8-08 | `WGPU_RENDER_DESIGN.md`/`SPEC_*` 头部「当前态」与正文历史态未分区 | — | 跨域重复（↔ROUND_20-23 D8-05） |
| D8-09 | 疑本轮产生临时探针/临时例残留 — 撤回：全程只读命令，唯一写入 `ROUND_80.md`，未建任何探针文件 | — | 撤回误报 |
| D8-10 | 疑审计基准提交与同视角 ROUND_55 漂移 — 撤回：两轮均 `git rev-parse --short HEAD` = `db145cfc` | — | 撤回误报 |

## D9 正向业务对齐（0 真 / 4 撤回 / 6 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D9-01 | `jni.rs:1008-1013` — OnInput 导出仅 `with_lock(空闭包)`，而 `TextDlg.smali:99`/`InputDlg.smali:104` 实调 → 文本输入契约有 caller 无行为 | — | 跨域重复（↔ROUND_55 D9-02） |
| D9-02 | `jni.rs:1618-1625` — OnResult `_req/_res/_data` 全忽略，`App.smali:259` 实传 Intent | — | 跨域重复（↔ROUND_55 D9-03） |
| D9-03 | `jni.rs:1531-1536` — OnBluetooth 空实现，`BtSpp$3.smali:255`/`BtReceiver.smali:26` 实调（范围砍蓝牙的诚实边界） | — | 跨域重复（↔ROUND_55 D9-04 撤回项） |
| D9-04 | `ui.rs:191` `newgame_confirm` 生产链零调用，死代码 | — | 跨域重复（↔ROUND_24 D9-01） |
| D9-05 | `ui.rs:285` `open_ingame_menu` 生产零调用，死代码 | — | 跨域重复（↔ROUND_24 D9-02） |
| D9-06 | `jni.rs:1281` 软件信息硬编码「版本 1.6.8」，无单一真值源 | — | 跨域重复（↔ROUND_24 D9-03） |
| D9-07 | `ui.rs:183` `difficulty_select` 无条件 `st.cfg=[1,1,1,1,1]`，GameSet 用户开关被静默重置 | — | 跨域重复（↔ROUND_24 D9-04） |
| D9-08 | `jni.rs:732` 疑 OnCreate 错误路径返回 null 致 Java `setContentView(null)` — 撤回：成功路径 `view.into_raw()` 非 null；null 仅在 from_raw/new_object 失败的 `:674`/`:700`，属正确早退 | — | 撤回误报 |
| D9-09 | 疑 active 树 `dec_rs` 仍有 `s_native_ok` 坏守卫 — 撤回：实跑 python 统计 `bad_guard_count=0`，12 处已补为 `:cond_0` 形态（`:565-569`） | — | 撤回误报 |
| D9-10 | 疑 OnGraphChange 无 smali caller 致 view 尺寸永不同步 — 撤回：active `dec_rs/App.smali:569`、stale `rs_a64/dec_rs/App.smali:524` 均有 `invoke-static` 调用 | — | 撤回误报 |

## D10 真机与设备侧（0 真 / 3 撤回 / 7 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D10-01 | `rust_all.sh:159-163` — 设备侧只比对 installed so md5，无门禁读 `s_native_ok`/`jq.jni_panic`；ABI 绑定失败不可观测 | — | 跨域重复（↔ROUND_55 D10-01） |
| D10-02 | `rust_all.sh:358` — 真机路线 `rm -f jq_hook_*` 不清 `jq.<name>_res`，混用路线残留抑制钩子 | — | 跨域重复（↔ROUND_24 D10-01） |
| D10-03 | `jni.rs:375-378` — `jq.dumpseq_done` 在内容生成前先写，setprop 失败则每进程重放转储 | — | 跨域重复（↔ROUND_24 D10-02） |
| D10-04 | `e2e_touch_check.sh:12` — `prop()` 无 `adb_ensure` 自愈，半离线返回错误串被当属性值 | — | 跨域重复（↔ROUND_24 D10-03） |
| D10-05 | `e2e_touch_check.sh:32-36` — tap `98 1470` 为 900×1600 特化，未先核 `wm size` | — | 跨域重复（↔ROUND_24 D10-04） |
| D10-06 | `rust_all.sh:173-176` — `wait_prop` 15 次固定 1s 无总超时保护 | — | 跨域重复（↔ROUND_24 D10-05） |
| D10-07 | `rust_all.sh:319` — 「无 Fatal」只 grep 三模式，SIGABRT/tombstone/ANR 漏检 | — | 跨域重复（↔ROUND_01 D10-04） |
| D10-08 | 疑设备离线致本轮 ABI 无法验证 — 撤回：纪律禁连设备，APK 内 so 已用静态 `nm -D` 实读 14+qwsaeda+JNI_OnLoad，不外推设备态 | — | 撤回误报 |
| D10-09 | 疑 `JNI_OnLoad` panic 臂返 0 必触发 loadLibrary 抛错 — 撤回：当前闭包仅原子 store + `JNI_VERSION_1_6` 常量，无 panic 路径（ROUND_55 D10-03） | — | 撤回误报 |
| D10-10 | 疑交付 so 缺 `JNI_OnLoad` 导出致渲染线程 attach 静默失败 — 撤回：`nm -D target/aarch64-linux-android/release/libjunqi_rs.so` 实读含 `JNI_OnLoad`（1 个），当前交付未缺（门禁缺口单列 D6-06） | — | 撤回误报 |

---

## 核验结论（对主视角「API/ABI 契约」逐条回答）

1. **14 个 Java 导出是否与 smali 14 个 native 声明逐名对齐？** —— 是。`jni.rs:1540-1634` 14 个 `#[no_mangle] pub extern "C"` ↔ `dec_rs/.../App.smali:56-96` 14 个 `.method native` ↔ C 参考 `jni_bridge.c`，三方逐名一致；`nm -D --defined-only` 实读正向 so = 14 唯一 `Java_com_qwsaeda_App_*` + `JNI_OnLoad`（D7-10 撤回）。第 15 个 `JNI_OnLoad` 为质量导出，与「14 业务符号」口径不冲突。
2. **签名/描述符是否一致？** —— 抽样一致：`OnCreate(Activity)→GLView`（smali:59 ↔ `jni.rs:1541` ↔ `VIEW_CLASS:688` ↔ `:732`）、`OnGraphChange(II)V`（smali:68 ↔ `jni.rs:1609`）、`OnEvent(String,String)V`（smali:65 ↔ `jni.rs:1572`）、`showInfo(String,String)V`（smali:100 ↔ `jni.rs:89`）、`setEGLContextClientVersion(I)V`（GLView.smali:494 ↔ `jni.rs:712`）、`createBitmap`/`lockCanvas`/`drawBitmap` 描述符（canvas.rs:43/51/65）均为 Android 标准 API。**但无自动化逐名/描述符对账**（D2-02），且正向 APK 不在任何 dex↔so 前缀门内（D6-01 NEW）。
3. **导出是否全有实际行为 / 有 caller？** —— 三类缺口：① OnEvent 实现完整但 smali 零调用点（D5-01 NEW）；② OnInput/OnResult/OnBluetooth 有 caller 但空转/全忽略（D9-01/02/03，诚实边界）；③ OnGraphCreate 有 caller 但空实现。注释「其余 13 个内部调纯逻辑层」夸大覆盖口径（D3-04）。
4. **门禁是否真正守 ABI？** —— 部分。三道门只数前缀行数（D2-02），`=14` vs `-ge 14` 口径漂移（D2-01）、无一处校验 `JNI_OnLoad`（D6-06 跨域）、哈希门不校验导出集合（D6-07 跨域）、正向 APK 无 dex↔so 前缀门（D6-01 NEW）。
5. **smali 侧守卫是否守住 `UnsatisfiedLinkError`？** —— 活动树 `dec_rs` 实跑 `bad_guard_count=0`、12 处已补为 `:cond_0` 早退（D9-09 撤回）；AGENTS 指定的陈旧 `rs_a64/dec_rs` 仍坏守卫 + `setRenderer`（ROUND_55 D3-02/D9-10 跨域，本轮不重复 NEW）。
6. **panic 兜底是否安全？** —— `jni_guard` 四臂齐全、无 `_inner` 误导出（D1-09/D1-10 撤回），但 panic 路径不清 pending Java 异常（D1-04 跨域）、`JNI_OnLoad` 无 null 校验（D1-05 跨域）。
7. **文档自洽？** —— `jni.rs:4` 内嵌「41 测试」是 ROUND_24/55 修 `INDEX_FORWARD.md` 时遗漏的第二处陈旧数字（D3-01 NEW）；`jni.rs:1`「smali 0 改动」、`:6/:11`「13 个调逻辑层」为已知夸大（D3-02/04 跨域）。

## Top P0

本轮无 P0（静态审计，未连设备、未跑 cargo，无精确实测支撑数据丢失/崩溃级判定）。

**优先修复（均需人工核定/桌面复验，不冒充实测）**：
1. **P2 — `jni.rs:972-1004` + `App.smali:65`（D5-01）**：OnEvent 是唯一有完整实现却零 Java 调用点的导出；若「事件反馈/音效链」依赖它，则生产环境 73 名表与 EventCounter 恒空。二选一定案：① 在 Java 事件产生点（如 `App.smali` 的 onEvent 或 native→Java 回调）真正接线调用；② 明确标注为「预留导出」并从覆盖口径中剔除，避免假绿。
2. **P2 — `phase_jni_prefix_check.py:22-27`（D6-01）**：把正向 APK `dist/phase_rs_rust.apk` 纳入 dex↔so JNI 前缀/符号对账门（`EXPECT` 增 `phase_rs`：`dex=com/qwsaeda/` + so=`Java_com_qwsaeda_App_*` 14 名 + `JNI_OnLoad`），与三道计数门合并为「精确名集 + 描述符 + 前缀」单一真值源。
3. **P3 — `jni.rs:4`（D3-01）**：把「41 测试」改为动态口径（如「逻辑层测试，数量见 `INDEX_FORWARD.md`/`cargo test` 实跑」），避免硬编码数字再次漂移。

## 方法论沉淀

- **同视角深挖的边际收益**：ROUND_30/55 已把 API/ABI 视角扫至 24 真；本轮 80 仅得 3 条 NEW（OnEvent 零 caller、jni.rs 陈旧数字、正向 APK 无前缀门），其余 97 条为跨域重复/撤回，如实反映「审计成熟期」的边际收益，不硬凑真问题。
- **caller 清单交叉**：首次把 14 个 native 声明逐一对照 smali 全仓 `invoke-static` 调用点，抓出 OnEvent 零调用（此前 ROUND_55 只验「实现已接线」未验「有人调」）；同时确认 OnInput/OnBluetooth 有 caller 但空实现属诚实边界。
- **静态 so 实证**：`nm -D --defined-only target/aarch64-linux-android/release/libjunqi_rs.so` 实读 14 唯一名 + `JNI_OnLoad`，桌面 `target/release/*.so` 为 0（android-only cfg 预期），区分「正向 so」与「逆向 32 位翻译体 so（`jni_export_align_check.py`/`translated_jni_check.py` 均只查 com.cnvcs）」，避免域混淆。
- **纪律**：3 真 / 26 撤回 / 71 跨域重复，四类之和 = 100；10 域全开但真问题极少，按「未达成就记少不凑数」执行；P0 = 0（静态审计，按纪律不造实测级判定）。
- **工作树**：唯一写入 `ROUND_80.md`，未改生产代码、未 `git add`/commit、未 cargo build/test、未连设备。

---

候选总数=100，真问题=3/撤回=26/跨域重复=71/未开域=0。
