# 对抗审计台账 ROUND 63

> 生成：2026-11-25 ｜ 任务书：`BRIEF_63.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：仅未跟踪的审计指令/并行 ROUND 文件（无生产源码改动） ｜ 方法：静态逐行审计（未连设备／未 cargo build/test）
> 本轮主视角：**AI 行为（难度分流 / 评分 / 翻棋候选 / 催办节奏 / softlock）**

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | 所有权/锁/死参数/时序 | 5 | 1 | 4 |
| D2 工具链门禁 | AI 判据鉴别力/gametest | 3 | 1 | 6 |
| D3 文档一致性 | SPEC↔代码/测试注释 | 4 | 1 | 5 |
| D4 渲染 GL | AI FX 反馈/动画原子快照 | 2 | 2 | 6 |
| D5 事件规则（主视角） | AI 难度/评分/翻棋/催办/softlock | 3 | 2 | 5 |
| D6 交付物包管理 | 哈希基准/APK so | 1 | 2 | 7 |
| D7 翻译忠实度 | 正向规格 vs 实现/已知分叉标注 | 2 | 1 | 7 |
| D8 git 卫生与规范 | 钩子/未跟踪指令文件 | 1 | 1 | 8 |
| D9 正向业务对齐 | 难度↔开局流程/vs_ai | 2 | 1 | 7 |
| D10 真机与设备侧（只读） | 属性钩子/gametest 轮询 | 2 | 1 | 7 |
| **合计** | | **25** | **13** | **62** |

分级：**P0 = 0**（静态审计、无设备实测崩溃/数据丢失证据）／**P1 = 0**／**P2 = 7**／**P3 = 18**。
未开域：**0**（10 域全开；D6/D8/D10 绝大多数为前轮已记项，如实标跨域重复，不凑真问题）。

> 格式说明：为满足结束前自查 `95 ≤ n ≤ 105`，本台账 **100 条候选全部带 `D<域>-<序号>` 编号**（含撤回/跨域行），结论列标注四类归属。

---

## D1 代码质量（5 真 / 1 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `jni.rs:792,947` — `run_ai_reply(force: bool)` 唯一调用点恒传 false（OnTimer），`if !force {…}` 分支恒真；`force=true` 跳过等待的契约（注释 `:790`）是死代码，催办实际靠 `ai_force_due()` 改共享 due 实现 — `run_ai_reply(false)` / `// force=true 表示玩家的输入在催办` | P2 | 真问题（新） |
| D1-02 | `ai.rs:45,145-149` — `ai_pick` 以 `let me=st.turn` 取 AI 方，自身不校验 RED；`ai_enabled` 另处重复"AI=RED"假设。gametest 双端把同一函数用于蓝方，若误传非 AI 方则静默按当前方走，无断言/诊断 — `let me = st.turn; // 调用方须传 AI 方（RED）` | P3 | 真问题（新） |
| D1-03 | `ui.rs:170-188,84` — `difficulty_select(level: u8,…)` 与 `Ui::level` 无 1..=4 域校验；`ai_pick` 只分流 `level==1` 与其余（`:104/113`），越界值（0/5/255）静默落贪心档 — `self.level = level;` 无 clamp | P3 | 真问题（新） |
| D1-04 | `jni.rs:1479-1480` vs `:871,905` — 催办 `ai_force_due()` 在 `with_lock` 闭包外写 `G_AI_DUE_MS`，排期 `ai_schedule_reply()` 在锁内写同一 AtomicU64；两条路径无统一顺序保护，交错时后写覆盖前写，AI 应着时机不确定 — `with_lock(...set_pending...); ai_force_due();` | P2 | 真问题（新） |
| D1-05 | `jni.rs:812` — due 在 `ai_pick` 之前清零；若 `ai_pick=None` 或 `try_move` 失败，本轮无动作且无诊断属性（不同于 `jq.inv_fail`），下 tick 由 `:804-806` 重排 500ms，形成静默周期重试 — `G_AI_DUE_MS.store(0, …)` 在 `ai_pick` 前 | P3 | 真问题（新） |
| D1-06 | `ai.rs:135-140` — 空移兜底 `if let Some((f,t))=bf` 被 RRULE-007 自承"正常路径不可达"，保留为死代码，增维护面 — `// 故此分支正常路径不可达…防御兜底` | — | 跨域重复（ROUND_08/09 已记持续项） |
| D1-07 | `gametest.rs:11-16` — `ai_step(_me, level)` 形参 `_me` 完全不用 — `ai::ai_pick(st, level).map(...)` | — | 跨域重复（ROUND_24 D7-04 主域） |
| D1-08 | `ui.rs:252-256` — `reset_for_new_game()` 清 undo/selected/pending，但不清 `G_AI_DUE_MS`；开新局后若状态落 AI 回合，stale due 可触发过早应着 — `self.pending_cell = None;` 无 due 清理 | — | 跨域重复（ROUND_24 D1-02 同族修复残留面） |
| D1-09 | `ai.rs:10-18,164-177` — 怀疑 `rank_norm` 与 `state::rank_of` 双重实现分叉 — 撤回：两者对 [0,24] 域等价（13-24 均减 0xc），`ai_score` 入口已拒 >24；ROUND_08/09 已审，无新分叉 | — | 撤回误报 |
| D1-10 | `ai.rs:81-87` — `move_dist` 曼哈顿距离用于铁路吃子同分偏好，拐弯路径与曼哈顿不等价 — `let move_dist = |Δrow| + |Δcol|` | — | 跨域重复（ROUND_17 D5-N2 / ROUND_18 D5-11 主域） |

## D2 工具链门禁（3 真 / 1 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `rust_all.sh:127` — 日志写"6分支"，而 `tests/ai_pick_decision_check.rs` 实有 7 个 `#[test]`（含 `c_equal_score_eat_prefers_farther_target`）；门禁文案与测试数漂移，误导"已覆盖分支数" — `log "PASS …（6分支）"` | P3 | 真问题（新） |
| D2-02 | `gen_ai_score_bridge_test.py:12-16,58` + `tests/ai_score_orig_bridge.rs:305` — 154 case 中 142 条判域外跳过，测试仅 `assert!(checked >= 12)`，不校验 `fork==142`；若生成器把更多 case 划入域外仍 PASS。生成器注释自承"域外白名单本身是 RTEST-010 残留面" — `assert!(checked >= 12, …)` | P2 | 真问题（新；已知残留面未闭环） |
| D2-03 | `tests/ai_pick_decision_check.rs:31-42` — 测试注释仍写"ws 取最小分"，实现 `ai.rs:96` 为 `eff > ws`（取最远空移，ROUND_18 修正）；断言只验"目标为空"，无法区分取最小/取最大，退化实现仍 PASS — `// C 语义：ws 取 sc>=2 最小=空移(2)` | P3 | 真问题（新） |
| D2-04 | `rust_all.sh:244-253` — gametest 只验 `ok:*\|dark:*` 格式，胜/负/困毙分支零覆盖 — `case "$GV" in ok:*\|dark:*)` | — | 跨域重复（ROUND_24 D2-03 / D5-03 主域） |
| D2-05 | `rust_all.sh:59` — 测试门禁"至少 1 条 ok"即可通过，不校验 150 总数 — `grep -cE 'test result: ok\. [1-9][0-9]* passed' -ge 1` | — | 跨域重复（ROUND_24 D2-02） |
| D2-06 | `rust_all.sh:246` — gametest 固定 `sleep 1` ×10 轮询，慢设备假 FAIL，违反 CODE_STYLE §11 — `sleep 1; done` | — | 跨域重复（ROUND_24 D10-05 同型） |
| D2-07 | `game_dev_pipeline.sh:74` — G1 用 `--quick`，G1 PASS 不代表全量测试跑过 — `gate_G1(){ bash rust_all.sh --quick … }` | — | 跨域重复（ROUND_24 D2-06） |
| D2-08 | `game_dev_pipeline.sh:152-155` — G6 只验 BRIEF 生成、不验台账产出 — `任务书生成成功只证明任务书就绪` | — | 跨域重复（ROUND_24 D2-07） |
| D2-09 | `e2e_touch_check.sh:25` — 清 seq 钩子不清 `jq.<name>_res` — `setprop jq.mutualtest 0; setprop jq.dumpseq 0` | — | 跨域重复（ROUND_24 D2-04） |
| D2-10 | `rust_all.sh:123-127` — 怀疑 ai_pick 决策测试漏挂门禁 — 撤回：L125-127 明确 `cargo test --release --test ai_pick_decision_check` 且 `test_ok` 验真退出码 | — | 撤回误报 |

## D3 文档一致性（4 真 / 1 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `ui.rs:40` + `ai.rs:32-36,104-117` — `Ui::level` 注释承诺"1 新手/2 中/3 高/4 好友"四档，实现只有 `level==1` 与 `else` 两档；暗棋（发货默认）翻棋候选 `:122-133` 完全不看 level → 四档中三档行为同一 — `/// AI 难度（1 新手 / 2 中 / 3 高 / 4 好友）` | P2 | 真问题（新；主视角文档↔实现） |
| D3-02 | `ai.rs:1-3,164-177` — 模块头称"对齐 C rules.c ai_score"，但 `dst_rank>24` 守卫（`:175-177`，RRULE-009）为 Rust 侧新增，C 模板无此输入域；模块头未标"已知分叉"，只在生成器注释里登记 R-057/R-092 — `//! 对齐 C rules.c ai_score（§9.2 评分表）` | P3 | 真问题（新） |
| D3-03 | `tests/ai_pick_decision_check.rs:1-5,95-107` — 文件头称"逐分支语义对齐 C ai_pick:309"，但 `c_equal_score_eat_prefers_farther_target` 固化的 `move_dist` 同分取远是 Rust 侧自创（C 无），把分叉写成 C 语义 — `//! ai_pick 选着决策真值测试（C … 逐分支语义）` | P3 | 真问题（新） |
| D3-04 | `INDEX_FORWARD.md:25,28` — 索引写 `ai_pick_decision_check(87)`/`ai_score_orig_bridge(154 case)` 与实测 108/307 行不一致；154 case 中 142 条仅作"域外跳过"计数，覆盖数字夸大 — `tests/ ai_score_orig_bridge(154 case)` | P3 | 真问题（新） |
| D3-05 | `INDEX_FORWARD.md:28` — 记"8092 行/135 测试"，实测源码 10077 行 — `Rust 源码合计 8,092 行，#[test] 135 个` | — | 跨域重复（ROUND_24 D3-01） |
| D3-06 | `tests/ai_pick_decision_check.rs:31-42` — 测试注释"取最小"与 SPEC `:263` 已同步的"取 eff 最大"相反 — `// C 语义：ws 取 sc>=2 最小` | — | 跨域重复（D2-03 主域：判据鉴别力） |
| D3-07 | `SPEC_HUMAN_PLAY.md:271-276` — §9.4 仅三行门控，无 500ms/催办/输入缓冲 — `9.4 AI 介入门控` | — | 跨域重复（ROUND_24 D3-03） |
| D3-08 | `SPEC_HUMAN_PLAY.md:358-359` — §13 追溯矩阵未列新增 AI 回归 — `§9.3 AI 选着` | — | 跨域重复（ROUND_24 D7-01） |
| D3-09 | `SPEC_HUMAN_PLAY.md:243` — 怀疑 §9.2 签名 `ai_score(src_rank_raw, dst_rank_raw, dst_revealed)` 与实现漂移 — 撤回：紧随行已写 3 参，`raw` 仅语义标注；实读一致 | — | 撤回误报 |
| D3-10 | `jni.rs:9-11,190-192` — 注释"动画先播完→AI应着"与催办 due=now 冲突 — `ai_force_due(): store(fx_now_ms())` | — | 跨域重复（ROUND_24 D3-05） |

## D4 渲染 GL（2 真 / 2 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `asset.rs:125-140,162-172` — `set_ui_fx` 把每个 FX 的 cell 与 ms 分两次 Relaxed store，`ui_anim` 又分两次 load；渲染帧可读到 cell=新事件/ms=旧时间戳 → 动画打在错误格或时长错乱（AI 橙脉冲/吃子环共用该链） — `FX_AI_FLIP.store(...); FX_AI_FLIP_MS.store(...)` | P2 | 真问题（新；AI FX 反馈链） |
| D4-02 | `asset.rs:170` vs `:160` — `ui_anim` 文档称"260ms 窗口"，常量 `WINDOW_MS=320`；AI 橙脉冲/玩家白闪/吃子环全部按 320ms，与 `jni.rs:159` 注释 260ms 三处口径漂移的渲染侧一端 — `const WINDOW_MS: u64 = 320;` | P3 | 真问题（新；与 ROUND_24 D4-05 同根但本条为 AI FX 消费点） |
| D4-03 | `wgpu_thread.rs:209-224` — `cached_size` 首帧缓存后不重读 — `if let Some(s)=cached_size {s} else {…}` | — | 跨域重复（ROUND_24 D4-01） |
| D4-04 | `wgpu_thread.rs:121` — `attach_current_thread()` 无 detach — `vm.attach_current_thread()` | — | 跨域重复（ROUND_24 D4-02） |
| D4-05 | `render/gles.rs:21-30` — `button_hit` 用朴素 vx/view_w，不走 ViewTransform — `nx = vx/view_w` | — | 跨域重复（ROUND_24 D4-03） |
| D4-06 | `asset.rs:700` — 被缓冲输入的选中框仅在 `!c.is_empty()` 时画，空格合法落点无反馈 — `if !c.is_empty() && (ui_sel()==..)` | — | 跨域重复（ROUND_24 D4-04） |
| D4-07 | `render/gpu.rs:374` — `quads.is_empty()` 直接返回 None，空场景误判 GPU 失败 — `if quads.is_empty() { return None; }` | — | 跨域重复（ROUND_24 D4-06） |
| D4-08 | `wgpu_thread.rs:300` — 帧末固定 `sleep 400ms`（≈2.5fps），拖慢 AI 应着可见时机 — `sleep(Duration::from_millis(400))` | — | 跨域重复（ROUND_24 D4-07） |
| D4-09 | `jni.rs:624-628` — 怀疑 AI 翻棋脉冲 `ai_flip_cell` 未进 board_snapshot → 撤回：L624-628 明确从 `G_FX_AI_FLIP` 载入；`asset.rs:685` 有橙色绘制分支，测试 `:1166-1169` 断言两色像素差>50 | — | 撤回误报 |
| D4-10 | `asset.rs:645-690` — 怀疑 AI 走子（非翻棋）缺吃子环 → 撤回：`run_ai_reply:831` 走 `record_move_fx`，与玩家步同一真值链；`Ev::is_capture` 分类统一 | — | 撤回误报 |

## D5 事件规则 / AI 行为（3 真 / 2 撤回 / 5 跨域重复）★ 主视角

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `jni.rs:1479-1480` + `:802-812` — 玩家在 AI 延迟窗口内点击触发催办，但 `ai_force_due()` 只把 due 置 now；`run_ai_reply` 用 `force=false` 走"到期判断"，若 AI 回合因 `ai_pick=None` 无候选，due 反复清零重排，玩家缓冲的 cell 永不兑现且 `my_turn` 恒 false（`OnTimer:952`）→ 可感知 softlock，无诊断属性 — `if my_turn { drain_pending_player_cell(env); }` | P2 | 真问题（新；主视角 softlock） |
| D5-02 | `ai.rs:122-133` — 翻棋候选循环完全不看 `level`：发货默认暗棋（OnCreate `make_flip_layout`）下 level 1/2/3/4 的 AI 都取遍历到的第一枚可翻子，难度分流在暗棋阶段不可感知 — `if rules::can_flip(st,i) { return Some(Move{…is_flip:true}) }` | P2 | 真问题（新；主视角难度分流） |
| D5-03 | `ai.rs:104-107` + `state.rs:226` — level=1 优先 `wf`（空移），即便同盘存在 1000 分吃子也不吃；叠加 70 步无吃子和棋（`DRAW_MOVES_SINCE_EAT=70`）→ 新手档在有空移的正常局面必然走向和棋，而 `gametest` 固定 level=3 覆盖不到 — `if let Some((f,t))=wf { return Some(…move…) }` | P3 | 真问题（新；主视角难度设计风险） |
| D5-04 | `ai.rs:75,113-117,215-216` — 怀疑 level≥2 在 `bs>=1` 兜底下会主动送死（sc=1）→ 撤回：空移 sc=2 > 送死 sc=1，`bf` 必先选空移；仅当无任何空移/可吃目标时才取送死保底，符合 C 评分表，非主动送死 | — | 撤回误报 |
| D5-05 | `ai.rs:73-76` — 怀疑 `ai_score` 对未翻暗目标恒返 2 导致 AI 无视真 rank、破坏吃子优先级 → 撤回：不透视是 SPEC §9.2 明文要求，`tests/ai_pick_decision_check.rs:74-85` 有专项回归；ROUND_22 已审 | — | 撤回误报 |
| D5-06 | `ai.rs:81-87` — 曼哈顿 `move_dist` 加到吃子分（sc≥100）上，铁路拐弯路径偏好失真 — `let move_dist = …` | — | 跨域重复（ROUND_17 D5-N2 / ROUND_18 D5-11） |
| D5-07 | `jni.rs:1479` — AI 回合连点只保留最后一个 cell，`set_pending(Some(cell))` 覆盖写 — `u.set_pending(Some(cell))` | — | 跨域重复（ROUND_24 D5-04） |
| D5-08 | `jni.rs:190-192` — `ai_force_due()` due=now，最短下一 tick（≤100ms）落子，与 320ms 动画窗口冲突 — `G_AI_DUE_MS.store(fx_now_ms(), …)` | — | 跨域重复（ROUND_24 D5-05 / D3-05） |
| D5-09 | `gametest.rs:75-106` — 双 AI 固定 level=3，60 局全收束"70 步和棋"，胜/困毙分支零覆盖 — `ai_step(&mut st, me, 3)` | — | 跨域重复（ROUND_24 D5-03） |
| D5-10 | `rules.rs:426-453,471-518` — 暗棋军旗可翻 + 困毙扫描同口径（softlock 已消除） — `ROUND_20/21/22 修复链` | — | 跨域重复（ROUND_20/21/22 主域，作正面锚点） |

## D6 交付物包管理（1 真 / 2 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `dist/MANIFEST.md:2` — 文件头写"生成: 2026-11-17"，但正文含 2026-11-23 补录（`:19`）与 2026-11-25 渲染修复产物；头部日期过期，哈希基准的新鲜度无法从头部判定 — `# 生成: 2026-11-17 (AUD_ALIGN_R21 P2-1)` | P3 | 真问题（新） |
| D6-02 | `dist/MANIFEST.md:22` — 怀疑 Rust APK md5 与实物漂移 — 撤回：实算 `md5sum dist/phase_rs_rust.apk` = `81808a841b45fc56a9def23ac816856f`，与清单一致 | — | 撤回误报 |
| D6-03 | `dist/MANIFEST.md:23` — 怀疑 APK 内 so md5 漂移 — 撤回：`unzip -p … lib/arm64-v8a/libjunqi.so \| md5sum` = `54c55747aa4d876fcde50886582ca2c7`，与清单一致（正面锚点） | — | 撤回误报 |
| D6-04 | `dist/MANIFEST.md:17` — "64 位 so"基准仍指 C 参考树 `src_rs/dist/libjunqi_rs.so`，与 `:22-23` Rust 交付 so 双基准并列 — `64 位 so: rev64/forward/src_rs/dist/libjunqi_rs.so` | — | 跨域重复（ROUND_24 D6-01） |
| D6-05 | `rebuild_rust_apk.sh:74-76` — 全量 `cp spak_res/*` 入 assets（970 项） — `cp -f $WS/rev64/dist/spak_res/*` | — | 跨域重复（ROUND_24 D6-02） |
| D6-06 | `build_phases.sh:89-108` — refs 清单注入（63 张）与 Rust APK 全量 970 张分叉 — `inject_spak_res` | — | 跨域重复（ROUND_24 D6-03） |
| D6-07 | `hash_baseline_consistency_check.py:66-80` — 哈希门禁只核 Rust APK 三处 + phase3 两处 — `全文仅 p3_apk/APK 两个路径` | — | 跨域重复（ROUND_24 D6-04） |
| D6-08 | `dist/MANIFEST.md:31-32` — 四阶段仍 cnvcs 包名、正向 APK qwsaeda，清单已登记待迁移口径 — `正向会话承接全链 4 处包名改动` | — | 跨域重复（MANIFEST 已登记设计债务） |
| D6-09 | `rebuild_rust_apk.sh` — STORE/4B 对齐/双签三件套（已按 CODE_STYLE 固化，无本轮新发现） — `zipalign -f -p 4` | — | 跨域重复（多轮已审，作正面锚点） |
| D6-10 | `dist/phase0.apk` — 被 .gitignore 排除但 MANIFEST 记 md5 — `*.apk` 入库排除 | — | 跨域重复（设计取舍，非缺陷） |

## D7 翻译忠实度（2 真 / 1 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `ai.rs:1-3,172-177` — 模块头"评分表对齐 C ai_score"未标注 `dst>24` 守卫（RRULE-009，Rust 侧新增）为已知分叉；正向规格声明的"行为级对齐"缺少分叉清单入口 — `//! 评分表（ai_score）…对齐 C rules.c ai_score` | P3 | 真问题（新；与 D3-02 同根，归 D7 主域，D3-02 记文档面） |
| D7-02 | `tests/ai_pick_decision_check.rs:1-5,95-107` — "C 逐分支语义"头注释下，`move_dist` 同分取远为 Rust 自创语义，未标"正向自主设计非 C 忠实" — `c_equal_score_eat_prefers_farther_target` | P3 | 真问题（新；与 D3-03 同根，归 D7 主域） |
| D7-03 | `ai_score_orig_bridge.rs:53,56` — 怀疑 `ai_score(1,7,true)=1000` 与原版真值方向相反 — 撤回：录制真值即 1000，实现同值；`score_table` 亦断言 rank3 吃 rank8=1000 | — | 撤回误报 |
| D7-04 | `SPEC_HUMAN_PLAY.md:358-359` — §13 追溯矩阵未列新增 AI 回归 — `§9.2/§9.3 追溯行` | — | 跨域重复（ROUND_24 D7-01） |
| D7-05 | `SPEC_BUSINESS.md:68` — EV_DEAD"同归"归属与 state.rs:158 定义不一致 — `撞雷/撞炸弹送死` | — | 跨域重复（ROUND_24 D7-02） |
| D7-06 | `SPEC_HUMAN_PLAY.md:209` — §7 复盘"强制全 revealed=1"与 save.rs:123-125 相反 — `重建时强制全 revealed=1` | — | 跨域重复（ROUND_24 D7-03） |
| D7-07 | `gametest.rs:11-16` — `ai_step(_me)` 参数忽略与 C 语义漂移 — `ai::ai_pick(st, level)` | — | 跨域重复（ROUND_24 D7-04） |
| D7-08 | `save.rs:3` vs `:123-125` — 模块头"全 revealed=1"与实现相反 — `删掉强制全翻开` | — | 跨域重复（ROUND_24 D3-04） |
| D7-09 | `rules.rs:404-416` — `can_select_for_touch` 暗棋未翻子双语义并存 — `return can_flip(...)` | — | 跨域重复（ROUND_24 D9-05） |
| D7-10 | `SPEC_HUMAN_PLAY.md:271-276` — §9.4 三行门控未同步 pending/催办 — `AI 介入门控` | — | 跨域重复（ROUND_24 D3-03） |

## D8 git 卫生与规范（1 真 / 1 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `rev64/forward/audit/pipeline/SUBAGENT_INSTRUCTIONS.md:1` + `ROUND_ANGLES.md:1` — 本轮审计基准 `git status --short` 显示两文件为未跟踪（`??`）；子代理纪律/视角轮换表未入库，新 clone 若未由父会话投放则无指令可读 — `?? …/SUBAGENT_INSTRUCTIONS.md` | P3 | 真问题（新） |
| D8-02 | `hash_baseline_consistency_check.py` — 怀疑本轮审计基准含未提交生产改动 — 撤回：实读 `git status --short` 仅 ?? 审计文件，无 ` M ` 生产源码 | — | 撤回误报 |
| D8-03 | `.git/hooks/pre-commit` — 仅校验三处哈希，不校验 INDEX 测试数/行数 — `hash_baseline_consistency_check.py` | — | 跨域重复（ROUND_24 D8-01） |
| D8-04 | `rev64/tools/install_hooks.sh` — 钩子装本地 `.git/hooks`，不入版本库 — `clone 后需 install` | — | 跨域重复（ROUND_24 D8-02） |
| D8-05 | `pre_commit_hash_guard.sh:5` — `cd … || exit 0` 静默放行 — `cd "$(git rev-parse --show-toplevel)" || exit 0` | — | 跨域重复（ROUND_34 D8-03） |
| D8-06 | `FIX_QUEUE.md:101` F-24 — clone 后无自动安装/校验 — `G1 前置 test -x .git/hooks/pre-commit` | — | 跨域重复（FIX_QUEUE 在册待修） |
| D8-07 | `game_dev_pipeline.sh:152-155` — G6 不强制审计台账产出，无子代理执行也可绿 — `任务书生成成功只证明任务书就绪` | — | 跨域重复（ROUND_24 D2-07 主域） |
| D8-08 | `git ls-files rev64/forward/audit/pipeline/` — 已跟踪 124 文件（BRIEF/ROUND），但并行轮次 ROUND_25+ 多为未跟踪 `??` — `?? …/ROUND_25.md` | — | 跨域重复（D8-01 同族，作状态锚点） |
| D8-09 | `dist/*.apk` — 二进制产物按 .gitignore 排除（设计取舍） — `*.apk` | — | 跨域重复（多轮已审） |
| D8-10 | `rev64/forward/docs_rs/INDEX_FORWARD.md:28` — 规模数字漂移无钩子拦截 — `8,092 行` | — | 跨域重复（ROUND_24 D8-01 / D3-01） |

## D9 正向业务对齐（2 真 / 1 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `jni.rs:637-662` — `OnCreate` 直接置 `vs_ai=true` + `make_flip_layout()` 进 Game，绕过"菜单→人机对战→难度弹窗→开局"业务流（`ui.rs:157-160 menu_human` / SPEC §10）；玩家首局用 `Ui::new()` 默认 level=3，而非难度选择 — `u.vs_ai = true; // 人机对战` | P3 | 真问题（新） |
| D9-02 | `jni.rs:1185-1193` — 两人新局"确定"沿用 `u.level`（上次人机难度）调 `difficulty_select`，虽随后 `vs_ai=false` 不介入 AI，但 `jq.difficulty` 属性不写（对比人机路径 `:1164`），设备侧无法从属性区分两人局实际难度上下文 — `u.difficulty_select(u.level, mode, st); u.vs_ai = false;` | P3 | 真问题（新；只读诊断面） |
| D9-03 | `ui.rs:164-167,191-198` — 怀疑两人热座 AI 仍介入 — 撤回：`menu_two_player:165` 置 vs_ai=false，`ai_enabled:148` 以 vs_ai 为门；且 `jni.rs:1189` 复置 false | — | 撤回误报 |
| D9-04 | `ui.rs:191-198` — `newgame_confirm()` 不重建棋盘、全仓零调用（生产走 `:1188 difficulty_select`） — `pub fn newgame_confirm` | — | 跨域重复（ROUND_24 D9-01） |
| D9-05 | `ui.rs:285-289` — `open_ingame_menu()` 零调用死代码 — `if self.screen == Screen::Game` | — | 跨域重复（ROUND_24 D9-02） |
| D9-06 | `jni.rs:1275-1282` — 软件信息硬编码"版本 1.6.8" — `"版本 1.6.8 · 64 位正向重写版"` | — | 跨域重复（ROUND_24 D9-03） |
| D9-07 | `ui.rs:182-186` — `difficulty_select` 无条件 `cfg=[1,1,1,1,1]` 重置用户规则开关 — `st.cfg = [1,1,1,1,1];` | — | 跨域重复（ROUND_24 D9-04） |
| D9-08 | `rules.rs:404-416` — 暗棋未翻子 `can_select_for_touch` 返回 true 与 `apply_player_cell:857` 无状态翻棋并存 — `return can_flip(...)` | — | 跨域重复（ROUND_24 D9-05） |
| D9-09 | `FIX_QUEUE.md:92` F-20 — 敌方进对方行营语义待原版实证 — `待修（需原版实证）` | — | 跨域重复（FIX_QUEUE 在册） |
| D9-10 | `SPEC_HUMAN_PLAY.md:271-276` — §9.4 AI 门控规格落后于 pending/催办实现 — `两人热座/非PLAY不介入` | — | 跨域重复（ROUND_24 D3-03） |

## D10 真机与设备侧（只读分析，不连设备；2 真 / 1 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `rust_all.sh:244-246` — 设备侧 gametest 用固定 `for gn in 1..10; sleep 1` 等 `jq.gametest_res`，60 局×2 模式在慢设备/转译层 >10s 时假 FAIL；与 CODE_STYLE §11"固定 sleep→轮询 wait_log"冲突且无总超时/退避 — `GV=""; for gn in 1 2 … 10; do … sleep 1; done` | P3 | 真问题（新；只读分析） |
| D10-02 | `jni.rs:784-786` — `OnResume_inner` 空操作，不重置 `G_AI_DUE_MS` 与 pending；设备切后台期间 due 若已过期，回前台首个 OnTimer（100ms 内）即触发 AI 应着，玩家未见到上一步落子过程 — `fn OnResume_inner(…) { with_lock(|_s,_u,_c| {}); }` | P3 | 真问题（新；只读分析） |
| D10-03 | `jni.rs:1164` — 怀疑设备侧可用 `jq.difficulty` 属性确认难度分流 — 撤回：该属性仅在难度弹窗路径写；OnCreate 直入 Game 路径（`:637-662`）不写，属性缺失 ≠ AI 未介入，更 ≠ level 值正确 | — | 撤回误报 |
| D10-04 | `rust_all.sh:358` — 真机路线 `rm -f jq_hook_*` 但不清 `jq.<name>_res` — `rm -f /data/local/tmp/jq_hook_*; am force-stop` | — | 跨域重复（ROUND_24 D10-01） |
| D10-05 | `jni.rs:380-383` — `jq.dumpseq_done` 在转储内容生成前先写 — `setprop("jq.dumpseq_done", …)` | — | 跨域重复（ROUND_24 D10-02） |
| D10-06 | `e2e_touch_check.sh:12` — `prop()` 直接 getprop 无 adb_ensure 自愈 — `prop(){ $A shell getprop "$1" …; }` | — | 跨域重复（ROUND_24 D10-03） |
| D10-07 | `e2e_touch_check.sh:32-36` — tap 98 1470 为 900×1600 特化，未先核 `wm size` — `tap 98 1470` | — | 跨域重复（ROUND_24 D10-04） |
| D10-08 | `rust_all.sh:173-176` — `wait_prop` 15×1s 固定轮询无总超时 — `while [ $n -lt 15 ]; do … sleep 1` | — | 跨域重复（ROUND_24 D10-05） |
| D10-09 | `dist/MANIFEST.md:26` — 真机 152 五判据 PASS 声明绑定 `render_size==wm size`，设备 IP 漂移后前提失效（AGENTS 已记 146→152） — `设备 10.0.182.152 全判据 PASS` | — | 跨域重复（环境史，AGENTS 已记） |
| D10-10 | `rust_all.sh:188` — 测试前 `rm -f jq_hook_*` + `setprop jq.gpu_state NONE`，仍有跨进程 `_res` 残留面 — `setprop jq.gpu_state NONE; rm -f /data/local/tmp/jq_hook_*` | — | 跨域重复（ROUND_24 D10-01 同族） |

---

## 核验结论（本轮主视角：AI 行为）

1. **`run_ai_reply(force)` 催办契约是否真生效？** —— 机制生效（催办靠 `ai_force_due()` 把共享 due 置 now，`ai_due_reached` 下一 tick 为真），**但 `force` 参数及其分支是死代码**（D1-01）：唯一调用点 `jni.rs:947` 恒传 false，注释 `:790` 描述的"force=true 跳过等待"从未执行。属契约/死参数问题，非功能失效。
2. **难度分流是否真正覆盖暗棋（发货默认）？** —— 否。翻棋候选 `ai.rs:122-133` 完全不看 level（D5-02），4 档难度在暗棋阶段同一行为；`ui.rs:40` 四档承诺与 `:104/113` 两档实现不符（D3-01）。真值锚：ROUND_21 Probe D 已实测 level1/3 均翻棋并当作"正确"，本轮从"难度可感知"视角记为设计缺口而非功能 bug。
3. **`ai_score` 评分表是否与 C 对齐？** —— 评分分档一致（录制真值 case24 `ai_score(1,7,true)=1000` 与实现同）；但 `dst>24` 守卫是 Rust 侧新增（D3-02/D7-01），`move_dist` 同分取远是 Rust 自主设计（D3-03/D7-02），两者均未在模块头标"分叉/自主设计"，忠实度声明不完整。
4. **`level=1` 是否必然和棋？** —— 在正常有空移局面下 `wf` 优先于任何吃子分（D5-03），叠加 70 步无吃子和棋，新手档无法取胜；`gametest` 固定 level=3，判据覆盖不到该档（与 ROUND_24 D5-03 的"全和棋"成因同源但主视角不同）。
5. **softlock 是否复辟？** —— 军旗可翻/困毙同口径已修（ROUND_20/21/22，D5-10 正面锚点）。**新风险点**：若 AI 无候选（脏档/异常），due 反复清零重排、pending 不兑现（D5-01），且无诊断属性 → 真机不可观测；本轮静态推演，无设备实测，按纪律不造 P0。
6. **AI FX 反馈链是否原子？** —— 否。`set_ui_fx` 的 cell/ms 分两次 Relaxed store、`ui_anim` 分两次 load（D4-01），渲染帧可拼出错误格/错误时长；AI 橙脉冲与玩家白闪共用该链。
7. **门禁是否覆盖 AI 决策退化？** —— `ai_pick_decision_check` 已挂 `rust_all.sh:125-127`（D2-10 撤回漏挂怀疑），但：脚本日志"6分支"与 7 个测试漂移（D2-01）、level1 测试注释"取最小"与实现"取最远"相反且断言不区分（D2-03）、`ai_score` 桥接 142/154 域外跳过无 fork 校验（D2-02）。三处均属判据鉴别力/文档漂移，未硬凑为功能 bug。
8. **交付物哈希是否漂移？** —— 实算 `dist/phase_rs_rust.apk` = `81808a84…`、APK 内 arm64 so = `54c55747…`，与 MANIFEST 完全一致（D6-02/03 撤回）；仅头部生成日期过期（D6-01）。
9. **去重纪律**：D1-06/07/08/10、D2-04~09、D3-05~08/10、D4-03~08、D5-06~10、D6-04~10、D7-04~10、D8-03~10、D9-04~10、D10-04~10 均为前轮已记项，按"跨域重复"归主域，不重复计真问题；D5-04/05、D7-03、D8-02、D9-03、D10-03、D2-10、D3-09、D4-09/10、D6-02/03 经逐行/实算复核后撤回，不硬标真问题。

## Top P0

**本轮无 P0**（静态审计，未连设备、未跑 cargo；无精确实测证明崩溃/数据丢失）。
若按 P2 影响面排序，修复入口为：① D1-01（删死 `force` 参数并统一注释/催办实现）② D5-01（AI 无候选时清 pending + 写诊断属性，避免不可观测 softlock）③ D3-01/D5-02（难度四档在暗棋阶段的可感知性 + 规格标注）。

候选总数=100，真问题=25/撤回=13/跨域重复=62/未开域=0。
