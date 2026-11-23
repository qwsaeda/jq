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
