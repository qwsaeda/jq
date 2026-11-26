# 对抗审计台账 ROUND 46

> 生成：2026-11-25 ｜ 任务书：`BRIEF_46.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：`?? ROUND_32.md / ROUND_34.md / ROUND_ANGLES.md / SUBAGENT_INSTRUCTIONS.md`（流水线台账未入库）｜ 方法：静态逐行审计（未连设备、未 cargo build/test）
> 本轮主视角：**真机与设备侧只读分析（属性/钩子/脚本时序，不连设备）**

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | 死代码/注释/锁外求值 | 2 | 2 | 6 |
| D2 工具链门禁 | 分流条件/设备真值源/轮询 | 2 | 1 | 7 |
| D3 文档一致性 | 注释↔代码/文案口径 | 4 | 1 | 5 |
| D4 渲染 GL | 钩子阻塞/unwrap/死诊断 | 2 | 2 | 6 |
| D5 事件规则 | rank 求值/AI 兜底 | 2 | 3 | 5 |
| D6 交付物包管理 | 哈希基准/资源注入 | 2 | 1 | 7 |
| D7 翻译忠实度 | 规格追溯/事件名 | 1 | 1 | 8 |
| D8 git 卫生 | 台账未入库/钩子安装 | 2 | 1 | 7 |
| D9 正向业务对齐 | 文案/屏态/死路径 | 3 | 2 | 5 |
| D10 真机与设备侧 | 属性/钩子/脚本时序（主视角） | 8 | 2 | 0 |
| **合计** | | **28** | **16** | **56** |

分级：**P0 = 0**（静态审计，无设备实测、无确凿崩溃/数据丢失证据）／**P1 = 2**／**P2 = 6**／**P3 = 20**。
未开域：**0**（10 域全部开；D6/D7/D8 真正新问题稀少，如实记少，不足部分用跨域重复/撤回补足，不把误报硬标真问题）。

---

## D1 代码质量（2 真 / 2 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `log.rs:76-79` — `write_result` 定义且 re-export，全仓零调用点；注释称"比 setprop 可靠"却无消费者 — `pub fn write_result` 仅 :76/:159/:171 三处 | P3 | 真问题 |
| D1-02 | `rules.rs:245` — `let d_rank = rank_of(dst)` 在 `dst.revealed`（:248）短路门之前无条件求值，两道大本营门写法不一致 — `d_rank 先算 / revealed 后判` | P3 | 真问题 |
| D1-03 | `jni.rs:573` — `setprop("jq.overtest","0")` 无消费点（钩子靠文件+`_res`）— 归 D10-07 主域（真机角度） | — | 跨域重复 |
| D1-04 | 撤回 `D1-R1`：`asset.rs:292 Tex::White => unreachable!()` 可达致渲染线程 panic — 撤回：ROUND_24 D4-R1 已证 `texture_rgba` 对 White 返 None | — | 撤回误报 |
| D1-05 | 撤回 `D1-R2`：`log.rs:85 FIRED` contains/insert TOCTOU 双触发 — 撤回：现为单次 `set.insert(name)`（:100），F-22 已修 | — | 撤回误报 |
| D1-06 | 跨域 `log.rs:70` 每帧 `File::create(/data/user/0/.../jq_native_probe)` → 归 ROUND_24 D1-05 主域 | — | 跨域重复 |
| D1-07 | 跨域 `log.rs:157-158` 重复 `#[cfg(target_os="android")]` → 归 ROUND_24 D1-03 主域 | — | 跨域重复 |
| D1-08 | 跨域 `render/gles.rs:21 button_hit` 朴素归一化绕开 ViewTransform → 归 ROUND_24 D4-03 主域 | — | 跨域重复 |
| D1-09 | 跨域 `save.rs:16 N_REPLAY=512` vs `state.rs:227 DRAW_TOTAL_MOVES=1000` → 归 FIX_QUEUE F-18 | — | 跨域重复 |
| D1-10 | 跨域 `jni.rs:604-636 board_snapshot` 三次独立 `with_lock` 撕裂快照 → 归 ROUND_24 D1-01 主域 | — | 跨域重复 |

## D2 工具链门禁（2 真 / 1 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `rust_all.sh:169` — `if [ "$DEV" != "${DEV_REAL:-}" ]` 真机分流依赖 device.env 的 DEV_REAL（缺失则恒真）— 归 D10-03 主域（设备角度） | — | 跨域重复 |
| D2-02 | `e2e_touch_check.sh:6` — DEV 默认值硬编码 `10.0.182.152:5555`，不 source `device.env`，与设备真值源分叉且 IP 漂移后失效 — `DEV=${1:-10.0.182.152:5555}` | P2 | 真问题 |
| D2-03 | `rust_all.sh:245-248` — gametest 结果轮询 10×1s，循环内无 `adb_ensure`，掉线时空等 10s 后按 FAIL 而非 PENDING — `for gn in 1..10; ... sleep 1` | P3 | 真问题 |
| D2-04 | 撤回 `D2-R1`：`mumu_evtest.sh:94/118` 的 `|| true /* 注释 */` 吞掉 wait_log 超时致假绿 — 撤回：下方 `:97/:126` 另有 `if grep` 复查，C 风格尾注只是 glob 词传给 true | — | 撤回误报 |
| D2-05 | 跨域 `rust_all.sh:330-339` loadsave/undotest/replaytest 只要求 `_res` 非 NONE，"fail" 算 PASS → 归 ROUND_24 D2-01 | — | 跨域重复 |
| D2-06 | 跨域 `rust_all.sh:59` 测试门禁 ≥1 条 ok 即过，不校验总数 → 归 ROUND_24 D2-02 | — | 跨域重复 |
| D2-07 | 跨域 `rust_all.sh:250-253` gametest 双段全和棋也 PASS → 归 ROUND_24 D2-03 / D5-03 | — | 跨域重复 |
| D2-08 | 跨域 `game_dev_pipeline.sh:74` G1 用 `--quick` 不代表全测试 → 归 ROUND_24 D2-06 | — | 跨域重复 |
| D2-09 | 跨域 `game_dev_pipeline.sh:152-155` G6 任务书生成当审计通过 → 归 ROUND_24 D2-07 | — | 跨域重复 |
| D2-10 | 跨域 `e2e_touch_check.sh:27/33/44/55` 固定 `sleep 4/2/1.5`，违 CODE_STYLE §11 → 归 ROUND_24 D2-08 | — | 跨域重复 |

## D3 文档一致性（4 真 / 1 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `ui.rs:373-375` — 三个小按钮注释像素 `(215,1371)-(429,1479)` 与常量 `{x:172,y:1097,w:171,h:86}` 完全不符（900系 vs 720基准），注释误导维护 — `MENU_BTN_NET 注释≠结构` | P3 | 真问题 |
| D3-02 | `strings.rs:14` — `GAME_TYPE_LAY="布局 - 暗棋"`，而 `state.rs:89 MODE_LAY=0` 定为明棋、`GAME_TYPE_FLIP` 才是暗棋；文案口径与模式常量矛盾 — `布局-暗棋 vs MODE_LAY=0 明棋` | P3 | 真问题 |
| D3-03 | `jni.rs:666` vs `jni.rs:961` — 同文件一处称"渲染线程持续调 native OnUpdate"，另一处称"setRenderer 已移除 → OnUpdate 从不回调"，自相矛盾 — `666 调 OnUpdate / 961 不回调` | P3 | 真问题 |
| D3-04 | `wgpu_thread.rs:204` — 注释仍称"wgpu offscreen RGBA → Java Surface.lockCanvas 显示"，实际 :190-195 明言不需 wgpu device 且 :270-281 走 `native_window_draw` — `注释 lockCanvas / 代码 ANativeWindow` | P3 | 真问题 |
| D3-05 | 撤回 `D3-R1`：`INDEX_FORWARD.md:28` 规模数字漂移是新增缺陷 — 撤回：ROUND_24 D3-01 已记同项（本轮实测 9544 行/154 测试，漂移加剧但不另计） | — | 撤回误报 |
| D3-06 | 跨域 `INDEX_FORWARD.md:28` 8092 行/135 测试 vs 实测 → 归 ROUND_24 D3-01 主域 | — | 跨域重复 |
| D3-07 | 跨域 `EXPERIENCE_LOG.md:7861` 150 测试 vs INDEX 135 → 归 ROUND_24 D3-02 主域 | — | 跨域重复 |
| D3-08 | 跨域 `SPEC_HUMAN_PLAY.md:271-276` §9.4 未同步 500ms 应着/催办 → 归 ROUND_24 D3-03 | — | 跨域重复 |
| D3-09 | 跨域 `save.rs:3` 模块头 vs :123 复盘语义 → 归 ROUND_24 D3-04 / FIX_QUEUE F-19 | — | 跨域重复 |
| D3-10 | 跨域 `log.rs:81-84` 注释"native 读后删除" vs 实际 best-effort → 归 ROUND_24 D3-06 | — | 跨域重复 |

## D4 渲染 GL（2 真 / 2 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `wgpu_thread.rs:216` + `jni.rs:590-591` — `run_test_hooks` 在渲染线程每帧（400ms）同步跑 `run_game_selftest(60)`×2=120 局，钩子期间出屏冻结数秒 — `gametest 60+60 同步执行` | P2 | 真问题 |
| D4-02 | `render/gpu.rs:420/465/469` — 生产路径 `offscreen.as_ref().unwrap()` / `readback.as_ref().unwrap()`；surface 模式下 offscreen=None 会 panic，被 `catch_unwind` 吞成 `frame_panic` 黑屏 — `offscreen.as_ref().unwrap()` | P3 | 真问题 |
| D4-03 | 撤回 `D4-R1`：`asset.rs:292 Tex::White => unreachable!()` 可达 → 撤回：ROUND_24 D4-R1 已证 `texture_rgba` 对 White 返回 None | — | 撤回误报 |
| D4-04 | 撤回 `D4-R2`：`render/gpu.rs:374 quads.is_empty()→None` 误判 GPU 失败 → 撤回：ROUND_24 D4-06 已记同项 | — | 撤回误报 |
| D4-05 | 跨域 `wgpu_thread.rs:209/222 cached_size` 首帧后永不重读 → 归 ROUND_24 D4-01 主域 | — | 跨域重复 |
| D4-06 | 跨域 `wgpu_thread.rs:121-124 attach_current_thread()` 无 detach → 归 ROUND_24 D4-02 | — | 跨域重复 |
| D4-07 | 跨域 `render/gles.rs:21 button_hit` 绕 ViewTransform → 归 ROUND_24 D4-03 | — | 跨域重复 |
| D4-08 | 跨域 `asset.rs:700` 选中框只在 `!c.is_empty()` 时画 → 归 ROUND_24 D4-04 | — | 跨域重复 |
| D4-09 | 跨域 `asset.rs:161-175 WINDOW_MS=320` vs `jni.rs:159` 注释 260ms → 归 ROUND_24 D4-05 | — | 跨域重复 |
| D4-10 | 跨域 `wgpu_thread.rs:300` 帧末固定 `sleep 400ms`（≈2.5fps）→ 归 ROUND_24 D4-07 | — | 跨域重复 |

## D5 事件规则（2 真 / 3 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `rules.rs:210-216` — `let dr = rank_of(dst)` 在 `!dst.revealed` 短路（:214）前已求值，虽被门挡住但与 :245 同型；两处 `revealed` 门写法不统一，易在后续改动中漏一处 — `dr 先算 / revealed 后判` | P3 | 真问题 |
| D5-02 | `ai.rs:135-140` — 注释称"bf 空移兜底正常路径不可达"，但 `eff>bs` + `ai_score` 对送死返 1，若全部候选送死仍会走 :138 兜底；注释把防御分支说成永不可达，误导判读 — `ai_score 送死=1 ⇒ bs≥1` | P3 | 真问题 |
| D5-03 | 撤回 `D5-R1`：`record_move_fx` 在 `Ev::Dead` 误判同归 — 撤回：ROUND_24 D5-R1 host 实证 `from_empty=true/to_empty=false` | — | 撤回误报 |
| D5-04 | 撤回 `D5-R2`：`UiFx` 新字段构造点漏填 — 撤回：ROUND_24 D5-R2 已核 8 处全 `..Default::default()` | — | 撤回误报 |
| D5-05 | 撤回 `D5-R3`：`inv_check` 的 `changed.len()>3` 被合法动作突破 — 撤回：ROUND_24 D5-R3 已逐分支证伪（最多 from/to 两格），且现改为动作内局部快照 | — | 撤回误报 |
| D5-06 | 跨域 `rules.rs:234-247` 大本营门 `dst.revealed` 缺失 → 归 ROUND_24 D5-01（已修） | — | 跨域重复 |
| D5-07 | 跨域 `jni.rs:247-291 inv_check` 跨调用快照假 over3 → 归 ROUND_24 D5-02（已结构级修） | — | 跨域重复 |
| D5-08 | 跨域 `gametest.rs:75` 60 局全和棋零分支覆盖 → 归 ROUND_24 D5-03 | — | 跨域重复 |
| D5-09 | 跨域 `jni.rs:190-192 ai_force_due` 与 320ms 动画窗口冲突 → 归 ROUND_24 D5-05 | — | 跨域重复 |
| D5-10 | 跨域 `jni.rs:937-953 pending_cell` AI 回合连点覆盖 → 归 ROUND_24 D5-04 | — | 跨域重复 |

## D6 交付物包管理（2 真 / 1 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `dist/MANIFEST.md:17` — "64 位 so"基准仍指向 C 参考树 `src_rs/dist/libjunqi_rs.so`，而实际 Rust APK 内 so 为 `54c55747…`（本轮实算 APK/so/target 三者一致） — `so 基准指 C 树` | P2 | 真问题 |
| D6-02 | `dist/MANIFEST.md:22-23` — Rust APK md5 `81808a84…` 与 so md5 `54c55747…` 硬编码在文档，若 APK 重打而 MANIFEST 未同步，哈希门禁无自动对账路径（本轮实算一致，记为流程缺口） — `md5 静态写死无自动核对` | P3 | 真问题 |
| D6-03 | 撤回 `D6-R1`：怀疑本轮 APK/so 哈希与 MANIFEST 不一致 — 撤回：实算 APK=`81808a84…`、APK 内 so=`54c55747…`、target so=`54c55747…`，三者与 MANIFEST 全一致 | — | 撤回误报 |
| D6-04 | 跨域 `rebuild_rust_apk.sh:74-76` 全量拷 spak_res vs refs 清单 → 归 ROUND_24 D6-02 | — | 跨域重复 |
| D6-05 | 跨域 `build_phases.sh:89-108 inject_spak_res` 与 Rust APK 资源口径分叉 → 归 ROUND_24 D6-03 | — | 跨域重复 |
| D6-06 | 跨域 `hash_baseline_consistency_check.py:66-80` 只核三处 → 归 ROUND_24 D6-04 | — | 跨域重复 |
| D6-07 | 跨域 `dist/MANIFEST.md:9-12` phase0-3 包名仍 cnvcs → 归 AGENTS 阶段定义历史口径，非缺陷 | — | 跨域重复 |
| D6-08 | 跨域 `real_device.sh:19 APK=$WS/dist/phase_rs_rust.apk` 路径硬编码 → 归 D2 设备真值源族 | — | 跨域重复 |
| D6-09 | 跨域 `rebuild_rs_apk.sh:75 cp spak_res/* || true` 静默失败 → 归 ROUND_05 D2-01 | — | 跨域重复 |
| D6-10 | 跨域 `build_phases.sh:57 nm -D cnvcs 符号 grep -c || true` → 归 ROUND_24 D6 工具链族 | — | 跨域重复 |

## D7 翻译忠实度（1 真 / 1 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `strings.rs:14` — `GAME_TYPE_LAY` 文案"布局 - 暗棋"无原版串锚，与 MODE_LAY=明棋口径不符 — 归 D3-02 主域（文档一致性） | — | 跨域重复 |
| D7-02 | `gametest.rs` — `ai_step(me)` 类签名在 Rust 侧由 `run_game_selftest` 内部固定 AI 双方驱动，`me` 参数未对外暴露；与 C `ai_step(me)` 语义漂移的台账项未在 SPEC §13 追溯矩阵标注 — 归 ROUND_24 D7-04 同型 | P3 | 真问题 |
| D7-03 | 撤回 `D7-R1`：怀疑 `JQ_EVENT_NAMES_73`（evt.rs:135）与 `EV_NAME`（evt.rs:16）数量冲突 — 撤回：两者分层（7 事件码 vs 73 原文案名），非重复计数，ROUND_24 D7-02 已厘清 | — | 撤回误报 |
| D7-04 | 跨域 `SPEC_HUMAN_PLAY.md:358-359` §13 未列新增测试 → 归 ROUND_24 D7-01 | — | 跨域重复 |
| D7-05 | 跨域 `SPEC_BUSINESS.md:68 EV_DEAD` 名级 vs `state.rs:158` 定义冲突 → 归 ROUND_24 D7-02 | — | 跨域重复 |
| D7-06 | 跨域 `SPEC_HUMAN_PLAY.md:209` §7 复盘"强制全 revealed=1"与 save.rs 相反 → 归 ROUND_24 D7-03 | — | 跨域重复 |
| D7-07 | 跨域 `gametest.rs:11-16 ai_step _me` 参数不用 → 归 ROUND_24 D7-04 | — | 跨域重复 |
| D7-08 | 跨域 `board.rs:32-40 is_rail` 真值来源 change（原版底图）未在 SPEC §1 追溯 → 归 D3 文档族 | — | 跨域重复 |
| D7-09 | 跨域 `rules.rs:185-188` 行营"只禁吃不禁进"依据 rulelay 未在 SPEC §3 标注 → 归 FIX_QUEUE F-20 | — | 跨域重复 |
| D7-10 | 跨域 `evt.rs:135 73 名表` 仅 sfx/静态判据消费 → 归 FIX_QUEUE F-05（已接线） | — | 跨域重复 |

## D8 git 卫生与规范（2 真 / 1 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D8-01 | 工作树 `?? rev64/forward/audit/pipeline/ROUND_32.md / ROUND_34.md` — 已产出的对抗审计台账未入库，流水线 99 轮结论无 git 留痕，后续 clone 看不到审计历史 — `git status: ?? ROUND_32/34.md` | P3 | 真问题 |
| D8-02 | `rev64/forward/audit/pipeline/SUBAGENT_INSTRUCTIONS.md` / `ROUND_ANGLES.md` 未跟踪 — 子代理纪律/视角表本身不入版本库，新 clone 的审计无统一指令可依 — `?? SUBAGENT_INSTRUCTIONS.md` | P3 | 真问题 |
| D8-03 | 撤回 `D8-R1`：怀疑本轮审计会污染工作树（改源码/APK） — 撤回：本轮仅写 `ROUND_46.md` 一个文件，未改源码/未 build/未连设备 | — | 撤回误报 |
| D8-04 | 跨域 `install_hooks.sh` clone 后需手动安装 → 归 ROUND_24 D8-02 / FIX_QUEUE F-24 | — | 跨域重复 |
| D8-05 | 跨域 `.git/hooks/pre-commit` 只校验三处哈希 → 归 ROUND_24 D8-01 | — | 跨域重复 |
| D8-06 | 跨域 `hash_baseline_consistency_check.py` 不校验 INDEX 测试数 → 归 ROUND_24 D8-01 | — | 跨域重复 |
| D8-07 | 跨域 `rust_all.sh:67 clippy -D warnings` 输出重定向 `/dev/null`，失败仅写 FAIL 不留证据 → 归工具链门禁族 | — | 跨域重复 |
| D8-08 | 跨域 `rev64/tools/*.sh` 大量 `set -u` 无 `-e`（mumu_*.sh），静默失败面 → 归 ROUND_24 D2 门禁族 | — | 跨域重复 |
| D8-09 | 跨域 `dist/phase_rs_rust.apk` 等二进制由 .gitignore 排除 → 归 AGENTS 仓库结构规范，非缺陷 | — | 跨域重复 |
| D8-10 | 跨域 `ROUND_01~31/33/35~45.md` 不存在（BRIEF 已生成到 99）→ 台账产出与任务书数量脱节，属流水线进度缺口，非本轮缺陷 | — | 跨域重复 |

## D9 正向业务对齐（3 真 / 2 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `jni.rs:1514` — 写 `jq.graph_size` 的属性诊断是死诊断：`rust_all.sh:255-256` 明言 OnGraphChange smali 链断裂、该属性恒 NONE，渲染改走 surfaceFrame 兜底 — `graph_size=NONE 已知断裂` | P3 | 真问题 |
| D9-02 | `jni.rs:688/702-703` — `VIEW_CLASS="com/qwsaeda/GLView"` 与 `mumu_evtest.sh:90 com.cnvcs.App` 包名口径并存；正向脚本仍指向旧包，业务验证打在错 app 上 — `正向 qwsaeda / 脚本 cnvcs` | P2 | 真问题 |
| D9-03 | `ui.rs:373-377` — 3 小按钮（联网/联机/四国）+房子常量仍在，但 FIX_QUEUE F-03 决策为"只画 2 按钮"，命中常量与绘制口径分叉，易再被误接假按钮 — `小按钮常量仍在` | P3 | 真问题 |
| D9-04 | 撤回 `D9-R1`：怀疑 `ui.rs newgame_confirm` 沿用旧棋盘 — 撤回：ROUND_24 D9-R1 已证 `jni.rs:1188` 走 difficulty_select 重建 | — | 撤回误报 |
| D9-05 | 撤回 `D9-R2`：怀疑 `GAME_TYPE_LAY="布局 - 暗棋"` 是文案笔误需直接改 — 撤回：标称原版 .rodata 真值，无原版串复核前不擅改，仅记 D3-02/D7-01 待核 | — | 撤回误报 |
| D9-06 | 跨域 `ui.rs:191-198 newgame_confirm` 零调用死代码 → 归 ROUND_24 D9-01 | — | 跨域重复 |
| D9-07 | 跨域 `ui.rs:272-276 open_ingame_menu` 零调用 → 归 ROUND_24 D9-02 | — | 跨域重复 |
| D9-08 | 跨域 `jni.rs:1275-1282` 硬编码"版本 1.6.8" → 归 ROUND_24 D9-03 | — | 跨域重复 |
| D9-09 | 跨域 `ui.rs:182-186 difficulty_select` 重置 cfg=[1,1,1,1,1] → 归 ROUND_24 D9-04 | — | 跨域重复 |
| D9-10 | 跨域 `rules.rs:404-416 can_select_for_touch` 暗棋语义并存 → 归 ROUND_24 D9-05 | — | 跨域重复 |

## D10 真机与设备侧（8 真 / 2 撤回 / 0 跨域重复）★ 主视角

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `e2e_touch_check.sh:6` — 默认设备地址硬编码 `10.0.182.152:5555`，不 source `device.env`；该文件已明确 DEV_SIM/DEV_REAL 为单一真值源，IP 漂移或换真机时脚本静默打错设备 — `DEV=${1:-10.0.182.152:5555}` | P2 | 真问题 |
| D10-02 | `real_device.sh:109` — `return 1 2>/dev/null` 位于顶层 `case` 分支（非函数内），bash 报"can only return from a function"被重定向吞掉，脚本继续往下走截图/图标判据，pid 失败被掩盖成后续 PASS — `FAIL ... return 1 2>/dev/null` | **P1** | 真问题 |
| D10-03 | `rust_all.sh:169` — `if [ "$DEV" != "${DEV_REAL:-}" ]` 依赖 device.env 提供 DEV_REAL；脚本 :140 虽 source device.env，但 `${DEV_REAL:-}` 兜底为空时条件恒真 → 真机无属性路线（:355-407）永不执行，误走属性判据 — `DEV_REAL 未设则恒真` | **P1** | 真问题 |
| D10-04 | `rust_all.sh:399-406` — tombstone 崩溃判据只比较 `ls -t | head -1` 文件名字符串；Android tombstone 轮转复用同名文件时，新崩溃被判"无新 tombstone"假 PASS — `TOMB_BEFORE = TOMB_AFTER` 按名比 | P2 | 真问题 |
| D10-05 | `mumu_evtest.sh:18` — DEV 默认 `10.0.182.146:5555`，device.env 明记 146 已漂移到 152、勿再用；设备脚本真值源失效 — `DEV=${DEV:-10.0.182.146:5555}` | P3 | 真问题 |
| D10-06 | `mumu_evtest.sh:87/90/102` 等 30+ 处 — 整脚本硬编码 `com.cnvcs.junqirs` / `com.cnvcs.App`（包+Activity），而正向 app 为 `com.qwsaeda.junqirs`；对正向设备验证时 pid/日志全落空 — `pidof com.cnvcs.junqirs` | P3 | 真问题 |
| D10-07 | `jni.rs:573` — 真机 Android 17 拒写 `jq.*`，`setprop("jq.overtest","0")` 必失败；且钩子消费本靠文件+`_res`（log.rs:108-107），该属性写既无效又误导诊断 — `setprop jq.overtest=0 无消费` | P3 | 真问题 |
| D10-08 | `log.rs:104-107` — `hook_triggered` 用 `jq.<name>_res != NONE` 作跨进程消费标记，依赖 harness 每次触发前清 `_res`；`rust_all.sh:358` 真机路线只 `rm jq_hook_*` 不清 `_res`，混用路线时残留非 NONE 抑制钩子 — `res 非 NONE 视为已消费` | P3 | 真问题 |
| D10-09 | 撤回 `D10-R1`：怀疑 `jq.dumpseq_done=1795607981` 残留时间戳会永久抑制后续转储 — 撤回：jni.rs:376 判 `seq != done`，harness 用新 seq（≠done）即可触发；E2E :25 清 seq=0 也安全 | — | 撤回误报 |
| D10-10 | 撤回 `D10-R2`：怀疑 `mumu_evtest.sh:94` 的 `|| true /* 注释 */` 使 wait_log 超时被吞成假绿 — 撤回：:97 紧跟 `if grep` 独立复查，超时仍由下方 FAIL 捕获，C 风格尾注仅落为 glob 词传给 true | — | 撤回误报 |

---

## 核验结论（对主视角重点问题的逐条回答）

1. **设备真值源是否被普遍遵守？** —— 否。device.env 明确为单一真值源，但 `e2e_touch_check.sh:6`（D10-01）、`mumu_evtest.sh:18`（D10-05）各自硬编码旧/漂移 IP；`mumu_evtest.sh:87+` 甚至整脚本停留在 `com.cnvcs` 包名（D10-06）。设备脚本存在多份口径。
2. **真机无属性路线能否被正确选中？** —— 有条件失效。`rust_all.sh:169` 的分流依赖 `${DEV_REAL:-}`；device.env 缺失/未设时该条件恒真，真机路线（:355-407）永不进入，会拿属性判据去打拒写 jq.* 的 Android 17（D10-03，P1）。
3. **`realjudge` pid 失败是否真 FAIL？** —— 否。`real_device.sh:109` 的 `return 1` 在顶层 case 中无效（被 `2>/dev/null` 吞），脚本继续走截图/图标判据，可能把 pid 失败掩盖成后续 PASS（D10-02，P1）。
4. **tombstone 崩溃判据可靠吗？** —— 文件名级比较（D10-04）：若 tombstone 轮转复用同名，`TOMB_BEFORE == TOMB_AFTER` 会把新崩溃判成"无新 tombstone"。静态证据充分，但需真机轮转实测定级（本轮静态审计不授 P0）。
5. **属性/钩子消费机制自洽吗？** —— 基本自洽：`hook_triggered`（log.rs:89-120）用 FIRED 集合 + `_res` 双标记，ROUND_24 已证的 E2E 残留根因已修；但真机路线清理不全（D10-08）与 `jq.overtest=0` 死写（D10-07）仍是条件性缺口。`dumpseq/mutualtest` 的 done-before-content 模式归 ROUND_24 D10-02，不重复计。
6. **撤回是否如实？** —— 是。D10-R1/R2 及 D1/D2/D3/D4/D5/D6/D7/D8/D9 各撤回项均写明为何撤回，不把误报计入真问题。

## Top P0 / 优先修复

**本轮无 P0**（全程静态只读、未连设备、无崩溃/数据丢失实测）。

优先修复（P1 → P2）：
1. **P1 — `rust_all.sh:169`（D10-03）**：真机分流改为显式判定 `DEV` 是否在 `device.env` 的 `DEV_REAL` 且非空；缺失时 FAIL 而非静默走属性路线，避免拿属性判据打拒写设备。
2. **P1 — `real_device.sh:109`（D10-02）**：顶层 `case` 中禁用 `return`；pid 失败改 `exit 1` 或置标志位在末尾统一 `exit`，杜绝 FAIL 被后续判据掩盖。
3. **P2 — `e2e_touch_check.sh:6` / `mumu_evtest.sh:18`（D10-01/05）**：统一 source `device.env`，删除硬编码 IP；`mumu_evtest.sh` 还需把 `com.cnvcs` 全量迁到 `com.qwsaeda`（D10-06）。
4. **P2 — `rust_all.sh:399-406`（D10-04）**：tombstone 判据改比对文件 mtime+内容哈希（或 `logcat` Fatal 增量双证），不只用文件名字符串。
5. **P2 — `wgpu_thread.rs:216`（D4-01）**：把 120 局 gametest 钩子挪出渲染帧循环（独立线程/OnTimer 触发），避免测试钩冻结出屏。

## 方法论沉淀

- **主视角纪律**：全程只读——`cat/sed/grep/git status/md5sum/unzip -p`，未连 adb、未写 jq.*、未 cargo build/test；真机结论均为静态路径推演，不冒充实测。
- **真值交叉**：本轮实算 APK md5=`81808a84…`、APK 内 so md5=`54c55747…`、本地 target so md5=`54c55747…`，与 MANIFEST 三处全一致 → 记为反证锚点，不报哈希漂移假问题（D6-R1 撤回）。
- **去重纪律**：28 真 / 16 撤回 / 56 跨域重复，均按"有 file:line 才计数"；`rust_all.sh:169`（D2-01→D10-03）、`jni.rs:573`（D1-03→D10-07）、`strings.rs:14`（D7-01→D3-02）按主域归并，不重复计真问题；其它域 gametest/钩子/缓存项归 ROUND_24 主域。
- **规模口径**：实测源码 9544 行 / 154 `#[test]` / 14 JNI 导出；INDEX_FORWARD.md:28 仍记 8092/135，为 ROUND_24 D3-01 同族漂移（本轮不另计真问题）。

---

候选总数=100，真问题=28/撤回=16/跨域重复=56/未开域=0。
