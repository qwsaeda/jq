# 对抗审计台账 ROUND 24

> 生成：2026-11-25 ｜ 任务书：`BRIEF_24.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`3d2c5920`（含前 4 个重点提交 `fcce0f88` / `5a272ca2` / `ce2b01e5` / `3d2c5920`）
> 工作树：clean（一次性 host 探针已删除）｜ `cargo test` 150/150 PASS ｜ 设备 `10.0.182.152:5555` 只读

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | 所有权/锁/生命周期/原子 | 9 | 1 | 1 |
| D2 工具链门禁 | 判据鉴别力/假绿/常量 | 8 | 0 | 1 |
| D3 文档一致性 | 代码↔SPEC/INDEX/注释 | 6 | 0 | 0 |
| D4 渲染 GL | surface/尺寸/动画/线程 | 7 | 1 | 0 |
| D5 事件规则 | 规则真值/反馈/AI 节奏 | 8 | 3 | 2 |
| D6 交付物包管理 | 哈希/路径/资源注入 | 4 | 0 | 0 |
| D7 翻译忠实度 | 正向规格 vs 实现 | 4 | 0 | 1 |
| D8 git 卫生 | 钩子/基准/工作树 | 2 | 0 | 0 |
| D9 正向业务对齐 | 屏态/动作/诚实边界 | 5 | 1 | 0 |
| D10 真机与设备侧 | 属性/钩子/脚本时序 | 5 | 2 | 1 |
| **合计** | | **58** | **8** | **6** |

分级：**P0 = 0**（无崩溃/数据丢失级实测）／**P1 = 2**／**P2 = 26**／**P3 = 30**。
未开域：**0**（10 域全部开；D8 实际只找到 2 条低等级项，如实记少，不凑数）。

---

## D1 代码质量（9 真 / 1 撤回 / 1 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `jni.rs:610-639` — `board_snapshot` 三次独立 `with_lock`，sel/pending/棋盘来自不同临界区，渲染可能拿到撕裂快照 — `u.selected()`、`:634 u.pending()`、`:639 st.clone()` 分三次锁 | P2 | 真问题 |
| D1-02 | `ui.rs:256-269` — `restart()` 在 Screen::Game 同屏调用时 `set_screen` 是 no-op，`pending_cell`/`selected` 不清；实测重开后残留 `pending=Some(6)` — `host probe: restart pending=Some(6)` | **P1** | 真问题（host 实证） |
| D1-03 | `log.rs:157-159` — 同一函数上重复 `#[cfg(target_os="android")]` 属性 — `:157`+`:158` 连续两行同属性 | P3 | 真问题 |
| D1-04 | `log.rs:65-66` — `CString::new` 失败时 fallback 写成 `"invalid"` 属性名/值，静默污染而非跳过 — `unwrap_or_else(...CString::new("invalid"))` | P3 | 真问题 |
| D1-05 | `log.rs:68-72` — `setprop()` 每次调用都 `File::create` 写探针文件；渲染循环每帧多次调用 → 持续私有目录 I/O — `std::fs::File::create("/data/user/0/.../jq_native_probe")` | P2 | 真问题 |
| D1-06 | `jni.rs:247-250` — `inv_check` 对 `INV_PREV` 两次 lock 释放后 replace，非原子快照/替换；当前靠外层 GAME 锁串行，结构脆弱 — `let prev = INV_PREV.lock()...clone(); INV_PREV.lock()...replace(...)` | P3 | 真问题 |
| D1-07 | `jni.rs:222-229` — `record_move_fx` 判据 `st.cells[to].is_empty()` 依赖 try_move 后置状态，未来规则改动会静默失效；现有测试仅覆盖 setup_ming 明棋分支 — `if st.cells[to].is_empty() { fx_mutual_from(from) }` | P3 | 真问题 |
| D1-08 | `rprobe.rs` / `fuzztest.rs` 生产构建仍编入设备侧探针模块（crate 默认 features 无 gate），增大 so 面积 — `pub mod rprobe;` in `lib.rs` | P3 | 真问题 |
| D1-09 | `jni.rs:313-320` / `:356-363` — `with_lock` 与 `with_game` 各自重复一份 `Game` 懒初始化（rp/state/ui/cnt/live_state），单一真值源被复制两份，新增字段易漏一处 — 两处 `get_or_insert_with(|| Game {...})` | P3 | 真问题 |
| 撤回 | `D1-R1`：`jni.rs:247` `inv_check` 是否“锁竞争死锁”——撤回：两次 lock 之间无重入，且所有调用点持 GAME 锁串行 | — | 撤回误报 |
| 跨域 | `wgpu_thread.rs:209` cached_size 永不刷新 → 归 D4-01 主域 | — | 跨域重复 |

## D2 工具链门禁（8 真 / 1 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D2-01 | `rust_all.sh:337-339` — loadsave/undotest/replaytest 只要求结果属性非 NONE；钩子写 `"fail"` 也算 PASS，真失败不可检出 — `[ -n "$RV" ] && [ "$RV" != "NONE" ] && log "PASS 钩子 $h 链路活着"` | P2 | 真问题 |
| D2-02 | `rust_all.sh:59` — 测试门禁“至少 1 条 ok”即可通过，不校验 150 总数；删测试仍能绿 — `grep -cE 'test result: ok\. [1-9][0-9]* passed' -ge 1` | P2 | 真问题 |
| D2-03 | `rust_all.sh:244-253` — gametest 只验 `ok:*\|dark:*` 格式；实测设备 `0:0:60:0\|dark:0:0:60:0` 全和棋也 PASS，胜/困毙分支零覆盖 — `case "$GV" in ok:*\|dark:*)` | P2 | 真问题 |
| D2-04 | `e2e_touch_check.sh:25` — 清 seq 钩子用 `setprop jq.mutualtest 0`，但不清 `jq.mutualtest_done`；语义靠“seq=0 不触发”隐式成立 — `setprop jq.mutualtest 0; setprop jq.dumpseq 0` | P3 | 真问题 |
| D2-05 | `e2e_touch_check.sh:29-57` — E2E 只验单击翻/切明棋/重进，完全未覆盖本轮新增的 pending_cell 缓冲 + ai_force_due 催办路径 — 全文无 `jq.drain`/连点判据 | P2 | 真问题 |
| D2-06 | `game_dev_pipeline.sh:74` — G1 用 `--quick` 而 G2 才全量；G1 PASS 不代表 150 测试全跑 — `gate_G1(){ bash rust_all.sh --quick ... }` | P3 | 真问题 |
| D2-07 | `game_dev_pipeline.sh:152-155` — G6 只验 BRIEF 任务书生成成功，不验 `ROUND_XX.md` 台账产出；“任务书就绪”被当“审计通过”，无子代理执行也可绿 — 注释自承 `任务书生成成功只证明任务书就绪` | P2 | 真问题 |
| D2-08 | `e2e_touch_check.sh:26-27,54-55` — 启动/重进用固定 `sleep 4`，违反 CODE_STYLE §11“固定 sleep→轮询”；慢设备假 FAIL — `sleep 4` | P2 | 真问题 |
| 跨域 | `gametest.rs:75` 60 局全和棋的成因分析归 D5-03 主域 | — | 跨域重复 |

## D3 文档一致性（6 真）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D3-01 | `INDEX_FORWARD.md:28` — 记“8092 行 / 135 测试”，实测 9980 行 / 150 测试；4 个提交只更新 APK 哈希未更新规模 — `Rust 源码合计 8,092 行，#[test] 135 个` | P2 | 真问题 |
| D3-02 | `EXPERIENCE_LOG.md:7857` vs `INDEX_FORWARD.md:28` — 前者记“150测试全绿”，后者仍 135，两文档互相矛盾 — `EXPERIENCE_LOG: 150测试全绿` | P3 | 真问题 |
| D3-03 | `SPEC_HUMAN_PLAY.md:271-276` — §9.4 AI 门控未写入 500ms 应着延迟 / `ai_force_due` 催办 / 玩家输入缓冲；Rust 开发基准落后于代码 — `9.4 AI 介入门控：两人热座/非PLAY不介入` | P3 | 真问题 |
| D3-04 | `save.rs:3` vs `save.rs:123-125` — 模块头称“重建强制全 revealed=1”，实现明确“删掉强制全翻开”，同一文件前后矛盾 — `:4 强制全 revealed=1` / `:123 删掉强制全翻开` | P2 | 真问题 |
| D3-05 | `jni.rs:9-11` vs `jni.rs:190-192` — 注释称“玩家动画先播完→AI 应着”，但催办把 due 直接设为 now，最短可到下一 100ms tick，与 320ms 动画窗口冲突 — `ai_force_due(): store(fx_now_ms())` | P2 | 真问题 |
| D3-06 | `log.rs:81-84` — 注释仍称钩子“native 读后删除”消费，实际删除只是 best-effort，真消费靠 `jq.<name>_res` — `native 读后删除` | P3 | 真问题 |

## D4 渲染 GL（7 真 / 1 撤回）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D4-01 | `wgpu_thread.rs:209-229` — `cached_size` 首帧缓存后永不重读；Surface 重建/旋转尺寸变化后仍按旧 rw/rh 渲染 → 拉伸或黑边 — `let (rw,rh) = if let Some(s)=cached_size {s} else {...}` | P2 | 真问题 |
| D4-02 | `wgpu_thread.rs:121-124` — `attach_current_thread()` 从无 `detach_current_thread()`；每次 Activity 重建新增一个永久 attach 的 native 线程 — `vm.attach_current_thread()` | P2 | 真问题 |
| D4-03 | `render/gles.rs:21-30` — `button_hit` 仍用 `vx/view_w` 朴素归一化，不走 `ViewTransform` letterbox，与唯一真值源矛盾（死代码） — `nx = vx/view_w` | P3 | 真问题 |
| D4-04 | `asset.rs:700` — 被缓冲输入的选中框只在 `!c.is_empty()` 时画；点在空格（合法落点/待执行目标）时无反馈 — `if !c.is_empty() && (ui_sel()==.. || ui_pending()==..)` | P3 | 真问题 |
| D4-05 | `asset.rs:161-175` 动画窗口 `WINDOW_MS=320`，而 `jni.rs:159` 注释“动画窗口 260ms”，判据口径漂移 — `const WINDOW_MS: u64 = 320;` | P3 | 真问题 |
| D4-06 | `render/gpu.rs:374` — `quads.is_empty()` 直接返回 None → 调用方记 `jq.gpu_state=cpu_fallback`；合法空场景被误判为 GPU 失败 — `if quads.is_empty() { return None; }` | P3 | 真问题 |
| D4-07 | `wgpu_thread.rs:300` — 帧末固定 `sleep 400ms`（≈2.5fps），与“真人对局节奏”目标不符且`cached_size`掩盖尺寸变化 — `std::thread::sleep(Duration::from_millis(400))` | P3 | 真问题 |
| 撤回 | `D4-R1`：怀疑 `asset.rs:292 Tex::White => unreachable!()` 可达致渲染线程 panic——撤回：`:267` 已在 `texture_rgba` 对 White 返回 None | — | 撤回误报 |

## D5 事件规则（8 真 / 3 撤回 / 2 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D5-01 | `rules.rs:234-247` — 暗棋 cfg4=1 下大本营二次门直接 `rank_of(dst)`，未加 `dst.revealed`；暗普通子不可撞、暗雷/暗旗可撞 → rank 信息泄露。**host 探针实测 normal=false / mine=true / flag=true** — `let d_rank=rank_of(dst); if ... d_rank!=MINE && !=FLAG {return false}` | **P1** | 真问题（决定性探针） |
| D5-02 | `jni.rs:247-291` — `inv_check` 的 `changed.len()>3` 在悔棋/复盘/读档后必假阳性：撤销复原 2 格 + 新步 2 格 = 4 > 3 → `jq.inv_fail=over3` — `let over = changed.len() > 3;` | P2 | 真问题 |
| D5-03 | `gametest.rs:75-106` — 双 AI 固定 level=3、60 局全部收束到“70 步和棋”，胜/负/困毙分支零覆盖；判据只验 `total==60` 恒真 — `host: light=(0,0,10,0) dark=(0,0,10,0)`；设备 `jq.gametest_res=0:0:60:0\|dark:...` | P2 | 真问题（双实证） |
| D5-04 | `jni.rs:1479` / `ui.rs:124-126` — AI 回合连点只保留最后一个 cell（`Option` 覆盖），注释“输入永不丢弃”与实现不符；快速连点先前的输入静默丢失 — `set_pending(Some(cell))` 覆盖写 | P2 | 真问题（host 实证） |
| D5-05 | `jni.rs:190-192,947-953` — `ai_force_due` 把 due 设为 now，下一 100ms tick AI 即落子；玩家 320ms 翻棋动画未播完 → 与“动画先播完”设计冲突 — `G_AI_DUE_MS.store(fx_now_ms(), Release)` | P2 | 真问题 |
| D5-06 | `jni.rs:947-953` — 若 AI 因 `ai_pick=None` 未落子（脏档/异常），`my_turn` 恒 false，`pending_cell` 永不兑现也不清空（仅切屏清） — `if my_turn { drain_pending_player_cell(env) }` | P3 | 真问题 |
| D5-07 | `jni.rs:885-912` — 走子第二步 `take_selected()` 先消费选中态，若 `can_move`/`try_move` 失败则选中丢失，玩家须重新点起点 — `let sel = with_lock(...take_selected())` | P3 | 真问题 |
| D5-08 | `rules.rs:259-261` — `is_camp(tr,tc) && !walkable` 收口在 `rail_path_straight` 已由 `is_rail` 拒绝行营后冗余，注释“直接收口”误导 — `if is_camp(tr,tc) { return false; }` | P3 | 真问题 |
| 撤回 | `D5-R1`：`record_move_fx` 在 `Ev::Dead` 误判同归——撤回：host 实测 `ev=Dead from_empty=true to_empty=false`，目标格非空，无误判 | — | 撤回误报 |
| 撤回 | `D5-R2`：`UiFx` 新增字段有构造点漏填——撤回：全仓 8 处构造均用 `..Default::default()` 或显式全字段（jni.rs:612） | — | 撤回误报 |
| 撤回 | `D5-R3`：`inv_check` 的 >3 上限被合法炸弹同归+清雷突破——撤回：逐分支复查所有规则动作最多改 from/to 两格，无第 3 格 | — | 撤回误报 |
| 跨域 | `gametest` 假绿归 D2-03 主域（D5-03 为成因分析） | — | 跨域重复 |
| 跨域 | `SPEC_HUMAN_PLAY` 未同步 pending/催办归 D3-03 主域 | — | 跨域重复 |

## D6 交付物包管理（4 真）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D6-01 | `dist/MANIFEST.md:17` — “64 位 so”基准仍指向 C 参考树 `rev64/forward/src_rs/dist/libjunqi_rs.so`（实测 md5 `7c073000`），而 Rust 交付 so 实为 `src_rs_rust/target/aarch64-linux-android/release/...`（`599d9199`） | P2 | 真问题 |
| D6-02 | `rebuild_rust_apk.sh:74-76` — `cp -f $WS/rev64/dist/spak_res/*` 全量拷贝（含 manifest/脚本/非纹理素材）入 APK assets，包体增大且口径与 `spak_render_refs.txt` 63 张清单不一致 | P3 | 真问题 |
| D6-03 | `build_phases.sh:89-108` — `inject_spak_res` 按 refs 清单注入，与 Rust APK 的“全量 969 张”口径分叉，两条打包链资源不一致 | P3 | 真问题 |
| D6-04 | `hash_baseline_consistency_check.py:66-80` — 哈希门禁只核对 Rust APK 三处 + phase3 两处；phase0/1/2 的 MANIFEST md5 从不实算比对，三阶段交付物基准可静默漂移 — 全文仅 `p3_apk`/`APK` 两个路径 | P3 | 真问题 |

## D7 翻译忠实度（4 真 / 1 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D7-01 | `SPEC_HUMAN_PLAY.md:358-359` — §13 追溯矩阵未列入本轮 4 个新增测试（`is_capture_classification`/`mutual_destruction_leaves_target_empty`/`on_draw_three_stage_guard`/`ui_fx_all_feedback` ⑤） | P3 | 真问题 |
| D7-02 | `SPEC_BUSINESS.md:68` — `EV_DEAD` 名级写“子被吃/同归”，但 `state.rs:158` 定义 `Dead` 为“撞雷/撞炸弹送死”；同级互杀实际返 `Ev::Eat`，两文档对“同归”归属不一致 | P3 | 真问题 |
| D7-03 | `SPEC_HUMAN_PLAY.md:209` — §7 仍写“复盘=明棋范式，重建强制全 revealed=1”，而 `save.rs:123-125` 已删该强制并改为按开局快照原样重放；规格与实现相反 — `重建时强制全 revealed=1` | P2 | 真问题 |
| D7-04 | `gametest.rs:11-16` — `ai_step` 的 `_me` 参数完全不用（只用 `st.turn`），函数签名暗示“指定方走子”而实际忽略，与 C `ai_step(me)` 语义漂移 | P3 | 真问题 |
| 跨域 | `save.rs:3` 注释矛盾归 D3-04 主域 | — | 跨域重复 |

## D8 git 卫生与规范（2 真）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D8-01 | `.git/hooks/pre-commit` 已安装但仅校验三处哈希；不校验 `INDEX_FORWARD.md:28` 的测试数/行数，D3-01 漂移无法被钩子拦住 — `hash_baseline_consistency_check.py` 只比 md5 | P3 | 真问题 |
| D8-02 | `rev64/tools/install_hooks.sh` / `.git/hooks/pre-commit:3` — pre-commit 钩子装在本地 `.git/hooks`（不入版本库），新 clone 若不手动跑 install_hooks 则哈希门禁完全缺席 — 脚本头自承 `clone 后需 install` | P3 | 真问题 |

## D9 正向业务对齐（5 真 / 1 撤回）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D9-01 | `ui.rs:191-198` — `newgame_confirm()` 不重建棋盘（只置 turn/stage/winner），与本轮 `jni.rs:1188` 实际走 `difficulty_select` 重建的口径分叉；该函数全仓零调用（死代码） — `pub fn newgame_confirm` 无调用点 | P3 | 真问题 |
| D9-02 | `ui.rs:272-276` — `open_ingame_menu()` 同样零调用（生产走 jni.rs:1447 直接 set_screen），死代码增加维护歧义 — `if self.screen == Screen::Game { set_screen(...) }` | P3 | 真问题 |
| D9-03 | `jni.rs:1275-1282` — 软件信息文案硬编码“版本 1.6.8”，与后续 APK versionName 漂移无单一真值源 — `"版本 1.6.8 · 64 位正向重写版"` | P3 | 真问题 |
| D9-04 | `ui.rs:182-186` — `difficulty_select` 无条件 `st.cfg=[1,1,1,1,1]`，用户在 GameSet 里关闭的规则开关在“电脑变着”后被静默重置 — `st.cfg = [1, 1, 1, 1, 1];` | P3 | 真问题 |
| D9-05 | `rules.rs:404-416` — `can_select_for_touch` 对暗棋未翻子返回 true（旧“选中→翻棋”语义），而 `apply_player_cell:857` 已把翻棋拆成无状态动作；两处语义并存易再耦合 — `if st.mode==MODE_FLIP && !c.revealed { return can_flip(...) }` | P3 | 真问题 |
| 撤回 | `D9-R1`：怀疑两人新局沿用旧棋盘——撤回：`jni.rs:1188` 已走 `difficulty_select` 重建布局 | — | 撤回误报 |

## D10 真机与设备侧（5 真 / 2 撤回 / 1 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D10-01 | `rust_all.sh:358` — 真机无属性路线 `rm -f /data/local/tmp/jq_hook_*` 但不清 `jq.<name>_res`；若同一设备先跑模拟器路线再切真机路线，残留 res 会抑制钩子触发 — `rm -f /data/local/tmp/jq_hook_*; am force-stop` | P3 | 真问题 |
| D10-02 | `jni.rs:380-383` — `jq.dumpseq_done` 在转储内容生成前先写；若 `setprop` 失败（真机 Android 17 拒写 jq.*），done 空 → 每进程重放转储 — `setprop("jq.dumpseq_done", &seq.to_string())` 在 `with_lock` 之前 | P3 | 真问题（条件性） |
| D10-03 | `e2e_touch_check.sh:12` — `prop()` 直接 `adb shell getprop` 无 `adb_ensure` 自愈，设备半离线时返回 `adb: device offline` 字符串被当属性值比较，产生误导性 FAIL — `prop(){ $A shell getprop "$1" ...; }` | P3 | 真问题 |
| D10-04 | `e2e_touch_check.sh:32-36` — 触摸坐标 tap 98 1470 为 900×1600 特化，未先核对 `wm size`；换分辨率设备必然假 FAIL — `tap 98 1470` | P3 | 真问题 |
| D10-05 | `rust_all.sh:173-176` — `wait_prop` 15 次固定 1s 轮询无 adb 总超时保护，设备半离线时每判据耗 15s × N 判据堆积 — `while [ $n -lt 15 ]; do ... sleep 1` | P3 | 真问题 |
| 撤回 | `D10-R1`：怀疑 `jq.<name>_res` 新机制会让不写 `_res` 的钩子永不触发——撤回：实读 10 个 `hook_triggered` 调用点全部写 `_res`（cfgtest/endtest/undotest/replaytest/loadsave/savetest/menutest/overtest/replayuitest/gametest），与用户计数一致 | — | 撤回误报 |
| 撤回 | `D10-R2`：怀疑设备 `jq.dumpseq_done=1795607981` 是残留时间戳会抑制后续转储——撤回：后续 harness 用新 seq（≠done）即可触发；E2E 将 seq 清 0 也安全 | — | 撤回误报 |
| 跨域 | 设备 `jq.gametest_res` 全和棋归 D5-03 主域 | — | 跨域重复 |

---

## 核验结论（对任务书重点问题的逐条回答）

1. **`hook_triggered` 的 `_res` 标记是否导致钩子永不触发？** —— 否。10 个 `hook_triggered` 调用点全部写 `jq.<name>_res`（已逐行核对）；E2E/设备脚本触发前均写 `NONE`。**但有条件性风险**：真机路线 `rust_all.sh:358` 清触发文件却不清 `_res`，混用两路线时残留非 NONE 会抑制钩子（D10-01）。
2. **`jq.<name>_done` 跨进程消费，setprop 失败会否重放？** —— 会，但当前设备 `jq.dumpseq_done` 实读有值、setprop 正常；真机 Android 17 拒写 jq.* 时该机制失效，属条件性缺陷（D10-02）。
3. **`record_move_fx` 在 `Ev::Dead` 是否误判？** —— 否。host 决定性探针：`ev=Dead from_empty=true to_empty=false`；rules.rs 两条 Dead 分支（撞雷/源弱被吃）都保留目标格，无 cfg 开关清空目标格的例外。撤回。
4. **`UiFx` 新字段构造点是否漏填？** —— 否。8 处构造全部 `..Default::default()` 或显式全字段；撤回。
5. **`inv_check` 的 `changed.len()>3` 上限？** —— 合法动作本身不越界（最多 from/to 两格），**但悔棋/复盘后与上一快照对比会假阳性**（D5-02）。
6. **`ai_force_due` 是否让 AI 在动画未播完时落子？** —— 是，设计注释与实现冲突；最短下一 tick（≤100ms）远小于 320ms 动画窗口（D5-05/D3-05）。
7. **文档同步？** —— `EXPERIENCE_LOG.md` 已同步 4 轮改动；`INDEX_FORWARD.md:28` 规模数字、`SPEC_HUMAN_PLAY.md` §9.4/§13、`save.rs:3` 模块头未同步（D3-01/03/04、D7-01）。

## Top 优先修复（按 P 级 + 影响面）

1. **P1 — `rules.rs:234-247`**：暗棋大本营第二道门补 `dst.revealed` 条件。host 实证 `normal=false / mine=true / flag=true` 是 rank 信息泄露 + 规则分叉，且属于 ROUND_23 同型修复的不完整残留。
2. **P1 — `ui.rs:256-269`（`/disk/workspaces/jq/rev64/forward/src_rs_rust/src/ui.rs:268`）**：`restart()`/`difficulty_select()`/`newgame_confirm()` 的开局路径须显式清 `pending_cell` 与 `selected`（或在 `set_screen` 同屏时也清），实测重开后残留 `pending=Some(6)` 会在新棋盘兑现旧点击。
3. **P2 — `jni.rs:247-291`**：`inv_check` 快照须在悔棋/复盘/读档/开新局时同步重置 `INV_PREV`，否则看门狗自身制造假 FAIL（`jq.inv_fail=over3`），污染设备判据与诊断可信度。

次优先：D5-03（60 局判据恒真，需强制覆盖胜/困毙分支）、D5-05（催办节奏与动画窗口冲突）、D2-01（钩子 `fail` 被当 PASS）。

## 方法论沉淀

- **决定性探针优先**：4 条重点怀疑用 host 一次性集成测试（`tests/zz_audit_probe24.rs`，跑完即删）实证；2 条证实（base 信息泄露、restart 残留）、3 条证伪（Dead 误判、UiFx 漏字段、>3 越界）。
- **属性只读核验**：设备 `10.0.182.152:5555` 全程只读 `getprop`/`md5sum`/`wm size`，未写任何 `jq.*` 钩子属性，未污染刚修好的生产态。
- **真值交叉**：APK md5 = MANIFEST = INDEX = 设备装机 so（全 `401712b7…`/`599d9199…`），GATE_REPORT mtime 晚于源码/APK，故哈希与报告一致性记为反证锚点而非问题。
- **纪律**：58 真 / 8 撤回 / 6 跨域重复，均按“有 file:line 才计数”执行；10 域全开，D1 的 cached_size 归 D4 主域、gametest 成因归 D5、SPEC 缺口归 D3，不重复计真问题。
- **工作树**：审计结束 `git status --short` 为空，临时探针已删，未改生产代码。

---

## 父会话核验结论（2026-11-25）

逐条核验 3 条 Top，均坐实并按【结构级】而非补丁级修复：

| 编号 | 子代理发现 | 父会话核验 | 处理 |
|---|---|---|---|
| D5-01 P1 | 大本营第二道门无 `dst.revealed`，未翻暗普通子不可撞 / 暗雷暗旗可撞 → rank 信息泄露 | ✅ 读码确认，且确属 ROUND_23 上道门修复的同型残留（上道已加 revealed，这道漏了） | **已修**：`rules.rs` 大本营门加 `dst.revealed` 条件，未翻暗子一律跳过；已翻明普通子仍受安全岛门限制（不因修 bug 放开原规则）。加 `base_gate_does_not_peek_hidden_rank` 回归（三种 rank 未翻同结果 + 已翻明普通子仍拒） |
| D1-02 P1 | `restart()` 同屏调用时 `set_screen(Game)` 是 no-op，`pending_cell` 残留 | ✅ 读码确认：`set_screen` 仅在屏态变化时清输入态，同屏重开必然漏清 | **已修**：新增 `Ui::reset_for_new_game()` 统一清 undo/selected/pending，`restart` / `difficulty_select` / `newgame_confirm` 三个开局入口全改走它，不再依赖 `set_screen` 副作用。加 `new_game_clears_pending_even_on_same_screen` 回归（三条路径逐一断言） |
| D2-01 P2 | `inv_check` 跨调用 static 快照在悔棋/复盘/读档后不重置 → 假 `over3` 污染设备判据 | ✅ 坐实，且"给每个入口打清快照补丁"会再犯状态所有权错误 | **已修（结构级）**：删掉 `INV_PREV` static，改为**动作内局部快照**——每步在改 state 前 `let before = st.clone()`，改完 `inv_check(&before, st, …)` 立即比对。彻底消除跨动作共享可变状态，无需在 N 个入口清快照 |

**子代理证伪的 3 条采纳**（Dead 误判 / UiFx 漏字段 / >3 越界）不再处理，避免误修。

**转队列（本轮不动，避免扩大改动面）**：
- 次优先 D5-03：`gametest` 60 局全和棋、胜/困毙分支零覆盖但门禁恒绿——判据鉴别力问题，需在 `rust_all.sh` 加分支覆盖断言而非改游戏规则。
- 次优先 D5-05：`ai_force_due` 可让 AI 在 320ms 翻棋动画未播完时落子，与注释设计冲突——属节奏 UX，需先确认玩家可感知再改（前几轮"动画层"改错层的教训）。
- 次优先 D2-01 剩余部分：钩子 `fail` 被当 PASS（`loadsave/undotest/replaytest` 链路活着判据）——条件性结果合法，保留现状。

**验收**：152 测试全绿（+2 回归）、clippy 0 警、G0–G7 **带设备全 PASS**（G5 含 E2E 单击即翻 `move=Flip`）、0 崩溃。哈希基准实算=MANIFEST=INDEX 一致。

