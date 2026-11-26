# 对抗审计台账 ROUND 42

> 生成：2026-11-25 ｜ 任务书：`BRIEF_42.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：仅新增 `SUBAGENT_INSTRUCTIONS.md`/`ROUND_ANGLES.md`（本审计自身文件，无生产代码改动）｜ 方法：静态逐行审计（未连设备、未 cargo build/test）
> 本轮主视角：日志与探针（log.rs / setprop / 钩子消费标记 / 跨进程残留）

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | log.rs 探针实现/去重/死代码 | 6 | 9 | 6 |
| D2 工具链门禁 | rust_all/e2e/real_device/审计流水线判据 | 4 | 5 | 9 |
| D3 文档一致性 | 注释↔实现/文档钩子机制描述 | 2 | 2 | 3 |
| D4 渲染 GL | wgpu_state3/geom 诊断属性 | 3 | 2 | 2 |
| D5 事件规则 | 诊断属性/钩子副作用 | 3 | 3 | 3 |
| D6 交付物包管理 | 硬编码路径/结果文件 | 1 | 1 | 3 |
| D7 翻译忠实度 | 写而不判/诊断散落 | 1 | 2 | 2 |
| D8 git 卫生与规范 | 钩子/探针二进制/正则 | 0 | 2 | 3 |
| D9 正向业务对齐 | 测试钩子污染生产态/写而不判 | 5 | 3 | 3 |
| D10 真机与设备侧 | 属性清单/残留/幻影属性 | 2 | 5 | 5 |
| **合计** | | **27** | **34** | **39** |

分级：**P0 = 0** / **P1 = 0** / **P2 = 5** / **P3 = 22**。
未开域：**0**（10 域全部开；D8 本视角仅找到低等级/跨域/撤回项，真问题 0，如实记少不凑数）。

---

## D1 代码质量（6 真 / 9 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `log.rs:82` vs `:103` — 跨进程消费标记自相矛盾：注释自承“houdini 下 `__system_property_get` 读不到 adb 设的属性”，但 `hook_triggered` 恰靠 `getprop("jq.<name>_res")` 判断消费；harness 用 adb 写 `NONE` 复位时，app 若读不到会拿上一轮残留非 NONE → 钩子永不再触发 — `houdini 下 __system_property_get 读不到 adb 设的属性` / `let res = getprop(&res_name)` | P2 | 真问题（条件性，静态交叉证据） |
| D1-02 | `log.rs:76-79` — `write_result` 全仓零调用点（唯定义+re-export），FIX_QUEUE F-23 建议的“独立结果文件通道”定义了却从未接线；探针机制半截 — `grep write_result` 仅命中 :159 re-export | P3 | 真问题 |
| D1-03 | `log.rs:89-120` — `hook_triggered` 自身不写消费标记，全靠调用方随后 `setprop jq.<name>_res`；钩子触发后若调用方在写 res 前 panic/崩溃，下一进程读 res 仍 NONE → 重放（状态所有权缺口） — 函数体只 `getprop`/`read`，无 `setprop` 写 res | P3 | 真问题 |
| D1-04 | `jni.rs:556-558` — `MENU_HOOK_DONE` AtomicBool 与 `hook_triggered` 的 FIRED 去重重复，双份进程内去重语义易漂移 — `if !MENU_HOOK_DONE.load(...) && crate::log::hook_triggered("menutest")` | P3 | 真问题 |
| D1-05 | `jni.rs:940` — `jq.drain` 诊断属性零工具消费点（`grep jq.drain rev64/tools` = 0），pending 兑现事件对门禁不可见 — `setprop("jq.drain", &format!("cell{}", cell))` | P3 | 真问题（写而不判族） |
| D1-06 | `jni.rs:1004` — `jq.on_event` 事件分发诊断零工具消费点；F-05 已接 OnEvent→sfx 真通路，但“派发了什么事件”对 G5 不可观测 — `setprop("jq.on_event", &format!("{}->{} idx73={:?}"...))` | P3 | 真问题（写而不判族） |
| R1-01 | `R1-01`：`log.rs:89-103` FIRED 双调用点 TOCTOU 仍可双触发 — 撤回：当前 `:99-100` 单次 `set.insert()` 已原子化，ROUND_17 W-04 已确认双触发消除 | — | 撤回误报 |
| R1-02 | `R1-02`：`log.rs:125` getprop 128B 缓冲会截断/越界 panic — 撤回：PROP_VALUE_MAX=92<128，`:127 len<=0` 守卫 + `from_utf8_lossy`，无越界 | — | 撤回误报 |
| R1-03 | `R1-03`：`log.rs:112` remove_file 失败会致钩子重复触发 — 撤回：res 标记是权威消费，best-effort 删除失败无害（`:110` 注释自明） | — | 撤回误报 |
| R1-04 | `R1-04`：`jni.rs:434-441` cfgtest 修改生产 cfg 污染对局 — 撤回：`:434 let mut probe = st.clone()`，写的是 clone，`:438` 显式还原 | — | 撤回误报 |
| R1-05 | `R1-05`：`jni.rs:454-468` endtest 改生产 stage/winner — 撤回：同样 clone probe（`:454`），不碰生产 state | — | 撤回误报 |
| R1-06 | `R1-06`：删掉 `write_result` 会让 `_res` 钩子失效 — 撤回：消费走 `getprop jq.<name>_res`（log.rs:102-104），与 write_result 无关；write_result 死代码但无害 | — | 撤回误报 |
| R1-07 | `R1-07`：`log.rs:70` 文件探针覆盖会让已写的 setprop 属性失效 — 撤回：属性服务与探针文件是两条独立通道，互不覆盖 | — | 撤回误报 |
| R1-08 | `R1-08`：`jni.rs:426` `jq.mutualtest_res` 与消费标记 `jq.mutualtest_done` 冲突 — 撤回：两个不同 prop 名，各司其职，无冲突 | — | 撤回误报 |
| R1-09 | `R1-09`：`jni.rs:371` `jq.dumpseq` 非数字会 panic — 撤回：`.parse::<u64>().unwrap_or(0)` 兜底 | — | 撤回误报 |
| X1-01 | `X1-01`：`log.rs:157-158` 重复 `#[cfg(target_os="android")]` → 归 ROUND_24 D1-03 主域 | — | 跨域重复 |
| X1-02 | `X1-02`：`log.rs:65-66` CString fallback 写 `"invalid"` → 归 ROUND_24 D1-04 主域 | — | 跨域重复 |
| X1-03 | `X1-03`：`log.rs:70` setprop 每调用 `File::create` 磁盘 I/O → 归 ROUND_24 D1-05 主域 | — | 跨域重复 |
| X1-04 | `X1-04`：`log.rs:85-109` hook_triggered 桌面恒 false/无并发单测 → 归 ROUND_17 D1-N5 主域 | — | 跨域重复 |
| X1-05 | `X1-05`：`log.rs:106` FIRED 回滚 poisoned 锁跳过 → 归 ROUND_17 D1-N4 主域 | — | 跨域重复 |
| X1-06 | `X1-06`：`log.rs:136` log_buf 的 CString fallback → 归 ROUND_24 D1-04 同根主域 | — | 跨域重复 |

## D2 工具链门禁（4 真 / 5 撤回 / 9 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D2-01 | `real_device.sh:109` — `realjudge` 进程未存活分支用 `return 1 2>/dev/null`，但该 case 在脚本顶层、`return` 只能用于函数/被 source 的脚本 → bash 报错被吞，不中止、不改退出码，打印 FAIL 后继续跑完并可能 exit 0 — `[ -n "$PID" ] && ... || { log "FAIL 进程未存活"; return 1 2>/dev/null; }` | P2 | 真问题 |
| D2-02 | `real_device.sh:125-126` — `realjudge` python heredoc `sys.exit(0 if r>0.85 and n>=8 else 1)` 的 RC 只用于 log "PASS/FAIL 出屏异常"，不累加失败标志、不改脚本退出码 → 出屏失败仍 exit 0 — `[ $RC -eq 0 ] && log "PASS 出屏真实几何" || log "FAIL 出屏异常"` | P2 | 真问题 |
| D2-03 | `adversarial_audit_pipeline.sh:72-80` — `--verify` 只查 "域/撤回/P0" 三个锚点，不校验候选数=100、四类计数一致 → 只有 1 条候选且锚点齐全的台账也判格式 OK，审计流水线自身假绿 — `for anchor in "域" "撤回" "P0"; do grep -q "$anchor" ...` | P2 | 真问题 |
| D2-04 | `rust_all.sh:224` / `:322` — `wait_prop jq.wgpu_state3 rendering` 判出屏前不清 `jq.wgpu_state3`（`:188/:302/:319` 只清 `jq.gpu_state`）；force-stop 重进后若 native setprop 失败（真机 SELinux 或模拟器抖动），旧值 rendering 残留即假 PASS — `wait_prop jq.wgpu_state3 rendering && log "PASS 出屏成功"` | P3 | 真问题（条件性） |
| R2-01 | `R2-01`：`rust_all.sh:344` logcat 不查 rc 假绿 — 撤回：`:345-346` 已查 `LC_RC!=0 || -z "$LC"` 即 FAIL（RTEST-008 已修） | — | 撤回误报 |
| R2-02 | `R2-02`：`rust_all.sh:173-177` wait_prop 固定 sleep 违反 CODE_STYLE §11 — 撤回：实为 `while n<15` 轮询 + `adb_ensure`，§11 允许轮询；总超时缺口另记（X2-08） | — | 撤回误报 |
| R2-03 | `R2-03`：`rust_all.sh:188` 清 hook 文件后 6 个钩子因残留 `_res` 不触发 — 撤回：`:331` 对每个钩子先 `setprop jq.${h}_res NONE` 再写触发文件 | — | 撤回误报 |
| R2-04 | `R2-04`：`rust_all.sh:188` gpu_state NONE 重置必然因 SELinux 失效 — 撤回：`:191-192` 自承锁死的是 `jq.wgpu_thread`，非 `jq.gpu_state`；条件性非必然 | — | 撤回误报 |
| R2-05 | `R2-05`：`rust_all.sh:226-232` check_scene_colors 读陈旧 PNG 假绿 — 撤回：重试循环每轮 `adb exec-out screencap` 重新截图（`:228`） | — | 撤回误报 |
| X2-01 | `X2-01`：`rust_all.sh:338-339` loadsave/undotest/replaytest 接受任意非 NONE（含 fail）→ 归 ROUND_24 D2-01 主域 | — | 跨域重复 |
| X2-02 | `X2-02`：`rust_all.sh:188,302,319` gpu_state 重置 vs SELinux 自承 → 归 ROUND_08 D10-08 主域 | — | 跨域重复 |
| X2-03 | `X2-03`：`rust_all.sh:358` 真机路线清 hook 文件不清 `_res` → 归 ROUND_24 D10-01 主域 | — | 跨域重复 |
| X2-04 | `X2-04`：`e2e_touch_check.sh:27,55` 固定 `sleep 4` → 归 ROUND_24 D2-08 主域 | — | 跨域重复 |
| X2-05 | `X2-05`：`e2e_touch_check.sh:12` prop() 无 adb_ensure → 归 ROUND_24 D10-03 主域 | — | 跨域重复 |
| X2-06 | `X2-06`：`e2e_touch_check.sh:32` `tap 98 1470` 900×1600 特化 → 归 ROUND_24 D10-04 主域 | — | 跨域重复 |
| X2-07 | `X2-07`：`e2e_touch_check.sh:25` 清 seq/hook 但不清 `_res` 标记 → 归 ROUND_24 D10-01 同族主域 | — | 跨域重复 |
| X2-08 | `X2-08`：`rust_all.sh:245-248` gametest 轮询 10×1s 无 adb 总超时 → 归 ROUND_24 D10-05 主域 | — | 跨域重复 |
| X2-09 | `X2-09`：`e2e_touch_check.sh:44` `sleep 1.5` 固定等待 → 归 ROUND_24 D2-08 同族主域 | — | 跨域重复 |

## D3 文档一致性（2 真 / 2 撤回 / 3 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D3-01 | `log.rs:68` vs `:70` — 注释称“写 `/data/local/tmp/jq_native_probe`”，代码实写 `/data/user/0/com.qwsaeda.junqirs/files/jq_native_probe`；且 `write!(f,"{}={}",name,value)` 每次 `File::create` 覆盖 → 探针文件只存最后一次单键，无法作多键诊断日志 — `写 /data/local/tmp/jq_native_probe` / `File::create("/data/user/0/.../jq_native_probe")` | P3 | 真问题 |
| D3-02 | `wgpu_thread.rs:80` — 注释称“删除全局 panic hook——它静默所有线程日志”，但全 crate `grep set_hook|take_hook` 零命中；描述的实现不存在，误导后续审计对日志丢失的归因 — `删除全局 panic hook——它静默所有线程日志` | P3 | 真问题 |
| R3-01 | `R3-01`：`jni.rs:376-378` 写 `jq.dumpseq_done` 会让本进程转储被跳过 — 撤回：`:377` 同时 `DUMP_SEQ.store(seq)`，判据 `seq!=done && seq!=DUMP_SEQ`，本进程仍照常转储；跨进程风险归 D10-02 | — | 撤回误报 |
| R3-02 | `R3-02`：怀疑 `log.rs:81` 注释已随 2026-11-25 修复同步 — 撤回：`:81` 仍写“native 读后删除”，新机制在 `:90-97` 另起注释块，旧行未改（已归 X3-01 跨域） | — | 撤回误报 |
| X3-01 | `X3-01`：`log.rs:81` 陈旧“native 读后删除”注释 → 归 ROUND_24 D3-06 主域 | — | 跨域重复 |
| X3-02 | `X3-02`：`BUSINESS_COVERAGE_MATRIX.md:104` 钩子机制仅述“文件触发+setprop 写结果”，未提新增 `_res` 跨进程消费标记 → 归 D3 文档漂移主域 | — | 跨域重复 |
| X3-03 | `X3-03`：`EXPERIENCE_LOG.md:218` setprop 测试钩子范式停留在旧 C 侧，Rust 侧消费标记机制未同步 → 归 D3 文档漂移主域 | — | 跨域重复 |

## D4 渲染 GL（3 真 / 2 撤回 / 2 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D4-01 | `wgpu_thread.rs:85,109,119,123,137,294-295` — `jq.wgpu_state3` 写入 panicked/spawn_failed/vm_fail/attach_fail/view_globalref_fail/frame_panic 等失败态，但 G5 只消费 `rendering`（rust_all.sh:224/322）；失败态写而不判，线程异常对门禁不可见 — `setprop("jq.wgpu_state3", "panicked"/"spawn_failed"/...)` | P3 | 真问题（写而不判族） |
| D4-02 | `geom.rs:92` — `jq.pipeerr` 诊断零工具消费点；渲染管线错误对门禁不可见 — `setprop("jq.pipeerr", &format!("{:?}", e)...)` | P3 | 真问题 |
| D4-03 | `geom.rs:132` — `jq.suberr` 诊断零工具消费点 — `setprop("jq.suberr", &format!("{:?}", e)...)` | P3 | 真问题 |
| R4-01 | `R4-01`：怀疑 `jq.wgpu_state3=rendering` 单靠属性即判出屏 — 撤回：`check_gpu` 还做重截图色数≥6 判据（rust_all.sh:226-232），非纯属性假绿 | — | 撤回误报 |
| R4-02 | `R4-02`：`rust_all.sh:231` `awk -v v="$c"` 空值会假绿 — 撤回：`v+0>=6` 空值→0，判 FAIL 不会假绿 | — | 撤回误报 |
| X4-01 | `X4-01`：`jni.rs:1514` 写 `jq.graph_size`，但 `rust_all.sh:254-256` 自承 smali 回调断裂、该属性恒 NONE → 归 D10 幻影属性主域 | — | 跨域重复 |
| X4-02 | `X4-02`：`wgpu_thread.rs:209` cached_size 首帧后不刷新 → 归 ROUND_24 D4-01 主域 | — | 跨域重复 |

## D5 事件规则（3 真 / 3 撤回 / 3 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D5-01 | `jni.rs:284` — `jq.inv_fail` 不变量看门狗诊断零工具消费点；写真 FAIL 时 G5 仍可报 PASS — `setprop("jq.inv_fail", ...)` | P3 | 真问题（写而不判族） |
| D5-02 | `jni.rs:1096` — `jq.touch_screen` 屏态诊断零工具消费点 — `setprop("jq.touch_screen", &format!("{:?}", screen))` | P3 | 真问题 |
| D5-03 | `jni.rs:1134` — `jq.menu_hit` 菜单按钮命中诊断零工具消费点（仅人工 getprop），与 E2E 的 `game_icon/ingame_act` 判据不交叉 — `setprop("jq.menu_hit", which)` | P3 | 真问题 |
| R5-01 | `R5-01`：怀疑 cfgtest 恒真会产生 `jq.cfgtest_res=fail` 假 FAIL — 撤回：断言恒真→恒写 "ok"（jni.rs:441），不会产 fail；鉴别力缺陷归 X5-02 | — | 撤回误报 |
| R5-02 | `R5-02`：gametest 钩子每帧重跑 120 局卡死渲染线程 — 撤回：FIRED 单次去重（log.rs:99-100），每进程仅一次 | — | 撤回误报 |
| R5-03 | `R5-03`：`jni.rs:402` `jq.mutualtest` 非数字会 panic — 撤回：`.parse::<u64>().unwrap_or(0)` 兜底 | — | 撤回误报 |
| X5-01 | `X5-01`：`jni.rs:599` `jq.gametest_res` 60 局全和棋、胜/困毙分支零覆盖 → 归 ROUND_24 D5-03 主域 | — | 跨域重复 |
| X5-02 | `X5-02`：`jni.rs:432-441` cfgtest 断言恒真（`probe.cfg[4]=0; writable=probe.cfg[4]==0`）→ 归 ROUND_08 D5-09 主域 | — | 跨域重复 |
| X5-03 | `X5-03`：`jni.rs:573` `setprop("jq.overtest","0")` 去活的是属性、触发靠文件 → 归 ROUND_08 D2-N2 主域 | — | 跨域重复 |

## D6 交付物包管理（1 真 / 1 撤回 / 3 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D6-01 | `jni.rs:1270` — `jq.stats` 对局统计诊断零工具消费点；Stats 数字仅 setprop 不进任何判据（与 F-03 假按钮族同型） — `setprop("jq.stats", &format!("{}:{}:{}:{}:{}:{}:{} t{}"...))` | P3 | 真问题（写而不判族） |
| R6-01 | `R6-01`：怀疑硬编码 `/data/user/0/...` 路径只在 log.rs — 撤回：实为 jni.rs:513/533、log.rs:70/77、sfx.rs:68 多处（D6-03 已在往轮登记，见 X6-01/02/03） | — | 撤回误报 |
| X6-01 | `X6-01`：`jni.rs:513,533` 硬编码包路径 → 归往轮 D6-03 主域 | — | 跨域重复 |
| X6-02 | `X6-02`：`log.rs:70,77` 硬编码包路径 → 归往轮 D6-03 主域 | — | 跨域重复 |
| X6-03 | `X6-03`：`sfx.rs:68` 硬编码包路径 → 归往轮 D6-03 主域 | — | 跨域重复 |

## D7 翻译忠实度（1 真 / 2 撤回 / 2 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D7-01 | `jni.rs:1299-1333` — `jq.popup_act` 在 8 个分支散落 setprop（cancel/confirm/cfgN_toggle/sound/volume…），零工具消费、无单一真值源；诊断口径漂移时无门禁兜底 — `setprop("jq.popup_act", ...) ×8` | P3 | 真问题 |
| R7-01 | `R7-01`：怀疑 `jq.jni_panic` 由 jni_guard 宏自动上报到 G5 — 撤回：全仓 tools 零消费 + 真机 setprop 拒写（F-23，见 X7-01），不会自动进判据 | — | 撤回误报 |
| R7-02 | `R7-02`：怀疑 FIRED 去重集合跨进程持久 — 撤回：`OnceLock` 进程内 static，重启即空；跨进程去重靠 `_res` 标记（log.rs:102-107） | — | 撤回误报 |
| X7-01 | `X7-01`：`jni.rs:34-47` `jq.jni_panic` 写而不判 + 真机拒写 → 归 FIX_QUEUE F-23 主域 | — | 跨域重复 |
| X7-02 | `X7-02`：`jni.rs:780` `jq.autosave` 写而不判 → 归 FIX_QUEUE F-25 主域 | — | 跨域重复 |

## D8 git 卫生与规范（0 真 / 2 撤回 / 3 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| R8-01 | `R8-01`：怀疑本轮审计改动了生产代码/工作树脏 — 撤回：`git status --short` 仅显示 `ROUND_ANGLES.md`/`SUBAGENT_INSTRUCTIONS.md` 两个未跟踪审计文档，生产代码零改动 | — | 撤回误报 |
| R8-02 | `R8-02`：怀疑 ROUND_24 “工作树 clean” 与当前态矛盾 — 撤回：ROUND_24 记录的是当时提交态，当前新增的两文件属本次审计编排产物，非生产代码回归 | — | 撤回误报 |
| X8-01 | `X8-01`：`install_hooks.sh:1-11` clone 后无自动安装 → 归 FIX_QUEUE F-24 主域 | — | 跨域重复 |
| X8-02 | `X8-02`：`.git/hooks/pre-commit` 装在本地、不入版本库 → 归 ROUND_24 D8-02 主域 | — | 跨域重复 |
| X8-03 | `X8-03`：`adversarial_audit_pipeline.sh:93` 候选行正则只数特定格式 → 归 ROUND_02 D2-08 主域 | — | 跨域重复 |

## D9 正向业务对齐（5 真 / 3 撤回 / 3 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D9-01 | `jni.rs:409-424` — `mutualtest` 钩子直接改**生产 state**（`st.mode=0`、`st.cells[25/30]` 覆写、`st.turn=BLUE`）且从不还原，与 cfgtest/endtest 的 clone probe 范式相悖；harness 在对局中触发即毁掉实时局面 — `st.mode = crate::state::MODE_LAY; st.cells[25] = Cell{...}` | P2 | 真问题 |
| D9-02 | `jni.rs:1169` — `jq.diff_cancel` 诊断零工具消费点 — `setprop("jq.diff_cancel", "1")` | P3 | 真问题 |
| D9-03 | `jni.rs:1212,1216` — `jq.exit_act`（quit/stay）诊断零工具消费点，退出确认分支对 G5 不可观测 — `setprop("jq.exit_act", "quit"/"stay")` | P3 | 真问题 |
| D9-04 | `jni.rs:1355,1373,1380,1434` — `jq.replay_act`（menu/label/back/enter）诊断零工具消费点 — `setprop("jq.replay_act", ...)` ×4 | P3 | 真问题 |
| D9-05 | `jni.rs:1403,1406,1409` — `jq.stats_act`（replay/delete/back）诊断零工具消费点 — `setprop("jq.stats_act", ...)` ×3 | P3 | 真问题 |
| R9-01 | `R9-01`：`jq.loadsave` 钩子会读回旧 autosave 污染 E2E“重进=新开局” — 撤回：2026-11-25 修已让 e2e:25 先 `rm -f jq_hook_*` 再重启，钩子不重放 | — | 撤回误报 |
| R9-02 | `R9-02`：`e2e_touch_check.sh:25` 的 `rm -f /data/local/tmp/jq_hook_*` 因 SELinux 失败 — 撤回：受限的是 app SELinux 域；adb shell（root）可删 shell_data_file | — | 撤回误报 |
| R9-03 | `R9-03`：`realjudge` 真机因 setprop 拒写必 FAIL — 撤回：`real_device.sh:100-143` 全程无属性依赖（截图+pid+tombstone） | — | 撤回误报 |
| X9-01 | `X9-01`：`jni.rs:1201` `_=>unknown_btn` 通配兜底仅 setprop → 归 ROUND_08 D9 通配兜底族主域 | — | 跨域重复 |
| X9-02 | `X9-02`：`jni.rs:1284` `Some(i)=>setprop("btn{i}")` → 归 ROUND_08 D9-09 主域 | — | 跨域重复 |
| X9-03 | `X9-03`：`jni.rs:1179-1255` `jq.ingame_act` 十余处散落 setprop → 归 D7-01 诊断散落主域 | — | 跨域重复 |

## D10 真机与设备侧（2 真 / 5 撤回 / 5 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D10-01 | `real_device.sh:72` — `probes` 属性清单不含任何 `jq.<name>_res`/`jq.dumpseq_done`/`jq.mutualtest_done` 消费标记；而 2026-11-25 钩子机制正靠这些标记去重，排查“钩子没触发”时 `probes` 看不到关键真值 — `for k in jq.gpu_state ... jq.gametest_res jq.err jq.panic` | P3 | 真问题 |
| D10-02 | `real_device.sh:72` — `probes` 仍列 `jq.graph_size`，但 `rust_all.sh:254-256` 自承该属性因 smali 回调断裂恒 NONE；诊断清单含已知死项（与 jq.panic 幻影同型） — `jq.graph_size` 在清单内 | P3 | 真问题 |
| R10-01 | `R10-01`：`jq.dumpseq_done` 残留时间戳会抑制后续转储 — 撤回：harness 每次用新 seq（≠done）触发，E2E 将 seq 清 0 也安全（ROUND_24 D10-R2） | — | 撤回误报 |
| R10-02 | `R10-02`：真机 getprop 全程不可用致所有属性判据失效 — 撤回：真机走 `rust_all.sh:355-407` 无属性路线，模拟器分支保留属性判据 | — | 撤回误报 |
| R10-03 | `R10-03`：`jq.panic` 属性真机写不进 — 撤回：该属性全仓零写入点（幻影，ROUND_16 D10-N1），非“写失败” | — | 撤回误报 |
| R10-04 | `R10-04`：`rust_all.sh:289` overtest_res NONE 后残留 hook 文件会重触发 — 撤回：res 复位 + FIRED 进程内单次去重双保险 | — | 撤回误报 |
| R10-05 | `R10-05`：`hook_triggered` 跨进程靠文件删除消费，SELinux 下必失败 — 撤回：2026-11-25 已改靠 `_res` 标记跨进程消费，文件删除仅 best-effort（log.rs:90-97） | — | 撤回误报 |
| X10-01 | `X10-01`：`jni.rs:376-378` `jq.dumpseq_done` 在转储内容生成前先写 → 归 ROUND_24 D10-02 主域 | — | 跨域重复 |
| X10-02 | `X10-02`：`jni.rs:408` `jq.mutualtest_done` 同型（写 done 早于构造 res）→ 归 ROUND_24 D10-02 同根主域 | — | 跨域重复 |
| X10-03 | `X10-03`：`real_device.sh:72` 幻影 `jq.panic` → 归 ROUND_16 D10-N1 主域 | — | 跨域重复 |
| X10-04 | `X10-04`：`rust_all.sh:173-177` wait_prop 无 adb 总超时 → 归 ROUND_24 D10-05 主域 | — | 跨域重复 |
| X10-05 | `X10-05`：`real_device.sh:72` `jq.graph_size` 幻影（与 D10-02 同项）→ 归 X4-01 主域归并 | — | 跨域重复 |

---

## 核验结论（对任务书重点问题的逐条回答）

1. **`log.rs` setprop/探针实现是否有新缺口？** —— 有 3 条真问题：① `getprop` 消费标记与“houdini 读不到 adb 属性”自述矛盾（D1-01，条件性）；② `write_result` 定义但零调用、F-23 建议的独立文件通道未接线（D1-02）；③ `hook_triggered` 不自我写消费标记，调用方崩溃即重放（D1-03）。既往 FIRED TOCTOU/CString fallback/每帧 I/O 均已记，分别撤回或跨域。
2. **钩子消费标记（`jq.<name>_res`/`_done`）是否可靠？** —— 进程内可靠（`OnceLock<Mutex<HashSet>>` 单次 insert 原子 + res 标记双重），但跨进程依赖“app 能读 adb 复位写的 NONE”，与 log.rs:82 自述冲突（D1-01）；`mutualtest`/`dumpseq` 的 `_done` 早写问题为 ROUND_24 D10-02 同根（跨域）。
3. **跨进程残留是否会污染钩子触发？** —— harness 各路线已清触发文件并对 6 个钩子写 res NONE（rust_all.sh:331），但真机路线清文件不清 res（ROUND_24 D10-01，跨域）；`probes` 清单看不到任何消费标记，排障盲（D10-01）。
4. **写而不判族是否扩散？** —— 已确认扩散到 12+ 个新诊断属性（`jq.drain/on_event/inv_fail/touch_screen/menu_hit/stats/popup_act/diff_cancel/exit_act/replay_act/stats_act/pipeerr/suberr` + wgpu_state3 失败态），均为真问题 P3；`jq.jni_panic`/`jq.autosave` 已在 FIX_QUEUE，归跨域。
5. **测试钩子是否污染生产态？** —— `mutualtest` 直接覆写生产 cells/mode/turn 且不还原（D9-01 P2），与 cfgtest/endtest 的 clone probe 范式相悖；cfgtest 恒真属旧账（跨域）。
6. **工具链门禁自身是否假绿？** —— 3 条真问题：`real_device.sh:109` 顶层 `return 1` 不生效、`real_device.sh:125` realjudge 出屏 RC 不改退出码（均 P2）、`adversarial_audit_pipeline.sh:72-80` verify 只查锚点不查计数（P2）；`wgpu_state3` 无前置清零可致旧值假 PASS（D2-04，条件性）。

## Top P0

本轮无 P0（静态审计，未连设备，无精确实测的崩溃/数据丢失级证据）。

次优先（P2，按影响面）：
1. **D1-01 `log.rs:82` vs `:103`** —— 跨进程消费标记依赖被自述不可靠的 getprop；真机/houdini 上可使所有文件钩子永久失效。需把复位通道改为 app 可读的独立文件（复用已定义的 `write_result`），与 D1-02 合并修。
2. **D9-01 `jni.rs:409-424`** —— `mutualtest` 钩子污染生产 state；改为 clone probe 或触发后保存/还原。
3. **D2-01/02 `real_device.sh:109,125`** —— 真机判据 FAIL 不中止/不改退出码，诊断命令“报 FAIL 却 exit 0”；改用显式 FAIL 标志 + `exit 1`。
4. **D2-03 `adversarial_audit_pipeline.sh:72-80`** —— verify 只查锚点；补候选数=100 与四类计数一致性校验，防审计流水线自身假绿。

## 方法论沉淀

- **主视角聚焦“生产端写入 → 消费端读取”两端分离**：对每条 `setprop` 诊断先 `grep rev64/tools` 查消费点，找出 12+ 条零消费写而不判族（真问题），同时核实 `jq.move/jq.touch/jq.game_icon/jq.ingame_act` 确被 E2E/rust_all 消费，不误报。
- **新机制优先审**：2026-11-25 新增的跨进程 `_res` 消费标记（log.rs:89-120）是近期改动、最易藏缺陷，本轮 5 条真/条件性问题集中于此；往轮已覆盖的 FIRED TOCTOU/CString fallback 一律撤回或跨域，不重复计真。
- **诚实分类**：真问题 27 / 撤回 34 / 跨域 39，四类合计 100，未开域 0；D8 本视角真问题 0 如实记少；所有行均 `文件:行` 可定位，撤回写明撤回理由。
- **只读纪律**：全程 `cat`/`sed`/`grep`/`git status --short`，未改生产代码、未 `git add/commit`、未 `cargo build/test`、未连设备；唯一写入为 `ROUND_42.md`。

---

候选总数=100，真问题=27/撤回=34/跨域重复=39/未开域=0。
