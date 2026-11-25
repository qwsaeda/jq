# 对抗审计 ROUND 23 — 正向 Rust 源码 / 正向工具 / 正向文档（"ROUND22 两修复自验 + 四端口径第四处补齐 + 第五判定点搜索"视角）

> 审计对象：`rev64/forward/src_rs_rust/`（com.qwsaeda.junqirs）+ `rev64/tools/` 正向工具 + `rev64/forward/docs_rs/`。纯正向；原版解包规则文本（rulelay/ruleflip）仅作业务事实源参照。
> 纪律：AUDIT_CHECKLIST.md E（不硬凑 / 可复现定位 / 撤回计入 / 跨域重复归主域 / P0 只给精确实测 / FIX_QUEUE F-01~F-43 + 前 22 轮已修项标「↔」不重复计真问题）。
> 日期：2026-11-25。
> **基线与方法**：审计启动 `HEAD=4ba10fc1`（ROUND22 闭环提交，含父会话"删 ai.rs 拒吃暗子 + 困毙扫描加 mode 门 + SPEC §9 同步"），工作树初始 clean，末态 clean（临时 `examples/r23_probe.rs` / `r23_trace.rs` / `r23_stale.rs` 跑完已删净）。逐行打开 `rules.rs`(942) / `ai.rs`(280) / `state.rs`(286) / `save.rs`(643) / `ui.rs`(580) / `rprobe.rs`(356) / `gametest.rs`(289) / `jni.rs`(1381, android_impl 段) / `tests/ai_pick_decision_check.rs`(90) / `SPEC_HUMAN_PLAY.md` 核实现行行号；写桌面 example 实跑 **4 组探针**（S1 四端口径含第四处玩家触摸路径；S2 第五判定点=隐藏雷/旗攻击门；S3 ROUND22 修复①自验；S4 修复②自验；S5 F-41/F-42/F-43 复现；另 `r23_trace` 追踪 60 局自测；`r23_stale` 验证旧 AI 测试假绿）。
> **本轮重点（任务书 3 点）**：①四端口径（can_flip / side_stalemated / ai_pick 翻棋候选 / 玩家 OnTouch dark_flip_now）补第四处并搜第五处；②ROUND22 两修复自身正确性；③F-41/F-42/F-43 快清价值 + 玩家可感知问题。
> **诚实边界**：无设备实测（设备 IP 漂移/可达性前提失效，AGENTS），P0=0；P1=1 为桌面逐行 + 决定性构造实证的**第五判定点口径矛盾**，标待人工核定 + 真机复验。

---

## 一、域划分表

| 域 | 覆盖对象 | 列出候选 | NEW | 持续↔前轮/队列 | 跨域重复 | ↔已修·表内不计 | 撤回(单列) | 未开域 |
|---|---|---|---|---|---|---|---|---|
| D1 代码质量 | 死分支/距离奖励/注释漂移 | 10 | 1 | 8 | 1 | 0 | 0 | 否 |
| D2 工具链门禁 | **旧 AI 测试假绿（主域 NEW）** / 60 局全 Draw 判据 | 10 | 2 | 7 | 1 | 0 | 0 | 否 |
| D3 文档一致性 | **SPEC §3/§5.2 内部矛盾（主域 NEW）** / §9 残留 | 10 | 3 | 6 | 1 | 0 | 0 | 否 |
| D4 渲染 GL/坐标 | surface 文件开关/纹理缺/缓存尺寸 | 10 | 0 | 9 | 1 | 0 | 0 | 否（NEW=0 如实标注）|
| D5 事件规则正确性 | **第五判定点：雷/旗攻击门 peek 未翻暗子（主域 P1）** / 脏档 winner | 10 | 2 | 7 | 1 | 0 | 0 | 否 |
| D6 交付物包管理 | 硬编码 IP/路径/so 基准 | 10 | 0 | 8 | 1 | 1（F-06） | 0 | 否（NEW=0 如实标注）|
| D7 正向纯度/翻译忠实 | 默认布局硬编码/诊断写不判 | 10 | 0 | 8 | 1 | 1（purity 已修）| 0 | 否（NEW=0 如实标注）|
| D8 git 卫生与规范 | 台账样板/临时例/标题重复 | 10 | 0 | 9 | 1 | 0 | 0 | 否（NEW=0 如实标注）|
| D9 正向业务对齐 | F-41/F-42/F-43 cfg 分叉 / 选中不可动子 | 10 | 0 | 9 | 1 | 0 | 0 | 否（NEW=0 如实标注）|
| D10 真机与设备侧 | 判据阈值/注入≠手点/IP | 10 | 0 | 9 | 1 | 0 | 0 | 否（NEW=0 如实标注，无设备）|
| **合计** | | **100** | **8** | **80** | **10** | **2** | **4** | **0** |

> **四类计数口径**：**真问题 88**（NEW 8 + 持续↔前轮/队列 80；每条 file:line + ≤60 字证据；P0=0 无设备实测；P1=1 桌面决定性构造，NEW 中 P2=2 / P3=5）/ **跨域重复 10**（归主域，不重复计入真问题）/ **↔已修·表内不计 2** / **撤回/降级 4**（单列，不计入 100）。目标 100 候选，实列 100（= 88 真 + 10 重复 + 2 表内不计；撤回另计 4），**未硬凑**——8 条 NEW 全部有 file:line + 桌面实跑/逐行证据；80 条为前 22 轮持续项与 FIX_QUEUE（如实标注，非本轮新发现）。

---

## 二、逐域候选清单

### D5 事件规则正确性（本轮主域；10 条：2 NEW + 7 持续 + 1 跨域重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| **D5-N1** | NEW | **P1（桌面 Probe S2 决定性构造，待真机复验）** | `rules.rs:222-243`（暗棋 cfg4 雷/旗攻击门用 `rank_of(dst)` **无 `dst.revealed` 门**）vs `rules.rs:449,463-467`（can_flip 对未翻子放行）+ `rules.rs:498-508`（困毙扫描计未翻可翻）+ `jni.rs:1132-1136`（玩家 dark_flip_now 调 can_flip）+ `SPEC_HUMAN_PLAY.md:175`（"未翻暗子目标 可撞"）— **同一未翻暗子：可翻/未困毙/可点，但撞它按隐藏真 rank 静默拒绝**。Probe S2：BLUE 已翻 rank1@25 邻 UNKNOWN 未翻子@26，`hidden_rank=1 → can_move=true`；`=11(雷)/12(旗) → can_move=false, can_flip=true, stalemated(BLUE)=false`；工兵撞暗雷 can_move=true、撞暗旗 false（mc<3）。玩家点已翻非工兵撞暗雷/暗旗**静默无响应 + 可据"能否点动"反推暗子真 rank（信息泄露）**；这也是**第五处判定点**（ROUND22 只扫四处，漏此门）。 |
| **D5-N2** | NEW | P3（静态 + ai_enabled 门实测）| `jni.rs:141-145`（`ai_enabled` 只查 turn/stage/vs_ai，无 `winner==None` 守卫）+ `save.rs:512-513`（stage/winner 独立反序列化，无交叉校验）+ `rules.rs:151-155`（move_legal 只查 `stage!=Play` 拒）— 脏档 `stage=Play,winner=Red` 可读且 AI 继续走子/切 turn；`on_draw/on_stalemate` 的 winner 双守卫只能防"覆盖已决胜负"，防不了"已决后仍走子"。待人工核定（仅脏档可达）。 |
| D5-01 | 持续↔F-42/F-43（ROUND22 Probe D 坐实）| P2 | `save.rs:106-141 rewind_to` 不还原 cfg + `jni.rs:1052,1083` 丢弃返回值；`jni.rs:963-965` GameSet 可切 cfg[0..3]。本轮 Probe S5 复现 F-42：默认布局记录 1 步 → 改 cfg=[1,1,1,0,1] → `rewind_to=true` 但 cfg 仍 `[1,1,1,0,1]`（未还原开局全开）。 |
| D5-02 | 持续 | P2 | `rules.rs:206-280` 行营→行营放行无距离/阵营约束（用户已确认业务允许，保留观察）。 |
| D5-03 | 持续 | P2 | `save.rs:516` cfg[0..4] 经 pu8 接受 0..255（引擎只判 ==1）；`deserialize_state` 无 cfg 值域校验。 |
| D5-04 | 持续 | P2 | `jni.rs:254-262` cfgtest clone probe `writable=probe.cfg[4]==0` 恒真。 |
| D5-05 | 持续 | P2 | `jni.rs:266-275` endtest 钩子在 clone 上跑，不验生产态。 |
| D5-06 | 持续 | P2 | `jni.rs:392-395` "60 局完整对局"判据消费 `run_game_selftest` 自身输出（同源自证；另见 D2-N2）。 |
| D5-07 | 持续 | P2 | `rules.rs:234,361` `mines_cleared[me as usize]` 依赖 Side 判别值作下标。 |
| D5-08 | 跨域 | 重复 | `save.rs:541` 只归一 `revealed && side==UNKNOWN`，未归一 `mode==LAY && !revealed`（ROUND22 D5-N2 只修困毙扫描 mode 门，未修存档归一）；主域归 D9，本域仅登记。 |
| D5-09 | 跨域 | 重复 | `rules.rs:449` can_flip mode 门 vs `:498-508` 困毙扫描 mode 门（ROUND22 已修一致），本域仅登记。 |

> **四端口径第四处正面实测（表内不计）**：Probe S1（MODE_FLIP / UNKNOWN 未翻子 / BLUE 回合）：`can_flip=true / can_select_for_touch=true / dark_flip_now=true（jni.rs:1132-1136 等价复算）/ side_stalemated(BLUE)=false / ai_pick(3)=Some(flip)` 五口径一致；执行 flip 后 `revealed=true, side=BLUE, turn→RED, stalemated(RED)=false`。**玩家触摸路径（第四处）与前三处自洽**；矛盾只在第五处（D5-N1 攻击门）。
>
> **ROUND22 修复②正面实测（表内不计）**：Probe S4：MODE_FLIP 仅暗雷 `stalemated=false, can_flip=true` ✓；MODE_LAY 全 revealed `stalemated=false, can_move(25→30)=true` ✓；脏档 MODE_LAY+未翻子 `stalemated=true, can_flip=false, can_sel=false, can_move=false`（不再 softlock）✓。修复本身正确。

### D2 工具链门禁（10 条：2 NEW + 7 持续 + 1 跨域重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| **D2-N1** | NEW | P2（判据假绿，桌面实证）| `tests/ai_pick_decision_check.rs:71-83`（`c_dark_target_excluded_from_candidates` 断言"AI 不应选吃未翻暗子"）vs `SPEC_HUMAN_PLAY.md:260`（ROUND22 改为"未翻暗子可作目标"）— **ROUND22 删 `ai.rs:69` 后该测试未同步，现 PASS 仅因空移距离奖励碰巧胜出**：Probe r23_stale 原夹具 `can_move(30→25)=true / ai_pick=30→34（空移 eff=2+dist>暗目标 2）→ 旧断言 true`；去掉空移后 `ai_pick=30→25（真吃暗子）`，旧断言语义与新行为直接相反。测试名/注释"不透视=不入候选"是把 ROUND22 已删机制当活判据。修：改断言为"`ai_score(3,8,false)==2`（不透视恒返 2）"或直接删 case。 |
| **D2-N2** | NEW | P3（判据鉴别力弱，桌面实测）| `gametest.rs:204,214`（`assert_eq!(total,60)` 只查总数）+ `gametest.rs:90-106`（分布统计无断言）— `cargo test -- --nocapture` 桌面实跑：明/暗均 `win_red=0 win_blue=0 draws=60 stalemates=0 total=60`（60 局**全和棋**，由 70 步无吃子收口，见 `r23_trace` final mse=70 total=84）仍 PASS。"60 局完整对局"门禁无法区分"有胜负分布"与"全和棋零终局胜负"。建议先人工核定全和棋是否为 AI 弱的真实行为，再加分布断言，勿硬改。 |
| D2-01 | 持续↔ROUND_19 D2-01 | P2 | `ui_control_audit.py:198-215` 后半"正向 crate 自创 UI"只 print 不计 diff_count，装饰门禁。 |
| D2-02 | 持续 | P2 | `ui_control_audit.py:156` `uses_orig_atlas` screen-blind（asset.rs 任一处出现即四屏全用原版字）。 |
| D2-03 | 持续 | P2 | `ui_control_audit.py:143` `best=min(rects)` 几何配对非一对一，两原版控件可映射同一 rect。 |
| D2-04 | 持续 | P2 | `magic_number_audit.py` 散落检查只覆盖 5 个预置值，新增裸几何数不检出。 |
| D2-05 | 持续 | P2 | `e2e_touch_check.sh:5,13` `set -uo pipefail` 无 `-e` + `input tap` 硬坐标，未随 wm size 换算。 |
| D2-06 | 持续 | P2 | `game_dev_pipeline.sh:14` / `rust_all.sh:12` `set -uo pipefail` 无 `-e`。 |
| D2-07 | 持续 | P2 | `rust_all.sh` 14 符号判据只 `grep -cE` 计数，不逐个校验符号名。 |
| D2-08 | 跨域 | 重复 | 三门禁未纳入 MANIFEST 归 D6 主域，本域仅登记。 |

### D3 文档一致性（10 条：3 NEW + 6 持续 + 1 跨域重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| **D3-N1** | NEW | P3（规格内部矛盾，桌面实证）| `SPEC_HUMAN_PLAY.md:87`（"暗棋 cfg4：目标为雷 → 仅工兵可攻；目标为旗 → 仅工兵且已挖满 3 雷"**未限定已翻**）vs `:175`（"未翻暗子目标…可撞（翻出子可走/吃未翻暗子）"）+ `:193`（"翻开后成明雷需工兵挖…'翻'动作本身始终允许"）— 规格自身对"未翻雷/旗能否撞"口径相反；`rules.rs:222-243` 按 :87 字面 peek 未翻 rank，与 :175 冲突（主域 D5-N1）。 |
| **D3-N2** | NEW | P3 | `SPEC_HUMAN_PLAY.md:267` "兜底：无候选返回 -1（困局，等待对方/判困毙）"为 C jq_ai_pick 口径残留；Rust `ai::ai_pick` 返回 `Option<Move>`（`None`），无 -1 哨兵。 |
| **D3-N3** | NEW | P3 | `tests/ai_pick_decision_check.rs:31-43` 注释仍写"level1 被动——sc>=2 取**最小**分"/`:40` "ws 取 sc>=2 最小"，而 `ai.rs:92` 已改 `eff > ws`（取最大，ROUND_18 修）+ `SPEC_HUMAN_PLAY.md:262` 已更新为"空移候选取 eff 最大"。测试断言仍 PASS（选空移），纯注释漂移。 |
| D3-01 | 持续↔F-19 | P3 | `save.rs:4,94` 模块头/契约"复盘=明棋范式（重建强制全 revealed=1）"与 F2 后实现相反。 |
| D3-02 | 持续 | P2 | `render/mod.rs:4-10` 自述"骨架不执行 wgpu/真机 PENDING"与 `gpu.rs` 每帧 render pass 相反。 |
| D3-03 | 持续 | P2 | `WGPU_RENDER_DESIGN.md:4,71-79` vs `:91-97` — PENDING/旧 IP 与达成/新 IP 并存。 |
| D3-04 | 持续 | P2 | `RS_DELIVERY_CHECKLIST.md:6,42` — "13 模块/2914 行/82 测试"过期（本轮实算 src+render 27 .rs / 8796 行 / 127+ 测试）。 |
| D3-05 | 持续 | P3 | `rules.rs:493-496` 注释仍写"其中地雷不可翻（挖雷需工兵）…只排地雷、不排军旗"，与下方 `:504-508` 已删 `cn != RANK_MINE` 冲突（ROUND22 继续项）。 |
| D3-06 | 持续 | P3 | `rprobe.rs:172,180,196,204` 五处旧口径注释"白名单只排军旗/困毙扫描排雷"与同文件 `:185-193,205` 新断言冲突（ROUND22 继续项）。 |
| D3-09 | 跨域 | 重复 | `asset.rs:129` 260/320 动画注释归 D1 主域（ROUND19），本域仅登记。 |

### D4 渲染 GL/坐标（10 条：9 持续 + 1 跨域重复）— NEW=0 如实标注

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D4-01 | 持续↔F-02/F-17 | P2 | `asset.rs:511-512` 背景铺满 vs 按钮 vt letterbox（已裁定设计决策）。 |
| D4-02 | 持续 | P2 | `render/gpu.rs:157-159` `/data/local/tmp/jq_wgpu_surface` 文件开关决定生产渲染路径。 |
| D4-03 | 持续 | P2 | `render/gpu.rs:520` `tex_sizes.get(&q.tex)?` 任一纹理缺预热整帧丢弃。 |
| D4-04 | 持续 | P2 | `render/gpu.rs:269-274` surface 模式存 `win` 无 `impl Drop` 释放。 |
| D4-05 | 持续 | P2 | `wgpu_thread.rs:209,222-224` `cached_size` 首帧后永不刷新，旋屏仍用旧值。 |
| D4-06 | 持续 | P2 | `render/quad.rs:72-84` GPU piece quad 丢弃 `_base` 兜底色。 |
| D4-07 | 持续 | P3 | `render/geom.rs:110` vs `render/gpu.rs:426` 清屏色蓝灰 vs 黑不一致。 |
| D4-08 | 持续 | P3 | `jni.rs:124-125` `G_RENDER_WH` 默认 900×1600 作兜底（↔F-26 无桌面测试）。 |
| D4-09 | 持续 | P3 | `render/coord.rs:101-102` `ICON_DRAW_W/H` 与 `ICON_R=35` 两套尺寸无断言。 |
| D4-10 | 跨域 | 重复 | `asset.rs:443-447` dlg_label 每帧重复查询归 D1-06 主域，本域仅登记。 |

### D6 交付物包管理（10 条：8 持续 + 1 跨域重复 + 1 表内不计）— NEW=0 如实标注

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D6-01 | 持续↔ROUND_05-22 | P2 | `rebuild_rust_apk.sh:106-108,122-124` 装机/对账硬编码 `10.0.182.152:5555`，不 source device.env。 |
| D6-02 | 持续 | P2 | `rust_all.sh` so 对账基准取 `dist/phase_rs_rust.apk` 内 so 而非当前源码产物。 |
| D6-03 | 持续 | P3 | `jni.rs:318,337,563` + `log.rs:70,77` + `sfx.rs:69` 硬编码 `/data/user/0/com.qwsaeda.junqirs/...` ×6。 |
| D6-04 | 持续 | P3 | `device.env:10` vs `real_device.sh:18` PKG_FORWARD 与硬编码 PKG 双份。 |
| D6-05 | 持续 | P3 | `src_rs_rust/target/` 构建产物落盘靠 .gitignore。 |
| D6-06 | 持续 | P3 | `Cargo.toml:16-20` wgpu/jni 依赖仅 android target（桌面测试覆盖缺口；本轮 Proof 均桌面复算 jni 逻辑，android_impl 无法直跑）。 |
| D6-07 | 持续 | P3 | `rev64/forward/audit/GATE_REPORT.md:2` 生成时间固定，无 commit 标记。 |
| D6-08 | 持续 | P3 | `dist/MANIFEST.md:2` 生成日固定与内容版本脱节。 |
| D6-09 | 跨域 | 重复 | 硬编码设备 IP 归 D10 主域，本域仅登记。 |
| — | 表内不计 | — | F-06 真机判据分流已修（`real_device.sh` DEV_REAL 分支），本轮不重复计。 |

### D7 正向纯度/翻译忠实度（10 条：8 持续 + 1 跨域重复 + 1 表内不计）— NEW=0 如实标注

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D7-01 | 持续↔ROUND_04-22 | P2 | `ui.rs:129-132,204-207` + `gametest.rs:151-167` 30 字节默认布局仍 4 处硬编码。 |
| D7-02 | 持续 | P2 | `asset.rs:8-23` MENU_TEXT_* 从 C 手抄无自动核对全量。 |
| D7-03 | 持续 | P2 | `render/coord.rs:6-11` 自称对齐 C view_to_base，但 C 铺满 vs Rust letterbox。 |
| D7-04 | 持续 | P3 | `gametest.rs:170` vs `jni.rs:363` 明棋自测 cfg[4]=0 / 发货 cfg 全开。 |
| D7-05 | 持续 | P3 | `state.rs:17-18` Rank::TOP 与 RANK_FLAG 同值别名(12)。 |
| D7-06 | 持续 | P2 | `jni.rs:22,26,30,35` + `log.rs:62-72` jq.jni_panic 写而不判（↔F-23）。 |
| D7-07 | 持续 | P3 | `save.rs:1-8` 模块头旧口径（与 D3-01 同族）。 |
| D7-08 | 持续 | P3 | `rules.rs:633-638` `winner_from_side` 对 Unknown 返 Red（防御分支不可达）。 |
| D7-09 | 跨域 | 重复 | `ui.rs:470` 注释轴错位归 D3 主域，本域仅登记。 |
| — | 表内不计 | — | purity 正则漏检/逆向依据 ROUND_18 已修，本轮不重复计。 |

### D8 git 卫生与规范（10 条：9 持续 + 1 跨域重复）— NEW=0 如实标注

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D8-01 | 持续↔ROUND_03-22 | P3 | git log `4ba10fc1` message 含"全流程 G0-G7 PASS"，F-14~F-43 队列并存需并列标注。 |
| D8-02 | 持续 | P3 | `ROUND_01.md:249` `CODE_STYLE 口径更新**` 双星号未闭合。 |
| D8-03 | 持续 | P3 | `ROUND_02.md:25` vs `--status` 台账自称 113 候选，状态正则实计 114。 |
| D8-04 | 持续 | P3 | `rev64/forward/audit/pipeline/` BRIEF_01~99 共 99 同模板任务书 tracked，ROUND 仅 22。 |
| D8-05 | 持续 | P3 | `WGPU_RENDER_DESIGN/SPEC` 等多文档头部"当前态"与正文历史态未分区。 |
| D8-06 | 持续 | P3 | `GATE_REPORT.md:6-13` 全 PASS 与审计期工作树状态需末态重跑确认。 |
| D8-07 | 持续 | P3 | `examples/` 临时诊断例跑完即删（本轮 3 个 r23_* 已删，无残留；流程纪律项）。 |
| D8-08 | 持续 | P3 | 台账 NEW/持续比例（8/80）显示新发现趋缓，本轮换"已修项自身正确性 + 第五判定点"有效。 |
| D8-09 | 持续 | P3 | `ROUND_22.md:293,299` 两个同名二级标题"父会话核验结论"，占位节未删（机读抽取取空节）。 |
| D8-10 | 跨域 | 重复 | 并发修改 W 类归 §四，本域仅登记。 |

### D9 正向业务对齐（10 条：9 持续 + 1 跨域重复）— NEW=0 如实标注

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D9-01 | 持续↔F-41 | P2 | `ui.rs:169-176 push_undo_at` 全量 st.clone 含 cfg；本轮 Probe S5 实证 `[1,1,1,1,1]→改 cfg[3]=0→undo→[1,1,1,1,1]`（cfg 被回退）。 |
| D9-02 | 持续↔F-42 | P2 | `save.rs:106-141 rewind_to` 不还原 cfg（归 D5-01 主族，本域登记；本轮 Probe S5 复现）。 |
| D9-03 | 持续 | P2 | `jni.rs:784` + `ui.rs:56` Volume 只改 u.volume + setprop，无 AudioManager 系统音量路由。 |
| D9-04 | 持续 | P2 | `asset.rs:564-569` Stats 画面无统计数字内容，数字仅 setprop（jq.stats）。 |
| D9-05 | 持续 | P2 | `asset.rs:454-479` + `ui.rs:494-503` ☰ row1 图标顶部 13px 画了点不到（绘制/命中半开区间不一致）。 |
| D9-06 | 持续 | P3 | `jni.rs:791` NewGame `_=>` 兜底从 unreachable! 改 setprop，异常按钮点语义持续。 |
| D9-07 | 持续 | P3 | `jni.rs:996,1041` 控制条注释"900 系 ×1.25"实为 720 基准（文案漂移）。 |
| D9-08 | 持续↔F-43 | P2 | `jni.rs:1052,1083` 复盘入口丢弃 `rewind_to` 返回值（ROUND22 Probe D 坐实 cfg3 UI 可达失败；本轮 S5 夹具首版失败因第2步非法，沿用 ROUND22 坐实结论）。 |
| D9-09 | 持续↔F-27 | P3 | `ui.rs:230-239 exit_confirm(true)` 不清 live_state（低优先，OnCreate 会重置）。 |
| D9-10 | 跨域 | 重复 | `jni.rs:218-228` restore_live helper 主域归 ROUND20 D9-N1r，本域仅登记。 |

### D10 真机与设备侧（10 条：9 持续 + 1 跨域重复）— NEW=0 如实标注（本轮无设备）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D10-01 | 持续↔ROUND_03-22 | P2 | `rust_all.sh:143-146` 可达性 `timeout 5 adb shell echo ok` 单次探测。 |
| D10-02 | 持续 | P2 | `rust_all.sh:208,234` 场景色数 ≥6（真机 ≥8）无原版基准。 |
| D10-03 | 持续 | P2 | `rust_all.sh:239` 出屏非黑比 >0.85 固定阈值，纯色可过。 |
| D10-04 | 持续 | P2 | `rust_all.sh` "无 Fatal"只 grep 三模式。 |
| D10-05 | 持续 | P2 | `rust_all.sh:267-296` 触摸序列用 `input tap` 注入非 sendevent（注入≠手点）。 |
| D10-06 | 持续 | P2 | `rust_all.sh:297` "重开后棋盘可交互"只读一次 getprop。 |
| D10-07 | 持续 | P3 | `real_device.sh:100-116` tombstone 判据比较文件名字符串。 |
| D10-08 | 持续 | P3 | `game_dev_pipeline.sh:19` 默认 `DEV=10.0.182.152:5555` 写死。 |
| D10-09 | 持续 | P3 | 设备 IP 漂移/可达性前提失效（AGENTS 环境史），本轮无设备实证，P0=0。 |
| D10-10 | 跨域 | 重复 | E2E 硬坐标归 D2-05 主域，本域仅登记。 |

---

## 三、撤回误报 / 降级 / 正面观察（单列，不计入 100）

| 编号 | 原怀疑（任务书点①②） | 撤回/降级理由（桌面实跑后） |
|---|---|---|
| W-撤1 | "ROUND22 删 ai.rs:69 后，AI 是否真的会吃暗子？" | **撤回（修复生效）**：Probe S3 构造 RED 已翻 rank3 邻 UNKNOWN 暗子 rank8，`can_move(26→25)=true / ai_score(3,8,false)=Some(2)`；强制 `try_move(26→25)` 得 `Ok(Eat)` + 目标变 `side=RED,rank=3,revealed=true` + 源空。现实暗棋布局翻 6 子后 12 次 ai_pick：暗目标 2 次（AI 确实吃暗子），空移 8 / 翻棋 2。 |
| W-撤2 | "删拒吃暗子后 AI 会透视暗子真 rank 作弊？" | **撤回**：`ai_score(3,11,false)=ai_score(3,12,false)=ai_score(10,1,false)=Some(2)`（暗目标恒 2，不读真 rank）；ROUND22 保留的 `ai_score:182-185` 分支为活代码（Probe S3 实测进入）。 |
| W-撤3 | "ROUND22 困毙扫描加 mode 门是否破坏明棋/暗棋正常局？" | **撤回（修复正确）**：Probe S4：MODE_FLIP 仅暗雷 `stalemated=false/can_flip=true` ✓；MODE_LAY 全 revealed `stalemated=false/can_move(25→30)=true` ✓；脏档 MODE_LAY+未翻子 `stalemated=true`（不再 softlock）✓。 |
| W-撤4 | "60 局全和棋是否说明规则引擎走子/吃子坏了？" | **降级为门禁鉴别力问题（D2-N2）**：`r23_trace` 追踪单局：首 9 步全 `Ev::Eat`（含炸弹 EV_Bomb），第 84 步 mse=70 收口 Draw —— 规则层吃子正常，全和棋是 AI 弱 + 70 步和棋阈值所致，非规则 bug；问题在 `gametest.rs:214` 判据只查 total。 |

---

## 四、FIX_QUEUE F-01~F-43 + 前 22 轮即时修（↔不重复计数，本轮抽查当前文件核验）

| 项 | 当前文件实证（本轮抽查） | 本轮状态 |
|---|---|---|
| F-01~F-13 | 沿用 ROUND22 核验表（本轮未改相关文件）| ✅ 已修（↔） |
| F-14 sfx 持久化 | 全仓无 jq_settings.txt / sfx_sound_load | 待修（队列↔）|
| F-18 N_REPLAY=512 | `save.rs:16` 仍在 | 待修（队列↔）|
| F-19 save 模块头陈旧 | `save.rs:4,94` 仍在 | 待修（队列↔）|
| F-20 敌方进对方行营 | `BUSINESS_RISK_LEDGER.md` 仍登记 | 待修（队列↔）|
| F-21 STOP_GEN 双 Atomic | `wgpu_thread.rs:23-24,66-74` 仍在 | 待修（队列↔）|
| F-22 FIRED 去重 | `log.rs:94-97` entry 原子化坐实 | ✅ 已修（↔；`:106` 回滚 `if let Ok` 锁中毒残留 P3）|
| F-23 jq.jni_panic | `jni.rs:22,26,30,35` 仍写不判 | 待修（队列↔）|
| F-24 install_hooks G1 | `game_dev_pipeline.sh` 无 `test -x .git/hooks/pre-commit` | 待修（队列↔；**可快清**）|
| F-25 jq.autosave | `jni.rs:572` 写不判 | 待修（队列↔）|
| F-26 G_RENDER_WH 桌面测试 | `jni.rs:124-141` android-only | 待修（队列↔；**可快清**）|
| F-27 ExitConfirm 清 live_state | `ui.rs:230-239` exit_confirm(true) 不清 | 待修（队列↔）|
| **F-41 undo 回滚 cfg** | `ui.rs:169-176` 仍在；本轮 Probe S5 实测 undo 后 cfg 回退 | 待修（队列↔；**可快清**）|
| **F-42 replay 丢 cfg** | `save.rs:106-141` 仍在；本轮 Probe S5 实测 rewind 后 cfg 不还原 | 待修（队列↔；中风险）|
| **F-43 rewind 返回值忽略** | `jni.rs:1052,1083` 仍在；ROUND22 Probe D 坐实 cfg3 UI 可达 | 待修（队列↔；**可快清**）|

**快清评估（任务书点③，沿用 ROUND22 + 本轮复验）**：

| 项 | 低风险快清？ | 建议 |
|---|---|---|
| F-41 | ✅ 是 | `push_undo_at` 快照剥离 cfg（快照 `snap.cfg = st.cfg` 当前值），undo 恢复时保留当前 cfg；或独立 `cfg_snap` 栈。局限 ui.rs，配桌面回归（走子改 cfg→undo→cfg 不变）。 |
| F-42 | ⚠️ 中 | `Replay` 增 `cfg_init:[u8;5]` + `rewind_to` 恢复；仅内存结构无磁盘格式变更，需补 Probe S5 回归。与 F-43 同族建议合并。 |
| F-43 | ✅ 是 | 两入口 `let ok = g.rp.rewind_to(...); if !ok { 不切屏 + setprop("jq.replay_act","rewind_fail") }`；与 `restore_live_and_reset_rp():218-224` 的 ok 判定对称。ROUND22 Probe D 已给可复现夹具。 |
| F-24/F-26/F-27 | ✅ 是（沿用）| G1 前置 `test -x .git/hooks/pre-commit` / pack/unpack 抽纯函数桌面测 / exit_confirm(true) 补清 live_state。 |

> **优先级建议（本轮）**：D5-N1（第五判定点 P1）> D2-N1（旧 AI 测试假绿，随 ROUND22 修复收口）> F-43+F-42（复盘静默失败）> D3-N1（规格内部矛盾，随 D5-N1 一并修）> F-41 > D2-N2（60 局门禁鉴别力，先人工核定）> D5-N2（脏档 winner）。

---

## 五、核验结论

| 分类 | 数量 | 说明 |
|---|---|---|
| 真问题（可复现定位 file:line） | **88** | NEW 8 + 持续↔前轮/队列 80；P0=0（无设备实测），P1=1（D5-N1 第五判定点，桌面 Probe S2 决定性构造），NEW 中 P2=2 / P3=5；持续项 80 条沿用各轮台账 P2/P3 混合；均待人工核定。 |
| 跨域重复（归主域） | **10** | 已标「↔主域」，不在真问题中重复计数。 |
| ↔已修·表内不计 | **2** | F-06 / purity 已修项登记。 |
| 撤回/降级（单列不计） | **4** | W-撤1（AI 吃暗子修复生效）、W-撤2（ai_score 不透视）、W-撤3（困毙 mode 门修复正确）、W-撤4（60 局全和棋=门禁鉴别力非规则 bug）。 |
| 未开域 | **0** | 10 域全开；D4/D6/D7/D8/D9/D10 NEW=0 如实标注（本轮聚焦已修项自身正确性 + 第五判定点 + 测试假绿，渲染/交付/纯度/git/业务/设备域多为持续项）。 |
| 候选合计 | 100（= 88 真 + 10 重复 + 2 表内不计；撤回另计 4） | 达到"100 候选"目标，未硬凑。 |

### 本轮聚焦项结论（对应任务书三点）

| 任务书焦点 | 本轮结论 |
|---|---|
| ① 四端口径第四处 + 第五处搜索 | **第四处（玩家 OnTouch dark_flip_now）补齐并自洽**：Probe S1 五口径一致（can_flip/can_sel/dark_flip_now/stalemated/ai_pick 翻棋）✓。**找到第五处**：`rules.rs:222-243` 雷/旗攻击门 peek 未翻暗子真 rank（无 revealed 门），造成"可翻/未困毙/可点却撞不了"+ 信息泄露（D5-N1 P1）。 |
| ② ROUND22 两修复自身正确性 | **均正确**：①删拒吃暗子 → AI 真吃暗子（Probe S3 `try_move→Ok(Eat)`、现实布局 12 步中暗目标 2 次）、ai_score 不透视（暗目标恒 2）、明棋不受影响（20 局自测 + ai_pick 正常）；②困毙 mode 门 → 暗/明/脏档三态均正确（Probe S4）。**但**父会话"同步 SPEC §9"漏了 `tests/ai_pick_decision_check.rs:71-83` → 旧测试成假绿（D2-N1）。 |
| ③ F-41/F-42/F-43 快清 + 玩家可感知 | F-41/F-42 本轮桌面复验坐实；F-43 沿用 ROUND22 坐实；三项均值得清（F-41/F-43 低风险，F-42 中风险建议合并）。玩家可感知新增面：D5-N1（撞暗雷/旗点了没反应 + 信息泄露）、D2-N1（假绿掩盖 AI 行为回归）、D2-N2（60 局全和棋门禁无鉴别力）。 |

---

## 六、Top P1 明细（1 条，供下轮修复输入）

| 序 | 编号 | 文件:行 | 实测 | 问题 | 修复建议（待人工核定 + 真机复验） |
|---|---|---|---|---|---|
| 1 | **D5-N1 (P1)** | `rules.rs:222-243`（雷/旗攻击门无 `dst.revealed` 门）对照 `rules.rs:449,463-467`（can_flip 放行未翻）、`:498-508`（困毙计未翻可翻）、`jni.rs:1132-1136`（玩家触摸路径）、`SPEC_HUMAN_PLAY.md:175,193`（未翻暗子可撞/翻开后成明雷需工兵挖） | 桌面 `r23_probe` Probe S2 决定性构造：MODE_FLIP/cfg4=1，BLUE 已翻 rank1@cell25，邻格 cell26=UNKNOWN 未翻暗子；`hidden_rank=1 → can_move=true`；`hidden_rank=11(雷)/12(旗) → can_move=false, can_move_any=false, can_flip=true, stalemated(BLUE)=false`；工兵撞暗雷 `can_move=true`、撞暗旗（mc<3）`false`。 | `move_legal` 对**未翻**暗目标用 `rank_of(dst)` 读隐藏真 rank 套用"雷/旗仅工兵可攻"cfg4 门，与 can_flip/困毙扫描/玩家触摸/SPEC §5.2 对"未翻暗子可撞"的口径冲突。玩家点已翻非工兵撞暗雷/暗旗**静默无响应**（jni.rs:1156 直接 return）+ **可反推暗子真 rank（信息泄露作弊）**。这是 ROUND22 四端口径扫描**漏掉的第五处判定点**。 | **推荐**：`rules.rs:225-243` 的 cfg4 雷/旗攻击门加 `dst.revealed` 前置——只对**已翻**雷/旗生效；未翻暗目标统一放行，由 `try_move` 按真实结算（撞暗雷：非工兵 `Ev::Dead` 送死、工兵+cfg2 `Ev::Mine`；撞暗旗：按"撞旗即胜"/cfg3 口径结算，不绕过已翻雷/旗的工兵门）。同步消除 `SPEC_HUMAN_PLAY.md:87` 与 `:175,193` 的内部矛盾，补 rprobe case（未翻雷/旗目标 `can_move=true` + 已翻雷/旗保持 cfg4 门）。**备选**（若业务要求暗棋撞暗雷也须工兵）：在 UI 给"该目标不可攻"明确反馈（消除静默无响应），并承认信息泄露为既定规则——需产品决策，不推荐。 |

> **P2 补充**：D2-N1（`tests/ai_pick_decision_check.rs:71-83` 假绿）随本 P1 一并修——ROUND22 删 `ai.rs:69` 后该测试明确与 SPEC §9.3:260 相反，应改断言为"`ai_score` 暗目标恒返 2（不透视）"或删除；这是 G2/G6 门禁恢复可信度的必要收口。D3-N1（SPEC §3/§5.2 内部矛盾）同批同步。

---

## 七、方法论沉淀（本轮相对 ROUND_22 的改进）

1. **"已修项自身正确性"要验"第二阶效应"**：ROUND22 证明删 `ai.rs:69` 后 `ai_pick` 从 None→Some（单局面），本轮不只复验该局面，还跑现实暗棋布局 12 步统计暗目标被选次数（=2）+ 强制 `try_move` 看结算（Ok(Eat) + 目标翻面定色）。确认修复生效，但顺带发现"空移距离奖励使暗目标评分 2 < 空移 2+dist"在有多空移时压过吃暗子——非 bug（确有吃暗子发生），但说明单局面证明 ≠ 全局行为证明。
2. **找"第五处"从"口径对账表"升级为"逐判定点 × 逐状态维度"**：ROUND22 对账了四个 flip 相关判定点（rank 维度全一致），本轮按"谁读了隐藏 rank"横向搜全仓，抓到 `move_legal:222-243` 的 cfg4 雷/旗攻击门——它不在"翻棋候选"清单里，却是**走子判定**里唯一 peek 隐藏 rank 的点。固化：口径一致性审计的完备性判据 = "列出所有读 `rank_of(dst)` 的判定点，逐一问 dst 未翻时该不该读"。
3. **决定性构造要同时打印"矛盾双方"**：D5-N1 不是静态读代码猜，而是同一邻格分别塞 rank1/11/12，同屏打印 `can_move / can_move_any / can_flip / stalemated`——`can_move=false 但 can_flip=true 且 stalemated=false` 三行并列，静默拒绝 + 信息泄露不可辩驳。
4. **"同步文档"必须全网搜测试文件**：ROUND22 同步了 SPEC §9 的 3 处旧口径（候选/难度/翻棋回退），但 `tests/ai_pick_decision_check.rs` 用另一套措辞（"不入候选/不透视"）没被搜到 → 旧测试成假绿。固化：改语义后 `grep -rn "旧关键词" src tests docs` 三目录全扫，不能只改 SPEC。
5. **诚实 NEW 数量与撤回**：8 条 NEW 全部有 file:line + 实跑/逐行证据；80 条为前 22 轮持续项；D4/D6/D7/D8/D9/D10 NEW=0 如实标注；P0=0（无设备实测）；4 条主动撤回（含"60 局全和棋是不是规则坏了"——追踪证明是 AI 弱 + 判据鉴别力，不误报 P1）；临时 3 个探针跑完即删，工作树末态 clean。

---

## 父会话核验结论（2026-11-24）

逐条核验 8 条 NEW，修 1 条 P1（第五处透视/info-leak）+ 1 条假绿测试，其余转队列：

| 编号 | 发现 | 核验 | 处理 |
|---|---|---|---|
| P1 第五处口径矛盾 | rules.rs:222-243 cfg4 雷/旗攻击门用 rank_of(dst) 读隐藏真 rank、无 revealed 门 → 未翻暗雷/暗旗被静默拒（非工兵）+ 可反推 rank（信息泄露），与 SPEC §5.2「未翻暗子可撞」冲突 | ✅ 坐实（子代理决定性构造）| 已修：cfg4 雷/旗门 + 大本营安全岛门均加 dst.revealed 门（仅已翻明雷/旗施加工兵门槛，未翻暗子不透视）；实测撞暗旗/暗雷 can_move=true、撞明雷 can_move=false ✓ |
| 假绿测试 | tests/ai_pick_decision_check.rs:71-83 旧断言"AI 不选吃未翻暗子"成假绿（ROUND_22 后口径已变）| ✅ 坐实 | 已修：改 c_dark_target_can_be_eaten_no_perspective（ai_score 暗目标恒返2 + AI 有候选不卡住）|
| 四端口径自洽 | Probe S1 五口径一致，父会话交叉验证 9 判定函数 | 正面 | 确认 can_flip/can_sel/dark_flip_now/stalemated/ai_pick 全部自洽 |
| ROUND22 两修复 | AI 真吃暗子、困毙 mode 门三态正确 | 正面 | 父会话交叉验证一致 |
| F-41/F-42/F-43 | cfg 回退/rewind 返回值，评估可低风险清 | 坐实 | 转队列（本轮聚焦 P1 透视修复；这三项为 P2 稳健性，非玩家高频路径，避免改 undo 快照引入新风险）|

**回归**：clippy 0 警 + cargo test 127/6/1/8 全绿 + 全流程 G0-G7 PASS。
**注意**：暗棋"不透视"现在有两个保障层——ai_score 对暗目标恒返 2（AI 不因真 rank 优先）+ can_move 的 cfg4/大本营门对未翻暗子跳过（玩家不能靠"能否点动"反推）。这是军棋暗棋核心公平性。
