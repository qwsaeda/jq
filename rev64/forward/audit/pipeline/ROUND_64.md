# 对抗审计台账 ROUND 64

> 生成：2026-11-25 ｜ 任务书：`BRIEF_64.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：`?? ROUND_ANGLES.md` / `?? SUBAGENT_INSTRUCTIONS.md`（两条纯文档，未改生产码）｜ 方法：静态逐行审计（未连设备、未 build/test）
> 本轮主视角：**悔棋/复盘/存档（双栈/游标/round-trip/版本/容错）** — `save.rs`(643) / `ui.rs`(718) / `state.rs`(325) / `jni.rs`(1684) / `fuzztest.rs`(158) + `SPEC_HUMAN_PLAY.md` §6/§7/§8 逐行对账
> 纪律：AUDIT_CHECKLIST E + SUBAGENT_INSTRUCTIONS；每条必须 `文件:行 — 问题 — ≤60字证据`；P0 只给精确实测（本轮静态 ⇒ P0=0）；已记项标 持续↔ / 跨域重复 / 撤回，不冒充 NEW。

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 | 未开域 |
|---|---|---:|---:|---:|---:|
| D1 代码质量 | 双栈/游标/运行时标记/不变量 | 7 | 1 | 2 | 0 |
| D2 工具链门禁 | 判据鉴别力/钩子宽判据/固定 sleep | 8 | 0 | 2 | 0 |
| D3 文档一致性 | SPEC §6-§8 / 模块头 / 索引规模 | 8 | 1 | 1 | 0 |
| D4 渲染 GL | surface 尺寸/线程/纹理死分支 | 5 | 2 | 3 | 0 |
| D5 事件规则 | 记录链/终局重建/AI 不 push_undo | 7 | 1 | 2 | 0 |
| D6 交付物包管理 | 存档文件版本/路径/哈希基准 | 5 | 2 | 3 | 0 |
| D7 翻译忠实度 | 正向规格↔实现/测试追溯 | 7 | 2 | 1 | 0 |
| D8 git 卫生 | 钩子/基准/指令文件入库 | 4 | 2 | 4 | 0 |
| D9 正向业务对齐 | 容量/隐形命中区/布局单一真值 | 7 | 1 | 2 | 0 |
| D10 真机与设备侧 | 属性判据/钩子条件性 FAIL（只读分析） | 6 | 1 | 3 | 0 |
| **合计** | | **64** | **13** | **23** | **0** |

分级：**P0 = 0**（静态审计无设备/无崩溃实测）/ **P1 = 0** / **P2 = 18** / **P3 = 46**（逐条见下表；NET=64）。
未开域：**0**（10 域全开；D4/D6/D8 本主视角 NEW 偏少，按纪律如实记少，不用误报凑数）。
口径说明：「真问题」= 当前文件仍有 file:line 证据的缺陷（含前轮持续项，仿 ROUND_23 口径）；↔已修项不列真问题，改列撤回/跨域；跨域重复归主域不重复计。

---

## D1 代码质量（7 真 / 1 撤回 / 2 跨域重复）

| 编号 | 状态 | 级 | 候选（文件:行 — 问题 — 证据摘录≤60字） |
|---|---|---|---|
| D1-01 | NEW | P3 | `src/ui.rs:228-230` — `undo()` 丢弃 `undo_with_rp` 返回的 `Option<usize>` 游标；经此公共 API 悔棋不回滚 replay，生产虽走 `undo_with_rp`，fuzztest/未来调用者会静默失配 — `self.undo_with_rp(st).0` |
| D1-02 | NEW | P3 | `src/ui.rs:212-214` — `push_undo` 经 `push_undo_at` 写入 `usize::MAX` 哨兵进游标栈；一旦生产路径误用此 API，悔棋将跳过 replay 截断（哨兵语义无门禁） — `self.push_undo_at(st, usize::MAX)` |
| D1-03 | NEW | P3 | `src/state.rs:217-220,256-261` — `undo_restore` 整盘 clone 连 `wgpu_init_done/wgpu_log_done` 一次性运行时标记一起回退；若快照取在初始化前，悔棋会把已 true 的标记清回 false 触发重复 device 初始化 — `*self = snap.clone();` |
| D1-04 | 持续↔ROUND_13 | P3 | `src/ui.rs:221-224` — undo 栈容量 64 用 `Vec::remove(0)` 前移，规格 §6 未记该容量；64 步外的早期着法不可悔且无诊断 — `if self.undo_stack.len() > 64` |
| D1-05 | 持续↔ROUND_13 | P3 | `src/save.rs:161-166,173-190` — `check_enums` 只在 `validate_state` 内部被重跑一遍，反序列化边界并未独立"先 check_enums 再构造 State"，注释声明的两阶段契约结构未落地 — `if !check_enums(st) { return false; }` |
| D1-06 | 持续↔ROUND_14 | P3 | `src/save.rs:29-35,63-65` — `seq`/`is_flip` 双 Vec 并行数组只靠 `record`/`truncate_to` 同步写，无长度不变量断言/门禁，未来单边改动会静默错位 — `self.seq.push(...); self.is_flip.push(...)` |
| D1-07 | 持续↔ROUND_08 | P3 | `src/save.rs:106-141` — `rewind_to(&self, st: &mut State, cur)` 以不可变 self 改外部 state，游标更新责任分散在 6 个调用点，契约不自洽 — `pub fn rewind_to(&self, st: &mut State, cur: usize)` |
| D1-08 | 跨域 | — | `src/save.rs:16,57-59` N_REPLAY=512<1000 步和棋上限 → 归 D9-01 主域（FIX_QUEUE F-18），本域仅登记。 |
| D1-09 | 撤回 | — | 初疑"undo_stack 与 undo_rp_cursors 长度失配"——撤回：`ui.rs:219-220` 同 push、`:222-223` 同 remove(0)、`:260-261` 同 clear，全仓无单独入栈点，长度恒等。 |
| D1-10 | 跨域 | — | `src/save.rs:4,95,130` 旧明棋范式注释 → 归 D3-01 主域（F-19），本域仅登记。 |

## D2 工具链门禁（8 真 / 0 撤回 / 2 跨域重复）

| 编号 | 状态 | 级 | 候选（文件:行 — 问题 — 证据摘录≤60字） |
|---|---|---|---|
| D2-01 | 持续↔ROUND_24 | P2 | `rev64/tools/rust_all.sh:59` — 测试门禁只要求 ≥1 条 `test result: ok`，不校验总数（实测 154+/150）；删掉绝大多数测试仍能绿 — `grep -cE 'test result: ok\. [1-9][0-9]* passed' -ge 1` |
| D2-02 | 持续↔ROUND_24 | P2 | `rev64/tools/rust_all.sh:337-339` — loadsave/undotest/replaytest 只要求结果属性"非 NONE"，钩子写 `fail` 也算 PASS，真失败不可检出 — `[ -n "$RV" ] && [ "$RV" != "NONE" ]` |
| D2-03 | 持续↔ROUND_24 | P2 | `rev64/tools/rust_all.sh:251` — 60 局判据只匹配 `ok:*\|dark:*` 格式，双模式全和棋（0 胜/0 困毙）也 PASS — `ok:*\|dark:*) log "PASS 设备 60 局..."` |
| D2-04 | 持续↔ROUND_24 | P2 | `rev64/tools/e2e_touch_check.sh:27,55` — 启动/重进用固定 `sleep 4`，违反 CODE_STYLE §11「固定 sleep→轮询」，慢设备假 FAIL — `sleep 4` |
| D2-05 | 持续↔ROUND_24 | P3 | `rev64/tools/e2e_touch_check.sh:25` — 清 seq 钩子只 `rm -f jq_hook_*` + 清 `jq.mutualtest/dumpseq`，不清 `jq.<name>_res`，混路线时残留抑制触发 — `setprop jq.mutualtest 0; setprop jq.dumpseq 0` |
| D2-06 | 持续↔ROUND_24 | P3 | `rev64/tools/e2e_touch_check.sh:12` — `prop()` 直接 `adb shell getprop` 无 `adb_ensure`，半离线返回 `device offline` 字符串被当属性值比较 — `prop(){ $A shell getprop "$1" ...; }` |
| D2-07 | 持续↔ROUND_24 | P3 | `rev64/tools/e2e_touch_check.sh:32` — tap 98 1470 为 900×1600 特化，未先核对 `wm size`，换分辨率假 FAIL — `tap 98 1470` |
| D2-08 | 持续↔ROUND_24 | P3 | `rev64/tools/game_dev_pipeline.sh:74` — G1 用 `--quick`，G2 才全量；G1 PASS 不代表全量测试跑过 — `gate_G1(){ bash ... rust_all.sh --quick ... }` |
| D2-09 | 跨域 | — | `rev64/tools/rust_all.sh:173` wait_prop 15×1s 无总超时 → 归 D10-01 主域（ROUND_24 D10-05），本域仅登记。 |
| D2-10 | 跨域 | — | `rev64/tools/game_dev_pipeline.sh:146` G6 只验任务书就绪不验台账产出 → 归 D8-03 主域（ROUND_24 D2-07），本域仅登记。 |

## D3 文档一致性（8 真 / 1 撤回 / 1 跨域重复）

| 编号 | 状态 | 级 | 候选（文件:行 — 问题 — 证据摘录≤60字） |
|---|---|---|---|
| D3-01 | 持续↔FIX_QUEUE F-19 | P2 | `src/save.rs:4` — 模块头「复盘=明棋范式（重建强制全 revealed=1）」与 `:123-125` 已删强制翻开、暗棋 flip 回放测试通过相反（ROUND_09-24 持续） — `//! 规格 §7：复盘 = 明棋范式（重建强制全 revealed=1）` |
| D3-02 | 持续↔F-19 | P2 | `src/save.rs:95` — rewind 契约②「重放前全翻开」同族旧口径，与 `init_cells` 原样重放相反 — `② 重放前全翻开（revealed=1，引擎 jq_can_move 要求）` |
| D3-03 | 持续↔F-19 | P3 | `src/save.rs:130` — flip 步注释「明棋范式下已全翻开→flip 失败属既定边界」，实际 `flip()` 回放成功（`dark_game_replay_with_flip_step`） — `明棋范式下已全翻开 → flip 失败属既定边界` |
| D3-04 | 持续↔ROUND_08 | P2 | `docs_rs/SPEC_HUMAN_PLAY.md:209-210` — §7 称"强制全 revealed=1/暗棋不可忠实回放"，与 `save.rs:127-134` 逐条 flip 重放相反 — `暗棋翻棋序列不可忠实回放 = 设计边界` |
| D3-05 | 持续↔ROUND_08 | P2 | `docs_rs/SPEC_HUMAN_PLAY.md:218-220` — §8 描述 C 格式（stale 缓存/stage∈{0,1,2}），Rust `JQRS1` 无 stale、stage∈{0,1} — `序列化整 jq_state（… + stale 缓存）` |
| D3-06 | 持续↔ROUND_24 | P2 | `docs_rs/INDEX_FORWARD.md:28` — 记「8,092 行 / 135 测试」，当前 `src/*.rs`+`render/*.rs` 实算 9,544 行，测试数亦已增长 — `Rust 源码合计 8,092 行，#[test] 135 个` |
| D3-07 | NEW | P3 | `docs_rs/SPEC_HUMAN_PLAY.md:198-203` — §6 悔棋规格无 `undo_rp_cursors` 双栈游标回滚契约、无容量 64 记录；代码已实现但规格追溯矩阵（:352）未涵盖 — `悔棋粒度 = 整盘快照（走子/翻棋前整体拷贝 jq_state）` |
| D3-08 | 持续↔ROUND_14 | P3 | `src/save.rs:6-8` — 模块头仍称文件 I/O「留后续 NDK 阶段接 std::fs」，而 `jni.rs:775-780` 已实现 tmp+rename 原子写 — `留后续 NDK 阶段接 std::fs` |
| D3-09 | 跨域 | — | `src/jni.rs:780` `jq.autosave` 写而不判 → 归 D10-05 主域（ROUND_16 D3-N1），本域仅登记。 |
| D3-10 | 撤回 | — | 初疑"SPEC §6 清困毙缓存"在 Rust 缺字段——撤回：`State` 无该缓存字段（ROUND_11 已澄清 stale 为 C 口径幻影），属规格 C 残留，不单独计 NEW。 |

## D4 渲染 GL（5 真 / 2 撤回 / 3 跨域重复）— 本主视角 NEW=0，如实记少

| 编号 | 状态 | 级 | 候选（文件:行 — 问题 — 证据摘录≤60字） |
|---|---|---|---|
| D4-01 | 持续↔ROUND_24 | P2 | `src/wgpu_thread.rs:209,222-224` — `cached_size` 首帧缓存后永不重读，surface 重建/旋屏尺寸变化仍按旧 rw/rh 渲染 — `if let Some(s) = cached_size { s } else {...}` |
| D4-02 | 持续↔ROUND_24 | P2 | `src/wgpu_thread.rs:121` — `attach_current_thread()` 无配对 `detach_current_thread()`，Activity 重建累加永久 attach 线程 — `vm.attach_current_thread()` |
| D4-03 | 持续↔ROUND_24 | P3 | `src/render/gpu.rs:375` — `quads.is_empty()` 直接返回 None → 合法空场景被记 `cpu_fallback`，误判 GPU 失败 — `if quads.is_empty() { return None; }` |
| D4-04 | 持续↔ROUND_24 | P3 | `src/asset.rs:170` — 动画窗口 `WINDOW_MS=320`，而 `jni.rs` 注释称 260ms，判据口径漂移 — `const WINDOW_MS: u64 = 320;` |
| D4-05 | 持续↔ROUND_24 | P3 | `src/asset.rs:292` — `Tex::White => unreachable!()` 死分支，`texture_rgba` 对 White 已返回 None，误导读者认为可达 — `Tex::White => unreachable!(),` |
| D4-06 | 撤回 | — | 初疑"小竖条/黑边回归"——撤回：本轮静态审计无设备截图、无尺寸证据；ROUND_10 已用 `eglQuerySurface` 同步修复，不外推复发。 |
| D4-07 | 跨域 | — | `src/render/gles.rs` 朴素触摸归一化 → 归 D9 主域（ROUND_24 D4-03），本域仅登记。 |
| D4-08 | 跨域 | — | `src/wgpu_thread.rs:300` 帧末固定 sleep≈2.5fps → 归 D9 节奏域（ROUND_24 D4-07），本域仅登记。 |
| D4-09 | 跨域 | — | `src/asset.rs:917` `Screen::Replay` 绘制分支 → 归 D9-02 主域，本域仅登记。 |
| D4-10 | 撤回 | — | 初疑"复盘回退导致 cached_size 错位"——撤回：静态读码未见 Replay 屏改 surface 尺寸，无 file:line 证据，按纪律撤回不凑数。 |

## D5 事件规则（7 真 / 1 撤回 / 2 跨域重复）— 本轮主域

| 编号 | 状态 | 级 | 候选（文件:行 — 问题 — 证据摘录≤60字） |
|---|---|---|---|
| D5-01 | 持续↔ROUND_04-24 | P2 | `src/save.rs:21-36,106-141` — `Replay` 无 cfg 快照；`rewind_to` 还原 cells/turn/mode 但不还原 cfg，改开关后重放分叉（F-42） — `pub struct Replay { init_cells, turn_init, mode_init, ... }` |
| D5-02 | 跨域 | — | `src/save.rs:16,57-59` N_REPLAY=512 长局静默截断 → 归 D9-01 主域（F-18），本域仅登记。 |
| D5-03 | NEW | P3 | `src/jni.rs:822,829` — AI 着法 `g.rp.record` 入复盘但不 push_undo，一次 ↩ 同时撤掉玩家步+AI 应着；规格 §6 未记该双人步语义 — `g.rp.record(mv.from, mv.to, false);` 无 `push_undo_at` |
| D5-04 | NEW | P3 | `src/jni.rs:333-343` — `restore_live_and_reset_rp` 的 fallback：`rewind_to` 返回 false 时仍执行 `cur_set(count)`，游标到末尾而棋盘停历史步；ROUND_08 只修了 Replay 按钮路径 — `let ok = ...; }; g.rp.cur_set(g.rp.count());` |
| D5-05 | NEW | P3 | `src/save.rs:117-122,127-139` — `rewind_to` 只重放 seq 中走子/翻棋，认输/70 步和棋无记录 → 重建恒 `stage=Play, winner=None`，Replay 屏看不到终局标记（与 live_state 保留的终局态分叉） — `st.winner = Winner::None; st.stage = Stage::Play;` |
| D5-06 | 持续↔ROUND_13 | P3 | `src/save.rs:552` — `validate_state(&mut st);` 返回值被丢弃，阶段2净化失败仍返回 `Some(st)` — `validate_state(&mut st); Some(st)` |
| D5-07 | 持续↔ROUND_23 | P3 | `src/save.rs:516` — cfg[0..4] 经 `pu8` 接受 0..255，引擎只判 `==1`，无值域门禁；脏 cfg 静默改变规则语义 — `let cfg: [u8; 5] = [pu8(11)?, ...]` |
| D5-08 | 持续↔ROUND_01-17 | P2 | `src/jni.rs:1423-1436` — 终局 y820..990 整段可点触发 Replay，但绘制仅横幅+再来一局，隐形命中区长期未修 — `if over && y >= 820.0 && y <= 990.0 {` |
| D5-09 | 跨域 | — | `src/save.rs:4,95,130` 明棋范式注释族 → 归 D3-01 主域，本域仅登记。 |
| D5-10 | 撤回 | — | 初疑"AI 步未进 replay"——撤回：`jni.rs:822/829` 明确 `g.rp.record`（玩家/AI 均记）；D5-03 仅记"AI 步不 push_undo"的语义缺口，不重复报"未记录"。 |

## D6 交付物包管理（5 真 / 2 撤回 / 3 跨域重复）

| 编号 | 状态 | 级 | 候选（文件:行 — 问题 — 证据摘录≤60字） |
|---|---|---|---|
| D6-01 | NEW | P2 | `src/jni.rs:533,771` — `savetest` 诊断钩子把当前对局态写入**正式自动存档路径** `jq_rust_save.txt`，设备 harness 触发即用测试局覆盖用户真实存档（版本/容错域：钩子副作用污染持久态） — `let path = ".../jq_rust_save.txt"; std::fs::write(path, ...)` |
| D6-02 | 持续↔ROUND_01-03 | P2 | `src/jni.rs:513,533,771` — 存档/日志路径硬编码 `/data/user/0/com.qwsaeda.junqirs/...`，包名已演进 cnvcs→zxj→qwsaeda，再变即失效 — `"/data/user/0/com.qwsaeda.junqirs/files/jq_rust_save.txt"` |
| D6-03 | 持续↔ROUND_24 | P2 | `dist/MANIFEST.md:17` — "64 位 so"基准仍指向 C 参考树 `src_rs/dist/libjunqi_rs.so`，Rust 交付 so 实为 `src_rs_rust/target/...` — `64 位 so: rev64/forward/src_rs/dist/libjunqi_rs.so` |
| D6-04 | 持续↔ROUND_14 | P3 | `src/save.rs:6-8` vs `src/jni.rs:775-780` — 原子写已落地但模块头声明"留后续 NDK 阶段"，存档实现的版本/边界自述滞后 — `文件 I/O ... 属 jni/磁盘边界，留后续 NDK 阶段` |
| D6-05 | 持续↔ROUND_24 | P3 | `dist/MANIFEST.md:22-23` vs `docs_rs/INDEX_FORWARD.md:65` — APK/so md5 两处口径需实算比对；本轮静态未实算，诚实标注为待核，不冒充已验证 — `md5 = 81808a84... / 54c55747...` |
| D6-06 | 跨域 | — | `src/jni.rs:780` `jq.autosave` 零消费 → 归 D10-05 主域（ROUND_16 D3-N1），本域仅登记。 |
| D6-07 | 撤回 | — | 初疑"savetest 与 OnPause 并发写同一存档文件致截断"——撤回：两处均在同一 GAME 锁/JNI 主线程串行调用，静态无并发写证据；D6-01 的"覆盖用户档"问题独立成立。 |
| D6-08 | 跨域 | — | 全量 spak_res 与 refs 清单注入分叉 → 归 D9 主域（ROUND_24 D6-02/03），本域仅登记。 |
| D6-09 | 跨域 | — | `hash_baseline_consistency_check.py` 只核三处 → 归 D8-03 主域（ROUND_24 D6-04），本域仅登记。 |
| D6-10 | 撤回 | — | 初疑"JQRS1 无版本字段致旧档不可读"——撤回：无 JQRS0 历史档（ROUND_16 D3-11 正面核验）；仅剩未来格式演进容错风险，不记为当前真问题。 |

## D7 翻译忠实度（6 真 / 2 撤回 / 2 跨域重复）

| 编号 | 状态 | 级 | 候选（文件:行 — 问题 — 证据摘录≤60字） |
|---|---|---|---|
| D7-01 | 持续↔ROUND_24 | P3 | `docs_rs/SPEC_HUMAN_PLAY.md:352-354` — §13 追溯矩阵未列本轮 D1-01/D5-03-D5-05 相关测试锚点；规格↔测试可追溯性滞后 — `| §7 复盘 | save::replay_rewind_mingqi / ... |` |
| D7-02 | 持续↔ROUND_24 | P3 | `docs_rs/SPEC_BUSINESS.md:68` — EV_DEAD 名级写"子被吃/同归"，而 `state.rs:158` 定义为撞雷/撞炸弹送死，同级互杀实返 `Ev::Eat` — `EV_DEAD 被吃/同归` |
| D7-03 | 持续↔ROUND_24 | P3 | `src/gametest.rs:11-16` — `ai_step` 的 `_me` 参数完全不用（只用 `st.turn`），签名暗示"指定方走子"而语义漂移 — `fn ai_step(st, _me, ...)` |
| D7-04 | 持续↔ROUND_24 | P3 | `src/save.rs:318-319` — `replay_rewind_mingqi` 重复断言 `mines_cleared==[0,0]` 两次，却漏验契约④声明的 `pieces_left` 归零 — `assert_eq!(st.mines_cleared, [0, 0]);`（两次） |
| D7-05 | 持续↔ROUND_12 | P3 | `src/save.rs:106-141` vs `docs_rs/SPEC_HUMAN_PLAY.md:209` — 暗棋 flip 逐条回放已实现且测试通过，规格仍写"不可忠实回放=设计边界"，实现领先规格 — `dark_game_replay_with_flip_step` PASS |
| D7-06 | NEW | P3 | `src/save.rs:628-642` — `rsave001_tests` 只单测 `cur_set+truncate_to` 的局部序列同步，未覆盖 ROUND_04 D9-01 的端到端链「复盘回退→返回对局→再走→悔棋」；回归缺口使旧 bug 可静默复发 — `fn undo_replay_cursor_sync()` 仅 15 行 |
| D7-07 | NEW | P3 | `src/ui.rs:178-181,272-275` — `difficulty_select` 与 `restart` 各抄一份完全相同的 30 字节布局数组，改布局须同步两处，违背单一真值源 — `[3u8,7,6,5,8, 10,0,9,0,1, ...]` ×2 |
| D7-08 | 撤回 | — | 初疑"`Replay::record` 与 C N_REPLAY=512 语义漂移"——撤回：容量 512、满则静默丢弃与 C 对齐（F-18 仅评容量不足，非忠实度缺陷）。 |
| D7-09 | 撤回 | — | 初疑"JQRS1 序列化和 C save.c 字段顺序漂移"——撤回：两者本就是不同格式（ROUND_16 D3-11），Rust 无兼容层需求，不外推忠实度缺口。 |
| D7-10 | 跨域 | — | `src/save.rs:4,95,130` 注释族 → 归 D3-01 主域，本域仅登记。 |

## D8 git 卫生与规范（4 真 / 2 撤回 / 4 跨域重复）

| 编号 | 状态 | 级 | 候选（文件:行 — 问题 — 证据摘录≤60字） |
|---|---|---|---|
| D8-01 | 持续↔ROUND_24 | P3 | `.git/hooks/pre-commit` — 只校验三处 APK/so 哈希，不校验 `INDEX_FORWARD.md:28` 的测试数/行数，D3-06 漂移无法被钩子拦住 — `hash_baseline_consistency_check.py` 仅比 md5 |
| D8-02 | 持续↔ROUND_24 | P3 | `rev64/tools/install_hooks.sh` — pre-commit 装在本地 `.git/hooks`（不入版本库），新 clone 不手动跑则哈希门禁完全缺席 — 脚本头自承 `clone 后需 install` |
| D8-03 | 跨域 | — | `rev64/tools/game_dev_pipeline.sh:146` G6 只验任务书生成 → 归 D2-10 主域（ROUND_24 D2-07），本域仅登记。 |
| D8-04 | NEW | P3 | `rev64/forward/audit/pipeline/ROUND_ANGLES.md` / `SUBAGENT_INSTRUCTIONS.md` — 两者当前 `git status` 为 `??`（未入库）；新 clone 子代理拿不到本轮纪律/视角表，100 候选流程不可复现 — `?? .../ROUND_ANGLES.md`, `?? .../SUBAGENT_INSTRUCTIONS.md` |
| D8-05 | 撤回 | — | 初疑"本轮工作树两条 untracked 会污染哈希门禁"——撤回：二者为纯文档，不在 src/APK/so 哈希路径内；本轮未改生产码、未提交。 |
| D8-06 | 跨域 | — | `BRIEF_64.md` 任务书生成归 D2 编排域，本域仅登记。 |
| D8-07 | 持续↔ROUND_24 | P3 | `dist/MANIFEST.md` 与 INDEX 的 APK md5 双写基准，缺少一次实算自动核对（本轮静态未实算，标待核）— `md5 = 81808a84...` |
| D8-08 | 撤回 | — | 初疑"ROUND_24 之后缺 ROUND_25-63 台账"——撤回：本会话仅被指派 ROUND_64，缺轮属编排事实而非本轮 git/台账缺陷，不记真问题。 |
| D8-09 | 跨域 | — | phase0/1/2 哈希基准从不实算 → 归 D6-09 主域（ROUND_24 D6-04），本域仅登记。 |
| D8-10 | 跨域 | — | 审计纪律"必须 100 候选"的自证风险 → 归 D2-01 主域（门禁恒真族），本域仅登记。 |

## D9 正向业务对齐（7 真 / 1 撤回 / 2 跨域重复）

| 编号 | 状态 | 级 | 候选（文件:行 — 问题 — 证据摘录≤60字） |
|---|---|---|---|
| D9-01 | 持续↔FIX_QUEUE F-18 | P2 | `src/save.rs:16,57-59` — N_REPLAY=512 < 和棋上限 1000 步，长局后半程走子静默丢弃、无诊断；注释「512 条够复盘」自相矛盾 — `if self.n >= N_REPLAY { return; }` |
| D9-02 | 持续↔ROUND_01-17 | P2 | `src/jni.rs:1423-1436` — 终局上方整段隐形复盘命中区，用户看到"再来一局"却点不出复盘 → 归 D5-08 主域，本域仅登记（不重复计）。 |
| D9-03 | 持续↔ROUND_02-24 | P3 | `src/jni.rs:1344` — Replay 控制条注释「view(900系)×1.25」，实际 `bx=x*VIRTUAL_720` 已是 720 基准，口径误导 — `// x=10/104/... y=705-765 → view(900系)×1.25` |
| D9-04 | 跨域 | — | `src/save.rs:106-141` 复盘不还原 cfg（F-42）→ 归 D5-01 主域，本域仅登记。 |
| D9-05 | 持续↔ROUND_24 | P3 | `src/ui.rs:191-198` — `newgame_confirm` 不重建棋盘（只置 turn/stage/winner），两人新局沿用旧阵；生产走 `difficulty_select` 重建，死代码语义歧义 — `pub fn newgame_confirm` 全仓零调用 |
| D9-06 | NEW | P3 | `src/ui.rs:178-181` vs `:272-275` — 开局布局数组在 `difficulty_select`/`restart` 各存一份完全相同副本，改阵法漏一处即两路径分叉 — `[3u8,7,6,5,8, 10,0,9,0,1, 2,10,0,9,5, ...]` ×2 |
| D9-07 | NEW | P3 | `src/jni.rs:1404-1405` — Stats「删除」只重建 `g.rp`，不清 `undo_stack`/`live_state`；用户点"删除"后 ↩ 仍可退到已"删除"的局面，语义错位 — `with_game(|g| { g.rp = Replay::new(&g.state); });` |
| D9-08 | 持续↔ROUND_24 | P3 | `src/jni.rs:1234-1245` — 游戏内菜单悔棋分 `with_game`（判 over/弹栈）与 `with_lock`（清选中）两次取锁，非原子快照，渲染线程可插入 — `let over = with_game(...); let ok = with_game(...); with_lock(...)` |
| D9-09 | 撤回 | — | 初疑"两人新局沿用旧棋盘"——撤回：`jni.rs` 两人对局实际走 `difficulty_select` 重建布局（ROUND_24 D9-R1），D9-05 仅记死函数歧义。 |
| D9-10 | 跨域 | — | `src/jni.rs:1450-1458` ↩ 图标终局守卫 → 归 D5/ui 主域（ROUND_13 已在 `undo_with_rp` 加 stage=Over 守卫），本域仅登记。 |

## D10 真机与设备侧（6 真 / 1 撤回 / 3 跨域重复）— 只读分析，未连设备

| 编号 | 状态 | 级 | 候选（文件:行 — 问题 — 证据摘录≤60字） |
|---|---|---|---|
| D10-01 | 持续↔ROUND_24 | P3 | `rev64/tools/rust_all.sh:173` — `wait_prop` 固定 15×1s 轮询无 adb 总超时保护，设备半离线时每判据堆积 15s×N — `while [ $n -lt 15 ]; do ... sleep 1` |
| D10-02 | 持续↔ROUND_14/15 | P3 | `rev64/tools/rust_all.sh:337-339` — loadsave/undotest/replaytest 只验"链路活着"，悔棋/读档/复盘正确性在设备侧无门禁（父会话已裁定为条件性设计，标持续观察） — `[ "$RV" != "NONE" ] && log "PASS 钩子 $h 链路活着"` |
| D10-03 | NEW | P3 | `rev64/tools/rust_all.sh:286` — `wait_prop jq.game_icon undo_ok` 只验属性出现，不验棋盘真的回退（悔棋真值无设备判据；与 D10-02 的"链路活着"是不同断言） — `wait_prop jq.game_icon undo_ok && log "PASS 悔棋 undo_ok"` |
| D10-04 | 持续↔ROUND_24 | P3 | `rev64/tools/e2e_touch_check.sh:32` — 触摸坐标 tap 98 1470 为 900×1600 特化，换设备假 FAIL — `tap 98 1470` |
| D10-05 | 跨域 | — | `src/jni.rs:780` `jq.autosave` 写而不判、工具链零消费 → 归 D3-09/D6-06 主域（ROUND_16 D3-N1），本域仅登记。 |
| D10-06 | 撤回 | — | 初疑"设备 10.0.182.152 当前可达/不可达"——撤回：本轮静态审计、未连设备，任何设备 PASS/FAIL 结论均不外推（AGENTS 环境史前提）。 |
| D10-07 | 跨域 | — | 设备 IP 漂移与三包并存口径 → 归 D6/INDEX 主域，本域仅登记。 |
| D10-08 | 持续↔ROUND_07 | P3 | `src/jni.rs:473-484` — `undotest` 钩子在 `probe = st.clone()` 上跑 `try_move+undo_restore`，不验生产态悔棋，与 ROUND_07 的 cfgtest/endtest 克隆探针同型 — `let mut probe = st.clone(); ... probe.undo_restore(&snap);` |
| D10-09 | NEW | P3 | `src/jni.rs:500,505` — `replaytest` 钩子 `k = seq.len()/2`，若自生成序列仅 1 步则 k=0 → `ok = k>=1 && ...` 恒 fail；条件性假 FAIL 污染判据可信度（非假绿但误导） — `let k = seq.len() / 2; ... let ok = k >= 1 && ...` |
| D10-10 | 跨域 | — | 60 局全和棋判据 → 归 D2-03 主域，本域仅登记。 |

---

## 核验结论（主视角逐条对账）

1. **双栈（`undo_stack` / `undo_rp_cursors`）**：`ui.rs:219-220` 同步 push、`:222-223` 同步 remove(0)、`:260-261` 同步 clear，长度恒等（D1-09 撤回）；但 `undo()`（`:228-230`）丢弃游标、`push_undo()`（`:212-214`）写哨兵，两条公共 API 是未来失配入口（D1-01/02 NEW）。
2. **游标**：`Replay::record` 跟随末尾、`cur_set` clamp、`truncate_to` 截双 Vec（`:63-82`）；Replay 按钮失败路径有回滚（jni.rs:1367），但 `restore_live_and_reset_rp` 的 fallback 失败时仍 `cur_set(count)`（D5-04 NEW）。
3. **round-trip**：`serialize_state`(`:480-494`) 16 头+60 格、`deserialize_state`(`:500-554`) magic/段数/枚举硬拒 + cells 软净化 + 计数钳，主链字段完备；缺口在 `validate_state` 返回值丢弃（D5-06 持续）与 cfg 值域（D5-07 持续）。测试 `full_state_roundtrip`(`:563-584`) 已覆盖 10 类字段（ROUND_14 修复生效）。
4. **版本**：`SAVE_MAGIC="JQRS1"` 单格式无历史档兼容需求（D6-10 撤回）；但无版本号字段，未来字段语义演进在相同段数下会静默误读旧档（容错面，本轮未记当前真问题）。
5. **容错**：`rewind_to` 失败恢复调用方快照（`:110/:136`），终局类非走子结果不被记录 → 重建恒 Play（D5-05 NEW，诚实边界）；`savetest` 钩子覆盖正式存档路径（D6-01 NEW，钩子副作用）。
6. **文档同步**：`save.rs:4/95/130` 明棋范式注释族与 `SPEC_HUMAN_PLAY.md:209-210/218-220` 仍停留旧口径（D3-01~05 持续），`INDEX_FORWARD.md:28` 规模数字过期（D3-06 持续）。
7. **正面核验（表内不计）**：`record`/`cur_set`/`truncate_to` 双 Vec 同步（ROUND_12 W-02）、`rsave001_tests` 悔棋→截断→再走无重复（`:628-642`）、AI 步确已记录（jni.rs:822/829）、终局 undo 守卫（ui.rs:237-239）与读档清 live_state+undo（jni.rs:520-524）均无退化。

## Top P0

本轮无 P0（纯静态审计，未连设备、未 build/test，无精确实测的崩溃/数据丢失证据）。

**优先修复建议（按影响面，均非 P0）**：
1. D6-01 P2 — `savetest` 诊断钩子改用独立临时路径（如 `jq_rust_save_test.txt`），不得覆盖 OnPause 正式存档。
2. D5-01 P2 — `Replay` 增加 `cfg_init` 快照并在 `rewind_to` 还原，消除"改开关后复盘分叉"（F-42 长期持续项）。
3. D9-01 P2 — N_REPLAY 容量与 1000 步和棋上限对齐或加截断告警（F-18 长期持续项）。
4. D5-04/D1-01 P3 — 游标回滚收进 `rewind_to`/`undo_with_rp` 内部，取消调用方手动 `cur_set`，从结构上消除失配。

候选总数=100，真问题=64 / 撤回=13 / 跨域重复=23 / 未开域=0。
