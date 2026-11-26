# 对抗审计台账 ROUND 55

> 生成：2026-11-25 ｜ 任务书：`BRIEF_55.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：`?? rev64/forward/audit/pipeline/ROUND_ANGLES.md` / `?? SUBAGENT_INSTRUCTIONS.md`（仅此两项未跟踪，本轮未改）｜ 方法：静态逐行审计（未连设备、未 cargo build/test）
> 本轮主视角：**API/ABI 契约（JNI 14 符号 / smali 声明 / 签名 / 导出对齐）**

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | JNI 壳 FFI 边界/manual JNI 调用 | 5 | 1 | 4 |
| D2 工具链门禁 | 符号计数/签名对账/守卫补丁 | 4 | 1 | 5 |
| D3 文档一致性 | 契约口径注释/构建树路径/规模 | 3 | 1 | 6 |
| D4 渲染 GL | native↔smali View 契约 | 2 | 1 | 7 |
| D5 事件规则 | OnEvent 参数契约/事件码 | 2 | 1 | 7 |
| D6 交付物包管理 | so 导出基准/符号前缀 | 2 | 1 | 7 |
| D7 翻译忠实度 | C↔Rust JNI 逐参数对照 | 1 | 2 | 7 |
| D8 git 卫生与规范 | 审计资料入库/基准 | 1 | 0 | 9 |
| D9 正向业务对齐 | 导出桩消费点/屏态 | 3 | 1 | 6 |
| D10 真机与设备侧 | 属性判据/ABI 失败可观测性 | 1 | 2 | 7 |
| **合计** | | **24** | **11** | **65** |

分级：**P0 = 0**（静态审计，无设备实测，按纪律不造 P0）／**P1 = 0**／**P2 = 9**／**P3 = 15**。
未开域：**0**（10 域全部开；D8 本轮新发现仅 1 条，其余为往轮持续项，如实记少不凑数）。

> 去重口径：`↔ROUND_X` = 往轮已记录，标跨域重复不计新增真问题；四类之和严格 = 100。

---

## D1 代码质量（5 真 / 1 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `jni.rs:31-50` — `jni_guard!` 四臂 catch_unwind 触发后只 setprop + 返回默认值，**不清 pending Java 异常**；若 panic 发生在 JNI 调用中途，异常随 native 返回带出 → 下次 JNI 调用 abort，兜底反成新崩源 | P2 | 真问题（NEW） |
| D1-02 | `jni.rs:119-123` — `JNI_OnLoad` 保存 `G_VM` 无 `vm.is_null()` 校验；panic 臂返回 0 → JVM 判库加载失败 → smali `<clinit>` 捕获 `UnsatisfiedLinkError` 置 `s_native_ok=0` | P3 | 真问题（NEW） |
| D1-03 | `jni.rs:712-714` — `call_clear()` 返回 bool 全丢弃；`setEGLContextClientVersion`/`setContentView` 任一失败仍 `return view`，native↔Java View 契约静默破损 | P2 | 真问题（NEW） |
| D1-04 | `jni.rs:681-687` — Activity `new_global_ref` 失败仅清异常后继续，`G_ACTIVITY` 留 0 → `play_sfx_with_env` 恒早退，全部音效静默失效无诊断 | P3 | 真问题（NEW） |
| D1-05 | `jni.rs:982-985` — `read_jstring_raw` 取字符串**在** `exception_check/clear` **之前**；入口若已有 pending 异常，`GetStringUTFChars` 行为未定义 | P3 | 真问题（NEW） |
| D1-06 | `jni.rs:31-50` 疑 jni_guard 漏臂/重复臂 — 撤回：实读四臂 jobject/jboolean/jint/void 各一，14 导出 + JNI_OnLoad 全覆盖（↔ROUND_16 D1-N3、ROUND_18 正3 已修） | — | 撤回误报 |
| D1-07 | `jni.rs:604`/`:629`/`:633` — `board_snapshot` 三次独立 `with_lock`，sel/pending/棋盘来自不同临界区，渲染可拿撕裂快照 | P2 | 跨域重复（↔ROUND_24 D1-01） |
| D1-08 | `log.rs:157-158` — 同一函数连续两行 `#[cfg(target_os="android")]` 属性 | P3 | 跨域重复（↔ROUND_24 D1-03） |
| D1-09 | `log.rs:70` — `setprop()` 每次 `File::create` 私有目录探针，渲染循环每帧多次 I/O | P2 | 跨域重复（↔ROUND_24 D1-05） |
| D1-10 | `jni.rs:303-308`/`:346-351` — `with_lock`/`with_game` 各复制一份 `Game::get_or_insert_with` 懒初始化，新增字段易漏一处 | P3 | 跨域重复（↔ROUND_24 D1-09） |

## D2 工具链门禁（4 真 / 1 撤回 / 5 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D2-01 | `rust_all.sh:79-81` 用 `[ "$S" = 14 ]` 精确计数，而 `rebuild_rust_apk.sh:35` 用 `[ "$NSYM" -ge 14 ]` — 同一 ABI 契约两条门禁口径漂移，多导出 1 符号时 G1 FAIL 但打包链 PASS | P2 | 真问题（NEW） |
| D2-02 | `rust_all.sh:79` / `rebuild_rust_apk.sh:34` / `build_phase23_so.sh:35-36` — 全部只 `grep -c` 前缀行数，**无任何工具**把 14 导出名/签名与 smali 14 个 native 描述符逐名对账（nm 只给名字不给签名） | P2 | 真问题（NEW） |
| D2-03 | `text_static_check.py:31` — 注释仍写「原版 32 位 so 15 个 On* 符号，nm -D 实锤」，但 AGENTS.md 已口径修正为 14；`known_sym` 实际只放 1 个前缀串 | P3 | 真问题（NEW） |
| D2-04 | `patch_rust_app_guards.sh:82-84` — 幂等判断是「文件里出现任一 `native_ok_guard_fixed` 就整段跳过」，部分打补丁的树（如只补 1/12）永不补齐余下守卫，而 `:122` 的 `assert fixed>=10` 只在首次进入时生效 | P2 | 真问题（NEW） |
| D2-05 | `build_phase23_so.sh:35-36` 的 `grep -c "Java_com_qwsaeda"` 疑过弱致假绿 — 撤回：`CN=14`（精确 `_App_` 前缀）+ `QW=0` 双条件同时成立，当前无改名保前缀假 PASS 实例 | — | 撤回误报 |
| D2-06 | `rust_all.sh:337-339` — loadsave/undotest/replaytest 只要结果属性非 NONE，钩子写 `"fail"` 也算 PASS | P2 | 跨域重复（↔ROUND_24 D2-01） |
| D2-07 | `rust_all.sh:59` — 测试门禁「至少 1 条 ok」即可，不校验 152 总数 | P2 | 跨域重复（↔ROUND_24 D2-02） |
| D2-08 | `rust_all.sh:244-253` — gametest 只验 `ok:*\|dark:*` 格式，全和棋也 PASS | P2 | 跨域重复（↔ROUND_24 D2-03） |
| D2-09 | `e2e_touch_check.sh:29-57` — E2E 未覆盖 pending_cell 缓冲 + `ai_force_due` 催办路径 | P2 | 跨域重复（↔ROUND_24 D2-05） |
| D2-10 | `game_dev_pipeline.sh:74` — G1 走 `--quick` 不代表全量测试；`e2e_touch_check.sh:26-27,54-55` 固定 `sleep 4` 违反 CODE_STYLE §11 | P3 | 跨域重复（↔ROUND_24 D2-06/D2-08） |

## D3 文档一致性（3 真 / 1 撤回 / 6 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D3-01 | `jni.rs:1` 称「smali 侧 0 改动」，但 `patch_rust_app_guards.sh:74-124` 明确改写 `App.smali`（12 处 native 守卫）+ `AndroidManifest.xml` — 契约自述与打包链矛盾 | P3 | 真问题（NEW） |
| D3-02 | AGENTS.md 指定构建树 `/tmp/opencode/jq_apk/rs_a64/dec_rs`，`rebuild_rust_apk.sh:12` 实际用 `$WORK/dec_rs`；两树已分叉（前者 12 个 native 调用点仍为坏守卫且 `setRenderer` 未删，后者已修 12 处） | P3 | 真问题（NEW） |
| D3-03 | `jni.rs:11` 称「其余 13 个内部调纯逻辑层」，但 `OnInput:1008-1013`/`OnResult:1618-1625`/`OnGraphCreate:1605` 为空转或全参数忽略 — 导出覆盖口径夸大 | P3 | 真问题（NEW） |
| D3-04 | 疑 `MANIFEST.md:23` 的 so 符号前缀与 APK 包名 `com.qwsaeda` 不符 — 撤回：python zipfile 实读 `dist/phase_rs_rust.apk` 内 so 含 `Java_com_qwsaeda_App_OnCreate` + `JNI_OnLoad`，无 cnvcs 符号 | — | 撤回误报 |
| D3-05 | `INDEX_FORWARD.md:28` 记「8,092 行 / 135 测试」，实为 ~10k 行 / 152 测试 | P2 | 跨域重复（↔ROUND_24 D3-01） |
| D3-06 | `EXPERIENCE_LOG.md:7857` 记 150 测试 vs `INDEX_FORWARD.md:28` 仍 135，两文档互矛盾 | P3 | 跨域重复（↔ROUND_24 D3-02） |
| D3-07 | `SPEC_HUMAN_PLAY.md:271-276` §9.4 未写 500ms 应着延迟 / 催办 / 输入缓冲 | P3 | 跨域重复（↔ROUND_24 D3-03） |
| D3-08 | `save.rs:3` 模块头称「重建强制 revealed=1」vs `:123` 实现「删掉强制全翻开」 | P2 | 跨域重复（↔ROUND_24 D3-04） |
| D3-09 | `jni.rs:9-11` 注释称「动画先播完→AI 应着」vs `ai_force_due():190` 把 due 设 now | P2 | 跨域重复（↔ROUND_24 D3-05） |
| D3-10 | `MANIFEST.md:17` 64 位 so 基准仍指 C 树 `src_rs/dist/libjunqi_rs.so`，与 `:23` Rust APK so 双基准并存 | P2 | 跨域重复（↔ROUND_24 D6-01） |

## D4 渲染 GL（2 真 / 1 撤回 / 7 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D4-01 | AGENTS 指定树 `/tmp/.../rs_a64/dec_rs/smali/com/qwsaeda/App.smali:349` 仍 `invoke-virtual ... GLView->setRenderer(App)`，与 `jni.rs:729` 注释「setRenderer 已在 smali 移除，native 独占 Surface」直接冲突 → 双渲染路径/0x3003 风险（活动树 `dec_rs:370` 已删） | P2 | 真问题（NEW） |
| D4-02 | `patch_rust_app_guards.sh:5-7` 断言「setRenderer 已移除 → mGLThread 永不创建」，但 `rs_a64/.../GLView.smali:565` `setRenderer` 会建 GLThread — 补丁注释与所操作树不一致 | P3 | 真问题（NEW） |
| D4-03 | 疑 native `new_object` 调 `setEGLContextClientVersion(I)V` 在 Java 侧缺方法 → NoSuchMethodError — 撤回：`rs_a64/.../GLView.smali:494` 存在 `.method public setEGLContextClientVersion(I)V`，与 `jni.rs:712` 签名一致 | — | 撤回误报 |
| D4-04 | `wgpu_thread.rs:209`/`:222` — `cached_size` 首帧缓存后永不重读，surface 重建/旋转后按旧尺寸渲染 | P2 | 跨域重复（↔ROUND_24 D4-01） |
| D4-05 | `wgpu_thread.rs:121` — `attach_current_thread()` 无对应 detach，Activity 重建新增永久 attach 线程 | P2 | 跨域重复（↔ROUND_24 D4-02） |
| D4-06 | `render/gles.rs:21-30` — `button_hit` 仍 `vx/view_w` 朴素归一化，不走唯一真值 ViewTransform（死代码） | P3 | 跨域重复（↔ROUND_24 D4-03） |
| D4-07 | `asset.rs:699` — 选中框只在 `!c.is_empty()` 时画，点空格（合法落点）无反馈 | P3 | 跨域重复（↔ROUND_24 D4-04） |
| D4-08 | `asset.rs:170` `WINDOW_MS=320` vs `jni.rs:9-11` 注释 260ms，动画窗口口径漂移 | P3 | 跨域重复（↔ROUND_24 D4-05） |
| D4-09 | `render/gpu.rs:375` — `quads.is_empty()` 直接 `None` → 记 `cpu_fallback`，合法空场景被误判 | P3 | 跨域重复（↔ROUND_24 D4-06） |
| D4-10 | `wgpu_thread.rs:300` — 帧末固定 `sleep(400ms)`（≈2.5fps），与真人对局节奏目标不符 | P3 | 跨域重复（↔ROUND_24 D4-07） |

## D5 事件规则（2 真 / 1 撤回 / 7 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D5-01 | `jni.rs:976` — OnEvent ABI 暴露 `jstring value` 但形参 `_value` 全函数零消费；C 侧 `jni_bridge.c:3864-3878` 把 `value` 传入 `on_event(n,v,env)` — 同签名不同语义 | P3 | 真问题（NEW） |
| D5-02 | `jni.rs:987-990` — 任意 jstring 都能命中 `code_for_event_name`/`name_to_73_index` 并写 `EventCounter`，无事件名格式校验；畸形名污染复盘统计 | P3 | 真问题（NEW） |
| D5-03 | 疑 OnEvent 仍空实现、73 名表仅自证 — 撤回：`jni.rs:972-1004` 已接 `name_to_73_index`/`code_for_event_name`/`sfx_for_name` 生产链（↔ROUND_02 D5-01、ROUND_04 D5-06 已修） | — | 撤回误报 |
| D5-04 | `jni.rs:243-291` — `inv_check` 已改动作内局部快照，历史跨调用 static 风险消除；本条仅登记历史 | — | 跨域重复（↔ROUND_24 D5-02，↔已修） |
| D5-05 | `gametest.rs:75-106` — 双 AI 60 局全收束到和棋，胜/困毙分支零覆盖，判据只验 `total==60` | P2 | 跨域重复（↔ROUND_24 D5-03） |
| D5-06 | `jni.rs:1479` — 连点只保留最后 cell（`set_pending(Some(cell))` 覆盖），先前输入静默丢失 | P2 | 跨域重复（↔ROUND_24 D5-04） |
| D5-07 | `jni.rs:190`/`:1480` — `ai_force_due` 把 due 设 now，AI 可早于 320ms 动画落子 | P2 | 跨域重复（↔ROUND_24 D5-05） |
| D5-08 | `jni.rs:952-953` — AI 因 `ai_pick=None` 未落子时 `my_turn` 恒 false，pending_cell 永不兑现也不清空 | P3 | 跨域重复（↔ROUND_24 D5-06） |
| D5-09 | `jni.rs:884` — 第二步 `take_selected()` 先消费选中态，`can_move` 失败则玩家须重选起点 | P3 | 跨域重复（↔ROUND_24 D5-07） |
| D5-10 | `rules.rs:225`/`:368` — `mines_cleared[me as usize]` 依赖 `Side` 判别值 0/1 无 `#[repr(u8)]`，隐式 ABI 假设 | P2 | 跨域重复（↔ROUND_01 D5-02） |

## D6 交付物包管理（2 真 / 1 撤回 / 7 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D6-01 | `build_phase23_so.sh:35-36` / `rebuild_rust_apk.sh:34` / `rust_all.sh:79` — 三道符号门只数 `Java_com_qwsaeda_App_*`，**无一处检查第 15 个导出 `JNI_OnLoad`**；缺它则 `G_VM=0`（`jni.rs:119`），渲染线程 attach 静默失败但门禁全绿 | P2 | 真问题（NEW） |
| D6-02 | `hash_baseline_consistency_check.py:66-80` — G4 哈希门只比 APK/文档 md5，不校验 so 导出集合；若重建 so 时符号被改名/剥离并同步文档 md5，门禁仍 PASS | P3 | 真问题（NEW） |
| D6-03 | 疑 `phase_rs_rust.apk` so 为 cnvcs 前缀与包名不符 — 撤回：python zipfile 实读 so 含 qwsaeda 符号、无 cnvcs（同 D3-04 证据） | — | 撤回误报 |
| D6-04 | `MANIFEST.md:17` 64 位 so 基准指向 C 树，Rust 交付 so 实为 `target/aarch64-linux-android/release/` | P2 | 跨域重复（↔ROUND_24 D6-01） |
| D6-05 | `rebuild_rust_apk.sh:74-76` 全量拷贝 spak_res（含非纹理素材）入 assets，与 63 张 refs 清单口径分叉 | P3 | 跨域重复（↔ROUND_24 D6-02） |
| D6-06 | `build_phases.sh:89-108` `inject_spak_res` 按 refs 注入，与 Rust APK 全量口径分叉 | P3 | 跨域重复（↔ROUND_24 D6-03） |
| D6-07 | `hash_baseline_consistency_check.py:66-80` 只核 Rust APK 三处 + phase3 两处，phase0/1/2 md5 从不实算 | P3 | 跨域重复（↔ROUND_24 D6-04） |
| D6-08 | `Cargo.toml:16-20` — jni/wgpu 仅 android target，桌面 `cargo test` 不链接 JNI，14 导出无测试覆盖（结构性盲区） | P3 | 跨域重复（↔ROUND_01 D6-07） |
| D6-09 | `rebuild_rust_apk.sh:66-85` STORE 前置检查已补（BAD_STORE 校验），历史「签名前不查压缩」项仅登记 | — | 跨域重复（↔ROUND_05 D6-01，↔已修） |
| D6-10 | `MANIFEST.md:28-32` — 四阶段 APK 仍 cnvcs 前缀，与正向 APK qwsaeda 双体系并存，无单一清单列明两套符号基准 | P3 | 跨域重复（↔MANIFEST 包名口径注） |

## D7 翻译忠实度（1 真 / 2 撤回 / 7 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D7-01 | `jni.rs:976` vs `src_rs/jni_bridge.c:3864-3878` — 同为 `OnEvent(name,value)`，C 把 value 传入 `on_event(n,v,env)`，Rust 形参 `_value` 完全忽略 → 参数语义分叉（接 D5-01，本域记翻译维度） | P2 | 真问题（NEW） |
| D7-02 | 疑 Rust 14 导出名与 C `jni_bridge.c` 不一致 — 撤回：两源 `grep` 后 14 名逐一同源（OnCreate/OnDestroy/OnPause/OnResume/OnTimer/OnUpdate/OnEvent/OnInput/OnKey/OnTouch/OnGraphCreate/OnGraphChange/OnResult/OnBluetooth） | — | 撤回误报 |
| D7-03 | 疑 `OnCreate` 返回描述符 `Lcom/qwsaeda/GLView;` 与 Rust jobject 不匹配 — 撤回：smali:59 声明 ↔ `jni.rs:688` `VIEW_CLASS="com/qwsaeda/GLView"` ↔ 返回 raw jobject，三方一致 | — | 撤回误报 |
| D7-04 | `SPEC_HUMAN_PLAY.md:358-359` §13 追溯矩阵未列本轮新增回归 | P3 | 跨域重复（↔ROUND_24 D7-01） |
| D7-05 | `SPEC_BUSINESS.md:68` vs `state.rs:158` — 「同归」在 EV_DEAD/Eat 两文档归属不一致 | P3 | 跨域重复（↔ROUND_24 D7-02） |
| D7-06 | `SPEC_HUMAN_PLAY.md:209` §7 仍写「重建强制 revealed=1」，与 `save.rs:123-125` 相反 | P2 | 跨域重复（↔ROUND_24 D7-03） |
| D7-07 | `gametest.rs:11-16` — `ai_step(_me)` 忽略参数，与 C `ai_step(me)` 语义漂移 | P3 | 跨域重复（↔ROUND_24 D7-04） |
| D7-08 | `save.rs:3` 模块头与 `:123` 实现矛盾（同 D3-08，归本域记翻译维度） | P2 | 跨域重复（↔ROUND_24 D3-04） |
| D7-09 | `rules.rs:225` Side 判别值作数组下标无 repr，32/64 位隐式 ABI 假设 | P2 | 跨域重复（↔ROUND_01 D5-02） |
| D7-10 | `gametest.rs` 明棋 cfg=[1,1,1,1,0] vs 发货 cfg=[1,1,1,1,1]，对齐判据与发货配置漂移 | P3 | 跨域重复（↔ROUND_04 D7-02） |

## D8 git 卫生与规范（1 真 / 0 撤回 / 9 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D8-01 | `git status --short` 实跑显示 `?? rev64/forward/audit/pipeline/ROUND_ANGLES.md` 与 `?? SUBAGENT_INSTRUCTIONS.md` — 本轮审计的视角表与纪律文件未入库，新 clone 无纪律可依 | P3 | 真问题（NEW） |
| D8-02 | `.git/hooks/pre-commit` 仅校验三处哈希，不校验 `INDEX_FORWARD.md:28` 测试数/行数 | P3 | 跨域重复（↔ROUND_24 D8-01） |
| D8-03 | `install_hooks.sh` / `.git/hooks/pre-commit:3` — 钩子装在本地 `.git/hooks` 不入版本库，clone 后需手动安装 | P3 | 跨域重复（↔ROUND_24 D8-02） |
| D8-04 | `git log` 提交 message 含「全流程 G0-G7 PASS」，FIX_QUEUE 队列并存需并列标注 | P3 | 跨域重复（↔ROUND_16-23 D8-01） |
| D8-05 | `ROUND_01.md:249` — `CODE_STYLE 口径更新**` 双星号未闭合 | P3 | 跨域重复（↔ROUND_16-23 D8-02） |
| D8-06 | `ROUND_02.md:25` 台账自称候选数与状态正则实计不一致 | P3 | 跨域重复（↔ROUND_16-23 D8-03） |
| D8-07 | `rev64/forward/audit/pipeline/` — BRIEF_01~99 共 99 个同模板任务书 tracked，ROUND 远少于 99，样板污染 | P3 | 跨域重复（↔ROUND_16-23 D8-04） |
| D8-08 | `WGPU_RENDER_DESIGN.md`/`SPEC_*` 头部「当前态」与正文历史态未分区 | P3 | 跨域重复（↔ROUND_20-23 D8-05） |
| D8-09 | `GATE_REPORT.md:6-13` 全 PASS 与审计期工作树状态需末态重跑确认 | P3 | 跨域重复（↔ROUND_19-23 D8-06） |
| D8-10 | `examples/` 临时诊断例跑完即删（本轮未新建，无残留；流程纪律项） | — | 跨域重复（↔ROUND_19 D8-07） |

## D9 正向业务对齐（3 真 / 1 撤回 / 6 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D9-01 | AGENTS 指定树 `rs_a64/.../App.smali:349` 仍调 `setRenderer`，且 App 实现 `Renderer` 三回调（`:396 onDrawFrame` / `:513 onSurfaceChanged` / `:531 onSurfaceCreated`）→ 与 native 独占 wgpu surface 契约冲突（活动树已删） | P2 | 真问题（NEW） |
| D9-02 | `jni.rs:1008-1013` — OnInput 导出仅 `with_lock(空闭包)`，smali:74 声明该 native 且 InputDlg 可触发 → 文本输入契约无行为 | P3 | 真问题（NEW） |
| D9-03 | `jni.rs:1618-1625` — OnResult 的 `_req/_res/_data` 全忽略，而 `rs_a64/.../App.smali:259` 实传 `Intent` → 结果回调契约空转 | P3 | 真问题（NEW） |
| D9-04 | 疑 OnBluetooth 空实现违 14 符号契约 — 撤回：SPEC 范围砍蓝牙，`jni.rs:1536` 诚实边界明确保导出，ROUND_06 W-02 已降级观察 | — | 撤回误报 |
| D9-05 | `ui.rs:191` `newgame_confirm` 生产链零调用（仅 `:482` 测试用），死代码 | P3 | 跨域重复（↔ROUND_24 D9-01） |
| D9-06 | `ui.rs:285` `open_ingame_menu` 生产零调用，死代码 | P3 | 跨域重复（↔ROUND_24 D9-02） |
| D9-07 | `jni.rs:1281` 软件信息硬编码「版本 1.6.8」，无单一真值源 | P3 | 跨域重复（↔ROUND_24 D9-03） |
| D9-08 | `ui.rs:183` `difficulty_select` 无条件 `st.cfg=[1,1,1,1,1]`，GameSet 用户开关被静默重置 | P3 | 跨域重复（↔ROUND_24 D9-04） |
| D9-09 | `rules.rs:411` `can_select_for_touch` 暗棋未翻子返回 true 与 `apply_player_cell` 无状态翻棋语义并存 | P3 | 跨域重复（↔ROUND_24 D9-05） |
| D9-10 | `rs_a64/.../App.smali:334-337` 坏守卫 `if-gtz v0,:do_native; :do_native; invoke` — `s_native_ok=0` 时仍落 native 调用，loadLibrary 失败必 UnsatisfiedLinkError（活动树已补 12 处） | P2 | 跨域重复（↔ROUND_05 D2-01 同型，新位置） |

## D10 真机与设备侧（1 真 / 2 撤回 / 7 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D10-01 | `rust_all.sh:159-163` — 设备侧只比对 installed so 的 md5，无门禁读 `s_native_ok`/`jq.jni_panic`；ABI 绑定失败（符号名错/OnLoad 返 0）在设备判据中不可观测 | P3 | 真问题（NEW） |
| D10-02 | 疑当前设备离线致 ABI 无法验证 — 撤回：本轮纪律禁止连设备，APK 内 so 已用 python zipfile 静态实读（含 qwsaeda 符号 + JNI_OnLoad），不外推设备态 | — | 撤回误报 |
| D10-03 | 疑 `JNI_OnLoad` 返回 0 必触发 loadLibrary 抛错 — 撤回：当前函数体仅原子 store + 常量 `JNI_VERSION_1_6`，无 panic 路径；仅在将来加逻辑时成立（D1-02 条件性风险） | — | 撤回误报 |
| D10-04 | `rust_all.sh:358` — 真机路线 `rm -f jq_hook_*` 不清 `jq.<name>_res`，混用两路线时残留抑制钩子 | P3 | 跨域重复（↔ROUND_24 D10-01） |
| D10-05 | `jni.rs:375-378` — `jq.dumpseq_done` 在内容生成前先写，setprop 失败则每进程重放转储 | P3 | 跨域重复（↔ROUND_24 D10-02） |
| D10-06 | `e2e_touch_check.sh:12` — `prop()` 无 `adb_ensure` 自愈，半离线返回错误串被当属性值 | P3 | 跨域重复（↔ROUND_24 D10-03） |
| D10-07 | `e2e_touch_check.sh:32-36` — tap `98 1470` 为 900×1600 特化，未先核 `wm size` | P3 | 跨域重复（↔ROUND_24 D10-04） |
| D10-08 | `rust_all.sh:173-176` — `wait_prop` 15 次固定 1s 无总超时保护 | P3 | 跨域重复（↔ROUND_24 D10-05） |
| D10-09 | `rust_all.sh:319` — 「无 Fatal」只 grep 三模式，SIGABRT/tombstone/ANR 漏检 | P2 | 跨域重复（↔ROUND_01 D10-04） |
| D10-10 | `rust_all.sh:319-321` — `LC=$(adb logcat -d)` 全量入变量可能截断，偶发漏检 | P3 | 跨域重复（↔ROUND_05 D10-07） |

---

## 核验结论（对主视角「API/ABI 契约」的逐条回答）

1. **14 个 Java 导出是否与 smali 14 个 native 声明逐名对齐？** —— 是。`jni.rs:1540-1634` 14 个 `#[no_mangle] pub extern "C"` ↔ `App.smali:56-96` 14 个 `.method native` ↔ C 参考 `jni_bridge.c` 14 名，三方逐名一致（D7-02 撤回）。第 15 个 `JNI_OnLoad`（`jni.rs:119`）为质量标准导出，与「14 业务符号」口径不冲突。
2. **签名/描述符是否一致？** —— 抽样一致：`OnCreate(Activity)→GLView`（smali:59 ↔ `jni.rs:1541-1546` ↔ `VIEW_CLASS:688`）、`OnGraphChange(II)V`（smali:68 ↔ `jni.rs:1609-1614`）、`OnEvent(String,String)V`（smali:65 ↔ `jni.rs:1572-1578`）。但**无自动化对账**（D2-02），且 C↔Rust 的 `OnEvent.value` 语义分叉（D5-01/D7-01）。
3. **导出是否全有实际行为？** —— 否。`OnInput`/`OnResult`/`OnGraphCreate` 为空转或参数全忽略（D3-03/D9-02/D9-03），属诚实边界范围内的桩，但注释夸大覆盖口径。
4. **门禁是否真正守 ABI？** —— 部分。三道门只数前缀行数（D2-02），且 `=14` vs `-ge 14` 口径漂移（D2-01）、无一处校验 `JNI_OnLoad`（D6-01）、哈希门不校验导出集合（D6-02）。
5. **smali 侧守卫是否守住 `UnsatisfiedLinkError`？** —— 活动树（`dec_rs`）已补 12 处早退；AGENTS 指定的 `rs_a64/dec_rs` 仍是「if-gtz 紧邻标签」坏守卫 + `setRenderer` 未删（D3-02/D4-01/D9-01/D9-10），存在构建树口径分叉。
6. **panic 兜底是否安全？** —— `jni_guard` 四臂齐全（D1-06 撤回），但 panic 路径不清 pending Java 异常（D1-01），是 FFI 边界的真实残留风险。

## Top P0

本轮无 P0（静态审计，未连设备、未跑 cargo，无精确实测支撑数据丢失/崩溃级判定）。

**优先修复（均需人工核定/桌面复验，不冒充实测）**：
1. **P2 — `jni.rs:31-50`**：`jni_guard` panic 臂补 `exception_check/clear`，避免带 pending 异常出 FFI。
2. **P2 — `D2-01`/`D6-01`**：统一三道符号门为「精确 14 名 + `JNI_OnLoad` 存在 + smali 描述符对账」单一真值源。
3. **P2 — `D3-02`/`D9-10`**：明确唯一构建树，清理 AGENTS 指定的陈旧 `rs_a64/dec_rs`（坏守卫 + setRenderer），或把 patch 脚本改成识别 `:do_native` 形态并修幂等判断（D2-04）。

候选总数=100，真问题=24/撤回=11/跨域重复=65/未开域=0。
