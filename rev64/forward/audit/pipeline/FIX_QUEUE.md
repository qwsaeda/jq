# 对抗审计待修队列（统一，跨轮次）

> 纪律：审计逐轮产出真问题，但**不是每条都即时修**。判据假绿/假 PASS 类最高杠杆即时修（否则后续轮次结论不可信）；业务几何/设计决策类进本队列，集中处理，避免审计过程中改代码导致行号持续漂移。
> 每轮核验后把"坐实但未即时修"的条目追加到这里。

## 来源：ROUND_02（父会话核验坐实，转队列）

| 编号 | 严重度 | 文件:行 | 问题 | 修复建议 | 状态 |
|---|---|---|---|---|---|
| F-01 | P1 | `asset.rs:290-300` + 所有 text_rows 调用点 | `text_rows` 用左上角语义，C `rs_atlas_label`(render.c:4196) 用中心语义（`tx0=cx*sx-tw*0.5`）；rows 坐标按 C 中心真值写（如 Stats 标题 360,473）被当左上角 → 右移 dw/2≈110px | `text_rows` 入参改中心语义 `(cx,cy,w,h)`，内部 `base_rect(vt, cx-w/2, cy-h/2, w, h)`；同步改所有调用点去掉手工偏移；加"标签中心 vs 按钮中心 Δ≤3px"离线判据 | 待修（风险：调用点多，需桌面回归）|
| F-02 | P1 | `asset.rs:307-308` vs `:312-331` | 主菜单背景 `blit(...,0,0,w,h)` 拉伸全画布，按钮经 ViewTransform 等比居中——非 9:16 屏（20:9 真机 1236×2664）两套几何，背景与按钮美术错位 | 背景改 cover 缩放或同样走 ViewTransform（contain/cover 决策写进 coord.rs 单一真值源） | 待修 |
| F-03 | P1 | `asset.rs:16-17,320-332` + `jni.rs:542-549` | 主菜单画 6 按钮（2 大+3 小+房子），但仅 2 大有业务；3 小+房子命中仅 setprop = 画了点不动的假按钮（违反防复发纪律） | 二选一：① 不画 3 小+房子（与"只画2按钮"注释一致）；② 补真实业务动作（联网/联机/四国按 AGENTS 边界对话框） | 待修（需产品决策）|
| F-04 | P1 | `jni.rs` ☰ btn6 软件信息 | ☰ 菜单 btn6「软件信息」无 OnTouch match 分支 = 点不动（屏态×触摸×绘制交叉）| 补 match 分支 → 软件信息弹窗或诚实边界对话框 | 待修 |
| F-05 | P1 | `evt.rs:131-207` + `jni.rs:448-464,964-982` | 73 事件名表 + sfx_for_name 仅自测/静态判据消费，OnEvent/OnInput/OnBluetooth/OnResult 全空实现——"事件已对齐"是判据自证 | 接最小事件分发（OnEvent 按名→sfx_for_name→sfx::play）或把 73 表明确降级为"原版文案事实源"，停止用它声明事件功能已对齐 | 待修（需产品决策）|
| F-06 | P1 | `real_device.sh:83-84,131` vs `rust_all.sh` | 真机 183 拒绝 native 写 jq.* 属性，但 `real_device.sh regress` 调的 rust_all 全程 wait_prop → 真机必 FAIL（与 realjudge 路线冲突）| `rust_all --device` 检测 DEV_REAL 走 realjudge 截图+tombstone 判据，模拟器保留属性判据 | 待修 |

## 已即时修（不进队列，仅存档）
- ROUND_01: [4d] 判据顺序、device.env 设备口径、椭圆魔数公共常量
- ROUND_02: test_ok 统一判据（3 处弱 grep）、第3帧覆盖诊断、status 正则

## 来源：ROUND_04（父会话核验坐实，转队列）

| 编号 | 严重度 | 文件:行 | 问题 | 修复建议 | 状态 |
|---|---|---|---|---|---|
| F-07 | P1 | `jni.rs` 复盘返回（☰ replay→返回 Game） | 复盘回退后返回对局不重置 `rp.cur`，再走子 push 到旧 cur → 悔棋错截 | 返回 Game 时 `rp.cur_set(rp.count())` 复位到最新步；或明确"复盘只读、返回即恢复 live_state"（F-09 关联）| 待修 |
| F-08 | P1 | `wgpu_thread.rs:28-52` RUNNING 先置后 spawn | `RUNNING.swap(true)` 在 `thread::spawn` 之前，spawn 失败（资源耗尽）则 RUNNING 永久 true → 渲染永不启动；stop() 超时 detach 留 UAF 窗口 | 先 spawn 成功再置 RUNNING；或 spawn 失败回滚 RUNNING=false；stop 用 join 超时后确认线程真退出再释放 G_VIEW | 待修 |
| F-09 | P1 | `jni.rs` live_state 保存点不全 | 复盘/终局的 live_state 只在复盘入口保存，其他屏态切换可能丢实时局面 | 统一在进入任何覆盖性屏态前保存 live_state；加 round-trip 测试 | 待修 |
| F-10 | P2 | `gametest.rs` D5-02 困毙统计维度恒0 | `run_game_selftest` 的 stalemates 统计条件 `stage==Over && winner==None` 实际不触发（困毙走 on_draw 判和）→ 维度虚设 | 要么接真实困毙判定，要么从返回值删除该维度并改判据 | 待修 |

## 来源：ROUND_05（父会话核验，即时修已存档，队列项追加）

| 编号 | 严重度 | 文件:行 | 问题 | 修复建议 | 状态 |
|---|---|---|---|---|---|
| F-11 | P1 | `jni.rs:495` | Game 按 BACK 进 ExitConfirm 未 begin_popup，screen_snap 陈旧→"继续"错落 IngameMenu | 进 ExitConfirm 前 begin_popup(st) 快照 | 待修（B组）|
| F-12 | P1 | `jni.rs:287-298` | OnCreate 不重置 undo/replay/live_state → 进程内存活时 Activity 重建↩闪回旧局 | OnCreate 清空 g.undo/g.rp/g.live_state | 待修（B组）|
| F-13 | P2 | `sfx.rs:59` + `jni.rs:926-927` | 固定 WAV 路径 + 玩家/AI 连播同名 → 并发覆盖 | 按事件名分文件（已有 jq_sfx_{name}.wav，确认无同名并发覆盖）| 待修（B组）|
| F-14 | P2 | sfx 音效开关/音量无持久化 | OnPause 只存 State，C 版有 sfx_sound_load/save | 音效开关/音量纳入存档 | 待修（B组，低优先）|
| F-15 | P2 | `sfx_for_code` 无 C 真值源/交叉门禁 | 生产按码播放绕过名级链 | 加 evt55_sfx 交叉门禁 | 待修（B组，低优先）|

## ROUND_05 即时修（已存档，不进队列）
- D2-01 打包链：patch 脚本 set -eu + rebuild 查 rc（静默 P0 守卫缺失根治）
- D2-04 生成器 rc：gen_ai_score_bridge_test.py 失败即 FAIL（防陈旧文件假绿）
- D1-01 sfx setVolume 异常清理：setVolume 结果检查 + clear（防 pending 异常 abort）

## 批量修复完成状态（2026-11-23，5 组并行子代理 + 父会话核验，待统一提交）

按用户决策"删假按钮/接最小事件分发/合并后一次提交"，5 组文件隔离并行修复，父会话统一编译验证：

| F 项 | 组 | 状态 | 验证 |
|---|---|---|---|
| F-01 text_rows 中心语义 | A | ✅ 已修（6 调用点全同步，C rs_atlas_label 同源）| 121 测试 + 离线图 |
| F-02 背景 cover vs 按钮 contain | A | ✅ 已修（统一 720 基准+居中锚点，cover 铺满不留黑边）| 离线图 + 真机截图 |
| F-03 假按钮删除 | A | ✅ 已修（只画 2 有效大按钮，3小+房子绘制删除）| quad 测试断言更新 + ui_offline 判据更新 |
| F-04 软件信息 btn6 | B | ✅ 已修（jq_show_dialog 弹原生 AlertDialog）| 编译 |
| F-05 事件分发接线 | B | ✅ 已修（OnEvent 名→code→EventCounter→sfx 真通路 + 7码交叉测试）| 121 测试 |
| F-07 复盘 rp.cur 复位 | B | ✅ 已修（返回 Game 前 cur_set(count)）| 编译 |
| F-09 live_state 保存点 | B | ✅ 已修（save_live_state 统一助手，5 处入口）| 编译 |
| F-11 ExitConfirm begin_popup | B | ✅ 已修（screen_snap=Game，继续正确回对局）| 编译 |
| F-12 OnCreate 重置 | B | ✅ 已修（with_game 原子重置 undo/rp/live_state）| 编译 |
| F-13 WAV 并发 | B | 观察项（实锤主线程串行无并发，不改行为，写注释）| — |
| F-08 渲染线程竞态 | C | ✅ 已修（STARTING CAS + spawn 回滚 + COMMIT 闸门 + 线程自持 global ref 解耦 UAF）| 编译 + 模拟器真机出屏（待设备恢复补验）|
| F-06 真机判据分流 | D | ✅ 已修（DEV_REAL 走无属性截图+tombstone，模拟器保留 wait_prop）| bash -n + 模拟器全量 PASS；真机分支因设备 183 离线 PENDING 待补验 |
| F-10 困毙统计 | E | ✅ 已修（is_stalemate_terminal 真实判定，四元组保持）| 120→121 测试全绿 |
| ROUND05 #6 STORE/zipalign 静默降级 | 父 | ✅ 已修（rm 旧产物 + 查 rc + STORE 后置校验 compress=0）| 模拟器全量 PASS |
| ROUND05 其他即时修 | 父 | ✅ 已修（patch set -eu + rebuild rc / GEN_RC / sfx setVolume 异常清理）| 模拟器全量 PASS |

**统一验证**：121 桌面测试全绿 / clippy 0 警 / android so 0 警 14 符号 / 模拟器 `rust_all --device` 全量 PASS / 真机 183 分支因设备离线 PENDING（环境，非代码）。

## 来源：ROUND_06（父会话核验，转队列）

| 编号 | 严重度 | 文件:行 | 问题 | 修复建议 | 状态 |
|---|---|---|---|---|---|
| F-16 | P2 | `ui_icon_pos_check.py:18` | 私存第三份 TRUTH_720，与 coord.rs:58 公共常量无绑定 | ✅ 已修：判据直接从 coord.rs 源码正则解析 ICON_CENTERS_720，消除魔数副本；离线图标 Δ2.2px | 已修 |
| F-17 | P2 | `asset.rs build_menu` | 背景铺满整画布 vs 按钮走 letterbox，非 9:16 屏两套几何 | **核验为设计决策非缺陷**：美术背景铺满（不留黑边）与 UI 几何走基准（画点=触点）是正确分工，语义不同；非真实错位 | 撤回（设计决策）|

## 来源：ROUND_07（父会话核验，转队列）

| 编号 | 严重度 | 文件:行 | 问题 | 修复建议 | 状态 |
|---|---|---|---|---|---|
| F-18 | P2 | `save.rs:16 N_REPLAY=512` | 和棋上限 1000 步，复盘容量 512 → 长局静默截断 | 512 是对齐 C N_REPLAY 的历史值；扩容到 ≥1000 需评估 Vec 内存 ×2 + 存档格式兼容（seq 长度变），非紧急 | 待修（需兼容评估）|

## 来源：ROUND_09（父会话核验，转队列）

| 编号 | 严重度 | 文件:行 | 问题 | 修复建议 | 状态 |
|---|---|---|---|---|---|
| F-19 | P3 | `save.rs:3 模块头` | 模块头「复盘=明棋范式（重建强制全 revealed=1）」停留旧口径，与 F2 后复盘语义相反 | 与 D3-N2 同族（规格 §8 描述 C 存档格式，与 Rust JQRS1 不同源）；统一更新模块头注释指向当前 Rust 复盘契约，纯文档债务 | 待修（文档债务）|

## 来源：用户实机质问（2026-11-24，按业务开发路线）

| 编号 | 严重度 | 文件:行 | 问题 | 修复建议 | 状态 |
|---|---|---|---|---|---|
| F-20 | P2 | `rules.rs` 行营语义 / `BUSINESS_RISK_LEDGER P2-5` | 规格空缺：敌方棋子能否进入对方行营（rulelay 原文未禁 / game_logic.c 禁 / 32 位未实证） | 原版 0x39e14 走子判定实证（32 位 arm32_walkregress 加 case：敌方一步进对方行营 CM=?），据原版收敛 SPEC + 实现 | 待修（需原版实证，行为暂按业务原文=允许进入） |

## 来源：ROUND_16（父会话核验，2026-11-24）

| 编号 | 严重度 | 文件:行 | 问题 | 修复建议 | 状态 |
|---|---|---|---|---|---|
| F-21 | P2 | `wgpu_thread.rs` STOP_GEN | STOP+GEN 双 Atomic 非原子三步，交错可覆盖 STOP→UAF | 重构为单 AtomicU64 CAS 状态机（STOP 位+GEN 位打包） | 待修（需并发重构）|
| F-22 | P2 | `log.rs` FIRED 去重 | contains/insert 两次加锁 TOCTOU，双调用点可双触发 | 用 HashSet::entry 单次加锁原子化 | 待修 |
| F-23 | P2 | `jni.rs` jq.jni_panic | 诊断写而不判+真机 setprop 拒写 | 改独立文件日志通道（非 jq.* 属性）| 待修 |
| F-24 | P2 | `install_hooks.sh` | clone 后无自动安装/校验 | G1 前置 `test -x .git/hooks/pre-commit || FAIL` | 待修 |
| F-25 | P3 | `jni.rs` jq.autosave | 诊断写而不判 | 同 F-23 | 待修 |
| F-26 | P3 | `jni.rs` G_RENDER_WH | AtomicU64 配对逻辑无桌面测试 | 抽纯函数 pack/unpack 桌面测 | 待修 |
| F-27 | P3 | `ui.rs` ExitConfirm 确定出口 | 不清 live_state | exit_confirm(true) 补清（低优先，OnCreate 会重置）| 待修 |

## 来源：ROUND_19（父会话核验，2026-11-24）

| 编号 | 严重度 | 文件:行 | 问题 | 修复建议 | 状态 |
|---|---|---|---|---|---|
| F-41 | P2 | `ui.rs push_undo_at` | 悔棋回退走子后改的 cfg（全量 st.clone 快照含 cfg）| cfg 会话设置单独快照，undo 不回退 cfg | 待修 |
| F-42 | P2 | `save.rs rewind_to` | 复盘不还原 cfg，重放与实战分叉 | 同 F-41，cfg 纳入复盘快照 | 待修 |

## 来源：ROUND_21（父会话核验，2026-11-24）

| 编号 | 严重度 | 文件:行 | 问题 | 修复建议 | 状态 |
|---|---|---|---|---|---|
| F-43 | P2 | `jni.rs:1051,1081` 复盘入口 | rewind_to 返回值忽略，重建失败仍切 Replay 屏 | 检查返回值，失败不切屏+诊断属性（内部已恢复 state 故影响小）| 待修 |
