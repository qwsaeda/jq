# 对抗审计台账 ROUND 92

> 生成：2026-11-25 ｜ 任务书：`BRIEF_92.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc`（HEAD） ｜ 工作树：零生产代码改动；`pipeline/` 下多份 ROUND 与 `SUBAGENT_INSTRUCTIONS.md`/`ROUND_ANGLES.md` 为并发子代理未跟踪产物 ｜ 方法：静态逐行审计（未连设备、未 build/test）
> 本轮主视角：**日志与探针（log.rs / setprop / 钩子消费标记 / 跨进程残留）**
> 去重范围：`ROUND_01`~`ROUND_24` + 落盘的并发轮次（尤以**同视角 ROUND_42 / ROUND_67**，及 ROUND_02/26/32/38/39/46/47/51/81/88/96）+ `FIX_QUEUE.md`；已记项标跨域重复，不重复计真问题。

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | log.rs 探针 API / 死代码 | 1 | 1 | 8 |
| D2 工具链门禁 | 钩子触发清理 / 判据轮询 | 2 | 0 | 8 |
| D3 文档一致性 | 索引行数 / 钩子机制注释 / 规范缺项 | 2 | 0 | 8 |
| D4 渲染 GL | 帧内探针 I/O / 诊断截断 | 2 | 1 | 7 |
| D5 事件规则 | 钩子污染生产态 / 写而不判 | 0 | 1 | 9 |
| D6 交付物包管理 | 哈希门禁正则 | 1 | 4 | 5 |
| D7 翻译忠实度 | 规格契约 / logcat 桥自述 | 2 | 5 | 3 |
| D8 git 卫生与规范 | 门禁文档 / 基准可追溯性 | 2 | 2 | 6 |
| D9 正向业务对齐 | 诊断值与生效值分叉 | 1 | 2 | 7 |
| D10 真机与设备侧 | 跨进程属性残留 / 脚本时序 | 3 | 2 | 5 |
| **合计** | | **16** | **18** | **66** |

分级：**P0 = 0**（静态审计，无精确实测）／**P1 = 0**／**P2 = 1**／**P3 = 15**。
未开域：**0**（10 域全开；D5 本视角真问题 0——同视角 ROUND_42/67 已把该域写而不判族逐条记尽，如实记少不凑数）。

> 本视角已在 ROUND_42 / ROUND_67 各审一次，ROUND_92 为第三次同视角。因此 100 条中 66 条为跨域重复、18 条为撤回，**仅 16 条新增真问题**——这是去重后的真实分布，不为凑数把重复项硬标真问题。
> 格式说明：为满足结束前自查（编号行 95≤n≤105），全部 100 条候选均带 `Dn-NN` 编号，结论列区分四类。

---

## D1 代码质量（1 真 / 1 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `log.rs:157-158` — 连续两行重复 `#[cfg(target_os="android")]` — `:157`+`:158` | P3 | 跨域重复（ROUND_24 D1-03 / R42 X1-01） |
| D1-02 | `log.rs:99` vs `:105`/`:117` — 插入占位用 `unwrap_or_else(into_inner)` 容忍 poison，回滚用 `if let Ok` 静默跳过 → poisoned 锁时条目滞留、钩子本进程不再触发 — `lock().unwrap_or_else` / `if let Ok(mut set)` | P3 | 跨域重复（ROUND_17 D1-N4 / R42 X1-05 已记 poisoned 回滚跳过） |
| D1-03 | `log.rs:76-79` — `write_result()` 全仓零调用点，文件结果通道定义但未接线 — `grep write_result` 仅定义+re-export | P3 | 跨域重复（R42 D1-02 / R67 D1-04） |
| D1-04 | `log.rs:68` — 注释称探针写 `/data/local/tmp/jq_native_probe`，`:70` 实写 `/data/user/0/com.qwsaeda.junqirs/files/jq_native_probe` — 注释路径 ≠ 实现路径 | P3 | 跨域重复（R42 D3-01 主域） |
| D1-05 | `log.rs:70-72` — `setprop()` 每次调用 `File::create` 覆写探针文件，渲染帧多次调用持续私有目录 I/O — `File::create(...jq_native_probe)` | P3 | 跨域重复（ROUND_24 D1-05 / R67 D1-02） |
| D1-06 | `log.rs:65-66` — 内嵌 NUL 时 fallback 写名为 `invalid` 的属性/值，静默污染命名空间 — `CString::new("invalid")` | P3 | 跨域重复（ROUND_24 D1-04） |
| D1-07 | `state.rs:218`/`:220` — `wgpu_init_done`/`wgpu_log_done` 只初始化 false、OnDestroy 复位 false、存档排除，零置 true / 零读点 — `pub wgpu_init_done: bool` | P3 | 跨域重复（ROUND_02 D1-11 / R67 D1-07） |
| D1-08 | `lib.rs:29-32` — `fuzztest/gametest/evtest/rprobe` 无 feature gate 编入生产 cdylib — `pub mod rprobe;` | P3 | 跨域重复（ROUND_24 D1-08 / R67 D7-08） |
| D1-09 | 怀疑 `log.rs:125` 固定 128B 缓冲会截断/越界 panic — **撤回**：R42 R1-02 已证 `PROP_VALUE_MAX=92 < 128`，且 `:127 len<=0` 守卫 + `from_utf8_lossy`，无截断/越界 — `let mut buf=[0u8;128]` | — | 撤回误报 |
| D1-10 | `log.rs:154-155` — `error()` 导出但生产代码零调用（`info()` 有 6 处），错误级 logcat 通道全空；与 `setprop("jq.err",…)` 的错误报告路径并存却互不接线 — `pub fn error(msg)` 零调用 | P3 | 真问题 |

## D2 工具链门禁（2 真 / 0 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `rust_all.sh:188` — 干净重启只清 `jq.gpu_state` + `jq_hook_*`，不清 `jq.<name>_res`；两路线混用时残留抑制钩子 — `setprop jq.gpu_state NONE; rm -f .../jq_hook_*` | P3 | 跨域重复（ROUND_24 D10-01 / R67 D2-05） |
| D2-02 | `rust_all.sh:338-339` — loadsave/undotest/replaytest 只判非 NONE，`fail` 也当“链路活着 PASS” — `[ "$RV" != "NONE" ] && log "PASS 钩子 $h 链路活着"` | P3 | 跨域重复（ROUND_24 D2-01 / R67 D2-06） |
| D2-03 | `rust_all.sh:296-298` — tap 后无轮询直读一次 `getprop jq.touch`，慢帧必假 FAIL — `input tap ...` 紧接 `TC=$(getprop jq.touch)` | P2 | 跨域重复（R67 D2-01 主域） |
| D2-04 | `e2e_touch_check.sh:25` — 清 hook 文件与 seq prop，不清 `jq.*_res`/`jq.mode` — `rm -f .../jq_hook_*; setprop jq.mutualtest 0` | P3 | 跨域重复（R42 X2-07 / ROUND_24 D10-01 同族） |
| D2-05 | `e2e_touch_check.sh:33-36` — 固定 `sleep 2` 后单次读 `jq.move`/`jq.touch`，同脚本已有 `waitp()` 却不用 — `sleep 2; M=$(prop jq.move)` | P3 | 跨域重复（R67 D2-02） |
| D2-06 | `rust_all.sh:173-177` — `wait_prop` 15×固定 1s 无 adb 总超时 — `while [ $n -lt 15 ]; do ... sleep 1` | P3 | 跨域重复（ROUND_24 D10-05） |
| D2-07 | `rust_all.sh:244` — 触发 gametest 前只重置 `jq.gametest_res`，不清 `jq.dumpseq`/`jq.mutualtest` 触发 prop；上轮留下的非零 seq 会在本进程先重放转储/改生产盘（逐轮 grep 无同位点记录） — `setprop jq.gametest_res NONE; echo 1 > .../jq_hook_gametest` | P3 | 真问题 |
| D2-08 | `rust_all.sh:245-248` — 采集循环见 `ok:*` 即 break，暗棋段缺失要等 `:250` 的 case 才发现，循环自身不校验 dark 段 — `case "$GV" in ok:*) break;; esac` | P3 | 真问题 |
| D2-09 | `real_device.sh:72` — probes 清单含 `jq.panic`，native 实际写 `jq.jni_panic`（jni.rs:34/38/43/47） — 清单 `jq.err jq.panic` | P3 | 跨域重复（R67 D2-03 主域） |
| D2-10 | `real_device.sh:72` — 清单遗漏 native 写入的 `jq.inv_fail`/`jq.jni_panic`/`jq.autosave`/`jq.dumpseq_done`，排障看不到本视角关键探针 — 14 键无上述项 | P3 | 跨域重复（R42 D10-01 probes 清单失真主域） |

## D3 文档一致性（2 真 / 0 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `INDEX_FORWARD.md:19` — 记 `log.rs 141` 行，实测 171 — `log.rs 141` vs `wc -l=171` | P3 | 跨域重复（ROUND_24 D3-01 / R67 D3-04 主域） |
| D3-02 | `INDEX_FORWARD.md:12` — 记 `jni.rs 1008` 行，实测 1684；钩子/催办/诊断属性全在新增行里 — `jni.rs 1008` vs `1684` | P3 | 跨域重复（同上主域，分文件细化） |
| D3-03 | `INDEX_FORWARD.md:22` — 记 `coord.rs 71` / `gles.rs 98`，实测 `src/render/coord.rs 159` / `src/render/gles.rs 33` — `coord.rs 71` vs `159` | P3 | 跨域重复（同上主域） |
| D3-04 | `INDEX_FORWARD.md:17`/`:28` — 记 `rprobe.rs 356`、总计 8092 行，实测 359 / 9544 — `8,092 行` | P3 | 跨域重复（同上主域） |
| D3-05 | `log.rs:81` — 注释“native 读后删除”与 `:110` best-effort 语义并存 — `native 读后删除` | P3 | 跨域重复（ROUND_24 D3-06） |
| D3-06 | `dist/MANIFEST.md:3` — 头部生成日 2026-11-17，Rust 段 `:20-27` 为 2026-11-23 补录 — `生成: 2026-11-17` | P3 | 跨域重复（R67 D8-07 归 D3 主域） |
| D3-07 | `jni.rs:362` — 钩子总注释称“触发后写结果属性 + 清钩子”，但 dumpseq/mutualtest 走 `_done` 属性且从不删触发文件，与注释的单一机制不符；与 R67 D1-05 的“doc 错挂”是不同缺陷面 — `写结果属性 + 清钩子` | P3 | 真问题 |
| D3-08 | `GAME_DEV_GUIDELINE.md:1` — 全文无 setprop / `jq.<name>` / `_res` / `_done` 章节（grep 0 命中），跨进程消费纪律未进开发规范 — 全文无 `setprop` | P3 | 真问题 |
| D3-09 | `INDEX_FORWARD.md:28` — “8092 行 / 135 测试”整体漂移 — 全文 `8,092` / `135` | P3 | 跨域重复（ROUND_24 D3-01 主域） |
| D3-10 | `CODE_STYLE.md:87` — §11 要求“固定 sleep→轮询”，`rust_all.sh:297` 直读一次属性 — `## 11. 回归判据防 flaky` | P3 | 跨域重复（归 D2-03 主域） |

## D4 渲染 GL（2 真 / 1 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `render/gpu.rs:159` — `/data/local/tmp/jq_wgpu_surface` 文件存在即切 surface 直出屏，测试残留改变生产路径 — `Path::new("/data/local/tmp/jq_wgpu_surface").exists()` | P2 | 跨域重复（ROUND_01~23 D4-02 长期项） |
| D4-02 | 怀疑 `gpu.rs:399` `acquire_fail` 只写 `jq.gpu_surface` 不写 `jq.gpu_state` 会留旧 `render_ok` 假绿 — **撤回**：`render_scene` 返回 None 后 `wgpu_thread.rs:241` 必写 `jq.gpu_state=cpu_fallback` — `:399 acquire_fail` + `:241 cpu_fallback` | — | 撤回误报 |
| D4-03 | `wgpu_thread.rs:216` — 渲染线程每帧（≈400ms）调 `run_test_hooks`，内含 10 个 `hook_triggered`（各一次 getprop + 文件 read/remove）与 2 个 seq getprop，帧内探针 I/O 密集；与 ROUND_46 D4-01 的“120 局同步阻塞”是不同缺陷面 — `run_test_hooks(env.get_raw())` in loop | P3 | 真问题 |
| D4-04 | `wgpu_thread.rs:290-295` — 任一帧 panic 即写 `frame_panic` 后 `break`，渲染线程永久退出无自愈 — `setprop("jq.wgpu_state3","frame_panic"); break;` | P2 | 跨域重复（ROUND_02 D1-18 / ROUND_51 D10-01 / R96 D4-06） |
| D4-05 | `wgpu_thread.rs:55`/`:61`/`:72` — start 竞争失败态被另一路 `:125 attached` 覆盖，读取诊断时早期失败原因已丢失 — `setprop("jq.wgpu_state3","start_busy")` | P3 | 跨域重复（R67 D4-02 wgpu_state3 中间态族） |
| D4-06 | `render/geom.rs:92`/`:132` — `jq.pipeerr`/`jq.suberr` 错误串 `.take(40)` 截断 — `format!("{:?}",e).chars().take(40)` | P3 | 跨域重复（R42 D4-02/03 同位点主域） |
| D4-07 | `render/gpu.rs:257`/`:483` — pipeline/render 错误写 `jq.gpu_err` 时 `.chars().take(60)` 截断，真机只见 60 字前缀；R81 D4-01 记的是五分支零单测，非截断 — `format!("pipeline:{:?}",e).chars().take(60)` | P3 | 真问题 |
| D4-08 | `gpu.rs:489-490` — surface 模式每帧写 `jq.gpu_surface=presented` + `jq.gpu_state=render_ok`，经 `log.rs:70` 各落一次文件 — `setprop("jq.gpu_surface","presented")` 每帧 | P3 | 跨域重复（ROUND_24 D1-05 主域） |
| D4-09 | `wgpu_thread.rs:281` — 每帧写 `jq.wgpu_state3`（rendering/nwdraw_err），同属帧内属性 I/O — `setprop("jq.wgpu_state3", if rc>=0 ...)` | P3 | 跨域重复（ROUND_24 D1-05 主域） |
| D4-10 | `wgpu_thread.rs:300` — 帧末固定 `sleep 400ms`（≈2.5fps） — `sleep(Duration::from_millis(400))` | P3 | 跨域重复（ROUND_24 D4-07 主域） |

## D5 事件规则（0 真 / 1 撤回 / 9 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `jni.rs:409-424` — `jq.mutualtest` 直接改生产 state（mode/cells[25/30]/turn）且不还原 — `st.cells[25]=Cell{...}; try_move(st,25,30)` | P2 | 跨域重复（R42 D9-01 / R67 D5-03 / ROUND_51 D5-01） |
| D5-02 | `jni.rs:378` — `jq.dumpseq_done` 在转储内容生成前先写 — `setprop("jq.dumpseq_done",...)` 在 `with_lock` 前 | P3 | 跨域重复（ROUND_24 D10-02 主域） |
| D5-03 | `jni.rs:408` — `jq.mutualtest_done` 同型早写 — `setprop("jq.mutualtest_done",...)` 在 `:409` 前 | P3 | 跨域重复（ROUND_24 D10-02 同根） |
| D5-04 | `jni.rs:573` — 钩子触发后写 `jq.overtest=0`，但真消费靠文件 + `jq.overtest_res` — `setprop("jq.overtest","0")` | P3 | 跨域重复（R42 X5-03 / ROUND_08 D2-N2） |
| D5-05 | `jni.rs:555-558` — `MENU_HOOK_DONE` AtomicBool 与 `FIRED` HashSet 双重进程内去重 — `!MENU_HOOK_DONE.load(...) && hook_triggered("menutest")` | P3 | 跨域重复（R42 D1-04 / R67 D1-06） |
| D5-06 | 怀疑 `jni.rs:577` replayuitest 的 `save_live_state()` 覆盖实时局面 — **撤回**：所有 Replay 入口一律先存 live_state 再由 leave 阶段恢复，是既定设计；ROUND_40 D5-05 已核验 — `save_live_state(); ... set_screen(Replay)` | — | 撤回误报 |
| D5-07 | `jni.rs:512-528` — `loadsave` 钩子整盘覆盖 `g.state`，是触发文件残留的危害落点 — `g.state = ls;` | P3 | 跨域重复（ROUND_24 D10-01 主域） |
| D5-08 | `jni.rs:588-599` — gametest 在渲染线程同步跑 120 局阻塞帧循环 — `run_game_selftest(60)` ×2 | P2 | 跨域重复（R67 D5-04 / ROUND_46 D4-01） |
| D5-09 | `jni.rs:813`/`:868`/`:903` — `AI_RHYTHM` 日志每次落子无节流 — `log::info("AI_RHYTHM ...")` | P3 | 跨域重复（ROUND_38 D10-02 / R88 D10-02） |
| D5-10 | `jni.rs:284` — `jq.inv_fail` 只写不清、工具零消费 — `setprop("jq.inv_fail", ...)` | P3 | 跨域重复（R42 D5-01 / R67 D5-05） |

## D6 交付物包管理（1 真 / 4 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `dist/MANIFEST.md:20` — “64 位 so”基准仍指 C 参考树 `src_rs/dist/libjunqi_rs.so` — 该路径 | P3 | 跨域重复（ROUND_24 D6-01） |
| D6-02 | `hash_baseline_consistency_check.py:66-80` — 只实算 Rust APK + phase3，phase0/1/2 md5 从不核对 — 全文仅 `APK`/`p3_apk` | P3 | 跨域重复（ROUND_24 D6-04 / R67 D6-05） |
| D6-03 | `dist/MANIFEST.md:3` — 头部日期过期与 D3-06 同文件，归 D3 主域 — `生成: 2026-11-17` | P3 | 跨域重复（归 D3-06 主域） |
| D6-04 | 怀疑 `MANIFEST.md:10-13` 的 `com.cnvcs.*` 包名违反正向规范 — **撤回**：`:26-29` 显式登记为 dec_dual 旧口径的有意保留 — `包名口径注 (★ R21 P1-1 登记)` | — | 撤回误报 |
| D6-05 | `hash_baseline_consistency_check.py:31-34` — INDEX md5 正则对排版零容忍，文档格式一动即 rc=2“未匹配”，无自愈/自动同步；R67 D6-05 记的是 phase0/1/2 不核对，非本正则 — `re.search(r'\`phase_rs_rust\.apk\`（...')` | P3 | 真问题 |
| D6-06 | `rebuild_rs_apk.sh:75` — 全量 `cp -f .../spak_res/*` 入 assets，与 refs 清单口径分叉 — `cp -f .../spak_res/*` | P3 | 跨域重复（ROUND_24 D6-02 / R67 D6-03） |
| D6-07 | `build_phases.sh:89-108` — `inject_spak_res` 按 refs 清单注入，与 Rust APK 全量分叉 — `inject_spak_res` | P3 | 跨域重复（ROUND_24 D6-03 / R67 D6-04） |
| D6-08 | 怀疑 `MANIFEST.md:22` Rust APK md5 漂移 — **撤回**：实算 `phase_rs_rust.apk` = `81808a841b45fc56a9def23ac816856f`，与清单一致 — 实算=清单 | — | 撤回误报 |
| D6-09 | 怀疑 `MANIFEST.md:23` APK 内 so md5 漂移 — **撤回**：`unzip -p ... | md5sum` = `54c55747aa4d876fcde50886582ca2c7`，与清单一致 — 实算=清单 | — | 撤回误报 |
| D6-10 | 怀疑 `MANIFEST.md:35` “v1+v2+v3”与 AGENTS “v1+v2”矛盾 — **撤回**：ROUND_15 D6-N1 已将口径更正为 v1+v2+v3（实测三签） — `ROUND_15 D6-N1` 注 | — | 撤回误报 |

## D7 翻译忠实度（2 真 / 5 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `jni.rs:573` vs C `jni_bridge.c:1897`/`:2416` — C 以“回写 prop=0”消费钩子，Rust 文件钩子用 `_res`、seq 钩子用 `_done`，仅 overtest 残留一行 C 式清 prop — `setprop("jq.overtest","0")` | P3 | 跨域重复（R42 X5-03 主域） |
| D7-02 | 怀疑 `log.rs:89-120` 文件钩子偏离 C 纯 prop 钩子是缺陷 — **撤回**：`:90-97` 注释已记录 SELinux 无权删 shell_data_file 与 houdini getprop 失真的实证理由 — `★ ROUND_08 D2-N1 根治` | — | 撤回误报 |
| D7-03 | 怀疑 C `jni_bridge.c:277` 的 `jq.mode` 钩子在 Rust 无消费者是漏接 — **撤回**：正向走弹窗切 mode（`jni.rs:1151/1164`），该钩子属 C 参考树专属 — `测试钩子：jq.mode setprop 覆盖` | — | 撤回误报 |
| D7-04 | 怀疑 `evt.rs:290` 称 73 名表有“生产消费者”是自证 — **撤回**：`jni.rs:987`/`:989` 确有 `name_to_73_index`/`sfx_for_name` 名级消费 — `let idx73 = ...; let sfx = ...` | — | 撤回误报 |
| D7-05 | `INDEX_FORWARD.md:19` 探针模块行数漂移归 D3 主域 — `log.rs 141` | P3 | 跨域重复（归 D3-01 主域） |
| D7-06 | `SPEC_HUMAN_PLAY.md:1` / `GAME_DEV_GUIDELINE.md:1` — 两份 Rust 基准文档均未定义 `jq.<name>` 钩子 / `_res` / `_done` 跨进程消费契约，而该机制已是设备验收核心（rust_all.sh:326-340）；R42 X3-02/03 记的是 BUSINESS_COVERAGE_MATRIX / EXPERIENCE_LOG，非这两份基准文档 — 全文无 `_res`/`_done` | P3 | 真问题 |
| D7-07 | 怀疑 `jni.rs:595` gametest 串 `ok:...\|dark:...` 与 `rust_all.sh:250` 消费模式不一致 — **撤回**：`case "$GV" in ok:*\|dark:*)` 逐字节匹配 — 双边逐字核对 | — | 撤回误报 |
| D7-08 | 怀疑 `log.rs:133` logcat tag 偏离 C — **撤回**：`b"junqi_rs\0"` 与 C `LOGI` 标签一致 — `tag = junqi_rs` | — | 撤回误报 |
| D7-09 | `log.rs:1-2` — 模块头称“对齐 C LOGI 标签 junqi_rs”，但实现额外引入 `__system_property_set` + 文件探针（`:11-18`/`:62-79`）；文档只声明对齐部分、未声明分叉部分，按此头阅读会误判“日志侧全同 C” — 头部仅提 logcat 桥 | P3 | 真问题 |
| D7-10 | `jni.rs:284` — `jq.inv_fail` 为 Rust 新增看门狗属性，C 参考树无同名契约且工具零消费 — grep C 源码无 `inv_fail` | P3 | 跨域重复（R42 D5-01 同属性主域） |

## D8 git 卫生与规范（2 真 / 2 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `rev64/tools/install_hooks.sh:8-9` — 钩子拷到 `.git/hooks`（不入版本库），新 clone 不手动跑则哈希门禁缺席 — `cp .../pre-commit "$HOOKS/"` | P3 | 跨域重复（ROUND_24 D8-02 / FIX_QUEUE F-24） |
| D8-02 | `.git/hooks/pre-commit:6-9` — 只在提交涉及哈希文档时校验，不校验规模/测试数，D3-01 类漂移无法被拦 — `grep -qE 'MANIFEST.md\|INDEX_FORWARD.md'` | P3 | 跨域重复（ROUND_24 D8-01） |
| D8-03 | `ROUND_ANGLES.md:1` / `SUBAGENT_INSTRUCTIONS.md:1` — 审计纪律/视角文件未跟踪（`git status ??`），新 clone 拿不到硬约束 — `?? ...ROUND_ANGLES.md` | P3 | 跨域重复（R67 D8-02） |
| D8-04 | `BRIEF_92.md:1` — 任务书编号到 99，但 ROUND 台账并非逐轮连续落盘；gate_G6 仍按“最大轮号+1”生成任务书，链不完整 — `ls ROUND_*.md` 非 1..99 连续 | P2 | 跨域重复（R67 D8-01 主域） |
| D8-05 | `hash_baseline_consistency_check.py:1` — docstring 自称“ROUND_12 D8-N1 三处一致性”，但 `:66-80` 已扩到 phase3（ROUND_14 D6-N1）；脚本自述落后于实现，按头阅读会漏判 phase3 门禁 — 头 `ROUND_12` / 体 `phase3` | P3 | 真问题 |
| D8-06 | `rev64/forward/audit/GATE_REPORT.md:3`/`:11` — 头部保留“设备: 10.0.182.152:5555”，而 G5=`SKIP (--no-device)`；提交 `db145cfc` 称“G0-G7 全 PASS”。报告头设备标签残留 + 提交口径过述 — `G5 | SKIP | 设备段跳过(--no-device)` | P3 | 跨域重复（R67 D8-05 “全 PASS 口径需并列标注”同族） |
| D8-07 | 怀疑 `GATE_REPORT.md` 早于源码的陈旧报告 — **撤回**：mtime 2026-11-25 15:42 晚于源码/APK，符合反证锚点 — `GATE_REPORT.md mtime > src` | — | 撤回误报 |
| D8-08 | `FIX_QUEUE.md:99-102` — F-22/F-23/F-25 长期待修；本轮 D1-02/D5-10 再次命中同根 — 三行状态 `待修` | P3 | 跨域重复（ROUND_39 D8-08 / ROUND_51 D3-10 主域） |
| D8-09 | `.gitignore:8-9` — `*.so`/`*.apk` 被忽略，哈希门禁（D8-01/02）依赖本机未入库 APK 实算；仅凭 git clone 无法复核基准，与 D6-05 的正则脆弱叠加 — `*.so` / `*.apk` | P3 | 真问题 |
| D8-10 | 怀疑本轮审计前工作树有生产代码改动残留 — **撤回**：`git status --short` 仅未跟踪审计文档/ROUND 文件，无 `.rs`/脚本改动 — status 输出仅 `??` | — | 撤回误报 |

## D9 正向业务对齐（1 真 / 2 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D9-01 | 怀疑 `jni.rs:638` OnCreate 未消费 `jq.mode` 与 `mumu_walktest.sh:63` 冲突 — **撤回**：Rust 经弹窗切 mode，工具属 C 链不同包 — 见 D7-03 | — | 撤回误报 |
| D9-02 | `jni.rs:867` — `jq.move=Flip` 是诊断属性，却被 `rust_all.sh:282` 当业务判据；真机拒写属性时业务成功而判据 FAIL — `setprop("jq.move","Flip")` ↔ `wait_prop jq.move` | P3 | 跨域重复（FIX_QUEUE F-06 主域） |
| D9-03 | `jni.rs:1096`/`:1134` — `jq.touch_screen`/`jq.menu_hit` 在真机被 SELinux 拒写，DEV_REAL 分支绕开但属性只写不判 — `setprop("jq.touch_screen",...)` | P3 | 跨域重复（FIX_QUEUE F-06 主域） |
| D9-04 | `jni.rs:1096` — `jq.touch_screen` 全仓无消费脚本 — `grep jq.touch_screen tools` = 0 | P3 | 跨域重复（R42 D5-02 主域） |
| D9-05 | `jni.rs:1134` — `jq.menu_hit` 仅人工 getprop，与 E2E 的 `game_icon/ingame_act` 判据不交叉 — `setprop("jq.menu_hit", which)` | P3 | 跨域重复（R42 D5-03 主域） |
| D9-06 | `jni.rs:1270-1272` — `jq.stats` 拼 7 段统计串，工具侧无解析器 — `format!("{}:{}:{}:{}:{}:{}:{} t{}",...)` | P3 | 跨域重复（R42 D6-01 / R96 D1-01） |
| D9-07 | 怀疑 `jni.rs:1419` 两处 `jq.ingame_act=restart` 与 `rust_all.sh:294` 等待值不一致 — **撤回**：两边字符串逐字一致 — 双边逐字核对 | — | 撤回误报 |
| D9-08 | `jni.rs:1179-1183` — 新局弹窗写 `jq.ingame_act=newgame_mode0/1` 诊断，但真实 mode 取 `ui_opt_get_mode()`；ROUND_24 已固化“属性钩子不控弹窗”，诊断值可与生效 mode 分叉且无一致性校验；R42 X9-03 记的是散落 setprop，非语义分叉 — `setprop("jq.ingame_act","newgame_mode0")` | P3 | 真问题 |
| D9-09 | `ui.rs:182-186` — difficulty_select 无条件重置 cfg — `st.cfg = [1,1,1,1,1]` | P3 | 跨域重复（ROUND_24 D9-04） |
| D9-10 | `GATE_REPORT.md:3`/`:11` 设备标签残留归 D8-06 主域 — `G5 | SKIP` | P3 | 跨域重复（归 D8-06 主域） |

## D10 真机与设备侧（3 真 / 2 撤回 / 5 跨域重复，只读分析未连设备）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `rust_all.sh:358` — 真机路线清 `jq_hook_*` 但不清 `jq.*_res` — `rm -f /data/local/tmp/jq_hook_*; am force-stop` | P3 | 跨域重复（ROUND_24 D10-01） |
| D10-02 | `real_device.sh:72` 的 `jq.panic` 键错误归 D2-09 主域 — `jq.err jq.panic` | P3 | 跨域重复（归 D2-09 主域） |
| D10-03 | 怀疑 `e2e_touch_check.sh:6` 默认设备 10.0.182.152 已漂移 — **撤回**：AGENTS.md 已记 146→152 漂移，152 为当前权威口径 — `DEV=${1:-10.0.182.152:5555}` | — | 撤回误报 |
| D10-04 | `real_device.sh:107` — 启动后固定 `sleep 10` 判 pid/截屏，违反 CODE_STYLE §11；冷启动快则白等、慢则仍 FAIL（逐轮 grep 未记该位点，R67 D10-02 是 rust_all.sh:302 的 sleep 2） — `sleep 10` | P3 | 真问题 |
| D10-05 | `real_device.sh:130-133` — 人机对战→难度弹窗两段点击用固定 `sleep 1`/`sleep 2`，无 wait_prop/截图轮询 — `sleep 1` / `sleep 2` | P3 | 真问题 |
| D10-06 | `rust_all.sh:296-298` tap 后直读 `jq.touch` 竞态归 D2-03 主域 — `TC=$(getprop jq.touch)` | P2 | 跨域重复（归 D2-03 主域） |
| D10-07 | 怀疑 `e2e_touch_check.sh:25` 清 seq prop 却不清 `_done` 会致重放 — **撤回**：该行置 `jq.mutualtest`/`jq.dumpseq` 为 0，native 门控 `seq>0`（jni.rs:376/406），`_done` 不参与 — `setprop jq.dumpseq 0` | — | 撤回误报 |
| D10-08 | `jni.rs:378` dumpseq_done 先写后转储的条件性缺陷 — `setprop("jq.dumpseq_done",...)` | P3 | 跨域重复（ROUND_24 D10-02 主域） |
| D10-09 | `rust_all.sh:188`/`:302`/`:319` 重启只清 `jq.gpu_state`，不清 `jq.wgpu_state3`/`jq.gpu_err`，旧 `rendering` 可让 `:224` 出屏判据假绿 — 清除列表无 `wgpu_state3` | P2 | 跨域重复（R42 D2-04 / R96 D10-01 主域） |
| D10-10 | `rust_all.sh:258`/`:308` — `jq.render_size` 从不置 NONE；若新进程在 `wgpu_thread.rs:227` 写值前失败，`RSIZE` 仍读到上轮值且等于 `wm size` → 尺寸真值判据假绿（逐轮 grep `render_size.*NONE` 零命中） — `RSIZE=$(getprop jq.render_size)` 无前置清理 | P2 | 真问题 |

---

## 核验结论（本轮主视角逐条回答）

1. **同视角第三轮为何只剩 16 条真问题？** —— ROUND_42 与 ROUND_67 已分别以同一主视角审过 100 候选，ROUND_02/26/46/51/96 又从渲染线程/钩子污染/属性残留角度覆盖大量位点。本轮逐条 `grep` 去重后，43 个 `setprop("jq.*")` 写入点、10 个 `hook_triggered`、`_res`/`_done` 双机制、探针模块 feature gate 等**均已入账**；仅 16 条为未被任何往轮记录的缺陷面，66 条如实标跨域重复、18 条撤回。
2. **`_res` / `_done` 跨进程消费标记是否可靠？** —— 进程内可靠（FIRED 单次 insert + res 标记），跨进程依赖“app 能读 adb 复位的 NONE”——该条件性矛盾已由 R42 D1-01 / R67 D3-01 记录，本轮 D1-02（poisoned 回滚跳过）亦归 ROUND_17 D1-N4，不重复计真。
3. **测试钩子是否污染生产态？** —— 是，mutualtest/loadsave/overtest 直改生产 state 已由 R42 D9-01 / R67 D5-03 / ROUND_51 D5-01 记尽；本轮不再重复计真，仅保留 D10-07 对 `seq=0` 门控的证伪（撤回）。
4. **跨进程属性残留是否造成假绿？** —— `wgpu_state3`/`gpu_err` 的残留假绿已由 R42 D2-04 / R96 D10-01 记录（本轮 D10-09 归其主域）；**新增** `jq.render_size` 同类残留（D10-10 P2）——清理集与消费集的差集可直接静态验证。
5. **本轮 16 条新增真问题分布**：D1 `error()` 死通道；D2 gametest 触发不清 seq prop + 采集循环不校验 dark 段；D3 钩子机制注释/规范缺项；D4 帧内钩子 I/O + gpu_err 截断；D6 哈希正则脆弱；D7 基准文档无钩子契约 + logcat 桥自述不全；D8 哈希脚本文档串过期 + .gitignore 使基准不可脱 git 复核；D9 诊断 mode 与生效 mode 可分叉；D10 两处 real_device 固定 sleep + render_size 残留假绿。
6. **撤回 18 条为何撤回？** —— 8 条经实算/逐字/反证确认（APK `81808a84…`、so `54c55747…`、签名 v1+v2+v3、mtime、status、gametest 串、logcat tag、seq=0 门控）；6 条为有实证理由的有条件忠实分叉（文件钩子、jq.mode、73 名表、C 钩子范式、包名旧口径、Replay save_live_state）；4 条为读码后证伪（128B 缓冲、acquire_fail 有 cpu_fallback、设备 IP、overtest prop 去活无效归跨域）。如实撤回。

## Top P0

本轮无 P0（静态审计，未连设备、未 build/test，无精确实测的崩溃/数据丢失级证据）。

## 唯一 P2（按影响面）

- **D10-10 `rust_all.sh:258`/`:308`**：重启清理集补 `jq.render_size`（建议与已由 R42/R96 记录的 `wgpu_state3`/`gpu_err` 一并全量置 NONE），消除尺寸真值判据的跨进程假绿。

次优先 P3：D6-05 + D8-09（哈希门禁正则脆弱 + 基准产物不入库，合并修）；D4-03（帧内钩子 I/O 降频）；D3-07/08 + D7-06（钩子机制进规范）；D2-07/08（gametest 触发清理与 dark 段校验）。

## 方法论沉淀

- **同视角第三轮的纪律**：先读同视角 ROUND_42/67 全文，再对 43 个 `setprop` 点、10 个钩子、两消费标记逐条 grep 全轮池；凡是“同文件同问题”一律归主域，宁可真问题少也不重复计。
- **只读纪律**：全程 `sed`/`grep`/`wc`/`md5sum`/`unzip -p`/`git status|log`，未写生产代码、未 build/test、未连 adb；唯一写入为 `ROUND_92.md`。
- **诚实分布**：16 真 / 18 撤回 / 66 跨域重复，合计 100；P0=P1=0；D5 真问题 0 如实记少。

候选总数=100，真问题=16/撤回=18/跨域重复=66/未开域=0。
