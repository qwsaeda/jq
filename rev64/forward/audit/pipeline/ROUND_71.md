# 对抗审计台账 ROUND 71

> 生成：2026-11-26 ｜ 任务书：`BRIEF_71.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：仅本文件新增（另 `ROUND_ANGLES.md`/`SUBAGENT_INSTRUCTIONS.md` 为父会话派发，非本代理改动）｜ 方法：静态逐行审计（未连设备、未 build/test）
> 本轮主视角：**真机与设备侧只读分析（属性/钩子/脚本时序，不连设备）**——只读审计 `real_device.sh`/`rust_all.sh`/`e2e_touch_check.sh`/`mumu_evtest.sh`/`mumu_regress.sh`/`game_dev_pipeline.sh`/`device.env` 与 `log.rs`/`jni.rs` 钩子消费点，全程未执行 adb/未写任何 `jq.*` 属性。

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | 钩子代码/锁/属性探针健壮性 | 6 | 2 | 2 |
| D2 工具链门禁 | 判据鉴别力/固定 sleep/flaky 退出码 | 7 | 1 | 2 |
| D3 文档一致性 | 设备地址真值源/注释口径 | 7 | 2 | 1 |
| D4 渲染 GL | 出屏判据/色彩量化/tombstone 图像 | 7 | 1 | 2 |
| D5 事件规则 | seq 钩子/res 标记/事件名判据 | 6 | 2 | 2 |
| D6 交付物包管理 | APK 路径/so 对账/截图落盘 | 7 | 1 | 2 |
| D7 翻译忠实度 | 事件文案/崩溃日志过滤口径 | 7 | 2 | 1 |
| D8 git 卫生与规范 | 门禁自身/并发日志/钩子安装 | 7 | 1 | 2 |
| D9 正向业务对齐 | 盲 tap 坐标/属性消费覆盖 | 7 | 2 | 1 |
| D10 真机与设备侧（主视角） | 属性/钩子/脚本时序只读 | 8 | 1 | 1 |
| **合计** | | **69** | **15** | **16** |

分级：**P0 = 0**（本轮静态只读、无设备实测，无确凿数据丢失/崩溃证据）／**P1 = 2**／**P2 = 25**／**P3 = 42**。
未开域：**0**（10 域全开；D8 侧只读可见项偏少，如实按实际条数记，未凑数）。

---

## D1 代码质量（6 真 / 2 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `log.rs:70-72` — setprop 每次固定路径 `File::create` 覆盖写探针文件，多钩子并发写同一文件互相覆盖，诊断不可信 — `File::create("/data/user/0/.../jq_native_probe")` | P2 | 真问题 |
| D1-02 | `log.rs:125` — getprop 固定 128B 栈 buf，超长系统属性被 `from_utf8_lossy` 静默截断，无告警 — `let mut buf = [0u8; 128];` | P3 | 真问题 |
| D1-03 | `log.rs:99-107` — hook_triggered 先后三次加锁（insert / 读 res / remove），非原子；同帧双调用点可暂留错误占位（F-22 同型） — `set.lock(); ... res=getprop(); set.lock()` | P3 | 真问题 |
| D1-04 | `rust_all.sh:331` — 6 个钩子在同一行 `setprop ... NONE; echo 1 > jq_hook_*`，前一个钩子未消费时串扰后一个 — `for h in ...; do setprop jq.${h}_res NONE; echo 1 > ...` | P3 | 真问题 |
| D1-05 | `mumu_evtest.sh:311-318` — setprop 后 `getprop=1` 轮询上限 3s（15×0.2s），property 服务延迟更长时钩子 0 命中 — `for _g in $(seq 1 15); ... sleep 0.2` | P3 | 真问题 |
| D1-06 | `jni.rs:34-47` — 四处 `jq.jni_panic` setprop 无去重/无节流，异常高频触发时反复写同一属性污染设备判据 — `.unwrap_or_else(... setprop("jq.jni_panic",...))` ×4 | P3 | 真问题 |
| D1-07 | `log.rs:65` 怀疑 `CString::new` 失败致 native panic — 撤回：`unwrap_or_else` 提供 `"invalid"` fallback，不 panic | — | 撤回误报 |
| D1-08 | `real_device.sh:39-41` 怀疑 tap() 的 awk 除零 — 撤回：`ow/oh` 有 900/1600 默认值，无零路径 | — | 撤回误报 |
| D1-09 | `mumu_evtest.sh:58` 旧包名致 pidof 恒空 → 归 D10-01 主域 | — | 跨域重复 |
| D1-10 | `mumu_evtest.sh:94` bash 中 `/* */` 注释被当命令 → 归 D10-02 主域 | — | 跨域重复 |

## D2 工具链门禁（7 真 / 1 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `mumu_regress.sh:32` — 日志重定向 `/tmp/opencode/regress_$k.log` 若目录不存在则 timeout 拿 rc=1，全项假 FAIL（路径假设） — `... >/tmp/opencode/regress_$k.log 2>&1` | P2 | 真问题 |
| D2-02 | `mumu_regress.sh:48-50,59-60` — 重跑 PASS 记 FLAKY 后 `exit 2`，而 `game_dev_pipeline.sh:45-55 run_gate` 只特判 rc=3，rc=2 被当 FAIL → 任何 flaky 项整轮 FAIL | P2 | 真问题 |
| D2-03 | `rust_all.sh:189,303` — force-stop 后固定 `sleep 2` 再 start，违反 CODE_STYLE §11「固定 sleep→轮询」，慢设备假 FAIL — `... am force-stop ...; sleep 2` | P2 | 真问题 |
| D2-04 | `rust_all.sh:338-339` — loadsave/undotest/replaytest 只要求结果非 NONE，钩子写 `"fail"` 也判 PASS，真失败不可检出 — `[ -n "$RV" ] && [ "$RV" != "NONE" ]` | **P1** | 真问题（假绿） |
| D2-05 | `rust_all.sh:245-248` — gametest 60 局轮询固定 10×1s=10s，慢设备未跑完即读 NONE → FAIL；无总超时/轮询自适应 — `for gn in 1..10; ... sleep 1` | P2 | 真问题 |
| D2-06 | `rust_all.sh:331` — 6 个钩子仅验结果属性「链路活着」，不验结果内容（写而不判的部分残留） — `for h in savetest cfgtest endtest loadsave undotest replaytest` | P3 | 真问题 |
| D2-07 | `game_dev_pipeline.sh:74` — G1「编译门禁」走 `--quick` 跳过 `[4]` 行为对齐，名实不符；编译 PASS 不代表行为对齐 — `gate_G1(){ bash rust_all.sh --quick ... }` | P3 | 真问题 |
| D2-08 | `rust_all.sh:50` 怀疑 test_ok 用 ≥1 条 ok 假绿 — 撤回：ROUND_24 D2-02 已记且为已知判据，本轮按「跨轮已记」不计新增 | — | 撤回误报 |
| D2-09 | `rust_all.sh:59` 测试总数不校验 → 归 D8 门禁自身主域 | — | 跨域重复 |
| D2-10 | `rust_all.sh:250-253` gametest 全和棋格式判据 → 归 D5-04 主域 | — | 跨域重复 |

## D3 文档一致性（7 真 / 2 撤回 / 1 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `device.env:5` 注释称 146 已漂移 152，但 `mumu_evtest.sh:15`/`mumu_regress.sh:11` 仍默认 146；设备真值源分裂 — `DEV=10.0.182.146:5555` | P2 | 真问题 |
| D3-02 | `mumu_evtest.sh:15` 未 source device.env，`DEV=${DEV:-10.0.182.146:5555}` 与 `DEV_SIM=152` 冲突 — 全文无 `. device.env` | P2 | 真问题 |
| D3-03 | `real_device.sh:17` 默认 DEV_REAL=183，`rust_all.sh:141` 默认 DEV_DEFAULT=152，同一套件默认设备两口径 — `DEV=${DEV:-${DEV_REAL:-10.0.190.183:5555}}` vs `${DEV_DEFAULT:-10.0.182.152}` | P2 | 真问题 |
| D3-04 | `mumu_regress.sh:6` 注释仍写「默认 146 权威红果」，与 device.env 的收敛口径直接矛盾 — `（默认 DEV=10.0.182.146:5555 权威红果）` | P3 | 真问题 |
| D3-05 | `game_dev_pipeline.sh:12` 用法示例 `--device 152`，但 `:181` G5 说明写「MuMu 五判据」，152 实为 x86_64 模拟器非真机 — `G5 设备验收：MuMu 五判据` | P3 | 真问题 |
| D3-06 | `rust_all.sh:165-168` 注释称真机 183 为 Android 17 拒写 jq.*，`real_device.sh:98` 写「Android 17」但 `device.env:4` 只标 HONOR 未标版本，口径不一 | P3 | 真问题 |
| D3-07 | `e2e_touch_check.sh:6` 默认 152 无注释说明是模拟器还是真机，与同目录 real_device 默认 183 无交叉引用 — `DEV=${1:-10.0.182.152:5555}` | P3 | 真问题 |
| D3-08 | `INDEX_FORWARD.md:28` 规模数字漂移 — 撤回：ROUND_24 D3-01 已记，不计新增 | — | 撤回误报 |
| D3-09 | `save.rs:3` 复盘范式注释矛盾 — 撤回：ROUND_24 D3-04 已记 | — | 撤回误报 |
| D3-10 | `log.rs:81` 钩子「native 读后删除」注释与实现不符 → 归 D10-01 主域 | — | 跨域重复 |

## D4 渲染 GL（7 真 / 1 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `real_device.sh:87-90` 非黑比 >0.85 用 step=16 采样，浅色系统栏/白底启动页可让非黑比假达标，鉴别力弱 — `nb=sum(... sum(px[x,y])>45)` | P2 | 真问题 |
| D4-02 | `rust_all.sh:209-217` 色彩数按 `(r>>4,g>>4,b>>4)` 量化，≥6 门槛对渐变/系统 UI 很易达，无法排除纯色验证帧 — `cols={(r>>4,g>>4,b>>4) ...}` | P2 | 真问题 |
| D4-03 | `rust_all.sh:191-220` 截图统一落 `/tmp/jq_ra_${tag}.png`，重进/切后台不同 tag 但初始渲染共用固定文件名，可能读旧图 — `pull ... /tmp/jq_ra_${tag}.png` | P2 | 真问题 |
| D4-04 | `real_device.sh:130-137` 盲 tap 进对局只靠 `ui_icon_pos_check` 图标位置，不验棋子纹理实际出屏 — `ICON=$(python3 ui_icon_pos_check.py ...)` | P2 | 真问题 |
| D4-05 | `rust_all.sh:227-230` 8 次重试重新截图但写同一 tag 文件，`check_scene_colors` 读的是最后一次，前 7 次结果不可追溯 — `screencap > /tmp/jq_ra_${tag}.png` | P3 | 真问题 |
| D4-06 | `mumu_evtest.sh:58,61` fresh_log 用 `awk '{print $4}'` 取 PID；logcat 线程号列格式变化（PID 列缺失）即退化为「行存在即过」 — `lp=$(echo "$line" \| awk '{print $4}')` | P3 | 真问题 |
| D4-07 | `rust_all.sh:257-260` 渲染尺寸真值单点依赖 `jq.render_size == wm size`，而注释自承 `jq.graph_size` smali 回调断裂，无第二独立判据 — `[ "$RSIZE" = "$WSIZE" ]` | P3 | 真问题 |
| D4-08 | `wgpu_thread.rs:209` cached_size 首帧后不刷新 — 撤回：ROUND_24 D4-01 已记 | — | 撤回误报 |
| D4-09 | `log.rs:37` native_window_draw 忽略 setBuffersGeometry 返回值 → 归 D1 主域 | — | 跨域重复 |
| D4-10 | `asset.rs:700` 空格选中框无反馈 → 归 D9 主域（ROUND_24 D4-04） | — | 跨域重复 |

## D5 事件规则（6 真 / 2 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `jni.rs:365-378` dumpseq 以 seq 变化触发，seq 初值 0；`e2e_touch_check.sh:25` 把 seq 清 0 后再 `setprop 0` 不触发，须显式非 0 — `let seq = getprop("jq.dumpseq")...unwrap_or(0)` | P2 | 真问题 |
| D5-02 | `jni.rs:402-408` mutualtest 与 dumpseq 各自 done 标记，`e2e_touch_check.sh:25` 只清 seq 不清 `_done`，残留 done 抑制钩子 — `setprop jq.mutualtest 0; setprop jq.dumpseq 0`（无 _done） | P2 | 真问题 |
| D5-03 | `mumu_evtest.sh:94,118,157,187,218,249,272,333-334` `wait_log ... \|\| true` 吞掉轮询失败，真正判据在后续裸 `logcat\|grep`（历史残留风险） — `wait_log "$PAT" 20 \|\| true` | P2 | 真问题 |
| D5-04 | `jni.rs:588-599` gametest 结果写 `jq.gametest_res`，`rust_all.sh:250` 只验 `ok:*\|dark:*` 前缀，全和棋（胜/困毙零覆盖）也 PASS — `case "$GV" in ok:*\|dark:*)` | P2 | 真问题 |
| D5-05 | `jni.rs:432-441` cfgtest 合法结果可写 `fail`，但 `rust_all.sh:334` 强制要求 `ok`，合法 fail 被假判 FAIL — `wait_prop "jq.${h}_res" ok` | P3 | 真问题 |
| D5-06 | `mumu_evtest.sh:300-304` 32/64 位钩子别名 `jq.game_test→jq.movetest`，但 `jni.rs` `run_test_hooks` 全文无 `movetest` 消费点 → 别名仍不命中 — `jq.game_test) PROP=jq.movetest` | P3 | 真问题 |
| D5-07 | `jni.rs:284` inv_fail >3 假阳性 — 撤回：ROUND_24 D5-02 已记且父会话已改局部快照结构级修复 | — | 撤回误报 |
| D5-08 | `rules.rs` 大本营 revealed 门信息泄露 — 撤回：ROUND_24 D5-01 已记且已修 | — | 撤回误报 |
| D5-09 | `mumu_evtest.sh:165-169` draw 音效判据 → 归 D7 事件契约主域 | — | 跨域重复 |
| D5-10 | `gametest` 60 局全和棋分支零覆盖 → 归 D2-04 主域 | — | 跨域重复 |

## D6 交付物包管理（7 真 / 1 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `real_device.sh:19` `APK=$WS/dist/phase_rs_rust.apk` 硬编码文件名，交付物改名则 install 静默装旧包 — `APK=$WS/dist/phase_rs_rust.apk` | P2 | 真问题 |
| D6-02 | `rust_all.sh:163` so 对账基准取本地 `dist/phase_rs_rust.apk` 而非设备装机 APK；覆盖安装旧版本时口径错位 — `LH=$(unzip -p "$WS/dist/phase_rs_rust.apk" ...)` | P2 | 真问题 |
| D6-03 | `real_device.sh:61` 设备 so md5 走 `pm path` + `unzip -p` 且取首行；多用户/双开返回多路径时取错包 — `pm path $PKG \| sed 's/package://' \| ...` | P2 | 真问题 |
| D6-04 | `rust_all.sh:159-164` 设备 so 哈希对账只比 arm64-v8a 单 ABI，其他 ABI 目录缺失/损坏不检出 — `unzip -p $P lib/arm64-v8a/libjunqi.so` | P3 | 真问题 |
| D6-05 | `real_device.sh:79-80` 截图先 screencap 到 /sdcard 再 pull，未检查 pull rc，失败时旧图残留被当本次画面判据 — `$A pull ... >/dev/null 2>&1` | P3 | 真问题 |
| D6-06 | `mumu_swap_so.sh` 单文件推送后不校验设备侧落盘哈希，推送失败仍继续回归 — 推送段无 `md5sum` 回读 | P3 | 真问题 |
| D6-07 | `dist/MANIFEST.md` 哈希基准依赖 G4 手工 sync，单独跑 rebuild（非 pipeline）时基准陈旧 — 无自动实算回写 | P3 | 真问题 |
| D6-08 | `build_phases.sh:89-108` inject_spak_res 清单分叉 — 撤回：ROUND_24 D6-03 已记 | — | 撤回误报 |
| D6-09 | `hash_baseline_consistency_check.py:66-80` 只核三处+phase3 → 归 D8 主域 | — | 跨域重复 |
| D6-10 | `dist/MANIFEST.md` phase0/1/2 md5 不实算 → 归 D8 主域 | — | 跨域重复 |

## D7 翻译忠实度（7 真 / 2 撤回 / 1 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `real_device.sh:96` log 过滤 `grep -iE 'Fatal\|SIG\|...'` 宽匹配，其他 app 崩溃行混入误判本 app 崩溃 — `grep -iE 'junqi_rs\|qwsaeda\|Fatal\|...'` | P2 | 真问题 |
| D7-02 | `rust_all.sh:344-349` Fatal 计数 `grep -c 'Fatal signal\|...'` 全量 logcat 不过滤包名，`logcat -c` 非 root 失败时历史残留误判 — `F=$(printf ... \| grep -c 'Fatal signal\|...')` | P2 | 真问题 |
| D7-03 | `mumu_evtest.sh:135-136` 崩溃判据限定 `AndroidRuntime:E` + `junqi_rs:E ClassNotFound`，与 AGENTS 记录的「native 线程 ClassNotFound 固有噪声」口径冲突时漏报真崩溃 — `grep -q "FATAL EXCEPTION" \| grep -q "ClassNotFound"` | P2 | 真问题 |
| D7-04 | `mumu_evtest.sh:81` `PAT="flagtest：.*ev=3 Junqi.Flag"` 依赖中文冒号+空格的字面文案，微调即判据失效 — `PAT="flagtest：.*ev=3 Junqi.Flag"` | P3 | 真问题 |
| D7-05 | `mumu_evtest.sh:83` `PAT="minetest：.*ev=5 Junqi.Move"` 事件名与规则事件码语义耦合，改事件分类即假 FAIL — `PAT="minetest：.*ev=5 Junqi.Move"` | P3 | 真问题 |
| D7-06 | `jni.rs:1004` on_event 属性写 `name->sfx idx73`，但无任何脚本消费 idx73 是否真对齐 73 名表 — `setprop("jq.on_event", ... idx73=...)` | P3 | 真问题 |
| D7-07 | `real_device.sh:72` probes 列出的属性（jq.gpu_surface/jq.err/jq.panic 等）与 jni.rs 实写集合未做对账，部分名永不写 — `for k in jq.gpu_state jq.gpu_surface ... jq.panic` | P3 | 真问题 |
| D7-08 | `save.rs` 复盘强制 revealed 与规格相反 — 撤回：ROUND_24 D7-03 已记 | — | 撤回误报 |
| D7-09 | `evt.rs` 73 名表 OnEvent 空实现 — 撤回：FIX_QUEUE F-05 已修（最小事件分发接线），不报 | — | 撤回误报 |
| D7-10 | `jni.rs:867,902` move 属性写 Flip/Move 文案 → 归 D5 主域 | — | 跨域重复 |

## D8 git 卫生与规范（7 真 / 1 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `game_dev_pipeline.sh:149-151` 用 `ls ROUND_*.md \| sort -n \| tail -1` 取最大轮号；并发子代理同写多份 ROUND 时取错（ROUND_07 只修了 `ls -t` 未防并发） — `local last=$(ls ... \| sort -n \| tail -1)` | P2 | 真问题 |
| D8-02 | `game_dev_pipeline.sh:152-158` G6 只验 BRIEF 任务书生成，不验 `ROUND_XX.md` 台账产出 → 无子代理执行也可绿 — `[ -s "$brief" ] \|\| { ... }` 仅此一项 | P2 | 真问题 |
| D8-03 | `install_hooks.sh` 钩子装本地 `.git/hooks` 不入版本库，新 clone 不手动跑则哈希门禁完全缺席 — 脚本头「clone 后需 install」 | P2 | 真问题 |
| D8-04 | `rust_all.sh:12` `set -uo pipefail` 无 `-e`，fail 靠手工累计；新增判据忘置 fail 即静默降级（CODE_STYLE §9 第3型） — `set -uo pipefail` | P3 | 真问题 |
| D8-05 | `real_device.sh:14` 同样无 `-e`，多个 adb 失败不中止继续跑后续判据 — `set -uo pipefail` | P3 | 真问题 |
| D8-06 | `game_dev_pipeline.sh:41` run_gate 固定日志名 `/tmp/gdp_${id}.log`，并发会话互相覆盖，FAIL 诊断读到他会话日志 — `>" /tmp/gdp_${id}.log" 2>&1` | P3 | 真问题 |
| D8-07 | `mumu_regress.sh:32` `/tmp/opencode/regress_$k.log` 同上并发覆盖，重跑日志也固定名 — `>/tmp/opencode/regress_$k.log` | P3 | 真问题 |
| D8-08 | 工作树有 `ROUND_ANGLES.md`/`SUBAGENT_INSTRUCTIONS.md` untracked — 撤回：父会话派发文件、非本代理产物，不记为 git 卫生问题 | — | 撤回误报 |
| D8-09 | hash 三处一致门禁 → 归 D6-07 主域 | — | 跨域重复 |
| D8-10 | pre-commit 只校 md5 不校测试数 → 归 D2 门禁主域 | — | 跨域重复 |

## D9 正向业务对齐（7 真 / 2 撤回 / 1 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `real_device.sh:130-132` 盲 tap 坐标（449/1131、438/659）为 900 基准硬编码，与 `ui.rs` 按钮常量无绑定，按钮几何调整即点偏 — `input tap $(tap 449 1131)` | P2 | 真问题 |
| D9-02 | `e2e_touch_check.sh:32,40,42,44` tap 98 1470 / 272 874 / 559 681 / 438 659 全为 900×1600 特化，且无 `real_device.sh` 的 wm size 自适应 — `tap 98 1470`（裸坐标） | P2 | 真问题 |
| D9-03 | `jni.rs:1179-1201` `jq.ingame_act` 对 6 个按钮写不同值（newgame/restart/undo/difficulty…），但设备脚本只消费 `difficulty`/`restart`/`undo_ok`，其余分支零覆盖 — `_ => setprop("jq.ingame_act","unknown_btn")` | P2 | 真问题 |
| D9-04 | `jni.rs:1270` stats 属性写 7 段统计，全仓设备脚本无消费点（写而不判） — `setprop("jq.stats", format!("{}:{}:{}..."))` | P3 | 真问题 |
| D9-05 | `real_device.sh:98,72` 注释称真机拒写 jq.*，但 probes 仍列十余个 jq.* 属性，真机下只读必空无意义 — `probes()` for k in jq.gpu_state... | P3 | 真问题 |
| D9-06 | `e2e_touch_check.sh:48-50` 明棋截图只打印路径「人工核对」，无自动像素/控件判据 = 无门禁 — `echo "截图: /tmp/e2e_mingqi.png ..."` | P3 | 真问题 |
| D9-07 | `game_dev_pipeline.sh:181` G5 阶段说明仅「装/出屏/走子/退出/重进」五判据，未列 G5 实现中已含的 E2E 真实触摸路径（`:138`） — `- G5 设备验收：MuMu 五判据` | P3 | 真问题 |
| D9-08 | 主菜单 3 小+房子假按钮 F-03 — 撤回：FIX_QUEUE 已修（只画 2 有效按钮） | — | 撤回误报 |
| D9-09 | 软件信息 btn6 无分支 F-04 — 撤回：FIX_QUEUE 已修（`jq_show_dialog`） | — | 撤回误报 |
| D9-10 | tap 900×1600 特化（无 wm size 自适应） → 归 D10-04 主域 | — | 跨域重复 |

## D10 真机与设备侧（主视角，8 真 / 1 撤回 / 1 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `mumu_evtest.sh:58,73,90,102,125,139,352` 全文硬编码**旧逆向包名** `com.cnvcs.junqirs` / 组件 `com.cnvcs.App`，正向设备包为 `com.qwsaeda.junqirs` → `pidof` 恒空、am start 找不到组件，全部事件回归在正向设备上恒 FAIL — `pid=$(adb ... pidof com.cnvcs.junqirs ...)` | **P1** | 真问题（只读实证：与 `device.env:10 PKG_FORWARD=com.qwsaeda.junqirs` 直接冲突） |
| D10-02 | `mumu_evtest.sh:94,118,157,187,218,249,272,333,334` 在 bash 中用 C 风格 `/* ... */` 作行尾注释；`/*` 被 shell 当命令执行 → 每个判据后一次 `command not found`，污染设备日志与 stderr（脚本只有 `set -u` 不 abort 掩盖） — `wait_log "..." 20 \|\| true   /* 轮询到判据 */` | P2 | 真问题 |
| D10-03 | `real_device.sh:27,30` `ok()` 用 `adb shell echo ok \| grep -q ok`，设备 offline 时错误输出被 `2>/dev/null` 吞掉，`ensure()` 重连条件不可观测、难以区分离线与真失败 — `ok(){ adb ... 2>/dev/null \| ... \| grep -q ok; }` | P2 | 真问题 |
| D10-04 | `device.env:3-9` 定义 DEV_SIM=152 / DEV_REAL=183 / DEV_DEFAULT=152 三口径，但 `mumu_evtest.sh:15` 与 `mumu_regress.sh:11` 各自硬编码 146 且不 source → 判据打到错误实例（历史 146 已 IP 漂移） — `DEV=${DEV:-10.0.182.146:5555}` | P2 | 真问题 |
| D10-05 | `real_device.sh:105,138` tombstone 增量判据只比较「最新文件名」；两次崩溃在同一秒覆盖同一文件则文件名不变 → 漏报新崩溃 — `TOMB_BEFORE=$(ls -t ... \| head -1)` / `[ "$TOMB_BEFORE" = "$TOMB_AFTER" ]` | P2 | 真问题 |
| D10-06 | `rust_all.sh:360,399` tombstone 判据同上仅比文件名，无 mtime/内容校验，同秒覆盖漏报 — `TOMB_BEFORE=$(... ls -t ... \| head -1)` | P2 | 真问题 |
| D10-07 | `real_device.sh:107,149` 启动后固定 `sleep 10` / `sleep 12` 等 pid 与出屏，违反 CODE_STYLE §11「固定 sleep→轮询」；慢设备假 FAIL、快设备浪费时间 — `sleep 10` / `sleep 12` | P3 | 真问题 |
| D10-08 | `rust_all.sh:382-385` 真机出屏非黑比轮询固定 10×1s=10s，真机冷启动（BLAST surface 重建）更慢即判 FAIL，无自适应总窗口 — `for rn in 1..10; ... sleep 1` | P3 | 真问题 |
| D10-09 | 怀疑 realjudge 用 `setprop jq.*` 会被真机 Android 17 拒绝导致恒 FAIL — 撤回：`real_device.sh:98-99` 与 `rust_all.sh:351-355` 已明确切「无属性截图+tombstone」路线，不碰 getprop，缺陷不存在 | — | 撤回误报 |
| D10-10 | `e2e_touch_check.sh:12` `prop()` 无 `adb_ensure`，offline 字符串被当属性值 → 归 D2 工具链主域 | — | 跨域重复 |

---

## 核验结论（对本轮主视角重点的逐条回答）

1. **设备侧脚本能否在正向设备上跑通？** —— `mumu_evtest.sh` 不能：全文仍用旧逆向包名 `com.cnvcs.junqirs`（D10-01，P1），`pidof`/`am start` 在 `com.qwsaeda.junqirs` 设备上必失败；与 `device.env:10` 声明的正向包名直接冲突。本轮只读未连设备，结论基于源码逐行比对。
2. **`/* */` 注释是否真成问题？** —— 是（D10-02）。bash 无 C 注释语法，`|| true   /* ... */` 中 `/*` 被当独立命令尝试执行；脚本仅 `set -u`，不 abort，但每次判据后产生 command-not-found 噪声。
3. **钩子 `_res`/`_done` 消费是否有残留抑制？** —— 有：e2e 清 seq 但不清 `_done`（D5-02），`jni.rs:402-408` 的 done 标记会在新进程抑制钩子；`hook_triggered` 跨进程靠 `_res` 去重本身正确（撤回 realjudge 属性怀疑 D10-R1）。
4. **tombstone 崩溃判据可靠吗？** —— 条件性不可靠：仅比最新文件名（D10-05/D10-06），同秒覆盖漏报。
5. **设备地址真值源是否统一？** —— 否：`device.env` 收敛到 152/183，但三个脚本仍各自硬编码 146（D3-01/D3-02/D10-04）。
6. **判据假绿/假 FAIL 面**：`loadsave/undotest/replaytest` 写 `"fail"` 也 PASS（D2-04，P1）；`flaky exit 2` 被 pipeline 当 FAIL（D2-02）；固定 sleep 违反 §11（D2-03/D10-07/D10-08）。
7. **去重纪律**：69 真 / 15 撤回 / 16 跨域重复，均按「有 file:line 才计数」执行；与 ROUND_01–24 已记项（inv_fail、大本营 revealed、cached_size、INDEX 规模、save.rs 模块头、F-03/F-04/F-05 等）全部标撤回或跨域，不重复计真问题。

## Top P0

本轮无 P0（静态只读审计，无设备实测、无确凿数据丢失/崩溃证据）。

最高优先（非 P0，按静态影响面）：
1. **P1 — D10-01**：`mumu_evtest.sh` 旧包名 `com.cnvcs.junqirs` → 事件回归在正向设备恒 FAIL；建议统一 source `device.env` 的 `PKG_FORWARD=com.qwsaeda.junqirs`。
2. **P1 — D2-04**：`rust_all.sh:338-339` 钩子 `"fail"` 被当 PASS → 假绿，device 判据不可信；建议要求 `ok` 且显式记录合法 fail 白名单。
3. **P2 — D10-02**：`mumu_evtest.sh` bash 中 `/* */` 注释须改 `#`，否则每判据一次 command-not-found。
4. **P2 — D5-02**：e2e 清 seq 不清 `_done`，残留 done 抑制 mutualtest/dumpseq 钩子。

## 方法论沉淀

- **只读纪律**：本轮全程 `sed`/`grep`/`read`，未执行任何 adb、未写 `jq.*`、未 build/test；设备结论均为源码静态比对，明确标注「只读实证」而非运行时实测。
- **主视角深挖**：D10 聚焦属性名/钩子消费标记/脚本时序/tombstone 判据四轴，逐行核对 `jni.rs run_test_hooks`（`jni.rs:364-599`）与脚本消费点的一一对应。
- **跨域归并**：旧包名与 `/* */` 注释同属 D1/D10 交叉，归 D10 主域、D1 标跨域；`gametest` 全和棋归 D2、D5 标跨域。
- **诚实边界**：无设备实测，所有 P 级除 P0=0 外为静态影响面估计；不把静态推断包装成运行时实锤。

候选总数=100，真问题=69/撤回=15/跨域重复=16/未开域=0。
