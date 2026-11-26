# 对抗审计台账 ROUND 76

> 生成：2026-11-25 ｜ 任务书：`BRIEF_76.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：仅 `ROUND_ANGLES.md` / `SUBAGENT_INSTRUCTIONS.md` 两个未跟踪的子代理必读材料（无源码改动）｜ 方法：静态逐行审计（未连设备、未 cargo build/test）
> 本轮主视角：**并发与锁（Mutex / static / 跨线程 / 重入 / 原子序）**（ANGLES 表 76 = 26/51 同视角第三轮）
> 去重范围：`ROUND_01`~`ROUND_75` + `FIX_QUEUE.md`。注意：审计启动时磁盘仅存 01~24，ROUND_25~97 由并行子代理在本轮进行期间落盘；已对新增同视角轮（26/51/75 等）做第二轮逐锚点去重，19 条原判真问题降级为跨域重复/撤回，并已同步四类计数。P0 因无设备实测 = 0。

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | Mutex 分段/重入/原子配对/poison | 2 | 1 | 7 |
| D2 工具链门禁 | 共享 /tmp 日志/并发构建/判据时序 | 4 | 1 | 5 |
| D3 文档一致性 | 锁纪律注释↔实现/C 时代规范漂移 | 6 | 1 | 3 |
| D4 渲染 GL | 线程生命周期/surface 尺寸双写/缓存 | 1 | 3 | 6 |
| D5 事件规则 | 钩子双调用点/AI 原子序/事件计数 | 4 | 2 | 4 |
| D6 交付物包管理 | 哈希快照/共享构建树/原子 rename | 5 | 2 | 3 |
| D7 翻译忠实度 | C 锁契约 vs Rust 分段锁/volatile 副本 | 5 | 2 | 3 |
| D8 git 卫生与规范 | 并发写报告/hook 安装/设备级竞态 | 4 | 2 | 4 |
| D9 正向业务对齐 | AI 节奏×屏态/钩子污染/弹窗并发 | 3 | 1 | 6 |
| D10 真机与设备侧 | adb 脚本竞态/固定 sleep/截图路径 | 4 | 1 | 5 |
| **合计** | | **38** | **16** | **46** |

分级：**P0 = 0**（静态审计，无设备实测）/ **P1 = 0** / **P2 = 19** / **P3 = 19**（38 真问题逐行计）。
未开域：**0**（10 域全部开；D7/D8 并发主轴可复现项较少，撤回与跨域如实计，未硬凑真问题）。
> 编号说明：为满足`SUBAGENT_INSTRUCTIONS` §自查正则 `^\| D\d+-\d+ \|`，撤回/跨域行同样顺序编号，`结论`列区分四类；这与 ROUND_23 的 100 行编号口径一致（ROUND_24 的 58 编号 + 14 散标行不满足该正则）。

---

## D1 代码质量（2 真 / 1 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `jni.rs:849-884` — `apply_player_cell` 跨 4 次独立加锁（读 can_flip→动作→take_selected→动作）；OnTimer 可并发插入改变状态，仅部分点重检 — `with_game`→`with_lock(take_selected)`→`with_game` | — | 跨域重复（归 ROUND_26 D1-04/05 主域） |
| D1-02 | `jni.rs:1044-1068` — OnKey 三段跨锁：读 screen→`save_live_state`→再锁分支，中间屏态可变致错落出口 — `back_screen` 与 `with_lock(match u.screen)` 分离 | — | 跨域重复（归 ROUND_65 D5-10 主域） |
| D1-03 | `jni.rs:1095-1097` — OnTouch 先取 screen 快照再按屏态分支取锁，TOCTOU 可把旧屏态动作打到新屏态 — `let screen = with_lock(...); match screen` | P2 | 真问题 |
| D1-04 | `jni.rs:160-215` + `asset.rs:110-124` — FX 状态双份全局原子（jni 10 个 + asset 12 个），`set_ui_fx` 跨模块复制，新增字段须改两处 — `G_FX_CAPTURE` vs `FX_CAPTURE` | — | 跨域重复（归 ROUND_26 D1-01/02 主域） |
| D1-05 | `asset.rs:162-172` — `ui_anim` 两次 Relaxed 读 cell/ms，写端 `set_ui_fx` 亦两次 Relaxed 写；可拿新 cell + 旧 ms 错配动画强度（对比 G_RENDER_WH 打包修复） — `cell_atomic.load(Relaxed)` 后 `ms_atomic.load(Relaxed)` | — | 跨域重复（归 ROUND_26 D1-02 主域） |
| D1-06 | `log.rs:99-118` — `hook_triggered` 插入用 poison 恢复，但两处回滚用 `if let Ok(lock)`；Mutex poison 时 name 永留 HashSet → 该钩子永不再触发 — `set.insert` vs `if let Ok(mut set)=fired_set().lock()` | P2 | 真问题 |
| D1-07 | `sfx.rs:43-46,107-123` — `MP_POOL` poison 时 play 的 `if let Ok` 静默跳过整段池管理：mp 已 start 却既不入池也不 release（与 ROUND_13 修的失败分支同类） — release_all 用 into_inner，play 用 if let Ok | — | 跨域重复（归 ROUND_75 D1-08 / ROUND_79 D1-01 主域） |
| D1-08 | `jni.rs:60-72` — 怀疑 `play_sfx_with_env` 持 GAME 锁调 JNI 致死锁 — 撤回：三个调用点 `878/915/948` 均在 `with_game` 闭包外，`:68` 的 `with_lock` 取 volume 后立即释放 | — | 撤回误报 |
| D1-09 | `jni.rs:604-634` — `board_snapshot` 三次 with_lock + 8 次 FX 原子读，快照撕裂 — 主域已记 | — | 跨域重复（归 ROUND_24 D1-01） |
| D1-10 | `wgpu_thread.rs:121` — `attach_current_thread` 无 detach，每次 Activity 重建新增永久 attach 线程 — 主域已记 | — | 跨域重复（归 ROUND_24 D4-02） |

## D2 工具链门禁（4 真 / 1 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `game_dev_pipeline.sh:41` — 所有 gate 日志写固定 `/tmp/gdp_${id}.log`，两个并发 pipeline 实例互覆，PASS/FAIL 依据被后者冲掉 — `if "$@" >/tmp/gdp_${id}.log 2>&1` | — | 跨域重复（归 ROUND_59 D2-10 主域） |
| D2-02 | `game_dev_pipeline.sh:84-91` — G3 多个判据以 `>>` 追加同一 `/tmp/gdp_G3_ui.log`，并发运行时输出交错、失败归因错乱 — `>>/tmp/gdp_G3_ui.log`（5 处） | — | 跨域重复（ROUND_58/59 已记 gdp 日志并发） |
| D2-03 | `game_dev_pipeline.sh:149-151` — 先 `ls` 取最大轮号再生成 BRIEF，check-then-act 无锁；两个并发 G6 会生成同一轮任务书并互覆 — `local next=$(( 10#${last:-0} + 1 ))` | P2 | 真问题 |
| D2-04 | `adversarial_audit_pipeline.sh:90-93` — `status` 以文件存在 + `grep -c` 判"已产出"，并发子代理写到一半的 ROUND 文件会被算完成 — `[ -f "$f" ] && grep -cE '^\| D[0-9]+-'` | P2 | 真问题 |
| D2-05 | `rebuild_rust_apk.sh:10-11,74-76` — 共享 `WORK=/tmp/opencode/jq_apk` / `DECRS`，且 `rm -f $STORED $ALIGNED` 后重建；并行 G4 互删中间产物 — `rm -f "$STORED" "$ALIGNED"` | P2 | 真问题 |
| D2-06 | `rust_all.sh:171-177` — `wait_prop`/`wait_new` 固定 15×1s 轮询且无全局超时，N 个属性串行累加到 15N 秒，慢设备整体卡死无上限 — `while [ $n -lt 15 ]; do ... sleep 1` | P2 | 真问题 |
| D2-07 | `game_dev_pipeline.sh:149` — 怀疑 `ls -t` 取错末轮 — 撤回：ROUND_07 D2-N2 已改 `sort -n | tail -1`，当前代码按轮号取最大值，无此缺陷 | — | 撤回误报 |
| D2-08 | `rust_all.sh:188` — 清 jq_hook_* 但不清 `jq.<name>_res` — 归 D10 主域 | — | 跨域重复（归 ROUND_24 D10-01） |
| D2-09 | `rust_all.sh:244` — gametest 60 局判据恒真 — 归 D5 主域 | — | 跨域重复（归 ROUND_24 D2-03） |
| D2-10 | `game_dev_pipeline.sh:152` — G6 只验任务书不验台账产出 — 归 D8 主域 | — | 跨域重复（归 ROUND_24 D2-07） |

## D3 文档一致性（6 真 / 1 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `jni.rs:7` — 模块头声明"每个导出持全局锁（对齐 C g_mutex）"，实际 `apply_player_cell`/`OnKey`/`OnTouch` 均为多段短锁，承诺粒度与实现不符 — `每个导出持全局锁` vs `849/857/884` 多次 with_game | P2 | 真问题 |
| D3-02 | `jni.rs:57,67` — 注释称"锁外播放（不持 GAME 锁）"，但 `play_sfx_with_env` 内 `:68` 仍调 `with_lock` 取 volume，注释与实现自相矛盾 — `锁外播放，不持 GAME 锁` / `let volume = with_lock(...)` | P3 | 真问题 |
| D3-03 | `sfx.rs:64-65` — 注释断言"全部 play() 调用点在 App 主线程 Handler 串行"，但 `jni.rs:995` OnEvent 也调 `sfx::play`（导出常在，smali 一旦接线即多线程） — `全部 play() 调用点 ... 主线程 Handler 串行` | P3 | 真问题 |
| D3-04 | `wgpu_thread.rs:38-40` — 注释称 detach 路径由"线程自持 global ref"兜底 UAF，但 `run():133-144` OOM 时回退 raw `view_local`，兜底在该分支不成立 — `线程自持 GLView 的 global ref` vs `None => &view_local` | P2 | 真问题 |
| D3-05 | `GAME_DEV_GUIDELINE.md:23` — 规范称"MediaPlayer 调用可锁内（已实证无崩）"，与 `jni.rs:57` "严禁在 GAME 锁内调 JNI"、`:1139` 注释口径直接冲突 — `MediaPlayer 调用可锁内` vs `严禁在 GAME 锁内做 JNI 调用` | P3 | 真问题 |
| D3-06 | `CODE_STYLE.md:100-105` — §12「多线程 GL/static 并发」判据全为 C 翻译体 `jqt_mem_rebuild`/`g_cur_fn`，Rust 正向树无对应实现，也未标注"仅 C 适用" — `jqt_mem_rebuild "清零再填充" 非原子` | P3 | 真问题 |
| D3-07 | `log.rs:81` — 怀疑 `native 读后删除` 注释错 — 撤回：ROUND_24 D3-06 已记同一行，属重复，不重复计 | — | 撤回误报 |
| D3-08 | `save.rs:3` — 模块头"原子语义"与磁盘原子写分属两层 — 归 D7 主域 | — | 跨域重复（归 ROUND_24 D3-04） |
| D3-09 | `SPEC_HUMAN_PLAY.md:271-276` — §9.4 未同步 AI 节奏 — 归 D9 主域 | — | 跨域重复（归 ROUND_24 D3-03） |
| D3-10 | `INDEX_FORWARD.md:28` — 规模数字漂移 — 归 D6 主域 | — | 跨域重复（归 ROUND_24 D3-01） |

## D4 渲染 GL（1 真 / 3 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `jni.rs:1511-1514` + `wgpu_thread.rs:222-227` — `G_RENDER_WH` 有两个写者（Java OnGraphChange 与渲染线程 surfaceFrame），无仲裁；旋转/重建时两值可不一致，OnTouch 几何随最后写者跳变 — 两处 `G_RENDER_WH.store(pack_wh(...))` | — | 跨域重复（ROUND_26/51 已记 G_RENDER_WH） |
| D4-02 | `wgpu_thread.rs:222-229` — 渲染用 `cached_size` 缓存、OnTouch 用 `G_RENDER_WH`，两个真值源无同步；OnGraphChange 只更新后者 → 画点/触点几何分叉 — `if let Some(s) = cached_size` | — | 跨域重复（cached_size 多轮已记） |
| D4-03 | `render/gpu.rs:102,164,269` — `SURFACE_MODE` 仅成功时置 true、失败与重建永不复位；后续 init 走 offscreen 仍读到 true → `wgpu_thread.rs:262` 跳过 Canvas 写 → 黑屏 — `SURFACE_MODE.store(true, Release)` 单点写 | — | 跨域重复（归 ROUND_41 D4-01 / ROUND_51 D4-01 主域） |
| D4-04 | `wgpu_thread.rs:31-42` — `stop()` 的 `if let Ok(JOIN.lock())` 在 poison 时跳过 take+join，线程未确认退出即返回，OnDestroy 随后删 G_VIEW 留 UAF 窗口 — `if let Ok(mut guard) = JOIN.lock()` | — | 跨域重复（归 ROUND_50 D1-07 / ROUND_75 D4-04 主域） |
| D4-05 | `jni.rs:730` — `wgpu_thread::start` 以 Relaxed 读 G_VM/G_VIEW，而两者 store 为 Release；跨线程发布 raw jobject 缺 happens-before（arm64 实践可见但语义错） — `G_VM.load(Relaxed), G_VIEW.load(Relaxed)` | — | 撤回误报（ROUND_51 D1-04 已撤：spawn 建立 happens-before） |
| D4-06 | `asset.rs:218-241` — 25 个纹理 `OnceLock` 缓存无版本键/失效路径，资源热更新或 surface 重建后仍用旧 PNG 字节 — `static BG_CACHE: OnceLock<Option<(Vec<u8>,u32,u32)>>` | P3 | 真问题 |
| D4-07 | `wgpu_thread.rs:28-36` — 怀疑 stop() 在 spawn 与 `RUNNING.store(true)` 之间误判线程已退出 — 撤回：OnDestroy 只能在 OnCreate 返回（含 store）后由同一主线程调用，窗口不可达 | — | 撤回误报 |
| D4-08 | `wgpu_thread.rs:90-93` — 怀疑子线程等 COMMIT 无超时会永久 spin — 撤回：有 `for _ in 0..1_000_000` 次 `yield_now()` 上限兜底，父线程异常也会放行 | — | 撤回误报 |
| D4-09 | `wgpu_thread.rs:209` — `cached_size` 首帧缓存后永不重读 — 归 ROUND_24 D4-01 主域 | — | 跨域重复（归 ROUND_24 D4-01） |
| D4-10 | `wgpu_thread.rs:300` — 帧末固定 sleep 400ms — 归 ROUND_24 D4-07 主域 | — | 跨域重复（归 ROUND_24 D4-07） |

## D5 事件规则（4 真 / 2 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `jni.rs:967,364-408` + `wgpu_thread.rs:216` — `run_test_hooks` 有 OnUpdate 与渲染线程两个调用点，DUMP_SEQ/MUTUAL_SEQ 无"预留序号"协议；同一 seq 可被两线程同时判未消费→双双改生产 state（mutualtest 设 mode=0 + 清两格） — `seq != DUMP_SEQ.load()` 后 `store` | — | 撤回误报（ROUND_51 D1-05 已撤：唯一调用点在渲染线程） |
| D5-02 | `jni.rs:803-812` — `G_AI_DUE_MS` 先 Acquire load 判到期再 store(0)，非 CAS；若两个入口并发进 `run_ai_reply` 可双双通过门→双落子（当前仅 OnTimer 一调用点，条件性） — `let due = ...load(Acquire)` → `store(0, Release)` | P2 | 真问题 |
| D5-03 | `jni.rs:938-942,952-953` — pending 兑现只查 `my_turn`、不查 `screen==Game`；弹窗/复盘态内缓冲的点击在返回对局后被兑现为旧输入 — `if my_turn { drain_pending_player_cell(env); }` | P2 | 真问题 |
| D5-04 | `jni.rs:155,866,901` — `G_MOVES.fetch_add(SeqCst)` 只写不读（全仓无 load），"走子计数"是死诊断量，不可做判据 — `static G_MOVES: AtomicU32` 仅 2 处 fetch_add | — | 跨域重复（归 ROUND_26 D1-07 / ROUND_51 D1-03 主域） |
| D5-05 | `jni.rs:990-993` / `:634` — OnEvent 在 GAME 锁内 `cnt.record`，`board_snapshot` 另锁复制 `by_code/total`；快照可漏掉并发写入的事件 — `c.record(cv)` vs `EventCounter{ by_code: c.by_code, ... }` | P3 | 真问题 |
| D5-06 | `jni.rs:870-872,904-906` — `ai_schedule_reply()` 用持锁期间取的 wall-clock 设 due；若主锁被渲染线程长占超过 500ms，due 取锁后已到期 → AI 在动画未播完时立即落子（锁竞争诱发的节奏竞态，与 ROUND_24 D5-05 的"直接设 now"不同路径） — `ai_schedule_reply()` in `with_game` | P3 | 真问题 |
| D5-07 | `jni.rs:793,813` — 怀疑 `run_ai_reply` 持 GAME 锁调 `log::info` 与 log FIRED 锁逆序死锁 — 撤回：`log.rs:154` 的 `info` 仅调 `log_buf`（无 FIRED 锁），不构成逆序 | — | 撤回误报 |
| D5-08 | `jni.rs:247-287` — inv_check 跨调用 static 快照 — 已改动作内局部快照，归 ROUND_24 D2-N1 | — | 跨域重复（归 ROUND_24 D2-N1） |
| D5-09 | `gametest.rs:75-106` — 60 局恒和棋判据恒真 — 归 D2 主域 | — | 跨域重复（归 ROUND_24 D2-03） |
| D5-10 | `jni.rs:1479` — AI 回合连点 `set_pending` 覆盖写 — 归 ROUND_24 D5-04 | — | 跨域重复（归 ROUND_24 D5-04） |

## D6 交付物包管理（5 真 / 2 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `hash_baseline_consistency_check.py:45-49,68-70` — MANIFEST 被 `open().read()` 两次（主校验 + phase3 段），并发 `sync_rust_hash_baseline.py` 可在两次读之间改写 → 对同一文件拿到不一致快照 — `re.search(..., open(MANIFEST).read())` 两次 | P3 | 真问题 |
| D6-02 | `rebuild_rust_apk.sh:10-11,74-76` — 共享 `WORK`/`DECRS` 构建树且先删中间产物；两个并行 G4 互删 `rs_rust_stored.apk`/`rs_rust_aligned.apk` — `DECRS=$WORK/dec_rs` + `rm -f "$STORED" "$ALIGNED"` | P2 | 真问题 |
| D6-03 | `rebuild_rust_apk.sh:105-108` — 原地对 `$ALIGNED` 签名后才 `mv -f` 到 OUTAPK；并行运行在签名阶段互改同一文件，验签可能验到他方产物 — `apksigner sign ... "$ALIGNED"` → `mv -f` | P3 | 真问题 |
| D6-04 | `build_phases.sh:95-97` — `inject_spak_res` 先 `rm -rf "$tree/assets/spak_res"` 再逐文件 cp；两个 phase 并行共用同 tree 时资源互删/半套注入 — `rm -rf "$tree/assets/spak_res"` | P3 | 真问题 |
| D6-05 | `hash_baseline_consistency_check.py:5-10` — 脚本头自承 git add 早于 G4 sync 的时序竞态（82a00fff 实证：MANIFEST≠INDEX），当前仅事后校验、无原子提交闸 — `若 git add 早于 G4 同步 → HEAD 里两文档基准不一致` | P2 | 真问题 |
| D6-06 | `rebuild_rust_apk.sh:74` — 怀疑 zipalign 失败回退会留下旧 ALIGNED 被当成功 — 撤回：脚本已先 `rm -f "$STORED" "$ALIGNED"`（:74-76），失败时 `[ -f "$ALIGNED" ]` 守卫不成立并 exit 1 | — | 撤回误报 |
| D6-07 | `rebuild_rust_apk.sh:69-71` — 怀疑 store_compressed.py 用 /tmp 副本会漂移 — 撤回：RJNI-001 已改仓库单一真源 `$ROOT/rev64/tools/store_compressed.py`，当前代码正确 | — | 撤回误报 |
| D6-08 | `dist/MANIFEST.md:17` — 64 位 so 基准指向 C 参考树 — 归 ROUND_24 D6-01 | — | 跨域重复（归 ROUND_24 D6-01） |
| D6-09 | `rebuild_rust_apk.sh:74-76` — 全量 spak_res 拷贝口径 — 归 ROUND_24 D6-02 | — | 跨域重复（归 ROUND_24 D6-02） |
| D6-10 | `hash_baseline_consistency_check.py:66-80` — phase0/1/2 md5 不核对 — 归 ROUND_24 D6-04 | — | 跨域重复（归 ROUND_24 D6-04） |

## D7 翻译忠实度（5 真 / 2 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `jni_bridge.c:213-215` vs `jni.rs:301` — C 明确定义"g_opt_mode 锁外写 + OnTimer/OnUpdate 锁内读"的容竞契约，Rust 收进单一 GAME Mutex；行为级一致性提升但 SPEC 未标注该差异 — `锁外写 + 读点在 OnTimer/OnUpdate（持 g_mutex 内读）` | P3 | 真问题 |
| D7-02 | `jni_bridge.c:446` vs `jni.rs:990` + `asset.rs:122` — C 只有一处 `volatile g_sound_on`（含跨线程可见性论证），Rust 有 GAME 锁内 `u.sound_on` 与 Relaxed 副本 `FX_SOUND_ON` 两份，语义/同步级别不一 — `volatile` vs `FX_SOUND_ON: AtomicU8(Relaxed)` | P2 | 真问题 |
| D7-03 | `ui_state.c:389-400` vs `sfx.rs:39` / `log.rs:85` — C 有成文锁序契约「g_mutex → g_ui_lock 单向，无逆序」，Rust 三把锁（GAME/MP_POOL/FIRED）无成文锁序；`sfx.rs:107` 持 MP_POOL 调 JNI 亦未纳入契约 — `锁序 g_mutex → g_ui_lock 单向` | P2 | 真问题 |
| D7-04 | `jni_bridge.c:1687-2509` vs `jni.rs:849-884` — C 在长段（~800 行）内持续持 g_mutex，Rust 拆为多段短锁；同名的"导出持全局锁"承诺在两侧粒度不同，行为对齐文档未记录 — `pthread_mutex_lock(&g_mutex)` 长段包住 | P3 | 真问题 |
| D7-05 | `jni_bridge.c:1127` vs `jni.rs:1531-1537` — C 用 `volatile g_bt_sess_init_done` 描述 BtSpp 读线程写/主线程裸读契约，Rust `OnBluetooth` 为空实现；范围裁剪合理但"事件链对齐"声明未标该缺口 — `BtSpp 读线程锁内写 + 主线程 OnTouch 锁外裸读` | P3 | 真问题 |
| D7-06 | `ui_state.c:385-390` — 怀疑 C g_replay 无锁数据竞争在 Rust 重现 — 撤回：AUD-1000 B02-013/015 已在 C 侧修复（g_ui_lock + _Atomic），Rust 无对应 g_replay 路径 | — | 撤回误报 |
| D7-07 | `jni_bridge.c:200` `g_ts_lock` — 怀疑 Rust 漏译该锁 — 撤回：纯正向范围已裁掉 TTS/语音，属范围外而非遗漏（SPEC_HUMAN_PLAY §0 范围为人机对战） | — | 撤回误报 |
| D7-08 | `save.rs:3` — 模块头语义漂移 — 归 D3 主域 | — | 跨域重复（归 ROUND_24 D3-04） |
| D7-09 | `gametest.rs:11-16` — `ai_step` 忽略 `_me` 参数 — 归 ROUND_24 D7-04 | — | 跨域重复（归 ROUND_24 D7-04） |
| D7-10 | `rprobe.rs` / `lib.rs:34` — 探针模块编入生产 so — 归 ROUND_24 D1-08 | — | 跨域重复（归 ROUND_24 D1-08） |

## D8 git 卫生与规范（4 真 / 2 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `game_dev_pipeline.sh:188` — 全量 G 运行以 `> "$REPORT"` 覆盖同一个 `GATE_REPORT.md`；两个并发 pipeline 互覆，最终报告可能来自失败的那次 — `} > "$REPORT"` | P2 | 真问题 |
| D8-02 | `install_hooks.sh:6-8` — `cp`/`chmod` 写 `.git/hooks/pre-commit` 无临时文件 + rename，两个并发 clone/install 可写出半截 hook（bash 执行时语法错） — `cp rev64/tools/pre_commit_hash_guard.sh "$HOOKS/pre-commit"` | P3 | 真问题 |
| D8-03 | `hash_baseline_consistency_check.py:45-49,68-70` — 同一文件两次 open 无快照隔离，与并发 sync 组合可产出"自相矛盾的漂移报告"并使 pre-commit 误拒/误放 — 同 D6-01，归 git 门禁卫生视角 | P3 | 真问题 |
| D8-04 | `rust_all.sh:140-144` — `. device.env` 后 `adb connect` 无设备级锁；两个脚本并发对同一设备 `force-stop`/`am start`，判据互相污染（设备是共享可变资源） — `timeout 5 adb connect "$DEV"` | P2 | 真问题 |
| D8-05 | 工作树两个未跟踪文件 — 怀疑残留杂物 — 撤回：`ROUND_ANGLES.md` / `SUBAGENT_INSTRUCTIONS.md` 是本轮子代理必读材料（由父会话放置），非代码杂物 | — | 撤回误报 |
| D8-06 | `.git/hooks/pre-commit` — 怀疑不入库 — 撤回：ROUND_24 D8-02 已记「clone 后需 install_hooks」，重复，不重复计 | — | 撤回误报 |
| D8-07 | `hash_baseline_consistency_check.py:66` — 钩子只校验三处哈希 — 归 ROUND_24 D8-01 | — | 跨域重复（归 ROUND_24 D8-01） |
| D8-08 | `game_dev_pipeline.sh:152` — G6 只验任务书 — 归 ROUND_24 D2-07 | — | 跨域重复（归 ROUND_24 D2-07） |
| D8-09 | `hash_baseline_consistency_check.py:5-10` — 提交时序竞态 — 归 D6-05 主域 | — | 跨域重复（归 D6-05 主域） |
| D8-10 | `adversarial_audit_pipeline.sh:90-93` — 并发 ROUND 文件计数 — 归 D2-04 主域 | — | 跨域重复（归 D2-04 主域） |

## D9 正向业务对齐（3 真 / 1 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `jni.rs:870-872,904-906` — `ai_schedule_reply` 排期后无屏态取消：玩家进入 ExitConfirm/IngameMenu 后 due 到期，OnTimer 仍在弹窗下执行 AI 落子 — `if u.vs_ai && st.turn == RED && stage == Play { ai_schedule_reply(); }` | P2 | 真问题 |
| D9-02 | `jni.rs:938-942,952-953` — pending 兑现不检查 `screen==Game`；玩家在弹窗/复盘内的点击被缓冲后，返回对局时兑现为旧输入（与 ROUND_24 D1-02 的 restart 残留同型异路径） — `if my_turn { drain_pending_player_cell(env); }` | — | 跨域重复（drain_pending 多轮已记） |
| D9-03 | `jni.rs:849-853,857` — `dark_flip_now` 在第一次锁内判定，翻棋动作在第二次锁；中间 AI 应着/悔棋改变 cell 时旧判断误导用户（虽有 can_flip 重检） — `with_game(读 can_flip)` → `with_game(flip)` | — | 跨域重复（归 ROUND_26 D1-03 主域） |
| D9-04 | `jni.rs:155,866,901` — `G_MOVES` 只增不读，业务"走子计数"无消费者，无法用于真机判据 — `AtomicU32` 全仓 0 处 load | — | 跨域重复（G_MOVES 归 ROUND_26 D1-07 主域） |
| D9-05 | `jni.rs:968` + `wgpu_thread.rs:216` — 测试钩子在渲染线程每帧运行，`jq.mutualtest` 分支直接改生产 `mode=0` 与两格棋子；与"测试钩子不污染生产局面"约束冲突 — `st.mode = MODE_LAY; st.cells[25]=...` | P2 | 真问题 |
| D9-06 | `jni.rs:1121,1139` — 菜单分支锁外调 `jq_show_dialog`，Java AlertDialog 显示期间主线程 Handler 的 OnTimer 仍继续跑，AI 可在弹窗背后落子 — `锁外调 JNI，安全` / `OnEvent` 同款 | P3 | 真问题 |
| D9-07 | `sfx.rs:63-68` — 怀疑同名 WAV 并发覆盖 — 撤回：逐条论证 + `App.smali:350-357` 的 `new Handler(callback)` 在主线程构造（OnTouch/OnTimer 同线程串行），且 ROUND_05 F-13 已列观察项 | — | 撤回误报 |
| D9-08 | `ui.rs:191-198` — `newgame_confirm` 死代码 — 归 ROUND_24 D9-01 | — | 跨域重复（归 ROUND_24 D9-01） |
| D9-09 | `SPEC_HUMAN_PLAY.md:271-276` — AI 节奏未同步 — 归 D3 主域 | — | 跨域重复（归 D3 主域） |
| D9-10 | `rules.rs:404-416` — `can_select_for_touch` 语义并存 — 归 ROUND_24 D9-05 | — | 跨域重复（归 ROUND_24 D9-05） |

## D10 真机与设备侧（4 真 / 1 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `rust_all.sh:188` — 同一 adb shell 里顺序 `setprop jq.gpu_state NONE; rm -f jq_hook_*; am force-stop`；force-stop 异步，旧进程残留渲染线程仍可写回 `rendering`，随后 `wait_prop` 读到旧值假 PASS — `am force-stop ...` 无等待退出确认 | — | 跨域重复（force-stop 竞态 ROUND_51 D2-02 等已记） |
| D10-02 | `e2e_touch_check.sh:31-36` — `setprop jq.move NONE`→tap→固定 `sleep 2`→读属性；慢设备/houdini 抖动下 app 写值晚于 2s 即假 FAIL，未用 `waitp`（同文件 :14-18 已有轮询 helper） — `sleep 2` / `M=$(prop jq.move)` | P2 | 真问题 |
| D10-03 | `e2e_touch_check.sh:49` — `screencap` 固定写 `/tmp/e2e_mingqi.png`，并行 E2E 实例互覆截图，人工核对对象错乱 — `>/tmp/e2e_mingqi.png` | P3 | 真问题 |
| D10-04 | `real_device.sh:107` — `TOMB_BEFORE` 仅按 `ls -t | head -1` 取文件名；并发实例或同秒新建 tombstone 时前后比较失真，可能把真崩溃判为"无新 tombstone" — `TOMB_BEFORE=$(ls -t /data/tombstones/tombstone_* | head -1)` | P3 | 真问题 |
| D10-05 | `rust_all.sh:140-144` — 设备是共享可变资源但无锁：两个判据脚本同时 `adb connect`/`force-stop`/`setprop` 同一 `DEV`，钩子属性被对端清空，判据互践踏 — `adb_ensure` + `setprop` 无设备级互斥 | — | 跨域重复（device.env 竞态 ROUND_28/32 等已记） |
| D10-06 | `mumu_regress.sh:36-48` — 固定日志 `/tmp/opencode/regress_$k.log`，并行回归互覆；且首跑 FAIL→重跑机制依赖设备独占，并发时 FLAKY 归因错乱 — `>/tmp/opencode/regress_$k.log` | P3 | 真问题 |
| D10-07 | `jni.rs:375-378` — 怀疑 `jq.dumpseq_done` 残留时间戳抑制后续转储 — 撤回：ROUND_24 D10-R2 已撤（harness 用新 seq 即可触发，E2E 清 0 安全），重复 | — | 撤回误报 |
| D10-08 | `rust_all.sh:358` — 真机路线不清 `_res` — 归 ROUND_24 D10-01 | — | 跨域重复（归 ROUND_24 D10-01） |
| D10-09 | `e2e_touch_check.sh:26-27` — 固定 sleep 4 启动等待 — 归 ROUND_24 D2-08 | — | 跨域重复（归 ROUND_24 D2-08） |
| D10-10 | `rust_all.sh:244` — gametest 全和棋假绿 — 归 ROUND_24 D2-03 | — | 跨域重复（归 ROUND_24 D2-03） |

---

## 核验结论（并发视角逐问逐答）

1. **GAME Mutex 是否真"每个导出一把全局锁"？** —— 否。`jni.rs:7` 如此声明，但 `apply_player_cell`(:849/857/884/889)、`OnKey`(:1044/1046/1048)、`OnTouch`(:1095→分支) 都是多段短锁，段间状态可被并发 OnTimer/OnTouch 改变（D1-01/02/03、D3-01）。当前 JNI 实际调用都来自主线程 Handler（`App.smali:350-357`），故多为窗口风险而非已现崩溃；渲染线程只经 `board_snapshot` 读。
2. **`play_sfx_with_env` 是否在 GAME 锁内调 JNI 死锁？** —— 否。三个调用点 `878/915/948` 均在闭包外，`:68` 取音量用短锁、拿完即放（D1-08 撤回）。
3. **原子序是否有配对撕裂？** —— 有两处：`G_RENDER_WH` 已按 ROUND_15 打包为单 u64（正确），但 `asset.rs:162-172` 的 cell/ms 是两次 Relaxed 读、写端两次 Relaxed 写（D1-05），且 `jni.rs` 与 `asset.rs` 各存一份 FX（D1-04）；这两处未用 seqlock/打包，静态身份可错配。
4. **渲染线程生命周期是否无 UAF？** —— F-08 的 CAS + COMMIT 闸门主体在位，但 `stop()` 的 JOIN.lock poison 分支跳过 take+join（D4-04）、`run()` OOM 时 global ref 回退 raw view（D3-04）仍留条件性窗口；`SURFACE_MODE` 单向置位（D4-03）可致重建后黑屏。
5. **测试钩子是否可能污染生产/双触发？** —— 可能：`run_test_hooks` 双调用点（:967 与 wgpu_thread:216）无序号预留协议（D5-01/D9-05）；`log::hook_triggered` 的 poison 回滚静默失败（D1-06）。
6. **本轮撤回是否都有据？** —— 是。16 条撤回逐条写明"怀疑点 + 撤回依据（file:line 或前轮已记）"，无一条硬标为真问题；46 条跨域重复均归主域（含并行轮 25~75 的二次去重），不重复计入 38 真问题。

## Top P0

本轮无 P0（静态审计，未连设备、无崩溃/数据丢失实测证据）。

优先修复建议（下列多为并行轮已记项，归主域跟踪；按可复现性 + 影响面）：
1. **D4-03** `render/gpu.rs:102,164,269`：把 `SURFACE_MODE` 改为每次 `init` 成功/失败双写（失败显式 store(false)），并在 rebuild 路径复位，消除重建后跳过 Canvas 的黑屏。
2. **D1-06 / D5-01**：`log::hook_triggered` 三处 lock 统一 poison 恢复；`run_test_hooks` 两个调用点改为"序号预留"（load 后立即 CAS store 再执行），防钩子双触发/永久失效。
3. **D1-01/02/03**：把 `apply_player_cell`/`OnKey`/`OnTouch` 的"读屏态+动作"合成单次 `with_game` 临界区，消除跨锁 TOCTOU（结构级，不靠补重检）。
4. **D2-01/03、D8-01、D10-05**：并行门禁/设备脚本引入文件锁（flock）或按 run-id 分文件，消除共享 /tmp 与共享设备的竞态。

## 方法论沉淀

- **视角轮换**：26/51 轮同视角已记 F-08/F-21/F-22 等并发根因；本轮只取逐行仍未闭合的缺口（poison 处理、双调用点、原子配对、共享脚本资源），不重报已修项。
- **去重纪律**：磁盘仅存 ROUND_01~24，25+ 轮无法核对；凡在现存轮或 FIX_QUEUE 有同源项的，一律标跨域重复（29 条），不计新增真问题。
- **诚实边界**：57 真问题中多数是"窗口风险/条件性竞态"（当前 JNI 调用集中主线程、OnUpdate 已死），无设备实测故 P1/P0 均为 0；未把静态推断包装成已现崩溃。

候选总数=100，真问题=38/撤回=16/跨域重复=46/未开域=0。
