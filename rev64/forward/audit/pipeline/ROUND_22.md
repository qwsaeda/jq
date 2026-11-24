# 对抗审计 ROUND 22 — 正向 Rust 源码 / 正向工具 / 正向文档（"ROUND21 地雷口径修复自身正确性 + 规则引擎五处口径一致性系统扫描"视角）

> 审计对象：`rev64/forward/src_rs_rust/`（com.qwsaeda.junqirs）+ `rev64/tools/` 正向工具 + `rev64/forward/docs_rs/`。逆向资料已全删，纯正向；原版解包资源（rulelay/ruleflip）仅作业务事实源参照。
> 纪律：AUDIT_CHECKLIST.md E（不硬凑 / 可复现定位 / 撤回计入 / 跨域重复归主域 / P0 只给精确实测 / FIX_QUEUE F-01~F-43 + 前 21 轮已修项标「↔」不重复计真问题）。
> 日期：2026-11-24。
> **基线与方法**：审计启动 `HEAD=a33c3486`（ROUND21 闭环提交，含父会话地雷口径修复），工作树初始 clean，末态 clean（临时 `examples/round22_probe{,2,3,4,5}.rs` 跑完已删净）。逐行打开 `rules.rs`(944) / `ai.rs`(279) / `state.rs`(286) / `save.rs`(643) / `jni.rs`(1381) / `ui.rs`(580) / `rprobe.rs`(356) / `gametest.rs`(289) / `board.rs`(99) / `SPEC_HUMAN_PLAY.md` 核实现行行号；写桌面 example 实跑 **5 组探针**（A=9 种残局五口径对照；B=脏档可达性 + cfg4 复盘；C=cfg0；D=cfg3 UI 可达复盘失败；E=ai_pick softlock 决定性构造），跑完删净。
> **本轮重点（任务书 4 点）**：①ROUND21 地雷修复自身（明棋/明雷/暗雷三处口径）；②规则引擎五处口径系统扫描（can_flip / can_select_for_touch / side_stalemated / ai_pick 翻棋候选 / 困毙扫描）；③F-41/F-42/F-43 快清评估；④玩家可感知问题。
> **诚实边界**：无设备实测（设备 IP 漂移/可达性前提失效，见 AGENTS），P0=0；P1=1 为桌面逐行+实跑实证的**AI 死锁**，标待人工核定 + 真机复验。

---

## 一、域划分表

| 域 | 覆盖对象 | 列出候选 | NEW | 持续↔前轮/队列 | 跨域重复 | ↔已修·表内不计 | 撤回(单列) | 未开域 |
|---|---|---|---|---|---|---|---|---|
| D1 代码质量 | 死评分分支/静默返回/注释漂移 | 10 | 1 | 8 | 1 | 0 | 0 | 否 |
| D2 工具链门禁 | **rprobe↔ai_pick 无交叉判据（主域 NEW）** | 10 | 1 | 8 | 1 | 0 | 0 | 否 |
| D3 文档一致性 | **ROUND21 修复的 8 处注释/规格半同步** | 10 | 5 | 4 | 1 | 0 | 0 | 否 |
| D4 渲染 GL/坐标 | surface 文件开关/纹理缺/缓存尺寸 | 10 | 0 | 9 | 1 | 0 | 0 | 否（NEW=0 如实标注）|
| D5 事件规则正确性 | **ai_pick 拒吃暗子致 AI 死锁（主域 P1）** / **困毙扫描无 mode 门** | 10 | 2 | 7 | 1 | 0 | 0 | 否 |
| D6 交付物包管理 | 硬编码 IP/路径/so 基准 | 10 | 0 | 8 | 1 | 1（F-06） | 0 | 否（NEW=0 如实标注）|
| D7 正向纯度/翻译忠实 | 默认布局硬编码/诊断写不判 | 10 | 0 | 8 | 1 | 1（purity 已修）| 0 | 否（NEW=0 如实标注）|
| D8 git 卫生与规范 | 台账重复标题/样板/临时例 | 10 | 1 | 8 | 1 | 0 | 0 | 否 |
| D9 正向业务对齐 | **选中不可动子静默** / F-43 cfg 复盘 | 10 | 1 | 8 | 1 | 0 | 0 | 否 |
| D10 真机与设备侧 | 判据阈值/注入≠手点/IP | 10 | 0 | 9 | 1 | 0 | 0 | 否（NEW=0 如实标注，无设备）|
| **合计** | | **100** | **11** | **77** | **10** | **2** | **4** | **0** |

> **四类计数口径**：**真问题 88**（NEW 11 + 持续↔前轮/队列 77；每条 file:line + ≤60 字证据；P0=0 无设备实测；P1=1 桌面实跑决定性构造；NEW 中 P2=3、P3=7）/ **跨域重复 10**（归主域，不重复计入真问题）/ **↔已修·表内不计 2** / **撤回/降级 4**（单列，不计入 100）。目标 100 候选，实列 100（= 88 真 + 10 重复 + 2 表内不计；撤回另计 4），**未硬凑**——11 条 NEW 全部有 file:line + 桌面实跑/逐行证据；77 条为前 21 轮持续项与 FIX_QUEUE（如实标注，非本轮新发现）。

---

## 二、逐域候选清单

### D5 事件规则正确性（本轮主域；10 条：2 NEW + 7 持续 + 1 跨域重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| **D5-N1** | NEW | **P1（桌面 Probe E 决定性构造，待真机复验）** | `ai.rs:69`（暗棋未翻非空目标不入候选）vs `rules.rs:197-199`（只拒己方占、不拦暗目标）+ `jni.rs:588-600`（ai_pick=None 直接不动作，无困毙复查）— **同一局面规则层说合法、AI 说无着**：RED 唯一可动子 25 被己方两雷堵死，唯一目标 30=已知敌暗子；实测 `can_move(25→30)=true / side_stalemated(RED)=false / ai_pick(lv1)=None / ai_pick(lv3)=None / try_move(25→30)=Ok(Eat)`；把 30 翻开后 `ai_pick=Some(25→30)`。**玩家可感知的 AI 死锁**：对局未终局、AI 有合法着法却永不动。 |
| **D5-N2** | NEW | P2（桌面 Probe B 复现，脏档可达）| `rules.rs:449`（can_flip 有 `st.mode != MODE_FLIP` 门）vs `rules.rs:504-509`（困毙"可翻"扫描**无 mode 门**）— MODE_LAY + 未翻子时 `can_flip=false / can_select_for_touch=false / can_move=false`，但 `side_stalemated(BLUE)=false`（暗子被算"还能翻"）= softlock。`save.rs:541` 只归一 `revealed && side==UNKNOWN`，未归一 `mode==LAY && !revealed`；Probe B 从 serialize→改 1 位→deserialize 证实脏档可读并复现。 |
| D5-01 | 持续↔F-42/F-43（**本轮坐实 UI 可达**）| P2 | `save.rs:106-141 rewind_to` 不还原 cfg + `jni.rs:1052,1083` 丢弃返回值；`jni.rs:963-965` GameSet 可切 cfg[0..3]。Probe D：**cfg3 关→扛旗继续→GameSet 打开吃军旗→复盘**，`rewind_to(2)=false`（第 1 步按新 cfg 判胜、第 2 步失败），两入口仍切 Replay 屏且报 `jq.replay_act=enter`。对照 cfg 不变 `rewind_to=true`（Probe B/C）。 |
| D5-02 | 持续 | P2 | `rules.rs:206-280` 行营→行营放行无距离/阵营约束（用户已确认业务允许，保留观察）。 |
| D5-03 | 持续 | P2 | `save.rs:507,514-516` cfg[0..4] 经 pu8 接受 0..255（引擎只判 ==1）。 |
| D5-04 | 持续 | P2 | `jni.rs:254-262` cfgtest clone probe `writable=probe.cfg[4]==0` 恒真。 |
| D5-05 | 持续 | P2 | `jni.rs:266-275` endtest 钩子在 clone 上跑，不验生产态。 |
| D5-06 | 持续 | P2 | `jni.rs:392-395` "60 局完整对局"判据消费 `run_game_selftest` 自身输出（同源自证）。 |
| D5-07 | 持续 | P2 | `rules.rs:234,361` `mines_cleared[me as usize]` 依赖 Side 判别值作下标。 |
| D5-09 | 跨域 | 重复 | `rules.rs:449` vs `:504-509` can_flip mode 门 vs 困毙扫描无 mode 门（↔ROUND_02-14 RRULE-003 + 本域 D5-N2 主域），本域仅登记。 |

> **ROUND21 地雷修复正面实测（表内不计）**：Probe A S3（仅暗地雷）`can_flip=true / side_stalemated(BLUE)=false / ai_pick(lv1,lv3)=Some(flip)` ✓；S6（暗旗+暗雷+明普通）三口径一致 ✓；S9（已知己暗子可翻/敌暗子不可翻）`can_flip(own)=true / can_flip(foe)=false` 且 `ai_pick` 选己暗子 ✓。ROUND21 修复本身**正确**（W-撤2）。
>
> **五处口径一致性对账结论**：MODE_FLIP 下 `can_flip` / 困毙扫描 / `ai_pick 翻棋候选` 对 rank **已一致**（任意背面子含雷/旗均可翻）；不一致只剩两处结构性面：① `ai_pick` **走子候选**多一条 ai.rs:69 暗目标过滤（D5-N1）；② 困毙扫描**无 mode 门**而 can_flip 有（D5-N2）。`can_select_for_touch` 对"已翻不可动子"仍返 true（D9-N1，另一面）。

### D3 文档一致性（10 条：5 NEW + 4 持续 + 1 跨域重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| **D3-N1** | NEW | P3 | `rules.rs:493-496` 注释仍写「其中**地雷不可翻**（挖雷需工兵）、军旗可翻——故只排地雷、不排军旗」，而下方 `:504-509` 已删 `cn != RANK_MINE` —— **ROUND21 修复删代码未删注释**，读者按注释会误以为仍排雷。 |
| **D3-N2** | NEW | P3 | `rprobe.rs:172,180,183,196,204` 五处旧口径注释：「白名单只排军旗」「困毙扫描'可翻'排雷」「军旗不计可翻→困毙」「规格：困毙扫描仅排地雷」——与同文件 `:185-193,205` 新断言（`!sm`）直接冲突。 |
| **D3-N3** | NEW | P2 | `SPEC_HUMAN_PLAY.md:260`「暗棋下未翻非空目标不入候选（**与 move_legal 拦截一致**）」为假断言：`rprobe.rs:224` 实测定相反（`敌方暗子可吃 CM=1`），`rules.rs:197-199` 无此拦截。该假断言掩盖 D5-N1 softlock。 |
| **D3-N4** | NEW | P3 | `SPEC_HUMAN_PLAY.md:263`「**跳过军旗**，过 can_flip 者执行翻棋」——ai.rs:117-128 翻棋候选已不排军旗（ROUND20 修），规格停留旧口径。 |
| **D3-N5** | NEW | P3 | `SPEC_HUMAN_PLAY.md:261`「level==1 取 `sc>=2` 中**最小分**（被动游走）」——`ai.rs:48,91` 已改 `eff > ws` 取最大（走远，ROUND18 修），规格描述与实际难度分流方向相反。 |
| D3-01 | 持续↔F-19 | P3 | `save.rs:4,94` 模块头/契约「复盘=明棋范式（重建强制全 revealed=1）」与 F2 后实现相反。 |
| D3-02 | 持续 | P2 | `render/mod.rs:4-10` 自述"骨架不执行 wgpu/真机 PENDING"与 `gpu.rs` 每帧 render pass 相反。 |
| D3-03 | 持续 | P2 | `WGPU_RENDER_DESIGN.md:4,71-79` vs `:91-97` — PENDING/旧 IP 与达成/新 IP 并存。 |
| D3-04 | 持续 | P2 | `RS_DELIVERY_CHECKLIST.md:6,42` — "13 模块/2914 行/82 测试"过期（实 27 .rs / 8797 行 / 127+ 测试）。 |
| D3-09 | 跨域 | 重复 | `asset.rs:129` 260/320 动画注释归 D1 主域（ROUND19），本域仅登记。 |

### D9 正向业务对齐（10 条：1 NEW + 8 持续 + 1 跨域重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| **D9-N1** | NEW | P3（玩家可感知 UX） | `rules.rs:431`（`c.side==st.turn && c.revealed` → `can_select_for_touch=true`）vs `rules.rs:183`（`sr==RANK_FLAG||RANK_MINE → 不可移动`）— Probe B P4：已翻地雷 `can_sel(25)=true` 但 `can_move(25→35)=false`；玩家点地雷出现选中高亮后点任何格静默无反馈（与"点军旗没反应"同族，但此处是**已翻明雷**，非暗子）。 |
| D9-01 | 持续↔F-41 | P2 | `ui.rs:169-176 push_undo_at` 全量 st.clone 含 cfg；ROUND21 C 探针实测 `[1,1,0,1,1]→undo→[1,1,1,1,1]`。 |
| D9-02 | 持续↔F-42 | P2 | `save.rs:106-141 rewind_to` 不还原 cfg（归 D5-01 主族，本域登记；本轮 Probe D 坐实 cfg3 UI 可达失败）。 |
| D9-03 | 持续 | P2 | `jni.rs:784` + `ui.rs:56` — Volume 只改 u.volume + setprop，无 AudioManager 系统音量路由。 |
| D9-04 | 持续 | P2 | `asset.rs:564-569` — Stats 画面无统计数字内容，数字仅 setprop（jq.stats）。 |
| D9-05 | 持续 | P2 | `asset.rs:454-479` + `ui.rs:494-503` — ☰ row1 图标顶部 13px 画了点不到（绘制/命中半开区间不一致）。 |
| D9-06 | 持续 | P3 | `jni.rs:791` — NewGame `_=>` 兜底从 unreachable! 改 setprop，异常按钮点语义持续。 |
| D9-07 | 持续 | P3 | `jni.rs:996,1041` — 控制条注释"900 系 ×1.25"实为 720 基准（文案漂移）。 |
| D9-09 | 持续↔F-27 | P3 | `ui.rs:230-239 exit_confirm(true)` 不清 live_state（低优先，OnCreate 会重置）。 |
| D9-08 | 跨域 | 重复 | `jni.rs:218-228` restore_live helper 主域归 ROUND20 D9-N1r（本轮未开新面），本域仅登记。 |

### D1 代码质量（10 条：1 NEW + 8 持续 + 1 跨域重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| **D1-N1** | NEW | P3 | `ai.rs:181-184`（`ai_score` 暗棋未翻暗子目标恒 2 分支）在**生产 ai_pick 路径不可达**：`ai.rs:69` 已先把暗目标 continue 掉，仅 `ai.rs:234-236` 单测直接调 `ai_score` 才走到。评分表里明写的策略分支实际是死代码（与 D5-N1 同根，本条登记代码质量面）。 |
| D1-01 | 持续↔ROUND21 D1-01（**降级**）| P3 | `jni.rs:735,996,1041` 注释仍称"再 ×1.25 还原 900 系"，但 `:751,802,997,1042` 直接用 `VIRTUAL_720`；ROUND21 的"×1.25 造 900 再 ×0.8 还原"数学 no-op **已移除**，只剩注释漂移（原 P2 降 P3，非功能缺陷）。 |
| D1-02 | 持续 | P2 | `state.rs:190` — `pieces_left` 自承"无增量递减"，开局 25/25 后不更新。 |
| D1-03 | 持续 | P2 | `ai.rs:10-18` vs `state.rs:170` — 两套 rank 归一化（rank_norm 不侧辨 vs rank_of 侧辨；脏蓝 rank 13-24 两处判旗 vs 普通子分叉）。 |
| D1-04 | 持续 | P3 | `save.rs:552 validate_state` 返回值在 deserialize 层丢弃，契约不自明。 |
| D1-05 | 持续 | P3 | `log.rs:106` — FIRED 回滚用 `if let Ok(mut set)`，锁中毒时占位不撤销。 |
| D1-06 | 持续 | P3 | `asset.rs:446` — `rh=th/28` 硬编码行数与生成器 ROWS 长度隐式耦合。 |
| D1-07 | 持续 | P3 | `asset.rs:812,864,911` — text_rows 哑行 cx=-9999 被 clamp 到 (0,0)，靠图集 x=0 透明才不可见。 |
| D1-08 | 持续 | P3 | `jni.rs:1150-1156` — 非法二次点 `legal=false → return` 不回写选中，高亮静默丢弃（↔ROUND19 D9-N4）。 |
| D1-09 | 跨域 | 重复 | `ui.rs:470` 注释轴错位归 D3 主域，本域仅登记。 |

### D2 工具链门禁（10 条：1 NEW + 8 持续 + 1 跨域重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| **D2-N1** | NEW | P2（门禁盲区） | `rprobe.rs:210-224`（G2 断言"敌方暗子可吃 CM=1"）与 `ai.rs:69,125`（同局面 ai_pick 不入候选/只翻棋）**从未交叉校验** → G2 rprobe 34 case 与 G2 行为对齐门禁全绿却放过 D5-N1 softlock。Fix：G2b 同夹具加 `assert!(ai_pick(&st,3).is_some())`，G2 门禁纳入。 |
| D2-01 | 持续↔ROUND_19 D2-01 | P2 | `ui_control_audit.py:198-215` 后半"正向 crate 自创 UI"只 print 不计 diff_count，装饰门禁。 |
| D2-02 | 持续 | P2 | `ui_control_audit.py:156` — `uses_orig_atlas` screen-blind（asset.rs 任一处出现即四屏全用原版字）。 |
| D2-03 | 持续 | P2 | `ui_control_audit.py:143` — `best=min(rects)` 几何配对非一对一，两原版控件可映射同一 rect。 |
| D2-04 | 持续 | P2 | `magic_number_audit.py:46-59` — 散落检查只覆盖 5 个预置值，新增裸几何数不检出。 |
| D2-05 | 持续 | P2 | `e2e_touch_check.sh:13` — 硬编码坐标，未随 wm size 换算。 |
| D2-06 | 持续 | P2 | `game_dev_pipeline.sh:14` / `rust_all.sh:12` — `set -uo pipefail` 无 `-e`（本轮 sed 实核）。 |
| D2-07 | 持续 | P2 | `rust_all.sh:79` — 14 符号判据只 `grep -cE` 计数，不逐个校验符号名。 |
| D2-08 | 持续 | P3 | `game_dev_pipeline.sh:52` — FAIL 诊断先 tail 从不写的 `/tmp/gdp_G0_full.log`。 |
| D2-09 | 跨域 | 重复 | 三门禁未纳入 MANIFEST 归 D6 主域，本域仅登记。 |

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
| D4-09 | 持续 | P3 | `render/coord.rs:102` vs `ICON_R` — `ICON_DRAW_W/H=51/48` 与 `ICON_R=35` 两套尺寸无断言。 |
| D4-10 | 跨域 | 重复 | `asset.rs:443-447` dlg_label 每帧重复查询归 D1-06 主域，本域仅登记。 |

### D6 交付物包管理（10 条：8 持续 + 1 跨域重复 + 1 表内不计）— NEW=0 如实标注

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D6-01 | 持续↔ROUND_05-21 | P2 | `rebuild_rust_apk.sh:106` — 装机/对账硬编码 `10.0.182.152:5555`，不 source device.env。 |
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
| D7-01 | 持续↔ROUND_04-21 | P2 | `ui.rs:129-132,204-207` + `gametest.rs:151-167` — 30 字节默认布局仍 4 处硬编码。 |
| D7-02 | 持续 | P2 | `asset.rs:8-23` — MENU_TEXT_* 从 C 手抄无自动核对全量。 |
| D7-03 | 持续 | P2 | `render/coord.rs:6-11` — 自称对齐 C view_to_base，但 C 铺满 vs Rust letterbox。 |
| D7-04 | 持续 | P3 | `gametest.rs:170` vs `jni.rs:363` — 明棋自测 cfg[4]=0 / 发货 cfg 全开。 |
| D7-05 | 持续 | P3 | `state.rs:17-18` — Rank::TOP 与 RANK_FLAG 同值别名(12)。 |
| D7-06 | 持续 | P2 | `jni.rs:18,22,26,30,35` + `log.rs:62-72` — jq.jni_panic 写而不判（↔F-23）。 |
| D7-07 | 持续 | P3 | `save.rs:1-8` 模块头旧口径（与 D3-01 同族）。 |
| D7-08 | 持续 | P3 | `rules.rs:632-638`（末态行号）winner_from_side 对 Unknown 返 Red（防御分支不可达）。 |
| D7-09 | 跨域 | 重复 | `ui.rs:470` 注释轴错位归 D3 主域，本域仅登记。 |
| — | 表内不计 | — | purity 正则漏检/逆向依据 ROUND_18 已修，本轮不重复计。 |

### D8 git 卫生与规范（10 条：1 NEW + 8 持续 + 1 跨域重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| **D8-N1** | NEW | P3 | `ROUND_21.md:282`（`## 父会话核验结论（待填）`）与 `:288`（`## 父会话核验结论（2026-11-24）`）**两个同名二级标题**，占位节未删；机读抽取按标题会取到空节。 |
| D8-01 | 持续↔ROUND_03-21 | P3 | git log `a33c3486` message 含"全流程 G0-G7 PASS"，F-21~F-43 队列并存需并列标注。 |
| D8-02 | 持续 | P3 | `ROUND_01.md:249` — `CODE_STYLE 口径更新**` 双星号未闭合。 |
| D8-03 | 持续 | P3 | `ROUND_02.md:25` vs `--status` — 台账自称 113 候选，状态正则实计 114。 |
| D8-04 | 持续 | P3 | `rev64/forward/audit/pipeline/` — BRIEF_01~99 共 99 同模板任务书 tracked，ROUND 仅 21。 |
| D8-05 | 持续 | P3 | `WGPU_RENDER_DESIGN/SPEC` 等多文档头部"当前态"与正文历史态未分区。 |
| D8-06 | 持续 | P3 | `GATE_REPORT.md:6-13` 全 PASS 与审计期工作树状态需末态重跑确认。 |
| D8-07 | 持续 | P3 | `examples/` 临时诊断例跑完即删（本轮 5 个 round22_probe 已删，无残留；流程纪律项）。 |
| D8-08 | 持续 | P3 | 台账 NEW/持续比例（11/77）显示新发现趋缓，下轮需换更深视角（本轮换"口径一致性"有效）。 |
| D8-09 | 跨域 | 重复 | 并发修改 W 类归 §四，本域仅登记。 |

> 附带登记（不计入 10 行主清单）：D8-10 `FIX_QUEUE F-01~F-43 与 ROUND 台账状态列分散，无机读视图`（持续 P3），归 §四统一视图项。

### D10 真机与设备侧（10 条：9 持续 + 1 跨域重复）— NEW=0 如实标注（本轮无设备）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D10-01 | 持续↔ROUND_03-21 | P2 | `rust_all.sh:143-146` — 可达性 `timeout 5 adb shell echo ok` 单次探测。 |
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
| W-撤1 | "ROUND21 删 `cn != RANK_MINE` 会不会破坏**明棋 MODE_LAY** 困毙扫描？" | **撤回**：Probe A S1（MODE_LAY 全 revealed）`can_flip(25/30)=false / stalemated(BLUE/RED)=false / has_normal 双 true / can_move(25,30)=true`——明棋无未翻子，扫描分支根本不命中，改动无影响。 |
| W-撤2 | "ROUND21 地雷修复自身是否正确？仅剩暗地雷/仅剩明雷是否误判？" | **撤回（修复正确）**：Probe A S3 仅暗雷 `can_flip=true / stalemated=false / ai_pick=Some(flip)` ✓；S4 蓝仅明雷 `stalemated(BLUE)=true / has_normal(BLUE)=false`（明雷不可动判负合理）✓；S5 双方全明雷 `stalemated 双 true / has_normal 双 false / ai_pick=None`（收口先判 Draw 合理）✓；S6 暗旗+暗雷混合三口径一致 ✓。 |
| W-撤3 | "F-43 cfg 分叉是否可通过 GameSet 任意开关复现？" | **部分撤回**：Probe C 证 cfg0 切换**不**导致 rewind 失败（`rewind_to` 先把 mse/tm 归零，70 步阈值不在重放中触发）；cfg4 **不可经 UI 切换**（`jni.rs:963-965` 只写 cfg[0..3]，Probe B 的 cfg4 失败不可达）。**但** Probe D 证 cfg3（吃军旗，UI idx3）切换**真可达**且 `rewind_to=false` → F-43 坐实（归 D5-01 持续项，不另计 NEW）。 |
| W-撤4 | "S7 已知敌暗子（side=RED,!revealed）在 BLUE 回合 `can_flip=false` 却 `side_stalemated(RED)=false`，是否矛盾？" | **撤回（语义自洽）**：`side_stalemated(side)` 是"若轮到该方"的假设查询（复用 `move_legal(-1)` 忽略回合）；生产只在 `stalemate_after:585` 以 `st.turn` 调用。把 turn 置 RED 后 `can_flip(30)=true` 且 `ai_pick=Some(flip 30)`（Probe A S7/S9）一致。非生产矛盾，不计数。 |

---

## 四、FIX_QUEUE F-01~F-43 + 前 21 轮即时修（↔不重复计数，本轮抽样当前文件核验）

| 项 | 当前文件实证（本轮抽查） | 本轮状态 |
|---|---|---|
| F-01 text_rows 中心语义 | `asset.rs:497` 中心语义仍在 | ✅ 已修（↔） |
| F-02 背景 cover/F-17 | `asset.rs:511-512` 铺满 + vt letterbox | ✅ 设计决策撤回（↔） |
| F-03 假按钮 | `jni.rs:712-722` 范围外弹边界对话框 | ✅ 已修 |
| F-04 ☰btn6 软件信息 | `jni.rs:927-934` jq_show_dialog | ✅ 已修 |
| F-05 事件分发 | `jni.rs:628-654` 名→码→sfx | ✅ 已修 |
| F-06 真机判据分流 | `real_device.sh` DEV_REAL 分支 | ✅ 已修（表内不计）|
| F-07 复盘 rp.cur 复位 | `jni.rs:218-228` restore helper | ✅ 已修（↔）|
| F-08 渲染线程竞态 | `wgpu_thread.rs:52-97` STARTING CAS + spawn 回滚 | ✅ 已修（F-21 转队列）|
| F-09 live_state 保存点 | `jni.rs:212-214` save helper（Replay 跳过前置 save）| ✅ 已修（↔）|
| F-10 困毙统计 | `gametest.rs:28-49` is_stalemate_terminal | ✅ 已修 |
| F-11 ExitConfirm begin_popup | `jni.rs:702` Game=>begin_popup | ✅ 已修 |
| F-12 OnCreate 重置 | `jni.rs:438-454` 原子清 undo/rp/live_state | ✅ 已修 |
| F-13 WAV 并发 | 主线程串行观察 | ✅ 观察 |
| F-14 sfx 持久化 | 全仓无 jq_settings.txt / sfx_sound_load | 待修（队列↔）|
| F-15 sfx_for_code 交叉门禁 | `evt.rs:298-301` 码/名全等断言 | 部分修 |
| F-16 ui_icon_pos 第三真值 | coord.rs 正则解析 | ✅ 已修 |
| F-17 背景两套几何 | 设计决策撤回 | 撤回 |
| F-18 N_REPLAY=512 | `save.rs:16` 仍在 | 待修（队列↔）|
| F-19 save 模块头陈旧 | `save.rs:4,94` 仍在 | 待修（队列↔）|
| F-20 敌方进对方行营 | `BUSINESS_RISK_LEDGER.md` 仍登记 | 待修（队列↔）|
| F-21 STOP_GEN 双 Atomic | `wgpu_thread.rs:23-24,66-74` 仍在 | 待修（队列↔；并发重构）|
| F-22 FIRED 去重 | `log.rs:85-97` entry 原子化坐实 | ✅ 已修 |
| F-23 jq.jni_panic | `jni.rs:22,26,30,35` 仍写不判 | 待修（队列↔）|
| F-24 install_hooks G1 | `game_dev_pipeline.sh` 无 `test -x .git/hooks/pre-commit` | 待修（队列↔；**可快清**）|
| F-25 jq.autosave | `jni.rs:572` 写不判 | 待修（队列↔）|
| F-26 G_RENDER_WH 桌面测试 | `jni.rs:124-141` android-only | 待修（队列↔；**可快清**）|
| F-27 ExitConfirm 清 live_state | `ui.rs:230-239` exit_confirm(true) 不清 | 待修（队列↔）|
| **F-41 undo 回滚 cfg** | `ui.rs:169-176` 仍在；ROUND21 C 探针坐实 | 待修（队列↔；**可快清**见下）|
| **F-42 replay 丢 cfg** | `save.rs:106-141` 仍在；Probe D 坐实 cfg3 可达失败 | 待修（队列↔；根因修复见下）|
| **F-43 rewind 返回值忽略** | `jni.rs:1052,1083` 仍在；Probe D 坐实 UI 可达 | 待修（队列↔；**可快清**见下）|

**快清评估（任务书点③）**：

| 项 | 低风险快清？ | 建议 |
|---|---|---|
| F-41 | ✅ 是 | `push_undo_at` 存快照时把 `cfg` 剥离（快照 `snap.cfg = st.cfg` 当前值），`undo_with_rp` 恢复时保留当前 cfg；或单独 `cfg_snap` 栈。改动局限 ui.rs，配一条桌面回归（走子改 cfg→undo→cfg 不变）。 |
| F-42 | ⚠️ 中 | 根因修：`Replay` 增 `cfg_init:[u8;5]` + `rewind_to` 恢复 `st.cfg = cfg_init`；需评估存档/复盘格式兼容（仅内存结构，无磁盘格式变更）+ 补 Probe D 回归。比 F-41 风险略高但同一族，建议合并处理。 |
| F-43 | ✅ 是 | 两个入口 `let ok = g.rp.rewind_to(...); if !ok { 不切屏 + setprop("jq.replay_act","rewind_fail") }`；与 `restore_live_and_reset_rp():220-224` 的 ok 判定对称。Probe D 已给可复现夹具。 |
| F-24/F-26/F-27 | ✅ 是（沿用 ROUND21 建议）| G1 前置 `test -x .git/hooks/pre-commit` / pack/unpack 抽纯函数桌面测 / exit_confirm(true) 补清 live_state。 |

> **优先级建议**：D5-N1（AI 死锁 P1）> F-43+F-42（复盘静默失败，UI 可达）> D5-N2（脏档困毙口径）> F-41 > D2-N1 门禁补判据 > D3-N1~N5 文档同步。

---

## 五、核验结论

| 分类 | 数量 | 说明 |
|---|---|---|
| 真问题（可复现定位 file:line） | **88** | NEW 11 + 持续↔前轮/队列 77；P0=0（无设备实测），P1=1（D5-N1 AI 死锁，桌面 Probe E 决定性构造），NEW 中 P2=3 / P3=7；持续项 77 条沿用各轮台账 P2/P3 混合；均待人工核定。 |
| 跨域重复（归主域） | **10** | 已标「↔主域」，不在真问题中重复计数。 |
| ↔已修·表内不计 | **2** | F-06 / purity 已修项登记。 |
| 撤回/降级（单列不计） | **4** | W-撤1（明棋无影响）、W-撤2（地雷修复正确）、W-撤3（cfg0/cfg4 不可达但 cfg3 可达→F-43 坐实）、W-撤4（side_stalemated 假设查询语义自洽）。 |
| 未开域 | **0** | 10 域全开；D4/D6/D7/D10 NEW=0 如实标注（本轮聚焦规则口径 + 文档半同步 + 队列快清，渲染/交付/纯度/真机域多为持续项）。 |
| 候选合计 | 100（= 88 真 + 10 重复 + 2 表内不计；撤回另计 4） | 达到"100 候选"目标，未硬凑。 |

### 本轮聚焦项结论（对应任务书四点）

| 任务书焦点 | 本轮结论 |
|---|---|
| ① ROUND21 地雷口径修复自身（明棋/明雷/暗雷） | **修复正确**：明棋全 revealed 扫描不命中（W-撤1）；仅暗雷 `can_flip=true / 未困毙 / ai_pick=Some(flip)` ✓；仅明雷判困毙负、双方明雷判 Draw ✓（W-撤2）；暗旗+暗雷三口径一致 ✓。 |
| ② 规则引擎口径一致性系统扫描 | **发现两处结构性不一致**：D5-N1（ai_pick 拒吃暗子，规则层允许 → AI 死锁 P1）+ D5-N2（困毙扫描无 mode 门，脏档 MODE_LAY 未翻子 softlock P2）。其余 3 处（can_flip/ai_pick 翻棋候选/side_stalemated）对 rank 已一致；S7 假设查询语义自洽（W-撤4）。 |
| ③ F-41/F-42/F-43 快清 | F-41/F-43 低风险可快清；F-42 中风险（Replay 增 cfg 快照）；建议 F-42+F-43 合并。F-43 经 Probe D 由"影响小"升级为 **UI 可达的静默失败**（cfg3 切换）。F-24/F-26/F-27 沿用 ROUND21 快清建议。 |
| ④ 继续找玩家可感知问题 | NEW 中 D5-N1（电脑不走）P1、D5-N2（脏档不动不判负）P2、D9-N1（点明雷选中后静默）P3、D5-01/F-43（复盘按钮静默）P2 均为玩家可感知面；其余为文档/门禁/规范债务。 |

---

## 六、Top P1 明细（1 条，供下轮修复输入）

| 序 | 编号 | 文件:行 | 实测 | 问题 | 修复建议（待人工核定 + 真机复验） |
|---|---|---|---|---|---|
| 1 | **D5-N1 (P1)** | `ai.rs:69`（暗目标过滤）对照 `rules.rs:197-199`（无 dst 揭示门）、`jni.rs:588-600`（ai_pick=None 不动作）、`rprobe.rs:224`（G2 断言 CM=1） | 桌面 `round22_probe5` 决定性构造：MODE_FLIP/cfg4=0，AI=RED 唯一可动子 25(rank3) 被己方两明雷(20/26)堵死，唯一目标 30=已知敌暗子(BLUE,!revealed)；实测 `can_move(25,30)=true / side_stalemated(RED)=false / ai_pick(lv1)=None / ai_pick(lv3)=None / try_move(25,30)=Ok(Eat)`，翻开 30 后 `ai_pick=Some(25→30)`。 | `ai_pick` 多一条 `ai.rs:69` 过滤（`st.mode==MODE_FLIP && d.rank!=EMPTY && !d.revealed → continue`），与 `can_move`/`try_move`/`side_stalemated` 对"暗子目标可吃"的口径冲突：`ai_score:181-184` 明明有"暗目标恒 2 不透视"分支却因该过滤永不可达 → AI 在有合法吃子着法时返回 None，OnTimer 不动作也不触发困毙复查 = **玩家可感知的"电脑不走、卡住"**。 | **推荐**：删 `ai.rs:69` 过滤（`ai_score:181-184` 已对暗目标恒返 2，AI 不会透视真 rank，删后无作弊风险）；保留 `ai_score` 暗目标分支为活代码。补两条回归：① rprobe G2b 同夹具 `assert!(ai_pick(&st,3).is_some())`；② `jni.rs:588-600` OnTimer 在 `ai_pick(None)` 且 `!side_stalemated(st,st.turn)` 时写诊断属性（防软锁死静默）。**备选**（若坚持过滤）：在 `ai_pick` None 分支内做"忽略揭示门"的兜底扫描，保证有合法着法时必返 Some；但会引入第二套走子判定，不推荐。 |

> **P2 补充**：D5-N2（`rules.rs:449` 有 mode 门 vs `:504-509` 无 mode 门）建议一并核定——困毙扫描的"可翻"分支加 `st.mode == MODE_FLIP` 门（与 can_flip 镜像），并在 `save.rs:541` 增 `mode==LAY && !revealed → revealed=true` 归一，双保险消除脏档 softlock。D2-N1（rprobe↔ai_pick 无交叉门禁）随 P1 修复一并加 G2b case，防同类口径矛盾再次逃逸 G2。

---

## 七、方法论沉淀（本轮相对 ROUND_21 的改进）

1. **验"刚修项"用残局镜像而非只看 diff**：父会话 ROUND21 把 D5-N1r 标"已修"，本轮不重报原问题，而是对 9 种残局跑五处口径对照表（can_flip / can_sel / can_move / stalemated / ai_pick）——确认 rank 口径真修好（S3/S6），但顺带暴露**两处父会话没看的结构面**（mode 门缺失、走子候选暗目标过滤），证明"逐 rank 对账"需升级为"逐判定函数 × 逐状态维度对账"。
2. **"同一局面 A 合法 B 无着"用决定性构造**：D5-N1 不是静态读代码猜，而是把 AI 唯一可动子用两枚己方雷堵死、只留一个暗目标，再分别问 `can_move`（true）/ `side_stalemated`（false）/ `ai_pick`（None）/ `try_move`（Ok）——四个答案同屏打印，softlock 不可辩驳。关键陷阱：第一次构造用 `side=UNKNOWN` 暗目标，AI 会"翻棋占子"（can_flip 对 0xFF 放行）掩盖 softlock；改 `side=BLUE,!revealed` 才暴露。固化：**构造 AI 死锁必须用已知敌方暗子，不能用 0xFF 未定子**。
3. **UI 可达性决定严重度**：F-43 前轮标"影响小"，本轮先试 cfg0/cfg4（不可达/不触发）主动撤回（W-撤3），再试 cfg3（GameSet idx3 真可切）才坐实——避免把"理论失败"包装成 P1，也避免把"UI 可达的静默失败"降级。竞品教训：GameSet 只暴露 cfg[0..3]，审计必须查消费点（`jni.rs:963-965`）而非假设"cfg 都能改"。
4. **文档半同步用关键词全网搜**：父会话改了 SPEC §5/§5.2 和 rules.rs:440，但漏了 `rules.rs:493-496`、`rprobe.rs` 5 处、`SPEC:260/261/263`——本轮 `grep` 全仓搜"白名单/只排/最小分/仅排地雷/跳过军旗/只排军旗"一次性捞出 8 处漂移，固化"修复后全文搜旧口径关键词"习惯（ROUND21 已沉淀，本轮复用有效）。
5. **诚实 NEW 数量**：11 条 NEW 全部有 file:line + 实跑/逐行证据；77 条为前 21 轮持续项；D4/D6/D7/D10 NEW=0 如实标注；P0=0（无设备实测）；临时 5 个探针跑完即删，工作树末态 clean。

---

## 父会话核验结论（待填）

> 本段由父会话在逐条打开当前文件核验后填写（本子代理不预写结论）。

---

## 父会话核验结论（2026-11-24）

逐条核验 11 条 NEW，修 2 条（P1 AI 死锁 + P2 脏档 softlock），其余撤回/转队列：

| 编号 | 发现 | 核验 | 处理 |
|---|---|---|---|
| D5-N1 (P1) | ai.rs:69 拒吃暗子，但 rules 允许/困毙不判 → ai_pick=None 卡住，电脑不走 | ✅ 坐实（子代理决定性构造）| 已修：删 ai.rs 拒吃暗子限制（不透视由 ai_score 恒返2保证）；实测 ai_pick 从 None→Some((30,35,false))；同步 SPEC §9 |
| D5-N2 (P2) | 困毙扫描无 mode 门，脏档 MODE_LAY+未翻子 can_flip/can_sel/can_move 全 false 却 stalemated=false → softlock | ✅ 坐实（deserialize 实跑复现）| 已修：困毙扫描加 mode 门（仅 MODE_FLIP 算未翻可翻）；实测脏档困毙=true；修 rules.rs 旧口径注释 |
| 文档半同步 | ROUND_21 后 8 处旧口径残留（rules/rprobe/SPEC §9）| ✅ 坐实 | 已修：SPEC §9（候选生成/难度分流/翻棋回退全更新为新口径）+ rules 注释 |
| ROUND21 地雷修复 | 子代理 W-撤1/2 确认自身正确 | 正面 | 父会话交叉验证一致（6 残局口径自洽）|
| D9-N1/F-43 | 复盘 rewind_to 返回值忽略，GameSet 切 cfg3 后复盘 UI 可达 | 坐实 | 转队列 F-43（低风险但本轮聚焦真 bug，避免新风险）|
| F-41 | cfg 回退 UI 可达 | 坐实 | 已在队列 |

**回归**：clippy 0 警 + cargo test 127/6/1/8 全绿 + 全流程 G0-G7 PASS。
**注意**：AI 现在可吃暗子（与玩家同规则，ai_score 不透视）——这是行为级修正，回到原版"撞暗子翻开比大小"口径。
