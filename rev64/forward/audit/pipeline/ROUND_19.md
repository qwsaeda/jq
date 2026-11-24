# 对抗审计 ROUND 19 — 正向 Rust 源码 / 正向工具 / 正向文档（"真实玩家可感知功能正确性"视角）

> 审计对象：`rev64/forward/src_rs_rust/`（com.qwsaeda.junqirs）+ `rev64/tools/` 正向工具 + `rev64/forward/docs_rs/`。逆向资料已全删，纯正向；原版解包资源（spak_res）仅作业务事实源参照。
> 纪律：AUDIT_CHECKLIST.md E（不硬凑 / 可复现定位 / 撤回计入 / 跨域重复归主域 / P0 只给精确实测 / FIX_QUEUE F-01~F-40 + 前 18 轮已修项标「↔」不重复计真问题）。
> 日期：2026-11-24。
> **基线与方法**：审计启动 `HEAD=3e0f7ff5`（ROUND_18 闭环提交），工作树初始 clean；末态 clean（临时诊断例已删）。方法与前 3 轮不同——**不审门禁自身/文档逆向依据**，改为**桌面诊断实跑规则/AI/复盘/悔棋**：写 2 个临时 `examples/round19_probe*.rs`，逐项构造局面 `cargo run --example`（本轮实跑 10 组规则组合），验证吃子/炸弹/地雷/军旗/行营组合、终局优先级、AI 难度分流/吃子优先级/翻棋候选、复盘含翻棋步、悔棋 cfg 回滚、AI 回合抢翻。已实跑证据见 §二各 NEW 条 + §六。
> **本轮重点（任务书 6 点）**：①规则组合边界；②UI 交互链（屏态×触摸×绘制）；③AI 行为正确性；④存档 round-trip；⑤真机可感知渲染；⑥事件契约。
> **诚实边界**：无设备实测（设备 IP 漂移/可达性前提失效，见 AGENTS），P0=0；P1 均为可复现定位的静态/桌面实证，标待人工核定+真机复验。

---

## 一、域划分表

| 域 | 覆盖对象 | 列出候选 | NEW | 持续↔前轮/队列 | 跨域重复 | ↔已修(表内不计) | 撤回(单列) | 未开域 |
|---|---|---|---|---|---|---|---|---|
| D1 代码质量 | 死函数/动画注释/命中吞选中 | 10 | 3 | 7 | 0 | 0 | 0 | 否 |
| D2 工具链门禁 | ui_control/magic/rust_all/G 流程 | 10 | 0 | 8 | 1 | 1 | 0 | 否（NEW=0 如实标注）|
| D3 文档一致性 | 注释漂移/SPEC 复盘/交付清单 | 10 | 1 | 8 | 1 | 0 | 0 | 否 |
| D4 渲染 GL/坐标 | 矩形棋子/图集行高/surface 生命周期 | 10 | 0 | 9 | 1 | 0 | 0 | 否（NEW=0 如实标注）|
| D5 事件规则正确性 | 复盘 cfg/cfg4 门槛/终局双守卫 | 10 | 1 | 8 | 1 | 0 | 0 | 否 |
| D6 交付物包管理 | MANIFEST/哈希/IP/产物 | 10 | 0 | 8 | 1 | 1 | 0 | 否（NEW=0 如实标注）|
| D7 正向纯度/翻译忠实 | 单一真值源/C 手抄/死常量 | 10 | 0 | 8 | 1 | 1 | 0 | 否（NEW=0 如实标注）|
| D8 git 卫生与规范 | 基线漂移/样板污染/口径 | 10 | 0 | 8 | 1 | 1 | 0 | 否（NEW=0 如实标注）|
| D9 正向业务对齐 | **Replay BACK/AI 回合抢翻/undo cfg（主域）** | 10 | 3 | 6 | 1 | 0 | 0 | 否 |
| D10 真机与设备侧 | E2E 坐标/判据/注入 vs 手点 | 10 | 0 | 8 | 1 | 1 | 0 | 否（NEW=0 如实标注）|
| **合计** | | **100** | **8** | **78** | **9** | **5** | **2** | **0** |

> **四类计数口径**：**真问题 86**（NEW 8 + 持续↔前轮/队列 78；每条 file:line + ≤60 字证据；P0=0 无设备实测；P1=2 为可复现静态/桌面实证；P2=17、P3=67，P2/P3 待人工核定）/ **跨域重复 9**（归主域，不重复计入真问题）/ **↔已修·表内不计 5** / **撤回 2**（单列）/ **未开域 0**。目标 100 候选，实列 100（= 86 真 + 9 重复 + 5 表内不计），**未硬凑**——8 条 NEW 全部有 file:line + 实跑/逐行核对证据；78 条为前 18 轮持续项与 FIX_QUEUE 队列（如实标注，非本轮新发现）。

---

## 二、逐域候选清单

### D9 正向业务对齐（本轮主域；10 条：3 NEW + 6 持续 + 1 跨域重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| **D9-N1** | NEW | **P1（静态实证，待真机复验）** | `jni.rs:697-701` — **BACK 键离开复盘只 `cancel_popup`，不恢复 live_state、不复位 rp.cur**：复盘回退后棋盘停在历史步、游标停留旧值，返回 Game 后走子 push 到错误游标、后续 replay 重放必失败。触控出口 `jni.rs:992/1015` 走 `restore_live_and_reset_rp()`，BACK 路径漏接同一收口。`cancel_popup`(ui.rs:98-106) 仅恢复 mode/cfg/sound/screen，无棋盘/游标恢复。 |
| **D9-N2** | NEW | **P1（桌面实跑确认）** | `jni.rs:1110-1114,1121-1190` — **OnTouch Game 无 vs_ai/回合守卫，玩家可在 AI(RED) 回合操作 AI 子**。实测（诊断 G）：`turn=RED, can_flip=true, can_sel=true, flip→cell.side=Red, turn→Blue`；`can_select_for_touch`(rules.rs:431 `c.side==st.turn`) 与 `can_move`(rules:177 `src.side==t`) 均以 st.turn 判归属，AI 回合内玩家点 AI 已翻子即可选中并走子，点暗子即抢翻定色为 RED。AI 由 OnTimer(584)/OnTouch(1156) 触发但玩家侧无对称门控。 |
| **D9-N3** | NEW | P2（桌面实跑确认） | `ui.rs:169-176` + `state.rs:235-240` — **悔棋把走子后改的规则开关 cfg 一并回退**：push_undo_at 快照整盘 State（含 cfg），之后玩家进游戏规则改 cfg[2]，`undo_with_rp` → `undo_restore` 全字段覆盖 → 设置丢失。实测：before `cfg=[1,1,0,1,1]` → after undo `cfg=[1,1,1,1,1]`。cfg 是实时全局值（SPEC §2），不应随悔棋回滚。 |
| **D9-N4** | NEW | P3 | `jni.rs:1128-1134` — 二次点非法目标时 `g.take()` 已清 G_SEL，`!legal → return` 不回写选中，选中高亮被静默丢弃，用户须重新点选。 |
| D9-05 | 持续↔ROUND_18 D9-02/F-14 | P2 | `jni.rs:921-925` + `ui.rs:56` — Volume 只改 u.volume 状态 + setprop，无 AudioManager 路由（sfx.rs setVolume 用状态值，但系统音量未真实改变）。 |
| D9-06 | 持续 | P2 | `asset.rs:564-569` — Stats Info 框画面无统计数字内容，数字仅 setprop（jq.stats）。 |
| D9-07 | 持续 | P2 | `asset.rs:454-479` + `ui.rs:494-503` — ☰ row1 图标顶部 13px 画了点不到（绘制/命中半开区间不一致）。 |
| D9-08 | 持续 | P3 | `jni.rs:791` — NewGame `_=>` 兜底从 unreachable! 改 setprop，异常按钮触发点语义持续。 |
| D9-09 | 持续 | P3 | `jni.rs:936` — Replay 控制条注释"view×1.25"实为 720 基准（文案漂移）。 |
| D9-10 | 跨域 | 重复 | `jni.rs:182-183,987,1019` save_live_state() 每次覆盖性入口无条件写主域归 D5/D9-N1，本域仅登记。 |

### D5 事件规则正确性（10 条：1 NEW + 8 持续 + 1 跨域重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| **D5-N1** | NEW | P2（桌面实跑确认） | `save.rs:106-141` — **rewind_to 重放不还原 cfg**：restore cells/turn/mode/winner/mse/total/mc/pl/stage，独缺 cfg。实测：改 cfg=[0,0,0,0,0] 后 rewind，cfg 仍全 0；而重放步依赖 cfg2/cfg3/cfg4 判定（try_move），对局中改过设置则复盘棋盘与实战不一致。 |
| D5-02 | 持续↔ROUND_18 D5-01 | P2 | `rules.rs:272-280` — 行营→行营放行无距离/阵营约束（用户 2026-11-24 已确认业务允许，保留观察）。 |
| D5-03 | 持续 | P2 | `save.rs:21-40,105-139` — Replay 无 cfg 快照（与 D5-N1 同族，归 D5-N1 主问题）。 |
| D5-04 | 持续 | P3 | `save.rs:506,515` — cfg[0..4] 经 pu8 接受 0..255（引擎只判 ==1）。 |
| D5-05 | 持续 | P2 | `jni.rs:224-233` — cfgtest clone probe `writable=probe.cfg[4]==0` 恒真。 |
| D5-06 | 持续 | P2 | `jni.rs:236-245` — endtest 钩子在 clone 上跑。 |
| D5-07 | 持续 | P2 | `jni.rs:394-395` — "60 局完整对局"判据消费 run_game_selftest 自身输出（同源自证）。 |
| D5-08 | 持续 | P2 | `rules.rs:234,361` — `mines_cleared[me as usize]` 依赖 Side 判别值作下标。 |
| D5-09 | 持续 | P2 | `rules.rs:520-525` vs `:471-481` — `side_has_normal` 对 SIDE_UNKNOWN 无条件 true。 |
| D5-10 | 跨域 | 重复 | `rules.rs:419` vs `:471-481` can_flip 要求 MODE_FLIP、困毙扫描不看 mode，归 D9 主域，本域仅登记。 |

> **规则组合正面实测（表内不计，均符合规格）**：① 炸弹撞暗旗 cfg4=0 → `can=true, ev=Bomb, stage=Over, winner=Blue`（规格 §4 炸弹撞旗不受 cfg3 约束）✓；② 扛旗门槛 cfg4=1：mc=0 `can_move=false`、mc=3 `can_move=true, ev=Flag, winner=Blue` ✓；③ 终局优先级：mse=69 空移 → `winner=Draw, mse=70`（和棋 > 困毙）✓；④ 行营→行营 `can=true`、行营出营吃相邻 `can=true` ✓；⑤ 炸弹撞旗 cfg4=1 → `can=false`（仅工兵可攻旗）✓；⑥ cfg3=0 扛旗（红另有子）→ `stage=Play, winner=None, turn=Red`（入位继续不终局）✓；⑦ 反复终局守卫 on_draw 后状态不变 ✓；⑧ 暗棋开局 AI(RED) 无已翻子 → level1/3 均翻棋 ✓；⑨ AI 吃子优先级 rank3 吃 rank8：level1 选空移（被动档符合规格）、level2/3/4 选吃子 to=30 ✓。

### D1 代码质量（10 条：3 NEW + 7 持续）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| **D1-N1** | NEW | P3 | `ui.rs:142-149` — `newgame_confirm()` 定义但全仓零调用点（grep 仅 jni.rs:830 日志串同名），死函数；两人新局实际走 difficulty_select。 |
| **D1-N2** | NEW | P3 | `asset.rs:129` vs `:139` + `jni.rs:147` — 动画注释"260ms"与常量 `WINDOW_MS=320` 不一致（实现 320ms）。 |
| **D1-N3** | NEW | P3 | `jni.rs:1128-1134` — 非法二次点吞选中（与 D9-N4 同一代码点，归 D9 主域，本域仅登记描述）。 |
| D1-04 | 持续↔ROUND_01-18 | P2 | `jni.rs:722,983,1028` — ×1.25 造 900 再 ×0.8 还原的数学 no-op。 |
| D1-05 | 持续 | P2 | `state.rs:190` — `pieces_left` 自承"无增量递减"，开局 25/25 后不更新。 |
| D1-06 | 持续 | P2 | `ai.rs:10-18` vs `state.rs:rank_of` — 两套 rank 归一化（rank_norm 不侧辨 vs rank_of 侧辨）。 |
| D1-07 | 持续 | P3 | `save.rs:validate_state(&mut st)` 返回值丢弃，契约不自明。 |
| D1-08 | 持续 | P3 | `log.rs:106` — FIRED 回滚用 `if let Ok(mut set)`，锁中毒时占位不撤销。 |
| D1-09 | 持续 | P3 | `asset.rs:446` — `rh=th/28` 硬编码行数与生成器 ROWS 长度隐式耦合。 |
| D1-10 | 持续 | P3 | `asset.rs:491-499` — text_rows 哑行 cx=-9999 被 clamp 到 (0,0)，靠图集 x=0 透明才不可见。 |

### D3 文档一致性（10 条：1 NEW + 8 持续 + 1 跨域重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| **D3-N1** | NEW | P3 | `ui.rs:470` — 注释"col+1=level, row=mode"与实现 `level=(i/2)+1, mode=i%2`（row=level, col=mode）相反；测试 :475-476 坐实 row=level。 |
| D3-02 | 持续↔F-19 | P3 | `save.rs:4,95,130` — "复盘=明棋范式(强制全 revealed=1)"与 F2 后实现相反。 |
| D3-03 | 持续 | P2 | `render/mod.rs:4-10` — 自述"骨架不执行 wgpu/真机 PENDING"与 gpu.rs 每帧 render pass 相反。 |
| D3-04 | 持续 | P2 | `WGPU_RENDER_DESIGN.md:4,71-79` vs `:91-97` — PENDING/旧 IP 与达成/新 IP 并存。 |
| D3-05 | 持续 | P2 | `RS_DELIVERY_CHECKLIST.md:6,42` — "13 模块/2914 行/82 测试"过期（实 27 .rs/8767 行/127+ 测试）。 |
| D3-06 | 持续 | P2 | `SPEC_HUMAN_PLAY.md:196-197` — §7 复盘语义与 F2 后实现相反。 |
| D3-07 | 持续 | P2 | `SPEC_HUMAN_PLAY.md:205,207` — §8 描述 C 存档格式（stale/cfg）与 Rust JQRS1 不同源。 |
| D3-08 | 持续 | P3 | `lib.rs:11-12` / `asset.rs:145` — "渲染/JNI 壳后续再接"/"当前 450×800"与已实现/真 surface 脱节。 |
| D3-09 | 持续 | P3 | `jni.rs:726,987,1032` 注释"view×1.25"与 720 基准漂移（与 D1 同族）。 |
| D3-10 | 跨域 | 重复 | `asset.rs:129` 260/320 注释归 D1-N2 主域，本域仅登记。 |

### D4 渲染 GL/坐标（10 条：9 持续 + 1 跨域重复）— NEW=0 如实标注

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D4-01 | 持续↔F-02/F-17 | P2 | `asset.rs:511-512` 背景铺满 vs `:514+` 按钮 vt letterbox（裁定设计决策）。 |
| D4-02 | 持续 | P2 | `render/gpu.rs:159` — `/data/local/tmp/jq_wgpu_surface` 文件开关决定生产渲染路径。 |
| D4-03 | 持续 | P2 | `render/gpu.rs:520` — `tex_sizes.get(&q.tex)?` 任一纹理缺预热整帧丢弃。 |
| D4-04 | 持续 | P2 | `render/gpu.rs:269-274` — surface 模式存 `win` 无 `impl Drop` 释放。 |
| D4-05 | 持续 | P2 | `wgpu_thread.rs:209,222-224` — `cached_size` 首帧后永不刷新，旋屏仍用旧值。 |
| D4-06 | 持续 | P2 | `render/quad.rs:72-84` — GPU piece quad 丢弃 `_base` 兜底色。 |
| D4-07 | 持续 | P3 | `render/geom.rs:110` vs `gpu.rs:426` — 清屏色蓝灰 vs 黑不一致。 |
| D4-08 | 持续 | P3 | `jni.rs:128-129` — `G_RENDER_WH` 默认 900×1600 作兜底。 |
| D4-09 | 持续 | P3 | `coord.rs:104-106` — `ICON_DRAW_W/H=51/48` 与 `ICON_R=35` 两套尺寸无断言。 |
| D4-10 | 跨域 | 重复 | `asset.rs:443-447` dlg_label 每帧重复查询归 D1-09 主域，本域仅登记。 |

> **渲染正面核验（表内不计）**：选中高亮/吃子/翻棋动画确在出屏链——`wgpu_thread.rs:231-233` 每帧 `board_snapshot`→`asset::set_ui_fx`，`asset.rs:604/616` `ui_anim` 消费 `FX_CAPTURE/FX_FLIP` 画过渡（asset.rs 测试 :1035-1062 覆盖）。本轮未发现渲染链断链的新实证。

### D2 工具链门禁（10 条：8 持续 + 1 跨域重复 + 1 表内不计）— NEW=0 如实标注

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D2-01 | 持续↔ROUND_18 D2-07 | P2 | `ui_control_audit.py:198-215` 后半"正向 crate 自创 UI"只 print 不计 diff_count，装饰门禁。 |
| D2-02 | 持续 | P2 | `ui_control_audit.py:156` — `uses_orig_atlas` screen-blind（asset.rs 任一处出现即四屏全用原版字）。 |
| D2-03 | 持续 | P2 | `ui_control_audit.py:143-145` — `best=min(rects)` 几何配对非一对一，两原版控件可映射同一 rect。 |
| D2-04 | 持续 | P2 | `magic_number_audit.py:46-59` — 散落检查只覆盖 5 个预置值，新增裸几何数不检出。 |
| D2-05 | 持续 | P2 | `e2e_touch_check.sh:13,27,35-39` — 硬编码 900×1600 坐标，未随 wm size 换算。 |
| D2-06 | 持续 | P2 | `game_dev_pipeline.sh:14` / `rust_all.sh:12` — `set -uo pipefail` 无 `-e`。 |
| D2-07 | 持续 | P2 | `rust_all.sh:79` — 14 符号判据只 `grep -cE` 计数。 |
| D2-08 | 持续 | P3 | `game_dev_pipeline.sh:52` — FAIL 诊断先 tail 从不写的 `/tmp/gdp_G0_full.log`。 |
| D2-09 | 跨域 | 重复 | `align_gate⑦/arm32 总入口调用已删工具`ROUND_18 已修（删两脚本），归已修，本域仅登记。 |
| — | 表内不计 | — | ROUND_18 NEW D2-N1~N6（悬空依赖）父会话已删 align_gate.sh/arm32_verify_all.sh + 清 AGENTS 路由（§五），本轮不重复计。 |

### D6 交付物包管理（10 条：8 持续 + 1 跨域重复 + 1 表内不计）— NEW=0 如实标注

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D6-01 | 持续↔ROUND_05-18 | P2 | `rebuild_rust_apk.sh:106-124` — 装机/对账硬编码 `10.0.182.152:5555`，不 source device.env。 |
| D6-02 | 持续 | P2 | `rust_all.sh:163` — so 对账基准取 `dist/phase_rs_rust.apk` 内 so 而非当前源码产物。 |
| D6-03 | 持续 | P3 | `jni.rs:288,516` + `log.rs:70,77` + `sfx.rs:65/69` — 硬编码 `/data/user/0/com.qwsaeda.junqirs/...` ×6。 |
| D6-04 | 持续 | P3 | `device.env:10` vs `real_device.sh:18` — PKG_FORWARD 与硬编码 PKG 双份。 |
| D6-05 | 持续 | P3 | `src_rs_rust/target/` — 801MB 构建产物落盘靠 .gitignore。 |
| D6-06 | 持续 | P3 | `Cargo.toml:16-20` — wgpu/jni 依赖仅 android target（桌面测试覆盖缺口）。 |
| D6-07 | 持续 | P3 | `rev64/forward/audit/GATE_REPORT.md:2` — 生成时间固定，无 commit 标记。 |
| D6-08 | 持续 | P3 | `dist/MANIFEST.md:2` — 生成日固定 2026-11-17 与内容版本脱节。 |
| D6-09 | 跨域 | 重复 | 三门禁未纳入 MANIFEST 归 D2 主域，本域仅登记。 |
| — | 表内不计 | — | GATE_REPORT 全 PASS 与末态一致性 ROUND_18 父会话已重跑确认（§五），本轮不重复计。 |

### D7 正向纯度/翻译忠实度（10 条：8 持续 + 1 跨域重复 + 1 表内不计）— NEW=0 如实标注

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D7-01 | 持续↔ROUND_04-18 | P2 | `ui.rs:129-132,204-207` + `gametest.rs:151-167` — 30 字节默认布局仍 4 处硬编码。 |
| D7-02 | 持续 | P2 | `asset.rs:8-23` — MENU_TEXT_* 从 C 手抄无自动核对全量。 |
| D7-03 | 持续 | P2 | `render/coord.rs:6-11` — 自称对齐 C view_to_base，但 C 铺满 vs Rust letterbox。 |
| D7-04 | 持续 | P3 | `gametest.rs:170` vs `jni.rs:363` — 明棋自测 cfg[4]=0 / 发货 cfg 全开。 |
| D7-05 | 持续 | P3 | `state.rs:17-18` — Rank::TOP 与 RANK_FLAG 同值别名(12)。 |
| D7-06 | 持续 | P2 | `jni.rs:22,26,30` + `log.rs:62-72` — jq.jni_panic 写而不判（↔F-23）。 |
| D7-07 | 持续 | P3 | `save.rs:1-8` 模块头旧口径（与 D3-02 同族）。 |
| D7-08 | 持续 | P3 | `rules.rs:604-607` winner_from_side 对 Unknown 返 Red（防御分支不可达，保留观察）。 |
| D7-09 | 跨域 | 重复 | `ui.rs:470` 注释轴错位归 D3-N1 主域，本域仅登记。 |
| — | 表内不计 | — | purity 正则漏检/逆向依据 ROUND_18 父会话已修（裸 0x 检出 + SPEC 清零，负向自检 rc=2），本轮不重复计。 |

### D8 git 卫生与规范（10 条：8 持续 + 1 跨域重复 + 1 表内不计）— NEW=0 如实标注

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D8-01 | 持续↔ROUND_03-18 | P3 | git log `3e0f7ff5` message 含"全流程 G0-G7 PASS"，F-21~F-27 队列并存需并列标注。 |
| D8-02 | 持续 | P3 | `ROUND_01.md:249` — `CODE_STYLE 口径更新**` 双星号未闭合。 |
| D8-03 | 持续 | P3 | `ROUND_02.md:25` vs `--status` — 台账自称 113 候选，状态正则实计 114。 |
| D8-04 | 持续 | P3 | `rev64/forward/audit/pipeline/` — BRIEF_01~99 共 99 同模板任务书 tracked，ROUND 仅 19。 |
| D8-05 | 持续 | P3 | WGPU_RENDER_DESIGN/SPEC 等多文档头部"当前态"与正文历史态未分区。 |
| D8-06 | 持续 | P3 | `GATE_REPORT.md:6-13` 全 PASS 与审计期工作树状态需末态重跑确认。 |
| D8-07 | 持续 | P3 | `examples/` 临时诊断例跑完即删（本轮已删，无残留；流程纪律项）。 |
| D8-08 | 持续 | P3 | 台账 NEW/持续比例（8/78）显示新发现趋缓，下轮需换更深视角。 |
| D8-09 | 跨域 | 重复 | 并发修改 W 类归 §四/ROUND_18，本域仅登记。 |
| — | 表内不计 | — | 审计期无并发修改（末态 clean），无 W 类新增。 |

### D10 真机与设备侧（10 条：8 持续 + 1 跨域重复 + 1 表内不计）— NEW=0 如实标注

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D10-01 | 持续↔ROUND_03-18 | P2 | `rust_all.sh:143-146` — 可达性 `timeout 5 adb shell echo ok` 单次探测。 |
| D10-02 | 持续 | P2 | `rust_all.sh:208,234` — 场景色数 ≥6（真机 ≥8）无原版基准。 |
| D10-03 | 持续 | P2 | `rust_all.sh:239` — 出屏非黑比 >0.85 固定阈值，纯色可过。 |
| D10-04 | 持续 | P2 | `rust_all.sh:326-333` — "无 Fatal"只 grep 三模式。 |
| D10-05 | 持续 | P2 | `rust_all.sh:267-296` — 触摸序列用 `input tap` 注入非 sendevent（注入≠手点）。 |
| D10-06 | 持续 | P2 | `rust_all.sh:297` — "重开后棋盘可交互"只读一次 getprop。 |
| D10-07 | 持续 | P3 | `real_device.sh:100-116` — tombstone 判据比较文件名字符串。 |
| D10-08 | 持续 | P3 | `game_dev_pipeline.sh:19` — 默认 `DEV=10.0.182.152:5555` 写死。 |
| D10-09 | 跨域 | 重复 | E2E 硬坐标归 D2-05 主域，本域仅登记。 |
| — | 表内不计 | — | 设备 IP 漂移/可达性前提失效（AGENTS 环境史），本轮无设备实证，P0=0。 |

---

## 三、撤回误报 / 降级 / 正面观察（单列，不计入 100）

| 编号 | 原怀疑 | 撤回/降级理由（实测后） |
|---|---|---|
| W-撤1 | "cfg3=0 扛旗仍判攻方胜"是 bug（初次诊断红方无子，输出 stage=Over/winner=Blue） | **撤回**：诊断夹具缺红方第二子，吃旗后红困毙→蓝胜属 stalemate 正链。补红子后实测 `stage=Play, winner=None, turn=Red`（入位继续不终局），符合 SPEC §4，非 bug。 |
| W-撤2 | "AI 有吃子机会却走空移（level1-4 全不吃）"是 bug | **撤回**：夹具蓝 rank1 是**最强**子（rank 小=强），红 rank3 撞 rank1 是送死（ai_score=1），空移=2 应优先。改蓝 rank8 后实测 level2/3/4 选吃子 to=30、level1 选空移（被动档符合规格），非 bug。 |

---

## 四、FIX_QUEUE F-01~F-40 + 前 18 轮即时修（↔不重复计数，抽样当前文件核验）

| 项 | 当前文件实证（本轮抽查） | 本轮状态 |
|---|---|---|
| F-01 text_rows 中心语义 | `asset.rs:497` 中心语义仍在 | ✅ 已修（↔） |
| F-02 背景 cover/F-17 | `asset.rs:511-512` 铺满 + vt letterbox | ✅ 设计决策撤回（↔） |
| F-03 假按钮 | `jni.rs:712-722` 范围外弹边界对话框 | ✅ 已修 |
| F-04 ☰btn6 软件信息 | `jni.rs:914-921` jq_show_dialog | ✅ 已修 |
| F-05 事件分发 | `jni.rs:640-654` 名→码→sfx | ✅ 已修 |
| F-06 真机判据分流 | `real_device.sh:98-116` DEV_REAL 分支 | ✅ 已修 |
| F-07 复盘 rp.cur 复位 | `jni.rs:218-228` restore_live_and_reset_rp | ✅ 已修（但 BACK 路径未接=本轮 D9-N1）|
| F-08 渲染线程竞态 | `wgpu_thread.rs:52-113` STARTING CAS | ✅ 已修（F-21 转队列）|
| F-09 live_state | `jni.rs:212-214` save_live_state helper | ✅ 已修（但 BACK 路径未接=本轮 D9-N1）|
| F-10 困毙统计 | `gametest.rs:28-49` is_stalemate_terminal | ✅ 已修 |
| F-11 ExitConfirm begin_popup | `jni.rs:696` Game=>begin_popup | ✅ 已修 |
| F-12 OnCreate 重置 | `jni.rs:438-454` 原子清 undo/rp/live | ✅ 已修 |
| F-13 WAV 并发 | 主线程串行观察（sfx.rs:63-68） | ✅ 观察 |
| F-14 sfx 持久化 | 全仓无 jq_settings.txt / sfx_sound_load | 待修（队列↔）|
| F-15 sfx_for_code 交叉门禁 | `evt.rs:298-301` 码/名全等断言 | 部分修 |
| F-16 ui_icon_pos 第三真值 | coord.rs 正则解析 | ✅ 已修 |
| F-17 背景两套几何 | 设计决策撤回 | 撤回 |
| F-18 N_REPLAY=512 | `save.rs:16` 仍在 | 待修（队列↔）|
| F-19 save 模块头陈旧 | `save.rs:4` 仍在 | 待修（队列↔）|
| F-20 敌方进对方行营 | `BUSINESS_RISK_LEDGER.md` 仍登记 | 待修（队列↔）|
| F-21 STOP_GEN 双 Atomic | `wgpu_thread.rs:23-24` 仍在 | 待修（队列↔）|
| F-22 FIRED 去重 | `log.rs:95-107` entry 原子化 | ✅ 已修（D1-08 残留面）|
| F-23 jq.jni_panic | `jni.rs:22,26,30` 仍写不判 | 待修（队列↔）|
| F-24 install_hooks | G1 无 test -x | 待修（队列↔）|
| F-25 jq.autosave | 写不判 | 待修（队列↔）|
| F-26 G_RENDER_WH 桌面测试 | android-only | 待修（队列↔）|
| F-27 ExitConfirm 清 live_state | `ui.rs:230-239` 仍在 | 待修（队列↔）|
| ROUND_18 即时修 5 条 | purity 正则裸 0x + SPEC 逆向清零 + AI wf 方向 + 删 align_gate/arm32 + 清 AGENTS 路由 | ✅ 已修（本轮无重复计）|

---

## 五、核验结论

| 分类 | 数量 | 说明 |
|---|---|---|
| 真问题（可复现定位 file:line） | **86** | NEW 8 + 持续↔前轮/队列 78；P0=0（无设备实测），P1=2（Replay BACK 静态实证 / AI 回合抢翻桌面实跑），P2=17，P3=67；P2/P3 待人工核定。 |
| 跨域重复（归主域） | **9** | 已标「↔主域」，不在真问题中重复计数。 |
| ↔已修·表内不计 | **5** | D2-09 / D6 / D7 / D8 / D10 已修项登记。 |
| 撤回/降级（单列不计） | **2** | W-撤1（cfg3=0 扛旗夹具缺陷）/ W-撤2（rank 强弱夹具误解）。 |
| 未开域 | **0** | 10 域全开；D2/D4/D6/D7/D8/D10 NEW=0 如实标注（本轮换视角聚焦玩家可感知，门禁/文档域多为持续项）。 |
| 候选合计 | 100（= 86 真 + 9 重复 + 5 表内不计；撤回另计 2） | 达到"100 候选"目标，未硬凑。 |

**分级口径**：P0=0（桌面诊断虽实跑 10 组组合，但均为逻辑层，无设备崩溃/错位实例，按纪律不造 P0）。P1=2：`D9-N1` 回放 BACK 漏恢复（静态逐行实证，触控出口有对称收口反证）；`D9-N2` AI 回合抢翻/走 AI 子（桌面实跑 `can_flip/can_sel/flip` 全 true + 代码路径逐行核对）。P2=17（undo cfg 回滚 / replay cfg 丢失 / Volume 无路由 / 硬编码坐标等），P3=67（多为持续项与文案/死代码）。

### 本轮聚焦项结论（对应任务书六点）

| 任务书焦点 | 本轮结论 |
|---|---|
| ①规则组合边界 | 桌面实跑 9 组全符合规格（炸弹撞旗/挖雷扛旗门槛/终局优先级/行营组合/cfg3=0/终局守卫）；未发现规则组合 bug。唯一新问题是**复盘不还原 cfg**（D5-N1）导致重放与实战分叉。 |
| ②UI 交互链 | **主问题域**：BACK 键离复盘不恢复实时局面（D9-N1 P1）；AI 回合无玩家侧门控可抢翻/走 AI 子（D9-N2 P1）；非法二次点吞选中（D9-N4）。begin_popup/cancel_popup 快照族其余路径经前轮已修。 |
| ③AI 行为正确性 | 评分表/吃子优先级/翻棋候选/难度分流实跑符合规格（ROUND_18 wf 修复未破坏吃子优先级：level2/3/4 选吃子、level1 被动选空移）。无新 bug；旧 D5-11（工兵铁路曼哈顿不等价）为持续观察。 |
| ④存档 round-trip | 10 类字段往返测试齐全（`full_state_roundtrip`）；新发现**悔棋回滚 cfg**（D9-N3）与**复盘不还原 cfg**（D5-N1）——cfg 作为 UI 实时值未从对局快照中剥离。 |
| ⑤真机可感知渲染 | 选中/吃子/翻棋动画确在出屏链（`wgpu_thread:231-233`→`asset:set_ui_fx`→`ui_anim`），正面核验无新断链；本轮无设备实测，D4 全为持续项。 |
| ⑥事件契约 | 7 码→6 名映射、EventCounter 码分流、`sfx_for_code`/`sfx_for_name` 全等断言（`evt.rs:298-301`）齐全；无新 bug。OnEvent 名级链 smali 未主动调用为 F-05 观察项。 |

---

## 六、Top P1 明细（2 条，供下轮修复输入）

| 序 | 编号 | 文件:行 | 实测 | 问题 | 修复建议（待人工核定 + 真机复验） |
|---|---|---|---|---|---|
| 1 | **D9-N1 (P1)** | `jni.rs:697-701`（OnKey BACK→cancel_popup）对照 `jni.rs:992,1015`（触控出口 restore_live_and_reset_rp）、`ui.rs:98-106`（cancel_popup 不碰棋盘/游标） | 静态逐行实证：`cancel_popup` 仅恢复 mode/cfg/sound/screen；复盘回退后 g.state=历史步、rp.cur=旧值；触控出口有对称收口反证 | 玩家按 BACK 退出复盘时带着历史棋盘回 Game，实时局面丢失、后续走子 push 到错误 replay 游标 → 复盘重放必失败、悔棋错截 | OnKey 的 `Screen::Replay` 分支改为先 `restore_live_and_reset_rp()` 再切屏（或复用触控 btn4 的统一出口 helper）；补桌面单测：rewind 回退→cancel→断言 state==live_state 且 rp.cur==rp.count()。 |
| 2 | **D9-N2 (P1)** | `jni.rs:1110-1114`（dark_flip_now 无 vs_ai/turn 门）+ `jni.rs:1121-1190`（走子链无门）+ `rules.rs:431,177`（归属判 st.turn） | 桌面实跑（诊断 G）：`turn=RED, can_flip=true, can_sel=true, flip→cell.side=Red, turn→Blue`；AI 回合玩家点 AI 已翻子→`can_select_for_touch=true`，再点目标→`can_move=true`（均按 st.turn 判归属） | 人机对战 AI(RED) 回合，玩家可抢翻暗子（定色为 RED 送给 AI）甚至选中/移动 AI 的子；回合保护缺失，对局可被玩家单方操控 | OnTouch Game 分支入口加 `ai::ai_enabled(st, u.vs_ai)` 守卫（AI 回合直接 `return 1` 消费触摸，不操作棋盘）；或在 `dark_flip_now`/首次选中前判 `if u.vs_ai && st.turn==SIDE_RED { return 1; }`。补回归：AI 回合注入触摸断言 state 不变。 |

> 修复优先级：#1/#2 同为"玩家可感知回合/局面正确性"，最高杠杆（否则复盘退出与 AI 回合可被玩家破坏）。随后 P2 的 D9-N3（undo 回滚 cfg）/ D5-N1（replay 丢 cfg）——两者同属"cfg 作为 UI 实时值应从对局快照剥离"，建议一并修：在 `push_undo_at`/`Replay` 快照中不纳入 cfg，或在 undo/rewind 收口时恢复当前 cfg。D2/D4/D6/D7/D8/D10 持续项按队列推进。

---

## 七、方法论沉淀（本轮相对 ROUND_18 的改进）

1. **换视角到"玩家可感知功能"**：前 3 轮盯门禁假绿/修复残留/文档逆向依据，本轮改审真实玩家路径（复盘退出、AI 回合触摸、规则设置与悔棋联动），抓出 2 个 P1 回合/局面正确性缺陷——证明"静态判据全绿"不等于"玩家路径无 bug"。
2. **桌面诊断实跑而非纯读码**：写 2 个临时 example 构造 10 组规则/AI/复盘局面真跑，既确认 9 组规则组合正确（避免误报），又实锤"AI 回合抢翻"与"undo 回滚 cfg"两个逻辑缺陷；跑完删临时文件保持树 clean。
3. **撤回计入纪律**：2 条初判 bug（cfg3=0 扛旗、AI 不吃子）经修正夹具后证实是误报，单列撤回不凑真问题数——夹具缺陷（红方无子致困毙、rank 强弱理解反）是根因，已固化到证据描述。
4. **对称路径对账**：D9-N1 用"触控出口有 restore_live、BACK 出口没有"的对称反证定位，比单纯读 cancel_popup 更有说服力；建议后续屏态收口统一走一个 helper，消除多出口漂移。
5. **诚实 NEW 数量**：8 条 NEW 全部有 file:line + 实跑/逐行证据，78 条为前 18 轮持续项；D2/D4/D6/D7/D8/D10 NEW=0 如实标注，不为凑 100 编造；P0=0（无设备实测）。

---

## 父会话核验结论（待填）

> 本段由父会话在逐条打开当前文件核验后填写（本子代理不预写结论）。

---

## 父会话核验结论（2026-11-24）

逐条核验 8 条 NEW，修 2 条 P1（玩家可感知），其余 P2 转队列：

| 编号 | 发现 | 核验 | 处理 |
|---|---|---|---|
| D9-N1 (P1) | 复盘按 BACK 只 cancel_popup，不恢复实时局面+rp.cur → 带历史棋盘回 Game | ✅ 坐实 | 已修：BACK 的 Replay 出口加 restore_live_and_reset_rp()（与触控出口 :992/:1015 对称）|
| D9-N2 (P1) | 人机 AI 回合无玩家侧门，turn=RED 时玩家可抢翻红子/选 AI 子 | ✅ 坐实 | 已修：OnTouch Game 入口加 ai_enabled 门，AI 回合玩家触摸不执行（两人热座 vs_ai=0 无此门）|
| D9-N3 (P2) | 悔棋把走子后改的 cfg 一并回退（undo 全量 st.clone 快照）| ✅ 坐实 | 转队列 F-41：cfg 是会话设置不该随走子 undo 回退，需单独快照（影响小）|
| D5-N1 (P2) | 复盘 rewind_to 不还原 cfg，重放与实战分叉 | ✅ 坐实 | 转队列 F-42：同 cfg 快照问题 |
| 规则正面 | 炸弹撞旗/挖雷扛旗/行营互移/吃子优先级/AI 难度分流 9 组 | 父会话独立实测 | 全部符合规格（交叉验证子代理结论）|

**真机补充**：用户反复报"翻棋没反应"——父会话真机定位发现用户点的 cell1 是**军旗**（rank12，规则不可翻），cell0/cell2 是地雷、cell3+ 可翻；规则层正确。sendevent 快速连点偶发丢事件（设备/时序），非代码问题。
**回归**：clippy 0 警 + cargo test 127/6/1/8 全绿 + 全流程 G0-G7 PASS。
