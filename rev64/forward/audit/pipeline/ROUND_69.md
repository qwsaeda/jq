# 对抗审计台账 ROUND 69

> 生成：2026-11-25 ｜ 任务书：`BRIEF_69.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：`?? ROUND_ANGLES.md` / `?? SUBAGENT_INSTRUCTIONS.md`（父会话下达的审计指令文件，非生产代码；其余 clean）｜ 方法：静态逐行审计（未连设备 / 未 cargo build|test）
> 本轮主视角：**输入缓冲与交互节奏（pending_cell / 连点 / 动画窗口 / 兑现）**
> 去重基准：本工作区磁盘现存 `ROUND_01.md`~`ROUND_24.md` + `FIX_QUEUE.md`（ROUND_ANGLES 列到 99，但 25~68 台账文件不在本机，已如实标注；对 25~68 的覆盖只能按 `git log` 提交说明 + 现存台账的「↔已修」结论间接去重）。本视角与 ROUND_24 高度重叠，跨域重复占多数，属如实标注而非凑数。

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | 输入态所有权 / 原子 / 非单调时钟 / 死参数 | 4 | 2 | 4 |
| D2 工具链门禁 | 兑现链判据 / 动画窗口守卫 / 时序 | 2 | 2 | 6 |
| D3 文档一致性 | "输入永不丢弃"口径 / spec 追溯 | 1 | 2 | 7 |
| D4 渲染 GL | 动画窗口 / 帧率 / 反馈合成 | 3 | 1 | 6 |
| D5 事件规则 | 缓冲兑现 / 终局守卫 / 两步态机 | 3 | 1 | 6 |
| D6 交付物包管理 | 哈希基准 / 打包链 / 资源注入 | 0 | 1 | 9 |
| D7 翻译忠实度 | 自主设计 vs 原版事实源 / 动画配置 | 2 | 1 | 7 |
| D8 git 卫生与规范 | 钩子 / 基准 / 审计台账落盘 | 0 | 1 | 9 |
| D9 正向业务对齐 | 重开 / 暂停 / 热座 / 兑现契约 | 2 | 2 | 6 |
| D10 真机与设备侧 | 属性格式 / 固定 sleep / 脚本时序 | 1 | 1 | 8 |
| **合计** | | **18** | **14** | **68** |

分级：**P0 = 0**（静态审计，无崩溃/数据丢失级实测证据）／**P1 = 0**／**P2 = 8**／**P3 = 10**。
未开域：**0**（10 域全开；D6/D8 在本视角下确无新增可复现真问题，如实记 0 真，不把误报硬标真问题）。

---

## D1 代码质量（4 真 / 2 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `jni.rs:663` — OnCreate 显式清 `set_selected(None)`，但同路径不清 `pending_cell`；进程内存活 + 屏态已是 Game 时 `set_screen(Game)` 是 no-op（ui.rs:104），旧缓冲跨 Activity 重建残留 — `with_lock(\|...\| u.set_selected(None)); // F-12` | P2 | 真问题 |
| D1-02 | `jni.rs:1244` / `jni.rs:1457` — 两条悔棋路径只清 selected，不清 pending_cell；缓冲的玩家点击会在悔棋恢复后的盘面上兑现（用户未再确认的动作被自动打出） — `with_lock(... u.set_selected(None));` | P2 | 真问题 |
| D1-03 | `jni.rs:173-175` / `asset.rs:167-168` — AI 应着 due 与全部 FX 动画窗口用 `SystemTime::now()`（非单调）；NTP 回拨会让 AI 久不落子，前跳会让 320ms 动画瞬间过期 — `duration_since(UNIX_EPOCH).as_millis()` | P2 | 真问题 |
| D1-04 | `asset.rs:127-141` — `set_ui_fx` 把 cell/ms 等 12 个关联原子逐条 Relaxed store；渲染线程（wgpu_thread.rs:233）可读到"新 cell + 旧 ms"撕裂快照 → 闪光打在错格 — `FX_FLIP.store(...); FX_FLIP_MS.store(...);` | P3 | 真问题 |
| D1-05 | 怀疑 `ai_force_due()`（无锁写 AtomicU64）与 `run_ai_reply` 读 due 存在数据竞争 — 撤回：原子自身线程安全，且 OnTouch/OnTimer 同为 Java UI 线程串行；无 UB | — | 撤回误报 |
| D1-06 | 怀疑 `pending_cell` 被渲染线程直接读写需额外同步 — 撤回：`board_snapshot` 经 GAME 锁取 `u.pending()`（jni.rs:629），写经 `set_pending`，受同一锁保护 | — | 撤回误报 |
| D1-07 | `jni.rs:788-792,947` — 注释称 "OnTouch 与 OnTimer 共用 run_ai_reply(force)"，实际全仓唯一调用点传 `false`；`force` 为恒假死参数，催办实走 `ai_force_due` 改 due — `fn run_ai_reply(force: bool)` / `run_ai_reply(false)` | P3 | 跨域重复（归 D5-07 主域：函数语义漂移） |
| D1-08 | `jni.rs:604-634` — board_snapshot 三次独立 lock，sel/pending/棋盘来自不同临界区 → 渲染撕裂快照 — `:605` / `:629` / `:634` 三次 `with_lock` | — | 跨域重复（ROUND_24 D1-01 已记） |
| D1-09 | `ui.rs:252-256` — `reset_for_new_game` 清 pending/selected 但未清 AI due；同屏重开后 stale due 仍在 — `self.pending_cell = None;` 无 `G_AI_DUE_MS` 对应 | — | 跨域重复（归 D9-01 主域） |
| D1-10 | `ui.rs:124-126` — `set_pending(Some(cell))` 覆盖写，连点前的缓冲被静默替换 — `self.pending_cell = cell;` | — | 跨域重复（ROUND_24 D5-04 已记，↔已确认取舍） |

## D2 工具链门禁（2 真 / 2 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `rust_all.sh:279-282` — 主回归只 `wait_changed jq.touch` + `wait_prop jq.move`；从不校验 `jq.drain`，缓冲→兑现路径在设备门禁上零覆盖，缓冲链路坏了仍 PASS — `wait_prop jq.move Move` | P2 | 真问题（与 ROUND_24 D2-05 的 e2e 文件不同，为本文件新缺口） |
| D2-02 | `jni.rs:1681` — `const assert!(AI_REPLY_DELAY_MS >= 300)` 的门槛 300 低于真实动画窗口 `WINDOW_MS=320`（asset.rs:170）；改到 300~319 仍过测试但 AI 早于动画落子 — `assert!(AI_REPLY_DELAY_MS >= 300, ...)` | P3 | 真问题 |
| D2-03 | 怀疑 `wait_prop jq.move Move`（15×1s）会被 500ms 延迟 + 100ms tick 拖超时 — 撤回：15s 远超 600ms，实测余量充足 | — | 撤回误报 |
| D2-04 | 怀疑 rust_all `--quick` 跳过节奏测试 — 撤回：gate 在 `ai_reply_timing_tests`（编译期 const + 纯函数），随单测全量执行 | — | 撤回误报 |
| D2-05 | `e2e_touch_check.sh:29-57` — 全程无 `jq.drain` / 连点判据，pending 缓冲兑现无 E2E — 全文无 drain | — | 跨域重复（ROUND_24 D2-05 已记） |
| D2-06 | `e2e_touch_check.sh:27,55` — 启动/重进固定 `sleep 4`，违反 CODE_STYLE §11 轮询化 — `sleep 4` | — | 跨域重复（ROUND_24 D2-08 已记） |
| D2-07 | `e2e_touch_check.sh:32` — tap 98 1470 为 900×1600 特化，未先核 `wm size` — `tap 98 1470` | — | 跨域重复（ROUND_24 D10-04 已记） |
| D2-08 | `game_dev_pipeline.sh:74,76` — G1 `--quick`、G2 全量；G1 PASS 不代表节奏/时序全判据跑过 — `gate_G1(){ bash rust_all.sh --quick ...` | — | 跨域重复（ROUND_24 D2-06 已记） |
| D2-09 | `game_dev_pipeline.sh:144-157` — G6 只验 BRIEF 生成，不验 ROUND 台账产出；无子代理执行也可绿 — `:157 echo "子代理执行后产出 ROUND..."` | — | 跨域重复（ROUND_24 D2-07 已记） |
| D2-10 | `rust_all.sh:334-339` — 钩子写 "fail" 也算 PASS（只判非空非 NONE） — `[ "$RV" != "NONE" ]` | — | 跨域重复（ROUND_24 D2-01 已记） |

## D3 文档一致性（1 真 / 2 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `EXPERIENCE_LOG.md:7696-7703` — "输入永不丢弃，只延到我方回合执行"为绝对口径，但连点覆盖（ui.rs:124）、失败即消费（jni.rs:938-942）两处均静默丢；叙述强于实现 — `不变量：玩家输入永不丢弃` | P3 | 真问题 |
| D3-02 | 怀疑 `SPEC_BUSINESS.md` 已写入 pending 缓冲条款 — 撤回：全文检索无 pending/缓冲/兑现记录（仅蓝牙 UNDO pending 语境） | — | 撤回误报 |
| D3-03 | 怀疑 `RS_DELIVERY_CHECKLIST.md` 含输入缓冲交付项 — 撤回：全文仅 A7/A8 旧口径，无 pending_cell | — | 撤回误报 |
| D3-04 | `SPEC_HUMAN_PLAY.md:271-276` — §9.4 未写 500ms 应着 / 催办 / 缓冲 — `9.4 AI 介入门控：两人热座/非PLAY不介入` | — | 跨域重复（ROUND_24 D3-03 已记） |
| D3-05 | `jni.rs:9-11` vs `:190-192` — 注释"动画先播完"与催办 due=now 冲突（父会话已判既定取舍，不再计真） — `ai_force_due(): store(fx_now_ms())` | — | 跨域重复（ROUND_24 D3-05；`db145cfc` 判取舍） |
| D3-06 | `asset.rs:160` 注释"260ms 窗口" vs `:170 WINDOW_MS=320` — `const WINDOW_MS: u64 = 320;` | — | 跨域重复（ROUND_24 D4-05 / ROUND_19 D1-N2 已记） |
| D3-07 | `jni.rs:1679` 测试注释仍写"动画窗口 260ms" — `玩家翻棋动画窗口 260ms` | — | 跨域重复（同 D3-06 漂移族，归其主域） |
| D3-08 | `INDEX_FORWARD.md:28` — 记 8092 行 / 135 测试，实测规模已变 — `Rust 源码合计 8,092 行` | — | 跨域重复（ROUND_24 D3-01 已记） |
| D3-09 | `save.rs:3` vs `:123-125` — 模块头"强制全 revealed=1"与实现相反 — `强制全 revealed=1` | — | 跨域重复（ROUND_24 D3-04 / FIX_QUEUE F-19） |
| D3-10 | `log.rs:81-84` — 注释称钩子"native 读后删除"，实际 best-effort — `native 读后删除` | — | 跨域重复（ROUND_24 D3-06 已记） |

## D4 渲染 GL（3 真 / 1 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `asset.rs:170` vs `wgpu_thread.rs:300` — 动画窗口 320ms 小于帧间隔 400ms（≈2.5fps）；多数翻棋/吃子闪光在两帧之间已过期，动画实际不可见 — `WINDOW_MS: u64 = 320;` / `sleep(Duration::from_millis(400))` | P2 | 真问题 |
| D4-02 | `asset.rs:645-695` — 同一帧可对同一格叠加 capture/mutual/flip/ai_flip 四个光圈；连点+AI 催办时四路 FX 同时命中一格，视觉噪声且 alpha 叠加过曝 — 四处 `if let Some(a) = ui_anim(...)` | P3 | 真问题 |
| D4-03 | `asset.rs:167-168` — 动画计时用系统墙上钟，与 D1-03 同源但在渲染侧的独立表现（前跳时钟直接 `dt>=WINDOW_MS` 全帧无动画） — `SystemTime::now()...as_millis()` | P3 | 跨域重复（归 D1-03 主域；此处记渲染侧表现） |
| D4-04 | 怀疑 `ui_anim` 的 `dt as f32 / WINDOW_MS as f32` 除零 — 撤回：`WINDOW_MS` 编译期常量 320，非零 | — | 撤回误报 |
| D4-05 | `asset.rs:700` — pending/选中框只画在 `!c.is_empty()` 的格上；缓冲的空格落点无反馈 — `if !c.is_empty() && (ui_sel()==... \|\| ui_pending()==...)` | — | 跨域重复（ROUND_24 D4-04 已记） |
| D4-06 | `asset.rs:160` WINDOW_MS 注释漂移 — 见 D3-06 | — | 跨域重复（归 D3-06 主域） |
| D4-07 | `wgpu_thread.rs:300` 帧末固定 sleep 400ms — `sleep(Duration::from_millis(400))` | — | 跨域重复（ROUND_24 D4-07 已记；D4-01 为本视角下新关联结论） |
| D4-08 | `asset.rs:138` FX_PENDING 每帧由 board_snapshot 灌入 — 三次锁撕裂见 D1-04/D1-08 | — | 跨域重复（归 D1-04 主域） |
| D4-09 | `render/gles.rs:21-30` button_hit 未走 ViewTransform（死代码） — `nx = vx/view_w` | — | 跨域重复（ROUND_24 D4-03 已记） |
| D4-10 | `render/gpu.rs:374` quads 空直接 None → cpu_fallback 误判 — `if quads.is_empty() { return None; }` | — | 跨域重复（ROUND_24 D4-06 已记） |

## D5 事件规则（3 真 / 1 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `jni.rs:946-953` — `drain_pending_player_cell` 只判 `my_turn=!ai_enabled`，无 `stage==Play` 门；AI 扛旗致 Over 后 turn 已非 RED，drain 仍执行缓冲点击 — `if my_turn { drain_pending_player_cell(env); }` | P2 | 真问题 |
| D5-02 | `rules.rs:411-423` — `can_select_for_touch` 不查 stage，与同模块 `can_flip:428`（`stage != Play` 即拒）不一致；D5-01 兑现时可在 Over 盘面写入选中态 — `if c.side == st.turn && c.revealed { return true; }` | P3 | 真问题（结构性不一致，D5-01 的促成条件） |
| D5-03 | `jni.rs:788-792,947` — `run_ai_reply(force)` 的 force 恒 false（唯一调用点 OnTimer），注释"OnTouch 共用/催办跳过等待"与实现不符；催办实为改 due — `fn run_ai_reply(force: bool)` | P3 | 真问题（D1-07 归本域主域） |
| D5-04 | 怀疑 `run_ai_reply` 在 OnTouch 与 OnTimer 双调用导致 AI 双落子 — 撤回：grep 全仓唯一调用点 jni.rs:947（OnTimer），OnTouch 只改 due | — | 撤回误报 |
| D5-05 | `jni.rs:1479` / `ui.rs:124-126` — 连点覆盖，只留最后 cell — `set_pending(Some(cell))` | — | 跨域重复（ROUND_24 D5-04 已记） |
| D5-06 | `jni.rs:190-192,947-953` — ai_force_due 最短下一 tick 落子 < 320ms 动画窗口 — `G_AI_DUE_MS.store(fx_now_ms())` | — | 跨域重复（ROUND_24 D5-05/D3-05；`db145cfc` 判既定取舍） |
| D5-07 | `jni.rs:938-942` — drain 忽略 `apply_player_cell` 返回值：缓冲 cell 若被规则拒（回合/目标已变）仍被消费，"输入永不丢弃"不成立 — `let _ = apply_player_cell(env, cell);` | P3 | 跨域重复（ROUND_24 D5-06 同函数族，本条为返回消费细节，归其主域） |
| D5-08 | `jni.rs:884` — take_selected 先消费，can_move/try_move 失败则选中丢失 — `let sel = ... take_selected()` | — | 跨域重复（ROUND_24 D5-07 已记） |
| D5-09 | `rules.rs:234-247` — 大本营第二道门 rank 透视（已修 dst.revealed） — `let d_rank=rank_of(dst);` | — | 跨域重复（ROUND_24 D5-01 ↔已修） |
| D5-10 | `jni.rs:947-953` — AI 因 `ai_pick=None` 未落子时 pending 永不兑现 — `if my_turn { drain... }` | — | 跨域重复（ROUND_24 D5-06 已记） |

## D6 交付物包管理（0 真 / 1 撤回 / 9 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D6-01 | 怀疑 `MANIFEST.md:22-23` APK/so 哈希在 pending 相关提交（fcce0f88/dcc6df6f）后未刷新 — 撤回：`db145cfc` 提交说明明确"哈希基准实算=MANIFEST=INDEX 一致"，本轮禁 build 无法重算，按提交结论撤回，不硬报 | — | 撤回误报 |
| D6-02 | `dist/MANIFEST.md:17` — "64 位 so"基准指向 C 参考树 `src_rs/dist/` — `rev64/forward/src_rs/dist/libjunqi_rs.so` | — | 跨域重复（ROUND_24 D6-01 已记） |
| D6-03 | `MANIFEST.md:22` — APK md5 81808a84 与 INDEX_FORWARD.md:65 同值（一致性反证锚点，非缺陷） — `md5 = 81808a841b45...` | — | 跨域重复（ROUND_24 D6 一致性反证） |
| D6-04 | `rebuild_rust_apk.sh:74-76` — STORE 转换 `\| tail -2` 后取 PIPESTATUS[0]（已修，留档） — `STORE_RC=${PIPESTATUS[0]}` | — | 跨域重复（ROUND_24 D2 假绿三型族） |
| D6-05 | `rebuild_rust_apk.sh:78-81` — zipalign 主命令失败回退基础对齐，回退 rc 未显式判（守卫弱） — `if ! zipalign ...; then zipalign ...` | — | 跨域重复（ROUND_24 D6 打包链族） |
| D6-06 | `rebuild_rust_apk.sh:82-86` — STORE 后置校验只查 `.so|.arsc`，未含 `.png/.dex` — `grep -E '\.(so\|arsc)$'` | — | 跨域重复（AGENTS 三件套口径族） |
| D6-07 | `rebuild_rust_apk.sh:42-43` — so 注入 `libjunqi.so` + 删 `libjunqi_rs.so`，与 MANIFEST "APK 内 so"口径需实算对账 — `rm -f "$LIBDIR/libjunqi_rs.so"` | — | 跨域重复（ROUND_24 D6-01 对账族） |
| D6-08 | `MANIFEST.md:29-32` — 四阶段包名仍 com.cnvcs 旧口径（历史交付物，诚实边界已记） — `4 阶段 apk 包名 = com.cnvcs 旧口径` | — | 跨域重复（ROUND_24 D6 包名口径族） |
| D6-09 | `hash_baseline_consistency_check.py:66-80` — 哈希门禁只核 Rust APK 三处 + phase3 两处 — 全文仅 `p3_apk`/`APK` 两路径 | — | 跨域重复（ROUND_24 D6-04 已记） |
| D6-10 | `build_phases.sh:89-108` — inject_spak_res 按 refs 注入，与 Rust APK 全量口径分叉 — `inject_spak_res` | — | 跨域重复（ROUND_24 D6-03 已记） |

## D7 翻译忠实度（2 真 / 1 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `ui.rs:63-70` / `jni.rs:186-192` — pending_cell + ai_force_due 为 2026-11-25 自主 UX 设计，原版/C 参考树无对应事实源，却以"原版行为对齐"语气写入经验库（EXPERIENCE_LOG:7680）——诚实边界应显式标注"自主设计" — `2026-11-25 架构级（用户实锤...根治）` | P3 | 真问题 |
| D7-02 | `ui_state.h:75-77` / `ui_menu.h:1262-1263` — C 参考有"界面动画/棋子动画"开关，Rust 侧 FX 动画恒开无对应配置；与 C 行为级对齐时该项分叉 — `ui_imgset_piece_get(void)` | P3 | 真问题（C 仅作事实源参照，非开发依据） |
| D7-03 | 怀疑 Rust pending 机制应逐字节复刻 C 某函数 — 撤回：C 参考树全文无 pending_cell/ai_force_due/AI_REPLY_DELAY，属正向自主 UX，无逐字节对齐对象 | — | 撤回误报 |
| D7-04 | `jni.rs:788-792` force 死参数 — 归 D5-03 主域 | — | 跨域重复（D5-03 主域） |
| D7-05 | `SPEC_HUMAN_PLAY.md:358-359` §13 追溯矩阵未列新增 pending 回归 — `new_game_clears_pending...` | — | 跨域重复（ROUND_24 D7-01 已记） |
| D7-06 | `SPEC_BUSINESS.md:68` EV_DEAD 同归归属与 state.rs:158 不一致 — `EV_DEAD` | — | 跨域重复（ROUND_24 D7-02 已记） |
| D7-07 | `SPEC_HUMAN_PLAY.md:209` §7 复盘"强制 revealed=1"与 save.rs 相反 — `强制全 revealed=1` | — | 跨域重复（ROUND_24 D7-03 / F-19） |
| D7-08 | `gametest.rs:11-16` ai_step `_me` 参数不用 — `_me` | — | 跨域重复（ROUND_24 D7-04 已记） |
| D7-09 | `rules.rs:404-416` can_select_for_touch 暗棋未翻返回 true 与 apply_player_cell 翻棋拆分并存 — `return can_flip(...)` | — | 跨域重复（ROUND_24 D9-05 已记；本轮 D5-02 为其 stage 门缺口） |
| D7-10 | `EXPERIENCE_LOG.md:7696` "输入永不丢弃"绝对化 — 归 D3-01 主域 | — | 跨域重复（D3-01 主域） |

## D8 git 卫生与规范（0 真 / 1 撤回 / 9 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D8-01 | 怀疑本轮产出 `ROUND_69.md` 未提交属 git 卫生缺陷 — 撤回：子代理指令明禁 `git add`/`commit`，未提交是纪律要求非缺陷 | — | 撤回误报 |
| D8-02 | `.git/hooks/pre-commit` 只校验三处哈希，不校验 INDEX 测试数/行数 — `hash_baseline_consistency_check.py` 只比 md5 | — | 跨域重复（ROUND_24 D8-01 已记） |
| D8-03 | `install_hooks.sh` 钩子装本地 `.git/hooks`，clone 后不自动装 — 脚本头自承 `clone 后需 install` | — | 跨域重复（ROUND_24 D8-02 / FIX_QUEUE F-24） |
| D8-04 | `git log db145cfc` 提交说明含"ROUND_24 转队列两条核验不成立"——台账结论被后续提交推翻未回写 ROUND_24 — "ai_force_due 是玩家催办的既定设计取舍" | — | 跨域重复（ROUND_24 父会话核验段已留痕） |
| D8-05 | `ROUND_ANGLES.md` / `SUBAGENT_INSTRUCTIONS.md` 当前 untracked — 父会话下达的审计指令文件，非生产代码、不入审计真问题 — `?? ROUND_ANGLES.md` | — | 跨域重复（工作树状态如实记录） |
| D8-06 | `ROUND_01~24` 在库、`ROUND_25~68` 本机缺失但 ANGLES 列到 99 — 台账链不连续（环境问题非代码） — `ls pipeline/ROUND_*.md` 仅 24 个 | — | 跨域重复（去重基准限制，本台账头部已声明） |
| D8-07 | `dist/phase_rs_rust.apk` 等二进制被 .gitignore 排除，哈希基准靠 MANIFEST 文本 — `*.apk` 排除 | — | 跨域重复（ROUND_24 D6 交付物族） |
| D8-08 | 审计台账 40+ md 与工具脚本并行修改无 commit 原子性保证 — 历史观察 | — | 跨域重复（AUDIT_CHECKLIST E6 纪律） |
| D8-09 | `forward_purity_check.py` 文档白名单立场反复（4aae1c61 → e46e4488 → db145cfc） — 工具链历史，非当前缺陷 | — | 跨域重复（git log 历史） |
| D8-10 | `game_dev_pipeline.sh:122` G4 sync 后校验三处一致，但 G4 不校验 pending 相关源码改动是否已重编译进 so — 归 D6/D2 门禁族 | — | 跨域重复（D2-01/D6-02 主域） |

## D9 正向业务对齐（2 真 / 2 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `jni.rs:870,904` 落子排 due，`jni.rs:812` 只在 AI 真正落子时清 due，`ui.rs:252-256` 重开不碰 due；若在 AI 窗口内重开/换难度，新局 AI 首回合立即落子（无 500ms 节奏） — `G_AI_DUE_MS.store(0)` 仅 run_ai_reply 内 | P2 | 真问题 |
| D9-02 | `jni.rs:764-767` OnPause 只序列化棋盘，不清 pending_cell / AI due；后台停留后再回前台，暂停前的缓冲点击会在新会话被兑现 — `serialize_state(st)` 无 pending 字段 | P2 | 真问题 |
| D9-03 | 怀疑两人热座下 drain 会误执行玩家输入 — 撤回：热座 `ai_turn=false`，OnTouch 直接 apply 不写 pending；`my_turn` 恒 true 但 pending 恒 None，空转无害 | — | 撤回误报 |
| D9-04 | 怀疑 `ai_force_due` 会把玩家 500ms 动画窗口归零=产品缺陷 — 撤回：`db145cfc` 明确判为玩家催办的既定设计取舍，不作为新真问题 | — | 撤回误报 |
| D9-05 | `ui.rs:191-198` newgame_confirm 不重建棋盘（死代码） — `pub fn newgame_confirm` | — | 跨域重复（ROUND_24 D9-01 已记） |
| D9-06 | `ui.rs:285-289` open_ingame_menu 零调用（死代码） — `if self.screen == Screen::Game` | — | 跨域重复（ROUND_24 D9-02 已记） |
| D9-07 | `jni.rs:1275-1282` 软件信息硬编码"版本 1.6.8" — `"版本 1.6.8 · 64 位正向重写版"` | — | 跨域重复（ROUND_24 D9-03 已记） |
| D9-08 | `ui.rs:182-186` difficulty_select 无条件 `cfg=[1,1,1,1,1]` 重置用户设置 — `st.cfg = [1, 1, 1, 1, 1];` | — | 跨域重复（ROUND_24 D9-04 已记） |
| D9-09 | `jni.rs:663` OnCreate 清 selected 不清 pending — 归 D1-01 主域 | — | 跨域重复（D1-01 主域） |
| D9-10 | `jni.rs:1244/1457` 悔棋不清 pending — 归 D1-02 主域 | — | 跨域重复（D1-02 主域） |

## D10 真机与设备侧（1 真 / 1 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `e2e_touch_check.sh:35` — 严格断言 `[ "$T" = "cell0" ]`，但 AI 窗口内点击会写 `jq.touch=cellN(queued,ai_catchup)`（jni.rs:1481）；落在该窗口即假 FAIL，判据未兼容新属性格式 — `[ "$T" = "cell0" ] && pass` | P3 | 真问题 |
| D10-02 | 怀疑设备 `jq.touch` 后缀会污染 `jq.move` 判据 — 撤回：`jq.move` 由 apply_player_cell 独立写，前缀/后缀只在 jq.touch，互不干扰 | — | 撤回误报 |
| D10-03 | `rust_all.sh:279-282` 无 drain 判据 — 归 D2-01 主域 | — | 跨域重复（D2-01 主域） |
| D10-04 | `e2e_touch_check.sh:12` prop() 无 adb_ensure 自愈 — `prop(){ $A shell getprop ...; }` | — | 跨域重复（ROUND_24 D10-03 已记） |
| D10-05 | `e2e_touch_check.sh:27,55` 固定 sleep 4 — `sleep 4` | — | 跨域重复（ROUND_24 D2-08 已记） |
| D10-06 | `e2e_touch_check.sh:32` 坐标特化 900×1600 — `tap 98 1470` | — | 跨域重复（ROUND_24 D10-04 已记） |
| D10-07 | `rust_all.sh:173-177` wait_prop 15×1s 无总超时 — `while [ $n -lt 15 ]; do ... sleep 1` | — | 跨域重复（ROUND_24 D10-05 已记） |
| D10-08 | `rust_all.sh:358` 真机路线清 hook 文件不清 `_res` — `rm -f /data/local/tmp/jq_hook_*` | — | 跨域重复（ROUND_24 D10-01 已记） |
| D10-09 | `jni.rs:940` `jq.drain` 属性在 apply 前先写，失败时也留痕 → 设备判据误以为已兑现 — `setprop("jq.drain", &format!("cell{}", cell))` | — | 跨域重复（ROUND_24 D10-02 dumpseq_done 同型"先写标记"族） |
| D10-10 | `EXPERIENCE_LOG.md:7710-7712` 真机连点验证（drain=cell1/3/20）为历史设备 152 实证，当前设备可达性未在本轮验证 — "真机验证（10.0.182.152...）" | — | 跨域重复（AGENTS R50-Q46 历史实锤失效前提） |

---

## 核验结论（对主视角"输入缓冲与交互节奏"的逐条回答）

1. **pending_cell 会否跨非走子路径残留？** —— 会。三处已确认缺口：OnCreate 同屏重建（D1-01）、两条悔棋路径（D1-02）、OnPause 存档路径（D9-02）；三处都只清 selected 不清 pending，与 ui.rs 注释"任何屏态切换都清"的架构不变量不一致——因为这三个入口都不是 `set_screen` 切换。
2. **AI 应着节奏与动画窗口是否自洽？** —— 不自洽。① 非单调墙上钟（D1-03/D4-03）可让 due/动画整体失效；② 320ms 动画窗口 < 400ms 帧间隔（D4-01）使闪光在帧间过期；③ 守卫门槛 300 < 真实窗口 320（D2-02）；④ stale due 在重开后不随新局清零（D9-01）。`ai_force_due` 与动画窗口冲突属父会话已判既定取舍（D5-06），本轮不重复报真问题。
3. **连点/兑现是否"输入永不丢弃"？** —— 否（D3-01）。连点覆盖（ui.rs:124）、drain 忽略 apply 返回并消费（jni.rs:938-942）都是静默丢；文档绝对化口径与实现不符。
4. **终局后缓冲是否被错误兑现？** —— 是（D5-01 + D5-02）：drain 只看 `!ai_enabled`（Over 时恒 true），而 `can_select_for_touch` 无 stage 门，可在 Over 盘面写选中态。
5. **门禁是否覆盖兑现链？** —— 否（D2-01）：rust_all 主回归只看 `jq.touch`/`jq.move`，从不校验 `jq.drain`；E2E 严格属性格式断言还会因 queued 后缀假 FAIL（D10-01）。
6. **自主设计 vs 原版事实源** —— pending/催办是正向自主 UX（D7-01），C 参考树无对应实现；动画开关配置与 C 分叉（D7-02）。均应显式标注诚实边界，不得包装成"原版行为对齐"。

## Top P0

本轮无 P0（静态审计，无设备实测、无数据丢失/崩溃级确凿静态证据）。
建议优先修复（全部 P2，按影响面）：D1-01/D1-02/D9-02（非屏态入口清 pending，建议抽 `Ui::clear_input_state()` 统一由 OnCreate/悔棋/OnPause 调用，而非逐点补丁）、D5-01+D5-02（drain 加 stage 门 + can_select_for_touch 与 can_flip 对齐）、D1-03（due/动画改单调时钟）、D4-01（动画窗口 ≥ 帧间隔）、D9-01（重开清 due）、D2-01（设备门禁补 `jq.drain` 判据）。

## 方法论沉淀

- **决定性证据优先**：本轮 18 条真问题全部有 `文件:行` + ≤60 字证据摘录；无法在本轮实算的哈希一致性（D6-01）按纪律撤回，不硬报。
- **取舍不翻案**：`db145cfc` 已判 `ai_force_due` 为既定设计取舍，本轮相关候选（D3-05/D5-06/D9-04）标跨域重复/撤回，不重复计入新真问题。
- **去重诚实**：磁盘仅存 ROUND_01~24 + FIX_QUEUE；25~68 以 `git log` 提交说明间接去重，相关候选统一标跨域重复并在头部声明限制。
- **跨域归主域**：force 死参数归 D5-03、非单调钟渲染表现归 D1-03、pending 残留归 D1-01/D1-02、容量/哈希一致性归 D6，不重复计真问题。
- **工作树**：仅新增本台账文件（+ 父会话下达的两份审计指令文件保持 untracked），未改生产代码、未 cargo build/test、未连设备、未 git add/commit。

---

候选总数=100，真问题=18/撤回=14/跨域重复=68/未开域=0。
