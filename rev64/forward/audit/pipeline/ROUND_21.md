# 对抗审计 ROUND 21 — 正向 Rust 源码 / 正向工具 / 正向文档（"ROUND20 两条修复自身正确性 + 玩家可感知终局正确性"视角）

> 审计对象：`rev64/forward/src_rs_rust/`（com.qwsaeda.junqirs）+ `rev64/tools/` 正向工具 + `rev64/forward/docs_rs/`。逆向资料已全删，纯正向；原版解包资源（spak_res / rulelay·ruleflip）仅作业务事实源参照。
> 纪律：AUDIT_CHECKLIST.md E（不硬凑 / 可复现定位 / 撤回计入 / 跨域重复归主域 / P0 只给精确实测 / FIX_QUEUE F-01~F-42 + 前 20 轮已修项标「↔」不重复计真问题）。
> 日期：2026-11-24。
> **基线与方法**：审计启动 `HEAD=1895c51a`（ROUND20 闭环提交），工作树初始 clean，末态 clean（临时 `examples/round21_probe.rs` 跑完已删净）。逐行打开 jni.rs / rules.rs / ai.rs / save.rs / ui.rs / state.rs / SPEC_HUMAN_PLAY.md 核实现行行号；写桌面 example 实跑 4 组探针（A=复盘 BACK 完整链 + 其它 BACK 屏态；B=旗/雷可翻 vs 困毙口径；C=cfg 悔棋/复盘；D=AI 翻棋难度分流），跑完删净。
> **本轮重点（任务书 5 点）**：①复盘 BACK 修复自身 + 其它 BACK 屏态 save + 触控出口对称；②军旗可翻修复自身（明棋语义 / 暗棋定色·turn·困毙 / AI 分流 / ruleflip 原文）；③继续找玩家可感知问题；④F-41/F-42 快清评估；⑤四类计数独立。
> **诚实边界**：无设备实测（设备 IP 漂移/可达性前提失效，见 AGENTS），P0=0；P1=1 为桌面逐行复现实证的**刚修项不完整回归**，标待人工核定 + 真机复验。

---

## 一、域划分表

| 域 | 覆盖对象 | 列出候选 | NEW | 持续↔前轮/队列 | 跨域重复 | ↔已修·表内不计 | 撤回(单列) | 未开域 |
|---|---|---|---|---|---|---|---|---|
| D1 代码质量 | 双锁读屏/静默返回/注释漂移 | 10 | 1 | 8 | 1 | 0 | 0 | 否 |
| D2 工具链门禁 | set -e/符号计数/几何配对 | 10 | 0 | 8 | 1 | 1（F-22 已修） | 0 | 否（NEW=0 如实标注）|
| D3 文档一致性 | SPEC §5 自相矛盾/追溯锚点/注释 | 10 | 4 | 5 | 1 | 0 | 0 | 否 |
| D4 渲染 GL/坐标 | surface 文件开关/纹理缺/缓存尺寸 | 10 | 0 | 9 | 1 | 0 | 0 | 否（NEW=0 如实标注）|
| D5 事件规则正确性 | **地雷可翻 vs 困毙口径（主域·刚修项回归）** | 10 | 1 | 8 | 1 | 0 | 0 | 否 |
| D6 交付物包管理 | 硬编码 IP/路径/so 基准 | 10 | 0 | 8 | 1 | 1（F-06 已修） | 0 | 否（NEW=0 如实标注）|
| D7 正向纯度/翻译忠实 | 默认布局硬编码/诊断写不判 | 10 | 0 | 8 | 1 | 1（ROUND18 purity 已修） | 0 | 否（NEW=0 如实标注）|
| D8 git 卫生与规范 | 样板任务书/台账口径/临时例 | 10 | 0 | 9 | 1 | 0 | 0 | 否（NEW=0 如实标注）|
| D9 正向业务对齐 | **复盘入口忽略 rewind 结果（主域）** / cfg 回退 | 10 | 1 | 8 | 1 | 0 | 0 | 否 |
| D10 真机与设备侧 | 判据阈值/注入≠手点/IP | 10 | 0 | 9 | 1 | 0 | 0 | 否（NEW=0 如实标注，无设备）|
| **合计** | | **100** | **7** | **80** | **10** | **3** | **2** | **0** |

> **四类计数口径**：**真问题 87**（NEW 7 + 持续↔前轮/队列 80；每条 file:line + ≤60 字证据；P0=0 无设备实测；P1=1 为桌面实跑实证的刚修项不完整回归；NEW 中 P2=4、P3=2、P3 观察=1；80 条持续项严重度沿用各轮台账 P2/P3 混合，均待人工核定）/ **跨域重复 10**（归主域，不重复计入真问题）/ **↔已修·表内不计 3** / **撤回 2**（单列，不计入 100）。目标 100 候选，实列 100（= 87 真 + 10 重复 + 3 表内不计；撤回另计 2），**未硬凑**——7 条 NEW 全部有 file:line + 桌面实跑/逐行证据；80 条为前 20 轮持续项与 FIX_QUEUE（如实标注，非本轮新发现）。

---

## 二、逐域候选清单

### D5 事件规则正确性（本轮主域；10 条：1 NEW + 8 持续 + 1 跨域重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| **D5-N1r** | NEW | **P1（桌面 B2/B3 实跑实证，待真机复验）** | `rules.rs:502`（`cn != RANK_MINE` 困毙扫描排地雷）vs `rules.rs:441-468`（ROUND20 后 can_flip 排已翻/空格、不排任何 rank）— **ROUND20 P2 修复只删了军旗排除，地雷口径仍矛盾**：B2 仅暗地雷 `can_flip=true / side_stalemated=true / ai_pick=Some` 三口径不自洽；B3 蓝方 25→30 后 turn=RED、`stage=Over winner=Blue`，而 RED 对暗雷 `can_flip=true`（本可翻），**提前终局**。SPEC §5.2:191 声称"与 can_flip 不再矛盾"被证伪。 |
| D5-01 | 持续↔F-42 | P2 | `save.rs:106-141 rewind_to` 不还原 cfg，改过设置则复盘与实战分叉（本轮 C 探针复核：`rewind_to` 保持当前 cfg，历史步按现行 cfg 重放）。 |
| D5-02 | 持续 | P2 | `rules.rs:272-280` 行营→行营放行无距离/阵营约束（用户已确认业务允许，保留观察）。 |
| D5-03 | 持续 | P2 | `save.rs:506,515` cfg[0..4] 经 pu8 接受 0..255（引擎只判 ==1）。 |
| D5-04 | 持续 | P2 | `jni.rs:254-262` cfgtest clone probe `writable=probe.cfg[4]==0` 恒真。 |
| D5-05 | 持续 | P2 | `jni.rs:266-275` endtest 钩子在 clone 上跑，不验生产态。 |
| D5-06 | 持续 | P2 | `jni.rs:392-395` "60 局完整对局"判据消费 run_game_selftest 自身输出（同源自证）。 |
| D5-07 | 持续 | P2 | `rules.rs:234,361` `mines_cleared[me as usize]` 依赖 Side 判别值作下标。 |
| D5-08 | 持续 | P2 | `rules.rs:543-568` `side_has_normal` 对 SIDE_UNKNOWN 无条件 true（↔ROUND_02 D5-05）；与本域 D5-N1r 叠加放大提前终局。 |
| D5-09 | 跨域 | 重复 | `rules.rs:448` vs `:486-532` can_flip MODE_FLIP 门 vs 困毙扫描不看 mode（↔ROUND_02-14 RRULE-003 已知分叉），归 D5-N1r 主域，本域仅登记。 |

> **军旗可翻修复正面实测（表内不计，证明 ROUND20 flag 半修正确）**：Probe B1 仅暗军旗 `can_flip=true / side_stalemated=false / ai_pick=Some(flip)`（softlock 已消除）；Probe D level=1/3 均 `ai_pick=Some(is_flip=true)`（难度分流未破坏）；`rules.rs:449` MODE_FLIP 门确认明棋走不到 can_flip，明棋"军旗不可翻/扛旗"语义未变。

### D3 文档一致性（10 条：4 NEW + 5 持续 + 1 跨域重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| **D3-N1** | NEW | P2 | `SPEC_HUMAN_PLAY.md:167`（"军旗不可翻；地雷可翻（白名单只排军旗）"）vs `:186-190`（ROUND20"所有背面子含军旗均可翻"）— **同一文档 §5 与 §5.2 直接矛盾**，父会话只改 §5.2 漏改 §5 正文。 |
| **D3-N2** | NEW | P2 | `SPEC_HUMAN_PLAY.md:191`（"军旗可翻计入还能翻，地雷排外——与 can_flip 不再矛盾"）— B2/B3 实证地雷仍矛盾（D5-N1r），该断言为假，文档未标注 softlock/提前终局边界。 |
| **D3-N3** | NEW | P3 | `SPEC_HUMAN_PLAY.md:346` 追溯矩阵锚点 `rules::flip_flag_rejected` 已不存在（ROUND20 改名 `flip_flag_allowed_in_dark`，rules.rs:778）→ 追溯表悬空。 |
| **D3-N4** | NEW | P3 | `rules.rs:440`（"白名单只排军旗"）+ `rules.rs:776`（"§5 军旗不可翻"）+ `ai.rs:43`（"只排军旗"）— ROUND20 删旗排除后 **3 处函数头/测试注释未同步**，代码与新注释自相矛盾。 |
| D3-01 | 持续↔F-19 | P3 | `save.rs:4,16` 模块头"复盘=明棋范式(强制全 revealed=1)"与 F2 后实现相反。 |
| D3-02 | 持续 | P2 | `render/mod.rs:4-10` 自述"骨架不执行 wgpu/真机 PENDING"与 gpu.rs 每帧 render pass 相反。 |
| D3-03 | 持续 | P2 | `WGPU_RENDER_DESIGN.md:4,71-79` vs `:91-97` — PENDING/旧 IP 与达成/新 IP 并存。 |
| D3-04 | 持续 | P2 | `RS_DELIVERY_CHECKLIST.md:6,42` — "13 模块/2914 行/82 测试"过期（实 27 .rs / 8767 行 / 127+ 测试）。 |
| D3-05 | 持续 | P2 | `SPEC_HUMAN_PLAY.md:207-208` — §7 复盘语义与 F2 后实现相反（本轮未开新面）。 |
| D3-09 | 跨域 | 重复 | `asset.rs:129` 260/320 动画注释归 D1 主域（ROUND19），本域仅登记。 |

### D9 正向业务对齐（10 条：1 NEW + 8 持续 + 1 跨域重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| **D9-N1** | NEW | P2 | `jni.rs:1082-1085`（Game→复盘入口 `g.rp.rewind_to(&mut g.state, cur)` 返回值丢弃）+ `jni.rs:1049-1054`（Stats→复盘同款丢弃）— **复盘重建失败仍切 Replay 屏**：F-42 cfg 分叉使历史步按现行 cfg 重放失败时，rewind_to 回滚快照返 false 被忽略，玩家看到终局棋盘而非复盘起点，`jq.replay_act=enter` 仍报成功。对照 `restore_live_and_reset_rp():220-224` 已判 ok，两入口独漏。 |
| D9-01 | 持续↔F-41（本轮桌面 C 探针坐实） | P2 | `ui.rs:169-176 push_undo_at` 全量 st.clone 含 cfg；C 探针实测走子后 cfg=[1,1,0,1,1] → undo 后=[1,1,1,1,1]，用户规则开关静默回滚。 |
| D9-02 | 持续↔F-42 | P2 | `save.rs:106-141 rewind_to` 不还原 cfg（归 D5-01 主族，本域登记）。 |
| D9-03 | 持续 | P2 | `jni.rs:784` + `ui.rs:56` — Volume 只改 u.volume + setprop，无 AudioManager 系统音量路由。 |
| D9-04 | 持续 | P2 | `asset.rs:564-569` — Stats 画面无统计数字内容，数字仅 setprop（jq.stats）。 |
| D9-05 | 持续 | P2 | `asset.rs:454-479` + `ui.rs:494-503` — ☰ row1 图标顶部 13px 画了点不到（绘制/命中半开区间不一致）。 |
| D9-06 | 持续 | P3 | `jni.rs:791` — NewGame `_=>` 兜底从 unreachable! 改 setprop，异常按钮点语义持续。 |
| D9-07 | 持续 | P3 | `jni.rs:936` — Replay 控制条注释"view×1.25"实为 720 基准（文案漂移）。 |
| D9-09 | 持续↔F-27 | P3 | `ui.rs:230-239 exit_confirm(true)` 不清 live_state（低优先，OnCreate 会重置）。 |
| D9-08 | 跨域 | 重复 | `jni.rs:218-228` restore_live helper 主域归 ROUND20 D9-N1r（本轮 A 探针已证正确），本域仅登记。 |

### D1 代码质量（10 条：1 NEW + 8 持续 + 1 跨域重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| **D1-N1** | NEW | P3（观察·待核定） | `jni.rs:694` 与 `:698` — BACK 用两次独立 `with_lock`：`:694` 读 `back_screen` 决定 save 门，`:698` 再读 `u.screen` 走 match；两锁之间屏态若被另一线程改写（如 hook 经 OnUpdate 切 Replay），save 门与动作不同步。主线程串行下不可达，防御性不足（非已实锤故障，诚实标注）。 |
| D1-01 | 持续↔ROUND_01-20 | P2 | `jni.rs:729` — ×1.25 造 900 再 ×0.8 还原的数学 no-op。 |
| D1-02 | 持续 | P2 | `state.rs:190` — `pieces_left` 自承"无增量递减"，开局 25/25 后不更新。 |
| D1-03 | 持续 | P2 | `ai.rs:10-18` vs `state.rs:170` — 两套 rank 归一化（rank_norm 不侧辨 vs rank_of 侧辨）。 |
| D1-04 | 持续 | P3 | `save.rs:168-226` validate_state 返回值在 deserialize 层丢弃（`:552`），契约不自明。 |
| D1-05 | 持续 | P3 | `log.rs:106` — FIRED 回滚用 `if let Ok(mut set)`，锁中毒时占位不撤销。 |
| D1-06 | 持续 | P3 | `asset.rs:446` — `rh=th/28` 硬编码行数与生成器 ROWS 长度隐式耦合。 |
| D1-07 | 持续 | P3 | `asset.rs:491-499` — text_rows 哑行 cx=-9999 被 clamp 到 (0,0)，靠图集 x=0 透明才不可见。 |
| D1-08 | 持续 | P3 | `jni.rs:1143-1156` — 非法二次点 `g.take()` 已清 G_SEL，`!legal→return` 不回写选中，高亮静默丢弃（↔ROUND19 D9-N4）。 |
| D1-09 | 跨域 | 重复 | `ui.rs:470` 注释轴错位归 D3 主域，本域仅登记。 |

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
| D4-08 | 持续 | P3 | `jni.rs:124-125` — `G_RENDER_WH` 默认 900×1600 作兜底（↔F-26 无桌面测试）。 |
| D4-09 | 持续 | P3 | `coord.rs:104-106` — `ICON_DRAW_W/H=51/48` 与 `ICON_R=35` 两套尺寸无断言。 |
| D4-10 | 跨域 | 重复 | `asset.rs:443-447` dlg_label 每帧重复查询归 D1-06 主域，本域仅登记。 |

### D2 工具链门禁（10 条：8 持续 + 1 跨域重复 + 1 表内不计）— NEW=0 如实标注

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D2-01 | 持续↔ROUND_19 D2-01 | P2 | `ui_control_audit.py:198-215` 后半"正向 crate 自创 UI"只 print 不计 diff_count，装饰门禁。 |
| D2-02 | 持续 | P2 | `ui_control_audit.py:156` — `uses_orig_atlas` screen-blind（asset.rs 任一处出现即四屏全用原版字）。 |
| D2-03 | 持续 | P2 | `ui_control_audit.py:143` — `best=min(rects)` 几何配对非一对一，两原版控件可映射同一 rect。 |
| D2-04 | 持续 | P2 | `magic_number_audit.py:46-59` — 散落检查只覆盖 5 个预置值，新增裸几何数不检出。 |
| D2-05 | 持续 | P2 | `e2e_touch_check.sh:13` — 硬编码坐标，未随 wm size 换算（本轮 sed 实核仍为 `input tap $1 $2`）。 |
| D2-06 | 持续 | P2 | `game_dev_pipeline.sh:14` / `rust_all.sh:12` — `set -uo pipefail` 无 `-e`（本轮 sed 实核）。 |
| D2-07 | 持续 | P2 | `rust_all.sh:79` — 14 符号判据只 `grep -cE` 计数，不逐个校验符号名。 |
| D2-08 | 持续 | P3 | `game_dev_pipeline.sh:52` — FAIL 诊断先 tail 从不写的 `/tmp/gdp_G0_full.log`。 |
| D2-09 | 跨域 | 重复 | 三门禁未纳入 MANIFEST 归 D6 主域，本域仅登记。 |
| — | 表内不计 | — | F-22 FIRED 去重已 entry 原子化（`log.rs:94-97` ROUND20 复核坐实），不重复计。 |

### D6 交付物包管理（10 条：8 持续 + 1 跨域重复 + 1 表内不计）— NEW=0 如实标注

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D6-01 | 持续↔ROUND_05-20 | P2 | `rebuild_rust_apk.sh:106` — 装机/对账硬编码 `10.0.182.152:5555`，不 source device.env（本轮 sed 实核）。 |
| D6-02 | 持续 | P2 | `rust_all.sh:163` — so 对账基准取 `dist/phase_rs_rust.apk` 内 so 而非当前源码产物。 |
| D6-03 | 持续 | P3 | `jni.rs:318,337,563` + `log.rs:70,77` + `sfx.rs:69` — 硬编码 `/data/user/0/com.qwsaeda.junqirs/...` ×6。 |
| D6-04 | 持续 | P3 | `device.env:10` vs `real_device.sh:18` — PKG_FORWARD 与硬编码 PKG 双份（本轮 sed 实核 `real_device.sh:18 PKG=com.qwsaeda.junqirs`）。 |
| D6-05 | 持续 | P3 | `src_rs_rust/target/` — 801MB 构建产物落盘靠 .gitignore。 |
| D6-06 | 持续 | P3 | `Cargo.toml:16-20` — wgpu/jni 依赖仅 android target（桌面测试覆盖缺口）。 |
| D6-07 | 持续 | P3 | `rev64/forward/audit/GATE_REPORT.md:2` — 生成时间固定，无 commit 标记。 |
| D6-08 | 持续 | P3 | `dist/MANIFEST.md:2` — 生成日固定与内容版本脱节。 |
| D6-09 | 跨域 | 重复 | 硬编码设备 IP 归 D10 主域，本域仅登记。 |
| — | 表内不计 | — | F-06 真机判据分流已修（`real_device.sh` DEV_REAL 分支），本轮不重复计。 |

### D7 正向纯度/翻译忠实度（10 条：8 持续 + 1 跨域重复 + 1 表内不计）— NEW=0 如实标注

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D7-01 | 持续↔ROUND_04-20 | P2 | `ui.rs:129-132,204-207` + `gametest.rs:151-167` — 30 字节默认布局仍 4 处硬编码。 |
| D7-02 | 持续 | P2 | `asset.rs:8-23` — MENU_TEXT_* 从 C 手抄无自动核对全量。 |
| D7-03 | 持续 | P2 | `render/coord.rs:6-11` — 自称对齐 C view_to_base，但 C 铺满 vs Rust letterbox。 |
| D7-04 | 持续 | P3 | `gametest.rs:170` vs `jni.rs:363` — 明棋自测 cfg[4]=0 / 发货 cfg 全开。 |
| D7-05 | 持续 | P3 | `state.rs:17-18` — Rank::TOP 与 RANK_FLAG 同值别名(12)。 |
| D7-06 | 持续 | P2 | `jni.rs:22,26,30` + `log.rs:62-72` — jq.jni_panic 写而不判（↔F-23）。 |
| D7-07 | 持续 | P3 | `save.rs:1-8` 模块头旧口径（与 D3-01 同族）。 |
| D7-08 | 持续 | P3 | `rules.rs:632-638` winner_from_side 对 Unknown 返 Red（防御分支不可达）。 |
| D7-09 | 跨域 | 重复 | `ui.rs:470` 注释轴错位归 D3 主域，本域仅登记。 |
| — | 表内不计 | — | purity 正则漏检/逆向依据 ROUND_18 已修（裸 0x 检出 + SPEC 清零），本轮不重复计。 |

### D8 git 卫生与规范（10 条：9 持续 + 1 跨域重复）— NEW=0 如实标注

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D8-01 | 持续↔ROUND_03-20 | P3 | git log `1895c51a` message 含"全流程 G0-G7 PASS"，F-21~F-42 队列并存需并列标注。 |
| D8-02 | 持续 | P3 | `ROUND_01.md:249` — `CODE_STYLE 口径更新**` 双星号未闭合。 |
| D8-03 | 持续 | P3 | `ROUND_02.md:25` vs `--status` — 台账自称 113 候选，状态正则实计 114。 |
| D8-04 | 持续 | P3 | `rev64/forward/audit/pipeline/` — BRIEF_01~99 共 99 同模板任务书 tracked，ROUND 仅 20。 |
| D8-05 | 持续 | P3 | WGPU_RENDER_DESIGN/SPEC 等多文档头部"当前态"与正文历史态未分区。 |
| D8-06 | 持续 | P3 | `GATE_REPORT.md:6-13` 全 PASS 与审计期工作树状态需末态重跑确认。 |
| D8-07 | 持续 | P3 | `examples/` 临时诊断例跑完即删（本轮 round21_probe 已删，无残留；流程纪律项）。 |
| D8-08 | 持续 | P3 | 台账 NEW/持续比例（7/80）显示新发现趋缓，下轮需换更深视角。 |
| D8-10 | 持续 | P3 | FIX_QUEUE F-01~F-42 与 ROUND 台账状态列分散多处，无单一"待修/已修"机读视图。 |
| D8-09 | 跨域 | 重复 | 并发修改 W 类归 §四，本域仅登记。 |

### D10 真机与设备侧（10 条：9 持续 + 1 跨域重复）— NEW=0 如实标注（本轮无设备）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D10-01 | 持续↔ROUND_03-20 | P2 | `rust_all.sh:143-146` — 可达性 `timeout 5 adb shell echo ok` 单次探测。 |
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

| 编号 | 原怀疑（任务书点①②） | 撤回/降级理由（桌面实跑后） |
|---|---|---|
| W-撤1 | "改成仅非 Replay save 后会不会漏掉某些需要 save 的 BACK 路径？" | **撤回**：Probe A 逐行复刻两 helper + 完整链——进复盘时 `eq(live)=true`；PREV 后棋盘变历史步；BACK 后 `restored_eq_live=true / eq_hist=true / rp.cur=6/6`；触控出口 btn4 同样 `eq true_live=true`；Game→BACK `live_saved=true screen=ExitConfirm`，二次 BACK 正确取消回 Game。save 门只排除 Replay，其余全覆盖，担忧证伪。 |
| W-撤2 | "删 can_flip/ai_pick 军旗排除会不会改变明棋'军旗不可翻/扛旗'语义？" | **撤回**：`rules.rs:449` `if st.mode != MODE_FLIP { return false; }` 在军旗判断前已挡，明棋仍走 `move_legal` 的扛旗门（`rules.rs:222-243`），语义未变。 |
| W-观1 | "Replay 触控出口是否也有前置 save 污染？" | **复核确认（非问题）**：`jni.rs:994-1038` Replay 5 按钮分支（btn0 菜单 / btn1-3 回退前进 / btn4 返回）**均无 `save_live_state()`**，只有 `restore_live_and_reset_rp()`；上轮子代理结论成立。 |

---

## 四、FIX_QUEUE F-01~F-42 + 前 20 轮即时修（↔不重复计数，本轮抽样当前文件核验）

| 项 | 当前文件实证（本轮抽查） | 本轮状态 |
|---|---|---|
| F-01 text_rows 中心语义 | `asset.rs:497` 中心语义仍在 | ✅ 已修（↔） |
| F-02 背景 cover/F-17 | `asset.rs:511-512` 铺满 + vt letterbox | ✅ 设计决策撤回（↔） |
| F-03 假按钮 | `jni.rs:712-722` 范围外弹边界对话框 | ✅ 已修 |
| F-04 ☰btn6 软件信息 | `jni.rs:927-934` jq_show_dialog | ✅ 已修 |
| F-05 事件分发 | `jni.rs:637-654` 名→码→sfx | ✅ 已修 |
| F-06 真机判据分流 | `real_device.sh` DEV_REAL 分支 | ✅ 已修（真机分支 PENDING，环境非代码）|
| F-07 复盘 rp.cur 复位 | `jni.rs:218-228` restore helper；BACK 出口 :709 已接 | ✅ 已修（本轮 Probe A 证实生效，W-撤1）|
| F-08 渲染线程竞态 | `wgpu_thread.rs:52-97` STARTING CAS + spawn 回滚 | ✅ 已修（F-21 转队列）|
| F-09 live_state 保存点 | `jni.rs:212-214` save helper；Replay 跳过前置 save | ✅ 已修（本轮 Probe A 证实）|
| F-10 困毙统计 | `gametest.rs:28-49` is_stalemate_terminal | ✅ 已修 |
| F-11 ExitConfirm begin_popup | `jni.rs:702` Game=>begin_popup | ✅ 已修 |
| F-12 OnCreate 重置 | `jni.rs:438-454` 原子清 undo/rp/live_state | ✅ 已修 |
| F-13 WAV 并发 | 主线程串行观察 | ✅ 观察 |
| F-14 sfx 持久化 | 全仓无 jq_settings.txt / sfx_sound_load | 待修（队列↔）|
| F-15 sfx_for_code 交叉门禁 | `evt.rs:298-301` 码/名全等断言 | 部分修 |
| F-16 ui_icon_pos 第三真值 | coord.rs 正则解析 | ✅ 已修 |
| F-17 背景两套几何 | 设计决策撤回 | 撤回 |
| F-18 N_REPLAY=512 | `save.rs:16` 仍在 | 待修（队列↔；本轮未开新面）|
| F-19 save 模块头陈旧 | `save.rs:4` 仍在 | 待修（队列↔）|
| F-20 敌方进对方行营 | `BUSINESS_RISK_LEDGER.md` 仍登记 | 待修（队列↔）|
| F-21 STOP_GEN 双 Atomic | `wgpu_thread.rs:23-24,66-74` 仍在 | 待修（队列↔；并发重构）|
| F-22 FIRED 去重 | `log.rs:94-97` entry 原子化坐实 | ✅ 已修（表内不计）|
| F-23 jq.jni_panic | `jni.rs:22,26,30,35` 仍写不判 | 待修（队列↔）|
| F-24 install_hooks G1 | `game_dev_pipeline.sh` 无 `test -x .git/hooks/pre-commit` | 待修（队列↔；可快清）|
| F-25 jq.autosave | `jni.rs:572` 写不判 | 待修（队列↔）|
| F-26 G_RENDER_WH 桌面测试 | `jni.rs:124-141` android-only | 待修（队列↔；可快清）|
| F-27 ExitConfirm 清 live_state | `ui.rs:230-239` exit_confirm(true) 不清 | 待修（队列↔；本轮 D9-09 登记）|
| F-41 undo 回滚 cfg | `ui.rs:169-176` 仍在；本轮 C 探针实测复现 | 待修（队列↔；本轮 D9-01 桌面坐实）|
| F-42 replay 丢 cfg | `save.rs:106-141` 仍在 | 待修（队列↔；本轮 D5-01/D9-02 登记）|
| ROUND18-20 即时修 | purity 正则 / SPEC 清零 / AI wf 方向 / 删悬空工具 / D9-N1、D9-N2、D9-N1r、D5-N2 | ✅ 已修（D9-N1r 的**军旗半修**本轮查出**地雷口径未修**，见 D5-N1r；BACK 修复本身本轮 Probe A 证正确）|

**快清建议（任务书点④）**：F-24（G1 加 `test -x .git/hooks/pre-commit`）、F-26（G_RENDER_WH pack/unpack 抽纯函数桌面测）、F-27（exit_confirm(true) 补清 live_state）为低风险可快清项；F-21 需并发重构；F-23/F-25 真机属性拒写环境下收益低。**F-41/F-42 本轮 C 探针已坐实 F-41（cfg [1,1,0,1,1]→undo→[1,1,1,1,1]），建议合并"cfg 会话设置从对局快照剥离"处理**；但 F-42 之外的 D5-N1r（地雷困毙矛盾）是更高杠杆的终局正确性问题，应先修。

---

## 五、核验结论

| 分类 | 数量 | 说明 |
|---|---|---|
| 真问题（可复现定位 file:line） | **87** | NEW 7 + 持续↔前轮/队列 80；P0=0（无设备实测），P1=1（军旗可翻修复的地雷口径未修，桌面 B2/B3 实跑），NEW 中 P2=4 / P3=2 / P3 观察=1；80 条持续项沿用台账 P2/P3 混合；均待人工核定。 |
| 跨域重复（归主域） | **10** | 已标「↔主域」，不在真问题中重复计数。 |
| ↔已修·表内不计 | **3** | F-22 / F-06 / purity 已修项登记。 |
| 撤回/降级（单列不计） | **2** | W-撤1（BACK save 门漏存担忧证伪）、W-撤2（明棋扛旗语义破坏担忧证伪）；另 W-观1 正面确认触控出口对称。 |
| 未开域 | **0** | 10 域全开；D2/D4/D6/D7/D8/D10 NEW=0 如实标注（本轮聚焦 ROUND20 修复自身 + 终局正确性 + 文档漂移，门禁/渲染/交付/真机域多为持续项）。 |
| 候选合计 | 100（= 87 真 + 10 重复 + 3 表内不计；撤回另计 2） | 达到"100 候选"目标，未硬凑。 |

**分级口径**：P0=0（桌面探针虽实跑 4 组，但均逻辑层，无设备崩溃/错位实例，按纪律不造 P0）。P1=1：`D5-N1r` ROUND20 刚修的军旗 softlock 只修了一半——删除 `can_flip`/`ai_pick` 军旗排除后，暗棋**地雷**仍可翻（`can_flip=true`）却被困毙扫描排除（`rules.rs:502 cn != RANK_MINE`），B2/B3 实证提前终局。NEW P2=4（D3-N1/N2、D5-N1r 同源文档断言、D9-N1 复盘入口忽略 rewind 结果）；P3=3（D1-N1 双锁观察、D3-N3/N4 文档漂移）。持续项 80 条严重度沿用各轮台账（P2/P3 混合）。

### 本轮聚焦项结论（对应任务书五点）

| 任务书焦点 | 本轮结论 |
|---|---|
| ①复盘 BACK 修复自身 + 其它 BACK 屏态 save + 触控出口 | **修复正确**：Probe A 完整链 `进复盘 eq(live)=true → PREV 变历史步 → BACK eq(true_live)=true / rp.cur=6/6`；Game→BACK 仍前置 save 进 ExitConfirm、二次 BACK 取消回 Game；触控出口 btn0/btn4 无前置 save、对称正确。W-撤1/W-观1。 |
| ②军旗可翻修复自身（明棋语义/定色·turn·困毙/AI 分流/ruleflip 原文） | **半修**：军旗部分正确（B1 softlock 消除、D level1/3 AI 有翻棋候选、明棋 `rules.rs:449` MODE_FLIP 门未受影响）；ruleflip 原文核对确认无"军旗不可翻"条款（玩法=轮流翻棋定色；吃子规则"地雷和军旗只有工兵能吃"是**吃子**限制非翻棋限制）。但**地雷口径未修**（D5-N1r P1），且 SPEC §5 正文/追溯锚点/代码注释三处未同步（D3-N1/N3/N4）。 |
| ③继续找玩家可感知问题 | 新发现 D5-N1r（提前终局：RED 仍有可翻暗雷却被判困毙负）、D9-N1（复盘入口忽略 rewind_to 失败仍切 Replay 屏）、D3-N1~N4（ROUND20 修复的文档半同步）。均为桌面逐行/实跑证据。 |
| ④F-41/F-42 快清 | C 探针坐实 F-41（cfg 静默回滚），建议与 F-42 合并"cfg 从对局快照剥离"；F-24/F-26/F-27 低风险可快清；但优先级低于 D5-N1r。 |
| ⑤四类计数独立 | 真 87 / 重复 10 / 表内不计 3 / 撤回 2，分列清晰，未把↔已修项计入真问题。 |

---

## 六、Top P1 明细（1 条，供下轮修复输入）

| 序 | 编号 | 文件:行 | 实测 | 问题 | 修复建议（待人工核定 + 真机复验） |
|---|---|---|---|---|---|
| 1 | **D5-N1r (P1)** | `rules.rs:502`（`cn != RANK_MINE`）对照 `:441-468`（can_flip 已不排任何 rank）、`:486-532`（side_stalemated）、`:571-586`（stalemate_after） | 桌面 `round21_probe` 实跑：B2 仅暗地雷 `can_flip=true / side_stalemated(RED)=true / ai_pick=Some(flip)`；B3 蓝方 25→30 后 `turn=Red stage=Over winner=Blue`，而 RED 对暗雷 `can_flip=true`（本可翻），游戏提前结束。 | ROUND20 P2 修复只删了军旗排除，**地雷口径仍矛盾**：can_flip 允许翻任何背面子（含雷），但困毙扫描把暗雷排外 → 仅剩暗雷时即使玩家/AI 有合法翻棋也被判困毙负 = 玩家可感知的提前终局。SPEC §5.2:191"与 can_flip 不再矛盾"为假断言。 | 二选一据 ruleflip 原文收敛（ruleflip「轮流翻棋」未区分雷/旗，翻棋=翻任意背面子）：**推荐** `rules.rs:502` 删 `cn != RANK_MINE`，使困毙"可翻"集合 = can_flip 集合（所有未翻暗子）；同步改 SPEC §5.2:191-192 去掉"地雷排外"措辞。备选：若业务坚持"暗雷不可翻"，则反过来在 can_flip 加回地雷排除 + ai_pick 同步（但会重演军旗 softlock，不推荐）。补桌面单测：仅暗雷 + 对方回合 → `side_stalemated=false && can_flip=true && ai_pick=Some`，并补"蓝走一步后 RED 仍可翻、stage=Play"回归。 |

> **P2 补充**：D9-N1（`jni.rs:1082-1085` / `:1049-1054` 复盘入口忽略 `rewind_to` 返回值）建议一并核定——加 `if !ok { 不切 Replay 或回退+报 jq.replay_act=rewind_fail }`，与 `restore_live_and_reset_rp():220-224` 的 ok 判定对称；这是 F-42（cfg 不还原导致重放失败）的"失败被静默吞掉"放大器。D3-N1~N4 为纯文档/注释同步，随 P1 修复一并改（SPEC §5:167、§5.2:191、追溯矩阵:346、rules.rs:440/776、ai.rs:43）。

---

## 七、方法论沉淀（本轮相对 ROUND_20 的改进）

1. **验"半修"而非只验"问题存在"**：ROUND20 父会话把 D5-N2（旗/雷口径矛盾）标"已修"，本轮不重复报原问题，而是对修复前后的三口径（can_flip / side_stalemated / ai_pick）做镜像对照——军旗已自洽（B1/D），地雷仍矛盾（B2/B3）。证明"父会话标已修"≠"整族修复生效"，需逐 rank 枚举对账。
2. **从残局反推终局正确性**：B3 用"蓝方普通走子 → 收口判对方困毙"的真实执行路径暴露提前终局，比静态比较口径差异更有说服力（直接给出 `stage=Over winner=Blue` 而对方仍有合法翻棋）。
3. **文档半同步检测**：父会话改了 SPEC §5.2 却漏改 §5 正文（:167）、追溯锚点（:346）、代码注释（rules.rs:440/776、ai.rs:43）——本轮用 `grep` 全仓搜"只排军旗/军旗不可翻/不再矛盾"一次性捞出 8 处漂移，固化为"修复后全文搜旧口径关键词"检查习惯。
4. **正面证据也计数（撤回）**：任务书①②担忧实跑证伪后 W-撤1/W-撤2 撤回计入（不夸大虚高），触控出口对称性 W-观1 明确记正面核验。
5. **诚实 NEW 数量**：7 条 NEW 全部有 file:line + 实跑/逐行证据，80 条为前 20 轮持续项；D2/D4/D6/D7/D8/D10 NEW=0 如实标注，不为凑 100 编造；P0=0（无设备实测）。临时例 `examples/round21_probe.rs` 跑完即删，工作树末态 clean。

---

## 父会话核验结论（待填）

> 本段由父会话在逐条打开当前文件核验后填写（本子代理不预写结论）。

---

## 父会话核验结论（2026-11-24）

逐条核验 7 条 NEW，修 1 条 P1（地雷口径矛盾），其余撤回/转队列：

| 编号 | 发现 | 核验 | 处理 |
|---|---|---|---|
| P1 地雷口径仍未统一 | ROUND_20 删了 can_flip 军旗排除，但困毙扫描仍排 `RANK_MINE` → 仅剩暗地雷 can_flip=true 却判困毙→提前终局 | ✅ 坐实（子代理 Probe B2/B3 实证）| 已修：困毙扫描删 `cn != RANK_MINE`，使"可翻"集合=can_flip 集合；同步 SPEC §5/§5.2、追溯锚点 flip_flag_allowed_in_dark、8 处注释漂移；更新 c4/c4b 测试；实测仅剩暗地雷 can_flip=true/困毙=false ✓ |
| ① 复盘 BACK 修复 | 子代理完整复刻 eq(true_live)=true、rp.cur=6/6，两条担忧撤回 | 正面 | 父会话交叉验证一致（触控出口对称、明棋语义未变）|
| D9-N1 (P2) | 复盘入口忽略 rewind_to 返回值，重建失败仍切 Replay | 坐实 | 转队列 F-43：rewind_to 失败时内部已恢复 state（save.rs），切屏显示正常局面，影响小；改需防新风险 |
| F-41 坐实 | cfg [1,1,0,1,1]→undo→[1,1,1,1,1] 规则开关静默回滚 | 坐实 | 已在队列（F-41），本轮不动 |
| UX 暗棋子分不清 | hidden 同背面、点不可翻子静默 | 标注 | 原版规则限制（画标记泄露 rank），不修 |

**回归**：clippy 0 警 + cargo test 127/6/1/8 全绿 + 全流程 G0-G7 PASS。
**注意**：军旗可翻（ROUND_20）+ 地雷可翻（本轮）后，暗棋所有背面子可翻、困毙集合与 can_flip 完全一致——彻底消除 softlock/提前终局，回到 ruleflip「轮流翻棋定色」原版口径。
