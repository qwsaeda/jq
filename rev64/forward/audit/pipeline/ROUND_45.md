# 对抗审计台账 ROUND 45

> 生成：2026-11-25 ｜ 任务书：`BRIEF_45.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：2 个 untracked 审计纪律文件（`ROUND_ANGLES.md` / `SUBAGENT_INSTRUCTIONS.md`），生产源码 clean ｜ 方法：静态逐行审计（未连设备、未 cargo build/test）
> 本轮主视角：**配置与持久化（cfg / mode / sfx_sound_load_save / JQRS1）**

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | cfg/mode/存档代码结构 | 4 | 0 | 6 |
| D2 工具链门禁 | 配置钩子判据/假绿 | 2 | 1 | 7 |
| D3 文档一致性 | SPEC↔cfg/JQRS1/钩子注释 | 2 | 1 | 7 |
| D4 渲染 GL | 设置面板状态原子快照 | 1 | 1 | 8 |
| D5 事件规则 | cfg 开关语义/事件反馈 | 1 | 1 | 8 |
| D6 交付物包管理 | 存档路径/测试污染 | 1 | 0 | 9 |
| D7 翻译忠实度 | 正向规格 vs 实现 | 0 | 1 | 9 |
| D8 git 卫生与规范 | 纪律文件入库/门禁 | 1 | 0 | 9 |
| D9 正向业务对齐 | cfg4 可配性/UX 读档 | 2 | 2 | 6 |
| D10 真机与设备侧 | 属性钩子消费可信度 | 1 | 2 | 7 |
| **合计** | | **15** | **9** | **76** |

分级：**P0 = 0**（静态审计，无崩溃/数据丢失级实测）／**P1 = 0**／**P2 = 6**／**P3 = 9**。
未开域：**0**（10 域全部开；D7 本视角下仅找到 1 条撤回 + 9 条跨域，如实记少，不凑真问题）。

---

## D1 代码质量（4 真 / 0 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `save.rs:516` — JQRS1 反序列化 cfg[0..4] 仅用 `pu8` 判 0..=255，未像 mode(:515 `>1` 拒读)那样校验 {0,1}；规则层一律 `st.cfg[i]==1`（rules.rs:166/193/342/364/562），脏档 cfg=2 会静默关掉全部规则开关 — `let cfg: [u8;5]=[pu8(11)?,...pu8(15)?];` | P2 | 真问题 |
| D1-02 | `jni.rs:516-525` — `jq.loadsave` 钩子读档后只 `g.ui.clear_undo()` + `set_screen(Game)`，未走 ROUND_24 新增的 `reset_for_new_game()`（ui.rs:252 私有）；若触发时已在 Game 屏，`set_screen` 是 no-op → 旧局 `selected`/`pending_cell` 残留并在读回棋盘上兑现 — `g.ui.set_screen(Screen::Game);` + `g.ui.clear_undo();` | P2 | 真问题 |
| D1-03 | `asset.rs:124` vs `ui.rs:93` — 音量双真值源默认值分叉：`FX_VOLUME` 原子初值 100，`Ui::volume` 初值 70；首帧 `set_ui_fx` 前滑块画在 100 而实际播放按 70 — `AtomicU8::new(100)` / `volume: 70,` | P3 | 真问题 |
| D1-04 | `save.rs:476,503,514-516` — SAVE_MAGIC="JQRS1" 只有主版本、无字段数/次版本，字段数 16 在 `parts.len()!=16+N_CELLS`(503)、注释(514)、`pu8(11..15)`(516) 三处硬编码；cfg 数组长度变更须同步三处，否则旧档静默拒读 — `if parts.len()!=16+N_CELLS || parts[0]!=SAVE_MAGIC` | P3 | 真问题 |
| D1-05 | `jni.rs:605-634` — `board_snapshot` 现含 5 次独立 `with_lock`（音效三态+sel / pending / cells），比 ROUND_24 D1-01 的 3 次更多，设置改动与棋盘快照跨临界区可撕裂 — `with_lock(...sound_on...)` + `:629 pending()` + `:634 st.clone()` | — | 跨域重复（归 ROUND_24 D1-01 主域） |
| D1-06 | `jni.rs:432-441` — cfgtest 仍 `probe.cfg[4]=0; writable=probe.cfg[4]==0` 恒真（设 0 判 0），还原后 `probe.cfg==st.cfg` 亦恒真 → `jq.cfgtest_res` 永 ok — `let writable = probe.cfg[4] == 0;` | — | 跨域重复（↔ROUND_07-20 D5-04 持续） |
| D1-07 | `save.rs:552` — `validate_state(&mut st)` 返回值被丢弃，契约"校验失败拒读"不自明 — `validate_state(&mut st); Some(st)` | — | 跨域重复（↔ROUND_13 W-01 降级 P3） |
| D1-08 | `ui.rs:183,277` — `difficulty_select`/`restart` 无条件 `st.cfg=[1,1,1,1,1]`，用户在 GameSet 关闭的规则开关换局后被静默重置 — `st.cfg = [1, 1, 1, 1, 1];` | — | 跨域重复（↔ROUND_24 D9-04） |
| D1-09 | `save.rs:21-36,106-141` — `Replay` 结构无 cfg 快照，`rewind_to` 还原 cells/turn/mode 但不含 cfg → 对局中改开关后复盘用当前 cfg 重放 — `pub struct Replay { init_cells, turn_init, mode_init, ... }` | — | 跨域重复（↔ROUND_04 D1-01 / ROUND_06 D5-05） |
| D1-10 | `ui.rs:80-98` — `Ui::new()` 音效三态取默认值、无读盘路径；进程重启后 cfg 随存档但 Ui 配置态不恢复 — `sound_on: true, btn_sound_on: true, volume: 70,` | — | 跨域重复（↔FIX_QUEUE F-14） |

## D2 工具链门禁（2 真 / 1 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `rust_all.sh:333-335` — 门禁强制 `wait_prop jq.cfgtest_res ok` 判 PASS，但被消费的探针 `jni.rs:432-441` 恒真 → 配置读写验收**系统性假绿**；ROUND_14 D2-N1 的"补消费"反而把恒真升级为强制 PASS — `wait_prop "jq.${h}_res" ok && log "PASS 钩子 $h=ok"` | P2 | 真问题 |
| D2-02 | `rust_all.sh:330-339` — 配置持久化只有同进程 `savetest`（写盘+立即读回比对，jni.rs:531-551），无"重启进程→配置/存档实际恢复"的跨进程判据；cfg/mode/sound 的 UX 持久化缺口不可被门禁发现 — 全文无 restart-then-load 判据 | P2 | 真问题 |
| D2-03 | 怀疑 `savetest` 写 `jq.savetest_res` 但 rust_all 无消费（写而不判） | — | 撤回误报：实读 `rust_all.sh:333-335` 已把 savetest 列入强制 ok 集合，已消费 |
| D2-04 | `rust_all.sh:337-339` — loadsave/undotest/replaytest 只要求结果非 NONE，`"fail"` 也算 PASS — `[ -n "$RV" ] && [ "$RV" != "NONE" ]` | — | 跨域重复（↔ROUND_24 D2-01） |
| D2-05 | `rust_all.sh:173` — `wait_prop` 固定 15×1s 轮询、无设备总超时 — `while [ $n -lt 15 ]; do ... sleep 1` | — | 跨域重复（↔ROUND_24 D10-05） |
| D2-06 | `e2e_touch_check.sh:25` — 清 seq 钩子用 `setprop jq.mutualtest 0` 但不清 `jq.mutualtest_done` — `setprop jq.mutualtest 0; setprop jq.dumpseq 0` | — | 跨域重复（↔ROUND_24 D2-04） |
| D2-07 | `game_dev_pipeline.sh:74` — G1 用 `--quick`，G1 PASS 不代表全量测试跑过 — `gate_G1(){ bash rust_all.sh --quick ... }` | — | 跨域重复（↔ROUND_24 D2-06） |
| D2-08 | `game_dev_pipeline.sh:152-155` — G6 只验任务书生成、不验 ROUND 台账产出 — 注释自承"任务书就绪" | — | 跨域重复（↔ROUND_24 D2-07） |
| D2-09 | `rust_all.sh:59` — 测试门禁"至少 1 条 ok"即过，删测试仍绿 — `grep -cE 'test result: ok\. [1-9][0-9]* passed' -ge 1` | — | 跨域重复（↔ROUND_24 D2-02） |
| D2-10 | `rust_all.sh:244-253` — gametest 只验 `ok:*\|dark:*` 格式，全和棋也 PASS — `case "$GV" in ok:*\|dark:*)` | — | 跨域重复（↔ROUND_24 D2-03） |

## D3 文档一致性（2 真 / 1 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `jni.rs:961-962` 注释称"setRenderer 已移除 → GLThread 不回调 OnUpdate"，但 `dec_rs/smali/com/qwsaeda/App.smali:349` 仍 `setRenderer(this)`、`onDrawFrame`(:405)→`OnUpdate`，GLThread 实调；配置钩子泵(:967)正挂在这条被注释判死的路线上 — 注释与 smali 调用链相反 | P2 | 真问题（静态交叉，无设备实测） |
| D3-02 | `SPEC_HUMAN_PLAY.md:220` 头/枚举域校验列 magic/turn/stage/winner/mode，**未列 cfg**；而 §2:56-64 定义 cfg 为 5 个 0/1 开关、§10:303 称"保存"；`save.rs:516` 实际不校验 cfg 域 → 规格允许脏 cfg 蒙混 — `magic/sizeof 不符、turn.../mode∈{0,1} 任一越域 → 返 0` | P3 | 真问题 |
| D3-03 | 怀疑 `SPEC_HUMAN_PLAY.md:218` 的"stale 缓存"是本轮新发现的幻影字段 | — | 撤回误报：实为 ROUND_08 D3-N2 / ROUND_05 D3-04 已记的 C 格式漂移，非 NEW |
| D3-04 | `SPEC_HUMAN_PLAY.md:218,220` — §8 描述 C 格式（stale 缓存/stage∈{0,1,2}）与 Rust JQRS1 不同源 — `序列化整 jq_state（60 格 + ... + stale 缓存）` | — | 跨域重复（↔ROUND_08-15 D3-06） |
| D3-05 | `save.rs:4` vs `:123-125` — 模块头称"重建强制全 revealed=1"，实现明确删掉该强制 — `:4 重建强制全 revealed=1` | — | 跨域重复（↔ROUND_24 D3-04） |
| D3-06 | `log.rs:81-84` — 注释称文件钩子"native 读后删除"，实际删除是 best-effort，真消费靠 `jq.<name>_res` — `native 读后删除` | — | 跨域重复（↔ROUND_24 D3-06） |
| D3-07 | `SPEC_HUMAN_PLAY.md:271-276` — §9.4 AI 门控未同步 500ms/催办/输入缓冲 — `9.4 AI 介入门控` | — | 跨域重复（↔ROUND_24 D3-03） |
| D3-08 | `log.rs:157-158` — 同一导出上重复 `#[cfg(target_os="android")]` 属性（当前 HEAD 仍在） — 连续两行同属性 | — | 跨域重复（↔ROUND_24 D1-03） |
| D3-09 | `INDEX_FORWARD.md:28` — 记"8,092 行 / 135 测试"，实测源码已扩容（jni.rs 现 1600+ 行）— `Rust 源码合计 8,092 行，#[test] 135 个` | — | 跨域重复（↔ROUND_24 D3-01） |
| D3-10 | `SPEC_HUMAN_PLAY.md:304` — §10 称声音设置"确定 → 持久化"，但全仓无 sfx_sound_load/save 载体 — `确定 → 持久化 + →原屏` | — | 跨域重复（↔FIX_QUEUE F-14） |

## D4 渲染 GL（1 真 / 1 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `wgpu_thread.rs:233` — `set_ui_fx(fx)` 只在 `board_snapshot()` 为 Some 时执行；快照失败（Game 未就绪）直接 `return`，`FX_SOUND_ON`/`FX_VOLUME` 原子沿用旧值 → 设置面板开关/滑块与真实 Ui 态脱节 — `match crate::jni::board_snapshot() { Some(b)=>b, None=>return }` | P3 | 真问题 |
| D4-02 | 怀疑 `asset.rs:267 Tex::White => unreachable!()` 可达致渲染线程 panic | — | 撤回误报：`:267` 已在 `texture_rgba` 对 White 返回 None（↔ROUND_24 D4-R1） |
| D4-03 | `wgpu_thread.rs:209-229` — `cached_size` 首帧后永不重读，surface 尺寸变化仍按旧 rw/rh — `if let Some(s)=cached_size {s}` | — | 跨域重复（↔ROUND_24 D4-01） |
| D4-04 | `wgpu_thread.rs:121-124` — `attach_current_thread()` 无 detach，每次 Activity 重建新增永久 attach 线程 — `vm.attach_current_thread()` | — | 跨域重复（↔ROUND_24 D4-02） |
| D4-05 | `render/gles.rs:21-30` — `button_hit` 用 `vx/view_w` 朴素归一化、不走 ViewTransform — `nx = vx/view_w` | — | 跨域重复（↔ROUND_24 D4-03） |
| D4-06 | `asset.rs:700` — 选中框只在 `!c.is_empty()` 时画，空格合法落点无反馈 — `if !c.is_empty() && (ui_sel()==..)` | — | 跨域重复（↔ROUND_24 D4-04） |
| D4-07 | `asset.rs:161` vs `jni.rs:159` — 动画窗口 320ms vs 注释 260ms 口径漂移 — `const WINDOW_MS: u64 = 320;` | — | 跨域重复（↔ROUND_24 D4-05） |
| D4-08 | `render/gpu.rs:374` — `quads.is_empty()` 返回 None 被记 `cpu_fallback`，合法空场景误判 — `if quads.is_empty() { return None; }` | — | 跨域重复（↔ROUND_24 D4-06） |
| D4-09 | `wgpu_thread.rs:300` — 帧末固定 `sleep 400ms`（≈2.5fps）— `sleep(Duration::from_millis(400))` | — | 跨域重复（↔ROUND_24 D4-07） |
| D4-10 | `asset.rs:1147` — 默认 `UiFx` 构造 `sound_on:true/volume:100` 与 `Ui::new` 的 70 分叉（本视角归 D1-03 主域，本域仅登记） — `sound_on: true, btn_sound_on: true, volume: 100` | — | 跨域重复（归 D1-03 主域） |

## D5 事件规则（1 真 / 1 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `jni.rs:1313` — GameSet 开关写 `if st.cfg[i]==1 {0} else {1}`；配合 D1-01 脏档 cfg=2，玩家点一次即把"规则层视为关闭"的 2 翻成 1（意外开启），与 cfg 二值语义不一致 — `st.cfg[idx] = if st.cfg[idx] == 1 { 0 } else { 1 }` | P3 | 真问题 |
| D5-02 | 怀疑 `record_move_fx` 在 `Ev::Dead` 误判同归 | — | 撤回误报：host 实测 `from_empty=true to_empty=false`，无误判（↔ROUND_24 D5-R1） |
| D5-03 | `rules.rs:234-247` — 大本营第二道门 `dst.revealed` 已补（ROUND_24 P1 修复），本轮复核生效 — `if ... d_rank!=MINE && !=FLAG {return false}` | — | 跨域重复（↔ROUND_24 D5-01，已修） |
| D5-04 | `jni.rs:247-291` — `inv_check` 已改动作内局部快照（ROUND_24 结构级修），跨入口假 `over3` 消除 — `let before = st.clone()` | — | 跨域重复（↔ROUND_24 D5-02，已修） |
| D5-05 | `gametest.rs:75-106` — 60 局固定 level=3、收束全和棋，胜/困毙分支判据覆盖弱 — `host: light=(0,0,10,0)` | — | 跨域重复（↔ROUND_24 D5-03；父会话已核三分支单测覆盖，判据恒绿仍转队列） |
| D5-06 | `jni.rs:947-953` — `ai_force_due` 可让 AI 在 320ms 动画未播完时落子（既定设计取舍） — `G_AI_DUE_MS.store(fx_now_ms(), Release)` | — | 跨域重复（↔ROUND_24 D5-05） |
| D5-07 | `jni.rs:885-912` — 走子第二步 `take_selected()` 先消费，失败则选中丢失 — `let sel = with_lock(...take_selected())` | — | 跨域重复（↔ROUND_24 D5-07） |
| D5-08 | `jni.rs:947-953` — AI `ai_pick=None` 时 pending_cell 不兑现也不清（仅切屏清） — `if my_turn { drain_pending_player_cell(env) }` | — | 跨域重复（↔ROUND_24 D5-06） |
| D5-09 | `rules.rs:259-261` — 行营 `is_camp && !walkable` 收口冗余、注释误导 — `if is_camp(tr,tc) { return false; }` | — | 跨域重复（↔ROUND_24 D5-08） |
| D5-10 | `evt.rs` / `sfx.rs` — `sfx_for_code` 按码播放无 C 真值源交叉门禁（F-15，低优先队列） — 无 evt55_sfx 门禁 | — | 跨域重复（↔FIX_QUEUE F-15） |

## D6 交付物包管理（1 真 / 0 撤回 / 9 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `jni.rs:533` vs `:771` — savetest 钩子与 OnPause 自动存档写**同一路径** `jq_rust_save.txt`；设备跑 savetest 会用测试快照覆盖生产存档，后续 loadsave 读到的是测试内容，测试与生产态未隔离 — 两处同 `files/jq_rust_save.txt` | P3 | 真问题 |
| D6-02 | `dist/MANIFEST.md:17` — "64 位 so"基准仍指 C 参考树 `src_rs/dist/libjunqi_rs.so`，非 Rust 交付 so — `rev64/forward/src_rs/dist/libjunqi_rs.so` | — | 跨域重复（↔ROUND_24 D6-01） |
| D6-03 | `jni.rs:513,533,771` + `log.rs:70,77` + `sfx.rs:69` — 存档/日志/音效路径硬编码 `/data/user/0/com.qwsaeda.junqirs/...`，包名已演进 cnvcs→zxj→qwsaeda — `"/data/user/0/com.qwsaeda.junqirs/files/jq_rust_save.txt"` | — | 跨域重复（↔ROUND_01-03 D6-02） |
| D6-04 | `rebuild_rust_apk.sh:74-76` — 全量拷贝 spak_res（含非纹理素材）入 assets，与 refs 清单口径分叉 — `cp -f $WS/rev64/dist/spak_res/*` | — | 跨域重复（↔ROUND_24 D6-02） |
| D6-05 | `build_phases.sh:89-108` — `inject_spak_res` 按 refs 注入，与 Rust APK 全量口径分叉 — refs 清单 | — | 跨域重复（↔ROUND_24 D6-03） |
| D6-06 | `hash_baseline_consistency_check.py:66-80` — 哈希门禁只核 Rust APK 三处 + phase3 两处，phase0/1/2 md5 不实算 — 全文仅两个路径 | — | 跨域重复（↔ROUND_24 D6-04） |
| D6-07 | `.git/hooks/pre-commit` — 只校验哈希，不校验 INDEX 测试数/行数，D3-09 漂移无法被拦 — 只比 md5 | — | 跨域重复（↔ROUND_24 D8-01） |
| D6-08 | `rev64/tools/install_hooks.sh` — 钩子装本地 `.git/hooks` 不入版本库，新 clone 需手动装 — 脚本头自承 | — | 跨域重复（↔ROUND_24 D8-02） |
| D6-09 | `dist/MANIFEST.md` — phase0/1/2 基准 md5 无一致性门禁（D6-06 下游） — 无实算比对 | — | 跨域重复（↔ROUND_24 D6-04） |
| D6-10 | `save.rs:15-16` — 复盘容量 N_REPLAY=512 固定截断（和棋 1000 步后半程丢弃）— `pub const N_REPLAY: usize = 512;` | — | 跨域重复（↔FIX_QUEUE F-18） |

## D7 翻译忠实度（0 真 / 1 撤回 / 9 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D7-01 | 怀疑 Rust 侧仍残留 `jq.mode` 属性钩子控制弹窗 mode（AGENTS 历史教训） | — | 撤回误报：全仓 `grep -rn "jq.mode"` 零命中，钩子已删、无残留 |
| D7-02 | `gametest.rs:170` vs `jni.rs:363` — 明棋自测 cfg[4]=0 / 发货 cfg 全开，行为对齐判据与发货规则开关漂移 — `st.cfg = [1,1,1,1,0];` | — | 跨域重复（↔ROUND_04-20 D7-04） |
| D7-03 | `SPEC_HUMAN_PLAY.md:358-359` — §13 追溯矩阵未列新增回归测试 — §13 表 | — | 跨域重复（↔ROUND_24 D7-01） |
| D7-04 | `SPEC_BUSINESS.md:68` — EV_DEAD 名级"同归"归属与 state.rs:158"送死"不一致 — `Dead` 定义 | — | 跨域重复（↔ROUND_24 D7-02） |
| D7-05 | `SPEC_HUMAN_PLAY.md:209` — §7 仍写"重建强制全 revealed=1"，与 save.rs:123 相反 — `重建时强制全 revealed=1` | — | 跨域重复（↔ROUND_24 D7-03） |
| D7-06 | `gametest.rs:11-16` — `ai_step` 的 `_me` 参数不用，与 C `ai_step(me)` 语义漂移 — `_me` 未引用 | — | 跨域重复（↔ROUND_24 D7-04） |
| D7-07 | `save.rs:4,95,130` — save 模块头明棋范式陈旧（stale 幻影字段） — 旧注释 | — | 跨域重复（↔ROUND_05/ROUND_13，F-19 文档债务） |
| D7-08 | `SPEC_HUMAN_PLAY.md:218,220` — §8 C 格式描述作为 Rust 契约（本视角归 D3-04 主域） — stale/stage0..2 | — | 跨域重复（归 D3-04 主域） |
| D7-09 | `ui.rs:50-58` — 独立音效态（sound_on/btn_sound_on/volume）替代 cfg[0] 伪装，已对齐原版 datah_001 — 已对齐 | — | 跨域重复（已修，仅登记） |
| D7-10 | `sfx.rs` vs `evt.rs` — 14 WAV 名级路由与 sound.xml 覆盖已逐名对齐 — `sound_xml_names_covered` | — | 跨域重复（已对齐，仅登记） |

## D8 git 卫生与规范（1 真 / 0 撤回 / 9 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `ROUND_ANGLES.md` / `SUBAGENT_INSTRUCTIONS.md`（本轮 `git status --short` 显示 `??`）— 对抗审计视角轮换表与子代理纪律文件未入库，新 clone 无纪律真值源，审计可无据可依 — `?? rev64/forward/audit/pipeline/ROUND_ANGLES.md` | P3 | 真问题 |
| D8-02 | `rev64/tools/install_hooks.sh` / `.git/hooks/pre-commit:3` — 钩子不入库 — 装本地 | — | 跨域重复（↔ROUND_24 D8-02） |
| D8-03 | `.git/hooks/pre-commit` — 仅三处哈希、不验规模 — 只比 md5 | — | 跨域重复（↔ROUND_24 D8-01） |
| D8-04 | `hash_baseline_consistency_check.py` — 门禁自身不校验 INDEX 规模数字 — D3-09 | — | 跨域重复（↔ROUND_24 D8-01） |
| D8-05 | 本轮工作树生产源码 clean（仅 2 个审计文档 untracked，归 D8-01） — `git status` 无 M 源码 | — | 跨域重复（已核，无新增） |
| D8-06 | `.gitignore` — 二进制/大文件排除策略（历史，已核有效） — `*.so/*.apk` | — | 跨域重复（历史项） |
| D8-07 | `dist/` 交付物入库口径（历史，已核 MANIFEST 基准） — MANIFEST | — | 跨域重复（历史项） |
| D8-08 | 红线：不改 `smali/com/cnvcs/App.smali` native 调用签名 / 不混用 32 位 dlopen（历史，本轮未触发） — 红线 | — | 跨域重复（历史项） |
| D8-09 | 纯正向合规：src_rs_rust 无逆向依赖/无空实现（本轮仅只读，未改） — 正向门禁 | — | 跨域重复（历史项） |
| D8-10 | commit message 与改动一致性（历史，最近提交 db145cfc 已核口径一致） — git log | — | 跨域重复（历史项） |

## D9 正向业务对齐（2 真 / 2 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `ui.rs:416`（`GAMESET_BTNS_ORIG` 长度 6，0-3=开关/4=确定/5=取消）vs `SPEC_HUMAN_PLAY.md:56-64` — cfg 定义 5 个开关（cfg0..cfg4）且标"游戏设置弹窗可配"，但 GameSet 只有 4 个开关；cfg4（暗棋门槛）无任何 UI 切换入口，只能被代码硬编码为 1 — `return Some(i as u8); // 0-3=cfg开关` | P2 | 真问题 |
| D9-02 | `jni.rs:765-766` — 注释自承读档仅 `jq.loadsave` 钩子触发、非 UX 自动恢复；cfg/mode 虽在 JQRS1 存档中，但用户无任何界面入口恢复已保存配置/局面，配置持久化对实际用户不可达 — `读档由 jq.loadsave 钩子显式触发（不自动恢复）` | P3 | 真问题 |
| D9-03 | 怀疑声音设置"确定无效、取消却确认"（SETTINGS_BTNS 索引 3/4 vs jni 按 4/5 处理） | — | 撤回误报：`ui.rs:418-426 settings_btn_hit` 对声音设置做 `i<3 ? i : i+1` 映射，datah 3/4 → 统一 4/5，与 jni 一致（↔ROUND_08 W-01） |
| D9-04 | 怀疑两人新局沿用旧棋盘 | — | 撤回误报：`difficulty_select` 已重建布局（↔ROUND_24 D9-R1） |
| D9-05 | FIX_QUEUE F-14 音效开关/音量无持久化（进程重启回默认） — OnPause 只存 State | — | 跨域重复（↔ROUND_05 D1-03 / F-14） |
| D9-06 | `ui.rs:191-198` — `newgame_confirm()` 全仓零调用（生产走 difficulty_select），死代码 — `pub fn newgame_confirm` 无调用点 | — | 跨域重复（↔ROUND_24 D9-01） |
| D9-07 | `ui.rs` `open_ingame_menu()` — 同样零调用（生产走 jni.rs 直接 set_screen） — 死代码 | — | 跨域重复（↔ROUND_24 D9-02） |
| D9-08 | `jni.rs:1281` — 软件信息硬编码"版本 1.6.8"，无单一真值源 — `"版本 1.6.8 · 64 位正向重写版"` | — | 跨域重复（↔ROUND_24 D9-03） |
| D9-09 | `ui.rs:170-188` — difficulty_select 无条件重置 cfg（换局丢用户规则设置） — `st.cfg = [1,1,1,1,1];` | — | 跨域重复（↔ROUND_24 D9-04） |
| D9-10 | `jni.rs:1109-1132` — 联网/联机/四国/房子点击弹诚实边界对话框，已对齐 reachable≠usable — `jq_show_dialog(边界)` | — | 跨域重复（已对齐，仅登记） |

## D10 真机与设备侧（1 真 / 2 撤回 / 7 跨域重复，只读分析，未连设备）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `log.rs:102-118` — 钩子跨进程消费标记依赖 `getprop("jq.<name>_res")` 可读 + harness 复位；真机属性链失效时回退到 best-effort `remove_file`（SELinux 域无权删 shell_data_file，:91-94 自承）→ 每新进程重放 `loadsave`，把旧 autosave 读回覆盖当前配置/盘面（条件性） — `if !res.is_empty() && res != "NONE" { ... }` | P3 | 真问题（条件性，无设备实测） |
| D10-02 | 怀疑 `jq.dumpseq_done` 残留时间戳会抑制后续转储 | — | 撤回误报：新 seq（≠done）即可触发（↔ROUND_24 D10-R2） |
| D10-03 | 怀疑 `jq.<name>_res` 机制让不写 `_res` 的钩子永不触发 | — | 撤回误报：10 个 hook_triggered 调用点全写 `_res`（↔ROUND_24 D10-R1） |
| D10-04 | `rust_all.sh:358` — 真机路线 `rm -f /data/local/tmp/jq_hook_*` 不清 `jq.<name>_res`，混用两路线时残留非 NONE 抑制钩子 — `rm -f jq_hook_*; am force-stop` | — | 跨域重复（↔ROUND_24 D10-01） |
| D10-05 | `jni.rs:380-383` — `jq.dumpseq_done` 在转储内容生成前先写，setprop 失败时空值致每进程重放 — `setprop("jq.dumpseq_done",...)` 在 with_lock 前 | — | 跨域重复（↔ROUND_24 D10-02） |
| D10-06 | `e2e_touch_check.sh:12` — `prop()` 直接 `adb shell getprop` 无 `adb_ensure`，离线字符串被当属性值 — `prop(){ $A shell getprop "$1"; }` | — | 跨域重复（↔ROUND_24 D10-03） |
| D10-07 | `e2e_touch_check.sh:32-36` — tap 98 1470 为 900×1600 特化，未核 `wm size` — `tap 98 1470` | — | 跨域重复（↔ROUND_24 D10-04） |
| D10-08 | `rust_all.sh:173-176` — wait_prop 15 次无总超时保护 — `while [ $n -lt 15 ]` | — | 跨域重复（↔ROUND_24 D10-05） |
| D10-09 | FIX_QUEUE F-06 真机 183 拒绝 native 写 jq.*，与 rust_all 全程 wait_prop 路线冲突 — 真机判据 | — | 跨域重复（↔F-06） |
| D10-10 | 设备 IP 漂移 / 8 步全链 PENDING（历史，本轮未连设备，不外推） — 10.0.182.152 | — | 跨域重复（历史项） |

---

## 核验结论（对本轮主视角"配置与持久化"的逐条回答）

1. **cfg 域校验完整吗？** —— 否。JQRS1 对 turn/stage/winner/mode 都做原始域硬拒，唯独 5 个 cfg 只经 `pu8(0..=255)`（save.rs:516），而规则层一律 `==1`；脏档 cfg=2..255 会静默关闭全部规则开关。ROUND_05 回归只挡了 256 截断，未挡 2..255（D1-01，P2）。
2. **读档路径的输入态一致吗？** —— 否。`jq.loadsave` 钩子绕过了 ROUND_24 为"三个开局入口"建立的 `reset_for_new_game()`；同屏读档时 set_screen(Game) 是 no-op，旧 selected/pending 残留（D1-02，P2）。
3. **音量真值源唯一吗？** —— 否。`Ui::volume`=70 与 `FX_VOLUME`=100 双默认值（D1-03），且 FX 原子只在 board_snapshot 成功时刷新（D4-01）。
4. **配置钩子判据可信吗？** —— 不可信。`rust_all.sh:333-335` 强制消费的 `cfgtest_res` 来自恒真探针（jni.rs:432-441），把 ROUND_07 起就标注的恒真升级为门禁级假绿（D2-01，P2）。且无跨进程配置恢复判据（D2-02）。
5. **sfx_sound_load_save 实现了吗？** —— 仍未实现。全仓无 `jq_settings.txt`/`sfx_sound_load/save`，SPEC §10:304 已写"确定→持久化"但代码无载体（F-14，↔不重复 NEW）。
6. **cfg4 用户可配吗？** —— 否。SPEC §2 列 5 开关可配，GameSet 仅 4 个；cfg4 只能被代码硬编码（D9-01，P2）。
7. **JQRS1 格式可扩展吗？** —— 弱。无次版本号、字段数 16 三处硬编码（D1-04）；savetest 与 OnPause 共用生产存档路径（D6-01）。
8. **OnUpdate 真的不被调用吗？** —— 否。jni.rs:961 注释与 App.smali:349/405 的 setRenderer→onDrawFrame 调用链相反；配置钩子泵正挂在这条被注释判死的路径上（D3-01，P2）。

## Top P0

本轮无 P0（静态审计，未连设备、未跑 host 探针，按纪律不造 P0）。

## Top 优先修复（按 P 级 + 影响面）

1. **P2 — `save.rs:516` + `SPEC_HUMAN_PLAY.md:220`**：cfg 增 `{0,1}` 域校验（与 mode `:515` 对称，越域拒读），SPEC §8 头校验列表补 cfg；加 `cfg=2` 拒读回归。一处修复同时关闭 D1-01/D5-01/D3-02 三个面。
2. **P2 — `jni.rs:516-525`**：`jq.loadsave` 读档后改走 `Ui::reset_for_new_game()`（把该方法提升为 pub 或在 Ui 增 `reset_for_load`），显式清 selected/pending；加"同屏读档不留旧 pending"回归。
3. **P2 — `rust_all.sh:333-335` + `jni.rs:432-441`**：先把 cfgtest 探针改成有鉴别力不变量（`probe.cfg[4]=alt≠saved[4]` 证明写入生效，再还原自等），再保留门禁消费；否则该门禁恒绿、配置验收无意义。
4. **P2 — `ui.rs:416` / `SPEC_HUMAN_PLAY.md:56-64`**：为 cfg4 补第 5 个 GameSet 开关（或 SPEC 明确标注 cfg4 为内部固定值、移除"5 开关可配"表述），消除规格↔UI 缺口。
5. **P3 — `asset.rs:124` / `ui.rs:93` / `wgpu_thread.rs:233`**：音量默认值收敛到单一真值源，`set_ui_fx` 在 board_snapshot 失败时也用最近一次有效 UiFx 刷新（或快照失败不 return 而延迟到下一帧）。

## 方法论沉淀

- **主视角深挖 + 去重优先**：cfg/mode/JQRS1/声音持久化在 ROUND_05/08/14 已是重点，本轮逐条 `grep` ROUND_01~24 + FIX_QUEUE 去重——15 真问题均为当前文件新证据，76 条跨域重复全部标主域、不重复计真。
- **主动证伪两条高风险怀疑**：① 声音设置"确定无效/取消却确认"（实读 `settings_btn_hit` 的 `i<3?i:i+1` 映射，撤回，与 ROUND_08 W-01 一致）；② `jq.mode` 残留钩子（全仓零命中，撤回）。两条均未硬标真问题。
- **跨语言真值交叉**：`jni.rs:961` 注释的判断用 `dec_rs/smali` 的 `setRenderer`/`onDrawFrame` 调用链反证（D3-01）；配置钩子泵依赖该链，注释错误具功能误导性。
- **纪律**：100 候选 = 15 真 + 9 撤回 + 76 跨域重复，四类和 = 100（未开域 0），全部有 `文件:行`；P0=0，P1=0，P2=6，P3=9。仅只读命令，未改生产代码、未 build/test、未连设备、未提交。

---

候选总数=100，真问题=15/撤回=9/跨域重复=76/未开域=0。
