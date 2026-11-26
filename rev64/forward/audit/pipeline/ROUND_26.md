# 对抗审计台账 ROUND 26

> 生成：2026-11-25 ｜ 任务书：`BRIEF_26.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc`（HEAD，晚于 ROUND_24 的 `3d2c5920`）｜ 工作树：pipeline/ 多个并行子代理的 ROUND_XX.md 未跟踪（本轮只写 ROUND_26.md，未触碰他人文件）｜ 方法：静态逐行审计（未连设备、未 cargo build/test）
> 本轮主视角：**并发与锁（Mutex / static / 跨线程 / 重入 / 原子序）**

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | GAME 锁 / FX 原子 / 跨锁 TOCTOU | 8 | 1 | 1 |
| D2 工具链门禁 | 并发构建 / 固定日志路径 / 门禁自身 | 5 | 1 | 4 |
| D3 文档一致性 | 锁纪律文档 vs Rust 并发模型 | 5 | 2 | 3 |
| D4 渲染 GL | 渲染线程生命周期 / 钩子跨线程 | 5 | 2 | 3 |
| D5 事件规则 | AI 排期原子序 / 锁内 JNI I/O | 4 | 1 | 5 |
| D6 交付物包管理 | 共享 target / 中间产物 / 装机竞态 | 4 | 1 | 5 |
| D7 翻译忠实度 | 规格并发口径 vs 实现 | 3 | 1 | 6 |
| D8 git 卫生 | 并行子代理写台账 / 钩子安装 | 3 | 1 | 6 |
| D9 正向业务对齐 | 启动时序 / 屏态缓存 / 同屏切换 | 2 | 1 | 7 |
| D10 真机与设备侧 | 属性钩子的线程/进程竞态（只读分析） | 3 | 1 | 6 |
| **合计** | | **42** | **12** | **46** |

分级：**P0 = 0**（静态审计无设备实测，无确凿数据丢失/崩溃证据）／**P1 = 0**／**P2 = 7**／**P3 = 35**。
未开域：**0**（10 域全开；D9 仅找到 2 条本域真问题，如实记少不凑数）。

> 去重声明：本轮 46 条跨域重复均已 `grep` ROUND_01~25 + FIX_QUEUE，归主域不再计新增真问题；
> 12 条撤回误报均写清“为何撤回”。P2 均给出可复现的静态时间线，未冒充实测。

---

## D1 代码质量（8 真 / 1 撤回 / 1 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `jni.rs:195-215` + `:609-628` — 4 组 FX 的 cell 与 ms 是**两次独立** Release 写 / Acquire 读；ROUND_15 D1-N3 只把 G_RENDER_W/H 打包，FX 未同构 → 渲染可拿到“新 cell + 旧 ms”的撕裂动画对 — `G_FX_CAPTURE.store(cell)` / `capture_ms: G_FX_CAPTURE_MS.load(Acquire)` | P2 | 真问题 |
| D1-02 | `asset.rs:127-141` + `:162-166` — `set_ui_fx` 逐条 Relaxed 写 13 个原子；`ui_anim` 先 load cell 再 load ms，无配对快照；单写单读线程成立，但桌面并行测试 / 若合成移线程即撕裂 — `FX_CAPTURE.store(..., Relaxed)` / `cell_atomic.load(Relaxed)` | P3 | 真问题 |
| D1-03 | `jni.rs:849-875` — `dark_flip_now` 在 lock1 判定、`flip` 在 lock2 执行；渲染线程钩子（`:409` mutualtest）可在两锁间改 `mode`/`cells` → 判定过期仍执行翻棋 — `with_game(|g|...can_flip)` 后另一次 `with_game(|g|...flip)` | P2 | 真问题（跨锁 TOCTOU） |
| D1-04 | `jni.rs:884-912` — `take_selected()` 与 `try_move()` 分属两把锁；中间钩子改棋盘后用旧 `from` 落到新盘，选中态已被消费不可回退 — `let sel = with_lock(...take_selected());` → `with_game(|g| try_move(st,from,cell))` | P2 | 真问题 |
| D1-05 | `jni.rs:922-928` — `can_sel` 判定与 `set_selected` 两次独立 `with_lock`；并发改 `turn`/`cell` 后会写入过期选中，下次点击落到错误子 — `let can_sel = with_lock(...)` / `with_lock(...set_selected(Some(cell)))` | P3 | 真问题 |
| D1-06 | `jni.rs:1095` + `:1176,1294` — `screen` 仅在入口读一次，整段 OnTouch 分发用缓存值；渲染线程钩子切屏后仍按旧屏态执行按钮动作 — `let screen = with_lock(|_st,u,_c| u.screen);` | P3 | 真问题 |
| D1-07 | `jni.rs:155,866,901` — `G_MOVES` 用 SeqCst `fetch_add` 维护却全仓无 `load`（grep 仅 3 处），既无诊断出口也无消费点，纯无效同步开销 — `static G_MOVES: AtomicU32` / `fetch_add(1, SeqCst)` | P3 | 真问题 |
| D1-08 | `jni.rs:556-558` — `MENU_HOOK_DONE` 用 load+store 非 CAS；两线程可同过标记，实际靠 `hook_triggered` 的 FIRED 兜底，守卫语义不成立 — `if !MENU_HOOK_DONE.load(...) ... MENU_HOOK_DONE.store(true, ...)` | P3 | 真问题 |
| D1-09 | `D1-R1`：怀疑 `with_lock`/`with_game` 互相嵌套导致非重入 Mutex 死锁 — **撤回**：逐行核对全部调用点均为顺序调用，无一在闭包内再取 GAME 锁（ROUND_15 W-04 已同结论） | — | 撤回误报 |
| D1-10 | `jni.rs:605,629,634` 三次 `with_lock` 快照撕裂归 ROUND_24 D1-01 主域 | — | 跨域重复 |

## D2 工具链门禁（5 真 / 1 撤回 / 4 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D2-01 | `adversarial_audit_pipeline.sh:72-80` — `verify_round` 只查“域/撤回/P0”三锚点，不查候选行数、四类计数和、文件:行覆盖 → 空台账也判格式 OK，门禁自身假绿 — `for anchor in "域" "撤回" "P0"; do grep -q ...` | P2 | 真问题 |
| D2-02 | `hash_baseline_consistency_check.py:27-30` — `real_md5()` 整文件 `read()` 无版本号/stat 前后比对；G4 rebuild 的 `mv` 与 sync 交错时可读到上一版 APK 并对新文档判“一致” — `hashlib.md5(open(APK,"rb").read()).hexdigest()` | P3 | 真问题 |
| D2-03 | `game_dev_pipeline.sh:130-134` — G6 先 `ls ROUND_*.md | sort -n | tail -1` 算 next 再生成 BRIEF；两个并行子代理同时跑 G6 会算出同一 next、互相覆盖 BRIEF（工作树已见 ROUND_32/34/43/47 并行写入） — `local next=$(( 10#${last:-0} + 1 ))` | P2 | 真问题 |
| D2-04 | `game_dev_pipeline.sh:74,82,112,130` — 各 gate 固定写 `/tmp/gdp_G{1,2,3,4,5,6}_full.log`；并行流程实例互相截断日志，FAIL 时读到他轮日志，诊断失真 — `bash ... >/tmp/gdp_G1_full.log 2>&1` | P3 | 真问题 |
| D2-05 | `pre_commit_hash_guard.sh:9` — 多个并发 commit 共用 `/tmp/precommit_hash_check.log`，一个失败另一个成功会互相覆盖输出；退出码虽独立，日志不可归因 — `python3 ... >/tmp/precommit_hash_check.log 2>&1` | P3 | 真问题 |
| D2-06 | `D2-R1`：怀疑 `log.rs:99` FIRED 集合 contains+insert 非原子会双触发 — **撤回**：`set.insert()` 在 Mutex guard 内一次调用即原子判定/占位，无 TOCTOU（ROUND_15 已并入正面注） | — | 撤回误报 |
| D2-07 | `e2e_touch_check.sh:25` 清 hook 文件/seq prop 但不清 `jq.<name>_res`，归 ROUND_24 D10-01 同型主域（本轮仅登记） | — | 跨域重复 |
| D2-08 | `rust_all.sh:59` 测试门禁“至少 1 条 ok”归 ROUND_24 D2-02 | — | 跨域重复 |
| D2-09 | `rust_all.sh:173-177` wait_prop 固定 15×1s 无总超时归 ROUND_24 D10-05 | — | 跨域重复 |
| D2-10 | `e2e_touch_check.sh:27,55` 启动/重进固定 `sleep 4` 归 ROUND_24 D2-08 | — | 跨域重复 |

## D3 文档一致性（5 真 / 2 撤回 / 3 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D3-01 | `GAME_DEV_GUIDELINE.md:20-25` — §3 锁纪律全篇是 C `g_mutex` 口径（g_state/jq_try_move/undo），正向 Rust 的 `GAME: Mutex<Option<Game>>` + `with_game` 单一锁模型完全未入规范，改锁时无文档可依 — `## 3. 锁纪律（g_mutex）` | P3 | 真问题 |
| D3-02 | `CODE_STYLE.md:33-37` — §5“内存/并发”只列 C 全局 g_state/g_undo/g_ts；Rust `asset.rs:110-124` 的 13 个 Relaxed FX 原子与其“提供/消费线程”约定无任何文档 — `全局状态…必须 g_mutex（勿裸读写）` | P3 | 真问题 |
| D3-03 | `jni.rs:237` — 注释“用 static Mutex 存上一步快照”在 ROUND_24 D2-N1 删除 `INV_PREV` 后成为陈旧描述，下面 `:248` 已是局部快照函数 — `// 用 static Mutex 存上一步快照：玩家步与 AI 步共一条链` | P3 | 真问题 |
| D3-04 | `jni.rs:130-137` — 注释称 G_RENDER_WH“替代旧的 450×800/900×1600 硬编码”，默认值仍是 `(900<<32)|1600` 硬编码；措辞与代码不完全一致（尺寸真值仍由渲染线程覆盖） — `AtomicU64::new((900u64 << 32) | 1600u64)` | P3 | 真问题 |
| D3-05 | `wgpu_thread.rs:207-208` — 注释“surface 尺寸运行时不变，无需每帧读”，但同段 `cached_size` 首帧后永不刷新；与 `WGPU_RENDER_DESIGN.md:32`“OnGraphChange→surface.configure(w,h)”的可变尺寸契约矛盾 — `surface 尺寸运行时不变，无需每帧读` | P3 | 真问题 |
| D3-06 | `D3-R1`：怀疑 `SPEC_BUSINESS.md:49`“规则开关跨线程 g_ui_lock”在 Rust 侧缺失 → **撤回**：该段明确标 `ui_state.c`/`B01-072` 属 C 参考树；Rust 侧 cfg 读写全在 GAME 锁内，无同型缺口 | — | 撤回误报 |
| D3-07 | `D3-R2`：怀疑 `CODE_STYLE.md:100-105` jqt_mem_rebuild 双缓冲要求未落到 Rust → **撤回**：正向 Rust crate 无 jqt_mem 模块，该条只约束翻译体 C 树，不适用 | — | 撤回误报 |
| D3-08 | `SPEC_HUMAN_PLAY.md` §9.4 未同步 pending/催办归 ROUND_24 D3-03 | — | 跨域重复 |
| D3-09 | `INDEX_FORWARD.md:28` 规模 8092/135 漂移归 ROUND_24 D3-01 | — | 跨域重复 |
| D3-10 | `save.rs:3` 模块头明棋范式矛盾归 ROUND_24 D3-04 | — | 跨域重复 |

## D4 渲染 GL（5 真 / 2 撤回 / 3 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D4-01 | `wgpu_thread.rs:54-57` — 并发 `start()` 见 STARTING=true 直接 return，无排队/重试；若该次 start 是新 Activity 的唯一启动请求，便永久无渲染线程（黑屏）。与 F-08“防双 spawn”修复互补的另一侧缺口 — `if STARTING.compare_exchange(...).is_err() { ... return; }` | P2 | 真问题 |
| D4-02 | `wgpu_thread.rs:31-41` — `stop()` 轮询 2s 后若 RUNNING 仍 true 则 drop JoinHandle 分离线程；OnDestroy 随后删 G_VIEW，渲染线程继续跑循环（自持 global ref 仅保护 view，不保护 surface 状态） — `// 超时未退出则 drop handle 分离线程（避免 UI ANR）` | P3 | 真问题 |
| D4-03 | `wgpu_thread.rs:89-95` — 子线程最多 1,000,000 次 yield 等 COMMIT；父线程若在 `:103` 后异常退出（jni_guard 捕获 panic）COMMIT 永不置位，RUNNING 卡住后续 start 全部被 `:58` 拒绝 — `for _ in 0..1_000_000 { if COMMIT.load(...) { break; } yield_now(); }` | P3 | 真问题 |
| D4-04 | `jni.rs:409-424,516-525,566-572` — `run_test_hooks` 由渲染线程调用（wgpu:216），其中 mutualtest/loadsave/overtest 钩子**直接改生产 Game 状态**；渲染线程成为状态写入方，与 OnTouch/OnTimer 的“主线程独占写入”约定冲突 — `st.cells[25]=...; try_move(...)` in render-thread hook | P2 | 真问题（跨线程状态所有权） |
| D4-05 | `wgpu_thread.rs:216` + `jni.rs:967,376-377,406-407` — 同一 `run_test_hooks` 可从渲染线程与 OnUpdate 两处进入；DUMP_SEQ/MUTUAL_SEQ 为 load→compare→store 非原子序列，双线程可同过门槛双重触发 — `if seq>0 && seq!=done && seq!=DUMP_SEQ.load(...) { DUMP_SEQ.store(...) }` | P3 | 真问题（条件性：OnUpdate 当前不回调） |
| D4-06 | `D4-R1`：怀疑 `attach_current_thread()` 无配对 detach 泄漏 JNI 线程 — **撤回**：jni 0.21 返回 AttachGuard，run() 返回即 Drop 自动 detach（ROUND_08 W-02 已撤） | — | 撤回误报 |
| D4-07 | `D4-R2`：怀疑 STARTING CAS 仍可双 spawn — **撤回**：F-08 已修且 ROUND_06~25 多次复核，当前实现 CAS+COMMIT 正确 | — | 撤回误报 |
| D4-08 | `wgpu_thread.rs:121` attach 生命周期归 ROUND_24 D4-02 主域 | — | 跨域重复 |
| D4-09 | `wgpu_thread.rs:209-229` cached_size 首帧不刷新归 ROUND_24 D4-01 | — | 跨域重复 |
| D4-10 | `jni.rs:140-151` G_RENDER_W/H 分拆原子量归 ROUND_15 D1-N3（已修） | — | 跨域重复 |

## D5 事件规则（4 真 / 1 撤回 / 5 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D5-01 | `jni.rs:1480` — `ai_force_due()` 在 GAME 锁**外**无条件 `store(now)`；若并发的玩家步在 `:871/:905` 刚排了 `due=now+500`，催办会把它覆盖成 now，AI 提前落子；无 CAS/代次保护 — `ai_force_due()` → `G_AI_DUE_MS.store(fx_now_ms(), Release)` | P2 | 真问题 |
| D5-02 | `jni.rs:947-953` — `my_turn` 在 lock1 读、`drain_pending_player_cell` 在 lock2 取 pending；两锁之间 AI/玩家状态可变，取到 pending 时回合已不归我方则误兑现或被 `:1471` 门再拒 — `let my_turn = with_lock(...); if my_turn { drain_pending... }` | P3 | 真问题 |
| D5-03 | `jni.rs:802-812` — `G_AI_DUE_MS.store(0)` 在 `ai_pick()` 之前执行；若 ai_pick 返回 None（脏档/异常）则排期被清空且不再补排，AI 永久不走，只能等玩家再落子 — `G_AI_DUE_MS.store(0, Release);` 先于 `if let Some(mv)=ai::ai_pick(...)` | P3 | 真问题 |
| D5-04 | `jni.rs:474-484` — `undotest` 钩子在**持 GAME 锁期间**调用 `setprop`（含 CString + 文件 create/write），渲染线程 `board_snapshot()` 每帧要同锁 → 钩子触发帧渲染线程被 I/O 阻塞；其余钩子均在锁外写属性，口径不一 — `crate::log::setprop("jq.undotest_res", ...)` 在 `with_lock(|st,...|{...})` 闭包内 | P3 | 真问题 |
| D5-05 | `D5-R1`：怀疑 `play_sfx_with_env` 在 GAME 锁内被调导致 `with_lock` 重入死锁 — **撤回**：全部调用点在 `with_game` 闭包外（`:878/:915/:948`），ROUND_15 W-04 同结论 | — | 撤回误报 |
| D5-06 | `ai_force_due` 最短下一 tick 与 320ms 动画窗口冲突归 ROUND_24 D5-05 | — | 跨域重复 |
| D5-07 | `u.set_pending(Some(cell))` Option 覆盖连点归 ROUND_24 D5-04 | — | 跨域重复 |
| D5-08 | `inv_check` 跨动作快照归 ROUND_24 D2-N1（已改局部快照） | — | 跨域重复 |
| D5-09 | `hook_triggered` 进程内去重归 ROUND_08 D2-N1（已修） | — | 跨域重复 |
| D5-10 | `run_test_hooks` 直接改生产 state（cfgtest/overtest）归 ROUND_07 D5-N2 主域，本轮 D4-04 仅记渲染线程维度 | — | 跨域重复 |

## D6 交付物包管理（4 真 / 1 撤回 / 5 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D6-01 | `rebuild_rust_apk.sh:27` — `rm -f $RSO` 在 cargo 锁之外删共享 release 产物；与 G1/G2 并发 `cargo build/test` 同 target 时可在对方链接瞬间删 so，`:32` 产物守卫随后假 FAIL 或注入旧 so — `rm -f "$RSO"` / `cargo build --target ... --release` | P2 | 真问题 |
| D6-02 | `rebuild_rust_apk.sh:57-68` — `rs_rust_src/stored/aligned.apk` 三个固定中间路径在共享 `/tmp/opencode/jq_apk`；两次并行 rebuild 互相 `rm -f`/覆盖，签名与哈希可来自不同一次构建 — `SRCAPK=$WORK/rs_rust_src.apk` / `rm -f "$STORED" "$ALIGNED"` | P3 | 真问题 |
| D6-03 | `MANIFEST.md:25` — 自承“并发编译时本地 target/so 会刷新，不作基准”，但没有构建锁、生成标记或基准冻结步骤；并发 G4 时设备对账基准可能取自他人构建 — `（并发编译时本地 target/so 会刷新，不作基准）` | P3 | 真问题 |
| D6-04 | `game_dev_pipeline.sh:112-122` — G4 在 sync/check 成功后仍 `return $rebuild_rc`；并行 rebuild 若在 check 之后再次 `mv` APK，门禁已放行而基准文档与产物分叉 — `return $rebuild_rc` | P3 | 真问题 |
| D6-05 | `D6-R1`：怀疑 APK md5 因 apksigner 时间戳非确定，基准永远无法一致 — **撤回**：ROUND_12 已以“G4 sync 后回写 + 三处一致门禁”解决，当前工作树 `hash_baseline_consistency_check.py` 实算一致（父会话核验锚点） | — | 撤回误报 |
| D6-06 | `hash_baseline_consistency_check.py:66-80` 只核 phase3+APK，phase0/1/2 不实算归 ROUND_24 D6-04 | — | 跨域重复 |
| D6-07 | `MANIFEST.md:17` 64 位 so 基准指向 C 树归 ROUND_24 D6-01 | — | 跨域重复 |
| D6-08 | `rebuild_rust_apk.sh:74-76` 全量 spak_res 拷贝归 ROUND_24 D6-02 | — | 跨域重复 |
| D6-09 | `build_phases.sh` refs 清单 vs Rust APK 全量资源归 ROUND_24 D6-03 | — | 跨域重复 |
| D6-10 | `rebuild_rust_apk.sh:91-99` 只显式启用 v1+v2，`MANIFEST.md:24` 记 v1+v2+v3=true（ROUND_15 D6-N1 已核 apksigner 补 v3），口径归主域 | — | 跨域重复 |

## D7 翻译忠实度（3 真 / 1 撤回 / 6 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D7-01 | `WGPU_RENDER_DESIGN.md:32` vs `wgpu_thread.rs:209-229` — 规格写“OnGraphChange(w,h) → surface.configure(w,h) + 同步 view_w/h”，实现在回调断裂时改由渲染线程 `set_render_size` 回填且从不 `configure`；渲染契约未同步 — `OnGraphChange(w,h) → surface.configure(w,h)` | P3 | 真问题 |
| D7-02 | `SPEC_BUSINESS.md:78` — “g_event_cnt/g_event_total 为无锁 int 全局，双变量非原子同增”是 C 翻译体口径；Rust 侧 `evt::EventCounter` 全程在 GAME Mutex 内（jni:990-993），规格未给 Rust 的并发语义，易误判为同型缺陷 — `并发诚实边界（Q45/Q96）：g_event_cnt...无锁 int 全局` | P3 | 真问题 |
| D7-03 | `jni.rs:130-153` — 注释称尺寸真值“OnGraphChange 写入，渲染线程读取”，但 wgpu:226 在真机回调缺失时反向由渲染线程写、OnTouch 读；数据流向与注释相反 — `/// 真实 surface 尺寸（OnGraphChange 写入，渲染线程读取）` | P3 | 真问题 |
| D7-04 | `D7-R1`：怀疑 Rust 侧缺 GAME 锁导致与 C g_mutex 契约分叉 — **撤回**：`jni.rs:301 static GAME: Mutex<Option<Game>>` + with_lock/with_game 共用同一锁，契约成立 | — | 撤回误报 |
| D7-05 | `SPEC_HUMAN_PLAY.md` §9.4 pending/催办缺口归 ROUND_24 D3-03 | — | 跨域重复 |
| D7-06 | `save.rs:3` 模块头强制 revealed=1 矛盾归 ROUND_24 D3-04 | — | 跨域重复 |
| D7-07 | `gametest.rs:11-16` `ai_step(_me)` 忽略参数归 ROUND_24 D7-04 | — | 跨域重复 |
| D7-08 | `jni.rs:248` inv_check 局部快照归 ROUND_24 D2-N1 | — | 跨域重复 |
| D7-09 | `jni.rs:237` 陈旧 static Mutex 注释本轮已开 D3-03 主域 | — | 跨域重复 |
| D7-10 | `SPEC_BUSINESS.md:68` EV_DEAD“同归”归属归 ROUND_24 D7-02 | — | 跨域重复 |

## D8 git 卫生与规范（3 真 / 1 撤回 / 6 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D8-01 | `game_dev_pipeline.sh:130-134` + `git status`（ROUND_32/34/43/47 未跟踪） — G6 取“最大 ROUND 号 +1”作为 next，并行子代理写入未跟踪 ROUND 文件时 next 被跳号或重复；台账编号不可作为进度真值 — `ls $WS/.../ROUND_*.md | ... | sort -n | tail -1` | P2 | 真问题 |
| D8-02 | `install_hooks.sh:6-9` — `cp` 直写 `.git/hooks/pre-commit`，无临时文件+rename；两个会话同时 install 可留下半截 hook，提交门禁静默失效 — `cp rev64/tools/pre_commit_hash_guard.sh "$HOOKS/pre-commit"` | P3 | 真问题 |
| D8-03 | `adversarial_audit_pipeline.sh:94` — `--status` 在子代理正写 ROUND 文件时 `grep -cE` 计数，得到半截候选行；进度显示可被并发写入抖动 — `n=$(grep -cE '^\| *[A-Z][0-9]+-[0-9]+ *\|' "$f" ...)` | P3 | 真问题 |
| D8-04 | `D8-R1`：怀疑 pre-commit hook 仍未入库、clone 后门禁消失 — **撤回**：ROUND_15 D2-N1 已新增受控 `rev64/tools/install_hooks.sh` + `pre_commit_hash_guard.sh`，本轮 `git ls-files` 可见 | — | 撤回误报 |
| D8-05 | 哈希基准 git 层时序竞态归 ROUND_12 D8-N1 / ROUND_24 D8-01 | — | 跨域重复 |
| D8-06 | `.gitignore` 排除 dist/ 仅留 MANIFEST 归既有 D8 台账 | — | 跨域重复 |
| D8-07 | `.gitignore` 18 项再生头缺失缺口自承归 AUD-1000 B09-024 | — | 跨域重复 |
| D8-08 | 本轮工作树未跟踪 pipeline 文件属并行子代理产物，非本轮写入范围（指令：只写 ROUND_26.md） | — | 跨域重复 |
| D8-09 | `pre_commit_hash_guard.sh:8-11` 仅当 STAGED 命中基准文档才校验归 ROUND_24 D8-01 同型 | — | 跨域重复 |
| D8-10 | `db145cfc` commit message 记“唯一真问题=SPEC 滞后”归 ROUND_25/父会话核验 | — | 跨域重复 |

## D9 正向业务对齐（2 真 / 1 撤回 / 7 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D9-01 | `jni.rs:730` vs `:646-662` — OnCreate 先 `wgpu_thread::start` 再（同函数更早已完成 state 重置，但渲染线程可先于 `setContentView` 完成首帧）取 `board_snapshot`；首帧可能取到初始化前默认态，渲染与 UI 就绪顺序无显式屏障 — `crate::wgpu_thread::start(G_VM.load(...), G_VIEW.load(...))` | P3 | 真问题（条件性） |
| D9-02 | `ui.rs:103-109,201-204` — `set_screen` 仅在屏态变化时清 selected/pending；`gameset_confirm` 从 GameSet→Game 恰好变化故安全，但任何未来“同屏覆盖式确认”入口会重蹈 ROUND_24 D1-02 覆辙，结构仍脆弱 — `if self.screen != s { self.selected=None; self.pending_cell=None; }` | P3 | 真问题 |
| D9-03 | `D9-R1`：怀疑两人新局沿用旧棋盘 — **撤回**：`jni.rs:1186-1190` 已走 `difficulty_select` 重建（ROUND_24 D9-R1 同结论） | — | 撤回误报 |
| D9-04 | `jni.rs:1275-1281` 软件信息版本硬编码归 ROUND_24 D9-03 | — | 跨域重复 |
| D9-05 | `ui.rs:170-188` difficulty_select 重置 cfg 归 ROUND_24 D9-04 | — | 跨域重复 |
| D9-06 | `rules.rs:404-416` can_select_for_touch 暗棋语义归 ROUND_24 D9-05 | — | 跨域重复 |
| D9-07 | `jni.rs:1479-1480` pending+force 双锁归本轮 D5-01 主域 | — | 跨域重复 |
| D9-08 | `jni.rs:1531-1537` OnBluetooth 空实现诚实边界归 AGENTS 包名规范 | — | 跨域重复 |
| D9-09 | `jni.rs:1176-1183` NewGame mode 按钮只 setprop 改 st.mode 归既有 UI 对齐台账 | — | 跨域重复 |
| D9-10 | `ui.rs:285-289` open_ingame_menu 零调用死代码归 ROUND_24 D9-02 | — | 跨域重复 |

## D10 真机与设备侧（3 真 / 1 撤回 / 6 跨域重复；全程只读分析，未连设备）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D10-01 | `jni.rs:371-378` — 渲染线程每帧两次独立 `getprop`（`jq.dumpseq` 与 `jq.dumpseq_done`），adb 在两次调用之间写新 seq 可形成“新 seq + 旧 done”组合 → 同 seq 双重转储或漏转；属性读取无配对快照 — `let seq = getprop("jq.dumpseq")` / `let done = getprop("jq.dumpseq_done")` | P3 | 真问题（条件性） |
| D10-02 | `jni.rs:402-408` — mutualtest 钩子同理：`mseq`/`mdone` 两次 getprop 非原子，且 `setprop(done)` 在 `:407` 早于 `:409` 的状态改写；若进程在两者间被杀，新进程按 done 跳过钩子，生产态未被改写却判已消费 — `setprop("jq.mutualtest_done", &mseq.to_string());` 先于 `with_lock(...)` | P3 | 真问题（条件性） |
| D10-03 | `sfx.rs:69-70` — WAV 落地用固定 `jq_sfx_{name}.wav` 路径 `std::fs::write`；注释自承“全部调用点主线程串行”，但 `OnEvent`（jni:972-1004）若被 Java 非主线程调用，与 OnTouch 并发写同名文件会互相截断 — `let path = format!("...jq_sfx_{}.wav", sfx_name); std::fs::write(&path, wav)` | P3 | 真问题（条件性） |
| D10-04 | `D10-R1`：怀疑 `jq.dumpseq_done` 残留时间戳会永久抑制后续转储 — **撤回**：harness 用新 seq（≠done）即可触发，ROUND_24 D10-R2 同结论 | — | 撤回误报 |
| D10-05 | `rust_all.sh:188` 清 hook 文件不清 `_res` 归 ROUND_24 D10-01 | — | 跨域重复 |
| D10-06 | `jni.rs:378` setprop(done) 早于状态改写归 ROUND_24 D10-02（dumpseq 面） | — | 跨域重复 |
| D10-07 | `e2e_touch_check.sh:12` prop() 无 adb_ensure 归 ROUND_24 D10-03 | — | 跨域重复 |
| D10-08 | `e2e_touch_check.sh:32` tap 98 1470 分辨率特化归 ROUND_24 D10-04 | — | 跨域重复 |
| D10-09 | `real_device.sh:107,149` 固定 sleep 10/12 归 CODE_STYLE §11 / ROUND_24 D2-08 | — | 跨域重复 |
| D10-10 | `rust_all.sh:173-177` wait_prop 15 次轮询归 ROUND_24 D10-05 | — | 跨域重复 |

---

## 核验结论（本轮主视角：并发与锁）

1. **GAME Mutex 单一锁契约是否成立？** —— 成立：`with_lock`/`with_game` 共锁、无嵌套重入（D1-R1/D5-R1 撤回）；poison 用 `into_inner()` 恢复。但**跨锁 check-then-act** 普遍存在（D1-03/04/05），且渲染线程钩子也是状态写入方（D4-04），故“主线程独占写入”在实际运行中并不成立。
2. **原子序是否配对？** —— 部分配对：`G_RENDER_W/H` 已按 ROUND_15 D1-N3 打包；但 `G_FX_*` 的 cell/ms 四组（D1-01）、`asset.rs` 的 13 个 Relaxed FX（D1-02）、`G_AI_DUE_MS` 无 CAS 覆盖（D5-01）仍是原子序薄弱点。
3. **渲染线程 start/stop 生命周期是否闭合？** —— 未完全闭合：`STARTING` 并发 start 直接丢弃（D4-01）、`stop()` 超时分离线程（D4-02）、COMMIT 等待无父侧超时（D4-03）；F-08 的双 spawn/STOP 竞态已修，不在本轮重复计数。
4. **钩子去重是否线程安全？** —— `hook_triggered` 的 FIRED Mutex 去重安全（D2-R1 撤回）；但 seq 钩子的 `DUMP_SEQ`/`MUTUAL_SEQ` load→store 非 CAS（D4-05），且双线程入口（wgpu:216 + jni:967）使其可达。
5. **构建/门禁自身是否可并发？** —— 否：共享 target/`rm -f` so（D6-01）、固定中间 APK（D6-02）、固定 `/tmp/gdp_*` 日志（D2-04）、G6 next 竞态（D2-03/D8-01）。工作树已实际出现 ROUND_32/34/43/47 并行写入，竞态不是纯理论。
6. **文档同步？** —— 锁纪律规范仍是 C g_mutex 口径（D3-01/02），Rust 并发模型/尺寸数据流未在 SPEC/GUIDELINE 落地（D7-01/02/03）。

## Top P0

本轮无 P0（静态审计，未连设备、无崩溃/数据丢失实测）。最高杠杆为 **P2 的 D4-04**（渲染线程钩子写生产态）与 **D1-03/04**（跨锁 TOCTOU）——三者同属“状态所有权与锁边界”主题，建议一次结构级收敛：把所有 `run_test_hooks` 钩子改为生成 probe 结果而非写生产 Game，并把玩家动作链合成单次 `with_game` 临界区；D6-01/02 的构建并发竞态可用“每实例独立 target/工作目录 + 构建锁”一次解决。

候选总数=100，真问题=42/撤回=12/跨域重复=46/未开域=0。

---

## 父会话核验结论（2026-11-26，主视角：并发与锁）

**★ 统计校正**：台账"分级：P2=7"是子代理统计失误——实际 P2 行 = **10 条**（D1-01/03/04、D2-01/03、D4-01/04、D5-01、D6-01、D8-01）。逐条核验后：**修 5 条（均结构级）/ 撤回 3 条 / 1 条与 D2-03 同源合并**。

### P2 修复（5 条结构级）

| 编号 | 子代理发现 | 父会话核验 | 处理 |
|---|---|---|---|
| D1-01 | 4 组 FX cell/ms 两次独立原子写/读 → 撕裂 | ✅ 确认 jni.rs G_FX_* 与 asset.rs FX_* 均分两次写/读；属 ROUND_15 G_RENDER_WH 打包的**同型残留**（FX 未同构） | **已修**：4 组 FX 各打包成单 `AtomicU64`（低 32 位 cell + 高 32 位 ms 低 32 位），写读皆单原子（同构 G_RENDER_WH）；`ui_anim` 改用回绕差（窗口 320ms << 2^32ms≈49.7 天）。加 `pack_fx_roundtrip_no_tear` 回归 |
| D1-03 | dark_flip 判定（锁1）与执行（锁2）跨锁 TOCTOU | ✅ 确认；执行闭包虽二次 can_flip 缓解，但分派可错（判定 true 执行时已不可翻） | **已修**：apply_player_cell 改**单次锁获取**内完成判定+执行（见 D1-03/04/05 合并） |
| D1-04 | take_selected（锁1）与 try_move（锁2）分两锁 | ✅ 确认；中间钩子改棋盘后用旧 from | **已修**：同上，单锁内 take_selected+try_move 原子 |
| D1-05 | can_sel 判定与 set_selected 两次 with_lock | ✅ 确认（同根因） | **已修**：同上，单锁内判定+set_selected 原子 |
| D2-01 | verify_round 只查三锚点，空台账判 OK | ✅ 确认 | **已修**：增校验候选行数（`\| D[0-9]+-[0-9]+ ` ≥1）+ 文件:行引用 ≥1；实测空台账/有锚点无候选均拦截 |
| D2-03+D8-01 | G6 next 计算并行互相覆盖 BRIEF | ✅ 确认（同源：`ls ROUND_*.md\|sort -n\|tail -1` 两段非原子） | **已修**：G6 next 计算 + BRIEF 生成用 `flock` 串行（`/tmp/gdp_g6_next.lock`），并行实例等待不冲突 |
| D6-01 | rebuild rm -f $RSO 并发删共享产物 | ✅ 确认（cargo 锁外删，与并发 build 同 target 竞态） | **已修**：rebuild_rust_apk.sh 构建段用 `flock` 串行（`$WORK/rebuild_rust.lock`） |

### P2 撤回（3 条，充分理由）

| 编号 | 撤回理由 |
|---|---|
| D4-01 | `start()` 的 STARTING 在**所有路径重置**（成功/start_blocked/start_preempted/start_busy 不持有即无需重置）；轮询旧线程退出有 2s 上限，无无限阻塞。F-08"防双 spawn"设计正确，"永久无渲染线程"前提（STARTING 卡 true）不成立 |
| D5-01 | `ai_force_due` 覆盖 `G_AI_DUE_MS=now` 是**催办语义**（玩家 AI 回合连点 = 意图立即应着，`set_pending` + 催办）。覆盖玩家排期是催办的既定设计，非 bug（ROUND_24 已定"催办是玩家主动连点触发"） |
| D4-04 | `run_test_hooks` 钩子（mutualtest/overtest/cfgtest）是**测试注入装置**，生产不触发；钩子经 `with_game` 持 GAME 锁改状态，无数据竞争（UB）。D1-03/04/05 单锁修复后钩子只能在**动作间**插入（每次动作原子）。跨线程状态所有权在钩子启用场景可接受，不属生产缺陷 |

### 附带说明

- **D1-03/04/05 合并修复**：三者同根因（apply_player_cell 判定+执行分属多次顺序锁获取）。一次重构为单锁原子（`enum Act { None, Flip, Move, Selected }` + 单次 `with_game`），动作间钩子无法插入。行为等价（同逻辑，仅合并锁），G2 行为对齐 + G5 设备验收全 PASS 实证。

### 验收

153 测试全绿（+1 `pack_fx_roundtrip_no_tear`）/ clippy 0 警 / G0–G7 **带设备全 PASS**（G5 含单锁重构后 E2E）/ 0 崩溃 / 哈希一致。脚本侧 bash -n / py_compile 全 OK。
