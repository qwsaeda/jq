# 对抗审计台账 ROUND 44

> 生成：2026-11-25 ｜ 任务书：`BRIEF_44.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：无源码 M；并发子代理落盘的 `ROUND_25..43/45..68` 系列 + `ROUND_ANGLES.md`/`SUBAGENT_INSTRUCTIONS.md` 为 untracked（本轮只写本文件）｜ 方法：静态逐行审计（未连设备、未 `cargo build/test`）
> 本轮主视角：**输入缓冲与交互节奏（pending_cell / 连点 / 动画窗口 / 兑现）**
> 去重范围：`ROUND_01..24` + 写盘时已落盘的并发轮次（含同视角 `ROUND_69.md` / AI 节奏轮 `ROUND_38.md` / 存档轮 `ROUND_39.md`）+ `FIX_QUEUE.md`。本视角与 ROUND_69 同角度，跨域重复占多数属如实标注，非凑数。

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | 输入态所有权 / 合法性门 / 反馈有效期 | 3 | 2 | 5 |
| D2 工具链门禁 | 兑现链判据 / 真机分支 / 节奏单测 | 3 | 2 | 5 |
| D3 文档一致性 | 悔棋契约 / 规范空白 / 节奏取舍 | 3 | 2 | 5 |
| D4 渲染 GL | 反馈合成 / 帧率 / 框色歧义 | 2 | 2 | 6 |
| D5 事件规则 | 缓冲兑现 / 两步态机 / 终局守卫 | 2 | 3 | 5 |
| D6 交付物包管理 | 哈希基准与行为判据的覆盖差 | 1 | 1 | 8 |
| D7 翻译忠实度 | 注释内部矛盾 / 自主设计口径 | 1 | 1 | 8 |
| D8 git 卫生与规范 | 轮次-视角唯一性 / 台账落盘 | 1 | 3 | 6 |
| D9 正向业务对齐 | 两端步态 / 反馈语义（本视角无新增） | 0 | 2 | 8 |
| D10 真机与设备侧 | 属性格式第二消费点 / 残留属性 | 2 | 1 | 7 |
| **合计** | | **18** | **19** | **63** |

分级：**P0 = 0**（静态审计，无崩溃/数据丢失级实测）／**P1 = 0**／**P2 = 1**／**P3 = 17**。
未开域：**0**（10 域全开；D9 在本视角下复核后无新增可复现真问题，如实记 0，不把误报硬标真问题）。

---

## D1 代码质量（3 真 / 2 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `jni.rs:1471-1482` — AI 回合内**任意** cell 点击（空格/敌方子/不可动子）都先 `set_pending` 再 `ai_force_due`，无 `can_flip`/`can_move` 合法性门；无效点击也把 500ms 节奏砍到下一 tick。ROUND_24/69 只记"覆盖写"与"催办取舍"，未记合法性门缺失 — `if ai_turn { ... set_pending(Some(cell)); ai_force_due(); }` | P3 | 真问题 |
| D1-02 | `asset.rs:120` / `:138` / `:699-709` — `FX_PENDING` 只有 cell、无时间戳，`ui_anim` 320ms 超时只作用于其余四路 FX；pending 若无法兑现（AI `ai_pick=None`）选中框永久亮，与其他反馈寿命不对称 — `FX_PENDING.store(...)` / 框色无 `ui_anim` 门 | P3 | 真问题 |
| D1-03 | `e2e_touch_check.sh:33,40,42,44` — 除 ROUND_24 D2-08 已记的启动/重进 `sleep 4` 外，tap 后仍有 4 处固定等待（2/1/1/1.5s）未改轮询，慢设备假 FAIL；前轮修漏 4 点 — `sleep 2` / `sleep 1` / `sleep 1.5` | P3 | 真问题 |
| D1-04 | 怀疑 `jni.rs:1479` OnTouch 与 `jni.rs:953` OnTimer 双线程写 `pending_cell` 需额外同步 — 撤回：两者同为 Java UI 线程且都经 `GAME` 锁，ROUND_69 D1-05/D1-06 已裁定无竞态 | — | 撤回误报 |
| D1-05 | 怀疑 `asset.rs:169` `now.saturating_sub(t)` 会 u64 回绕溢出 — 撤回：`saturating_sub` 饱和到 0，无溢出；墙钟问题归 ROUND_69 D1-03 | — | 撤回误报 |
| D1-06 | `jni.rs:663` OnCreate 清 selected 不清 pending（同屏重建残留）— 归 ROUND_69 D1-01 主域 | — | 跨域重复 |
| D1-07 | `jni.rs:1244/1457` 悔棋出口不清 pending — 归 ROUND_69 D1-02 主域 | — | 跨域重复 |
| D1-08 | `jni.rs:173-175` + `asset.rs:167-168` 非单调墙钟 — 归 ROUND_69 D1-03 主域 | — | 跨域重复 |
| D1-09 | `jni.rs:604-634` board_snapshot 三次独立锁撕裂 — 归 ROUND_24 D1-01 主域 | — | 跨域重复 |
| D1-10 | `ui.rs:124-126` `set_pending` 覆盖写、连点只留最后 cell — 归 ROUND_24 D5-04 主域 | — | 跨域重复 |

## D2 工具链门禁（3 真 / 2 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `e2e_touch_check.sh:12,34-36` 全脚本以 `jq.*` 属性为判据且无 Android 17 真机无属性分支，但 `game_dev_pipeline.sh:138` 把它无条件挂作 G5 出口 → 真机路线 G5 必 FAIL；前轮只记 `prop()` 无 `adb_ensure`，未记整脚本缺真机分支 — `prop(){ $A shell getprop "$1" ... }` | **P2** | 真问题 |
| D2-02 | `e2e_touch_check.sh:49-50` 只把 screencap 落盘并 echo 路径，脚本内无像素判据（非黑比/棋子数/色彩数），G5 只验属性 →"截图人工核对"实际无人核对也不阻断 — `> /tmp/e2e_mingqi.png` + `echo 截图` | P3 | 真问题 |
| D2-03 | `jni.rs:1662-1684` 唯一节奏单测只覆盖纯函数 `ai_due_reached`；`drain_pending_player_cell`/`ai_force_due`/`apply_player_cell` 全在 `#[cfg(target_os="android")]` 内，桌面不编译 → 缓冲兑现链零单测。ROUND_69 D2-04 只撤回"quick 跳过节奏测试"，未记 android-only 盲区 — `#[cfg(target_os = "android")] mod android_impl` | P3 | 真问题 |
| D2-04 | 怀疑 `rust_all.sh:282` `wait_prop jq.move Move`（15×1s）被 500ms 延迟拖超时 — 撤回：15s 远大于 600ms（ROUND_69 D2-03 同型） | — | 撤回误报 |
| D2-05 | 怀疑 `rust_all.sh:274` 只接受 `1_0` 而设备默认 level=3 会假 FAIL — 撤回：:273 先点 `DIFF_BTNS_ORIG[0]`（新手布局）置 level=1，判据正确 | — | 撤回误报 |
| D2-06 | `rust_all.sh:279-282` 无 `jq.drain` 兑现判据 — 归 ROUND_69 D2-01 主域 | — | 跨域重复 |
| D2-07 | `e2e_touch_check.sh:29-57` 全文无 pending/连点判据 — 归 ROUND_24 D2-05 主域 | — | 跨域重复 |
| D2-08 | `game_dev_pipeline.sh:74` G1 用 `--quick` — 归 ROUND_24 D2-06 主域 | — | 跨域重复 |
| D2-09 | `game_dev_pipeline.sh:152-158` G6 只验 BRIEF 不验台账 — 归 ROUND_24 D2-07 主域 | — | 跨域重复 |
| D2-10 | `rust_all.sh:337-339` 钩子写 `fail` 也算 PASS — 归 ROUND_24 D2-01 主域 | — | 跨域重复 |

## D3 文档一致性（3 真 / 2 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `GAME_DEV_GUIDELINE.md:38-39` + `SPEC_BUSINESS.md:139` 明定"悔棋**连续 pop 到 turn==BLUE**（撤销 AI 应着 + 玩家走子）"，但 Rust `ui.rs:233-245 undo_with_rp` 只 pop 一次；功能上因 AI 步不 push_undo 而等价，规范未记录这一实现差异，后续按规范"补循环"反而会退太多 — `连续 pop 到 turn==BLUE` / `if let Some(snap) = self.undo_stack.pop()` | P3 | 真问题 |
| D3-02 | `CODE_STYLE.md:1-179` 全文无 pending/缓冲/连点/动画窗口条款（唯一 `pending` 命中是 :105 的跨线程计数器），节奏类问题无防复发规范，只能靠逐轮审计撞见 — `grep -cE 'pending|缓冲|连点|节奏' = 1` | P3 | 真问题 |
| D3-03 | `jni.rs:186-188` 注释只写"取消等待、下一 tick 应着"，未落"连点越密 AI 越早落子、320ms 动画越可能不可见"的取舍契约；父会话虽在 ROUND_69 D9-04 判定为既定取舍，但 SPEC/GUIDELINE 均无对应文字 — `下一 OnTimer tick（≤100ms）立即应着` | P3 | 真问题 |
| D3-04 | 怀疑 `jni.rs:11` "500ms ≈ 5 tick" 与 OnTimer 100ms 不符 — 撤回：5×100=500，注释正确 | — | 撤回误报 |
| D3-05 | 怀疑 `EXPERIENCE_LOG.md` 未记 pending 契约（ROUND_69 D3-01 视角） — 撤回：实读 `:7690-7712` 已完整记载 6 条不变量 + 真机连点实证，非缺项 | — | 撤回误报 |
| D3-06 | `SPEC_HUMAN_PLAY.md:271-276` §9.4 无 500ms/催办/缓冲 — 归 ROUND_24 D3-03 主域 | — | 跨域重复 |
| D3-07 | `asset.rs:160` 注释 260ms vs `:170 WINDOW_MS=320` — 归 ROUND_24 D4-05 主域 | — | 跨域重复 |
| D3-08 | `jni.rs:1679` 测试注释仍写 260ms — 归 ROUND_69 D3-07 主域 | — | 跨域重复 |
| D3-09 | `INDEX_FORWARD.md:28` 规模数字漂移 — 归 ROUND_24 D3-01 主域 | — | 跨域重复 |
| D3-10 | `dist/MANIFEST.md:2` 生成日 2026-11-17 vs :19-26 后补录 — 归 ROUND_11 D6-08 主域 | — | 跨域重复 |

## D4 渲染 GL（2 真 / 2 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `asset.rs:645-695` 四路 FX 环各自重复同一套 8 行 `fill`（仅 color/pad/edge 不同），新增第 5 路 pending 框在 `:701-708` 又抄一份；三处口径漂移风险高于 ROUND_69 D4-02 所记的"同帧叠加" — 四处 `let e = ...; t.fill(ex0, ...)` + `:704 let glow = [80,230,255,200]` | P3 | 真问题 |
| D4-02 | `asset.rs:700` 选中框与 pending 框共用同一青色 `[80,230,255,200]`，AI 回合缓冲点击时旧 `selected` 框仍在，玩家无法区分"我已选中待走"与"我已排队待兑现" — `(ui_sel()==Some(cell) || ui_pending()==Some(cell))` 单一 glow | P3 | 真问题 |
| D4-03 | 怀疑 `:699-709` pending 框画在棋子下方会被盖住 — 撤回：绘制在 `:710 is_empty→continue` 之前且 pad=4 为外圈（ROUND_69 D4-05 同型） | — | 撤回误报 |
| D4-04 | 怀疑 `asset.rs:172` `dt as f32 / WINDOW_MS as f32` 除零 — 撤回：`WINDOW_MS=320` 编译期常量非零（ROUND_69 D4-04） | — | 撤回误报 |
| D4-05 | `asset.rs:170` 320ms 窗口 vs `wgpu_thread.rs:300` 400ms 帧间隔 — 归 ROUND_69 D4-01 主域 | — | 跨域重复 |
| D4-06 | `asset.rs:127-141` 逐条 Relaxed store 撕裂 — 归 ROUND_69 D1-04 主域 | — | 跨域重复 |
| D4-07 | `asset.rs:700` 空格 pending 不画框 — 归 ROUND_24 D4-04 主域 | — | 跨域重复 |
| D4-08 | `wgpu_thread.rs:209-229` cached_size 永不刷新 — 归 ROUND_24 D4-01 主域 | — | 跨域重复 |
| D4-09 | `render/gles.rs:21-30` button_hit 不走 ViewTransform — 归 ROUND_24 D4-03 主域 | — | 跨域重复 |
| D4-10 | `render/gpu.rs:374` quads 空直接 None — 归 ROUND_24 D4-06 主域 | — | 跨域重复 |

## D5 事件规则（2 真 / 3 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `jni.rs:1479` 写入 `pending_cell` 时无 `cell < board::N_CELLS` 防御（现靠 `view_to_cell` 隐式保证），而 `apply_player_cell:849` 直接索引 `st.cells[cell]`；未来任何新写入方（钩子/BT/测试）传越界值会在 JNI 线程 panic 被 `jni_guard` 吞成 0 — `set_pending(Some(cell))` / `!g.state.cells[cell].revealed` | P3 | 真问题 |
| D5-02 | `jni.rs:884-919` 直接 OnTouch 走子失败路径（`:891 !can_move` / `:910 Err`）既不写诊断属性也不清 pending；若本次点击来自 `drain`（已消费），失败后 `jq.move` 保持 NONE、无"缓冲已执行但被规则拒"的可观测信号。ROUND_69 D5-07 只记 drain 忽略返回值，未记直触侧对称缺口 — `return (false, None, false)` / `Err(_) => (false, None, false)` | P3 | 真问题 |
| D5-03 | 怀疑终局 drain 会改棋盘 — 撤回：`can_flip:428` 与 `move_legal:132` 双 `stage==Play` 门（ROUND_69 D5-01 的下一步守卫仍在） | — | 撤回误报 |
| D5-04 | 怀疑两人热座下 drain 误执行输入 — 撤回：`ai_turn` 由 `vs_ai` 守卫，热座不写 pending（ROUND_69 D9-03） | — | 撤回误报 |
| D5-05 | 怀疑存在 `set_pending(None)` 清空调用点 — 撤回：全仓仅 `:1479 set_pending(Some(cell))` 一处写入 | — | 撤回误报 |
| D5-06 | `jni.rs:946-953` 终局仍 drain — 归 ROUND_69 D5-01 主域 | — | 跨域重复 |
| D5-07 | `rules.rs:411-423` `can_select_for_touch` 无 stage 门 — 归 ROUND_69 D5-02 主域 | — | 跨域重复 |
| D5-08 | `jni.rs:788-792,947` `run_ai_reply(force)` 的 force 恒 false — 归 ROUND_69 D5-03 主域 | — | 跨域重复 |
| D5-09 | `jni.rs:938-942` drain 吞 `apply_player_cell` 返回值 — 归 ROUND_25 D1-05 / ROUND_69 D5-07 主域 | — | 跨域重复 |
| D5-10 | `jni.rs:190-192` 催办早于 320ms 动画 — 归 ROUND_24 D5-05 主域 | — | 跨域重复 |

## D6 交付物包管理（1 真 / 1 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `dist/MANIFEST.md:25-26` 设备对账基准只比 APK 内 so 的 md5，真机实证段只列走子/悔棋/终局/重进；本视角改动的 pending/drain/催办没有行为基准，改缓冲逻辑后哈希一致仍可静默退化 — `以本 APK 内 so 为基准比对设备装机 so` | P3 | 真问题 |
| D6-02 | 怀疑 `rebuild_rust_apk.sh:78-81` zipalign 回退 rc 未判致假绿 — 撤回：ROUND_10 W-03 已逐分支裁定 `rm -f`(:70) + `[ -f ]`(:81) 足够，本轮无新证据，不翻案 | — | 撤回误报 |
| D6-03 | `dist/MANIFEST.md:17` 64 位 so 基准仍指 C 参考树且无 md5 — 归 ROUND_24 D6-01 主域 | — | 跨域重复 |
| D6-04 | `rebuild_rust_apk.sh:97` 验签只要求任一 scheme true — 归 ROUND_54 D2-03 / ROUND_58 D2-03 主域 | — | 跨域重复 |
| D6-05 | `rebuild_rust_apk.sh:82-86` STORE 校验只查 `.so|.arsc` — 归 ROUND_69 D6-06 主域 | — | 跨域重复 |
| D6-06 | `hash_baseline_consistency_check.py:66-80` 只核两处 APK — 归 ROUND_24 D6-04 主域 | — | 跨域重复 |
| D6-07 | `build_phases.sh:89-108` refs 注入 vs 全量口径分叉 — 归 ROUND_24 D6-03 主域 | — | 跨域重复 |
| D6-08 | `dist/MANIFEST.md:22` APK md5 与 INDEX 一致为反证锚点 — 归 ROUND_69 D6-03 主域 | — | 跨域重复 |
| D6-09 | `rebuild_rust_apk.sh:107-108` 设备 IP 10.0.182.152 硬编码 — 归 ROUND_69 D6-05 主域 | — | 跨域重复 |
| D6-10 | 怀疑交付 APK 未含最新 pending 逻辑 — 撤回：`db145cfc` 提交结论 + G4 三处哈希一致反证（ROUND_69 D6-01 同型） | — | 撤回误报 |

## D7 翻译忠实度（1 真 / 1 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `ui.rs:66` 称 pending "**不清空、不丢弃**"，紧邻 `:68` 又称"**任何屏态切换都经 set_screen() 清空**"；两条语义相邻但未界定"不清空"仅指 AI 等待期 vs "清空"指屏态切换，读者易误判兑现边界。ROUND_69 D7-01 只记"未标自主设计"，未记注释内部张力 — `不清空、不丢弃` / `任何屏态切换都经 set_screen() 清空` | P3 | 真问题 |
| D7-02 | 怀疑 Rust pending 机制应逐字节复刻 C 参考函数 — 撤回：C 树无对应实现，属正向自主 UX（ROUND_69 D7-03） | — | 撤回误报 |
| D7-03 | `jni.rs:186-192` 自主 UX 以"原版行为对齐"语气写入经验库 — 归 ROUND_69 D7-01 主域 | — | 跨域重复 |
| D7-04 | `ui_state.h:75-77` C 动画开关无 Rust 对应 — 归 ROUND_69 D7-02 主域 | — | 跨域重复 |
| D7-05 | `SPEC_HUMAN_PLAY.md:271-276` §9.4 缺口 — 归 ROUND_24 D3-03 主域 | — | 跨域重复 |
| D7-06 | `SPEC_HUMAN_PLAY.md:358-359` §13 追溯矩阵 — 归 ROUND_24 D7-01 主域 | — | 跨域重复 |
| D7-07 | `SPEC_BUSINESS.md:68` 同归归属 — 归 ROUND_24 D7-02 主域 | — | 跨域重复 |
| D7-08 | `SPEC_HUMAN_PLAY.md:209` 复盘强制翻开 — 归 ROUND_24 D7-03 主域 | — | 跨域重复 |
| D7-09 | `rules.rs:404-416` 暗棋选中双语义 — 归 ROUND_24 D9-05 主域 | — | 跨域重复 |
| D7-10 | `gametest.rs:11-16` `ai_step(_me)` 参数漂移 — 归 ROUND_24 D7-04 主域 | — | 跨域重复 |

## D8 git 卫生与规范（1 真 / 3 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `ROUND_ANGLES.md:17` 与 `:30` 把同一视角"输入缓冲与交互节奏（pending_cell/连点/动画窗口/兑现）"同时分配给 44 与 69 两轮，`ROUND_69.md:5` 已落盘 → 双轮并行重复劳动；缺少"轮次↔视角"唯一性门禁 — `| 44 | 输入缓冲与交互节奏` / `| 69 | 输入缓冲与交互节奏` | P3 | 真问题 |
| D8-02 | 怀疑本轮 `ROUND_44.md` 未提交属卫生缺陷 — 撤回：子代理指令明禁 `git add`/`commit`（ROUND_69 D8-01 同型） | — | 撤回误报 |
| D8-03 | 怀疑 `ROUND_ANGLES.md`/`SUBAGENT_INSTRUCTIONS.md` untracked 应入库 — 撤回：父会话下发指令文件，非本代理职责（ROUND_43 D8-06） | — | 撤回误报 |
| D8-04 | 怀疑并发轮次落盘导致 HEAD 漂移、行号失效 — 撤回：本轮起止 HEAD 均为 `db145cfc`，逐行 `sed -n` 复核引用行号有效 | — | 撤回误报 |
| D8-05 | `.git/hooks/pre-commit` 只校验三处哈希 — 归 ROUND_24 D8-01 主域 | — | 跨域重复 |
| D8-06 | `install_hooks.sh` clone 后需手动安装 — 归 ROUND_24 D8-02 主域 | — | 跨域重复 |
| D8-07 | `FIX_QUEUE.md` 29 处"待修"长期未清 — 归 ROUND_39 D8-08 主域 | — | 跨域重复 |
| D8-08 | `adversarial_audit_pipeline.sh:77-79` `verify_round` 只查三锚点 — 归 ROUND_02 D2-09 主域 | — | 跨域重复 |
| D8-09 | `game_dev_pipeline.sh:122` 哈希一致性不覆盖行为改动 — 归 ROUND_69 D8-10 主域 | — | 跨域重复 |
| D8-10 | 大量 `ROUND_*.md` untracked，误 `git add -A` 风险 — 归 ROUND_38 D8-01 主域 | — | 跨域重复 |

## D9 正向业务对齐（0 真 / 2 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D9-01 | 疑 AI 回合缓冲使明棋连点走子被拆成跨回合两步 — 撤回：明棋连点覆盖归 ROUND_24 D5-04，两步态机是既有设计而非本视角新增，不重复计 | — | 撤回误报 |
| D9-02 | 疑缓冲输入在两人热座误执行 — 撤回：`ai_turn` 由 `vs_ai` 守卫（ROUND_69 D9-03 同型） | — | 撤回误报 |
| D9-03 | `jni.rs:922-926` `can_sel` 无 stage 门（终局选中框）— 归 ROUND_69 D5-02 主域 | — | 跨域重复 |
| D9-04 | `jni.rs:870,904` + `ui.rs:252-256` 重开不清 AI due — 归 ROUND_69 D9-01 主域 | — | 跨域重复 |
| D9-05 | `jni.rs:764-767` OnPause 不清 pending/due — 归 ROUND_69 D9-02 主域 | — | 跨域重复 |
| D9-06 | `jni.rs:1481` queued 属性格式与严格判据冲突 — 归 ROUND_69 D10-01 主域 | — | 跨域重复 |
| D9-07 | `ui.rs:191-198` newgame_confirm 死代码 — 归 ROUND_24 D9-01 主域 | — | 跨域重复 |
| D9-08 | `ui.rs:182-186` difficulty_select 重置 cfg — 归 ROUND_24 D9-04 主域 | — | 跨域重复 |
| D9-09 | `jni.rs:1275-1282` 版本硬编码 1.6.8 — 归 ROUND_24 D9-03 主域 | — | 跨域重复 |
| D9-10 | `jni.rs:937-943` 兑现无结果反馈（UX 面）— 归 ROUND_69 D5-07 主域 | — | 跨域重复 |

## D10 真机与设备侧（2 真 / 1 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `rust_all.sh:296-298` 重开后交互判据用 `grep -qE '^cell[0-9]+$'`，不兼容 `jni.rs:1481` 的 `cellN(queued,ai_catchup)`；ROUND_69 D10-01 只修 `e2e_touch_check.sh:35` 一个消费点，本处为**另一脚本同类假 FAIL**（AI 窗口内重开后才可能命中） — `echo "$TC" \| grep -qE '^cell[0-9]+$'` | P3 | 真问题 |
| D10-02 | `e2e_touch_check.sh:31` 只清 `jq.move`/`jq.touch`，不清 `jq.drain`/`jq.touch_screen`；上一轮 queued 残留会让本轮"单击即翻"读到旧兑现/旧屏态属性，属跨轮判据污染（ROUND_24 D10-01 只提 hook `_res`） — `setprop jq.move NONE; setprop jq.touch NONE` | P3 | 真问题 |
| D10-03 | 怀疑 `jq.touch` 的 queued 后缀污染 `jq.move` 判据 — 撤回：两属性由不同代码路径独立写（ROUND_69 D10-02） | — | 撤回误报 |
| D10-04 | `e2e_touch_check.sh:35` 严格 `cell0` 断言 — 归 ROUND_69 D10-01 主域 | — | 跨域重复 |
| D10-05 | `e2e_touch_check.sh:12` `prop()` 无 `adb_ensure` — 归 ROUND_24 D10-03 主域 | — | 跨域重复 |
| D10-06 | `e2e_touch_check.sh:27,55` 固定 `sleep 4` — 归 ROUND_24 D2-08 主域 | — | 跨域重复 |
| D10-07 | `e2e_touch_check.sh:32` 坐标特化 900×1600 — 归 ROUND_24 D10-04 主域 | — | 跨域重复 |
| D10-08 | `rust_all.sh:173-177` `wait_prop` 15×1s 无总超时 — 归 ROUND_24 D10-05 主域 | — | 跨域重复 |
| D10-09 | `rust_all.sh:358` 真机路线清 hook 文件不清 `_res` — 归 ROUND_24 D10-01 主域 | — | 跨域重复 |
| D10-10 | `jni.rs:940` `jq.drain` 只写不判 — 归 ROUND_42 D1-05 主域 | — | 跨域重复 |

---

## 核验结论（对主视角关键问题的逐条回答）

1. **AI 回合内点击是否真"永不丢弃"？** —— 部分成立。`set_pending` 确实不再 `return 1`，但 (a) `Option` 覆盖导致连点只留最后一下（ROUND_24 D5-04），(b) 无合法性门使无效点击也催办 AI（D1-01），(c) `drain` 吞返回值使失败兑现无痕（ROUND_25 D1-05）。"永不丢弃"应改述为"只延后最后一次、且不保证成功"。
2. **催办节奏是否破坏动画窗口？** —— 是，但属父会话 ROUND_69 D9-04 已裁定的既定取舍；本轮仅补文档契约缺口（D3-03）与断言门槛缺口（ROUND_69 D2-02），不重复报为新的代码缺陷。
3. **pending 反馈何时消失？** —— 选中框（sel/pending 共用青框）无 320ms 超时，与其他四路 FX 不对称（D1-02）；且两者同色造成状态歧义（D4-02）。
4. **设备判据能否看见兑现链？** —— 不能。`jq.drain` 只写不判（ROUND_42 D1-05），`rust_all.sh` 不校验 drain（ROUND_69 D2-01），E2E 严格 `cellN` 断言不兼容 queued 格式（ROUND_69 D10-01 + 本轮 D10-01 第二消费点），且 E2E 无 Android 17 无属性分支却挂在 G5 出口（D2-01）。
5. **规格/规范是否覆盖输入缓冲？** —— 否。`SPEC_HUMAN_PLAY §9.4`（ROUND_24 D3-03）、`CODE_STYLE`（D3-02）、悔棋契约的 Rust 等价口径（D3-01）均缺项，EXPERIENCE_LOG 虽已记载（D3-05 撤回），但那是经验库不是规格。
6. **同视角并发是否造成重复劳动？** —— 是。`ROUND_ANGLES.md` 把同一视角分配给 44 与 69 两轮（D8-01）；本轮大量跨域重复即直接后果，已如实标注而非硬凑真问题。

## Top P0

本轮无 P0（静态审计，无崩溃/数据丢失级实测证据）。
优先修复（按影响面）：**P2 — D2-01**（E2E 无真机分支却作 G5 出口，真机路线恒 FAIL）；其后为 D1-01（无效点击催办）、D1-02（pending 框无超时）、D2-03（缓冲链零单测）、D10-01（第二属性格式消费点）。

---

候选总数=100，真问题=18/撤回=19/跨域重复=63/未开域=0。
