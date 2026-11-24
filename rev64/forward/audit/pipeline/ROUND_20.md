# 对抗审计 ROUND 20 — 正向 Rust 源码 / 正向工具 / 正向文档（"ROUND19 修复自身正确性 + 玩家可感知 UX"视角）

> 审计对象：`rev64/forward/src_rs_rust/`（com.qwsaeda.junqirs）+ `rev64/tools/` 正向工具 + `rev64/forward/docs_rs/`。逆向资料已全删，纯正向；原版解包资源（spak_res / rulelay·ruleflip）仅作业务事实源参照。
> 纪律：AUDIT_CHECKLIST.md E（不硬凑 / 可复现定位 / 撤回计入 / 跨域重复归主域 / P0 只给精确实测 / FIX_QUEUE F-01~F-42 + 前 19 轮已修项标「↔」不重复计真问题）。
> 日期：2026-11-24。
> **基线与方法**：审计启动 `HEAD=f83152e3`（ROUND19 闭环提交），工作树初始 clean，末态 clean（临时诊断例已删）。本轮**不审门禁自身/文档逆向依据**（前轮已覆盖），改为**桌面 example 实跑验证 ROUND19 两条 P1 修复的自身正确性**：写临时 `examples/round20_probe.rs`，构造 Probes A/B/C 三组局面真跑（A=复盘 BACK restore 对称；B=完整"玩家翻→AI应→玩家再翻"循环 + 两人热座；C=旗/雷可翻口径矛盾），跑完删净。
> **本轮重点（任务书 5 点）**：①复盘 BACK restore 对称性 + cancel_popup 顺序；②AI 回合门是否误伤"玩家触发 AI"首次点击 + vs_ai=0 路径；③暗棋开局不可翻子 UX；④FIX_QUEUE F-41/F-42/F-21/F-22/F-23~F-27 快清；⑤继续找玩家可感知问题。
> **诚实边界**：无设备实测（设备 IP 漂移/可达性前提失效，见 AGENTS），P0=0；P1=1 为桌面逐行复现实证（且是刚修项回归），标待人工核定 + 真机复验。

---

## 一、域划分表

| 域 | 覆盖对象 | 列出候选 | NEW | 持续↔前轮/队列 | 跨域重复 | ↔已修·表内不计 | 撤回(单列) | 未开域 |
|---|---|---|---|---|---|---|---|---|
| D1 代码质量 | 死代码/静默返回/注释漂移 | 10 | 1 | 8 | 1 | 0 | 0 | 否 |
| D2 工具链门禁 | set -e/符号计数/几何配对 | 10 | 0 | 8 | 1 | 1（F-22 已修） | 0 | 否（NEW=0 如实标注）|
| D3 文档一致性 | SPEC §5.2/复盘口径/交付清单 | 10 | 1 | 8 | 1 | 0 | 0 | 否 |
| D4 渲染 GL/坐标 | surface 文件开关/纹理缺/缓存尺寸 | 10 | 0 | 9 | 1 | 0 | 0 | 否（NEW=0 如实标注）|
| D5 事件规则正确性 | **旗/雷可翻口径矛盾（主域）** | 10 | 1 | 8 | 1 | 0 | 0 | 否 |
| D6 交付物包管理 | 硬编码 IP/路径/so 基准 | 10 | 0 | 8 | 1 | 1（F-06 已修） | 0 | 否（NEW=0 如实标注）|
| D7 正向纯度/翻译忠实 | 默认布局硬编码/诊断写不判 | 10 | 0 | 8 | 1 | 1（ROUND18 purity 已修） | 0 | 否（NEW=0 如实标注）|
| D8 git 卫生与规范 | 样板任务书/台账口径/临时例 | 10 | 0 | 9 | 1 | 0 | 0 | 否（NEW=0 如实标注）|
| D9 正向业务对齐 | **复盘 BACK 回归 / 暗棋 UX（主域）** | 10 | 2 | 7 | 1 | 0 | 1（AI 门误伤怀疑撤回） | 否 |
| D10 真机与设备侧 | 判据阈值/注入≠手点/IP | 10 | 0 | 9 | 1 | 0 | 0 | 否（NEW=0 如实标注）|
| **合计** | | **100** | **5** | **82** | **10** | **3** | **1** | **0** |

> **四类计数口径**：**真问题 87**（NEW 5 + 持续↔前轮/队列 82；每条 file:line + ≤60 字证据；P0=0 无设备实测；P1=1 为桌面逐行复现实证的刚修项回归；NEW 中 P2=1（D5-N2）、P3=3（D9-N5/D1-N1/D3-N1），82 条持续项严重度沿用各轮台账 P2/P3 混合，均待人工核定）/ **跨域重复 10**（归主域，不重复计入真问题）/ **↔已修·表内不计 3** / **撤回 1**（单列，不计入 100）。目标 100 候选，实列 100（= 87 真 + 10 重复 + 3 表内不计；撤回另计 1），**未硬凑**——5 条 NEW 全部有 file:line + 桌面实跑/逐行证据；82 条为前 19 轮持续项与 FIX_QUEUE 队列（如实标注，非本轮新发现）。

---

## 二、逐域候选清单

### D9 正向业务对齐（本轮主域；10 条：2 NEW + 7 持续 + 1 跨域重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| **D9-N1r** | NEW | **P1（桌面逐行+实跑实证，待真机复验）** | `jni.rs:691` + `:697-704` — **ROUND19 的 BACK 修复被前置无条件 `save_live_state()` 抵消**：OnKey 在 match 前 :691 把 `live_state=Some(g.state.clone())`，此刻 Replay 的 `g.state` 已是回退后的历史步；:703 的 `restore_live_and_reset_rp()` 再 take 这个刚被覆盖的历史态 → 实时局面丢失。触控出口 `:999/:1022` 无前置 save，对称正确；BACK 独漏。Probe A 实跑：PREV 后 red@41=false，BACK 后仍 false（应 true）；`eq(true_live)=false, eq(hist)=true`。 |
| **D9-N5** | NEW | P3（原版规则限制 + UX 观察） | `jni.rs:1205`（`return 0` 静默）+ `asset.rs:635-643`（所有 hidden 子 `sc=0,sr=6` 画同一背面） — 暗棋开局全绿块，军旗(rank12)/地雷(rank11 依规则口径)不可翻，玩家点不可翻子零反馈、外观与其它暗子完全相同 → "点了没反应"困惑。**不能画标记区分**（泄露 rank = 原版规则禁止）；只可在帮助/教程加全局文案"暗棋中军旗不可翻"，或"任意暗子被点均播放统一轻反馈"不泄露具体子。 |
| D9-01 | 持续↔ROUND19 D9-N3 / F-41 | P2 | `ui.rs:169-176` — 悔棋 `push_undo_at` 全量 st.clone 快照含 cfg，走子后改的 cfg 随 undo 回滚（before [1,1,0,1,1]→after [1,1,1,1,1]）。 |
| D9-02 | 持续↔F-42 | P2 | `save.rs:106-141 rewind_to` — 复盘重建 cells/turn/mode/winner/计数，独缺 cfg（主域归 D5-N2 同族，本域登记）。 |
| D9-03 | 持续 | P2 | `jni.rs:784` + `ui.rs:56` — Volume 只改 u.volume + setprop，无 AudioManager 系统音量路由。 |
| D9-04 | 持续 | P2 | `asset.rs:564-569` — Stats 画面无统计数字内容，数字仅 setprop（jq.stats）。 |
| D9-05 | 持续 | P2 | `asset.rs:454-479` + `ui.rs:494-503` — ☰ row1 图标顶部 13px 画了点不到（绘制/命中半开区间不一致）。 |
| D9-06 | 持续 | P3 | `jni.rs:791` — NewGame `_=>` 兜底从 unreachable! 改 setprop，异常按钮点语义持续。 |
| D9-07 | 持续 | P3 | `jni.rs:936` — Replay 控制条注释"view×1.25"实为 720 基准（文案漂移）。 |
| D9-08 | 跨域 | 重复 | `jni.rs:218-228` restore_live helper 主域归 D9-N1r，本域仅登记。 |

### D5 事件规则正确性（10 条：1 NEW + 8 持续 + 1 跨域重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| **D5-N2** | NEW | P2（桌面实跑确认） | `rules.rs:457`（`can_flip` 只排 `RANK_FLAG`、地雷可翻）vs `rules.rs:500`（`side_stalemated` 只排 `RANK_MINE`、军旗计入可翻）vs `ai.rs:121`（`ai_pick` 只排旗）。Probe C：C1 仅剩暗军旗+RED回合 → `side_stalemated=false, can_flip=false, ai_pick=None` → 该方无任何合法动作且 OnTimer 不触发 stalemate_after → **softlock**；C2 仅剩暗地雷 → `side_stalemated=true`（判 RED 负）但 `can_flip=true`（可翻）→ **提前终局 vs 可继续矛盾**。SPEC §5.2 明确把两口径"分层"为原版设计，但 gameplay 出口不自洽。 |
| D5-01 | 持续↔ROUND19 D5-N1 | P2 | `save.rs:106-141` — rewind_to 不还原 cfg，改过设置则复盘与实战分叉（同 D9-02，归 D5-N2 主族）。 |
| D5-02 | 持续 | P2 | `rules.rs:272-280` — 行营→行营放行无距离/阵营约束（用户已确认业务允许，保留观察）。 |
| D5-03 | 持续 | P2 | `save.rs:506,515` — cfg[0..4] 经 pu8 接受 0..255（引擎只判 ==1）。 |
| D5-04 | 持续 | P2 | `jni.rs:224-233` — cfgtest clone probe `writable=probe.cfg[4]==0` 恒真。 |
| D5-05 | 持续 | P2 | `jni.rs:236-245` — endtest 钩子在 clone 上跑，不验生产态。 |
| D5-06 | 持续 | P2 | `jni.rs:394-395` — "60 局完整对局"判据消费 run_game_selftest 自身输出（同源自证）。 |
| D5-07 | 持续 | P2 | `rules.rs:234,361` — `mines_cleared[me as usize]` 依赖 Side 判别值作下标。 |
| D5-08 | 持续 | P2 | `rules.rs:520-525` vs `:541-548` — `side_has_normal` 对 SIDE_UNKNOWN 无条件 true（↔ROUND_02 D5-05）。 |
| D5-09 | 跨域 | 重复 | `rules.rs:448` vs `:495-505` can_flip MODE_FLIP 门 vs 困毙扫描不看 mode（↔ROUND_02-14 RRULE-003 已知分叉），归 D5-N2 主域，本域仅登记。 |

> **AI 回合门正面实测（表内不计，证明 ROUND19 D9-N2 修复正确）**：Probe B1 构造 6 暗子完整循环 `玩家翻cell0→AI应cell1→玩家翻cell2→AI应cell3→玩家翻cell5→AI应cell6`，`cycles=3 player_blocked=0 final_turn=Blue`；每个玩家决策点 `ai_enabled=false`（turn=BLUE），AI 应着同步在 OnTouch 内完成、turn 复位 BLUE 后才轮到下一次触摸 → **门未误伤"玩家触发 AI"的首次合法点击**。B2 `vs_ai=false` 两人热座 `gate_true_count=0`，完全不受影响。→ 任务书点②的担忧**撤回**（见 §三）。

### D1 代码质量（10 条：1 NEW + 8 持续 + 1 跨域重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| **D1-N1** | NEW | P3 | `jni.rs:1205` — 暗子不可翻（军旗/口径雷）时 `return 0` 静默，无视觉/音效/日志反馈；与 D9-N5 同一代码点，主域归 D9，本域仅登记描述。 |
| D1-01 | 持续↔ROUND_01-19 | P2 | `jni.rs:729` — ×1.25 造 900 再 ×0.8 还原的数学 no-op。 |
| D1-02 | 持续 | P2 | `state.rs:190` — `pieces_left` 自承"无增量递减"，开局 25/25 后不更新。 |
| D1-03 | 持续 | P2 | `ai.rs:10-18` vs `state.rs:170` — 两套 rank 归一化（rank_norm 不侧辨 vs rank_of 侧辨）。 |
| D1-04 | 持续 | P3 | `save.rs:validate_state` 返回值丢弃，契约不自明。 |
| D1-05 | 持续 | P3 | `log.rs:106` — FIRED 回滚用 `if let Ok(mut set)`，锁中毒时占位不撤销。 |
| D1-06 | 持续 | P3 | `asset.rs:446` — `rh=th/28` 硬编码行数与生成器 ROWS 长度隐式耦合。 |
| D1-07 | 持续 | P3 | `asset.rs:491-499` — text_rows 哑行 cx=-9999 被 clamp 到 (0,0)，靠图集 x=0 透明才不可见。 |
| D1-08 | 持续 | P3 | `jni.rs:1128-1134` — 非法二次点 `g.take()` 已清 G_SEL，`!legal→return` 不回写选中，高亮静默丢弃（↔ROUND19 D9-N4）。 |
| D1-09 | 跨域 | 重复 | `ui.rs:470` 注释轴错位归 D3 主域，本域仅登记。 |

### D3 文档一致性（10 条：1 NEW + 8 持续 + 1 跨域重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| **D3-N1** | NEW | P3 | `SPEC_HUMAN_PLAY.md:167,187-189` — §5.2 同时写"军旗不可翻/地雷可翻(can_flip)"与"军旗可翻计入还能翻/地雷不可翻(困毙扫描)"，两口径并列为"原版设计"却未说明 gameplay 出口如何自洽；与 D5-N2 同源，文档未标注 softlock 边界。 |
| D3-01 | 持续↔F-19 | P3 | `save.rs:4,16` — 模块头"复盘=明棋范式(强制全 revealed=1)"与 F2 后实现相反。 |
| D3-02 | 持续 | P2 | `render/mod.rs:4-10` — 自述"骨架不执行 wgpu/真机 PENDING"与 gpu.rs 每帧 render pass 相反。 |
| D3-03 | 持续 | P2 | `WGPU_RENDER_DESIGN.md:4,71-79` vs `:91-97` — PENDING/旧 IP 与达成/新 IP 并存。 |
| D3-04 | 持续 | P2 | `RS_DELIVERY_CHECKLIST.md:6,42` — "13 模块/2914 行/82 测试"过期（实 27 .rs/8767 行/127+ 测试）。 |
| D3-05 | 持续 | P2 | `SPEC_HUMAN_PLAY.md:196-197` — §7 复盘语义与 F2 后实现相反。 |
| D3-06 | 持续 | P2 | `SPEC_HUMAN_PLAY.md:205,207` — §8 描述 C 存档格式（stale/cfg）与 Rust JQRS1 不同源。 |
| D3-07 | 持续 | P3 | `lib.rs:11-12` — "渲染/JNI 壳后续再接"与已实现脱节。 |
| D3-08 | 持续 | P3 | `jni.rs:729,987,1032` 注释"view×1.25"与 720 基准漂移（与 D1-01 同族）。 |
| D3-09 | 跨域 | 重复 | `asset.rs:129` 260/320 动画注释归 D1 主域（ROUND19），本域仅登记。 |

### D4 渲染 GL/坐标（10 条：9 持续 + 1 跨域重复）— NEW=0 如实标注

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D4-01 | 持续↔F-02/F-17 | P2 | `asset.rs:511-512` 背景铺满 vs 按钮 vt letterbox（已裁定设计决策）。 |
| D4-02 | 持续 | P2 | `render/gpu.rs:159` — `/data/local/tmp/jq_wgpu_surface` 文件开关决定生产渲染路径。 |
| D4-03 | 持续 | P2 | `render/gpu.rs:520` — `tex_sizes.get(&q.tex)?` 任一纹理缺预热整帧丢弃。 |
| D4-04 | 持续 | P2 | `render/gpu.rs:269-274` — surface 模式存 `win` 无 `impl Drop` 释放。 |
| D4-05 | 持续 | P2 | `wgpu_thread.rs:209,222-224` — `cached_size` 首帧后永不刷新，旋屏仍用旧值。 |
| D4-06 | 持续 | P2 | `render/quad.rs:72-84` — GPU piece quad 丢弃 `_base` 兜底色。 |
| D4-07 | 持续 | P3 | `render/geom.rs:110` vs `gpu.rs:426` — 清屏色蓝灰 vs 黑不一致。 |
| D4-08 | 持续 | P3 | `jni.rs:128-129` — `G_RENDER_WH` 默认 900×1600 作兜底（↔F-26 无桌面测试）。 |
| D4-09 | 持续 | P3 | `coord.rs:104-106` — `ICON_DRAW_W/H=51/48` 与 `ICON_R=35` 两套尺寸无断言。 |
| D4-10 | 跨域 | 重复 | `asset.rs:443-447` dlg_label 每帧重复查询归 D1-06 主域，本域仅登记。 |

### D2 工具链门禁（10 条：8 持续 + 1 跨域重复 + 1 表内不计）— NEW=0 如实标注

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D2-01 | 持续↔ROUND_19 D2-01 | P2 | `ui_control_audit.py:198-215` 后半"正向 crate 自创 UI"只 print 不计 diff_count，装饰门禁。 |
| D2-02 | 持续 | P2 | `ui_control_audit.py:156` — `uses_orig_atlas` screen-blind（asset.rs 任一处出现即四屏全用原版字）。 |
| D2-03 | 持续 | P2 | `ui_control_audit.py:143` — `best=min(rects)` 几何配对非一对一，两原版控件可映射同一 rect。 |
| D2-04 | 持续 | P2 | `magic_number_audit.py:46-59` — 散落检查只覆盖 5 个预置值，新增裸几何数不检出。 |
| D2-05 | 持续 | P2 | `e2e_touch_check.sh:13` — 硬编码坐标，未随 wm size 换算。 |
| D2-06 | 持续 | P2 | `game_dev_pipeline.sh:14` / `rust_all.sh:12` — `set -uo pipefail` 无 `-e`。 |
| D2-07 | 持续 | P2 | `rust_all.sh:79` — 14 符号判据只 `grep -cE` 计数，不逐个校验符号名。 |
| D2-08 | 持续 | P3 | `game_dev_pipeline.sh:52` — FAIL 诊断先 tail 从不写的 `/tmp/gdp_G0_full.log`。 |
| D2-09 | 跨域 | 重复 | 三门禁未纳入 MANIFEST 归 D6 主域，本域仅登记。 |
| — | 表内不计 | — | F-22 FIRED 去重已 entry 原子化（`log.rs:94-97` 本轮复核坐实），不重复计。 |

### D6 交付物包管理（10 条：8 持续 + 1 跨域重复 + 1 表内不计）— NEW=0 如实标注

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D6-01 | 持续↔ROUND_05-19 | P2 | `rebuild_rust_apk.sh:106-124` — 装机/对账硬编码 `10.0.182.152:5555`，不 source device.env。 |
| D6-02 | 持续 | P2 | `rust_all.sh:163` — so 对账基准取 `dist/phase_rs_rust.apk` 内 so 而非当前源码产物。 |
| D6-03 | 持续 | P3 | `jni.rs:318,337,563` + `log.rs:70,77` + `sfx.rs:69` — 硬编码 `/data/user/0/com.qwsaeda.junqirs/...` ×6。 |
| D6-04 | 持续 | P3 | `device.env:10` vs `real_device.sh:18` — PKG_FORWARD 与硬编码 PKG 双份。 |
| D6-05 | 持续 | P3 | `src_rs_rust/target/` — 801MB 构建产物落盘靠 .gitignore。 |
| D6-06 | 持续 | P3 | `Cargo.toml:16-20` — wgpu/jni 依赖仅 android target（桌面测试覆盖缺口）。 |
| D6-07 | 持续 | P3 | `rev64/forward/audit/GATE_REPORT.md:2` — 生成时间固定，无 commit 标记。 |
| D6-08 | 持续 | P3 | `dist/MANIFEST.md:2` — 生成日固定与内容版本脱节。 |
| D6-09 | 跨域 | 重复 | 硬编码设备 IP 归 D10 主域，本域仅登记。 |
| — | 表内不计 | — | F-06 真机判据分流已修（`real_device.sh` DEV_REAL 分支），本轮不重复计。 |

### D7 正向纯度/翻译忠实度（10 条：8 持续 + 1 跨域重复 + 1 表内不计）— NEW=0 如实标注

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D7-01 | 持续↔ROUND_04-19 | P2 | `ui.rs:129-132,204-207` + `gametest.rs:151-167` — 30 字节默认布局仍 4 处硬编码。 |
| D7-02 | 持续 | P2 | `asset.rs:8-23` — MENU_TEXT_* 从 C 手抄无自动核对全量。 |
| D7-03 | 持续 | P2 | `render/coord.rs:6-11` — 自称对齐 C view_to_base，但 C 铺满 vs Rust letterbox。 |
| D7-04 | 持续 | P3 | `gametest.rs:170` vs `jni.rs:363` — 明棋自测 cfg[4]=0 / 发货 cfg 全开。 |
| D7-05 | 持续 | P3 | `state.rs:17-18` — Rank::TOP 与 RANK_FLAG 同值别名(12)。 |
| D7-06 | 持续 | P2 | `jni.rs:22,26,30` + `log.rs:62-72` — jq.jni_panic 写而不判（↔F-23）。 |
| D7-07 | 持续 | P3 | `save.rs:1-8` 模块头旧口径（与 D3-01 同族）。 |
| D7-08 | 持续 | P3 | `rules.rs:604-607` winner_from_side 对 Unknown 返 Red（防御分支不可达）。 |
| D7-09 | 跨域 | 重复 | `ui.rs:470` 注释轴错位归 D3 主域，本域仅登记。 |
| — | 表内不计 | — | purity 正则漏检/逆向依据 ROUND_18 已修（裸 0x 检出 + SPEC 清零），本轮不重复计。 |

### D8 git 卫生与规范（10 条：9 持续 + 1 跨域重复）— NEW=0 如实标注

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D8-01 | 持续↔ROUND_03-19 | P3 | git log `f83152e3` message 含"全流程 G0-G7 PASS"，F-21~F-42 队列并存需并列标注。 |
| D8-02 | 持续 | P3 | `ROUND_01.md:249` — `CODE_STYLE 口径更新**` 双星号未闭合。 |
| D8-03 | 持续 | P3 | `ROUND_02.md:25` vs `--status` — 台账自称 113 候选，状态正则实计 114。 |
| D8-04 | 持续 | P3 | `rev64/forward/audit/pipeline/` — BRIEF_01~99 共 99 同模板任务书 tracked，ROUND 仅 20。 |
| D8-05 | 持续 | P3 | WGPU_RENDER_DESIGN/SPEC 等多文档头部"当前态"与正文历史态未分区。 |
| D8-06 | 持续 | P3 | `GATE_REPORT.md:6-13` 全 PASS 与审计期工作树状态需末态重跑确认。 |
| D8-07 | 持续 | P3 | `examples/` 临时诊断例跑完即删（本轮 round20_probe 已删，无残留；流程纪律项）。 |
| D8-08 | 持续 | P3 | 台账 NEW/持续比例（5/82）显示新发现趋缓，下轮需换更深视角。 |
| D8-09 | 跨域 | 重复 | 并发修改 W 类归 §四，本域仅登记。 |
| D8-10 | 持续 | P3 | FIX_QUEUE F-01~F-42 与 ROUND 台账状态列分散多处，无单一"待修/已修"机读视图。 |

### D10 真机与设备侧（10 条：9 持续 + 1 跨域重复）— NEW=0 如实标注

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D10-01 | 持续↔ROUND_03-19 | P2 | `rust_all.sh:143-146` — 可达性 `timeout 5 adb shell echo ok` 单次探测。 |
| D10-02 | 持续 | P2 | `rust_all.sh:208,234` — 场景色数 ≥6（真机 ≥8）无原版基准。 |
| D10-03 | 持续 | P2 | `rust_all.sh:239` — 出屏非黑比 >0.85 固定阈值，纯色可过。 |
| D10-04 | 持续 | P2 | `rust_all.sh:326-333` — "无 Fatal"只 grep 三模式。 |
| D10-05 | 持续 | P2 | `rust_all.sh:267-296` — 触摸序列用 `input tap` 注入非 sendevent（注入≠手点）。 |
| D10-06 | 持续 | P2 | `rust_all.sh:297` — "重开后棋盘可交互"只读一次 getprop。 |
| D10-07 | 持续 | P3 | `real_device.sh:100-116` — tombstone 判据比较文件名字符串。 |
| D10-08 | 持续 | P3 | `game_dev_pipeline.sh:19` — 默认 `DEV=10.0.182.152:5555` 写死。 |
| D10-09 | 持续 | P3 | 设备 IP 漂移/可达性前提失效（AGENTS 环境史），本轮无设备实证，P0=0。 |
| D10-10 | 跨域 | 重复 | E2E 硬坐标归 D2-05 主域，本域仅登记。 |

---

## 三、撤回误报 / 降级 / 正面观察（单列，不计入 100）

| 编号 | 原怀疑（任务书点②） | 撤回/降级理由（桌面实跑后） |
|---|---|---|
| W-撤1 | "AI 应着是同步在同一次 OnTouch 内执行的，OnTouch Game 入口加 ai_enabled 门（jni.rs:1116-1120）会不会把'玩家触发 AI'的首次合法点击也拦了？" | **撤回**：Probe B1 实跑完整循环 `玩家翻→AI应→玩家再翻` ×3，每个玩家决策点 `ai_enabled=false`（turn=BLUE），`player_blocked=0`；AI 应着同步在 OnTouch 内完成、turn 复位 BLUE 后才到下个触摸。门只挡 turn=RED 的异常到达态，不误伤首次合法点击。ROUND19 D9-N2 修复**正确**。 |
| W-观1 | "两人热座 vs_ai=0 路径是否被 ai_enabled 门影响" | **观察即确认（非问题）**：Probe B2 `vs_ai=false` 下 `gate_true_count=0`，双方轮流翻子全通。任务书该担忧不成立，记为正面核验。 |

---

## 四、FIX_QUEUE F-01~F-42 + 前 19 轮即时修（↔不重复计数，本轮抽样当前文件核验）

| 项 | 当前文件实证（本轮抽查） | 本轮状态 |
|---|---|---|
| F-01 text_rows 中心语义 | `asset.rs:497` 中心语义仍在 | ✅ 已修（↔） |
| F-02 背景 cover/F-17 | `asset.rs:511-512` 铺满 + vt letterbox | ✅ 设计决策撤回（↔） |
| F-03 假按钮 | `jni.rs:712-722` 范围外弹边界对话框 | ✅ 已修 |
| F-04 ☰btn6 软件信息 | `jni.rs:914-921` jq_show_dialog | ✅ 已修 |
| F-05 事件分发 | `jni.rs:640-654` 名→码→sfx | ✅ 已修 |
| F-06 真机判据分流 | `real_device.sh` DEV_REAL 分支 | ✅ 已修（真机分支 PENDING，环境非代码）|
| F-07 复盘 rp.cur 复位 | `jni.rs:218-228` restore_live helper；BACK 出口 :703 已接 | ⚠️ 接了但被 :691 前置 save 抵消 → **本轮 D9-N1r（新回归）** |
| F-08 渲染线程竞态 | `wgpu_thread.rs:52-97` STARTING CAS + spawn 回滚 | ✅ 已修（F-21 转队列）|
| F-09 live_state | `jni.rs:212-214` save helper；BACK 出口 :703 已接 | ⚠️ 同 F-07，:691 抵消 → D9-N1r |
| F-10 困毙统计 | `gametest.rs:28-49` is_stalemate_terminal | ✅ 已修 |
| F-11 ExitConfirm begin_popup | `jni.rs:696` Game=>begin_popup | ✅ 已修 |
| F-12 OnCreate 重置 | `jni.rs:438-454` 原子清 undo/rp/live | ✅ 已修 |
| F-13 WAV 并发 | 主线程串行观察 | ✅ 观察 |
| F-14 sfx 持久化 | 全仓无 jq_settings.txt / sfx_sound_load | 待修（队列↔）|
| F-15 sfx_for_code 交叉门禁 | `evt.rs:298-301` 码/名全等断言 | 部分修 |
| F-16 ui_icon_pos 第三真值 | coord.rs 正则解析 | ✅ 已修 |
| F-17 背景两套几何 | 设计决策撤回 | 撤回 |
| F-18 N_REPLAY=512 | `save.rs:16` 仍在 | 待修（队列↔；本轮未开新面）|
| F-19 save 模块头陈旧 | `save.rs:4` 仍在 | 待修（队列↔）|
| F-20 敌方进对方行营 | `BUSINESS_RISK_LEDGER.md` 仍登记 | 待修（队列↔；本轮 D5-01 登记）|
| F-21 STOP_GEN 双 Atomic | `wgpu_thread.rs:23-24,66-74` 仍在（gen 校验窗口存在但非原子）| 待修（队列↔；并发重构非低风险快清）|
| F-22 FIRED 去重 | `log.rs:94-97` entry 原子化坐实 | ✅ 已修（表内不计）|
| F-23 jq.jni_panic | `jni.rs:22,26,30,35` 仍写不判 | 待修（队列↔；低风险但价值低，需真机 setprop 拒写环境下改独立文件日志）|
| F-24 install_hooks G1 | `game_dev_pipeline.sh` 无 `install_hooks`/`test -x .git/hooks/pre-commit` | 待修（队列↔；可快清：G1 加 `test -x` 守卫）|
| F-25 jq.autosave | `jni.rs:572` 写不判 | 待修（队列↔；同 F-23）|
| F-26 G_RENDER_WH 桌面测试 | `jni.rs:128-129` android-only | 待修（队列↔；可快清：抽 pack/unpack 纯函数桌面测）|
| F-27 ExitConfirm 清 live_state | `ui.rs:230-239` exit_confirm(true) 不清 | 待修（队列↔；可快清但低优先，OnCreate 会重置）|
| F-41 undo 回滚 cfg | `ui.rs:169-176` 仍在 | 待修（队列↔；本轮 D9-01 登记）|
| F-42 replay 丢 cfg | `save.rs:106-141` 仍在 | 待修（队列↔；本轮 D5-01 登记）|
| ROUND18/19 即时修 | purity 正则 / SPEC 清零 / AI wf 方向 / 删悬空工具 / D9-N1、D9-N2 两条 P1 | ✅ 已修（D9-N1 的**修复本身**本轮查出回归，见 D9-N1r）|

**快清建议（任务书点④）**：F-24（G1 加 `test -x .git/hooks/pre-commit`）、F-26（G_RENDER_WH pack/unpack 抽纯函数桌面测）、F-27（exit_confirm(true) 补清 live_state）为低风险可快清项；F-21 需并发重构、F-23/F-25 真机属性拒写环境下收益低，不建议本轮快清。F-41/F-42 同属"cfg 会话设置从对局快照剥离"，建议合并处理。

---

## 五、核验结论

| 分类 | 数量 | 说明 |
|---|---|---|
| 真问题（可复现定位 file:line） | **87** | NEW 5 + 持续↔前轮/队列 82；P0=0（无设备实测），P1=1（复盘 BACK 刚修项回归，桌面逐行+实跑），NEW 中 P2=1（旗/雷口径矛盾）、P3=3，其余 82 条持续项沿用台账 P2/P3 混合；均待人工核定。 |
| 跨域重复（归主域） | **10** | 已标「↔主域」，不在真问题中重复计数。 |
| ↔已修·表内不计 | **3** | F-22 / F-06 / purity 已修项登记。 |
| 撤回/降级（单列不计） | **1** | W-撤1（AI 门误伤首次点击担忧，Probe B 实跑证伪）。 |
| 未开域 | **0** | 10 域全开；D2/D4/D6/D7/D8/D10 NEW=0 如实标注（本轮聚焦 ROUND19 修复自身 + 玩家 UX，门禁/文档/渲染域多为持续项）。 |
| 候选合计 | 100（= 87 真 + 10 重复 + 3 表内不计；撤回另计 1） | 达到"100 候选"目标，未硬凑。 |

**分级口径**：P0=0（桌面诊断虽实跑 3 组探针，但均逻辑层，无设备崩溃/错位实例，按纪律不造 P0）。P1=1：`D9-N1r` ROUND19 刚修的 BACK 恢复被 `jni.rs:691` 无条件前置 `save_live_state()` 抵消（桌面 Probe A 逐行复现实证，触控出口对称正确反证）。NEW 中 P2=1：`D5-N2` 旗/雷可翻口径矛盾（Probe C 双场景实跑）；P3=3：`D9-N5`（暗棋 UX，原版规则限制）/ `D1-N1`（静默返回）/ `D3-N1`（SPEC §5.2 文档面）。持续项 82 条严重度沿用各轮台账（P2/P3 混合）。

### 本轮聚焦项结论（对应任务书五点）

| 任务书焦点 | 本轮结论 |
|---|---|
| ①复盘 BACK 恢复对称性 / cancel_popup 顺序 | **刚修项存在回归（P1）**：`jni.rs:691` 在 OnKey match 前无条件 `save_live_state()`，Replay 态下 `g.state` 已是回退历史步 → 把 live_state 覆盖成历史态；:703 的 `restore_live_and_reset_rp()` 再 take 这个被覆盖值，等于没恢复。Probe A 实跑 `eq(true_live)=false, eq(hist)=true`。`cancel_popup` 顺序本身正确（只恢复 mode/cfg/sound/screen），问题在前置 save。BACK 在 Replay 的 screen_snap 恢复回的是原覆盖屏（Game/IngameMenu），这部分正确。 |
| ②AI 回合门误伤首次点击 / vs_ai=0 | **担忧撤回**：Probe B1 完整循环 ×3 `player_blocked=0`，玩家决策点 turn=BLUE→门不拦；AI 应着同步在 OnTouch 内完成、turn 复位后才到下个触摸。B2 `vs_ai=false` `gate_true_count=0`。ROUND19 D9-N2 修复正确，无需改。 |
| ③暗棋不可翻子 UX | 确认"点了没反应"根因（D9-N5）：hidden 子画同一背面、点不可翻子 `jni.rs:1205` 静默 return 0。但**不能靠标记区分旗/雷**（泄露 rank 违反原版规则）；只能在帮助文案层面改善（P3 原版规则限制）。 |
| ④FIX_QUEUE 快清 | F-24/F-26/F-27 可低风险快清；F-21 需并发重构；F-23/F-25 真机收益低；F-41/F-42 合并处理；F-22 已修（本轮 entry 原子化坐实）。 |
| ⑤继续找玩家可感知问题 | 新发现 D5-N2（旗/雷可翻口径矛盾）：Probe C1 softlock（仅剩暗军旗+RED回合，未判困毙+不可翻+AI无着）、C2 提前终局（仅剩暗地雷，困毙判负但可翻）。SPEC §5.2 明确分层为"原版设计"，但 gameplay 出口不自洽，属玩家可感知的终局正确性缺陷。 |

---

## 六、Top P1 明细（1 条，供下轮修复输入）

| 序 | 编号 | 文件:行 | 实测 | 问题 | 修复建议（待人工核定 + 真机复验） |
|---|---|---|---|---|---|
| 1 | **D9-N1r (P1)** | `jni.rs:691`（OnKey match 前无条件 `save_live_state()`）对照 `:697-704`（Replay BACK 出口）、`:999/:1022`（触控出口对称正确）、`ui.rs:98-106`（cancel_popup 不碰棋盘/游标） | 桌面 Probe A 逐行复刻两 helper + 完整进入复盘→PREV→BACK 链：进入时 `eq(live)=true`，PREV 后 red@41=false（历史步），BACK 后 `restored=true eq(true_live)=false eq(hist)=true`，BACK 结果 red@41=false（应 true）。 | ROUND19 刚加的 BACK 恢复被前置无条件 save 抵消：玩家在复盘里回退几步后按 BACK，带历史棋盘回 Game，实时局面丢失、后续走子 push 到错误 replay 游标 → 复盘重放失败/悔棋错截。触控出口无此 save 故正确，形成"BACK 错、触控对"的不对称。 | 把 `save_live_state()` 移进 match 分支且**排除 Replay**（如 `if u.screen != ui::Screen::Replay { save_live_state(); }`），或改 `restore_live_and_reset_rp` 使用独立的"入复盘前 live 快照"槽（不被 :691 覆盖）。补桌面单测：rewind→PREV→BACK 后断言 `state==live_state` 且 `rp.cur==rp.count()`，并补触控出口同断言防回归。 |

> **P2 补充**：D5-N2（旗/雷口径矛盾）建议下轮一并核定——需对照 32 位原版规则二进制对"仅剩暗旗/暗雷"两种残局的真实处理（32 位 arm32_walkregress 加 case），据原版收敛三处口径（`can_flip`/`side_stalemated`/`ai_pick`），或在 SPEC §5.2 明确并补"仅剩暗旗且无已翻可动子"时的兜底（如强制判该方困毙或允许翻旗），消除 softlock 与提前终局。

---

## 七、方法论沉淀（本轮相对 ROUND_19 的改进）

1. **验"修复自身"而非只验"问题存在"**：ROUND19 的两条 P1 父会话已标"已修"，本轮不重复报原问题，而是逐行复刻修复后的执行顺序——抓出 `save_live_state()` 前置抵消 restore 的回归（D9-N1r）。证明"父会话标已修"≠"修复真生效"，需对称路径对账 + 实跑。
2. **正面证据也计数（撤回）**：任务书点②担忧 AI 门误伤，实跑证伪后**撤回计入**（W-撤1）而非忽略；避免"凡怀疑即报"的虚高。
3. **桌面探针忠实复刻 private helper**：jni.rs 的 helper 在 `#[cfg(android)]` 下桌面不可直接调，本轮在 example 中**逐字复刻 helper 函数体**（save/restore + cancel_popup 语义），保证结论对真实代码路径有效；临时例跑完即删保持树 clean。
4. **规则口径矛盾用双场景对照**：D5-N2 用 C1（暗旗）/C2（暗雷）两面镜像暴露 `can_flip` 与 `side_stalemated` 的相反结论，比单场景更有说服力；并诚实标注 SPEC §5.2 已将其列为"原版设计分层"，不夸大为未文档化的随意 bug。
5. **诚实 NEW 数量**：5 条 NEW 全部有 file:line + 实跑/逐行证据，82 条为前 19 轮持续项；D2/D4/D6/D7/D8/D10 NEW=0 如实标注，不为凑 100 编造；P0=0（无设备实测）。

---

## 父会话核验结论（待填）

> 本段由父会话在逐条打开当前文件核验后填写（本子代理不预写结论）。

---

## 父会话核验结论（2026-11-24）

逐条核验 5 条 NEW，修 2 条（P1 回归 + P2 softlock），其余撤回/转队列：

| 编号 | 发现 | 核验 | 处理 |
|---|---|---|---|
| P1 回归（复盘 BACK） | OnKey:691 无条件 save_live_state() 在 Replay 态把历史局面覆盖进 live_state→:703 restore 取到被污染值=没恢复 | ✅ 坐实（子代理 Probe A 逐行实证）| 已修：Replay 态跳过前置 save，保留进复盘时的真实实时局面 |
| P2 softlock（旗/雷可翻口径矛盾）| can_flip 排军旗 vs 困毙扫描算军旗可翻→仅剩暗军旗时不可翻+不判困毙+AI无着=卡死 | ✅ 坐实（子代理 Probe C 双场景实证）| 已修：按 ruleflip 原文暗棋所有背面子（含军旗）可翻，删 can_flip/ai_pick 的军旗排除；更新 spec §5.2；加 flip_flag_allowed_in_dark + 改 c_flip_all_hidden_including_flag；softlock 实测消除（can_flip=true/AI有候选=true）|
| W-撤1（AI 回合门）| 子代理 Probe B1/B2 撤回"门误伤正常流程"担忧 | 撤回 | 父会话交叉验证一致（4 轮循环玩家决策点均 turn=BLUE 门不拦）|
| UX（暗棋子分不清）| hidden 子画同背面，点不可翻子静默 | 标注 | 原版规则限制（画标记泄露 rank 违反规则），不修 |
| F-24/F-26/F-27 | 低风险队列项 | 转队列 | 后续清理 |

**回归**：clippy 0 警 + cargo test 127/6/1/8 全绿 + 全流程 G0-G7 PASS。
**注意**：军旗可翻改动回到原版 ruleflip「轮流翻棋定色」口径，消除了仅剩暗军旗时的 softlock。
