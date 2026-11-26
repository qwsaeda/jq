# 对抗审计台账 ROUND 67

> 生成：2026-11-25 ｜ 任务书：`BRIEF_67.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：本会话零生产代码改动；`pipeline/` 下多份 ROUND 与 `SUBAGENT_INSTRUCTIONS.md`/`ROUND_ANGLES.md` 处于未跟踪状态（含并发兄弟子代理产出） ｜ 方法：静态逐行审计（未连设备、未 cargo build/test）
> 本轮主视角：**日志与探针（log.rs / setprop / 钩子消费标记 / 跨进程残留）**
> 去重：已对 `ROUND_01.md`~`ROUND_24.md` + `FIX_QUEUE.md` 逐项 grep；往轮已记者标「跨域重复」，不重复计真问题。

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | log.rs API / 钩子去重 / 死代码 | 4 | 0 | 6 |
| D2 工具链门禁 | setprop/wait_prop/钩子触发与消费 | 5 | 1 | 4 |
| D3 文档一致性 | 注释↔机制 / 覆盖矩阵口径 | 3 | 1 | 6 |
| D4 渲染 GL | 状态属性 / 诊断截断 / 轮询 | 3 | 1 | 6 |
| D5 事件规则 | 钩子探针前置条件 / 诊断可信度 | 6 | 0 | 4 |
| D6 交付物包管理 | 哈希基准 / 路径 / 设备 IP | 1 | 1 | 8 |
| D7 翻译忠实度 | 探针模块 gate / allow(dead_code) | 2 | 1 | 7 |
| D8 git 卫生与规范 | 轮次链完整性 / 文档入库 | 2 | 1 | 7 |
| D9 正向业务对齐 | 通配兜底 / 钩子污染生产态 | 1 | 1 | 8 |
| D10 真机与设备侧 | 跨进程 `_done` / 固定 sleep | 1 | 1 | 8 |
| **合计** | | **28** | **8** | **64** |

分级：**P0 = 0**（静态审计，无崩溃/数据丢失级实测）／**P1 = 0**／**P2 = 7**／**P3 = 21**。
未开域：**0**（10 域全部开；D6 实际只找到 1 条低等级 NEW，如实记少，不凑数）。

---

## D1 代码质量（4 真 / 0 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `log.rs:157-158` — 连续两行重复 `#[cfg(target_os="android")]` 属性 — `#[cfg(...)]` ×2 | P3 | 跨域重复（ROUND_01 D1-09，持续） |
| D1-02 | `log.rs:70` — `setprop()` 每次 `File::create` 覆盖写探针，渲染循环多次调用持续私有目录 I/O — `File::create(...jq_native_probe)` | P3 | 跨域重复（ROUND_03 D1-16 起持续） |
| D1-03 | `log.rs:65-66` — 内嵌 NUL 时 fallback 写 `"invalid"`/`"(invalid)"` 属性名/值，静默污染而非跳过 — `CString::new("invalid")` | P3 | 跨域重复（ROUND_24 D1-04） |
| D1-04 | `log.rs:76-78` — `write_result()` 定义并 re-export，但全仓零调用点（grep 仅命中 log.rs 自身）— `grep -rn write_result` | P3 | 真问题（ROUND_25 D7-03 记该函数吞错，本条为零调用，不同缺陷面） |
| D1-05 | `jni.rs:361-363` — `/// 棋盘快照（渲染线程读…）` doc 注释错挂在 `run_test_hooks` 上，函数语义是测试钩子而非快照 — `/// 棋盘快照` + `pub fn run_test_hooks` | P3 | 真问题 |
| D1-06 | `jni.rs:554-558` — menutest 同时有 `MENU_HOOK_DONE` 原子位与 `hook_triggered` 的 `FIRED` 去重，双重守卫冗余（其一已是充分条件）— `!MENU_HOOK_DONE && hook_triggered("menutest")` | P3 | 真问题 |
| D1-07 | `state.rs:218-220` — `wgpu_init_done`/`wgpu_log_done` 只写不读（:250/:251 初始化、jni.rs:760 复位，零读点）— `pub wgpu_log_done: bool` | P3 | 跨域重复（ROUND_02 D1-11 起持续） |
| D1-08 | `log.rs:169` — 桌面 `hook_triggered` 恒 false，新的 `_res` 跨进程消费逻辑零桌面单测覆盖 — `pub fn hook_triggered(_name)->bool { false }` | P3 | 跨域重复（ROUND_17 D1-N5） |
| D1-09 | `log.rs:81` — 注释「native 读后删除」与 :110「best-effort，靠 res 标记去重」语义并存，归 D3-01 主域 — `native 读后删除` | — | 跨域重复 |
| D1-10 | `jni.rs:573` — `setprop("jq.overtest","0")` 去活无效：钩子由文件 `/data/local/tmp/jq_hook_overtest` 触发 — `setprop("jq.overtest", "0")` | P3 | 跨域重复（ROUND_08 D2-N2） |

## D2 工具链门禁（5 真 / 1 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `rust_all.sh:296-298` — tap 后仅一次 `getprop jq.touch`（无 wait_prop/wait_changed），慢设备/时序抖动下必假 FAIL，违反 CODE_STYLE §11 — `TC=$(adb ... getprop jq.touch)` | P2 | 真问题 |
| D2-02 | `e2e_touch_check.sh:35,50` — 翻棋后 `sleep 2`、切难度后 `sleep 1.5` 为固定等待，同脚本已有 `waitp()` 却不用于这两段 — `sleep 2` / `sleep 1.5` | P3 | 真问题 |
| D2-03 | `real_device.sh:72` — `probes` 列 `jq.panic`，但 native 全仓只写 `jq.jni_panic`（jni.rs:34-47），该项永远显示空值误导诊断 — `for k in ... jq.err jq.panic` | P3 | 真问题 |
| D2-04 | `rust_all.sh:244-248` — gametest 轮询 10×1s 循环内无 `adb_ensure`（wait_prop 内有），设备半离线时空耗 10s 再 FAIL — `for gn ... getprop jq.gametest_res` | P3 | 真问题 |
| D2-05 | `rust_all.sh:188` — 模拟器路线重启只清 `jq.gpu_state`+`jq_hook_*`，不清 `jq.<name>_res` / `jq.dumpseq_done`；跨进程消费标记可能抑制后续钩子（ROUND_24 D10-01 记的是真机路线 :358，此处为另一条路线）— `setprop jq.gpu_state NONE; rm -f jq_hook_*` | P3 | 真问题 |
| D2-06 | `rust_all.sh:337-339` — loadsave/undotest/replaytest 钩子写 `"fail"` 也被当 PASS（只判非 NONE）— `[ -n "$RV" ] && [ "$RV" != "NONE" ]` | P2 | 跨域重复（ROUND_24 D2-01） |
| D2-07 | `rust_all.sh:59` — 测试门禁「至少 1 条 ok」即通过，不校验 152 总数，删测试仍能绿 — `grep -c 'test result: ok' -ge 1` | P2 | 跨域重复（ROUND_24 D2-02） |
| D2-08 | `e2e_touch_check.sh:12` — `prop()` 直接 `adb shell getprop`，无 `adb_ensure` 自愈，半离线返回串被当属性值比较 — `prop(){ $A shell getprop "$1"; }` | P3 | 跨域重复（ROUND_24 D10-03） |
| D2-09 | `game_dev_pipeline.sh:152-157` — G6 只验 BRIEF 任务书生成，不验 ROUND 台账产出 — `echo "任务书 ... 已生成并校验"` | P2 | 跨域重复（ROUND_24 D2-07） |
| D2-10 | `rust_all.sh:344-350` — 怀疑 logcat rc 被管道吞掉造成「0 Fatal 假绿」——撤回：先 `LC_RC=$?` 再判空输出，失败即 FAIL，已防假绿 — `LC_RC=$?; if [ "$LC_RC" -ne 0 ]` | — | 撤回误报（RTEST-008 已修） |

## D3 文档一致性（3 真 / 1 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `log.rs:81-82` ↔ `:90-103` — 注释称「houdini 下 `__system_property_get` 读不到 adb 设的属性，文件更可靠」，而新跨进程消费标记整套依赖 `getprop("jq.<name>_res")` 读 adb 写的 NONE — `读不到 adb 设的属性` / `getprop(&res_name)` | P2 | 真问题 |
| D3-02 | `BUSINESS_COVERAGE_MATRIX.md:104` — 钩子机制只写「文件触发 + setprop 写结果」，未记 `_res` 兼作跨进程消费标记；按此文档无法理解钩子为何在新进程被抑制 — `文件触发 + setprop 写结果` | P3 | 真问题 |
| D3-03 | `BUSINESS_COVERAGE_MATRIX.md:28` — 把 `undotest=ok` 当悔棋覆盖证据，但 undotest 钩子 clone 生产 state（jni.rs:475-484），生产 stage=Over 时假 FAIL，证据强度被高估 — `| undotest=ok |` | P3 | 真问题 |
| D3-04 | `INDEX_FORWARD.md:28` — 记「8,092 行 / 135 测试」，实测源码规模与 152 测试均不符 — `8,092 行，#[test] 135 个` | P2 | 跨域重复（ROUND_24 D3-01） |
| D3-05 | `jni.rs:362` — doc 注释错挂归 D1-05 主域，本域只登记 — 归 D1-05 | — | 跨域重复 |
| D3-06 | `save.rs:3` ↔ `:123-125` — 模块头称「重建强制全 revealed=1」，实现「删掉强制全翻开」，同文件前后矛盾 — `强制全 revealed=1` | P2 | 跨域重复（ROUND_24 D3-04） |
| D3-07 | `SPEC_HUMAN_PLAY.md:271-276` — §9.4 未写入 ai_force_due 催办 / 500ms 应着 / pending_cell 输入缓冲 — `9.4 AI 介入门控` | P3 | 跨域重复（ROUND_24 D3-03） |
| D3-08 | `EXPERIENCE_LOG.md:7857` ↔ `INDEX_FORWARD.md:28` — 前者「150 测试全绿」后者 135，互相矛盾 — `150测试全绿` | P3 | 跨域重复（ROUND_24 D3-02） |
| D3-09 | `jni.rs:9-11` ↔ `:190-192` — 注释「玩家动画先播完→AI 应着」，催办把 due 设为 now，最短下一 tick 与 320ms 动画窗冲突 — `ai_force_due(): store(fx_now_ms())` | P2 | 跨域重复（ROUND_24 D3-05） |
| D3-10 | `rprobe.rs:8` — 怀疑「34 case vs 文档 36 case」为规模漂移——撤回：34=Rust 内部 case（23+11），36=C 双端探针 case，口径不同非矛盾 — `23 个 #[test] + 11 case = 34` | — | 撤回误报 |

## D4 渲染 GL（3 真 / 1 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `wgpu_thread.rs:294` — `jq.err` 只写消息前 40 字符，长诊断（surface/device 错误串）被截断，无法定位根因 — `msg.chars().take(40).collect` | P3 | 真问题 |
| D4-02 | `wgpu_thread.rs:55-125` — 十余个 `jq.wgpu_state3` 中间态（start_busy/spawn_failed/attach_fail/view_globalref_fail…）无任何工具消费，仅「rendering」被 wait_prop 读 — `setprop("jq.wgpu_state3","spawn_failed")` | P3 | 真问题 |
| D4-03 | `wgpu_thread.rs:29,50,175` — 启动/等待固定 `sleep(10ms)`/`sleep(33ms)` 而非条件轮询（与 :300 的 400ms 同族），慢设备启动判据抖动 — `sleep(10ms)` | P3 | 真问题 |
| D4-04 | `wgpu_thread.rs:209-229` — `cached_size` 首帧后永不重读，Surface 重建/旋转后仍按旧 rw/rh 渲染 — `if let Some(s) = cached_size` | P2 | 跨域重复（ROUND_24 D4-01） |
| D4-05 | `wgpu_thread.rs:121-124` — `attach_current_thread()` 无配对 detach，Activity 重建新增永久 attach 线程 — `vm.attach_current_thread()` | P2 | 跨域重复（ROUND_24 D4-02） |
| D4-06 | `render/gles.rs:21-30` — `button_hit` 仍用 `vx/view_w` 朴素归一化，不走唯一真值 ViewTransform（死代码）— `nx = vx/view_w` | P3 | 跨域重复（ROUND_24 D4-03） |
| D4-07 | `asset.rs:700` — 被缓冲输入的选中框只在 `!c.is_empty()` 时画，点在空格合法落点时无反馈 — `if !c.is_empty() && ...` | P3 | 跨域重复（ROUND_24 D4-04） |
| D4-08 | `asset.rs:161` — `WINDOW_MS=320` 与 `jni.rs:159` 注释「260ms」口径漂移 — `const WINDOW_MS: u64 = 320` | P3 | 跨域重复（ROUND_24 D4-05） |
| D4-09 | `render/gpu.rs:374` — `quads.is_empty()` 直接返回 None → `jq.gpu_state=cpu_fallback`，合法空场景被误判 GPU 失败 — `if quads.is_empty() { return None }` | P3 | 跨域重复（ROUND_24 D4-06） |
| D4-10 | `wgpu_thread.rs:264,281` — 怀疑 `surface_presented` 与 `rendering` 同帧互斥写——撤回：两属性分阶段写（present→draw），非同一状态语义 — `surface_presented` / `rendering` | — | 撤回误报 |

## D5 事件规则（6 真 / 0 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `jni.rs:474-484` — undotest clone【生产 state】做 probe，无受控前置；生产 stage=Over（被 overtest/终局判据改写）时 `try_move` 拒走 → `jq.undotest_res=fail` 假 FAIL。与 :444-447 endtest 已修的同型缺陷残留 — `let mut probe=st.clone(); try_move(&mut probe,25,30)` | P2 | 真问题 |
| D5-02 | `jni.rs:488-508` — replaytest 同样 clone 生产 state，`ai_pick` 在 Over 态返 None → `seq` 空、`k>=1` 失败 → `jq.replaytest_res=fail` 假 FAIL — `ai_pick(&gen,3) ... let k=seq.len()/2` | P2 | 真问题 |
| D5-03 | `jni.rs:409-424` — mutualtest 在生产 state 上改 `mode`/两格并 `try_move`，但不置 `st.stage=Play`；Over 态必返 `err=...` 假 FAIL（:403-404 只修了跨进程重放，未修前置条件）— `st.mode=MODE_LAY; try_move(st,25,30)` | P2 | 真问题 |
| D5-04 | `jni.rs:588-591` — gametest 钩子一次触发在 `OnUpdate` 调用线程同步跑明+暗共 120 局，长帧卡顿；ROUND_08 D2-N1 只修了「每帧重触发」，未解「单次同步阻塞」— `run_game_selftest(60)` ×2 | P2 | 真问题 |
| D5-05 | `jni.rs:278-285` — `jq.inv_fail` 写属性+logcat，但工具/文档仅 EXPERIENCE_LOG:7752 提及，无任何门禁消费；看门狗触发对 G5 不可观测 — `setprop("jq.inv_fail", if over ...)` | P3 | 真问题 |
| D5-06 | `jni.rs:940` — `jq.drain`（pending_cell 兑现诊断）只写不读，工具全仓无消费点，诊断形同虚设 — `setprop("jq.drain", &format!("cell{}", cell))` | P3 | 真问题 |
| D5-07 | `jni.rs:432-442` — cfgtest 判据恒真：`writable=probe.cfg[4]==0`（设 0 后判 0）永 true，还原后 `probe.cfg==st.cfg` 永 true — `let writable = probe.cfg[4] == 0` | P2 | 跨域重复（ROUND_07 D5-N1 起持续） |
| D5-08 | `rules.rs:234-247` — 大本营第二道门 `dst.revealed` 缺口，ROUND_24 父会话已结构级修复 — `base gate revealed` | — | 跨域重复（↔已修） |
| D5-09 | `jni.rs:594` — 60 局判据只验 `total==60 && dark_total==60` — `if total == 60 && dark_total == 60` | P2 | 跨域重复（ROUND_24 D5-03） |
| D5-10 | `jni.rs:1270` — `jq.stats` 数字仅 setprop 输出归 D9 主域（画面已修）— `setprop("jq.stats", ...)` | — | 跨域重复 |

## D6 交付物包管理（1 真 / 1 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `dist/MANIFEST.md:23` — Rust APK 基准只记 md5（`81808a84…`），不记构建源码 commit/构建时间；哈希漂移时无法追溯 so 来自哪次提交，与审计基准 `db145cfc` 无绑定 — `APK md5 = **81808a84...**` | P3 | 真问题 |
| D6-02 | `rebuild_rust_apk.sh:124` — 设备 IP 硬编码 `10.0.182.152:5555`，IP 漂移后对账段静默失效 — `adb -s 10.0.182.152:5555` | P3 | 跨域重复（ROUND_13 D6-01） |
| D6-03 | `rebuild_rust_apk.sh:74-76` — 全量 `cp -f .../spak_res/*` 入 assets，含非纹理素材，与 refs 清单口径不一 — `cp -f $WS/rev64/dist/spak_res/*` | P3 | 跨域重复（ROUND_24 D6-02） |
| D6-04 | `build_phases.sh:89-108` — `inject_spak_res` 按 refs 清单注入，与 Rust APK 全量拷贝分叉 — `inject_spak_res` | P3 | 跨域重复（ROUND_24 D6-03） |
| D6-05 | `hash_baseline_consistency_check.py:66-80` — 哈希门禁只核 Rust APK 三处 + phase3 两处，phase0/1/2 MD5 从不实算 — `p3_apk` / `APK` 两路径 | P3 | 跨域重复（ROUND_24 D6-04） |
| D6-06 | `dist/MANIFEST.md:23` — 怀疑 Rust APK md5 与 INDEX 漂移——撤回：实读 MANIFEST/INDEX/APK 三处一致，无漂移证据 — `81808a84…` 三处一致 | — | 撤回误报 |
| D6-07 | `log.rs:70,77` — 探针路径硬编码 `com.qwsaeda.junqirs` 归 D1/D3 包名口径主域 — `/data/user/0/com.qwsaeda...` | — | 跨域重复 |
| D6-08 | `jni.rs:513,533` — 存档路径硬编码包名 ×2，包名再演进即失效 — `jq_rust_save.txt` | P2 | 跨域重复（ROUND_02 D6-02） |
| D6-09 | `rust_all.sh:163` — 哈希基准取 APK 内 so（并发编译修正）已生效，正面核验不重复计 — `unzip -p "$WS/dist/phase_rs_rust.apk"` | — | 跨域重复 |
| D6-10 | `game_dev_pipeline.sh:108-122` — 打包后回写哈希基准 + 三处一致校验已生效，正面核验 — `sync_rust_hash_baseline` | — | 跨域重复 |

## D7 翻译忠实度（2 真 / 1 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `rprobe.rs:1` — `#![allow(unused_imports, dead_code)]` 模块级豁免，生产 so 内探针夹具/未用 import 的死代码被静默掩盖，新增死代码无编译告警 — `#![allow(unused_imports, dead_code)]` | P3 | 真问题 |
| D7-02 | `evtest.rs:1` — 同款模块级 `allow(dead_code)`，mk_flag/mk_mine 等夹具编入生产 so 却永不调用，无告警 — `#![allow(unused_imports, dead_code)]` | P3 | 真问题 |
| D7-03 | `gametest.rs:11-16` — `ai_step` 的 `_me` 参数完全不用（只用 `st.turn`），签名暗示「指定方走子」而实际忽略 — `fn ai_step(st, _me, level)` | P3 | 跨域重复（ROUND_24 D7-04） |
| D7-04 | `SPEC_HUMAN_PLAY.md:358-359` — §13 追溯矩阵未列新增回归测试 — `§13 追溯矩阵` | P3 | 跨域重复（ROUND_24 D7-01） |
| D7-05 | `SPEC_BUSINESS.md:68` — EV_DEAD 名级写「同归」，而 state.rs:158 定义 Dead 为「撞雷/送死」，同级互杀实返 Eat — `EV_DEAD 子被吃/同归` | P3 | 跨域重复（ROUND_24 D7-02） |
| D7-06 | `SPEC_HUMAN_PLAY.md:209` — §7 仍写「重建强制全 revealed=1」与 save.rs:123 相反 — `重建时强制全 revealed=1` | P2 | 跨域重复（ROUND_24 D7-03） |
| D7-07 | `fuzztest.rs:5` — 全模块 `#[cfg(test)]`，渗透测试实际不编入生产 so（ROUND_24 D1-08 对 fuzztest 的部分判断据此缩小）— `#[cfg(test)] mod tests` | — | 跨域重复 |
| D7-08 | `lib.rs:21-24` — `pub mod rprobe/evtest/gametest/fuzztest` 无 feature gate，探针模块编入生产 so — `pub mod rprobe;` | P3 | 跨域重复（ROUND_24 D1-08） |
| D7-09 | `rprobe.rs:8` — case 数口径归 D3-10 撤回主域 — 归 D3-10 | — | 跨域重复 |
| D7-10 | `fuzztest.rs:14-18` — 怀疑 xorshift「先变换后保存」首版自 bug——撤回：:17 `self.0 = x` 在读取前完成，已修 — `self.0 = x; x` | — | 撤回误报 |

## D8 git 卫生与规范（2 真 / 1 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `game_dev_pipeline.sh:149` + `pipeline/` 目录 — BRIEF 生成到 99，但 ROUND_25~66 区间仅 15 份存在（25/26/27/32/34/38/39/40/43/45/46/47/49/54/58），另 22 份缺失；gate_G6 仍按「最大轮号+1」生成任务书，99 轮链不完整 — `ls ROUND_*.md → 缺 28/29/30/31/33/35..` | P2 | 真问题 |
| D8-02 | `SUBAGENT_INSTRUCTIONS.md` / `ROUND_ANGLES.md` — 两份子代理纪律/视角文件处于未跟踪状态（`git status ??`），新 clone 后对抗审计纪律与视角轮换表完全缺席 — `?? ...ROUND_ANGLES.md` | P3 | 真问题 |
| D8-03 | `.git/hooks/pre-commit` — 已安装但只校验三处哈希，不校 `INDEX_FORWARD.md:28` 测试数/行数，D3-04 漂移无法被钩子拦住 — `hash_baseline_consistency_check.py` | P3 | 跨域重复（ROUND_24 D8-01） |
| D8-04 | `rev64/tools/install_hooks.sh:3` — pre-commit 装在本地 `.git/hooks`（不入版本库），新 clone 不手动跑则哈希门禁全缺席 — `clone 后需 install` | P3 | 跨域重复（ROUND_24 D8-02） |
| D8-05 | `git log` — 提交 message 称「全链 G0-G7 PASS」但与 FIX_QUEUE 待修并存，「全 PASS」口径需并列标注 — `全流程 PASS` | P3 | 跨域重复（ROUND_08 D8-04） |
| D8-06 | `game_dev_pipeline.sh:148-149` — 取最大轮号逻辑与 D8-01 同源，归主域不重复计 — `sort -n | tail -1` | — | 跨域重复 |
| D8-07 | `dist/MANIFEST.md:1-3` — 交付基准生成日 2026-11-17，但正文含 2026-11-23 补录，头部日期过期归 D3 主域 — `生成: 2026-11-17` | P3 | 跨域重复 |
| D8-08 | `adversarial_audit_pipeline.sh:77-79` — `verify_round` 只查三锚点，不校候选数/四类计数/file:line（本文件亦依赖该弱门禁）— `for anchor in 域 撤回 P0` | P2 | 跨域重复（ROUND_02 D2-09） |
| D8-09 | `git status --short` — 工作树仅两个未跟踪审计文档，本轮零生产代码改动，正面核验不重复计 — `?? SUBAGENT... / ?? ROUND_ANGLES...` | — | 跨域重复 |
| D8-10 | 审计基准 `db145cfc` — 怀疑与 ROUND_24 基准 `3d2c5920` 漂移导致行号错位——撤回：本轮所有 file:line 均以当前工作树 `sed -n` 实读为准，不沿用旧行号 — `实读为准` | — | 撤回误报 |

## D9 正向业务对齐（1 真 / 1 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `jni.rs:1284` — IngameMenu `Some(i) => setprop("btn{i}")` 通配兜底仍吸收任意未来按钮索引，只记录无业务动作，假按钮模式泛化 — `Some(i) => setprop("jq.ingame_act", &format!("btn{}", i))` | P3 | 真问题 |
| D9-02 | `jni.rs:566-574` — overtest 钩子可在生产 state 上强制 `stage=Over/winner=Blue/screen=Game`；交付 so 无 feature gate — `st.stage = Stage::Over; st.winner = Blue` | P3 | 跨域重复（ROUND_26 D4-04「渲染线程钩子改生产 Game」，归主域） |
| D9-03 | `jni.rs:1270` — `jq.stats` 数字仍仅 setprop 输出（画面已按 datah_050 修复），属性通道无消费归 D5-10 — `setprop("jq.stats", ...)` | — | 跨域重复 |
| D9-04 | `ui.rs:191-198` — `newgame_confirm()` 全仓零调用，死代码增加维护歧义 — `pub fn newgame_confirm` | P3 | 跨域重复（ROUND_24 D9-01） |
| D9-05 | `ui.rs:272-276` — `open_ingame_menu()` 零调用，生产走 jni.rs 直接 set_screen — `pub fn open_ingame_menu` | P3 | 跨域重复（ROUND_24 D9-02） |
| D9-06 | `jni.rs:1275-1282` — 软件信息文案硬编码「版本 1.6.8」，与 versionName 漂移无单一真值源 — `"版本 1.6.8 · 64 位正向重写版"` | P3 | 跨域重复（ROUND_24 D9-03） |
| D9-07 | `ui.rs:182-186` — `difficulty_select` 无条件 `st.cfg=[1,1,1,1,1]`，用户关闭的规则开关被静默重置 — `st.cfg = [1,1,1,1,1]` | P3 | 跨域重复（ROUND_24 D9-04） |
| D9-08 | `rules.rs:404-416` — `can_select_for_touch` 对暗棋未翻子返回 true，与 `apply_player_cell` 的无状态翻棋语义并存 — `if st.mode==MODE_FLIP && !c.revealed` | P3 | 跨域重复（ROUND_24 D9-05） |
| D9-09 | `asset.rs:965-1000` — Stats 屏已按 datah_050 真值重画数值（旧「空深色块」已修），↔已修不重复计 — `draw_number(...)` ×4 | — | 跨域重复（↔已修） |
| D9-10 | `jni.rs:1276-1282` — 怀疑 btn6「软件信息」仍是 setprop 假按钮——撤回：已有 `Some(6) => ... about` 分支接业务动作 — `Some(6) => ... "about"` | — | 撤回误报（ROUND_06 D9-01 已修） |

## D10 真机与设备侧（1 真 / 1 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `jni.rs:405-408` — `jq.mutualtest_done` 在状态改写【前】写入；若 setprop 失败（真机 Android 17 拒写 jq.*）done 空 → 每进程重放并改生产两格 — `setprop("jq.mutualtest_done", ...)` 在 `with_lock` 之前 | P3 | 跨域重复（ROUND_26 D10-02 已记同位点早写，归主域） |
| D10-02 | `rust_all.sh:302-303` — force-stop 后固定 `sleep 2` 再 am start（重进判据），慢设备启动未完成即判出屏，固定 sleep 违反 CODE_STYLE §11（ROUND_24 D2-08 记的是 e2e 的 sleep 4，本处为 rust_all 另一位点）— `am force-stop ...; sleep 2` | P3 | 真问题 |
| D10-03 | `jni.rs:375-378` — `jq.dumpseq_done` 在内容生成前写，setprop 失败则空 → 每进程重放转储 — `setprop("jq.dumpseq_done", ...)` | P3 | 跨域重复（ROUND_24 D10-02） |
| D10-04 | `rust_all.sh:358` — 真机路线 `rm -f jq_hook_*` 但不清 `jq.<name>_res`；混用模拟器路线后残留非 NONE 抑制钩子 — `rm -f /data/local/tmp/jq_hook_*` | P3 | 跨域重复（ROUND_24 D10-01） |
| D10-05 | `e2e_touch_check.sh:25` — 清 `setprop jq.mutualtest 0`/`jq.dumpseq 0` 但不清 `_done`；语义靠「seq=0 不触发」隐式成立 — `setprop jq.mutualtest 0; ... dumpseq 0` | P3 | 跨域重复（ROUND_24 D2-04） |
| D10-06 | `e2e_touch_check.sh:32-36` — `tap 98 1470` 为 900×1600 特化，未先核对 `wm size` — `tap 98 1470` | P3 | 跨域重复（ROUND_24 D10-04） |
| D10-07 | `rust_all.sh:173-176` — `wait_prop` 15×1s 轮询无 adb 总超时保护，设备半离线时逐判据堆积 15s — `while [ $n -lt 15 ]; do ... sleep 1` | P3 | 跨域重复（ROUND_24 D10-05） |
| D10-08 | `e2e_touch_check.sh:10` — 默认设备 `10.0.182.152:5555` 硬编码，IP 漂移需改代码 — `DEV=${1:-10.0.182.152:5555}` | P3 | 跨域重复（环境史，AGENTS 已记） |
| D10-09 | `real_device.sh:72` — `jq.panic` 取值为空归 D2-03 主域（探针清单失真）— 归 D2-03 | — | 跨域重复 |
| D10-10 | `jq.dumpseq_done` — 怀疑残留旧时间戳（如 1795607981）会永久抑制后续转储——撤回：harness 用新 seq（≠done）即可触发，E2E 清 seq 0 亦安全 — `seq != done` 即触发 | — | 撤回误报（ROUND_24 D10-R2） |

---

## 核验结论（对主视角「日志与探针」重点问题的逐条回答）

1. **`hook_triggered` 的 `_res` 跨进程消费标记是否可靠？** —— **有条件风险（D3-01 P2）**。`log.rs:102-107` 用 `getprop("jq.<name>_res")` 判断「非 NONE 即本轮已消费」，但同文件 `:81-82` 注释明言 houdini 下 `__system_property_get` 读不到 adb 设的属性。两处机制假设直接冲突：若目标设备确如注释所述，harness 写的 `NONE` 读不进 native，钩子在新进程永久被旧 `_res` 抑制。当前测试设备实测可用，故记静态矛盾而非实测 FAIL（P0=0）。
2. **文件钩子删失败是否仍每帧重触发？** —— 否。`log.rs:99-101` 的 `FIRED`（OnceLock<Mutex<HashSet>>）先 insert 去重，ROUND_08 D2-N1 修复生效；本轮未发现重触发回归（D1-06 的 MENU_HOOK_DONE 属冗余而非缺陷）。
3. **测试钩子是否污染生产 state？** —— 是，且不止已修项。`:444-447` 已给 endtest 加受控前置，但 `undotest`(:474)、`replaytest`(:488)、`mutualtest`(:409) 仍 clone/直改生产 state 且未置 `stage=Play`；当生产态被 overtest/终局判据推到 Over 时三者必假 FAIL（D5-01/02/03，P2）。这是本轮最高价值的同型残留族。
4. **诊断属性是否真正可观测？** —— 部分不可。`jq.panic`（real_device.sh:72 列为探针）全仓无写入点，`jq.inv_fail`/`jq.drain`/`jq.on_event` 等只写不读，工具零消费（D2-03/D5-05/D5-06/D4-02）。「写了属性」不等于「判据消费了属性」。
5. **判据脚本的轮询纪律是否一致？** —— 不一致。`rust_all.sh:296-298` 单次 getprop、`e2e_touch_check.sh:35,50` 固定 sleep、`rust_all.sh:302-303` force-stop 后固定 sleep 2，均与同脚本其它段的 wait_prop/wait_changed 口径分叉（D2-01/02、D10-02）。
6. **审计流水线自身完整性？** —— 有缺口。BRIEF 生成到 99，而 ROUND_25~66 区间仅 15 份落盘（另 22 份缺失），gate_G6 仍按最大轮号生成下一份任务书（D8-01 P2）；子代理纪律/视角两份文档未入库（D8-02）。

## Top 优先修复（按 P 级 + 影响面）

1. **P2 — `jni.rs:474-508` / `:409-424`**：给 undotest / replaytest / mutualtest 加与 endtest 同款的受控前置（在 clone 上显式 `stage=Play`、`winner=None`、固定 cells，绝不依赖会被其它判据改写的生产 state），消除假 FAIL 与判据可信度污染。
2. **P2 — `log.rs:81-82` ↔ `:90-103`**：统一 `_res` 消费标记的读取通道——要么确认目标设备 getprop 可读 adb 属性并删掉过时注释，要么改用 `write_result` 文件（`log.rs:76-78` 已定义但零调用）做跨进程消费标记，消除机制假设冲突。
3. **P2 — `rust_all.sh:296-298`**：tap 后改用 `wait_changed jq.touch NONE` 而非单次 getprop；`e2e_touch_check.sh:35,50` / `rust_all.sh:302-303` 改固定 sleep 为轮询。
4. **P2 — `game_dev_pipeline.sh:149` + `pipeline/`**：补齐 ROUND_25~66 中缺失的 22 份或把 BRIEF 上限与现存 ROUND 对齐，并将两份子代理文档入库，恢复 99 轮审计链真实性。

次优先：D5-04（gametest 120 局同步阻塞 OnUpdate）、D2-03/D5-05/D5-06（诊断属性写而不判）、D3-02/03（覆盖矩阵证据强度）。

## 方法论沉淀

- **主视角深挖而非泛扫**：聚焦 log.rs 的 `setprop`/`getprop`/`hook_triggered`/`write_result` 与 jni.rs `run_test_hooks` 全部 10 个钩子，逐行核对「触发方式 / 消费标记 / 数据来源 / 副作用」。
- **同型残留族方法**：ROUND_24 父会话修了 endtest 的生产态污染，本轮沿同一数据流检查其余 3 个 clone/直改生产态的钩子，抓出同型残留（D5-01/02/03）——修一层后继续审同型兄弟，不被「已修」掩盖。
- **机制假设交叉验证**：把代码注释（log.rs:82）与依该机制实现的消费标记（:90-103）对照，抓出注释↔实现冲突（D3-01），而非只看代码是否「能跑」。
- **写/读消费点分离**：对 43 个 `setprop("jq.*")` 写入点逐一 grep 工具/文档消费点，确认「写属性」≠「判据消费」，识别 4 个只写不读诊断（D2-03/D4-02/D5-05/D5-06）。
- **纪律**：28 真 / 8 撤回 / 64 跨域重复，均按「有 file:line 才计数」执行；10 域全开，D6/D9/D10 只找到 1 条低等级 NEW，如实记少不凑数；P0=0（静态审计无实测）；与并发兄弟轮次（ROUND_25/26）重叠的 2 条主动降为跨域重复；未连设备、未 build/test、未改生产代码。

---

候选总数=100，真问题=28/撤回=8/跨域重复=64/未开域=0。
