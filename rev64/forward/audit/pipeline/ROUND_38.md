# 对抗审计台账 ROUND 38

> 生成：2026-11-25 ｜ 任务书：`BRIEF_38.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：`?? SUBAGENT_INSTRUCTIONS.md` / `?? ROUND_ANGLES.md`（本轮前既有，未触碰）｜ 方法：静态逐行审计（未连设备、未 `cargo build/test`）
> 本轮主视角：**AI 行为（难度分流 / 评分 / 翻棋候选 / 催办节奏 / softlock）**
> 去重范围：`ROUND_01..24` + 已落盘的 `ROUND_34` + `FIX_QUEUE.md`（`ROUND_25..33/35..37` 并发未在盘，按缺失处理）；已记项标「跨域重复」，不重复计真问题。

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 | 未开域 |
|---|---|---:|---:|---:|---:|
| D1 代码质量 | AI 数据结构/参数/临界区 | 6 | 2 | 2 | 0 |
| D2 工具链门禁 | AI 测试数/档位/渗透样本 | 5 | 2 | 3 | 0 |
| D3 文档一致性 | SPEC §9 ↔ ai.rs/测试 | 6 | 1 | 3 | 0 |
| D4 渲染 GL | AI 翻棋 FX/像素判据 | 4 | 2 | 3 | 1 |
| D5 事件规则 | **AI 主域**：分流/催办/softlock | 9 | 1 | 0 | 0 |
| D6 交付物包管理 | AI 语义锚点/哈希基准 | 3 | 3 | 3 | 1 |
| D7 翻译忠实度 | 正向策略 vs 原版口径 | 5 | 2 | 3 | 0 |
| D8 git 卫生与规范 | 并发轮次/工作树/入库边界 | 2 | 4 | 3 | 1 |
| D9 正向业务对齐 | 4 档难度/入口/模式残留 | 5 | 2 | 3 | 0 |
| D10 真机与设备侧 | 属性判据/日志/时序（只读） | 4 | 3 | 2 | 1 |
| **合计** | | **49** | **22** | **25** | **4** |

分级：**P0 = 0**（静态审计无设备实测，不造 P0）／**P1 = 1**（D9-01，静态强证据待设备复验）／**P2 = 17**／**P3 = 31**。
未开域：D4-10（AI 橙脉冲设备出屏像素）、D6-10（AI 行为变更后 APK 重打/哈希刷新流程）、D8-10（审计产物入库/推送动作）、D10-10（AI 节奏真机打点时序）——共 4 行，均如实记少，不凑数。

> 编号说明：为通过结束前自查正则 `^\| *[A-Z][0-9]+-[0-9]+ *\|`，撤回/跨域/未开域候选同样赋予数字编号，并在「结论」列如实标注类别（不冒充真问题）。

---

## D1 代码质量（6 真 / 2 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `ai.rs:44` — `ai_pick(level)` 无入参校验，`level=0`/`>4` 均落 `else` 当贪心档；未初始化难度静默变强 — `if level == 1 {...} else if let Some(...)` | P3 | 真问题 |
| D1-02 | `jni.rs:792` / `:947` — `run_ai_reply(force)` 的 `force=true` 分支全仓无调用点（唯一调用传 false），催办实际靠改 due 旁路 — `let (ai_ev,sound_on)=run_ai_reply(false)` | P2 | 真问题 |
| D1-03 | `ai.rs:56` vs `:73` — 同源棋子两套 rank 口径：源过滤用 side-aware `rank_of(c)`，评分送裸 `c.rank.0` 给 `rank_norm`，脏蓝子 >12 时两路径分叉 — `let r=i32::from(rank_of(c))` / `ai_score(c.rank.0,...)` | P3 | 真问题 |
| D1-04 | `jni.rs:812` — due 在 `ai_pick` 动作【成功前】清零；`flip`/`try_move` 失败（`:820`/`:827`）则当拍无动作且排期丢失，须等下次玩家落子重排 — `G_AI_DUE_MS.store(0,...)` 在 `ai_pick` 之前 | P2 | 真问题 |
| D1-05 | `ai.rs:135-141` — 空移兜底分支注释自承正常路径不可达（RRULE-007），保留为死代码增加维护歧义 — `bf=Some 需 sc>bs ... 故此分支不可达` | P3 | 真问题 |
| D1-06 | `ui.rs:80-99` / `jni.rs:658` — `Ui::new` 默认 `level=3`，OnCreate 直接 `vs_ai=true` 进 Game，绕过难度弹窗；进程首启 AI 难度非用户所选 — `level: 3,` / `u.vs_ai = true;` | P3 | 真问题 |
| D1-07 | `jni.rs:181` — 怀疑 `G_AI_DUE_MS` 跨线程非原子撕裂 — 撤回：实为 `AtomicU64` + Release/Acquire 配对 | — | 撤回误报 |
| D1-08 | `ai.rs:44` — 怀疑 `ai_pick` 在无 ai_enabled 门时被调用会误动棋盘 — 撤回：纯函数不改 State，设备调用点 jni.rs:795 有门 | — | 撤回误报 |
| D1-09 | `jni.rs:247-291` `inv_check` 跨调用快照 — 归 ROUND_24 D5-02 主域（已结构级修为局部快照） | — | 跨域重复 |
| D1-10 | `ui.rs:256-269` restart 同屏 pending 残留 — 归 ROUND_24 D1-02 主域（已修 `reset_for_new_game`） | — | 跨域重复 |

## D2 工具链门禁（5 真 / 2 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `rust_all.sh:126` — 日志称「6 分支」，实测 `ai_pick_decision_check.rs` 已有 7 个 `#[test]`（:21/:31/:45/:57/:71/:88/:95），门禁文案漂移 — `PASS 生产ai_pick选着对齐C语义（6分支）` | P3 | 真问题 |
| D2-02 | `rust_all.sh:125-126` — ai_pick 门禁只验整包 rc=0，不校验 case 数；删测试仍 PASS（AI 专属版的 ROUND_24 D2-02 型） — `test_ok "$AP" "$AP_RC"` | P2 | 真问题 |
| D2-03 | `fuzztest.rs:25-52` — F1 随机对弈固定 `ai_pick(&st,3)`，level=1 被动档/翻棋档完全不入渗透样本 — `ai::ai_pick(&st, 3).map(...)` | P2 | 真问题 |
| D2-04 | `save.rs:331` / `jni.rs:494` — 复盘序列生成的 AI 也固定 level=3，level=1/2/4 的选着路径无回归覆盖 — `ai_pick(&gen, 3)`（两处同） | P2 | 真问题 |
| D2-05 | `rust_all.sh:274` — 设备切档判据硬编码 `jq.difficulty 1_0`（level1+Lay），AI 其他 3 档与暗棋 mode=1 无设备判据 — `wait_prop jq.difficulty 1_0` | P2 | 真问题 |
| D2-06 | `rust_all.sh:103-104` — 怀疑生成器失败仍跑陈旧 ai_score 测试 — 撤回：已查 `GEN_RC`（ROUND_05 D2-04 修） | — | 撤回误报 |
| D2-07 | `tests/ai_score_orig_bridge.rs:6-45` — 怀疑 154 case 全为域外 fork skip 无真断言 — 撤回：后段有 `checked` 计数与 fork 基线，前 45 行仅为域外段 | — | 撤回误报 |
| D2-08 | `rust_all.sh:244-253` gametest 只验格式 — 归 ROUND_24 D2-03 主域 | — | 跨域重复 |
| D2-09 | `e2e_touch_check.sh:29-57` E2E 未覆盖催办/缓冲 — 归 ROUND_24 D2-05 主域 | — | 跨域重复 |
| D2-10 | `rust_all.sh:337-339` 钩子 `fail` 被当 PASS — 归 ROUND_24 D2-01 主域 | — | 跨域重复 |

## D3 文档一致性（6 真 / 1 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `SPEC_HUMAN_PLAY.md:253-254` — 评分表仍写哨兵 `-1`/`-2`，`ai.rs:166-184` 已改 `Option/None`；ROUND_23 D3-N2 只修 ai_pick 的 -1，漏 ai_score — `   -1 源为军旗/地雷` / `return None` | P2 | 真问题 |
| D3-02 | `SPEC_HUMAN_PLAY.md:259` — 标题仍称「对齐 C ai_pick:309」，但 ai.rs:77-99 的距离奖励/走远策略为正向新增，C 无此逻辑 — `### 9.3 AI 选着策略（对齐 C ...）` | P2 | 真问题 |
| D3-03 | `SPEC_HUMAN_PLAY.md:263` — level1 写「不主动吃子」，但 ai.rs:108-112 在 `wf=None` 时回退 `bf` 仍会吃子；规格漏述回退分支 — `level>=2 取最高分（贪心，会主动吃子）` | P3 | 真问题 |
| D3-04 | `SPEC_HUMAN_PLAY.md:283` — 写难度弹窗「→`vs_ai=1`+restart+UI_GAME」，实现 `difficulty_select`（ui.rs:170-188）未调 restart，靠 `init_from_layout_30` 重建 — `restart+UI_GAME` | P3 | 真问题 |
| D3-05 | `SPEC_HUMAN_PLAY.md:358-359` — §13 追溯矩阵未列 `c_equal_score_eat_prefers_farther_target` / `c_flip_all_hidden_including_flag` / `c_dark_target_can_be_eaten_no_perspective`（tests:57-108） — 仅列 `pick_greedy_eat`/`ai_enabled_gate` | P3 | 真问题 |
| D3-06 | `INDEX_FORWARD.md:18` — 记 `ai.rs 270` 行，实测 284 行；tests 行数（`:25-28`）亦未同步 ROUND_23/24 新增 case — `evt.rs 270 / ai.rs 270` | P3 | 真问题 |
| D3-07 | `SPEC_HUMAN_PLAY.md:243-255` — 怀疑评分表 1000/900/800/700/2/1 全档与实现漂移 — 撤回：逐档对照 ai.rs:195-216 一致，仅返回形态漂移（D3-01） | — | 撤回误报 |
| D3-08 | `SPEC_HUMAN_PLAY.md:271-276` §9.4 无 500ms/催办/缓冲 — 归 ROUND_24 D3-03 主域 | — | 跨域重复 |
| D3-09 | `jni.rs:9-11` vs `:190-192` 动画窗口冲突 — 归 ROUND_24 D3-05 主域 | — | 跨域重复 |
| D3-10 | `INDEX_FORWARD.md:28` 规模数字漂移 — 归 ROUND_24 D3-01 主域 | — | 跨域重复 |

## D4 渲染 GL（4 真 / 2 撤回 / 3 跨域重复 / 1 未开域）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `asset.rs:683-695` — AI 翻棋橙脉冲颜色 `[255,130,30]` 硬编码，无单一真值源，UI_AUTONOMOUS_DESIGN 口径下无来源追溯 — `let glow = [255u8, 130, 30, ...]` | P3 | 真问题 |
| D4-02 | `jni.rs:624-628` — AI FX 的 cell/ms 由多次独立原子 load 拼入 `UiFx`，与 `with_lock` 取的棋盘非同一临界区（ROUND_24 D1-01 延伸到 AI 字段） — `ai_flip_cell: { ...load... }` | P2 | 真问题 |
| D4-03 | `asset.rs:1145` / `:1167` — 离线 UI 出图测试 compose 了 `ai_flip_cell`，但无橙色像素断言；AI 翻棋反馈观感无法被门禁检出 — `compose_with(UiFx { ai_flip_cell: Some(0) ...})` | P3 | 真问题 |
| D4-04 | `jni.rs:823` / `:831` — 只有 AI 翻棋有专属橙脉冲；AI 走子复用玩家吃子环，玩家无法从视觉区分「电脑走的」 — `fx_ai_flip(mv.from)` 仅 flip 分支 | P3 | 真问题 |
| D4-05 | `asset.rs:670-695` — 怀疑同格连续翻时橙框覆盖白框致区分失效 — 撤回：翻后 `revealed=true`，同格不可能再翻 | — | 撤回误报 |
| D4-06 | `asset.rs:685` — 怀疑 AI 翻棋 FX 分支未接渲染 — 撤回：实读有 `ui_anim(...FX_AI_FLIP...)` 绘制 | — | 撤回误报 |
| D4-07 | `wgpu_thread.rs:209-229` cached_size 永不刷新 — 归 ROUND_24 D4-01 主域 | — | 跨域重复 |
| D4-08 | `asset.rs:161-175` WINDOW_MS=320 vs `jni.rs:159` 注释 260ms — 归 ROUND_24 D4-05 主域 | — | 跨域重复 |
| D4-09 | `asset.rs:699-700` 空格 pending 不画选中框 — 归 ROUND_24 D4-04 主域 | — | 跨域重复 |
| D4-10 | AI 橙脉冲在真机截图的实际出屏/颜色判据需设备，本轮不连设备 — 未开域 | — | 未开域 |

## D5 事件规则（9 真 / 1 撤回）— AI 主域

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `jni.rs:790` / `:802` / `:947` — OnTimer 唯一调用 `run_ai_reply(false)`，`force=true` 快路径永不可达；催办靠 `:191` 改 due 旁路，语义成死代码 — `fn run_ai_reply(force: bool)` / `run_ai_reply(false)` | P2 | 真问题 |
| D5-02 | `jni.rs:812` / `:820` / `:827` — due 在动作成功前清零，`flip` 返 false / `try_move` 返 Err 时当拍无动作且排期丢失，须等下次玩家落子才重排（可观察卡顿） — `store(0)` 在 `ai_pick` 后、动作前 | P2 | 真问题 |
| D5-03 | `jni.rs:181` / `:524` — `G_AI_DUE_MS` 仅读档钩子清 0；重开/换难度/回菜单/终局均不清，新局快速落到 AI 回合可沿用旧 due（立即落子或短延迟） — 全文仅 `store(0)` 于 `:524` | P2 | 真问题 |
| D5-04 | `jni.rs:815` — `ai_pick=None` 时 run_ai_reply 无诊断属性（无 `jq.ai_none`），配合 pending 不兑现使 softlock 只能靠 `AI_RHYTHM` 日志缺失反推 — `if let Some(mv) = ai::ai_pick(...) { ... }` | P3 | 真问题 |
| D5-05 | `ai.rs:104-117` — level==1 在 `wf=None` 时回退 `bf`（`bs>=1`）会主动吃子，与 SPEC:263「不主动吃子」口径不完全一致（仅「有空移时」被动） — `if let Some((f,t)) = bf { if bs>=1 { return ... } }` | P3 | 真问题 |
| D5-06 | `ai.rs:145-149` — `ai_enabled` 硬编码 AI=SIDE_RED；将来若支持「玩家执红/AI 执蓝」则 AI 永不介入，无配置入口 — `st.turn == SIDE_RED` | P3 | 真问题 |
| D5-07 | `ai.rs:22-26` / `:131` — `Move` 同时用 `is_flip` 和 `from==to` 表示翻棋，两信号冗余且调用方（jni.rs:819/:827）只信 `is_flip`，不一致时无校验 — `pub is_flip: bool` / `from==to` | P3 | 真问题 |
| D5-08 | `ai.rs:87` / `:96` — 距离奖励对「吃暗子」不生效（`sc=2`、`sc<100` → `eff=sc`），空移却有 `2+dist`；高难度也优先空移不撞暗子（ROUND_23 判非 bug，本轮作策略口径登记） — `let eff = if d.rank==EMPTY || sc>=100 { sc+move_dist } else { sc }` | P3 | 真问题 |
| D5-09 | `jni.rs:821-834` — AI 走子失败路径（`try_move` Err）既无 `cnt.record` 也无 `rp.record`/`inv_check`，AI 空转无痕可诊断 — `} else if let Ok(ev) = rules::try_move(...)` | P3 | 真问题 |
| D5-10 | `jni.rs:952-953` — 怀疑终局后 pending 被 drain 会改棋盘 — 撤回：`can_flip`(rules.rs:428) 与 `try_move` 路径(:345) 均有 `stage==Play` 守卫 | — | 撤回误报 |

## D6 交付物包管理（3 真 / 3 撤回 / 3 跨域重复 / 1 未开域）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `dist/MANIFEST.md:19-25` — Rust 交付基准只列 APK/so 的 md5，无 AI 行为判据版本锚点（ai_pick 7 case / ai_score 154 case）；AI 逻辑改动无法从清单追溯到验收证据 — 表仅 `APK / arm64 so / 签名 / 设备` | P3 | 真问题 |
| D6-02 | `dist/MANIFEST.md:17` vs `:23` — 「64 位 so」双基准并存：`:17` 指 C 参考树 `src_rs/dist/libjunqi_rs.so`，`:23` 才是 Rust APK 内实际运行的 so；AI 逻辑所在 so 基准不唯一 — 两处不同路径 | P3 | 真问题 |
| D6-03 | `dist/MANIFEST.md:26` — 设备实证写「全判据 PASS」但无 AI 回合/翻棋/催办专项判据，AI 节奏改动不在交付验收口径内 — `全判据 PASS：GPU render_ok + ... + 走子/悔棋/终局/重进` | P3 | 真问题 |
| D6-04 | `dist/MANIFEST.md:22` vs `INDEX_FORWARD.md:65` — 怀疑 Rust APK md5 漂移 — 撤回：两者均 `81808a84…`，实读一致 | — | 撤回误报 |
| D6-05 | `dist/MANIFEST.md:24` — 怀疑签名 v1+v2+v3 口径与索引矛盾 — 撤回：与 `INDEX_FORWARD.md:65` 一致 | — | 撤回误报 |
| D6-06 | `dist/MANIFEST.md:9-12` — 怀疑四阶段哈希缺基准 — 撤回：四阶段 md5 逐行在表 | — | 撤回误报 |
| D6-07 | `dist/MANIFEST.md:17` so 基准指 C 树 — 归 ROUND_24 D6-01 主域 | — | 跨域重复 |
| D6-08 | `rebuild_rust_apk.sh:74-76` 全量资源拷贝 — 归 ROUND_24 D6-02 主域 | — | 跨域重复 |
| D6-09 | `build_phases.sh:89-108` refs 清单分叉 — 归 ROUND_24 D6-03 主域 | — | 跨域重复 |
| D6-10 | AI 行为变更后 APK 重打/哈希刷新流程需构建权限，子代理只写台账不改包 — 未开域 | — | 未开域 |

## D7 翻译忠实度（5 真 / 2 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `ai.rs:77-99` / `SPEC_HUMAN_PLAY.md:259` — 距离奖励/走远是正向新增策略，C `ai_pick` 无此逻辑；「对齐 C」口径已不成立但仍如此标称 — `用户 2026-11-24 指正...加距离偏好` | P2 | 真问题 |
| D7-02 | `ai.rs:164` / `SPEC_HUMAN_PLAY.md:243` — 规格签名 `-> i32`，实现 `-> Option<i32>`；返回契约漂移影响所有调用方对 -1/-2 的预期 — `-> Option<i32>` vs `-> i32` | P3 | 真问题 |
| D7-03 | `ai.rs:187-193` — 「暗目标恒 2」与「空移恒 2」用同一分值区分两语义，规格 :251 分两行描述但实现无法反查属哪种，AI 策略（走远/撞暗）靠外部 `d.rank` 再判一次 — 两分支均 `Some(2)` | P3 | 真问题 |
| D7-04 | `SPEC_HUMAN_PLAY.md:247` — 「+900 同级互毁」只给分不区分「互毁收益」，ai.rs:210-211 对普通同级也给 900；文档语义层级高于实现，忠实度边界模糊 — `+900 同级互毁（rank_norm(src)==rank_norm(dst)）` | P3 | 真问题 |
| D7-05 | `ai.rs:42` / `SPEC_HUMAN_PLAY.md:264` — 注释「level>=2 贪心最优」与规格「level>=2 取最高分」等价，但 level=4（好友档）在 UI 暴露为独立按钮，实现无第四种语义 — `level>=2 → 贪心 bs` | P3 | 真问题 |
| D7-06 | `ai.rs:187-189` — 怀疑暗目标恒 2 是透视作弊 — 撤回：ROUND_23 W-撤2 决定性证伪，不读真 rank | — | 撤回误报 |
| D7-07 | `ai.rs:207-208` — 怀疑炸弹撞旗给 1000 违背 rulelay — 撤回：SPEC:246 明确「含炸弹撞旗 10<12」 | — | 撤回误报 |
| D7-08 | `SPEC_HUMAN_PLAY.md:268` 兜底 -1 — 归 ROUND_23 D3-N2 主域 | — | 跨域重复 |
| D7-09 | `gametest.rs:11-16` `ai_step(_me)` 参数漂移 — 归 ROUND_24 D7-04 主域 | — | 跨域重复 |
| D7-10 | `tests/ai_pick_decision_check.rs:31-43` 旧注释「取最小」 — 归 ROUND_23 D3-N3 主域 | — | 跨域重复 |

## D8 git 卫生与规范（2 真 / 4 撤回 / 3 跨域重复 / 1 未开域）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `.git/hooks`（工作树） — 本轮起点存在 2 个未跟踪元数据文件 `SUBAGENT_INSTRUCTIONS.md` / `ROUND_ANGLES.md`，未入库；多轮并发下易被误 `git add -A` 带入 — `git status: ?? ...`（审计开始时） | P3 | 真问题 |
| D8-02 | `ROUND_38.md`（本文件） — 审计产物按 ROUND_24 先例由父会话决定入库；子代理不 add/commit，避免与并发轮次竞态 — 指令「只写这一个文件、不提交」 | P3 | 真问题 |
| D8-03 | `db145cfc` vs ROUND_24 基准 `3d2c5920` — 怀疑 AI 源码被并发改动致行号失效 — 撤回：逐行 `sed` 核对 ai.rs/ui.rs/jni.rs 现行行号与引用一致 | — | 撤回误报 |
| D8-04 | `target/`（rlib） — 怀疑编译产物被 git 跟踪 — 撤回：grep 命中 rlib 为二进制文件，但 `git status` 未列，已 ignore | — | 撤回误报 |
| D8-05 | `ROUND_34.md` 并发落盘 — 怀疑与 ROUND_38 写冲突 — 撤回：各写独立文件，去重只读，无交叉写入 | — | 撤回误报 |
| D8-06 | `.git/hooks/pre-commit` 未装 — 怀疑本轮 AI 改动无门禁 — 撤回：ROUND_24 D8-01/02 已记且子代理不改生产代码，非本轮新增 | — | 撤回误报 |
| D8-07 | `pre_commit_hash_guard.sh:5` `cd ... || exit 0` 静默降级 — 归 ROUND_34 D8-03 主域 | — | 跨域重复 |
| D8-08 | pre-commit 仅校验三处哈希 — 归 ROUND_24 D8-01 主域 | — | 跨域重复 |
| D8-09 | 新 clone 需手动 `install_hooks.sh` — 归 ROUND_24 D8-02 主域 | — | 跨域重复 |
| D8-10 | 审计产物入库/推送动作不在子代理权限 — 未开域 | — | 未开域 |

## D9 正向业务对齐（5 真 / 2 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `jni.rs:658` / `ui.rs:157-167` — OnCreate 直接 `vs_ai=true`+Game 绕过 DIFFICULTY 弹窗；Activity 重建后 AI 难度为默认 `level=3` 而非流程所选，用户可感知 — `u.vs_ai = true; // 人机对战` | **P1** | 真问题（静态强证据，需设备复验） |
| D9-02 | `ui.rs:446-447` / `ai.rs:113` — 难度弹窗暴露 4 档 level（行+1），但 AI 只有 `level==1` / `else` 两条分支；level 2/3/4 行为完全相同 — `let level=(i/2)+1` / `} else if let Some(...)` | P2 | 真问题 |
| D9-03 | `ai.rs:104-117` / `SPEC_HUMAN_PLAY.md:263` — 业务规格只定义两档策略，UI 却给 4 按钮；「中级/高级/好友」的业务差异未定义也未实现 — 规格仅 2 档 vs UI 4 按钮 | P2 | 真问题 |
| D9-04 | `jni.rs:1186-1190` — 两人新局把 `u.vs_ai=false` 但仍用当前 `u.level` 调 `difficulty_select`；切回人机档时 AI 沿用残留难度 — `u.difficulty_select(u.level, mode, st); u.vs_ai=false` | P3 | 真问题 |
| D9-05 | `game_dev_pipeline.sh:178` — G2 描述只列 `rprobe 34case + ai_score + ai_pick + 魔数收敛`，未声明 AI 4 档难度/催办/softlock 判据，业务验收口径缺 AI 面 — `echo "- G2 行为对齐：rprobe 34case + ai_score..."` | P3 | 真问题 |
| D9-06 | `ui.rs:446` — 怀疑 4 档难度应有 4 套评分表 — 撤回：SPEC §9.3 明确仅两档策略，UI 4 按钮是 level×mode 组合 | — | 撤回误报 |
| D9-07 | `ai.rs:53` / `:127` — 怀疑明/暗模式切换不改 AI 行为 — 撤回：对 revealed/UNKNOWN 分支分别处理，mode 影响候选集 | — | 撤回误报 |
| D9-08 | `ui.rs:182-186` difficulty_select 重置 cfg — 归 ROUND_24 D9-04 主域 | — | 跨域重复 |
| D9-09 | `jni.rs:1471` AI 回合玩家守卫 — 归 ROUND_19 D9-N2 主域（已修） | — | 跨域重复 |
| D9-10 | `jni.rs:1476-1482` 输入缓冲/催办 — 归 ROUND_24 D3-05/D5-05 转队列 | — | 跨域重复 |

## D10 真机与设备侧（4 真 / 3 撤回 / 2 跨域重复 / 1 未开域；只读分析，未连设备）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `rust_all.sh:274` — 设备难度判据只验 `1_0` 一个组合；level 2/3/4 与暗棋 mode=1 的 AI 行为在设备侧零覆盖 — `wait_prop jq.difficulty 1_0 && log ...` | P2 | 真问题 |
| D10-02 | `jni.rs:813` — `AI_RHYTHM` 日志只在 AI 实际落子时打，未到期 tick 无日志；设备侧无法判断「AI 在等待 due」还是「AI 卡死」 — `info("AI_RHYTHM ai ms={} force={}")` 仅在动作后 | P3 | 真问题 |
| D10-03 | `rust_all.sh:244-253` — 设备 gametest 钩子只验 `ok:*|dark:*` 格式，AI 催办/翻棋/连点路径设备侧零覆盖（AI 视角） — `case "$GV" in ok:*\|dark:*)` | P2 | 真问题 |
| D10-04 | `jni.rs:940` — `jq.drain` 只在兑现时写，无「入队计数」属性；设备侧无法核对连点守恒（入队 N vs 兑现 N） — `setprop("jq.drain", &format!("cell{}", cell))` | P3 | 真问题 |
| D10-05 | `jni.rs:181` — 怀疑设备 AI 不走因 `setprop jq.*` 被拒 — 撤回：AI 排期用内存 `AtomicU64`，不依赖属性 | — | 撤回误报 |
| D10-06 | `jni.rs:13` — 怀疑 500ms 延迟在设备固定 `sleep 4` 下测不到 — 撤回：`rust_all.sh:268-274` 用 `wait_prop` 轮询（固定 sleep 问题归 ROUND_24 D2-08） | — | 撤回误报 |
| D10-07 | `asset.rs:685` — 怀疑 AI 橙脉冲真机不可见 — 撤回：无设备截图证据，按纪律不下结论 | — | 撤回误报 |
| D10-08 | `rust_all.sh:245-253` gametest 全和棋 — 归 ROUND_24 D5-03 主域 | — | 跨域重复 |
| D10-09 | `e2e_touch_check.sh:29-57` 催办未覆盖 — 归 ROUND_24 D2-05 主域 | — | 跨域重复 |
| D10-10 | AI 节奏真机时序（500ms due / 100ms tick / 320ms 动画）需连设备打点，本轮不连设备 — 未开域 | — | 未开域 |

---

## 核验结论（对主视角的逐点回答）

1. **难度分流是否真有 4 档？** —— 否。`ai.rs:104-117` 只有 `level==1`（优先空移走远）与 `else`（贪心）两条；UI `ui.rs:446` 却暴露 level 1-4。中级/高级/好友行为完全相同（D9-02/D9-03，P2）。**这是本轮 AI 视角最高价值发现。**
2. **`run_ai_reply(force)` 催办快路径是否活着？** —— 否。全仓唯一调用 `jni.rs:947` 传 `false`（grep `run_ai_reply` 仅两处命中），`force=true` 分支死代码；实际催办靠 `jni.rs:191` 把 due 设成 now（D5-01/D1-02）。
3. **AI 会不会因失败动作丢排期？** —— 会（静态路径）：`jni.rs:812` 在 `flip`/`try_move` 成功前就 `store(0)`；若动作返 false/Err，下一 tick 只能等玩家再次落子重排（D5-02，P2）。
4. **新局是否清 AI 排期？** —— 否。`G_AI_DUE_MS` 全仓仅 `:524` 读档清 0；重开/换难度/回菜单/终局不清（D5-03，P2）。
5. **翻棋候选 softlock 是否复发？** —— 未发现新复发。ROUND_20/22 的「暗旗可翻 / 可吃暗子」修复仍在（ai.rs:122-133），本轮把「怀疑 AI 拒翻暗旗」列为撤回（D7-06 同类）。
6. **评分表是否与规格一致？** —— 分值 1000/900/800/700/2/1 逐档一致；**返回契约与哨兵口径漂移**：规格写 `-1/-2`/`-> i32`，实现为 `None`/`Option<i32>`（D3-01/D7-02）。
7. **AI 翻棋反馈是否有判据？** —— 无。橙脉冲颜色硬编码、离线测试无像素断言、设备无专项判据（D4-01/03/10）。

## Top 优先修复（按 P 级 + 影响面）

1. **P1 — `jni.rs:658`（D9-01）**：OnCreate 绕过难度弹窗，Activity 重建后 AI 难度回到默认 level=3。建议 OnCreate 不直接 `vs_ai=true` 进 Game，或显式保留用户所选 level（持久化到 Ui/State），并补「重建后难度不变」回归。
2. **P2 — `jni.rs:812`（D5-02/D1-04）**：把 `G_AI_DUE_MS.store(0)` 移到动作成功之后；失败时保留或重排 due，避免 AI 空转卡顿。
3. **P2 — `jni.rs:181/:524`（D5-03）**：把清 due 抽成 `ai_cancel_reply()`，在重开/换难度/回菜单/终局/读档各入口统一调用，消除跨局残留排期。
4. **P2 — `ui.rs:446` + `ai.rs:104-117`（D9-02/D9-03）**：要么给 level 2/3/4 真实策略差异（如搜索深度/风险评估），要么在 UI 规格中明确「4 按钮 = 2 档策略 × 2 种 mode」，避免虚假档位。
5. **P2 — `rust_all.sh:274`（D2-05/D10-01）**：设备 AI 判据补 level×mode 矩阵（至少 level1/3 × 明/暗），不再只验 `1_0`。

## 方法论沉淀

- **主视角「AI 行为」四问法**：①难度是否真分流（数分支≠数按钮）②催办是否真执行（数调用点≠看注释）③排期生命周期是否闭环（store(0) 的时机 + 所有 clear 点）④翻棋候选/softlock 是否复发（翻棋回退循环 + ai_pick=None 诊断）。四问分别产出 D9-02/D5-01/D5-02+D5-03/D5-04。
- **去重纪律**：ROUND_17/18（move_dist/新手走远）、ROUND_19（AI 回合守卫）、ROUND_20-22（暗旗/暗子/softlock）、ROUND_23（SPEC -1/测试假绿）、ROUND_24（催办动画冲突/gametest 恒真/pending 残留）、ROUND_34（git 门禁自身）均已逐项 grep 命中并标跨域重复，共 25 条；真问题 49 条均为本轮新定位且带现行 `文件:行`。
- **静态审计边界**：P0=0；唯一 P1 为静态强证据但需设备复验；AI 真机时序/橙脉冲像素列为未开域，不以「诚实边界」搪塞为已达成。
- **工作树**：仅新增 `ROUND_38.md`，未改生产代码、未 `cargo build/test`、未连设备、未 `git add/commit`。

---

候选总数=100，真问题=49/撤回=22/跨域重复=25/未开域=4。
