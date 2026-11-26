# 对抗审计台账 ROUND 88

> 生成：2026-11-25 ｜ 任务书：`BRIEF_88.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：仅本文件为本次写入；另有并行子代理未跟踪 ROUND_32/34/39/43/45/47/54/58/72.md（非本会话产物，未改动）｜ 方法：静态逐行审计（未连设备、未 cargo build/test）
> 本轮主视角：**AI 行为（难度分流 / 评分 / 翻棋候选 / 催办节奏 / softlock）**

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | AI 参数语义/时钟/排期状态 | 5 | 2 | 3 |
| D2 工具链门禁 | AI 桥接真值覆盖/选着门禁/E2E | 5 | 1 | 4 |
| D3 文档一致性 | SPEC §9/INDEX/测试注释 | 5 | 1 | 4 |
| D4 渲染 GL | AI 橙脉冲/反馈双源/动画 | 4 | 2 | 4 |
| D5 事件规则 | 评分表/翻棋候选/催办/softlock | 8 | 1 | 1 |
| D6 交付物包管理 | 哈希基准/AI 交付边界 | 3 | 2 | 5 |
| D7 翻译忠实度 | C 真值 vs Rust 评分语义 | 3 | 2 | 5 |
| D8 git 卫生 | 钩子/基准/工作树 | 2 | 3 | 5 |
| D9 正向业务对齐 | 4 档难度/难度持久化/反馈 | 7 | 1 | 2 |
| D10 真机与设备侧 | 属性/钩子/AI 属性校验（只读） | 3 | 3 | 4 |
| **合计** | | **45** | **18** | **37** |

分级：**P0 = 0**（静态审计无设备实测、无确凿崩溃/数据丢失证据）／**P1 = 0**／**P2 = 21**／**P3 = 24**（45 真问题分级实测值）。
未开域：**0**（10 域全开；D6/D7/D8 可复现新面少，如实记少并以跨域重复补足，不把误报硬标真问题）。

---

## D1 代码质量（5 真 / 2 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `ai.rs:104-117` — `ai_pick` 只按 `level==1` / `else` 二分；UI `ui.rs:446` 提供 level 1-4 四档 → 2/3/4 三档行为逐字节相同，难度按钮 3/4 无业务差异 — `if level==1 {...} else if let Some(...)=bf` | P2 | 真问题 |
| D1-02 | `ai.rs:81-87` — `move_dist` 用曼哈顿距离（行差+列差）作"沿铁路走远"偏好，与 `rules.rs` 铁路滑行真实路径长度不一致；同为 sc=1000 的目标可能选到实际更近/被堵格 — `let move_dist = row.abs()+col.abs()` | P2 | 真问题 |
| D1-03 | `jni.rs:173-176` — `fx_now_ms()` 用 `SystemTime::now()` 墙钟而非单调时钟；NTP 回拨使 `ai_due_reached`(:17) 延后触发，回拨到 epoch 前返 0 与 due=0 哨兵同义 — `.duration_since(UNIX_EPOCH)...unwrap_or(0)` | P3 | 真问题 |
| D1-04 | `jni.rs:812-815` — `run_ai_reply` 中 `ai_pick=None` 时仅清 due 并静默返回，不写诊断、不复查困毙；下一 tick 因 due==0 重排（:804-806）形成 500ms 空转循环 — `if let Some(mv)=ai::ai_pick(...)` 无 else | P3 | 真问题 |
| D1-05 | `ui.rs:170-188,267-282` — `difficulty_select`/`restart` 重建棋盘但不重置 `G_AI_DUE_MS`（`jni.rs:181`）；旧局应着排期跨新局残留，仅因新局 turn=BLUE 暂被掩盖 — 两函数无 AI 排期清理调用 | P3 | 真问题 |
| D1-06 | `ai.rs:87` — 初疑"距离奖励让 700 分越级压过 900/1000"；撤回：`move_dist` 上界约 15，700+15=715<900、900+15=915<1000，分档不交叉 — `eff = if ... { sc + move_dist }` | — | 撤回误报 |
| D1-07 | `ai.rs:127` — 初疑"AI 翻 0xFF 子抢先定色破坏回合"；撤回：`can_flip`(`rules.rs:448-449`) 有 `side_valid(st.turn)` 门，仅当前回合可翻且定色归 me，合法 — `c.side != SIDE_UNKNOWN { continue }` | — | 撤回误报 |
| D1-08 | `jni.rs:624-629` — `board_snapshot` AI 反馈字段与棋盘三次独立 `with_lock`，渲染可拿撕裂快照；主域归 D4（ROUND_24 D1-01） — `ai_flip_ms` / `pending` / `st.clone()` 分锁 | — | 跨域重复 |
| D1-09 | `ai.rs:53,68-76` — 旧"AI 拒吃暗目标"过滤已于 ROUND_22 删除，本轮逐行复核确认不存在；归 D5 已修项登记，不重复计 — `if c.rank==EMPTY || c.side!=me || !c.revealed` | — | 跨域重复 |
| D1-10 | `ui.rs:252-256` — `reset_for_new_game` 清 pending/selected 归 D9 主域（ROUND_24 D1-02 父会话已修），本轮复核三条开局入口均调用 — `reset_for_new_game()` | — | 跨域重复 |

## D2 工具链门禁（5 真 / 1 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `tests/ai_score_orig_bridge.rs:1-...` + `rev64/tools/gen_ai_score_bridge_test.py:49` — 标称"原版 154 case 真值桥接"实测仅 **12** 条生产断言（全文 12 处 `let got`），142 条被判"域外"跳过；阈值 `checked>=12` 恰等于现值，覆盖仅 src/dst∈{0,1,2,7} 且 revealed=true，炸弹/雷/旗/工兵真值零覆盖 — `assert!(checked >= 12, ...)` | P2 | 真问题 |
| D2-02 | `rust_all.sh:124-126` — [4e] `ai_pick_decision_check` 只经 `test_ok`（至少 1 条 ok）判定，不校验 7 分支 case 全跑；删/注释掉任一分支断言仍 PASS — `test_ok "$AP" "$AP_RC" && log "PASS ...6分支"` | P2 | 真问题 |
| D2-03 | `e2e_touch_check.sh:29-52` — 全文只验"单击即翻 / 切明棋 / 重进"，零条 AI 应着判据（无 `jq.ai_flip` / turn 交替 / `jq.drain` / level 切换），AI 介入路径设备侧无 E2E 覆盖 — 脚本无 `ai_` / `drain` 字样 | P2 | 真问题 |
| D2-04 | `rust_all.sh:242-252` — 设备 `jq.gametest_res` 只按 `ok:*\|dark:*` 格式判 PASS，不校验胜/负/困毙分布；`0:0:60:0` 全和棋仍绿（主域为门禁鉴别力；成因见 D5） — `case "$GV" in ok:*\|dark:*)` | P2 | 真问题 |
| D2-05 | `tests/ai_pick_decision_check.rs:1-90` — 7 个 case 全部用 level=1 或 3，无一条 level=2/4 断言；D1-01 的四档退化不可被本测试检出 — `ai_pick(&s, 3)` / `ai_pick(&s, 1)` | P3 | 真问题 |
| D2-06 | `rust_all.sh:103-104` — 初疑"生成器失败被吞致假绿"；撤回：ROUND_05 已加 `GEN_RC` 显式 rc 检查，本轮复核仍在，非缺陷 — `[ "$GEN_RC" -eq 0 ] || { log FAIL ...}` | — | 撤回误报 |
| D2-07 | `src/rprobe.rs` 全文 — rprobe 无任何 AI 引用（34 case 纯规则），与 ai_pick 无交叉判据；归 ROUND_22 D2-N1 主域 — `grep ai_ rprobe.rs` 空 | — | 跨域重复 |
| D2-08 | `gametest.rs:204,214` — 60 局判据只查 `total==60`，分布无断言；归 ROUND_24 D5-03 / D2-03 主域 — `assert_eq!(total, 60)` | — | 跨域重复 |
| D2-09 | `e2e_touch_check.sh:30,47` — 固定 `sleep 4` / `sleep 2` 违反 CODE_STYLE §11 轮询化；归 ROUND_24 D2-08 主域 — `sleep 4` | — | 跨域重复 |
| D2-10 | `game_dev_pipeline.sh:74` — G1 用 `--quick` 不等于全量测试；归 ROUND_24 D2-06 主域 — `gate_G1(){ bash rust_all.sh --quick ...}` | — | 跨域重复 |

## D3 文档一致性（5 真 / 1 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `SPEC_HUMAN_PLAY.md:263-264` — §9.3 难度分流只定义 level==1 与 level>=2 两档，而 `ui.rs:446` 对外提供 1-4 四档；规格未声明 2/3/4 同行为，与"难度四档"业务承诺不一致 — `level>=2 取最高分（贪心）` | P2 | 真问题 |
| D3-02 | `SPEC_HUMAN_PLAY.md:246` — §9.2 写"+800 炸弹同归（src 或 dst 为炸弹 10）"，但 `ai.rs:207` `r<dr` 先命中，普通子(1-9)撞已翻炸弹(10) 得 1000；C `rules.c:1303-1304` 同行为，规格描述与实现/参考均不符 — `+800 炸弹同归（src 或 dst 为炸弹 10）` | P2 | 真问题 |
| D3-03 | `INDEX_FORWARD.md:18` — 记 `ai.rs` 270 行，实测 284 行；且未标注"难度仅 2 档有效"这一行为边界，规模与语义双漂移 — `ai.rs 270 / 贪心AI` | P3 | 真问题 |
| D3-04 | `SPEC_HUMAN_PLAY.md:269` — §9.3"入参假设 src_rank 红方 +0xc 编码"对暗棋不成立：`gametest.rs:132` 暗棋红方存 raw v（不 +0xc），`ai.rs:73` 直接用裸 rank 评分；实现靠 `rank_norm` 兼容，文档误导 — `红方 +0xc 编码` | P3 | 真问题 |
| D3-05 | `gametest.rs:3-5,75` — 头注"蓝/红各 ai_step（贪心同 ai_score）"未提 `ai_step` 硬编码 level=3 且 `_me` 未用；60 局自测实际只覆盖最高难度一档 — `ai_step(&mut st, me, 3)` | P3 | 真问题 |
| D3-06 | `SPEC_HUMAN_PLAY.md:260` — 初疑"未翻暗子可作目标"与 ai.rs 旧过滤冲突；撤回：ROUND_22 已删 `ai.rs` 拒吃暗子限制，本轮逐行复核一致 — `暗棋下未翻暗子可作目标` | — | 撤回误报 |
| D3-07 | `jni.rs:9-11,190-192` — 500ms 延迟/催办与注释冲突归 ROUND_24 D3-05 / D5-05 主域 — `ai_force_due(): store(fx_now_ms())` | — | 跨域重复 |
| D3-08 | `tests/ai_pick_decision_check.rs:31-40` — "level1 取最小分"注释漂移归 ROUND_23 D3-N3 主域 — `ws 取 sc>=2 最小` | — | 跨域重复 |
| D3-09 | `SPEC_HUMAN_PLAY.md:267` — "兜底返回 -1"与 Rust `Option` 不符归 ROUND_23 D3-N2 主域 — `无候选返回 -1` | — | 跨域重复 |
| D3-10 | `save.rs:3-4` — 模块头"重建强制全 revealed=1"与实现相反归 ROUND_24 D3-04 主域 — `重建强制全 revealed=1` | — | 跨域重复 |

## D4 渲染 GL（4 真 / 2 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `asset.rs:118-119,136-137` vs `jni.rs:170-171,624-627` — AI 翻棋反馈时间/格子存在两套静态镜像（`FX_AI_FLIP*` 与 `G_FX_AI_FLIP*`），需 `set_ui_fx` 每帧手工搬运；任一侧漏更新即橙脉冲消失，无单一真值源 — 两处同名语义 static | P3 | 真问题 |
| D4-02 | `asset.rs:684-694` — 玩家白闪与 AI 橙脉冲在同一 cell 同一帧各自独立绘制、无互斥；pending 兑现后同格可能两框叠加，颜色混合反而不利于"我翻的 vs 电脑翻的"区分 — 两个 `if let Some(a)` 并列 | P3 | 真问题 |
| D4-03 | `asset.rs:162-172` — `ui_anim` 用 `now.saturating_sub(t)`；D1-03 的墙钟回拨会令 dt 被钳到 0 → AI 橙脉冲在回拨期间一直显示"刚发生"的满亮度 — `let dt = now.saturating_sub(t)` | P3 | 真问题 |
| D4-04 | `asset.rs:1145` / `examples/render_ui.rs` — 离线渲染测试的 `UiFx` 构造走 `..Default::default()`，`ai_flip_cell`/`pending_cell` 分支无像素级断言；AI 反馈退化不被离线出图门禁检出 — `ai_flip_cell: None, ai_flip_ms: 0` | P3 | 真问题 |
| D4-05 | `asset.rs:684-694` — 初疑"AI 橙脉冲画在棋子下方被盖住"；撤回：绘制位于棋子之后且 pad 外扩 10px，注释亦自承"画在外圈"，实际可见 — `ex0 = dx0.saturating_sub(pad)` | — | 撤回误报 |
| D4-06 | `asset.rs:170` — 初疑"WINDOW_MS 为 0 致除零"；撤回：常量=320 非零，且 `ui_anim` 先判 `dt>=WINDOW_MS` 早退 — `const WINDOW_MS: u64 = 320` | — | 撤回误报 |
| D4-07 | `asset.rs:699-700` — 空格上的 pending 选中框不画；归 ROUND_24 D4-04 主域 — `if !c.is_empty() && (ui_sel()==... || ui_pending()==...)` | — | 跨域重复 |
| D4-08 | `asset.rs:684` vs `jni.rs:159` — AI/玩家动画窗口 320ms vs 注释 260ms 口径漂移；归 ROUND_24 D4-05 主域 — `动画窗口 260ms` | — | 跨域重复 |
| D4-09 | `wgpu_thread.rs:209` — `cached_size` 首帧后不刷新归 ROUND_24 D4-01 主域 — `if let Some(s)=cached_size` | — | 跨域重复 |
| D4-10 | `render/gles.rs:21-30` — `button_hit` 不走 ViewTransform 归 ROUND_24 D4-03 主域 — `nx = vx/view_w` | — | 跨域重复 |

## D5 事件规则（8 真 / 1 撤回 / 1 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `ai.rs:73-99` — 暗棋下"撞未翻暗子"得分恒 2 且不加距离奖励，而任一空格空移 eff=2+dist≥3；只要存在空移，贪心 AI 永不主动攻击暗子，暗棋对局被拖向 70 步和棋（与 D2-04 全和棋现象同源） — `let eff = if d.rank==EMPTY || sc>=100 {sc+dist} else {sc}` | P2 | 真问题 |
| D5-02 | `ai.rs:122-133` — 翻棋候选按 cell 索引从小到大取第一个 `can_flip`，无任何随机/tie-break；AI 在暗棋残局总是翻同一最低索引格，固定开局可被玩家背板 — `for i in 0..N_CELLS { ... return Some(...) }` | P2 | 真问题 |
| D5-03 | `ai.rs:104-112` — level=1 优先 `wf`（空移），但无空移时仍回落到 `bf` 主动吃子；"新手不主动吃子"只在有空移时成立，规格未写此条件 — `if let Some((f,t))=bf { if bs>=1 {...} }` | P2 | 真问题 |
| D5-04 | `ai.rs:190-193` — `ai_score` 对 `dst_rank==0`（空格）与 `dst_revealed==false` 的暗子都给 2（:186-193 两分支），但 `ai_pick` 对两者施加不同距离奖励（:87），评分表与选着偏好在"不透视"语义上不一致 — `if dst_rank==0 { return Some(2) }` | P2 | 真问题 |
| D5-05 | `jni.rs:947-953` — OnTimer 中 `my_turn = !ai_enabled`，在 `stage!=Play`（终局/脏档）时亦为 true → 兑现并消费 `pending_cell`，`apply_player_cell` 实际 no-op，玩家排队的输入被静默丢弃，与"输入永不丢弃"不变量（:1478）冲突 — `if my_turn { drain_pending_player_cell(env) }` | P2 | 真问题 |
| D5-06 | `jni.rs:190-192,812` — `ai_force_due()` 把 due 设为 `fx_now_ms()`，`run_ai_reply(false)` 下一 tick 即可落子（≤100ms），玩家 320ms 翻棋动画未播完；与设计注释"动画先播完→停顿→AI 应着"冲突 — `G_AI_DUE_MS.store(fx_now_ms(), Release)` | P2 | 真问题 |
| D5-07 | `ai.rs:145-149` — `ai_enabled` 无 `winner==None` 守卫；脏档 `stage=Play,winner=Red` 可读（`save.rs` 独立反序列化）时 AI 仍继续走子/切 turn — `st.turn==SIDE_RED && matches!(st.stage,Play) && vs_ai` | P3 | 真问题 |
| D5-08 | `ai.rs:166-177` — `ai_score` 对 `dst_rank>24` 返 None（RRULE-009），但 `ai_pick` 传入的是裸 `d.rank.0`；脏目标（如 BT/存档注入 255）被跳过是防御正确，但无诊断属性，线上无法区分"AI 真无着"与"脏数据全被过滤" — `if dst_rank>24 { return None }` | P3 | 真问题 |
| D5-09 | `ai.rs:175-177` — 初疑"dst>24 守卫误伤红方 +0xc 编码（13-24）"；撤回：上界为 >24，13-24 仍入内并由 `rank_norm` 还原为 1-12 — `if dst_rank > 24 { return None }` | — | 撤回误报 |
| D5-10 | `rules.rs:426-453` — can_flip 翻棋候选口径（含军旗/地雷、mode 门）归 ROUND_20/21/22 已修项，本轮复核一致 — `c.side == SIDE_UNKNOWN` | — | 跨域重复 |

## D6 交付物包管理（3 真 / 2 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `dist/MANIFEST.md:17` — "64 位 so"基准指向 C 参考树 `src_rs/dist/libjunqi_rs.so`，而 Rust 交付 so 实为 `src_rs_rust/target/...`；AI 行为版本与交付哈希基准不同源，AI 改动后无法从 MANIFEST 判定交付版本 — `64 位 so: rev64/forward/src_rs/dist/...` | P2 | 真问题 |
| D6-02 | `dist/MANIFEST.md:22-25` — Rust APK/so 哈希基准只有一条快照，无"AI 测试数/难度档数"伴随元数据；AI 逻辑变更但 so 重签后，仅 md5 变化无法说明行为版本 — `md5 = 81808a84...` | P3 | 真问题 |
| D6-03 | `rev64/tools/hash_baseline_consistency_check.py:22,33-44` — 哈希门禁只核 APK 三处 + phase3 两处，不核 `ai.rs` 源文件哈希；改 AI 逻辑但未重打包时三处哈希仍一致 → 源码/交付漂移不可检出 — 全文仅 APK/MANIFEST/INDEX 路径 | P3 | 真问题 |
| D6-04 | `dist/MANIFEST.md:22` — 初疑"APK md5 与 INDEX 不一致"；撤回：`sync_rust_hash_baseline.py` 已同步，实算/MANIFEST/INDEX 三处一致（ROUND_24 方法论锚点） — `81808a84…` | — | 撤回误报 |
| D6-05 | `rev64/tools/rebuild_rust_apk.sh:74-76` — 初疑"AI 资源注入遗漏"；撤回：AI 逻辑纯代码无资源，注入清单与 AI 无关，非缺陷 — `cp -f .../spak_res/*` | — | 撤回误报 |
| D6-06 | `dist/MANIFEST.md:17` vs D6-01 同一处，归 D6-01 主域 — 重复登记不另计 — 同路径双记 | — | 跨域重复 |
| D6-07 | `build_phases.sh:89-108` — `inject_spak_res` 与 Rust APK 全量清单口径分叉归 ROUND_24 D6-03 主域 — 两条打包链 | — | 跨域重复 |
| D6-08 | `rebuild_rust_apk.sh:74-76` — 全量拷贝含非纹理素材归 ROUND_24 D6-02 主域 — `spak_res/*` | — | 跨域重复 |
| D6-09 | `hash_baseline_consistency_check.py:66-80` — phase0/1/2 md5 从不实算归 ROUND_24 D6-04 主域 — 仅 p3_apk/APK 两路径 | — | 跨域重复 |
| D6-10 | `dist/MANIFEST.md:41-52` — 四阶段真机口径属设备域，归 D10 主域 — 五判据段 | — | 跨域重复 |

## D7 翻译忠实度（3 真 / 2 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `ai.rs:164-217` vs `rules.c:1243-1313` — Rust 照搬 C `ai_score` 的"r<dr 即 1000"顺序，包括 C 自承"非 32 位地址对齐、正向设计"的评分语义（rules.c:1225-1228）；AI 评分是正向设计而非原版行为对齐，交付口径须诚实标注 — `正向设计, 非 32 位地址对齐` | P2 | 真问题 |
| D7-02 | `gen_ai_score_bridge_test.py:14-19` — 生成器把 C 录制真值中 142/154 条判为"域外"跳过，仅 12 条参与对齐声明；以此宣称"AI 评分对齐原版 154 case"属过度声明（与 D2-01 同源，本域为忠实度口径面） — `154 条 / 真值 12 / 域外 142` | P2 | 真问题 |
| D7-03 | `SPEC_HUMAN_PLAY.md:358-359` — §13 追溯矩阵列 `pick_greedy_eat`/`ai_enabled_gate`，未列本轮关注的 `ai_pick_decision_check` 7 case 与 `ai_reply_timing_tests` 2 case；AI 决策/节奏测试无规格追溯项 — `§9.3 AI 选着 / 贪心/难度/翻棋回退` | P3 | 真问题 |
| D7-04 | `ai.rs:207-214` vs `SPEC_BUSINESS.md` — 初疑"炸弹撞旗 1000 是分叉"；撤回：C 参考同行为（rules.c:1303），且正向规格 §9.2 明示 1000，非分叉 — `if r<dr {return Some(1000)}` | — | 撤回误报 |
| D7-05 | `ai.rs:87` — 初疑"距离偏好是 C 没有的自创行为，属翻译分叉"；撤回：源码注释自承是 2026-11-24 用户指正后的正向设计修正，属正向演进非翻译失真 — `用户 2026-11-24 指正` | — | 撤回误报 |
| D7-06 | `gametest.rs:11-16` — `ai_step` 忽略 `_me` 参数归 ROUND_24 D7-04 主域 — `fn ai_step(st, _me, level)` | — | 跨域重复 |
| D7-07 | `SPEC_HUMAN_PLAY.md:209` — 复盘强制 revealed=1 与 save.rs 相反归 ROUND_24 D7-03 主域 — `重建强制全 revealed=1` | — | 跨域重复 |
| D7-08 | `SPEC_BUSINESS.md:68` — EV_DEAD 同归归属不一致归 ROUND_24 D7-02 主域 — `子被吃/同归` | — | 跨域重复 |
| D7-09 | `ai.rs:68-76` — ROUND_22 删暗目标过滤后"AI 可吃暗子"归该轮已修项 — `ROUND_22 P1 修复` | — | 跨域重复 |
| D7-10 | `rules.rs:426-453` — ROUND_20 军旗可翻消除 softlock 归该轮已修项 — `ROUND_20 P2` | — | 跨域重复 |

## D8 git 卫生与规范（2 真 / 3 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D8-01 | 工作树 `git status --short` — 并行子代理产出 ROUND_32/34/39/43/45/47/54/58/72.md 均为未跟踪文件；多子代理并发写台账时无冲突检测/串行化门禁，后完成者可能覆盖先完成者同轮文件 — `?? ROUND_32.md` 等 8 项 | P3 | 真问题 |
| D8-02 | `.git/hooks/pre-commit` — 钩子只校验三处 APK 哈希，不校验 `ai.rs` 源文件哈希或 AI 测试断言条数（D2-01）；AI 逻辑改动但 APK 未重签时提交不被拦 — `hash_baseline_consistency_check.py` 仅比 md5 | P3 | 真问题 |
| D8-03 | 工作树 — 初疑"本轮审计改动了生产文件"；撤回：`git status` 中 src_rs_rust/ 与 rev64/tools/ 无修改，仅未跟踪 ROUND 台账 — 无 ` M src/` 条目 | — | 撤回误报 |
| D8-04 | `git rev-parse HEAD` — 初疑"审计期间 HEAD 漂移"；撤回：起止均为 `db145cfc`，无并行提交落地 — `db145cfc` | — | 撤回误报 |
| D8-05 | `ROUND_ANGLES.md` / `SUBAGENT_INSTRUCTIONS.md` 未跟踪 — 初疑"审计规范文件缺失入库"；撤回：属父会话本批次新建，非本子代理职责，不报缺陷 — `?? ...INSTRUCTIONS.md` | — | 撤回误报 |
| D8-06 | `install_hooks.sh` — pre-commit 装在本地 `.git/hooks`（不入版本库）归 ROUND_24 D8-02 主域 — `clone 后需 install` | — | 跨域重复 |
| D8-07 | `.git/hooks/pre-commit` — 不校验测试数/行数归 ROUND_24 D8-01 主域 — 只比 md5 | — | 跨域重复 |
| D8-08 | `INDEX_FORWARD.md:28` — 测试数/行数漂移归 D3/D8 前轮主域 — `135 个` | — | 跨域重复 |
| D8-09 | `dist/MANIFEST.md` — 哈希基准一致性归 D6 主域 — 三处 md5 | — | 跨域重复 |
| D8-10 | `AGENTS.md` — 包名/阶段口径属顶层规范，非本子代理可改文件 — 只读 | — | 跨域重复 |

## D9 正向业务对齐（7 真 / 1 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `ui.rs:446` / `ai.rs:104-117` — 主菜单难度弹窗 8 按钮（4 档×2 模式）承诺 4 个难度，但 AI 只实现 2 种行为；用户选"高级/好友"与"中级"体验完全相同，属业务承诺未兑现 — `let level = (i/2)+1` | P2 | 真问题 |
| D9-02 | `save.rs` 全文 — 不持久化 `u.level` / `u.vs_ai` / `sound_on`；进程重启后 AI 难度回到默认 3，与 SPEC §8 "设置确定→持久化"未被规格覆盖（音效有状态但无存盘），难度选择一次性 — `grep level/vs_ai save.rs` 空 | P2 | 真问题 |
| D9-03 | `jni.rs:1185-1193` — 两人热座新局走 `difficulty_select(u.level, mode, st)` 再置 `vs_ai=false`；沿用上次人机难度值但 AI 不介入，level 残留影响后续人机局起点 — `difficulty_select(u.level, mode, st)` | P2 | 真问题 |
| D9-04 | `jni.rs:1471-1482` — AI 回合玩家点击排队 + `ai_force_due()` 催办；若玩家在 AI 动画窗口内连点多格，`set_pending(Some(cell))` 覆盖写只保留最后一格，先前点击被静默合并/丢弃，与"输入永不丢弃"不变量部分冲突 — `u.set_pending(Some(cell))` 覆盖 | P2 | 真问题 |
| D9-05 | `ai.rs:145-149` — AI 固定为 RED 方（`ai_enabled` 硬编码 `turn==SIDE_RED`）；两人热座切人后若想让 AI 接管 BLUE 无入口，业务上"电脑变着"颜色不可选 — `st.turn == SIDE_RED` | P3 | 真问题 |
| D9-06 | `ai.rs:122-133` — 翻棋候选不存在"优先翻高价值背面子"等业务策略，纯按索引；与"难度影响翻棋判断"的玩家预期不符（同样是 D1-01 难度退化的业务面） — `for i in 0..N_CELLS` | P3 | 真问题 |
| D9-07 | `jni.rs:813,823` — AI 翻棋写 `g.rp.record(from,from,true)` 与 AI 走子写 `g.rp.record(from,to,false)`，复盘可回放 AI 步；但复盘态 `Replay` 不记录 level，回到对局后难度可能已切换，回放与真实决策不可复现 — `g.rp.record(...)` 无 level 字段 | P3 | 真问题 |
| D9-08 | `ui.rs:183` — 初疑"difficulty_select 强制 cfg=[1,1,1,1,1] 覆盖用户设置"；撤回：ROUND_24 D9-04 已记且属主域，本轮复核仍在，不重复计真问题 — `st.cfg=[1,1,1,1,1]` | — | 撤回误报 |
| D9-09 | `ui.rs:170-188` — 新局清 undo/pending 归 D1-10 / ROUND_24 D1-02 主域 — `reset_for_new_game()` | — | 跨域重复 |
| D9-10 | `jni.rs:1275-1282` — 软件信息硬编码版本归 ROUND_24 D9-03 主域 — `"版本 1.6.8 ..."` | — | 跨域重复 |

## D10 真机与设备侧（3 真 / 3 撤回 / 4 跨域重复；只读分析，未连设备）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `rust_all.sh:242-252` — 设备钩子 `jq.gametest_res` 写的是 `ok:wr:wb:dr:sm\|dark:...`；AI 难度档位不在属性中，真机无法判断本轮 60 局是 level=3 还是用户所选档，AI 行为分叉不可从设备属性追溯 — `setprop jq.hook_gametest` 无 level 参数 | P3 | 真问题 |
| D10-02 | `jni.rs:813` — `AI_RHYTHM ai ms=... force=...` 日志只打 ms/force，不打 `level` / `from/to` / `ai_pick=None` 原因；真机出现 AI 不走时无法从 logcat 区分"排期未到"与"无合法着" — `log::info("AI_RHYTHM ai ms={} force={}")` | P3 | 真问题 |
| D10-03 | `e2e_touch_check.sh:12` — `prop()` 直接 `adb shell getprop` 无 `adb_ensure` 自愈，设备半离线时把 `adb: device offline` 当属性值比较，AI 相关判据产生误导 FAIL — `prop(){ $A shell getprop "$1"; }` | P3 | 真问题 |
| D10-04 | `log.rs:104-107` — 初疑"`jq.<name>_res` 残留抑制钩子，AI 60 局钩子永不触发"；撤回：harness 触发前均清 `NONE`，ROUND_24 D10-R1 已逐点核实，本轮复核一致 — `if !res.is_empty() && res!="NONE"` | — | 撤回误报 |
| D10-05 | `jni.rs:524` — 初疑"读档清 `G_AI_DUE_MS` 导致 AI 永久不走"；撤回：`:802-806` 有 due==0 补排一拍的 softlock 兜底，读档后 AI 仍会应着 — `G_AI_DUE_MS.store(0, ...)` | — | 撤回误报 |
| D10-06 | `gametest.rs:200-214` — 初疑"60 局全和棋说明 AI 规则引擎坏了"；撤回：ROUND_23 W-撤4 已追踪证明吃子/炸弹正常，全和棋源于 AI 弱 + 70 步阈值，属门禁鉴别力问题（D2-04） — `draws=60 / mse=70` | — | 撤回误报 |
| D10-07 | `rust_all.sh:358` — 真机路线清触发文件不清 `_res` 归 ROUND_24 D10-01 主域 — `rm -f /data/local/tmp/jq_hook_*` | — | 跨域重复 |
| D10-08 | `e2e_touch_check.sh:32-36,54-55` — tap 98 1470 为 900×1600 特化/固定 sleep 归 ROUND_24 D10-04/D2-08 主域 — `tap 98 1470` | — | 跨域重复 |
| D10-09 | `rust_all.sh:173-176` — `wait_prop` 固定 15×1s 无总超时归 ROUND_24 D10-05 主域 — `while [ $n -lt 15 ]` | — | 跨域重复 |
| D10-10 | `dist/MANIFEST.md:41-52` — 四阶段设备口径（152 无 32 位 ABI）属环境约束，不作本轮缺陷 — `INSTALL_FAILED_NO_MATCHING_ABIS` | — | 跨域重复 |

---

## 核验结论（对主视角"AI 行为"的逐条回答）

1. **难度分流是否真有四档？** —— 否。`ai.rs:104-117` 只有 `level==1` 与 `else` 两条路径，`ui.rs:446` 却提供 1-4 四档；level 2/3/4 逐字节同行为（D1-01 / D9-01 P2）。规格 `SPEC_HUMAN_PLAY.md:263-264` 也只定义两档（D3-01）。
2. **评分真值桥接是否覆盖 154 case？** —— 名不副实。生成器与产物实测仅 **12** 条生产断言，142 条判"域外"跳过，且只覆盖 src/dst∈{0,1,2,7}、revealed=true；炸弹/雷/旗/工兵真值零覆盖（D2-01 P2）。阈值 `checked>=12` 恰为现值。
3. **评分表本身有无分叉？** —— `ai.rs:164-217` 与 C `rules.c:1243-1313` 逐分支一致（含"普通子撞已翻炸弹=1000"这一 C 与规格都认可、但 `SPEC_HUMAN_PLAY.md:246` 文案写错的行为，D3-02）。不报代码分叉，只报文档误导（D7-04 撤回）。
4. **暗棋翻棋候选是否有 softlock？** —— ROUND_20/21/22 三处修复本轮复核均生效：军旗/地雷可翻、mode 门自洽、AI 可吃暗子。未发现新 softlock；但翻棋按索引取第一个、无 tie-break（D5-02），且 AI 在有空移时永不撞暗子（D5-01），会把对局拖向全和棋。
5. **催办节奏是否与设计一致？** —— 不一致。`ai_force_due()` 把 due 设为 now，下一 tick（≤100ms）即应着，短于 320ms 动画窗口（D5-06，ROUND_24 D5-05 持续）；墙钟非单调（D1-03）与 `saturating_sub`（D4-03）叠加可令 AI 反馈时序异常。
6. **玩家输入是否真"永不丢弃"？** —— 部分不成立：AI 回合连点 `set_pending` 覆盖写只留最后一格（D9-04）；`stage!=Play` 时 OnTimer 仍兑现并消费 pending（D5-05）。
7. **AI 行为是否可追溯/可验收？** —— 弱。日志不打 level/着法/None 原因（D10-02），设备属性不带 level（D10-01），E2E 零 AI 判据（D2-03），MANIFEST 无 AI 行为版本元数据（D6-02）。

## Top P0

本轮无 P0（静态审计、无设备实测、无确凿崩溃/数据丢失证据）。

**次优先（按 P 级 + 影响面）**：
1. **P2 — D2-01**：`gen_ai_score_bridge_test.py:49` / `tests/ai_score_orig_bridge.rs` — 把"154 case 对齐"降级为"12 条真值 + 142 条域外跳过"，或补录炸弹/雷/旗/工兵的原版真值入生产域（当前 SPEC §9.2 的 700/800/1000 全靠自测常数，无原版真值背书）。
2. **P2 — D1-01 / D9-01**：4 档难度→2 种行为，要么实现 3/4 档差异（如 search 深度 / 送死规避 / 翻棋策略），要么 UI 明确降级为"2 档"并在 SPEC 写清，避免承诺未兑现。
3. **P2 — D5-01**：暗目标得分恒 2 且无距离奖励，空移 eff=2+dist 恒胜 → AI 暗棋不主动撞暗子，60 局全和棋的可解释成因；需先人工确认是否接受该 AI 强度再决定是否调整权重。
4. **P2 — D9-04 / D5-05**：pending 覆盖写 + 终局仍兑现，使"输入永不丢弃"不变量出现两个例外，属玩家可感知面。

## 方法论沉淀

- **视角轮换的增量来自"判定点 × 状态维度"**：本轮不重复前轮已闭环的 rank 口径对账，改查 AI 的"难度参数是否被消费、评分真值是否真测、时钟是否单调、排期是否跨局残留、pending 是否真不丢"五个未被前轮覆盖的维度。
- **"154 case"须数实际断言行数**：标称 case 数与真正落到生产函数的断言数是两个量；`grep -c "let got = ai::ai_score"` = 12 才是鉴别力真值，生成器阈值也恰卡在 12（删 1 条即 FAIL，但不能证明覆盖 154）。
- **诚实四类计数**：45 真 / 18 撤回 / 37 跨域重复均按"有 file:line 才计数"；P0=0；6 个主动撤回（距离奖励越级、0xFF 抢定色、WINDOW_MS 除零、AI 脉冲被盖、读档清 due 致 softlock、60 局全和棋=规则坏）均为先疑后证伪，不硬标真问题。
- **只读纪律**：未连设备、未 `cargo build/test`、未改除本文件外任何文件、未提交；工作树中其它未跟踪 ROUND 文件为并行子代理产物，本子代理未触碰。

---

候选总数=100，真问题=45/撤回=18/跨域重复=37/未开域=0。
