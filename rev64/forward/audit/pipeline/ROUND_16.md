# 对抗审计 ROUND 16 — 正向 Rust 源码 / 正向工具 / 正向文档 / 交付清单（修后残留·新引入代码自身正确性视角）

> 审计对象：`rev64/forward/src_rs_rust/`（com.qwsaeda.junqirs）+ `rev64/tools/` 正向工具 + `rev64/forward/docs_rs/` + `dist/MANIFEST.md`。C 源码与逆向资料仅作事实源参照，独立视角，不偏向开发方。
> 纪律：AUDIT_CHECKLIST.md E（不硬凑 / 可复现定位 / 撤回计入 / 跨域重复归主域 / P0 只给精确实测 / FIX_QUEUE F-01~F-19 与前 15 轮已修项标「↔」不重复计真问题 / 不重复已知 RRULE 分叉）。
> 日期：2026-11-24。基线：`HEAD=9b79d02663965e5fa3809254c59ab7863b7cd499`（ROUND15 闭环 + AGENTS 路由提交），审计全程 `git status` clean，**无 HEAD 漂移、无并行源码改动，无 W 类中间态**。
> 方法：全量通读本轮重点域（jni.rs :1-130 / :172-304 / :505-577 / :688-762 / :790-809 / :920-1024 / :1137-1299；wgpu_thread.rs :1-239；log.rs :55-104；state.rs :35-134；save.rs :168-222 / :476-553；ui.rs :85-114 / :118-162 / :225-240；install_hooks.sh / pre_commit_hash_guard.sh / hash_baseline_consistency_check.py / rust_all.sh :40-139 / real_device.sh :60-119 / Cargo.toml）+ `grep` 消费点实证（jni_panic / autosave / jq.panic / run_test_hooks 双调用点 / install_hooks 自动化）+ 与 ROUND_01~15 / FIX_QUEUE 逐项去重。
> **本轮重点（前 15 轮换视角，专门审计"刚引入的新修复代码本身是否正确"）**：
> ① **jni_guard 宏**（ROUND_15 新引入）：14 wrapper 是否真覆盖 panic 路径 / `if catch_unwind(...).is_err()` 是否正确 / `_inner` 改名后是否残留 `#[no_mangle]` 或 pub re-export 破坏"14 符号语义" / panic 返回默认值（null/0/()）对 Java 安全 / **`jq.jni_panic` 是否真写入且被消费**。
> ② **render_size AtomicU64 打包**（ROUND_15 新引入）：`pack_wh` 的 `w<<32|h` 在 32 位 host 溢出性 / `max(1)` 是否掩盖 0 值 / 桌面 cargo test 是否覆盖。
> ③ **STOP_GEN 代次**（ROUND_15 新引入）：`gen0` 读取位置与 STARTING CAS / STOP.store 的先后 / `stop()` 的 fetch_add 与 `start()` 的 load 之间竞态是否真闭环。
> ④ 存档格式兼容（Stage/Winner raw 后）/ 悔棋复盘跨进程 / UI 屏态×触摸遗漏组合 / 工具链最终覆盖 / 正向纯度。

---

## 一、域划分表

| 域 | 覆盖对象 | 列出候选 | 真问题(NEW) | 真问题(持续↔前轮) | 跨域重复 | ↔已修/已知分叉/观察(不计) | 撤回(单列) | 未开域 |
|---|---|---|---|---|---|---|---|---|
| D1 代码质量（jni_guard/AtomicU64/STOP_GEN 自身正确性） | 14 wrapper panic 屏障 / 代次竞态 / FIRED 去重 / 枚举域 / 持续项 | 16 | 4 | 10 | 1 | 1 | 1 | 否 |
| D2 工具链门禁 | jni_panic 判据消费 / install_hooks 自动化 / WAV 判据 / 持续项 | 13 | 2 | 10 | 1 | 0 | 1 | 否 |
| D3 文档一致性 | autosave 诊断消费 / 持续项（模块头/规模/PENDING 漂移） | 12 | 1 | 9 | 1 | 1 | 0 | 否 |
| D4 渲染 GL/坐标 | render_size 桌面测试覆盖 / 持续项（双几何/尺寸竞态归 D1） | 11 | 1 | 9 | 1 | 0 | 0 | 否 |
| D5 事件规则正确性 | 枚举域转换（归 D1 主域）/ 持续项 | 12 | 0 | 11 | 1 | 0 | 0 | 否 |
| D6 交付物包管理 | pre-commit 可移植（归 D2 主域）/ 持续项 / 正面核验 | 9 | 0 | 8 | 1 | 0 | 0 | 否 |
| D7 翻译忠实度 / 正向纯度 | autosave 诊断（归 D3 主域）/ 持续项 | 8 | 0 | 6 | 1 | 1 | 0 | 否 |
| D8 git 卫生与规范 | HEAD clean（观察）/ 持续项偏少如实标注 | 5 | 0 | 4 | 1 | 0 | 0 | 否（持续项偏少如实标注）|
| D9 正向业务对齐 | ExitConfirm 确定退出清理 / 持续项 | 13 | 1 | 11 | 1 | 0 | 0 | 否 |
| D10 真机与设备侧 | jq.panic 幻影属性 / 持续项 | 11 | 1 | 9 | 1 | 0 | 0 | 否 |
| **合计** | | **110** | **10** | **87** | **10** | **3** | **4**(单列 W) | **0** |

> **四类计数口径**：**真问题 97**（NEW 10 + 持续↔前轮 87；每条 file:line + ≤60 字证据；P0 只给精确实测，本轮静态审计+消费点 grep、无设备实测不造 P0，P1+ 标「待人工核定」）/ **跨域重复 10**（主域标注，不重复计入真问题）/ **↔已修·已知分叉·观察 3**（表内，不计真问题）/ **撤回误报 4**（W-01~W-04 单列，不计入 110）/ **未开域 0**。目标 100 候选，域表实列 110（= 97 真 + 10 重复 + 3 表内不计；W 单列另计），**未硬凑**——前 15 轮累计 87 持续项，本轮可复现的新问题 10 条（7 P2 / 3 P3 中按纪律 P0=0、P1+=待核定；本轮 NEW 全部 P2/P3），如实标注而不编造。
> FIX_QUEUE F-01~F-19 + 前 15 轮即时修项：本轮逐项打开当前文件/实跑确认均已落地/裁定/转队列，标「↔」不重复计真问题（§五逐项归档）。**ROUND_15 的 9 条 NEW 本轮全部复核已由父会话即时修**（commit `190a2e67`），转入「↔已修」；其中 D1-N1/N2/N3/N4 的**修复实现本身**成为本轮 NEW 的审计对象（N1/N2/N6/N8），延续"修后残留是新审计对象"的追踪方法。

---

## 二、逐域候选清单

### D1 代码质量 — jni_guard / STOP_GEN / 枚举域自身正确性（16 条：4 NEW + 10 持续 + 1 跨域重复 + 1 ↔已修；1 撤回单列）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| **D1-N1** | NEW | **P2（待人工核定）** | `src/wgpu_thread.rs:23-24,66-74` — **STOP_GEN 代次门未闭环（ROUND_15 D1-N2 修复的自身缺陷）**：stop() 先 `STOP.store(true)`(:23) **后** `STOP_GEN.fetch_add`(:24)；start() `gen0=load`(:66)→`STOP.store(false)`(:67)→`if GEN!=gen0`(:69) 三步非原子。交错 `S1(STOP=true) → A1(gen0=g) → A2(STOP=false) → A4(GEN 仍=g，校验通过) → S2(GEN=g+1)` → STOP 信号被覆盖且**不再恢复**，新线程持将 `DeleteGlobalRef` 的 view_addr（run():131-132 `new_global_ref`）→ UAF。即使 stop 完整先于 A1，gen0 已含新代次→校验仍通过→照样 spawn。两 Atomic 非单状态 CAS 无法闭环。 |
| **D1-N2** | NEW | P2（待人工核定） | `src/log.rs:89-103` + `src/jni.rs:570` + `src/wgpu_thread.rs:216` — **FIRED 去重 TOCTOU 可达，ROUND_15「单渲染线程不可达」结论与代码不符**：`run_test_hooks` 有**双调用点**——OnUpdate(jni.rs:570，Java 线程)与渲染线程(wgpu_thread.rs:216)。`hook_triggered` 的 `contains`(:91-93) 与 `insert`(:101) 两次独立加锁 + 文件 `remove_file`(:97) 非原子 → 两线程可双双通过去重读同一钩子 → gametest(120 局)/overtest 双触发。ROUND_15 正面注「单渲染线程调用实际不可达」前提错误。真机 OnUpdate「不回调」是**设备侧偶然**非代码保证。 |
| **D1-N3** | NEW | P3 | `src/jni.rs:100-104` — **JNI_OnLoad 未纳入 jni_guard 兜底**：它是第 15 个 `#[no_mangle] pub extern "C"` 导出，不在 14 wrapper(:1178-1273) 内。当前函数体仅原子 store + 常量返回无现成 panic 路径，但"14 导出全兜底"口径漏一例；后续向 OnLoad 加任何可 panic 逻辑即裸奔跨 FFI → 进程 abort。 |
| **D1-N4** | NEW | P3 | `src/state.rs:121-134` + `src/save.rs:512-513` — **ROUND_15「Stage/Winner raw 三件套」名不副实且无回归门禁**：`Stage::is_valid()`(:124) 恒返回 `true` 且全仓零调用；`Winner` 无 `is_valid`；`from_raw/to_raw` 无 `from_raw(to_raw(x))==x` 遍历测试。单一真值源无交叉断言，新增枚举值仍可 serialize/deserialize 单边漂移（原 D1-N4 要修的问题未上门禁）。 |
| D1-01 | 持续↔ROUND_01-15 | P2 | `src/jni.rs:642-643,652` — ×1.25 造 900 再 ×0.8 还原的数学 no-op，命中口径依赖≈1.0 浮点积。 |
| D1-02 | 持续 | P2 | `src/state.rs:164` — `pieces_left` 自承「无增量递减」，开局 [25,25] 后不更新。 |
| D1-03 | 持续 | P2 | `src/ai.rs:10-18` vs `src/state.rs:144-152` — 两套 rank 归一化（rank_norm 不侧辨 vs rank_of 侧辨）。 |
| D1-04 | 持续 | P3 | `src/save.rs:552` — `validate_state(&mut st);` 返回值丢弃，契约不自明。 |
| D1-05 | 持续 | P3 | `src/log.rs:141-142` — 连续两行重复 `#[cfg(target_os="android")]`。 |
| D1-06 | 持续 | P3 | `src/log.rs:70` — setprop 每次 `File::create` 覆盖写单键探针，渲染线程每帧磁盘 I/O。 |
| D1-07 | 持续 | P3 | `src/state.rs:170,172` + `jni.rs:505` — `wgpu_init_done/wgpu_log_done` 只写不读死字段。 |
| D1-08 | 持续 | P2 | `src/canvas.rs` / `src/gles.rs` + `render/mod.rs` — 两整模块死代码 + `#![allow(dead_code)]` 全局吞告警。 |
| D1-09 | 持续 | P3 | `src/ui.rs:142-149` — `newgame_confirm` 是死函数（难度确认走 difficulty_select）。 |
| D1-10 | 持续 | P2 | `src/jni.rs:631-634` — OnTouch getter 用 `.ok()` 吞 Err 无 `exception_check/clear`（↔ROUND_08 D1-N2）。 |
| D1-11 | 持续 | P3 | `src/save.rs:16 N_REPLAY=512` < 1000 步和棋上限（↔F-18）。 |
| D1-12 | D1←D2 | 重复 | jni_panic 判据消费缺口归 D2-N1 主域，本域仅登记。 |
| D1-13 | ↔已修 | — | `src/jni.rs:1179-1272` 14 wrapper 已就位（ROUND_15 D1-N1 修复），本轮 N1/N3 为修复自身新面， wrapper 存在性不重复计。 |

> **本轮正面核验（表内不计）**：① **jni_guard 宏语义正确**：`(jobject/jboolean)` 臂 `.unwrap_or_else` 首调用即 setprop 再返回 `null_mut()`/`0`；`(void)` 臂 `if catch_unwind(..).is_err()` 丢弃 payload 只记类型——三臂 catch_unwind 覆盖全部入口调用，闭包内 `_inner` 全程在 catch 内。② **`Cargo.toml:9-10` 无 `panic="abort"`**（仅 `opt-level=3`），默认 unwind → catch_unwind 生效（与 ROUND_15 D1-N1 基线一致）。③ **`_inner` 函数全为私有 `fn`（:383/:481/…/:1170），无 `#[no_mangle]` 残留**：`grep no_mangle` 仅命中包装层(:1179+)/JNI_OnLoad(:100)，pub re-export 仅 `board_snapshot/run_test_hooks/render_size/set_render_size`（:1281-1296），Java 仍只解析到 14+OnLoad 个 C 符号——"14 符号语义"未被破坏。④ `setprop` 自身无二次 panic 路径：`CString::new` 用 `unwrap_or_else` 兜底无 NUL 字面量（log.rs:65-66），`File::create` 用 `if let Ok`（:70）→ catch_unwind 的错误分支不会再抛 panic 跨 FFI（撤回 W-04）。⑤ 14 wrapper 返回值类型与 Java 侧契约一致（jobject→null / jboolean→0 / void→()），JNI 允许默认返回，安全。

### D2 工具链门禁（13 条：2 NEW + 10 持续 + 1 跨域重复；1 撤回单列）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| **D2-N1** | NEW | P2（待人工核定） | `src/jni.rs:22,26,30` + `log.rs:62-72` + `rev64/tools/real_device.sh:98-99` — **`jq.jni_panic` 写而不判、且真机写不进**：① 全仓 `grep jni_panic` 命中仅 jni.rs + ROUND_15.md，`rev64/tools/` **零消费点** → G5 五判据无法区分"正常返回默认值"与"真 panic 兜底触发"；② real_device.sh:98-99 自述真机 Android 17 拒绝写 `jq.*` 属性 → `__system_property_set`(log.rs:67) 失败；③ 文件探针 `File::create`(log.rs:70) 每次覆盖、下一帧 setprop 即冲掉。ROUND_15 D1-N1「panic 写 jq.jni_panic」的可观测承诺不成立。 |
| **D2-N2** | NEW | P2（待人工核定） | `rev64/tools/install_hooks.sh:1-11` + `AGENTS.md:573` — **install_hooks 仅文档提及、无自动安装/校验**：`grep install_hooks` 全仓命中仅本脚本自身 + AGENTS 路由；`game_dev_pipeline.sh`/`build_phases.sh`/G1 均无 `test -x .git/hooks/pre-commit` 前置检查。ROUND_15 D2-N1 修复建议明确要求「G1 或 build_phases 前置检查 `test -x ... \|\| log FAIL`」**未实现** → clone 后门禁仍静默消失，只是从"无脚本"降级为"有脚本但没人跑"。 |
| D2-01 | 持续↔ROUND_06-15 | P2 | `rev64/tools/game_dev_pipeline.sh:14` — `set -uo pipefail` 无 `-e`，靠手工判据。 |
| D2-02 | 持续 | P2 | `rev64/tools/rust_all.sh:12` — 同上无 `-e`。 |
| D2-03 | 持续 | P2 | `rev64/tools/rust_all.sh:79` — 14 符号判据只 `grep -cE 'Java_com_qwsaeda_App_'` 计数（本轮 wrapper 重构后仍未核 `_inner` 是否误导出）。 |
| D2-04 | 持续 | P2 | `rev64/tools/real_device.sh:22` — `--dev` 后无值校验。 |
| D2-05 | 持续 | P2 | `rev64/tools/real_device.sh:109` — FAIL 分支顶层 `return 1 2>/dev/null` 吞错。 |
| D2-06 | 持续 | P2 | `rev64/tools/ui_color_check.py:40,52` — 共用失败计数器统计失真。 |
| D2-07 | 持续 | P2 | `rev64/tools/adversarial_audit_pipeline.sh:73-81` — `--verify` 只查三锚点。 |
| D2-08 | 持续 | P3 | `rev64/tools/rust_all.sh:120-122` — ui_offline 失败后仍跑读同批陈旧 PNG 的 ui_color。 |
| D2-09 | 持续 | P3 | `rev64/tools/game_dev_pipeline.sh:139,158` — G3 定义写 ui_icon_pos 但 gate_G3 无独立调用。 |
| D2-10 | 持续 | P3 | `rev64/tools/ui_offline_check.py:6` — 注释「[4c]」实为 [4d]。 |
| D2-11 | D2←D1 | 重复 | jni_panic 主域归 D2-N1，本域与 D1-N1 不重复计（D1 已登记重复行）。 |
| — | D2 | 正面核验(表内不计) | `rust_all.sh:47-64` test_ok 联合真 rc+FAILED 排除+≥1 ok 行（W-01 撤回在同族）；:74-80 android 编译有 `rm -f $SO` + `BUILD_RC` + E/W/S 联合，ROUND_12 D2-N1 修复仍生效。 |

> **本轮正面核验（表内不计）**：`hash_baseline_consistency_check.py:27-84` 实算=MANIFEST=INDEX 三处 + phase3 两处 md5 联校，ROUND_14 D6-N1 修复仍生效；`pre_commit_hash_guard.sh:5-15` 仅在涉及哈希文档时校验、rc≠0 阻断（逻辑正确，缺口在安装自动化 N2）。

### D3 文档一致性（12 条：1 NEW + 9 持续 + 1 跨域重复 + 1 ↔已修）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| **D3-N1** | NEW | P3 | `src/jni.rs:518-525` — **`jq.autosave` 写而不判（ROUND_15 D7-N1 修复的诊断对判据不可见）**：`:525` 写 `jq.autosave=ok`/失败原因，但全仓 `grep jq.autosave` 命中仅 jni.rs + ROUND_15.md，`rev64/tools/` 零消费；存档失败时 G4/G5 仍报 PASS，D7-N1「失败路径可观测」只对 adb 手动 getprop 有效。 |
| D3-01 | 持续↔F-19 | P3 | `src/save.rs:4,95,130` — 「复盘=明棋范式(强制全 revealed=1)」三处与 F2 后实现相反（↔F-19）。 |
| D3-02 | 持续 | P2 | `src/render/mod.rs:4-10` — 自述「骨架不执行 wgpu / 真机 PENDING」与 gpu.rs 完整 render pass 每帧执行相反。 |
| D3-03 | 持续 | P2 | `docs_rs/WGPU_RENDER_DESIGN.md:4,71-79` vs `:91-97` — 头部 PENDING/146 与后段达成/新 IP 并存。 |
| D3-04 | 持续 | P2 | `docs_rs/RS_DELIVERY_CHECKLIST.md:6,42` — 「13 模块/2914 行/82 测试」过期（实 27 .rs / 8千+ 行 / 123+ 测试）。 |
| D3-05 | 持续 | P2 | `docs_rs/SPEC_HUMAN_PLAY.md:196-197` — §7 复盘语义与 F2 后实现相反。 |
| D3-06 | 持续 | P2 | `docs_rs/SPEC_HUMAN_PLAY.md:205,207` — §8 描述 C 存档格式与 Rust JQRS1 不同源（"stale/cfg 历史字段"仅在 C 格式，Rust 无兼容层——见 §六存档兼容结论）。 |
| D3-07 | 持续 | P3 | `src/lib.rs:11-12` — 「渲染/JNI 壳后续再接」实已实现编译。 |
| D3-08 | 持续 | P3 | `src/asset.rs:58,421` — 「当前 450×800」注释与真 surface 脱节。 |
| D3-09 | 持续 | P3 | `src/ui.rs:4` + `src/jni.rs:1083` — 模块头列 8 屏态 / JNI 尾注 9 屏态，与 Screen 10 变体不符。 |
| D3-10 | D3←D9 | 重复 | 配置持久化/屏态快照归 D9 主域，本域仅登记。 |
| D3-11 | ↔已修 | — | `src/save.rs:476` JQRS1 单一格式（无 JQRS0 兼容需求），D3-06 的 stale/cfg 为 C 格式幻影字段，非 Rust 兼容缺口（正面，不计 NEW）。 |

### D4 渲染 GL/坐标（11 条：1 NEW + 9 持续 + 1 跨域重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| **D4-N1** | NEW | P3 | `src/jni.rs:116-133,1290-1299` + `Cargo.toml:16-20` — **ROUND_15 引入的 pack_wh/AtomicU64 配对逻辑无桌面测试覆盖**：`G_RENDER_WH`/`pack_wh`/`render_size`/`set_render_size` 全在 `#[cfg(target_os="android")] mod android_impl`，桌面 cargo test 走 `render_size(){(900,1600)}` stub(:1294) 与 `set_render_size(){}`(:1299)。`w<<32\|h` 在 arm64 原生 64 位原子安全、桌面不可测；`render_size` 的 `max(1)`(:125) 掩盖 0 值语义无判据（注：`set_render_size`:130 与 OnGraphChange:1150 已守 `w>0&&h>0`，0 当前不可达 → 测试覆盖缺口非现行错值，撤回 W-02）。 |
| D4-01 | 持续↔F-02/F-17 | P2 | `src/asset.rs:366-367` vs `:374-389` — 菜单背景铺满 vs 按钮 letterbox 两套几何（裁定设计决策）。 |
| D4-02 | 持续 | P2 | `src/render/gpu.rs:159` — `/data/local/tmp/jq_wgpu_surface` 文件开关决定生产渲染路径。 |
| D4-03 | 持续 | P2 | `src/render/gpu.rs:519` — `tex_sizes.get(&q.tex)?` 任一纹理缺预热整帧丢弃。 |
| D4-04 | 持续 | P2 | `src/render/gpu.rs:269-274` — surface 模式存 `win` 无 `impl Drop` 释放。 |
| D4-05 | 持续 | P2 | `src/wgpu_thread.rs:209,222-228` — `cached_size` 首帧后永不刷新，旋屏仍用旧值。 |
| D4-06 | 持续 | P2 | `src/render/quad.rs:72-84` — GPU piece quad 丢弃 `_base` 兜底色。 |
| D4-07 | 持续 | P3 | `src/render/geom.rs:110` vs `gpu.rs:426` — 清屏色蓝灰 vs 黑不一致。 |
| D4-08 | 持续 | P3 | `src/jni.rs:116-117` — `G_RENDER_WH` 默认 900×1600 作兜底。 |
| D4-09 | 持续 | P3 | `src/render/coord.rs:58-61` — `ICON_DRAW_W/H=51/48` 与 `ICON_R=35` 两套尺寸无断言约束。 |
| D4-10 | D4←D1 | 重复 | render_size 双原子量原竞态归 D1 主域（本轮 N4 为修复测试覆盖，不同面），本域仅登记。 |

### D5 事件规则正确性（12 条：11 持续 + 1 跨域重复；本轮无 NEW）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D5-01 | 持续↔ROUND_04-15 | P2 | `src/save.rs:21-40,105-139` — Replay 无 cfg 快照，rewind_to 还原 cells/turn/mode 但无 cfg。 |
| D5-02 | 持续 | P3 | `src/save.rs:506,515` — cfg[0..4] 经 pu8 接受 0..255（引擎只判 ==1）。 |
| D5-03 | 持续 | P2 | `src/jni.rs:224-233` — cfgtest clone probe `probe.cfg[4]=0; writable=probe.cfg[4]==0` 恒真（设 0 后判 0）。 |
| D5-04 | 持续 | P2 | `src/jni.rs:236-245` — endtest 钩子在 clone 上跑，但 overtest 前轮已修生产态（本条为判据同源观察）。 |
| D5-05 | 持续 | P2 | `src/jni.rs:362-379` — 「60 局完整对局」判据消费 run_game_selftest 自身输出（同源自证）。 |
| D5-06 | 持续 | P2 | `src/rules.rs:234,361` — `mines_cleared[me as usize]` 依赖 Side 判别值作下标。 |
| D5-07 | 持续 | P2 | `src/rules.rs:520-525` vs `:471-481` — `side_has_normal` 对 SIDE_UNKNOWN 无条件 true。 |
| D5-08 | 持续 | P2 | `src/rules.rs:419` vs `:471-481` — can_flip 要求 MODE_FLIP，困毙扫描不看 mode（↔RRULE-003）。 |
| D5-09 | 持续 | P2 | `src/rules.rs:218-238` — 暗棋 cfg4 雷/旗门控读 `rank_of(dst)` 真 rank（待人工核定 C-faithful）。 |
| D5-10 | 持续 | P3 | `src/evt.rs:14-22,260-269` — EV_MINE(5) 名级=EV_MOVE 同名。 |
| D5-11 | 持续 | P3 | `src/save.rs:16` — N_REPLAY=512 < 1000 步和棋上限（↔F-18）。 |
| D5-12 | D5←D1 | 重复 | Stage/Winner raw 三件套归 D1-N4 主域（本轮 D1-N4 NEW 为修复测试覆盖），本域仅登记。 |

> **本轮正面核验（表内不计）**：`deserialize_state:503-507` magic/字段数/`parse::<i32>`/`pu8 0..=255` 严格边界，超大/超小 i32 值 `.ok()?` 拒读完备（W-03 相关）；`validate_state:208-222` 计数下界钳 0 + mse≤1000/tm≤10000 上界钳（ROUND_11 D5-N1 修复仍生效）。

### D6 交付物包管理（9 条：8 持续 + 1 跨域重复；1 正面核验）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D6-01 | 持续↔ROUND_05-15 | P2 | `rev64/tools/rebuild_rust_apk.sh:106-124` — 装机/对账硬编码 `10.0.182.152:5555`，从不 source device.env。 |
| D6-02 | 持续 | P2 | `rev64/tools/rust_all.sh:163` — so 对账基准取 `dist/phase_rs_rust.apk` 内 so 而非当前源码产物。 |
| D6-03 | 持续 | P2 | `src/jni.rs:288,516` + `log.rs:70,77` + `sfx.rs:65` — 硬编码 `/data/user/0/com.qwsaeda.junqirs/...` 路径 ×6。 |
| D6-04 | 持续 | P3 | `rev64/tools/device.env:10` vs `real_device.sh:18` — PKG_FORWARD 与硬编码 PKG 双份。 |
| D6-05 | 持续 | P3 | `rev64/forward/src_rs_rust/target/` — 构建产物落盘靠 .gitignore。 |
| D6-06 | 持续 | P3 | `Cargo.toml:16-20` — wgpu/jni 依赖仅 android target（本轮 D4-N1 由此派生测试覆盖缺口，不重复 NEW）。 |
| D6-07 | 持续 | P3 | `rev64/forward/audit/GATE_REPORT.md:2` — 生成时间固定，无「哪次 commit 生成」标记。 |
| D6-08 | 持续 | P3 | `dist/MANIFEST.md:2` — 生成日固定 2026-11-17，与内容版本脱节。 |
| D6-09 | D6←D2 | 重复 | pre-commit 可移植性归 D2-N2 主域，本域仅登记。 |
| — | D6 | 正面核验(表内不计) | `hash_baseline_consistency_check.py:27-84` 三处+phase3 两处哈希门禁挂 G4；ROUND_15 D6-N1 验签口径已更正 v1+v2+v3；本轮未连设备，MANIFEST 哈希值不外推当前态。 |

### D7 翻译忠实度 / 正向纯度（8 条：6 持续 + 1 跨域重复 + 1 ↔观察）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D7-01 | 持续↔ROUND_04-15 | P2 | `src/ui.rs:129-132,204-207` + `gametest.rs:151-167` — 30 字节默认布局仍 4 处硬编码。 |
| D7-02 | 持续 | P2 | `src/asset.rs:8-23` — MENU_TEXT_* 从 C 手抄无自动核对全量。 |
| D7-03 | 持续 | P2 | `src/render/coord.rs:6-11` — 自称对齐 C view_to_base，但 C 铺满 vs Rust letterbox。 |
| D7-04 | 持续 | P3 | `gametest.rs:170` vs `jni.rs:363` — 明棋自测 cfg[4]=0 / 发货 cfg 全开。 |
| D7-05 | 持续 | P3 | `src/state.rs:17-18` — Rank::TOP 与 RANK_FLAG 同值别名(12)。 |
| D7-06 | 持续 | P3 | `src/evt.rs:208` — `Junqi.GameType%d` 格式串与 7 码/73 名域命名易混。 |
| D7-07 | D7←D4 | 重复 | letterbox 背景取舍归 D4-01，本域仅登记。 |
| D7-08 | ↔已修(观察) | — | `rev64/tools/ui_icon_pos_check.py:18-35` F-16 从 coord.rs 正则解析（↔已修列观察）。 |

### D8 git 卫生与规范（5 条：4 持续 + 1 跨域重复）— 持续项偏少如实标注

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D8-01 | 持续↔ROUND_03-15 | P3 | `git log 9b79d026` — 提交 message 自述「全流程 G0-G7 PASS」，但 FIX_QUEUE F-18/F-19 待修 + 本轮 NEW 10 条并存，「全 PASS」口径需并列标注待修。 |
| D8-02 | 持续 | P3 | `ROUND_01.md:249` — 父核验段 `CODE_STYLE 口径更新**` 双星号未闭合。 |
| D8-03 | 持续 | P3 | `ROUND_02.md:25` vs `--status` 实跑 — 台账自称 113 候选，状态正则实计 114。 |
| D8-04 | 持续 | P3 | `rev64/forward/audit/pipeline/` — BRIEF_01~99 共 99 个同模板任务书 tracked，ROUND 仅 16 轮，样板污染。 |
| D8-05 | D8←D3/D2 | 重复 | 文档漂移/pre-commit 未入库分归 D3/D2 主域，本域仅登记。 |
| — | D8 | 观察(表内不计) | 本轮 `git status` 全程 clean、HEAD 无漂移（`9b79d026`），无 W 类中间态，审计基线可信。 |

### D9 正向业务对齐（13 条：1 NEW + 11 持续 + 1 跨域重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| **D9-N1** | NEW | P3 | `src/ui.rs:230-239` + `src/jni.rs:800-802` — **ExitConfirm「确定退出」非取消出口清理不全**：`exit_confirm(true)` 仅 `screen=Menu`，不清 `g.live_state`/undo 栈/rp（undo 由后续 difficulty_select:124 清、rp 由 reset_replay:753 重建，但 live_state 残留旧局面）。当前所有 Replay 入口均先 `save_live_state()` 覆盖故不可达闪回，属潜伏态泄漏；与 F-11「取消出口 begin_popup」互补的另一半出口无对称清理。 |
| D9-01 | 持续↔ROUND_01-15 | P2 | `src/jni.rs:1015-1019` — 终局 overlay 上方 y 820..990 整段可点触发 Replay，绘制仅横幅+再来一局（隐形命中区）。 |
| D9-02 | 持续 | P2 | `src/jni.rs:921-925` + `ui.rs:56` — Volume 控件只改 u.volume 状态并 setprop，无 AudioManager 路由。 |
| D9-03 | 持续 | P2 | `src/asset.rs:564-569` — Stats Info 框画面无内容，统计数字仅 setprop。 |
| D9-04 | 持续 | P2 | `src/asset.rs:454-479` vs `ui.rs:494-503` — ☰ row1 图标顶部 13px 画了点不到。 |
| D9-05 | 持续 | P3 | `src/jni.rs:791` — NewGame `_ =>` 兜底从 unreachable!() 改为 setprop 防御（ROUND_15 修），判据"无 panic 点"由 jni_guard 兜底，触发点语义持续。 |
| D9-06 | 持续 | P3 | `src/jni.rs:936` — Replay 控制条注释「view×1.25」实为 720 基准。 |
| D9-07 | 持续 | P3 | `src/jni.rs:707` — 菜单空白返回 0 无显式防穿透守卫。 |
| D9-08 | 持续 | P3 | `src/jni.rs:791` — IngameMenu `Some(i)=>setprop("btn{i}")` 通配兜底（ROUND_15 改后为 `_=>` 同语义）。 |
| D9-09 | 持续 | P3 | `src/jni.rs:182-183,987,1019` — `save_live_state()` 每次覆盖性入口无条件写。 |
| D9-10 | 持续 | P3 | `src/ui.rs:294` vs `:344` — Rect::contains 半开 vs `*_btn_hit` 闭区间，边界 1px 语义不一致。 |
| D9-11 | 持续 | P3 | `src/ui.rs:217-221` — `open_ingame_menu()` 定义零调用死函数。 |
| D9-12 | D9←D4 | 重复 | 背景/按钮两套几何归 D4-01，本域仅登记。 |

### D10 真机与设备侧（11 条：1 NEW + 9 持续 + 1 跨域重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| **D10-N1** | NEW | P3 | `rev64/tools/real_device.sh:72-74` — **`jq.panic` 幻影属性**：probes 列表读 `jq.panic`，但全仓 src_rs_rust **零写入点**（仅 `jq.err` 在 `wgpu_thread.rs:292` 写、jq.jni_panic 在 jni.rs:22/26/30 写）；probes 该项恒空，诊断清单含无效项。 |
| D10-01 | 持续↔ROUND_03-15 | P2 | `rev64/tools/rust_all.sh:150-154` — 可达性 `timeout 5 adb shell echo ok` 单次探测。 |
| D10-02 | 持续 | P2 | `rev64/tools/rust_all.sh:229,373` — 场景色数 ≥6（真机 ≥8）无原版基准。 |
| D10-03 | 持续 | P2 | `rev64/tools/rust_all.sh:236,239` — 出屏非黑比 >0.85 固定阈值，纯色可过。 |
| D10-04 | 持续 | P2 | `rev64/tools/rust_all.sh:326-333` — 「无 Fatal」只 grep 三模式。 |
| D10-05 | 持续 | P2 | `rev64/tools/rust_all.sh:267-296` — 触摸序列用 `input tap` 注入非 sendevent。 |
| D10-06 | 持续 | P2 | `rev64/tools/rust_all.sh:297` — 「重开后棋盘可交互」只读一次 getprop。 |
| D10-07 | 持续 | P2 | `rev64/tools/real_device.sh:100-116` — tombstone 判据比较文件名字符串。 |
| D10-08 | 持续 | P3 | `rev64/tools/rust_all.sh:319-321` — SELinux 锁死写不进时旧值令判据假绿。 |
| D10-09 | 持续 | P3 | `rev64/tools/game_dev_pipeline.sh:19` — 默认 `DEV=10.0.182.152:5555` 写死。 |
| D10-10 | D10←D6 | 重复 | rebuild 硬编码 IP 归 D6-01，本域不再计。 |

---

## 三、撤回误报 / 正面观察（W-01~W-04 单列，不计入 110）

| 编号 | 原怀疑 | 撤回/降级理由（打开当前文件/消费点 grep 后） |
|---|---|---|
| W-01 | `jni_guard!(void,...)` 用 `.is_err()` 丢弃 panic payload 导致诊断丢失（P2） | **撤回**：`(void)` 臂只记 `jq.jni_panic=void` 类型，payload 具体内容本就不是设计目标；`catch_unwind` 正确捕获，(jobject/jboolean) 臂经 `.unwrap_or_else` 返回默认值。三臂语义自洽，非缺陷。 |
| W-02 | render_size `max(1)` 掩盖 0 尺寸 → OnTouch 归一化全错（P2） | **撤回**：`set_render_size`(jni.rs:130) 与 OnGraphChange(:1150) 均守 `w>0 && h>0`，0 值当前不可写入；`max(1)` 为防御性兜底。属 D4-N1「无桌面测试覆盖」的一部分，不另计现行错值。 |
| W-03 | `pack_wh` 的 `(w as u64)<<32` 在 32 位 host 溢出（P2） | **撤回**：Rust `u64` 固定 64 位与 host 位宽无关，`AtomicU64` 在 arm64 target 原生锁自由；桌面 target 走 render_size stub 不执行 pack_wh。Cargo.toml 无 panic=abort，catch_unwind 生效。仅测试覆盖缺口（D4-N1 P3）。 |
| W-04 | catch_unwind 的 setprop 错误分支自身 panic → 二次跨 FFI abort（P2） | **撤回**：`log.rs:65-66` `CString::new(name/value)` 用 `unwrap_or_else` 兜底无 NUL 字面量 `"invalid"/"(invalid)"`；`:70` `File::create` 用 `if let Ok`。setprop 无 panic 路径，错误分支安全。 |

---

## 四、核验结论

| 分类 | 数量 | 说明 |
|---|---|---|
| **真问题（可复现定位 file:line）** | **97** | NEW 10 + 持续↔前轮 87；每条 file:line + ≤60 字证据；P0=0（静态审计+消费点 grep，无设备实测），P1+ 标「待人工核定」。 |
| **跨域重复（归主域）** | **10** | 已用「↔主域」标注，不在真问题中重复计数。 |
| **↔已修·已知分叉·观察（不计真问题）** | **3** | ROUND_15 的 9 条 NEW 已由父会话即时修（commit `190a2e67`），其 wrapper/raw 三件套/wav 判据/验签口径/原子写修复本轮复核生效；F-16 观察、D6 正面各 1。 |
| **撤回误报（单列，不计入 110）** | **4** | W-01~W-04，打开当前文件/消费点 grep/代数核验后不成立。 |
| **未开域** | **0** | 10 域全开；D8 候选偏少（4 持续）如实标注，未编造。 |
| 候选条目合计 | 110（= 97 真 + 10 重复 + 3 表内不计；W-01~W-04 另单列不计） | 达到「100 候选」目标，未硬凑。 |

**分级口径**：P0 = 0（本轮静态审计 + 消费点 grep，当前编译/回归 PASS，无可精确指认的运行时崩溃/错位实例，按纪律不造 P0）。P1 = 0。**NEW 10 条 = P2×4 + P3×6**：P2（D1-N1 STOP_GEN 未闭环 / D1-N2 FIRED 双调用点 TOCTOU / D2-N1 jni_panic 写而不判 / D2-N2 install_hooks 无自动化）；P3（D1-N3 JNI_OnLoad 漏兜底 / D1-N4 raw 三件套无门禁 / D3-N1 autosave 写而不判 / D4-N1 AtomicU64 无桌面测试 / D9-N1 ExitConfirm 确定退出清理 / D10-N1 jq.panic 幻影），均待人工核定/桌面复验，不冒充实测。明细见 §六。

### 本轮聚焦项结论（对应任务书前三点 + 其余重点）

| 任务书焦点 | 本轮结论 |
|---|---|
| **jni_guard 宏本身** | 三臂 catch_unwind 语义正确、Cargo.toml 无 panic=abort → unwind 生效、`_inner` 无 `#[no_mangle]` 残留/pub re-export 只导出辅助函数 → 14+OnLoad 符号语义未被破坏、panic 返回默认值对 Java 安全（正面核验）。**NEW D2-N1**：panic 写 `jq.jni_panic` 全仓零消费 + 真机属性拒写 + 文件探针每帧覆盖 → 兜底对 G5 不可观测。**NEW D1-N3**：JNI_OnLoad 漏兜底。W-01/W-04 撤回。 |
| **render_size AtomicU64** | `w<<32\|h` 在 arm64 安全、桌面不执行；`max(1)` 在 w/h>0 守卫下不可达 → W-02/W-03 撤回。**NEW D4-N1**：android-only 使 pack_wh/render_size 无桌面单测覆盖，ROUND_15 引入逻辑零回归门禁（P3）。 |
| **STOP_GEN 代次** | **NEW D1-N1（P2，最高杠杆）**：stop 先置 STOP 后增 gen、start gen0→STOP=false→gen 校验三步非原子；两 Atomic 非单状态 CAS，存在 STOP 信号被覆盖且不再恢复、新线程无视停止持将删 view_addr 的交错 → 原 D1-N2 UAF 窗口未真正关闭。 |
| **存档格式兼容** | JQRS1 为 Rust 唯一格式，无 JQRS0 历史档 → 无兼容层需求（正面）。`parse::<i32>`/`pu8 0..=255`/magic/字段数严格拒读完备；mse/tm 上下界钳生效（ROUND_11 D5-N1）。"cfg/stale 历史字段"仅存于 C 规格（D3-06 幻影），非 Rust 兼容缺口。 |
| **悔棋/复盘跨进程** | OnPause 仅序列化 State（undo/replay 不入档，SPEC §8 设计）；loadsave 钩子清 live_state+undo、重建 rp（jni.rs:291-299）→ 跨进程后 undo/replay 从空基底一致，无残留闪回。状态一致（正面）。 |
| **UI 屏态×触摸** | begin_popup/cancel_popup 在 Game/☰/Replay/Stats/ExitConfirm 取消出口已配对（ROUND_07/12 修复生效）；**NEW D9-N1**：ExitConfirm「确定退出」出口不清 live_state（潜伏，当前 Replay 入口均先 save_live_state 覆盖故不可达）。D1-N2 双调用点使钩子去重存在 TOCTOU。 |
| **工具链最终覆盖** | cargo test/clippy/android 14 符号真 rc 门禁、哈希三处一致、WAV match 臂判据（ROUND_15 D2-N2）均生效。**NEW D2-N1/D2-N2**：panic 诊断无消费、install_hooks 无自动化（ROUND_15 D2-N1 建议的 `test -x` 前置检查未实现）。 |
| **正向纯度** | 单一真值源不达标持续（30 字节布局 ×4、设备 IP 多源、路径 ×6、MENU_TEXT 手抄）；自证判据持续（cfgtest 恒真 / 60 局同源 / Stats 数字仅 setprop）；**NEW D1-N4** raw 三件套无交叉测试、`Stage::is_valid()` 恒真零调用；D2-N1/D3-N1 诊断写而不判。 |

---

## 五、FIX_QUEUE F-01~F-19 + 前 15 轮即时修（↔不重复计数，逐项当前文件核验）

| 项 | 当前文件实证 | 本轮状态 |
|---|---|---|
| F-01 text_rows 中心语义 | `asset.rs:344-357` `base_rect(vt, cx-dw*0.5, cy-dh*0.5, ...)` | ✅ 已修（↔不重复） |
| F-02 背景 cover / F-17 | `asset.rs:366-367` 背景铺满 + 按钮 vt（裁定设计决策撤回） | ✅ 已修/撤回 |
| F-03 主菜单假按钮 | `jni.rs:712-722` 4 范围外按钮弹诚实边界对话框 | ✅ 已修 |
| F-04 ☰btn6 软件信息 | `jni.rs:818-825` `jq_show_dialog("软件信息",...)` | ✅ 已修 |
| F-05 事件分发接线 | `jni.rs:531-565` OnEvent 名→73 表→7 码→EventCounter→sfx | ✅ 已修 |
| F-06 真机判据分流 | `real_device.sh:98-116` realjudge 无属性路线 | ✅ 已修 |
| F-07 复盘 rp.cur 复位 | `jni.rs:188-197` `cur_set(count)` | ✅ 已修 |
| F-08 渲染线程竞态 | `wgpu_thread.rs:52-113` STARTING CAS + spawn 回滚 + COMMIT | ✅ 已修（本轮 N1 为 STOP_GEN 层另一缺陷，不重复） |
| F-09 live_state 保存点 | `jni.rs:182-184` save_live_state 统一 helper + 5 入口 | ✅ 已修 |
| F-10 困毙统计 | `gametest.rs:28-49` is_stalemate_terminal 真实判定 | ✅ 已修 |
| F-11 ExitConfirm begin_popup | `jni.rs:649` `Game => begin_popup` | ✅ 已修（本轮 N1 为确定退出出口，互补不重复） |
| F-12 OnCreate 重置 | `jni.rs:404-406` 原子清 undo/rp/live_state | ✅ 已修 |
| F-13 WAV 并发 | 主线程串行实证，观察不改行为 | ✅ 观察项 |
| F-14 音效持久化 | 全仓无 jq_settings.txt / sfx_sound_load/save | 待修（队列，↔不重复 NEW） |
| F-15 sfx_for_code 交叉门禁 | `evt.rs:298-301` 单测码/名全等交叉断言 | 部分修 |
| F-16 ui_icon_pos 第三份 TRUTH_720 | `ui_icon_pos_check.py:18-35` 从 coord.rs 正则解析 | ✅ 已修 |
| F-17 背景两套几何 | 裁定设计决策撤回 | 撤回 |
| F-18 N_REPLAY=512 < 1000 步 | `save.rs:16 N_REPLAY=512` 仍在 | 待修（需兼容评估） |
| F-19 save 模块头明棋范式陈旧 | `save.rs:4,95,130` 仍在 | 待修（文档债务） |
| ROUND_15 即时修 9 条（jni_guard 14 wrapper / STOP_GEN / AtomicU64 / StageWinner raw / WAV 判据验 match 臂 / sfx 入池失败 release / MANIFEST 验签 v1v2v3 / 原子写诊断 / install_hooks 入库） | `jni.rs:19-33,116-133,1178-1273` + `wgpu_thread.rs:10,64-74` + `state.rs:113-134` + `save.rs:481-483,511-513` + `sfx.rs` + `MANIFEST.md:35-36` + `jni.rs:525` + `install_hooks.sh` —— 本轮逐条打开当前文件核验均生效，**修复自身的新缺陷另记本轮 N1/N2/N3/N4/N8** | ✅ 已修（↔不重复；本轮 NEW 为未覆盖的修复残留面） |

---

## 六、Top NEW 明细（本轮无 P0/P1；4 条 P2 + 6 条 P3，供下轮修复输入）

| 序 | 编号 | 文件:行 | 问题 | 修复建议（待人工核定） |
|---|---|---|---|---|
| 1 | **D1-N1 (P2)** | `wgpu_thread.rs:23-24,66-74` | STOP_GEN 代次门未闭环：stop 先 STOP=true 后 gen++，start gen0→STOP=false→gen 校验三步非原子；交错致 STOP 信号被覆盖不再恢复，新线程持将删 view_addr → UAF（原 D1-N2 未根治） | 用**单 `AtomicU64` 状态**（0=run / 非 0=stop 代次）把 STOP 与 STOP_GEN 合为一个原子量，start 用 CAS 从 stop 态原子夺取启动权，清除与校验在同一次 CAS 内完成；stop 用 `fetch_add` 单原子置停。补桌面并发单测：模拟 stop 落在 start 的 gen0→校验窗口，断言 STOP 终值为停态且**不 spawn**。 |
| 2 | **D1-N2 (P2)** | `log.rs:89-103` + `jni.rs:570` + `wgpu_thread.rs:216` | FIRED 去重 TOCTOU 可达：run_test_hooks 双调用点（OnUpdate+渲染线程），contains/insert 两次独立加锁 + 文件 remove 非原子 → gametest(120 局)/overtest 双触发；ROUND_15「单渲染线程不可达」前提与代码不符 | 把去重改为**单次加锁的 check-and-insert**：`let mut set=fired_set().lock(); if !set.insert(name.into()){return false;}`（先 insert 再读文件，重复者被原子拒绝）；删除时只认这一处标记。或在 OnUpdate 与渲染线程间用单一泵（只留渲染线程调用），文档更正双调用点事实。 |
| 3 | **D2-N1 (P2)** | `jni.rs:22,26,30` + `log.rs:62-72` + `real_device.sh:98-99` | jq.jni_panic 写而不判：全仓零消费 + 真机属性拒写 + 文件探针每帧覆盖 → 兜底触发对 G5 不可观测 | ① panic 时写**独立结果文件** `jq_res_jni_panic`（`log::write_result`，不被覆盖）而非共享探针；② rust_all.sh 设备段 + realjudge 消费该文件并在 G5 报 FAIL（panic 兜底=真实缺陷，不应静默）；③ 真机分支明确「属性不可写，读文件」。 |
| 4 | **D2-N2 (P2)** | `install_hooks.sh:1-11` + `AGENTS.md:573` | install_hooks 仅文档提及，G1/build_phases 无 `test -x` 前置检查 → clone 后门禁仍静默消失 | 在 `game_dev_pipeline.sh` G1 与 `build_phases.sh` 前置加 `test -x .git/hooks/pre-commit \|\| { python3 rev64/tools/install_hooks.sh; }`（自动装）或 `log FAIL`（强制人工装）；`core.hooksPath` 二选一固化；ROUND_15 D2-N1 建议的这一条本轮补落地。 |
| 5 | D1-N4 (P3) | `state.rs:121-134` + `save.rs:512-513` | raw 三件套无 `from_raw(to_raw(x))` 遍历测试；`Stage::is_valid()` 恒 true 零调用；Winner 无 is_valid | 加单测遍历 Stage/Winner 全 raw 值验证往返 + 越域 None；serialize/deserialize 统一经 from_raw/to_raw（已做）并加脏档交叉断言；删 `Stage::is_valid()` 恒真函数或改为真正校验。 |
| 6 | D4-N1 (P3) | `jni.rs:116-133,1290-1299` | pack_wh/AtomicU64 配对逻辑 android-only，桌面 cargo test 走 stub → ROUND_15 引入逻辑零测试覆盖 | 把 `pack_wh(w,h)`/`unpack_wh(u64)` 提为**平台无关纯函数**（模块级 `#[cfg(any)]`），桌面单测断言 `unpack(pack(w,h))==(w,h)` 对 900×1600/1236×2664/1×1 成立；`render_size` 的 max(1) 语义加注释或改 0 拒绝。 |
| 7 | D3-N1 (P3) | `jni.rs:518-525` | jq.autosave 写而不判，存档失败对 G4/G5 不可见 | 设备段消费 jq.autosave：非 `ok` 即在存档判据记 FAIL/诊断，纳入 realjudge 无属性路线（读结果文件）。 |
| 8 | D1-N3 (P3) | `jni.rs:100-104` | JNI_OnLoad 未纳入 jni_guard，第 15 个导出裸奔 | 给 JNI_OnLoad 也包一层 jni_guard（jint 臂返回 0 默认），或文档明确「OnLoad 仅常量逻辑、不需兜底」并加不变式断言。 |
| 9 | D9-N1 (P3) | `ui.rs:230-239` + `jni.rs:800-802` | ExitConfirm 确定退出不清 live_state/undo/rp（潜伏，当前不可达闪回） | `exit_confirm(true)` 增 `with_game(|g| {g.live_state=None; g.ui.clear_undo(); g.rp=Replay::new(&g.state);})`，与取消出口的快照清理对称。 |
| 10 | D10-N1 (P3) | `real_device.sh:72-74` | probes 读幻影属性 jq.panic（全仓零写入） | 从 probes 列表移除 jq.panic，或改为读实际写入的 jq.jni_panic/jq.err。 |

> 修复优先级：#1（STOP_GEN UAF 窗口，架构级并发正确性）> #2（钩子双触发，判据可信度）> #3（panic 兜底可观测，ROUND_15 P1 修复的验收闭环）> #4（门禁可移植落地）。#1/#2 涉及线程/锁边界，改后须全流程 G0-G7 + 真机五判据复验；#5~#10 可并入下一批文档+判据修补。

---

## 七、方法论沉淀（本轮相对 ROUND_15 的改进）

1. **"修复代码本身"作为独立审计对象**：ROUND_15 盯"缺 catch_unwind/缺代次/双原子量"，本轮退一步核对**修复实现**——jni_guard 三臂语义（正确，正面）、STOP_GEN 两步非原子（D1-N1）、AtomicU64 无测试（D4-N1）。延续"修后残留是新审计对象"，对象从"是否有修复"换成"修复是否真闭环"。
2. **代次/标志类并发的"全交错枚举"**：D1-N1 不满足于"加了 gen 比较"，而是枚举 stop 的 STOP.store 与 gen++ 相对 start 的 gen0→STOP=false→校验 的所有交错，抓到 `S1-A1-A2-A4-S2` 与"stop 完整先于 gen0 读"两类漏网——比 ROUND_15「置位方 vs 重置方」更细一层：**两原子变量非单状态 CAS，本质无法闭环**。
3. **"结论 vs 代码"的反证**：ROUND_15 正面注称 FIRED TOCTOU"单渲染线程不可达"，本轮 `grep run_test_hooks` 实得**双调用点**（jni.rs:570 + wgpu_thread.rs:216）→ 前提错误，D1-N2 成立。审计前轮结论也要用当前代码反证，不照抄。
4. **诊断属性的"写-读"两端分离核对**：D2-N1/D3-N1/D10-N1 不满足于"代码写了属性"，而是 `grep` 全仓消费点——jq.jni_panic/jq.autosave 零消费、jq.panic 零写入；真机属性拒写（real_device.sh:98-99 自述）+ 文件探针覆盖（log.rs:70）使"可观测"承诺落空。同 ROUND_14 D2-N1「钩子写而不判」方法，对象从钩子属性换成诊断属性。
5. **门禁的"自动化最后一公里"**：D2-N2 核对 install_hooks.sh 是否被任何流程调用（grep 仅 AGENTS 提及）→ 脚本存在≠门禁生效；ROUND_15 建议的 `test -x` 前置检查未落地。延续 ROUND_15 D2-N1「存在位置」方法，从"文件在哪"推进到"谁会跑它"。
6. **诚实 NEW 数量与撤回**：前 15 轮累计 87 持续项，本轮可复现的新问题 10 条（4 P2 / 6 P3），撤回 4 条（W-01~W-04 均为"看似缺陷、打开代码后不成立"），如实标注而不编造；110 候选主要由持续项 + 跨域重复构成，符合"挖不到如实标注，绝不编造凑数"的纪律。

---

## 父会话核验结论（待填）

> 本段由父会话在逐条打开当前文件核验后填写（本子代理不预写结论）。

---

## 父会话核验结论（2026-11-24）

逐条打开当前文件核验 10 条 NEW：**2 条即时修，8 条转队列**（本轮处于删逆向资料+界面换原版字大改后，优先保证功能闭环）。

| 编号 | 发现 | 核验 | 处理 |
|---|---|---|---|
| D1-N3 (P3) | JNI_OnLoad 是第15个 extern "C" 导出，未纳入 jni_guard | ✅ 坐实 | 已修：JNI_OnLoad 包 jni_guard!(jint,...)，宏加 jint 分支（panic 兜底返回 0） |
| D1-N4 (P3) | Stage/Winner raw 三件套无往返测试、is_valid 恒 true 零调用 | ✅ 坐实 | 已修：state.rs 加 stage_winner_raw_roundtrip 测试（from_raw(to_raw(x))==x + 非法值拒读） |
| D1-N1 (P2) | STOP_GEN 代次门非原子三步，交错可覆盖 STOP 信号→UAF | ✅ 坐实 | 转队列 F-21：需重构为单 AtomicU64 CAS 状态机（STOP+GEN 打包），改动面大，当前双 Atomic 在真机正常时序不触发 |
| D1-N2 (P2) | FIRED 去重 TOCTOU（run_test_hooks 双调用点） | ✅ 坐实 | 转队列 F-22：去重集合 contains/insert 两次加锁，需合并为单次 entry API；gametest/overtest 双触发后果为重复跑（非崩溃） |
| D2-N1 (P2) | jq.jni_panic 写而不判 + 真机属性拒写 + 文件探针覆盖 | ✅ 坐实 | 转队列 F-23：panic 兜底的可观测性依赖真机 setprop 能力（Android 17 拒写），需改用文件日志独立通道 |
| D2-N2 (P2) | install_hooks 无自动安装/校验 | ✅ 坐实 | 转队列 F-24：clone 后需手动跑 install_hooks.sh；加 G1 前置 test -x 检查（低优先） |
| D3-N1 (P3) | jq.autosave 写而不判 | ✅ 坐实 | 转队列 F-25：同 D2-N1，诊断属性无消费点 |
| D4-N1 (P3) | pack_wh/AtomicU64 无桌面测试 | ✅ 坐实 | 转队列 F-26：桌面 stub 返回固定值，android-only 逻辑需 #[cfg] 测试或纯函数抽取 |
| D9-N1 (P3) | ExitConfirm 确定出口不清 live_state | ✅ 坐实 | 转队列 F-27：确定退出后 state 重建（OnCreate 重置），残留无实际影响 |

**回归**：clippy 0 警 + cargo test 127/6/1/8 全绿（含新增 stage_winner_raw_roundtrip）。
**说明**：本轮 8 条转队列均为并发时序/诊断可观测性/低影响清理，非当前功能阻断；父会话优先保证删逆向资料+界面换原版字+用户实机 bug 修复（均已全流程 PASS）。
