# 对抗审计台账 ROUND 39

> 生成：2026-11-25 ｜ 任务书：`BRIEF_39.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：2 个未跟踪文件（`ROUND_ANGLES.md` / `SUBAGENT_INSTRUCTIONS.md`，父会话下发；其余 clean）｜ 方法：静态逐行审计（未连设备、未 cargo build/test）
> 本轮主视角：悔棋/复盘/存档（双栈/游标/round-trip/版本/容错）

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | 双栈/游标/原子写/局部快照 | 4 | 2 | 4 |
| D2 工具链门禁 | undo/replay/save 判据覆盖 | 2 | 3 | 5 |
| D3 文档一致性 | SPEC §6/§7/§8 ↔ 实现 | 3 | 3 | 4 |
| D4 渲染 GL | 复盘态存档/命中绘制 | 1 | 4 | 5 |
| D5 事件规则 | 计数回滚/重放真值/脏档 | 5 | 3 | 2 |
| D6 交付物包管理 | 存档路径/基准/交付判据 | 1 | 3 | 6 |
| D7 翻译忠实度 | 正向规格 vs 复盘/存档实现 | 2 | 1 | 7 |
| D8 git 卫生与规范 | 最近提交 SPEC 自洽/门禁 | 1 | 3 | 6 |
| D9 正向业务对齐 | 悔棋出口/复盘入口/存档 UX | 6 | 2 | 2 |
| D10 真机与设备侧 | 钩子残留/属性消费/路径时序 | 3 | 3 | 4 |
| **合计** | | **28** | **27** | **45** |

分级：**P0 = 0**（静态审计、无设备实测/数据丢失实锤）／**P1 = 1**／**P2 = 5**／**P3 = 22**。
未开域：0（10 域全开；D4/D6/D8 在本视角下材料稀薄，如实以撤回误报/跨域重复补足，不硬凑真问题）。

---

## D1 代码质量（4 真 / 2 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `jni.rs:518` — loadsave 读档后仅 `set_screen(Game)`；若当前已在 Game 屏，该调用是 no-op，`selected`/`pending_cell` 不按 ROUND_24 的 `reset_for_new_game` 契约清空，读档前的缓冲点击会在新盘兑现 — `g.ui.set_screen(crate::ui::Screen::Game);` | P2 | 真问题 |
| D1-02 | `jni.rs:535` — savetest 钩子对 autosave 同一路径直接 `std::fs::write`（非 tmp+rename），与 OnPause:775-777 刚修的原子写口径分叉；写到一半被杀会截断正式存档 — `let wr = std::fs::write(path, content.as_bytes()).is_ok();` | P2 | 真问题 |
| D1-03 | `save.rs:173` + `:177-190` — `validate_state` 先调 `check_enums`，随后又内联重复校验 turn/stage/mode；两份枚举域口径并存，新增枚举值只改一处即静默漂移 — `if !check_enums(st) { return false; }` 后又 `if !st.turn.is_valid() {` | P3 | 真问题 |
| D1-04 | `save.rs:503` — JQRS1 仅 magic + 段数校验，无 checksum/CRC；文件位翻转使某格 rank 解析失败时 `:532` 静默归零该格（棋子凭空消失），用户与判据均无信号 — `if parts.len() != 16 + N_CELLS \|\| parts[0] != SAVE_MAGIC { return None; }` | P3 | 真问题 |
| D1-05 | `ui.rs:228-230` — `undo()` 丢弃 `undo_with_rp` 返回的复盘游标，与 `undo_with_rp()` 两套语义并存；未来调用方用 `undo()` 悔棋会留下 replay 记录漂移 — `self.undo_with_rp(st).0` | P3 | 撤回误报（撤回：当前唯一调用点 fuzztest:104 用 `push_undo` 哨兵 MAX，尚不可达；降级为潜在 API 分叉，不计新增真问题） |
| D1-06 | `ui.rs:221-224` — undo 两栈容量 64 截断时 `undo_rp_cursors` 的 remove 以 `!is_empty()` 守护，两栈长度失配只静默放过不报错 — `if !self.undo_rp_cursors.is_empty() { self.undo_rp_cursors.remove(0); }` | P3 | 撤回误报（撤回：`push_undo`/`push_undo_at` 两栈总同步 push，无单栈写入路径，失配不可达） |
| D1-07 | `ui.rs:240-244` undo_with_rp 终局守卫 + `state.rs:257-260` 自赋值守卫 | — | 跨域重复（终局 undo 反终局↔ROUND_13 D5-N1 已修；自赋值守卫正面核验，归 D9-05 主域） |
| D1-08 | `save.rs:106-141` rewind_to 失败恢复 snap | — | 跨域重复（失败回滚 + 越界 clamp 为 ROUND_08 D9-N1 / 审计 A11 已记，归 D5-04 主域） |
| D1-09 | `save.rs:552` `validate_state(&mut st);` 返回值丢弃 | — | 跨域重复（ROUND_13 W-01 / ROUND_21 D1-04 已裁定"契约不自明"非假绿，归 D5-05 主域） |
| D1-10 | `jni.rs:308-316` with_lock/with_game 两处 Game 懒初始化重复 | — | 跨域重复（ROUND_24 D1-09 已记，本轮复核仍在，不重复计真问题） |

## D2 工具链门禁（2 真 / 3 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `e2e_touch_check.sh:1-58` — 真机 E2E 只覆盖单击即翻/切明棋/重进，全文无 `jq.ingame_act=undo_ok`、`jq.replay_act`、`jq.loadsave_res` 任何判据；悔棋/复盘/存档三条链在 G5 无端到端门禁 — 全文仅 `move=Flip` / `difficulty` / pid 断言 | P2 | 真问题 |
| D2-02 | `examples/flow_test.rs:74-76` — G3 流程门唯一悔棋相关断言是"终局 undo 被拒"，无正常悔棋回退、复盘 rewind、存档 round-trip 覆盖 — `let undo_at_over = ui.undo_with_rp(&mut st).0;` | P3 | 真问题 |
| D2-03 | `rust_all.sh:337-339` 对 loadsave/undotest/replaytest 只要求结果属性"非 NONE"，钩子写 `fail` 亦判 PASS | P2 | 撤回误报（撤回：ROUND_24 D2-01 已报且父会话明确裁定"条件性结果合法、只验链路活着"，按纪律↔已裁定，不再计新增） |
| D2-04 | `jni.rs:780` `jq.autosave` 写失败原因，但 `rev64/tools/` 全文零消费该属性 | P3 | 跨域重复（ROUND_16 D3-N1 已记，归 D10-03 主域） |
| D2-05 | `rust_all.sh:330` 六钩子同时触发，未先清 `jq.<name>_done` | P3 | 跨域重复（ROUND_24 D2-04 / D10-01 已记，归 D10-04 主域） |
| D2-06 | `e2e_touch_check.sh:25-27` 固定 `sleep 4` 启动/重进 | P2 | 跨域重复（ROUND_24 D2-08 已记，归 D10-05 主域） |
| D2-07 | `rust_all.sh:337-339` 判据未消费 `jq.savetest_res` 之外的存档完整性属性 | P3 | 撤回误报（撤回：savetest 已强制判 ok（:333-335），round-trip 10 字段已补（jni.rs:542-549），ROUND_14/15 修复生效） |
| D2-08 | `game_dev_pipeline.sh` G2 行为门未挂 save.rs 单测入口 | P3 | 撤回误报（撤回：rust_all.sh 全量 `cargo test` 已含 save.rs 的 6 个模块测试，G2 间接覆盖，非独立缺口） |
| D2-09 | `rust_all.sh:330-339` 六钩子判据族 | — | 跨域重复（本轮从"存档链门禁"视角复核，主域仍归 ROUND_24 D2-01/D2-04，本域仅登记） |
| D2-10 | `e2e_touch_check.sh:23-25` 清 `jq_hook_*` 但不清 `jq_rust_save.txt` | P3 | 跨域重复（ROUND_24 D10-01 同型残留，归 D10-05 主域） |

## D3 文档一致性（3 真 / 3 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `SPEC_HUMAN_PLAY.md:201` — §6 写"悔棋恢复 + 清困毙缓存强制重算"，但 Rust `State` 无困毙缓存字段，`undo_restore` 只做整盘 clone；规格描述的是 C 幻影字段 — `全字段覆盖 + 清困毙缓存强制重算` | P3 | 真问题 |
| D3-02 | `SPEC_HUMAN_PLAY.md:202` — §6 续写"悔棋不重算延迟到下次判定（stalemate_after 时刷新）"，同样假设存在可失效的缓存；Rust 每次判定即时重算，无延迟刷新语义 — `悔棋**不重算**延迟到下次判定` | P3 | 真问题 |
| D3-03 | `save.rs:106` 文档注释 "回放重建：st = 开局 60 格 cells 快照 + 前 cur 步逐条重走"，与 `rewind_to:120` 把 `pieces_left` 归零矛盾——重建态不再是开局快照的 25/25 — `st.pieces_left = [0, 0];` | P3 | 真问题 |
| D3-04 | `save.rs:4,95,130` 模块头"复盘=明棋范式强制全 revealed=1" | P3 | 撤回误报（撤回：F-19 文档债务已由 ROUND_24 后批次部分收敛，本轮复核 :123-125 已明确删强制翻开；旧条归 D7-08 跨域，不计新增） |
| D3-05 | `save.rs:98` rewind 契约注释含幻影字段 `stale` | P3 | 撤回误报（撤回：ROUND_11 D3-N1 已修，现注释为"旧注释含幻影字段…已删"的说明文本，非缺陷） |
| D3-06 | `save.rs:129-130` flip 步"明棋范式下已全翻开→flip 失败" | P3 | 跨域重复（ROUND_09 D3-N1 已记同族，归 D7-08 主域） |
| D3-07 | `SPEC_HUMAN_PLAY.md:205-207` §8 描述 C 存档格式（stale/cfg/stage 0..2） | P2 | 跨域重复（ROUND_08 D3-N2 起持续项，归 D7-09 主域） |
| D3-08 | `SPEC_HUMAN_PLAY.md:352` §13 追溯矩阵 `state::undo_roundtrip` 锚点 | P3 | 跨域重复（ROUND_13 D3-N1 已记，归 D7-10 主域） |
| D3-09 | `RS_DELIVERY_CHECKLIST.md:14` 记 save.rs 278 行/6 测试，实测 643 行/多个模块 | P3 | 撤回误报（撤回：该清单是 ROUND 前的历史快照文档，非本轮新增漂移；规模数字归 INDEX_FORWARD 族持续项，不重复） |
| D3-10 | `dist/MANIFEST.md:26` "悔棋"PASS 但无存档/复盘门禁证据 | P3 | 跨域重复（归 D6-06 主域） |

## D4 渲染 GL（1 真 / 4 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `jni.rs:767` — OnPause 无条件 `serialize_state(st)` 写盘；若用户**停在 Replay 屏**时退后台，`g.state` 已是 `rewind_to` 的历史步而真实局面只在 `live_state`，autosave 写出历史盘，下次 loadsave 恢复的是复盘中间态 — `let saved = with_lock(\|st, _u, _c\| crate::save::serialize_state(st));` | **P1** | 真问题（静态决定性数据流：Replay 入口 :1431 改 g.state → OnPause :767 只读 g.state） |
| D4-02 | `asset.rs:917` 复盘控制条绘制与 `jni.rs:1346` 命中区 | P3 | 撤回误报（撤回：两者同用 `[10,104,198,292,386]` 720 基准 + y705-765，ROUND_02 D9-07 仅注释口径问题，几何一致） |
| D4-03 | `asset.rs:621` 复盘态棋子绘制 | P3 | 撤回误报（撤回：复盘态确实画棋子且由 rewind 后 cells 驱动，与走子态同一路径，无独立缺口） |
| D4-04 | 复盘回退后选中框残留 | P3 | 撤回误报（撤回：`asset.rs` 选中框仅在 Game 屏绘；切 Replay 经 `set_screen` 已清 selected） |
| D4-05 | `jni.rs:1431` 复盘入口 rewind 失败仍绘 Replay | P2 | 跨域重复（ROUND_21 D9-N1 / F-43 已记，归 D9-08 主域） |
| D4-06 | `render/gpu.rs` 空场景 fallback 与复盘屏 | P3 | 跨域重复（ROUND_24 D4-06 已记，非本视角新增） |
| D4-07 | 终局隐形复盘命中区（jni.rs:1423 y820-990） | P2 | 跨域重复（ROUND_01-06 D9-03 持续项，归 D9-08 主域） |
| D4-08 | `board_snapshot` 三次独立锁与复盘态 | P2 | 跨域重复（ROUND_24 D1-01 已记，归 D1-10 主域） |
| D4-09 | 复盘态 wgpu 尺寸缓存 | P2 | 跨域重复（ROUND_24 D4-01 cached_size 已记，非存档视角新增） |
| D4-10 | 复盘控制条按钮无文字反馈 | P3 | 撤回误报（撤回：asset.rs:913-917 已按 datah_107 绘制 5 按钮图集，非缺失） |

## D5 事件规则（5 真 / 3 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `evt.rs:76-79` + `ui.rs:240-244` — `EventCounter` 不在 `undo_restore` 范围内；悔棋回退棋盘后 `jq.stats` 仍累计被撤销步的事件（吃子/翻棋数），战况统计与当前盘面不一致 — `self.by_code[i] += 1; self.total += 1;` 无对应 undo 递减 | P3 | 真问题 |
| D5-02 | `save.rs:120` — `rewind_to` 把 `pieces_left` 归零而开局快照本是 `[25,25]`（state.rs:211 口径）；复盘任意步后该字段恒 0，任何"存活子数"消费方读到错误值 — `st.pieces_left = [0, 0];` | P3 | 真问题 |
| D5-03 | `jni.rs:860` vs `jni.rs:894` — 翻棋步在 `can_flip` 二次复查前 push 快照，走子步在 `can_move` 后 push；两条路径的"快照时机"口径不同，翻棋失败分支会留下无用 undo 快照（`:862` 返回 false 但栈已 push） — `u.push_undo_at(st, g.rp.cur());` 在 `if !rules::flip(st, cell)` 之前 | P3 | 真问题 |
| D5-04 | `save.rs:129-138` — rewind 重放 flip 步用 `rules::flip(st,f)`，但注释 `:130` 仍称"明棋范式下已全翻开→flip 失败属既定边界"；实际暗棋开局未翻，flip 是主路径，注释与实现相反易误导维护 — `// 暗棋翻棋步：明棋范式下已全翻开 → flip 失败属既定边界` | P3 | 真问题 |
| D5-05 | `save.rs:503,532-549` — 单格位翻转导致 rank parse 失败时静默 `Cell::empty()`，但 `pieces_left` 不随之校正；读档后棋盘少子而计数仍称满员，容错净化不自洽 — `Err(_) => { st.cells[i] = Cell::empty(); continue; }` | P3 | 真问题 |
| D5-06 | `save.rs:129` flip 步回放失败 | P3 | 撤回误报（撤回：`dark_game_replay_with_flip_step` 专项测试证明暗棋 flip 可回放；旧"不可回放"结论已作废） |
| D5-07 | `check_enums:162` `st.turn.is_valid()` 拒 Unknown 开局 | P3 | 撤回误报（撤回：暗棋开局 turn 仍为 BLUE，Unknown 只用于 cell.side，不用于 turn；域校验正确） |
| D5-08 | `validate_state:223-224` mse/tm 上界钳 | P2 | 撤回误报（撤回：ROUND_11 D5-N1 已修，现 clamp(0,1000)/clamp(0,10000)，本轮复核生效） |
| D5-09 | `Replay::record` 越界 from/to 写入 | P3 | 跨域重复（save.rs:60 守卫已实现，ROUND_07 正面核验，归 D1-08 主域） |
| D5-10 | `revealed=true && side=UNKNOWN` 脏格困毙误判 | P2 | 跨域重复（ROUND_09 D5-N1 已修 save.rs:541，归 D7-08 主域） |

## D6 交付物包管理（1 真 / 3 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `dist/MANIFEST.md:26` — 交付基准宣称"走子/悔棋/终局/重进"全 PASS，但全文无 `jq.autosave`/`jq.loadsave_res`/`jq.replay_act` 任何存档链实证；交付判据对存档域零覆盖 — `GPU render_ok ... + 走子/悔棋/终局/重进 + 0 Fatal` | P3 | 真问题 |
| D6-02 | `jni.rs:513,533` 硬编码 `/data/user/0/com.qwsaeda.junqirs/files/...` | P2 | 跨域重复（ROUND_01 D6-02 持续项，归 D10-01 主域） |
| D6-03 | `save.rs:476` SAVE_MAGIC="JQRS1" 与 SPEC §8 C 格式 | P2 | 跨域重复（ROUND_08 D3-N2 已记，归 D7-09 主域） |
| D6-04 | `build_phases.sh` 注入 spak_res 不含存档文件 | P3 | 撤回误报（撤回：存档是运行时生成，本就不应随 APK 注入，非交付缺陷） |
| D6-05 | `rebuild_rust_apk.sh` 重打包丢 jq_rust_save.txt | P3 | 撤回误报（撤回：存档在 app 私有目录、不在 APK 内，重打包不影响） |
| D6-06 | 交付物哈希基准不含存档 | P3 | 跨域重复（存档运行时态不入哈希基准属正确设计，归 D8-06 主域） |
| D6-07 | `MANIFEST.md:43` movetest "复盘 n=3" 是走子测试记录数非复盘链判据 | P3 | 跨域重复（与 D6-01 同族，归 D6-01 主域） |
| D6-08 | `RS_DELIVERY_CHECKLIST.md:176` "悔棋"PASS 无独立存档/复盘行 | P3 | 跨域重复（同 D6-01 交付判据族，归主域） |
| D6-09 | `dist/MANIFEST.md:26` 真机地址 152 与历史 146 漂移 | P3 | 跨域重复（AGENTS.md 已记环境史，非本视角新增） |
| D6-10 | APK 签名基准与存档无关 | P3 | 撤回误报（撤回：本轮核查确认无交叉，不计候选） |

## D7 翻译忠实度（2 真 / 1 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `SPEC_HUMAN_PLAY.md:216` — §8 失败矩阵写"undo 栈 / replay 序列不持久化（调用方负责不重建）"，但 `jni.rs:519` loadsave 实际**隐式重建** `g.rp = Replay::new(&g.state)`、`:523` 清 undo 栈；规格的"调用方负责"在 Rust 侧无人负责，行为无规格锚点 — `undo 栈 / replay 序列：不持久化（仅棋盘态恢复）` | P3 | 真问题 |
| D7-02 | `SPEC_HUMAN_PLAY.md:353-354` — §13 追溯矩阵把 `dark_game_replay_with_flip_step`/`real_move_sequence_record_rewind` 列为 §7 锚点，但矩阵未覆盖本轮新增的 `undo_replay_cursor_sync`（save.rs:628）、`undo_with_rp` 双栈契约；追溯表落后于代码 — 表内仅列 3 个 replay 测试 | P3 | 真问题 |
| D7-03 | `save.rs:4` 模块头明棋范式 | P3 | 撤回误报（撤回：F-19 持续文档债务，父会话已在后续批次处理；本轮不重复计新增） |
| D7-04 | `save.rs:130` flip 步注释 | P3 | 跨域重复（同 D5-04 主域，本域仅登记） |
| D7-05 | `SPEC §7` 复盘明棋范式与 F2 实现相反 | P2 | 跨域重复（ROUND_08 D3-N1 起持续项，主域归 D3-06） |
| D7-06 | `SPEC §8` C 格式 stale 字段 | P2 | 跨域重复（ROUND_08 D3-N2 持续项，归 D3-07 主域） |
| D7-07 | `SPEC §13` 12 个测试锚点不存在 | P3 | 跨域重复（ROUND_13 D3-N1 已记，归 D3-08 主域） |
| D7-08 | `revealed+UNKNOWN` / `mode=LAY+未翻` 脏档面 | P2 | 跨域重复（ROUND_09/22 已记，归 D5-10 主域） |
| D7-09 | `cfg[0..4]` 域 0..255 但引擎只判 ==1 | P2 | 跨域重复（ROUND_04 D1-03 / ROUND_23 D5-03 持续项） |
| D7-10 | F-42 replay 不还原 cfg | P2 | 跨域重复（ROUND_19 D5-N1 起持续项，归 D9-08 主域） |

## D8 git 卫生与规范（1 真 / 3 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `git log db145cfc` — 最近提交只同步了 `SPEC_HUMAN_PLAY.md` §2/§3 的 cfg4 门改动，同 commits 未复核 §6/§7/§8 的悔棋缓存/复盘范式/存档格式陈旧断言（D3-01/02、D7-01）；"SPEC 滞后于代码"的自查不完整 — commit 自述 `SPEC滞后于代码：...§2/§3未同步，已改为...` | P3 | 真问题 |
| D8-02 | `.git/hooks/pre-commit` 仅校验三处哈希 | P3 | 撤回误报（撤回：ROUND_24 D8-01 已记，父会话后续提交保持哈希一致，本轮无新增%） |
| D8-03 | `install_hooks.sh` 钩子不入版本库 | P3 | 撤回误报（撤回：ROUND_24 D8-02 已记，非本视角新增） |
| D8-04 | `hash_baseline_consistency_check.py` 不校验 save 逻辑 | P3 | 跨域重复（ROUND_24 D6-04 已记只核 APK/so md5，归 D6-06 主域） |
| D8-05 | HEAD 工作树含 2 个未跟踪审计指令文件 | P3 | 撤回误报（撤回：父会话下发任务书/视角表，非源码污染，审计期间未改） |
| D8-06 | `sync_rust_hash_baseline.py` 只覆盖 APK 哈希 | P3 | 跨域重复（归 D6-06 主域） |
| D8-07 | `SPEC_HUMAN_PLAY.md` 与代码同源追溯无门禁 | P3 | 跨域重复（ROUND_13 提过 spec_trace_check.py 建议但未落地，归 D3-08 主域） |
| D8-08 | FIX_QUEUE F-18/F-19/F-25/F-27/F-41/F-42/F-43 长期未清 | P2 | 跨域重复（均为前轮已记待修项，归各主域，本域只登记队列状态） |
| D8-09 | `ROUND_01..24` 连续审计未将 F-41/F-42 升级 P1 | P3 | 跨域重复（判据恒真/玩家可感知边界已在 ROUND_19/22 讨论，归 D9-08 主域） |
| D8-10 | git 提交历史未记录 N_REPLAY 容量决策依据 | P3 | 跨域重复（F-18 已记 C N_REPLAY=512 历史值，归 D5-09 主域） |

## D9 正向业务对齐（6 真 / 2 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `jni.rs:1244` + `:1457` — 两处悔棋出口都只 `set_selected(None)`、不清 `pending_cell`；AI 回合缓冲的点击在悔棋后仍在下一手兑现（ROUND_24 只修了三处开局入口的 pending 清理，漏了悔棋出口） — `with_lock(\|_st, u, _c\| u.set_selected(None));` | P2 | 真问题 |
| D9-02 | `jni.rs:1238-1243` + `:1452-1455` vs `jni.rs:524` — loadsave 显式清 `G_AI_DUE_MS`，两处悔棋与 `reset_replay()`（:319-321）都不清；undo 后残留的 AI 应着排期在 turn 切回 RED 时可无延迟触发 — `G_AI_DUE_MS.store(0,...)` 仅 :524/:812 出现 | P3 | 真问题 |
| D9-03 | `jni.rs:576-584` — `replayuitest` 钩子只 `set_screen(Replay)`，不像 Game→Replay 入口（:1431）先 `rewind_to` 定位复盘起点；钩子态 rp.cur=n 但 g.state 是实时局，按"回退"会跳到 n-1 而非完整复盘 — `u.set_screen(ui::Screen::Replay);` 无 `rewind_to` | P3 | 真问题 |
| D9-04 | `jni.rs:1404-1406` — Stats「删除」按钮只重建 `g.rp`，诊断标签却写 `jq.stats_act=delete`；用户理解是"删除存档"，实际磁盘 autosave 文件未删 — `g.rp = crate::save::Replay::new(&g.state);` | P3 | 真问题 |
| D9-05 | `jni.rs:768` — OnPause 在主菜单屏也序列化当前 `st`（上一局终局/历史态）写 autosave；用户停在菜单退后台再 loadsave 会恢复一局"并未在进行"的对局 — `let saved = with_lock(\|st, _u, _c\| crate::save::serialize_state(st));` | P3 | 真问题 |
| D9-06 | `jni.rs:1244` 菜单悔棋 / `:1457` 图标悔棋两出口独立复制 undo 逻辑（over 守卫仅菜单侧有：`:1234`），图标侧依赖 `undo_with_rp:237` 的守卫；两份实现易在新增出口时漏一份 — 菜单侧 `let over = with_game(...)`，图标侧无 | P3 | 真问题 |
| D9-07 | `jni.rs:1234` 终局 undo 守卫 | P2 | 撤回误报（撤回：ROUND_13 D9-N1 已修，且 `undo_with_rp:237` 双出口共用守卫，本轮复核有效） |
| D9-08 | F-42 replay 丢 cfg / F-43 入口忽略 rewind 结果 / 终局隐形复盘区 | P2 | 跨域重复（ROUND_19/21/01 多轮已记，归 D7-10 / D5-04 主域，本域只登记业务影响） |
| D9-09 | `ui.rs:191-198` newgame_confirm 不重建棋盘 | P3 | 撤回误报（撤回：ROUND_24 D9-01 已记为死代码；生产走 jni.rs:1188 difficulty_select 重建，非本视角新增） |
| D9-10 | `jni.rs:1052-1059` BACK 复盘恢复 | P2 | 跨域重复（ROUND_19/20 已修 + 已记，归 D5-04 主域） |

## D10 真机与设备侧（3 真 / 3 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `jni.rs:513,533,771` — 三处存档路径硬编码 `/data/user/0/com.qwsaeda.junqirs/files/`；包名演进 cnvcs→zxj→qwsaeda 已发生过，下次改名三处须同步且无门禁校验 — `"/data/user/0/com.qwsaeda.junqirs/files/jq_rust_save.txt"` | P2 | 真问题 |
| D10-02 | `rust_all.sh:330` 真机钩子触发前清 `jq.<h>_res`，但 `e2e_touch_check.sh:25` 另一入口只清触发文件与 seq prop；两脚本混用时 `jq.loadsave_res` 残留非 NONE 会抑制钩子（ROUND_24 D10-01 记的是触发文件侧，*_res 侧未闭环） — `echo 1 > /data/local/tmp/jq_hook_${h}` | P3 | 真问题（与 ROUND_24 D10-01 同族但断言对象不同：本次为 `_res` 属性残留） |
| D10-03 | `jni.rs:780` 写 `jq.autosave` 诊断但全仓工具零消费 | P3 | 真问题（ROUND_16 D3-N1 记为"写而不判"；本轮复核确认 tools 下仍 0 命中，存档失败时 G4/G5 照报 PASS，属当前仍活的可观测性缺口） |
| D10-04 | `jni.rs:380-383` `jq.dumpseq_done` 先写后转储 | P3 | 跨域重复（ROUND_24 D10-02 已记，归 D2-05 主域） |
| D10-05 | `e2e_touch_check.sh:12` prop() 无 adb_ensure 自愈 | P3 | 跨域重复（ROUND_24 D10-03 已记，归 D2-10 主域） |
| D10-06 | `rust_all.sh:173-176` wait_prop 固定 15×1s | P3 | 跨域重复（ROUND_24 D10-05 已记，归 D2-06 主域） |
| D10-07 | `jq.inv_fail` 看门狗判据 | P2 | 撤回误报（撤回：ROUND_24 D5-02 已结构级修为动作内局部快照，本轮复核 `inv_check(&before, st, ...)` 四处全在改 state 前 clone） |
| D10-08 | 设备 `jq.gametest_res` 全和棋 | P2 | 撤回误报（撤回：ROUND_24 父会话核验 flag_capture_win/stalemate_no_moves/draw_no_normal 已覆盖三分支，非存档视角缺口） |
| D10-09 | `jq.undotest_res` / `jq.replaytest_res` 条件性 fail 被当 PASS | P2 | 跨域重复（ROUND_24 D2-01 已裁定，归 D2-03 主域） |
| D10-10 | `jq.savetest_res` 真机 round-trip | P2 | 撤回误报（撤回：jni.rs:542-549 已补 10 字段比对、rust_all.sh:333 强制判 ok，ROUND_14/15 修复生效） |

---

## 核验结论（对主视角"悔棋/复盘/存档：双栈/游标/round-trip/版本/容错"的逐条回答）

1. **双栈（undo_stack / undo_rp_cursors）是否失配？** —— 两条 push 路径（`ui.rs:212/218`）总同步 push，容量截断亦同步（`:221-224`），撤回了"失配可达"怀疑（D1-06）。**但**两处悔棋出口（jni.rs:1244/1457）只清 `selected` 不清 `pending_cell`（D9-01），且 `undo()` 公开 API 丢弃 rp 游标（D1-05，当前调用点用哨兵故未降级为真问题）。
2. **游标（rp.cur）是否与棋盘一致？** —— 主链一致：`record()` 设 cur=n，`truncate_to` 与 `cur_set` 在两处悔棋出口配对，`restore_live_and_reset_rp()` 复位到 n。**残余缺口**：`replayuitest` 钩子进 Replay 不先 `rewind_to`（D9-03），F-43（rewind 失败仍切屏）为前轮持续项。
3. **round-trip 是否无损？** —— `full_state_roundtrip`（save.rs:562-584）与设备 savetest（jni.rs:542-549）均已补齐 10 类持久字段，前轮缺口成立修复。**新缺口**：savetest 对 autosave 同路径非原子写（D1-02）；JQRS1 无 checksum，单格位翻转静默净化且 `pieces_left` 不校正（D1-04/D5-05）。
4. **版本/格式是否自洽？** —— SAVE_MAGIC=JQRS1 + 固定 76 段自洽（ROUND_14 正面核验）；**新缺口**：SPEC §8 失败矩阵称 undo/replay"调用方负责不重建"，而 loadsave 实际隐式重建 rp/清 undo（D7-01）；§6 两处引用不存在的"困毙缓存"（D3-01/02）。
5. **容错是否可信？** —— `validate_state` 枚举硬拒/格软净化/计数钳分层正确；**新缺口**：`validate_state` 内枚举校验重复两份（D1-03）；Replay 重建把 `pieces_left` 归零（D5-02）；OnPause 在 Replay 屏把历史步写进 autosave（D4-01，本轮唯一 P1）。
6. **门禁是否覆盖本视角？** —— E2E（D2-01）与 flow_test（D2-02）对悔棋/复盘/存档近乎零覆盖；MANIFEST 交付判据宣称"悔棋 PASS"却无存档链证据（D6-01）；前轮判据宽判（钩子 fail 当 PASS）经父会话裁定保留，按纪律不重复计新增。

## Top P0 / Top 优先修复（按 P 级 + 影响面）

- **P0**：本轮无（静态审计、无设备实测数据丢失实例，按纪律不造 P0）。
- **P1 — D4-01 `jni.rs:767`**：OnPause 在 Replay 屏序列化的是被 `rewind_to` 改写的 `g.state`（实时盘仅在 `live_state`），autosave 落历史步；修：OnPause 若 `screen==Replay` 且 `live_state.is_some()` 则序列化 live_state，或进 Replay 时同步写一份 "live autosave" 专档。补回归：`save_live_state → rewind_to → OnPause serialize → deserialize == live`。
- **P2 次优先**：D1-02（savetest 改走 tmp+rename，与 OnPause 同一原子写 helper）、D9-01（两处悔棋出口补 `set_pending(None)`）、D1-01（loadsave 改走 `reset_for_new_game()`）、D2-01（E2E 补 undo/loadsave/replay 三判据）。

## 方法论沉淀

- **视角聚焦**：本轮只看悔棋/复盘/存档三链的数据流（push→undo→truncate、init→record→rewind、serialize→deserialize→autosave），不重复扫门禁自身/渲染/几何等已开放域；D4/D6/D8 材料稀薄如实以撤回/跨域重复补足，未硬凑真问题。
- **决定性数据流而非泛化怀疑**：D4-01 沿"Replay 入口改 g.state → OnPause 只读 g.state → 写盘 → loadsave 读回"四步逐行钉死；与此前"save_live_state 被覆盖"族（ROUND_20）区分——本次是**磁盘 autosave** 而非内存 live_state。
- **撤回纪律**：27 条撤回逐条写明为何撤回（多为前轮已修/已裁定的持续项或反面实锤证伪），不把历史修复重新包装成新发现；45 条跨域重复归主域，不重复计真问题。
- **工作树**：审计期间未改任何生产文件、未 `git add`/commit、未 cargo build/test、未连设备；仅新建本台账文件。

---

候选总数=100，真问题=28/撤回=27/跨域重复=45/未开域=0。
