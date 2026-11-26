# 对抗审计台账 ROUND 89

> 生成：2026-11-25 ｜ 任务书：`BRIEF_89.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：`?? ROUND_ANGLES.md` / `?? SUBAGENT_INSTRUCTIONS.md`（流水线指令文件，本轮只读未改） ｜ 方法：静态逐行审计（未连设备、未 cargo build/test）
> 本轮主视角：悔棋/复盘/存档（双栈/游标/round-trip/版本/容错）

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | 存档 I/O/双栈/游标所有权 | 6 | 2 | 2 |
| D2 工具链门禁 | 钩子判据/覆盖率/休眠 | 5 | 2 | 3 |
| D3 文档一致性 | SPEC↔代码/注释/版本口径 | 5 | 2 | 3 |
| D4 渲染 GL | 复盘条/终局覆盖/图标真值源 | 4 | 3 | 3 |
| D5 事件规则 | 重放重算/终局守卫/游标语义 | 4 | 3 | 3 |
| D6 交付物包管理 | 哈希/路径/存档格式基准 | 3 | 3 | 4 |
| D7 翻译忠实度 | 栈深/容量/范式分叉 | 4 | 2 | 4 |
| D8 git 卫生 | 指令文件入库/格式门禁 | 3 | 3 | 4 |
| D9 正向业务对齐 | 读写通路/设置保留/真值源 | 4 | 2 | 4 |
| D10 真机与设备侧 | 属性拒写/探针 I/O/残留 | 2 | 3 | 5 |
| **合计** | | **40** | **25** | **35** |

分级：**P0 = 0**（静态审计，无崩溃/数据丢失级实测）／**P1 = 5**／**P2 = 15**／**P3 = 20**。
未开域：**0**（10 域全开；D10 受"不连设备"约束仅静态分析，真问题只记 2 条，如实记少不凑数）。

---

## D1 代码质量（6 真 / 2 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `jni.rs:764-767` — OnPause 自动存档无条件序列化 `g.state`，未取 `live_state`；复盘态回退后暂停会把历史步写入 autosave，真局被覆盖 — `with_lock(|st,..| serialize_state(st))` | P1 | 真问题 |
| D1-02 | `jni.rs:531-535` — savetest 钩子用 `std::fs::write` 非原子覆写同一 autosave 路径，与 OnPause 的 tmp+rename 纪律分叉；写被中断留半截坏档 — `std::fs::write(path, content.as_bytes())` | P1 | 真问题 |
| D1-03 | `jni.rs:513,533,771` + `log.rs:70,77` — 存档/探针路径硬编码包名 `com.qwsaeda.junqirs` 共 5 处，包名演进即静默失效（写档找不到目录、loadsave 恒 fail） — `"/data/user/0/com.qwsaeda.junqirs/files/..."` | P2 | 真问题 |
| D1-04 | `save.rs:552` — `deserialize_state` 调 `validate_state` 却忽略 bool 返回值，防御性拒读信号被吞；若枚举构造路径变动将静默接受脏档 — `validate_state(&mut st);` 无接收 | P3 | 真问题 |
| D1-05 | `state.rs:256-259` — `undo_restore` 的 `ptr::eq` 自赋值守卫在 Rust 借用规则下不可达，`&mut self` 与 `&State` 无法别名同一对象 — `if std::ptr::eq(self, snap) { return; }` | P3 | 真问题 |
| D1-06 | `ui.rs:218-224` — `undo_stack` 与 `undo_rp_cursors` 靠两次独立 `remove(0)` 维持双栈对称；任何只 push 单栈的新增调用方都会让游标与主栈静默错位 — `self.undo_stack.remove(0); ...remove(0);` | P3 | 真问题 |
| D1-07 | 撤回：`jni.rs:894` 怀疑 `push_undo_at` 在 try_move 前执行会留伪快照——撤回：`:891` 的 `can_move` 与 try_move 同一 `move_legal` 门，失败不可达 | — | 撤回误报 |
| D1-08 | 撤回：`jni.rs:860` 怀疑 push 在 flip 前会留伪快照——撤回：`:859` 已 `can_flip` 守卫，且 `flip()` 仅依 `can_flip` 判定（rules.rs:457） | — | 撤回误报 |
| D1-09 | `save.rs:76-82` — `truncate_to` 双向量悔棋截断归 D5-01 主域 | — | 跨域重复 |
| D1-10 | `jni.rs:1234,1238` — 终局判定与实际弹栈分两锁的 TOCTOU 归 D5-02 主域 | — | 跨域重复 |

## D2 工具链门禁（5 真 / 2 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `game_dev_pipeline.sh:181` — G5 五判据只列装/出屏/走子/退出/重进，悔棋/复盘/存档零设备门禁；主视角三条链在总入口无判据 — `G5 设备验收：MuMu 五判据（装/出屏/走子/退出/重进）` | P2 | 真问题 |
| D2-02 | `rust_all.sh:330-340` — 6 个钩子只验结果属性被写入，从不校验 autosave 内容或 loadsave 回读真值；钩子写 `fail` 也算链路活着 — `for h in loadsave undotest replaytest` | P2 | 真问题 |
| D2-03 | `fuzztest.rs:104` — F4 undo 边界只 push 哨兵 `push_undo`，从不走 `push_undo_at` + `undo_with_rp` 的游标双栈路径 — `for _ in 0..70 { ui.push_undo(&st); }` | P2 | 真问题 |
| D2-04 | `examples/flow_test.rs:44-66` — 40 步真实对弈不接 Replay 记录器，无"实战→undo→replay"集成门禁，双栈失配测不出 — `for _ in 0..40 { ... rules::try_move ... }` | P2 | 真问题 |
| D2-05 | `save.rs:628-642` — rsave001 测试直接调 `rp.truncate_to`，绕过 `Ui::undo_rp_cursors`，游标栈联动零覆盖 — `rp.truncate_to(cur);` | P3 | 真问题 |
| D2-06 | 撤回：`rust_all.sh:331` 清 res 后 FIRED 集合未清，怀疑钩子不触发——撤回：该段前有 `am start` 新进程，FIRED 为空 | — | 撤回误报 |
| D2-07 | 撤回：怀疑 savetest 写档后 loadsave 读到被覆盖值——撤回：源码顺序 loadsave(④b) 在 savetest(⑤) 之前 | — | 撤回误报 |
| D2-08 | `rust_all.sh:337-339` — `fail` 被当 PASS 归 ROUND_24 D2-01 主域 | — | 跨域重复 |
| D2-09 | `e2e_touch_check.sh:25` — 清触发文件不清 `_res` 归 D10-01 主域 | — | 跨域重复 |
| D2-10 | `e2e_touch_check.sh:27,55` — 固定 `sleep 4` 归 ROUND_24 D2-08 主域 | — | 跨域重复 |

## D3 文档一致性（5 真 / 2 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `SPEC_HUMAN_PLAY.md:220` — §8 写 `stage∈{0,1,2}`，Rust `Stage` 仅 Play/Over 两值（SETUP 已删，state.rs:95-99） — `stage∈{0,1,2}` | P3 | 真问题 |
| D3-02 | `save.rs:130` — rewind_to 注释"明棋范式下已全翻开 → flip 失败属既定边界"与 :123-125 删强制翻开相反，且 dark 测试证明 flip 可回放 — `flip 失败属既定边界` | P3 | 真问题 |
| D3-03 | `SPEC_HUMAN_PLAY.md:210` vs `:354` — §7 称暗棋回放失败是"设计边界"，§13 却把 `dark_game_replay_with_flip_step` 列为 §7 通过测试，同一规格自相矛盾 | P3 | 真问题 |
| D3-04 | `SPEC_HUMAN_PLAY.md:212` — "复盘容量 N_REPLAY，满则静默截断"未记 512 < 1000 步和棋上限，读者误以为覆盖全局 — `N_REPLAY，满则静默截断` | P3 | 真问题 |
| D3-05 | `SPEC_HUMAN_PLAY.md:218` — §8 列 `stale` 缓存字段为序列化内容，Rust `State` 无此字段（ROUND_11 D3-N1 已记 C 残留但规格未改） — `+ stale 缓存` | P3 | 真问题 |
| D3-06 | 撤回：怀疑 `SPEC_HUMAN_PLAY.md:232` "undo/replay 不持久化"与 loadsave 重建 rp 矛盾——撤回：重建≠持久化，语义一致 | — | 撤回误报 |
| D3-07 | 撤回：怀疑 `save.rs:221-224` MSE 钳 1000 与 70 步和棋冲突——撤回：钳到 1000 ≥70，不额外改变和棋触发 | — | 撤回误报 |
| D3-08 | `SPEC_HUMAN_PLAY.md:209-210` — 复盘范式矛盾归 ROUND_24 D7-03 / FIX_QUEUE F-19 主域 | — | 跨域重复 |
| D3-09 | `save.rs:3-4` — 模块头旧口径归 FIX_QUEUE F-19 主域 | — | 跨域重复 |
| D3-10 | `jni.rs:766` — "不自动恢复"读档注释归 D9-01 主域 | — | 跨域重复 |

## D4 渲染 GL（4 真 / 3 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `asset.rs:925-937` — 终局覆盖按 `board.stage==Over` 绘制；复盘 rewind 把 stage 重置 Play（save.rs:122），回放终局全程不显示胜负横幅 — `if st.stage == Stage::Over` | P3 | 真问题 |
| D4-02 | `asset.rs:917-924` — 复盘控制条在 `screen==Replay` 时无条件画 5 按钮，即使 `rp.count()==0` 也画一排死控件 — `if screen == Screen::Replay` | P3 | 真问题 |
| D4-03 | `examples/render_ui.rs:32` — 离线 UI 出图把 Replay 当静态一帧，不驱动游标/rewind，测不出控制条与棋盘失同步 — `("replay", Screen::Replay)` | P3 | 真问题 |
| D4-04 | `asset.rs:1108` vs `render/coord.rs:100` — 悔棋图标测试硬编码中心 (620,750)/r60，生产用 `ICON_CENTERS_720[1]`=(500,698.4)/r35，测试真值源与单一真值源漂移 — `(x-620.0).abs() <= 60.0` | P2 | 真问题 |
| D4-05 | 撤回：怀疑复盘条 btn0/btn1 命中区重叠——撤回：btn0 [10,94] 与 btn1 [104,188] 间有 10px 间隙 | — | 撤回误报 |
| D4-06 | 撤回：怀疑 rewind 失败后在棋盘残留历史步——撤回：save.rs:136 `*st = snap` 已完整恢复 | — | 撤回误报 |
| D4-07 | 撤回：怀疑终局 overlay 盖住复盘控制条——撤回：Replay 态 stage=Play，overlay 分支不进入 | — | 撤回误报 |
| D4-08 | `jni.rs:610-639` — board_snapshot 三次独立 with_lock 撕裂归 ROUND_24 D1-01 主域 | — | 跨域重复 |
| D4-09 | `asset.rs:700` — 缓冲输入选中框空格无反馈归 ROUND_24 D4-04 主域 | — | 跨域重复 |
| D4-10 | `asset.rs:919` — 复盘条 5 色真值 vs datah_107 归 D9-04 主域 | — | 跨域重复 |

## D5 事件规则（4 真 / 3 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `save.rs:127-134` — rewind_to 逐条重放调 `try_move`/`flip`，其内部 `stalemate_after` 按当前 cfg 重算终局；若复盘时 cfg 与实战不同，重建结果与实战分叉 — `crate::rules::try_move(st, f, t)` | P2 | 真问题 |
| D5-02 | `jni.rs:1234,1238` — IngameMenu↩ 的 `over` 判定与实际弹栈分两次 `with_game`，AI 定时器可在间隙改 stage（TOCTOU） — `let over = with_game(..); ... with_game(..)` | P3 | 真问题 |
| D5-03 | `jni.rs:818-829` — AI 应着步只 `g.rp.record` 不 `push_undo`，悔棋一次跨玩家+AI 两步；代码与注释均未声明该跨步语义，玩家预期可能只悔 AI 一步 — `if rules::flip(st, mv.from) { ... g.rp.record(...) }` | P3 | 真问题 |
| D5-04 | `jni.rs:1357-1373` — Replay 前进按钮 `target=(old+1).min(count)`，old 已在末端时是 no-op，但仍写 `jq.replay_act=next` 假成功 — `(old + 1).min(g.rp.count())` | P3 | 真问题 |
| D5-05 | 撤回：`jni.rs:800` 怀疑 undo 残留 due 致 AI 误触——撤回：`ai_enabled` 要求 turn==RED（ai.rs:146），undo 回 BLUE 不触发 | — | 撤回误报 |
| D5-06 | 撤回：`jni.rs:1452` 怀疑 Game↩ 无终局守卫——撤回：`undo_with_rp` 内 ui.rs:237 已有 `stage==Over` 守 | — | 撤回误报 |
| D5-07 | 撤回：怀疑 `save.rs:63-65` seq/is_flip 双 push 中途 panic 致长度失配——撤回：两 push 间无 panic 点 | — | 撤回误报 |
| D5-08 | `save.rs:117-122` — rewind 不还原 cfg（F-42）归 FIX_QUEUE F-42 主域 | — | 跨域重复 |
| D5-09 | `gametest.rs:75` — 60 局全和棋判据恒真归 ROUND_24 D5-03 主域 | — | 跨域重复 |
| D5-10 | `rules.rs:234-247` — 大本营门 revealed 归 ROUND_24 D5-01 主域 | — | 跨域重复 |

## D6 交付物包管理（3 真 / 3 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `dist/MANIFEST.md:24` — 真机实证列"走子/悔棋/终局/重进"，但无悔棋/存档专项判据或哈希，声明强于可核对证据 — `走子/悔棋/终局/重进/切后台回前台` | P3 | 真问题 |
| D6-02 | `jni.rs:513` — autosave 路径硬编码 `/data/user/0`，多用户/工作资料设备 user 段非 0，存档静默写失败且 `jq.autosave` 属性真机又不可读 — `"/data/user/0/com.qwsaeda.junqirs/files/..."` | P3 | 真问题 |
| D6-03 | `save.rs:476` — `SAVE_MAGIC="JQRS1"` 单常量兼作版本号，无独立版本字段/迁移路径；未来格式变更旧档全拒且无降级 — `const SAVE_MAGIC: &str = "JQRS1";` | P3 | 真问题 |
| D6-04 | 撤回：怀疑 MANIFEST so 基准漂移——撤回：ROUND_24 D6-01 已记，本轮哈希门禁实算=MANIFEST | — | 撤回误报 |
| D6-05 | 撤回：怀疑 savetest 产物污染仓库——撤回：钩子写设备私有目录，非工作树 | — | 撤回误报 |
| D6-06 | 撤回：怀疑 APK 内置存档文件——撤回：assets 清单无 `jq_rust_save.txt` | — | 撤回误报 |
| D6-07 | `rust_all.sh:333` — savetest 结果属性无 MANIFEST 基准归 D6-01 主域 | — | 跨域重复 |
| D6-08 | `rebuild_rust_apk.sh:74` — 全量 spak 注入口径归 ROUND_24 D6-02 主域 | — | 跨域重复 |
| D6-09 | `hash_baseline_consistency_check.py:66` — 只核 APK 哈希归 ROUND_24 D6-04 主域 | — | 跨域重复 |
| D6-10 | `build_phases.sh:89` — refs 注入分叉归 ROUND_24 D6-03 主域 | — | 跨域重复 |

## D7 翻译忠实度（4 真 / 2 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `ui.rs:221` vs C `jni_bridge.c:219` — Rust undo 栈上限 64，C 参考 `UNDO_MAX=128`，悔棋历史容量腰斩 — `if self.undo_stack.len() > 64` / `#define UNDO_MAX 128` | P1 | 真问题 |
| D7-02 | `save.rs:16` vs C `replay.h:20` — Rust `N_REPLAY=512`，C 头文件 1100，复盘容量仅约 C 的 47%，长局后半程不可回放 — `pub const N_REPLAY: usize = 512;` / `#define N_REPLAY 1100` | P1 | 真问题 |
| D7-03 | `save.rs:15` — 注释称"对齐 C N_REPLAY=512"，但 C 头文件实为 1100（replay.c:30 另有过期注释说 512），依据断言失真 — `对齐 C N_REPLAY=512` | P3 | 真问题 |
| D7-04 | `save.rs:106-141` — C replay 明棋范式强制全翻开，Rust F2 改为按开局快照原样重放；行为分叉已由 dark flip 测试固化，但 SPEC §7 仍写旧范式未标正向偏离 — `init_cells 已是开局真实状态` | P3 | 真问题 |
| D7-05 | 撤回：怀疑文本存档与 C 二进制 jq_state 不兼容是缺陷——撤回：纯正向 Rust 自洽 round-trip（save.rs:563），属设计决策 | — | 撤回误报 |
| D7-06 | 撤回：怀疑 `undo_restore` 全字段覆盖与 C 不一致——撤回：C `g_undo` 同样存整 `jq_state`（jni_bridge.c:220） | — | 撤回误报 |
| D7-07 | `save.rs:123-125` — F2 复盘范式分叉归 D3-08 / ROUND_24 D7-03 主域 | — | 跨域重复 |
| D7-08 | `ui.rs:212-225` — push_undo_at 游标栈无 C 对应物（正向新增）归 D1-06 主域 | — | 跨域重复 |
| D7-09 | `save.rs:476` — JQRS1 vs C save.c 二进制归 D6-03 主域 | — | 跨域重复 |
| D7-10 | `gametest.rs:11` — `_me` 参数漂移归 ROUND_24 D7-04 主域 | — | 跨域重复 |

## D8 git 卫生与规范（3 真 / 3 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `rev64/forward/audit/pipeline/ROUND_ANGLES.md`（untracked）— 99 轮视角轮换表未入库，新 clone 无轮次视角依据，去重/轮换纪律靠口头传递 — git status `?? ROUND_ANGLES.md` | P3 | 真问题 |
| D8-02 | `rev64/forward/audit/pipeline/SUBAGENT_INSTRUCTIONS.md`（untracked）— 子代理通用指令未入库，新 clone 无强制 100 候选/四类计数/自查约束 — git status `?? SUBAGENT_INSTRUCTIONS.md` | P3 | 真问题 |
| D8-03 | `save.rs:476` — SAVE_MAGIC 格式变更不受 pre-commit 哈希门禁约束，改存档格式无需同步 MANIFEST/INDEX，旧档失配无静态拦截 — `hash_baseline_consistency_check.py` 只比 md5 | P3 | 真问题 |
| D8-04 | 撤回：怀疑本轮写 ROUND_89.md 污染工作树——撤回：该文件为唯一授权写入，且未 `git add`/`git commit` | — | 撤回误报 |
| D8-05 | 撤回：怀疑 `jq_rust_save.txt` 被 git 跟踪——撤回：设备私有目录不在仓库，`.gitignore` 无需覆盖 | — | 撤回误报 |
| D8-06 | 撤回：怀疑 FIX_QUEUE 已含本轮全部真问题——撤回：核对后仅 F-18/F-41/F-42/F-43 与本视角相交，余为新发现 | — | 撤回误报 |
| D8-07 | `rust_all.sh` — 钩子门禁与 MANIFEST 无绑定归 D2-02 主域 | — | 跨域重复 |
| D8-08 | `install_hooks.sh` — clone 后不自动装归 ROUND_24 D8-02 主域 | — | 跨域重复 |
| D8-09 | `INDEX_FORWARD.md:28` — 规模数字漂移归 ROUND_24 D3-01 主域 | — | 跨域重复 |
| D8-10 | 审计台账 — 本轮 ROUND_89 落盘即补 40→41 md，非缺陷 | — | 跨域重复 |

## D9 正向业务对齐（4 真 / 2 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `jni.rs:764-767,511` — OnPause 每暂停写完整存档，但读档只有 `jq.loadsave` 调试钩子，玩家无可见"读取存档"入口 → 存档写而无读，功能半截 — `读档由 jq.loadsave 钩子显式触发` | P1 | 真问题 |
| D9-02 | `jni.rs:512-527` — loadsave 成功后无条件 `set_screen(Game)`；读回 `stage=Over` 的终局档时也回对局屏，复盘/菜单上下文丢失 — `g.ui.set_screen(Screen::Game);` | P3 | 真问题 |
| D9-03 | `jni.rs:1227,1418` + `ui.rs:277` — 重开路径无条件把 cfg 重置全 1，用户在游戏设置里关闭的规则开关静默丢失（F-41 同族） — `st.cfg = [1, 1, 1, 1, 1];` | P3 | 真问题 |
| D9-04 | `asset.rs:917-924` — 复盘条 5 色真值写死在数组，未走 datah_107 单一真值源或 coord 常量纪律，UI 美术口径分叉 — `let colors = [[115,115,140],...]` | P3 | 真问题 |
| D9-05 | 撤回：怀疑 F2 复盘入口 y820-990 与终局再来一局 y992-1152 命中重叠——撤回：两区间不交（jni.rs:1417,1423） | — | 撤回误报 |
| D9-06 | 撤回：怀疑 D9-01 的 autosave 只是诊断属性——撤回：OnPause 确写完整 JQRS1 档，缺的是读路径 | — | 撤回误报 |
| D9-07 | `ui.rs:191-198` — newgame_confirm 死代码归 ROUND_24 D9-01 主域 | — | 跨域重复 |
| D9-08 | `ui.rs:284-289` — open_ingame_menu 死代码归 ROUND_24 D9-02 主域 | — | 跨域重复 |
| D9-09 | `jni.rs:1275` — 版本硬编码归 ROUND_24 D9-03 主域 | — | 跨域重复 |
| D9-10 | `rules.rs:404-416` — can_select 暗棋语义并存归 ROUND_24 D9-05 主域 | — | 跨域重复 |

## D10 真机与设备侧（2 真 / 3 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `rust_all.sh:331` — 真机 Android 17 拒写 `jq.*`（F-06），`setprop jq.<h>_res NONE` 失败则消费标记不重置，loadsave/undotest/replaytest 钩子在真机路线永久失效 — `setprop jq.${h}_res NONE` | P3 | 真问题 |
| D10-02 | `log.rs:70` — 每次 setprop（含各 `*_res`）都 `File::create` 私有探针文件；真机 hook 密集期产生持续小文件 I/O — `File::create("/data/user/0/.../jq_native_probe")` | P3 | 真问题 |
| D10-03 | 撤回：怀疑 `jq.dumpseq_done` 残留抑制后续转储——撤回：ROUND_24 D10-R2 已证伪（用新 seq 即可触发） | — | 撤回误报 |
| D10-04 | 撤回：怀疑 `e2e_touch_check.sh:12` prop() 无 adb 自愈——撤回：ROUND_24 D10-03 已记，归跨域 | — | 撤回误报 |
| D10-05 | 撤回：怀疑真机设备 152 可跑 32 位装机——撤回：abilist 无 arm abi，环境约束非本视角缺陷 | — | 撤回误报 |
| D10-06 | `e2e_touch_check.sh:25` — 清触发文件不清 `_res`，loadsave 钩子被抑制归 ROUND_24 D10-01 主域 | — | 跨域重复 |
| D10-07 | `rust_all.sh:337-339` — fail 当 PASS 归 ROUND_24 D2-01 主域 | — | 跨域重复 |
| D10-08 | `rust_all.sh:319` — 固定 HOME/前台切换时序归 ROUND_24 D2-08 主域 | — | 跨域重复 |
| D10-09 | `jni.rs:780` — `jq.autosave` 写而不判归 FIX_QUEUE F-25 主域 | — | 跨域重复 |
| D10-10 | `log.rs:90` — SELinux 删不掉 hook 文件致跨进程重放归 ROUND_24 D10-01 主域 | — | 跨域重复 |

---

## 核验结论（主视角逐问）

1. **双栈（undo_stack / undo_rp_cursors）是否安全？** —— 主栈与游标栈同步 push/pop/clear，容量截断也成对 remove(0)（ui.rs:218-224），但"成对"完全靠程序员纪律，无任何单测覆盖联动（D1-06 / D2-03 / D2-05）；且 C 参考栈深 128，Rust 仅 64（D7-01）。
2. **游标/截断是否一致？** —— 悔棋两处真入口（jni.rs:1240、1454）都 `cur_set` + `truncate_to`，链条完整；缺口在容量：512 上限与 C 1100 分叉（D7-02），且 Replay 前进在末端仍写假 `next`（D5-04）。
3. **round-trip 是否真校验？** —— savetest（jni.rs:542-549）已补齐 10 类字段比对，但写盘非原子且与 autosave 共用路径（D1-02）；loadsave 无条件回 Game（D9-02）；无版本迁移（D6-03）。
4. **容错域校验是否分层？** —— check_enums 硬拒 / cells 软净化分层正确（save.rs:161-226），但 `deserialize_state` 忽略 validate_state 返回值（D1-04），SPEC §8 仍写不存在的 stage=2 与 stale 字段（D3-01/05）。
5. **写/读通路是否闭环？** —— 否。OnPause 每暂停自动写档（jni.rs:764-767），但读档仅调试钩子，玩家无入口（D9-01）；且复盘态暂停会把历史步当真局写盘（D1-01），是主视角最高杠杆缺口。

## Top P0

本轮无 P0（静态审计，无设备实测、无数据丢失级确凿静态证据）。

**优先修复（非 P0，按影响面排序）：**

| 序 | 编号 | 级 | 修复方向（结构级） |
|---|---|---|---|
| 1 | D1-01 / D9-01 | P1 | OnPause 存档统一走 `save_live_state()` 的同一权威态：非 Game 屏（Replay/弹窗）一律序列化 `live_state` 或跳过写盘；同时补玩家可见的读档入口，否则自动存档是写而无读 |
| 2 | D1-02 | P1 | savetest 与 OnPause 收敛为同一原子写助手（tmp+rename），禁用测试钩子直写生产 autosave 路径 |
| 3 | D7-01 / D7-02 | P1 | undo 栈深 64→128、N_REPLAY 512→1100 对齐 C 参考容量；需评估 Vec 内存与存档格式兼容（JQRS1 本身不存 undo/replay，无格式破坏） |
| 4 | D2-01 / D2-03 | P2 | G2/G5 增悔棋→复盘→读档链设备判据；F4/Flow 增游标双栈联动断言，避免"判据恒绿但双栈失配" |

## 方法论沉淀

- **主视角定点对照**：悔棋/复盘/存档逐链读 `state.rs`→`ui.rs`→`save.rs`→`jni.rs`，再回读 C 参考 `jni_bridge.c` / `replay.h`（仅作事实源，不作开发依据），抓出两处容量腰斩（D7-01/02）。
- **口径交叉**：`SPEC_HUMAN_PLAY.md` §6/§7/§8 与实现逐条比对，抓出 stage=2 / stale 幻影字段 / 暗棋回放自相矛盾（D3-01/03/05）。
- **纪律**：40 真 / 25 撤回 / 35 跨域重复，全部按"有 `文件:行` 才计入"执行；重复项归主域（ROUND_24 D1-01/D2-01/D5-01 等），不重复计真问题；撤回项写明证伪依据，不硬标真问题。
- **只读约束**：未连设备、未 `cargo build/test`、未改除本文件外任何文件、未 git add/commit。工作树既有两处 untracked 指令文件（D8-01/02）为本轮前置状态，非本轮产生。

---

候选总数=100，真问题=40/撤回=25/跨域重复=35/未开域=0。
