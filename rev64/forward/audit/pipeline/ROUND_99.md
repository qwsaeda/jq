# 对抗审计台账 ROUND 99

> 生成：2026-11-25 ｜ 任务书：`BRIEF_99.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc`（重点审 `db145cfc` / `dcc6df6f` / `3d2c5920` / `ce2b01e5` / `5a272ca2`） ｜ 工作树：生产代码 clean；并行子代理 untracked 台账 + 2 审计规范文件 ｜ 方法：静态逐行审计（未连设备、未 build/test）
> 本轮主视角：**最近修复自洽性（git log 最近提交的改动是否正确完整）**
> 去重范围：`ROUND_01..98.md` + `FIX_QUEUE.md`；同视角历史轮 `ROUND_49`/`ROUND_74` 已记项严格标跨域重复，不计新增真问题。

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | 修复残留注释/缩进/判据脆弱 | 0 | 3 | 7 |
| D2 工具链门禁 | 测试数文案/清钩子吞错/门禁恒真 | 2 | 2 | 6 |
| D3 文档一致性 | 同提交产物口径/SPEC 同步 | 0 | 3 | 7 |
| D4 渲染 GL | 新增 FX 通道生命周期/现有 GL 面 | 1 | 2 | 7 |
| D5 事件规则 | 守恒看门狗阈值/终局守卫/钩子 | 1 | 2 | 7 |
| D6 交付物包管理 | so 哈希跨提交溯源/APK 基准 | 1 | 3 | 6 |
| D7 翻译忠实度 | 单一真值源声明/规格追溯 | 1 | 3 | 6 |
| D8 git 卫生与规范 | 提交文案/死链/钩子覆盖 | 0 | 4 | 6 |
| D9 正向业务对齐 | 开局入口/版本文案/规则开关 | 0 | 4 | 6 |
| D10 真机与设备侧 | 跨进程标记/脚本时序/设备属性 | 1 | 3 | 6 |
| **合计** | | **7** | **29** | **64** |

分级：**P0 = 0**（静态审计，无设备实测、无数据丢失/崩溃级确凿证据）／**P1 = 0**／**P2 = 2**／**P3 = 5**。
未开域：**0**（10 域全部开；D1/D3/D8/D9 本轮未找到新真问题，如实记少，不把重复项硬标真问题）。

---

## D1 代码质量（0 真 / 3 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D1-01 | 撤回 `D1-R1`：`jni.rs:258-262` 疑 `relabel` 把"棋子走掉留空格"误报翻回背面 — 撤回：`:260` 已加 `&& !now[i].is_empty()` | — | 撤回误报 |
| D1-02 | 撤回 `D1-R2`：`asset.rs:78` 疑 `UiFx` 新增 `mutual_from_*` 漏填构造点 — 撤回：derive(Default) + `:1143` 显式 None | — | 撤回误报 |
| D1-03 | 撤回 `D1-R3`：`ui.rs:255` 疑 `reset_for_new_game` 未清 undo 游标栈 — 撤回：其内 `clear_undo()` 同步清两栈 | — | 撤回误报 |
| D1-04 | `jni.rs:237` — 注释"用 static Mutex 存上一步快照…跨调用比较"与 dcc6df6f 局部快照矛盾，归 ROUND_74 D1-01 主域 | — | 跨域重复 |
| D1-05 | `jni.rs:243-248` — 新增 `///` 块与 `fn inv_check` 顶格、脱离模块 4 空格层级，归 ROUND_74 D1-02 | — | 跨域重复 |
| D1-06 | `ui.rs:255` — `reset_for_new_game()` 后紧跟重复 `self.pending_cell = None`，归 ROUND_74 D1-03 | — | 跨域重复 |
| D1-07 | `rules.rs:192-203`+`:234-253` — 两道同构大本营安全岛门，ROUND_23/24 各补一处 revealed 未收敛，归 ROUND_74 D1-05 | — | 跨域重复 |
| D1-08 | `log.rs:65` — setprop CString 失败 fallback 写属性名 "invalid" 静默污染，归 ROUND_24 D1-04 | — | 跨域重复 |
| D1-09 | `log.rs:69-72` — setprop 每次 `File::create` 写探针，渲染循环持续 I/O，归 ROUND_24 D1-05 | — | 跨域重复 |
| D1-10 | `jni.rs:313-320` — `with_lock`/`with_game` 各复制一份 Game 懒初始化，归 ROUND_24 D1-09 | — | 跨域重复 |

## D2 工具链门禁（2 真 / 2 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `FORWARD_AUDIT.md:40` / `db145cfc` message — "152 测试全绿"，但静态 `git grep '#[test]'` = **154**（src 138 + tests 16，dcc6df6f 起即为 154）；数字滞后 2 | P3 | 真问题（静态计数，未跑 cargo） |
| D2-02 | `e2e_touch_check.sh:25` — `rm -f … >/dev/null 2>&1` 吞掉 adb 返回码；清理失败仍继续启动，重启后残留触发文件重放 → 3d2c5920 的假 FAIL 修复可被绕过 | P3 | 真问题（与 3d2c5920 修复意图相反） |
| D2-03 | 撤回 `D2-R1`：`log.rs:96-99` 疑 `_res` 门让 endtest 永不触发 — 撤回：`rust_all.sh:331` 触发前逐钩子 `setprop …_res NONE` | — | 撤回误报 |
| D2-04 | 撤回 `D2-R2`：`gametest.rs:75` 疑 60 局全和棋=终局分支零覆盖 — 撤回：`rules.rs` 三单测覆盖（ROUND_74 D2-R3） | — | 撤回误报 |
| D2-05 | `rust_all.sh:59` — 测试门禁 ≥1 条 "test result: ok" 即过，归 ROUND_24 D2-02 主域 | — | 跨域重复 |
| D2-06 | `rust_all.sh:338-339` — 钩子结果非 NONE（含 "fail"）即记 PASS，归 ROUND_24 D2-01 主域 | — | 跨域重复 |
| D2-07 | `game_dev_pipeline.sh:74` — G1 用 `--quick`，PASS 不代表全量测试，归 ROUND_24 D2-06 | — | 跨域重复 |
| D2-08 | `game_dev_pipeline.sh:152-155` — G6 只验 BRIEF 生成不验 ROUND 台账，归 ROUND_24 D2-07 | — | 跨域重复 |
| D2-09 | `e2e_touch_check.sh:27,55` — 固定 `sleep 4` 违反 CODE_STYLE §11，归 ROUND_24 D2-08 | — | 跨域重复 |
| D2-10 | `GATE_REPORT.md:5` vs `FORWARD_AUDIT.md:40` — G5=SKIP 与"带设备全 PASS"互斥，归 ROUND_74 D2-01 主域 | — | 跨域重复 |

## D3 文档一致性（0 真 / 3 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D3-01 | 撤回 `D3-R1`：`SPEC_HUMAN_PLAY.md:64` 疑 cfg4 表缺 revealed — 撤回：已含"仅对已翻明目标生效"，ROUND_74 D3-R1 | — | 撤回误报 |
| D3-02 | 撤回 `D3-R2`：`SPEC_HUMAN_PLAY.md:64,87-88` 疑两处 cfg4 口径冲突 — 撤回：语义一致，ROUND_74 D3-R2 | — | 撤回误报 |
| D3-03 | 撤回 `D3-R3`：`dist/MANIFEST.md:22` 疑 db145cfc 改 md5 未重编 — 撤回：实算 81808a84… 一致，ROUND_74 D6-R1 | — | 撤回误报 |
| D3-04 | `SPEC_HUMAN_PLAY.md:177` — §5.2 未同步 db145cfc 的"仅已翻明目标"，归 ROUND_74 D3-01 主域 | — | 跨域重复 |
| D3-05 | `SPEC_HUMAN_PLAY.md:209` — §7 仍写"强制全 revealed=1"，归 ROUND_24 D7-03 / ROUND_74 D3-02 | — | 跨域重复 |
| D3-06 | `SPEC_HUMAN_PLAY.md:346-361` — §13 追溯矩阵漏 ROUND_24 新增测试，归 ROUND_24 D7-01 | — | 跨域重复 |
| D3-07 | `INDEX_FORWARD.md:28` vs `:71` — 8,092行/135测试 vs 7,562行；db145cfc 只改 :66 md5，归 ROUND_24 D3-01 | — | 跨域重复 |
| D3-08 | `FORWARD_AUDIT.md:20` — "三层自洽"与同批陈旧注释/双门并置，归 ROUND_74 D3-03 | — | 跨域重复 |
| D3-09 | `FORWARD_AUDIT.md:40` — "G0–G7 带设备全 PASS/0 崩溃"与 G5=SKIP 对读失真，归 ROUND_74 D2-01 | — | 跨域重复 |
| D3-10 | `dist/MANIFEST.md:19,26` — "2026-11-23 补录"日期未随 md5 更新 / 152 全判据 PASS 未标历史，归 ROUND_74 D6-01/02 | — | 跨域重复 |

## D4 渲染 GL（1 真 / 2 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `jni.rs:221-227` + `asset.rs:659` — 新增 `G_FX_MUTUAL_FROM` 只在同归时 store，普通吃子/新局不清；320ms 窗口内旧起点格橙环与新落点环并存，玩家可误读为"又一次同归"（ce2b01e5 引入） | P3 | 真问题 |
| D4-02 | 撤回 `D4-R1`：`asset.rs:292` 疑 `Tex::White => unreachable!()` 可达 — 撤回：`texture_rgba` 对 White 返回 None | — | 撤回误报 |
| D4-03 | 撤回 `D4-R2`：疑新 mutual_from 只走 CPU canvas、GPU 不可见 — 撤回：`quad.rs:93`/`wgpu_thread.rs:242` 同源，ROUND_49 D4-R3 | — | 撤回误报 |
| D4-04 | `wgpu_thread.rs:209-229` — `cached_size` 首帧后不重读，G5 SKIP 使尺寸变化本轮无设备复验，归 ROUND_74 D4-01 | — | 跨域重复 |
| D4-05 | `wgpu_thread.rs:121-124` — `attach_current_thread()` 无配对 detach，归 ROUND_24 D4-02 | — | 跨域重复 |
| D4-06 | `render/gles.rs:21-30` — `button_hit` 用朴素 `vx/view_w` 不走 ViewTransform，归 ROUND_24 D4-03 | — | 跨域重复 |
| D4-07 | `asset.rs:170` + `jni.rs:159` — `WINDOW_MS=320` 与注释"260ms"漂移，归 ROUND_24 D4-05 | — | 跨域重复 |
| D4-08 | `asset.rs:700` — 选中框只在 `!c.is_empty()` 时画，空格反馈缺失，归 ROUND_24 D4-04 | — | 跨域重复 |
| D4-09 | `render/gpu.rs:375` — `quads.is_empty()` 返 None 被记 gpu_fallback，归 ROUND_24 D4-06 | — | 跨域重复 |
| D4-10 | `jni.rs:196,204` — `fx_capture`/`fx_mutual_from` 各调 `fx_now_ms()`，双格窗口起点差数毫秒，归 ROUND_49 D4-02 | — | 跨域重复 |

## D5 事件规则（1 真 / 2 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `jni.rs:263-266` — 守恒看门狗 `vanish = p_n > n_n + 1` 假设"一步最多 -1"，但 `rules.rs:319-320`（炸弹同归）与 `:391-392`（同级互杀）均**双格清空 = -2**；每次合法同归必触发 `logcat INV` + `jq.inv_fail=vanish`（ROUND_11 已实锤 -2 守恒），看门狗自身制造假 FAIL | **P2** | 真问题（本轮核心新发现） |
| D5-02 | 撤回 `D5-R1`：`rules.rs:751-757` 疑前置 cell1 非大本营致测试空转 — 撤回：`board.rs:22` is_base(0,1)=true，ROUND_74 D5-R6 | — | 撤回误报 |
| D5-03 | 撤回 `D5-R2`：疑 `changed.len()>3` 被同归突破 — 撤回：双格清空只改 2 格，ROUND_74 D5-R7 | — | 撤回误报 |
| D5-04 | `rules.rs:708-728` — `on_draw_three_stage_guard` ③ 在 stage=Over 前置下早退、winner 守卫零覆盖，归 ROUND_74 D5-01 / ROUND_49 D5-05 | — | 跨域重复 |
| D5-05 | `jni.rs:409-424` — `jq.mutualtest` 钩子直接写生产 `st.mode/cells/turn`，归 ROUND_49 D5-03 主域 | — | 跨域重复 |
| D5-06 | `jni.rs:376-378` — dumpseq_done 在内容生成前置位，归 ROUND_74 D5-03 / ROUND_24 D10-02 | — | 跨域重复 |
| D5-07 | `log.rs:96-99` — `fired_set` insert 后永久占位，同进程无法二次触发，归 ROUND_74 D5-04 | — | 跨域重复 |
| D5-08 | `ui.rs:268-271` — `restart()` 硬复位 `cfg=[1,1,1,1,1]` 吞掉 GameSet 设置，归 ROUND_74 D5-05 | — | 跨域重复 |
| D5-09 | `rules.rs:192-203`+`:234-253` — 双门重复返 false，归 ROUND_74 D5-02 / ROUND_49 D5-01 | — | 跨域重复 |
| D5-10 | `jni.rs:224-227` — `record_move_fx` 依赖 `st.cells[to].is_empty()` 后置状态判同归，归 ROUND_24 D1-07 | — | 跨域重复 |

## D6 交付物包管理（1 真 / 3 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `dist/MANIFEST.md:23` + `INDEX_FORWARD.md:66` — dcc6df6f 改了 3 个 `.rs` 后 arm64 so md5 由前序 `04ee0997`/`28c555f6`/`599d9199` **回退**为早期基线 `54c55747`，APK mtime 15:42:25 才重签；静态无法证明交付 so 含本轮修复，哈希基准与源码提交失联 | **P2** | 真问题（交付物溯源断点） |
| D6-02 | 撤回 `D6-R1`：疑 db145cfc 改 APK md5 未重编 — 撤回：`md5sum`=81808a84… 与 MANIFEST:22/INDEX:66 一致，ROUND_74 D6-R1 | — | 撤回误报 |
| D6-03 | 撤回 `D6-R2`：疑 APK 内 so md5 不符 — 撤回：实算 54c55747… 一致（与 D6-01 的跨提交溯源问题不同层面），ROUND_74 D6-R2 | — | 撤回误报 |
| D6-04 | 撤回 `D6-R3`：疑 14 JNI 符号在最近修复丢失 — 撤回：`nm -D` 计 14，ROUND_74 D6-R3 | — | 撤回误报 |
| D6-05 | `dist/MANIFEST.md:19` — "2026-11-23 补录"标题未随 md5 更新，归 ROUND_74 D6-01 | — | 跨域重复 |
| D6-06 | `dist/MANIFEST.md:26` — "10.0.182.152 全判据 PASS"未标历史实证，归 ROUND_74 D6-02 | — | 跨域重复 |
| D6-07 | `hash_baseline_consistency_check.py:66-80` — phase0/1/2 哈希从不实算，归 ROUND_24 D6-04 | — | 跨域重复 |
| D6-08 | `rebuild_rust_apk.sh:74-76` — 全量拷贝 spak_res 含非纹理素材，归 ROUND_24 D6-02 | — | 跨域重复 |
| D6-09 | `build_phases.sh:89-108` — refs 清单注入 vs Rust APK 全量口径分叉，归 ROUND_24 D6-03 | — | 跨域重复 |
| D6-10 | `INDEX_FORWARD.md:28` — 规模数字 8,092/135 漂移，归 ROUND_24 D3-01 主域 | — | 跨域重复 |

## D7 翻译忠实度（1 真 / 3 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `FORWARD_AUDIT.md:20` — 称 `inv_check` "无跨动作共享可变状态"，但 `jni.rs:270-272` 的 `INV_REPORTS` 是跨动作共享的进程级 AtomicU32（每进程封顶 8 条）；表述把"快照无跨调用"扩大成"全无共享状态"，与同批修复自述不符 | P3 | 真问题（过度声明） |
| D7-02 | 撤回 `D7-R1`：`jni.rs:1531` OnBluetooth 空实现违反"0 空实现" — 撤回：报告 :19 明示为保 14 符号契约的诚实边界，ROUND_74 D7-R2 | — | 撤回误报 |
| D7-03 | 撤回 `D7-R2`：`jni.rs:1119-1125` 边界文案露出未实现功能 — 撤回：仅对话框提示无协议代码，ROUND_74 D7-R3 | — | 撤回误报 |
| D7-04 | 撤回 `D7-R3`：疑 db145cfc 的 cfg4 修复在明棋生效致规则错 — 撤回：三道门均有 `st.mode==MODE_FLIP` 前置，ROUND_74 D9-R1 | — | 撤回误报 |
| D7-05 | `SPEC_HUMAN_PLAY.md:346-361` — §13 漏 `base_gate_does_not_peek_hidden_rank`，归 ROUND_49 D7-06 | — | 跨域重复 |
| D7-06 | `SPEC_HUMAN_PLAY.md:209` — §7 与 save.rs 实现相反，归 ROUND_24 D7-03 | — | 跨域重复 |
| D7-07 | `SPEC_BUSINESS.md:68` — EV_DEAD "同归"归属与 state.rs:158 不一致，归 ROUND_24 D7-02 | — | 跨域重复 |
| D7-08 | `gametest.rs:11-16` — `ai_step` 的 `_me` 参数不用，归 ROUND_24 D7-04 | — | 跨域重复 |
| D7-09 | `SPEC_HUMAN_PLAY.md:312-327` — §11 无 FX 反馈层条款（吃子环/AI 橙脉冲/同归双格），归 ROUND_87 D3-02 | — | 跨域重复 |
| D7-10 | `BRIEF_99.md:23` — 仍列已删的 `INDEX_REVERSE_REFERENCE.md`（dcc6df6f 仅删 BRIEF_25 该行），归 ROUND_32/49 D8-01 主域 | — | 跨域重复 |

## D8 git 卫生与规范（0 真 / 4 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D8-01 | 撤回 `D8-R1`：db145cfc 五文件捆绑提交违反原子性 — 撤回：同属一轮审计回路，ROUND_74 D8-R1 | — | 撤回误报 |
| D8-02 | 撤回 `D8-R2`：dcc6df6f 混源码修复与 ROUND_24.md — 撤回：源码+台账属同回路，ROUND_74 D8-R2 | — | 撤回误报 |
| D8-03 | 撤回 `D8-R3`：工作树 untracked 台账是遗留杂物 — 撤回：并行审计产物与规范文件，ROUND_74 D8-R5 | — | 撤回误报 |
| D8-04 | 撤回 `D8-R4`：db145cfc 改 md5 未同步 GATE_REPORT 时间戳 — 撤回：15:42:49 → 15:43:00 时序合理，ROUND_74 D8-R4 | — | 撤回误报 |
| D8-05 | `BRIEF_99.md:23` — 死链 INDEX_REVERSE_REFERENCE（91/92 份 BRIEF 未修），归 ROUND_49 D8-03 主域 | — | 跨域重复 |
| D8-06 | `git log -5 --format='%an'` — 作者仍 `junqi-reverse@local` 与纯正向口径失配，归 ROUND_74 D8-02 | — | 跨域重复 |
| D8-07 | `db145cfc` message — "G0-G7 全 PASS"与 GATE_REPORT.md:5 G5=SKIP 失真，归 ROUND_74 D8-01 | — | 跨域重复 |
| D8-08 | `.git/hooks/pre-commit` — 只校三处哈希不校测试数/行数，归 ROUND_24 D8-01 | — | 跨域重复 |
| D8-09 | `rev64/tools/install_hooks.sh` — 装在本地 `.git/hooks` 不入版本库，归 ROUND_24 D8-02 | — | 跨域重复 |
| D8-10 | `game_dev_pipeline.sh:149` `ls ROUND_*.md` 取最大轮号受并行 untracked 台账影响 — 归 ROUND_74 D8-09 主域 | — | 跨域重复 |

## D9 正向业务对齐（0 真 / 4 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D9-01 | 撤回 `D9-R1`：`ui.rs:255` 疑 `reset_for_new_game` 漏清 undo_rp_cursors — 撤回：clear_undo 同步清，ROUND_74 D9-R2 | — | 撤回误报 |
| D9-02 | 撤回 `D9-R2`：`rules.rs:751-757` 疑新测试对 difficulty_select 无效 — 撤回：Game 屏前置登记 pending 后断言有效，ROUND_74 D9-R3 | — | 撤回误报 |
| D9-03 | 撤回 `D9-R3`：疑两人新局沿用旧盘 — 撤回：`jni.rs:1188` 走 difficulty_select 重建，ROUND_24 D9-R1 | — | 撤回误报 |
| D9-04 | 撤回 `D9-R4`：疑 round49 D5-03 的 mutualtest 生产态已在 db145cfc 修复 — 撤回：db145cfc 只改文档，未动 jni.rs | — | 撤回误报 |
| D9-05 | `ui.rs:191-198` — `newgame_confirm()` 不重建棋盘且全仓零调用，归 ROUND_74 D9-01 | — | 跨域重复 |
| D9-06 | `jni.rs:1281` — 软件信息硬编码"版本 1.6.8"无单一真值源，归 ROUND_74 D9-02 | — | 跨域重复 |
| D9-07 | `ui.rs:182-186` — `difficulty_select` 无条件 `cfg=[1,1,1,1,1]`，归 ROUND_24 D9-04 | — | 跨域重复 |
| D9-08 | `ui.rs:272-276` — `open_ingame_menu()` 零调用死代码，归 ROUND_24 D9-02 | — | 跨域重复 |
| D9-09 | `ui.rs:268-271` — restart 硬复位 cfg 与 SPEC §2"改开关即时生效"矛盾，归 ROUND_74 D5-05 | — | 跨域重复 |
| D9-10 | `FORWARD_AUDIT.md:38` — "唯一真问题/诚实边界一致"未列钩子写生产态，归 ROUND_49 D9-02 | — | 跨域重复 |

## D10 真机与设备侧（1 真 / 3 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `jni.rs:408` — `jq.mutualtest_done` 在 `:409-424` 的 `with_lock` 改生产态**之前** setprop；若生成阶段异常则 done 已置、本进程不再重放而结果属性 `_res` 缺失 → 钩子判据假 FAIL（ROUND_74 D5-03 仅记 dumpseq 同型，未推广到 mutualtest） | P3 | 真问题（同型残留） |
| D10-02 | 撤回 `D10-R1`：`jni.rs:378` 写 dumpseq_done 会让本进程转储被跳过 — 撤回：`:377` 同时 `DUMP_SEQ.store`，ROUND_42 R3-01 | — | 撤回误报 |
| D10-03 | 撤回 `D10-R2`：`_res` 门让 10 个钩子永不触发 — 撤回：10 调用点全写 `_res`，ROUND_24 D10-R1 | — | 撤回误报 |
| D10-04 | 撤回 `D10-R3`：`e2e_touch_check.sh:32` tap 98 1470 必假 FAIL — 撤回：默认设备 900×1600 已校，ROUND_74 D10-R5 | — | 撤回误报 |
| D10-05 | `e2e_touch_check.sh:25` — 清 seq prop 但不清 `_done` 与 `_res`，归 ROUND_49 D10-03 主域 | — | 跨域重复 |
| D10-06 | `rust_all.sh:188` — 真机路线清触发文件不清 `_res`，归 ROUND_24 D10-01 | — | 跨域重复 |
| D10-07 | `e2e_touch_check.sh:12` — `prop()` 无 `adb_ensure` 自愈，归 ROUND_24 D10-03 | — | 跨域重复 |
| D10-08 | `e2e_touch_check.sh:32-36` — 触摸坐标 900×1600 特化未先核 `wm size`，归 ROUND_24 D10-04 | — | 跨域重复 |
| D10-09 | `rust_all.sh:173-176` — `wait_prop` 15×1s 无 adb 总超时，归 ROUND_24 D10-05 | — | 跨域重复 |
| D10-10 | `GATE_REPORT.md:5` — G5=SKIP(--no-device) 的设备侧根因，归 ROUND_74 D2-01 主域 | — | 跨域重复 |

---

## 核验结论（对主视角"最近修复自洽性"的逐条回答）

1. **`dcc6df6f` 的 `inv_check` 局部快照是否正确完整？** —— 代码本身正确（`INV_PREV` static 已删、4 处调用全改 `inv_check(&before, st, …)`），但**看门狗判据本身有缺陷**：`jni.rs:266` 的 `vanish = p_n > n_n + 1` 与 `rules.rs:319-320`/`:391-392` 的 -2 分支冲突（D5-01 P2），且 `FORWARD_AUDIT.md:20` 的"无跨动作共享可变状态"过度声明（D7-01）。陈旧注释、缩进、重复赋值归 ROUND_74，不重复计。
2. **`rules.rs` 大本营 revealed 门修复是否正确完整？** —— 行为正确但两道门冗余（ROUND_49 D5-01 / ROUND_74 D1-05 已记）；本轮不再计新，只标跨域重复。
3. **`3d2c5920` 的跨进程消费标记是否正确完整？** —— `dumpseq_done` 已由 ROUND_74 D5-03 记录；本轮新发现**同型残留** `mutualtest_done` 先写后置（D10-01）；`e2e_touch_check.sh:25` 的清理命令吞掉 adb 返回码（D2-02），使修复可被绕过。
4. **`ce2b01e5` 的同归双格反馈是否正确完整？** —— 新通道 `G_FX_MUTUAL_FROM` 只在同归时 store、普通吃子不清，320ms 窗口内旧环残留（D4-01）；其余判据脆弱性归 ROUND_24 D1-07。
5. **`db145cfc` 的 SPEC/FORWARD_AUDIT/GATE_REPORT 是否自洽？** —— 不自洽项（G5=SKIP vs 带设备全 PASS、SPEC §5.2/§7/§13、INDEX 规模数字）全部已由 ROUND_74 记录，本轮只标跨域重复；**新增**数字漂移：报告称 152 测试，静态计数 154（D2-01）。
6. **哈希/符号是否随最近修复漂移？** —— APK md5、so md5、14 JNI 符号**实算均一致**（D6-02/03/04 撤回）；但 so md5 跨提交从 04ee0997/28c555f6/599d9199 回退为早期基线 54c55747，源码↔交付物溯源断链（D6-01 P2）。
7. **`BRIEF_99.md:23` 死链是否随 dcc6df6f 的清理推广？** —— 否，dcc6df6f 只删 BRIEF_25 该行，91 份仍携带；但死链本身 ROUND_32/49 已记，归 D7-10/D8-05 跨域重复。

## Top P0

本轮无 P0（静态审计，未连设备，无数据丢失/崩溃级确凿证据）。

**优先修复（P2）**：
1. **D5-01** `jni.rs:263-266` — 把 `vanish` 阈值从 `p_n > n_n + 1` 改为按事件类型分档（炸弹同归/同级互杀允许 -2），否则每次合法同归都写 `jq.inv_fail=vanish`，看门狗假 FAIL 比它要抓的 bug 更害人。
2. **D6-01** `dist/MANIFEST.md:23` — 重建并登记与当前源码提交对应的 arm64 so，或明确标注"该 so 为哪次提交产物"；当前哈希回退使设备验收对象无法证明含修复。

**次优先（P3）**：D2-01（152→154 文案）、D2-02（E2E 清钩子吞错）、D4-01（旧同归环残留）、D7-01（过度声明）、D10-01（mutualtest_done 同型残留）。

## 方法论沉淀

- **判据阈值 vs 规则真值要对读**：看门狗的"一步最多 -1"是假设，规则里炸弹同归/同级互杀是 -2（ROUND_11 早已实锤）；只看看门狗代码会以为自洽，对读 `try_move` 分支才暴露假阳性。
- **同型修复要横向推广**：ROUND_74 D5-03 记了 dumpseq_done 先写后置，本轮发现 mutualtest_done 复制了同一模式；BRIEF 死链 dcc6df6f 修 1/92 同理。
- **哈希跨提交趋势比单点一致更有信息**：APK/so 与 MANIFEST 当轮一致 ≠ 交付物与源码提交一致；`git log -p MANIFEST.md` 看哈希回退才抓到溯源断点。
- **去重纪律**：同视角轮 ROUND_49/74 已记项全部标跨域重复或撤回；7 真 / 29 撤回 / 64 跨域重复 = 100，绝不把重复项硬标真问题。
- **只读约束**：全程 `git show`/`sed`/`grep`/`git grep`/`md5sum`/`unzip -p`，未 build/test、未连设备、未改生产代码。

候选总数=100，真问题=7/撤回=29/跨域重复=64/未开域=0。
