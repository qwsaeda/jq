# 对抗审计台账 ROUND 49

> 生成：2026-11-25 ｜ 任务书：`BRIEF_49.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：源码树 clean，`pipeline/` 下多份 `ROUND_XX.md` 与两份审计指令文件均为未跟踪（??） ｜ 方法：静态逐行审计（未连设备、未 build/test）
> 本轮主视角：**最近修复自洽性**（git log 最近提交的改动是否正确完整）——逐项核验 `5a272ca2`/`ce2b01e5`/`3d2c5920`/`dcc6df6f`/`db145cfc` 五连提交的实际 diff 与当前代码/文档的一致性。

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | 结构修复残留/注释/克隆开销 | 5 | 3 | 2 |
| D2 工具链门禁 | SKIP 当 PASS/门禁可复现性 | 3 | 3 | 4 |
| D3 文档一致性 | SPEC/INDEX/GATE/FORWARD_AUDIT/任务书 | 5 | 2 | 3 |
| D4 渲染 GL | 反馈绘制/surface/窗口口径 | 2 | 3 | 5 |
| D5 事件规则 | 重复门/终局守卫/钩子污染生产态 | 6 | 2 | 2 |
| D6 交付物包管理 | 哈希churn/设备基准/门禁范围 | 3 | 3 | 4 |
| D7 翻译忠实度 | 专项审计结论 vs 代码结构 | 2 | 3 | 5 |
| D8 git 卫生与规范 | commit message/工作树/台账登记 | 4 | 2 | 4 |
| D9 正向业务对齐 | 诚实边界/钩子几何/明棋口径 | 2 | 3 | 5 |
| D10 真机与设备侧 | 设备基准有效性/脚本时序（只读） | 3 | 2 | 5 |
| **合计** | | **35** | **26** | **39** |

分级：**P0 = 0**（静态审计无设备实测、无确凿数据丢失证据）／**P1 = 1**／**P2 = 11**／**P3 = 23**。
未开域：**0**（10 域全开；D4 本轮新发现仅 2 条，如实记少，未硬凑）。

---

## D1 代码质量（5 真 / 3 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `jni.rs:237` — ROUND_24 已删 `INV_PREV` static、改为动作内局部快照，但紧邻的看门狗头注释仍写“用 static Mutex 存上一步快照…跨调用比较”，修复只改代码未改注释 — `// 用 static Mutex 存上一步快照：玩家步与 AI 步共一条链，跨调用比较。` | P3 | 真问题（修复残留） |
| D1-02 | `jni.rs:243-248` — ROUND_24 补丁把 doc 注释与 `fn inv_check` 退到行首（0 缩进），函数体却是 8 空格；`mod android_impl` 内其余项均为 4 空格，格式断裂且 `rustfmt` 会再改一遍 — `:244 ///   悔棋/复盘…` + `:248 fn inv_check(` | P3 | 真问题（修复残留） |
| D1-03 | `rules.rs:731-735` / `:760` — 3d2c5920 新增的 `on_draw_three_stage_guard` 与 dcc6df6f 新增的 `base_gate_does_not_peek_hidden_rank` 首行 doc 注释均为 0 缩进、后续 4 空格，两次补丁同样格式断裂 — `:731 /// ★ ROUND_24 D5-N1…` / `:760 /// ★ 2026-11-25 用户…` | P3 | 真问题（修复残留） |
| D1-04 | `jni.rs:278` + `FORWARD_AUDIT.md:20` — 审计台账称“`inv_check` 无跨动作共享可变状态，三层一致”，但 `INV_REPORTS`（AtomicU32）仍是跨动作 static；虽只用于限流不影响判定，绝对化表述与代码不符 — `static INV_REPORTS ... fetch_add(1, Relaxed) >= 8` | P3 | 真问题（口径过宽） |
| D1-05 | `jni.rs:819` / `:860` / `:892` — 为修一个“假 over3”而在**每一步**走子/翻棋路径全量 `st.clone()` 60 格 State；`ai_pick` 为只读（`ai.rs:44`），实际只需 before/after 的 cells 差值，克隆是可避免的全盘开销 — `let before = st.clone();` ×4 处 | P3 | 真问题（结构代价） |
| D1-06 | `D1-R1`：怀疑 inv_check 改签名后漏改调用点 — 撤回：`grep -rn inv_check` 仅 5 处（1 定义 + 4 调用），调用点全部 `inv_check(&before, st, …)` 两 State 参数，无遗漏 | — | 撤回误报 |
| D1-07 | `D1-R2`：怀疑 `UiFx` 新增 `mutual_from_*` 字段有构造点漏填 — 撤回：`asset.rs:1143` 显式填 None，ROUND_24 D5-R2 已核其余构造点均 `..Default::default()`；本轮复核仍成立 | — | 撤回误报 |
| D1-08 | `D1-R3`：怀疑 `reset_for_new_game()` 漏清动画/音效态导致旧局反馈残留 — 撤回：该函数职责明确限定 undo/selected/pending；Fx 为独立原子且带时间戳窗口，未发现跨局兑现路径 | — | 撤回误报 |
| D1-09 | `jni.rs:604/630` `board_snapshot` 三次独立 `with_lock` 撕裂快照 → 归 D4-05 主域（ROUND_24 D1-01 已记） | — | 跨域重复 |
| D1-10 | `log.rs:156-157` 重复 `#[cfg(target_os="android")]` → 归 D3-06 主域（ROUND_24 D1-03 已记） | — | 跨域重复 |

## D2 工具链门禁（3 真 / 3 撤回 / 4 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D2-01 | `game_dev_pipeline.sh:208-210` + `:226-228` — G5 在 `--no-device` 下记 `SKIP`，而 PENDING 计数只匹配 `*:PENDING:*`；SKIP 不进 pending → 末段仍报“全流程 PASS”exit 0。实测 `GATE_REPORT.md:11` = `G5 SKIP` 而 `db145cfc` 提交说明称“G0-G7全PASS” — `RESULTS+=("G5:SKIP:设备段跳过(--no-device)")` / `elif [ $pending -gt 0 ]` | P2 | 真问题（门禁假绿） |
| D2-02 | `FORWARD_AUDIT.md:6-14` — 5 道门禁全 PASS 的结论未附运行时间/commit 锚/输出证据（只列门禁名 + PASS）；`fuzz_all.sh` 称“完整…全面”，台账内无 seed/轮次/输出尾部，无法复现门禁当时状态 — `| 完整渗透 \`fuzz_all.sh\` | PASS |` | P3 | 真问题（不可复现断言） |
| D2-03 | `hash_baseline_consistency_check.py:66-80` — 哈希门禁只核 APK 三处 + phase3 两处 md5，不核 `GATE_REPORT.md` 的 PASS/SKIP 与 MANIFEST/提交说明是否一致；G5 SKIP 仍能“哈希基准一致” — 全文仅 `p3_apk`/`APK` 两个路径 | P3 | 真问题（门禁覆盖缺口，ROUND_24 D6-04 的未修残部） |
| D2-04 | `D2-R1`：怀疑新 `hook_triggered` 的 `_res` 门导致 `endtest` 永不触发 — 撤回：`rust_all.sh:330` 循环在触发前逐钩子 `setprop jq.${h}_res NONE`，含 endtest | — | 撤回误报 |
| D2-05 | `D2-R2`：怀疑首次运行 `jq.<name>_res` prop 为空会被当“已消费” — 撤回：`log.rs:103` 判据 `!res.is_empty() && res != "NONE"`，空值放行 | — | 撤回误报 |
| D2-06 | `D2-R3`：怀疑 `forward_purity_check.py` 命中 331 处历史溯源会 FAIL — 撤回：FORWARD_AUDIT.md:10 明记“仅记录来源，不阻断”，`db145cfc` 该门禁实跑 PASS | — | 撤回误报 |
| D2-07 | `rust_all.sh:337-339` 钩子结果“非 NONE”即 PASS（`fail` 也算）→ 归 D6-05 主域（ROUND_24 D2-01 已记） | — | 跨域重复 |
| D2-08 | `rust_all.sh:59` 测试门禁“至少 1 条 ok”即通过 → 归 D7-04 主域（ROUND_24 D2-02 已记） | — | 跨域重复 |
| D2-09 | `rust_all.sh:244-253` gametest 60 局全和棋仍 PASS → 归 D5-10 主域（ROUND_24 D2-03 已记） | — | 跨域重复 |
| D2-10 | `e2e_touch_check.sh:25` 清 seq prop 不清 `_done`/`_res` → 归 D10-09 主域（ROUND_24 D2-04 已记） | — | 跨域重复 |

## D3 文档一致性（5 真 / 2 撤回 / 3 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D3-01 | `INDEX_FORWARD.md:28` vs `:71` — 同一文件“Rust 源码合计 **8,092 行 / 135 测试**”与规模汇总“Rust src 27 / **7,562** 行”冲突；`:9`+`:22`（6,326+1,236=7,562）佐证 `:28` 为旧值。ROUND_24 D3-01 已记，但 dcc6df6f/db145cfc 两次“更新 INDEX”都只改了 `:65` 的 APK 哈希行，未触及 `:28` — `- **Rust 源码合计 8,092 行，#[test] 135 个，14 JNI 导出**` | P2 | 真问题（修复未落到目标行） |
| D3-02 | `GATE_REPORT.md:11` vs `FORWARD_AUDIT.md:40` — 同一提交 `db145cfc` 内：GATE_REPORT 记 `G5 SKIP（--no-device）`，专项审计台账却写“152 测试全绿 / G0–G7 **带设备全 PASS**”；提交说明亦为“G0-G7全PASS” — `| G5 | SKIP | 设备段跳过(--no-device) |` vs `G0–G7 带设备全 PASS` | P2 | 真问题（自相矛盾） |
| D3-03 | `FORWARD_AUDIT.md:20` vs `jni.rs:237` — 台账称“状态所有权…`inv_check` 局部快照…三层一致”，但代码内仍留“static Mutex 跨调用比较”旧注释；审计结论比代码更干净 — `三层一致` vs `用 static Mutex 存上一步快照…跨调用比较` | P3 | 真问题 |
| D3-04 | `BRIEF_49.md:23` — 本轮任务书仍列“逆向参考：`rev64/forward/docs_rs/INDEX_REVERSE_REFERENCE.md`”，该文件在纯正向指令下已删除（`ls` 实锤不存在）；任务书路由指向死链 — `- 逆向参考：rev64/forward/docs_rs/INDEX_REVERSE_REFERENCE.md` | P3 | 真问题（文档死链） |
| D3-05 | `SPEC_HUMAN_PLAY.md:64` vs `rules.rs:192-203`+`:234-253` — db145cfc 把 cfg4 同步为“三条均只对已翻明目标生效”，但代码里“大本营安全岛门”**有两道完全相同语义的实现**（ROUND_23 一道 + ROUND_24 一道）；规格只描述一道，无法反映真实结构 — `三条均只对【已翻明目标】生效` | P2 | 真问题（结构漂移） |
| D3-06 | `D3-R1`：怀疑 db145cfc 的 SPEC §2/§3 三处同步漏改 — 撤回：实读 `:64`/`:65`/`:86`/`:87`，均含“已翻明/未翻暗子跳过门槛”，三处同步确实到位 | — | 撤回误报 |
| D3-07 | `D3-R2`：怀疑 MANIFEST 哈希与实算漂移 — 撤回：`md5sum dist/phase_rs_rust.apk` = `81808a841…`、`unzip -p …libjunqi.so | md5sum` = `54c55747aa…`，与 MANIFEST:22-23 逐字节一致 | — | 撤回误报 |
| D3-08 | `INDEX_FORWARD.md:28` 与 EXPERIENCE_LOG:7857 的 135↔150 冲突 → 归 D7-03 主域（ROUND_24 D3-02 已记） | — | 跨域重复 |
| D3-09 | `save.rs:4` “重建强制全 revealed=1” vs `:123` “删掉强制全翻开” → 归 D7-05 主域（ROUND_24 D3-04 已记） | — | 跨域重复 |
| D3-10 | `SPEC_HUMAN_PLAY.md:271-276` §9.4 未同步催办/缓冲 → 归 D9-10 主域（ROUND_24 D3-03 已记） | — | 跨域重复 |

## D4 渲染 GL（2 真 / 3 撤回 / 5 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D4-01 | `asset.rs:653-666` — ROUND_24/ce2b01e5 新增的“同归起点格反馈”与落点格 glow 用**完全同色** `[255,180,60]`、同一 `WINDOW_MS`、同一 pad=6 外框；注释称“一眼看出双方同归于尽”，但单格可见/裁切/弹窗遮挡时无法区分“同归起点”与“普通吃子落点” — `let glow = [255u8, 180, 60, (a * 255.0) as u8];` | P3 | 真问题（反馈鉴别力） |
| D4-02 | `jni.rs:196` + `:204` — `fx_capture`/`fx_mutual_from` 各自独立调用 `fx_now_ms()` 写时间戳；同归两格的 320ms 窗口起点可差数毫秒，严格说不是“两格同时亮/同时灭” — `G_FX_CAPTURE_MS.store(fx_now_ms(), …)` / `G_FX_MUTUAL_FROM_MS.store(fx_now_ms(), …)` | P3 | 真问题（同归同步性） |
| D4-03 | `D4-R1`：怀疑新 `mutual_from` 反馈只走 CPU canvas、GPU 路径看不到 — 撤回：`render/quad.rs:93` 经 `QuadTarget` 消费同一 `asset::build_scene`，`wgpu_thread.rs:242` 走 `compose_board_rgba`，二者同源 | — | 撤回误报 |
| D4-04 | `D4-R2`：怀疑 `UiFx` 新字段使 GPU quad 纹理预热漏项（CODE_STYLE §13） — 撤回：`render/gpu.rs:544` 预热的是 `asset::Tex` 变体，UiFx 是动画参数不产生新纹理 | — | 撤回误报 |
| D4-05 | `D4-R3`：怀疑同归 glow 画在棋子下方不可见（42018cf2 翻棋动画旧坑） — 撤回：`asset.rs:653` 用 pad=6 外框而非棋子内区，与既有 capture glow 同绘制序，未被棋子覆盖 | — | 撤回误报 |
| D4-06 | `wgpu_thread.rs:209-229` `cached_size` 首帧后永不刷新 → 归 D6-06 主域（ROUND_24 D4-01 已记） | — | 跨域重复 |
| D4-07 | `wgpu_thread.rs:121` `attach_current_thread()` 无 detach → 归 D6-07 主域（ROUND_24 D4-02 已记） | — | 跨域重复 |
| D4-08 | `render/gles.rs:21-30` `button_hit` 朴素归一化不走 ViewTransform（死代码）→ 归 D9-08 主域（ROUND_24 D4-03 已记） | — | 跨域重复 |
| D4-09 | `asset.rs:700` 空格不画 pending 选中框 → 归 D10-08 主域（ROUND_24 D4-04 已记） | — | 跨域重复 |
| D4-10 | `jni.rs:159` 注释“260ms” vs `asset.rs:170` `WINDOW_MS=320` → 归 D3-07 主域（ROUND_24 D4-05 已记） | — | 跨域重复 |

## D5 事件规则（6 真 / 2 撤回 / 2 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D5-01 | `rules.rs:192-203` 与 `:234-253` — 两道 cfg4 大本营安全岛门语义完全等价（同为 FLIP+cfg4=1+is_base+非空+敌子+`dst.revealed`+rank 非雷非旗）。dcc6df6f 的 P1“第二道门漏 `dst.revealed`”修在 `:248` 这道**冗余门**上，净行为未变；真正的透视早已由 ROUND_23 的 `:197` 关闭 — `&& dst.revealed // ★ 只判已翻明的雷/旗` vs `&& dst.revealed // ...与上道门同口径` | P2 | 真问题（修复空转，最可疑） |
| D5-02 | `rules.rs:751-757` + `jni.rs:463-470` — dcc6df6f 新回归 `base_gate_does_not_peek_hidden_rank` 的“已翻明普通子应拒”断言由**前一道门**（`:192-203`）满足，删掉被修的 `:248` 仍 PASS → 测试无法区分修复有无；钩子第三段同理 — `assert!(!can_move(&s, 6, 1), "已翻明普通子…应仍被安全岛门拒绝")` | P2 | 真问题（判据鉴别力） |
| D5-03 | `jni.rs:393-425` — 3d2c5920 的 endtest 修复明文确立“钩子是测试装置，必须自带受控前置条件，不能依赖/改写生产局状态”，但 ce2b01e5 引入的 `jq.mutualtest` 钩子直接写生产 `st.mode=MODE_LAY`、`st.cells[25/30]`、`st.turn=BLUE`；触发即毁掉在下的暗棋/明棋局 — `st.mode = crate::state::MODE_LAY; st.cells[25] = …; st.turn = …` | **P1** | 真问题（跨提交修复口径不一致，生产态污染） |
| D5-04 | `jni.rs:409-410` — `setprop("jq.mutualtest_done", mseq)` 在 `with_lock` **之前**执行；与 ROUND_24 D10-02 已记的 `jq.dumpseq_done` 同型缺陷被复制进新钩子：写属性失败或钩子体早退时 done 已置，后续 seq 被吞 — `setprop("jq.mutualtest_done", &mseq.to_string());` 在 `let res = with_lock` 前 | P3 | 真问题（同型复制） |
| D5-05 | `jni.rs:576-585` `on_draw` 的 winner 双守卫（`:580-582`）从未被 3d2c5920 三段测试覆盖：钩子第三段与单测 `on_draw_three_stage_guard`（`rules.rs:723-728`）都先让 `stage=Over`，`on_draw` 在 `:577` 即早退，winner 守卫不可达；“已决胜负不覆盖”结论是空的 — `s.winner = Winner::Blue; on_draw(&mut s);`（stage 仍 Over） | P2 | 真问题（守卫零覆盖） |
| D5-06 | `jni.rs:222-227` `record_move_fx` 以“吃子后 `st.cells[to].is_empty()`”反推同归；ROUND_24 D1-07 指出的“依赖 try_move 后置状态”虽由 `rules.rs:696-728` 四分支测试加固，但测试只覆盖 `setup_ming` 明棋 + 手工 rank，暗棋/雷/旗分支无像素回归 — `if st.cells[to].is_empty() { fx_mutual_from(from); }` | P3 | 真问题（判据脆弱残部） |
| D5-07 | `D5-R1`：怀疑 `Ev::Mine` 归 `is_capture=false` 漏画挖雷反馈 — 撤回：`state.rs:151-165` 有明确业务依据（`ruleflip`：雷不参与棋子环反馈），且 `is_capture_classification` 钉死七类 | — | 撤回误报 |
| D5-08 | `D5-R2`：怀疑 dcc6df6f 给大本营门加 `dst.revealed` 会放开“已翻明普通子不可吃” — 撤回：实读 `:246-251`，`revealed=true && rank 非雷非旗` 仍 return false，规则未放宽 | — | 撤回误报 |
| D5-09 | `jni.rs:819` 四步动作内 clone 的时序竞态评估 → 归 D1-05 主域 | — | 跨域重复 |
| D5-10 | `gametest` 60 局全和棋但三终局单测已覆盖 → 归 D6-05 主域（ROUND_24 D2-03 已记） | — | 跨域重复 |

## D6 交付物包管理（3 真 / 3 撤回 / 4 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D6-01 | `dist/MANIFEST.md:22` + `db145cfc` diff — APK md5 在 dcc6df6f（`2bfc77ee`）→ db145cfc（`81808a84`）间变化，但两提交间**源码零改动**、so md5 恒为 `54c55747`；同一构建输入产出不同 APK 哈希（zip 时间戳/重签名非确定），哈希基准每次重建都要改 — `- md5 = 2bfc77ee…` → `+ md5 = 81808a84…` | P2 | 真问题（构建非确定） |
| D6-02 | `FORWARD_AUDIT.md:40` / `db145cfc` — 最新交付基准声明“G0–G7 带设备全 PASS”，但同一提交产出的 `GATE_REPORT.md:11` G5=SKIP；设备验收基准实为**上一提交**（dcc6df6f）的结论，不外推到当前 APK（`81808a84`） — `G5 SKIP` vs `带设备全 PASS` | P2 | 真问题（基准外推） |
| D6-03 | `hash_baseline_consistency_check.py:66-80` — 仅核 Rust APK 三处 + phase3 两处；phase0/1/2 的 MANIFEST md5 从不实算，且 INDEX:28 规模数字不在核对范围 → 两处失效仍可绿 — 全文仅 `p3_apk`/`APK` | P3 | 真问题（ROUND_24 D6-04 未修残部） |
| D6-04 | `D6-R1`：怀疑 MANIFEST:22 的 APK md5 与实物不符 — 撤回：`md5sum` 实算 `81808a841b45fc56a9def23ac816856f` 完全一致（见 D3-R2） | — | 撤回误报 |
| D6-05 | `D6-R2`：怀疑 APK 内 so 与 MANIFEST:23 漂移 — 撤回：`unzip -p … | md5sum` = `54c55747aa4d876fcde50886582ca2c7`，一致 | — | 撤回误报 |
| D6-06 | `D6-R3`：怀疑 db145cfc 未提交新 APK 却改哈希 — 撤回：APK 实物哈希确已变为 `81808a84`，文档跟随实物，非凭空改数 | — | 撤回误报 |
| D6-07 | `MANIFEST.md:17` “64 位 so”仍指向 C 参考树 → 归 D7-08 主域（ROUND_24 D6-01 已记） | — | 跨域重复 |
| D6-08 | `rebuild_rust_apk.sh:74-76` spak_res 全量拷贝口径分叉 → 归 D7-09 主域（ROUND_24 D6-02 已记） | — | 跨域重复 |
| D6-09 | `rust_all.sh:337-339` 钩子 `fail` 当 PASS → 归 D2-01 主域的门禁链（ROUND_24 D2-01 已记） | — | 跨域重复 |
| D6-10 | `GATE_REPORT.md:11` SKIP 的门禁侧成因 → 归 D2-01 主域 | — | 跨域重复 |

## D7 翻译忠实度（2 真 / 3 撤回 / 5 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D7-01 | `FORWARD_AUDIT.md:33` — 以“`flag_capture_win`/`stalemate_no_moves`/`draw_no_normal` 单测已覆盖”驳回 ROUND_24 转队列的“60 局全和棋、胜负/困毙分支零覆盖”；**单测存在 ≠ 60 局对弈路径覆盖**，把“分布问题”与“分支覆盖”混为一谈，结论未落到门禁判据 — `非覆盖缺口：60 局是分布问题…不改代码` | P3 | 真问题（结论口径） |
| D7-02 | `FORWARD_AUDIT.md:34` — 以“催办是既定设计取舍、强行等动画会复现 bug”驳回 `ai_force_due` 与 320ms 动画窗口冲突，未给真机节奏实测或规格条款支撑；ROUND_24 D5-05/D3-05 的具体矛盾未被逐条证伪 — `设计取舍，不改` | P3 | 真问题（未证驳回） |
| D7-03 | `D7-R1`：怀疑 db145cfc 的 SPEC 改动把原版行为改成“未翻暗子可撞”而偏离原版 — 撤回：依据为原版 `ruleflip` 业务文本 + 32 位行为探针，纯正向规格内自洽 | — | 撤回误报 |
| D7-04 | `D7-R2`：怀疑 `Ev::Dead` 在 `SPEC_BUSINESS.md:68` 与 state.rs 定义冲突未修 — 撤回：ROUND_24 D7-02 已记，本轮为已记项不重复计真 | — | 撤回误报 |
| D7-05 | `D7-R3`：怀疑 `gametest.rs:11-16` `ai_step(_me)` 未用参数在 ce2b01e5/3d2c5920 被顺手修掉 — 撤回：实读当前仍为 `_me`，未改（归跨域重复项） | — | 撤回误报 |
| D7-06 | `rules.rs:192-203`+`:234-253` 双门导致 SPEC 无法描述真实结构 → 归 D5-01/D3-05 主域 | — | 跨域重复 |
| D7-07 | `INDEX_FORWARD.md:28` vs EXPERIENCE_LOG 测试数冲突 → 归 D3-01 主域 | — | 跨域重复 |
| D7-08 | `MANIFEST.md:17` 指向 C 参考 so → 归 D6-07 主域（ROUND_24 D6-01 已记） | — | 跨域重复 |
| D7-09 | `SPEC_HUMAN_PLAY.md:209` §7 复盘强制全翻开 vs `save.rs:123` → 归 D3-09 主域（ROUND_24 D7-03 已记） | — | 跨域重复 |
| D7-10 | `SPEC_HUMAN_PLAY.md:358-359` §13 追溯矩阵漏列本轮新增测试 → 归 D9-09 主域（ROUND_24 D7-01 已记） | — | 跨域重复 |

## D8 git 卫生与规范（4 真 / 2 撤回 / 4 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D8-01 | `db145cfc` commit message vs `GATE_REPORT.md:11` — 提交说明写“152 测试全绿…**G0-G7 全 PASS**”，但同提交内 GATE_REPORT 把 G5 从 PASS 改为 SKIP（diff 实锤 `-| G5 | PASS` / `+| G5 | SKIP`）；commit message 失真且与仓库内报告互斥 — `-| G5 | PASS | 设备验收五判据 |` | P2 | 真问题（commit message 失真） |
| D8-02 | `git status --short` — `pipeline/` 下多份 `ROUND_XX.md` 及 `ROUND_ANGLES.md` / `SUBAGENT_INSTRUCTIONS.md` 均为未跟踪（??）；视角轮换与纪律是 99 轮审计唯一来源，不入库则新 clone 无法复现本流水线口径 — `?? …ROUND_ANGLES.md` / `?? …SUBAGENT_INSTRUCTIONS.md` / `?? …ROUND_49.md` | P3 | 真问题（规范未入库） |
| D8-03 | `BRIEF_49.md:23` — 任务书引用 `INDEX_REVERSE_REFERENCE.md`，该文件在 3dec38fc 纯正向清理中已删除且当前 `ls` 实锤不存在；99 轮任务书模板统一携带死链 — `- 逆向参考：rev64/forward/docs_rs/INDEX_REVERSE_REFERENCE.md` | P3 | 真问题（同 D3-04，git 路由侧） |
| D8-04 | `db145cfc` 新增 `rev64/forward/audit/FORWARD_AUDIT.md`（40 行）但未在 `INDEX_FORWARD.md:47-52` 审计台账清单中登记（仍记“40 md”）；新台账悬空于资料索引 — `pipeline/：对抗审计流水线…本轮新增` 段无 FORWARD_AUDIT | P3 | 真问题（台账悬空） |
| D8-05 | `D8-R1`：怀疑审计期间工作树有生产源码未提交改动 — 撤回：`git status --short` 仅 `pipeline/` 下 `??` 审计产物/指令文件，`src_rs_rust/src/` 与 `docs_rs/` 无 M 状态 | — | 撤回误报 |
| D8-06 | `D8-R2`：怀疑 dcc6df6f 把 `ROUND_24.md` 入库违反“只写台账”纪律 — 撤回：ROUND_24.md 为审计产物，本就是入库对象；同提交删除 `BRIEF_25.md` 1 行属任务书生成流程 | — | 撤回误报 |
| D8-07 | `FORWARD_AUDIT.md:40` vs GATE_REPORT 矛盾 → 归 D3-02 主域 | — | 跨域重复 |
| D8-08 | `.git/hooks/pre-commit` 不入版本库 → 归 D9-11 主域（ROUND_24 D8-02 已记） | — | 跨域重复 |
| D8-09 | pre-commit 只校验三处 md5 → 归 D9-12 主域（ROUND_24 D8-01 已记） | — | 跨域重复 |
| D8-10 | commit message 与 INDEX 规模数字漂移的连带关系 → 归 D3-01 主域 | — | 跨域重复 |

## D9 正向业务对齐（2 真 / 3 撤回 / 5 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D9-01 | `jni.rs:415-419` — `jq.mutualtest` 钩子硬编码 cell25→30、rank=Rank(5)、mode=MODE_LAY，绕开 `coord.rs` 唯一几何真值与 `state` 布局；棋盘布局/尺寸一旦调整，这个“真机判据”会静默测错格子（ROUND_24 D1-07 同型脆弱判据） — `st.cells[25] = Cell { rank: Rank(5), … }` | P3 | 真问题（硬编码判据） |
| D9-02 | `FORWARD_AUDIT.md:38` — 总判定称“正向开发…诚实边界一致”，但文档未列 `jq.mutualtest`/`endtest` 钩子会在真机写生产 state（D5-03）这一测试边界；诚实边界清单未覆盖测试装置副作用 — `本轮专项审计唯一真问题 = SPEC 文档滞后（F-01，已修）` | P3 | 真问题（边界清单缺口） |
| D9-03 | `D9-R1`：怀疑 db145cfc 的 SPEC cfg4 同步放开了原版“大本营普通子不可吃” — 撤回：实读 `:86` 仅限定“已翻明”，`revealed=true` 普通子仍拒 | — | 撤回误报 |
| D9-04 | `D9-R2`：怀疑“逆军棋/com.zxj”包名残留进正向包 — 撤回：`jni.rs:1281` 文案与 MANIFEST:22 均为 com.qwsaeda.junqirs / 新军棋口径 | — | 撤回误报 |
| D9-05 | `D9-R3`：怀疑 `reset_for_new_game` 改了 `restart` 的明/暗棋重载语义 — 撤回：实读 `ui.rs:270-284`，`let mode = st.mode` + 按 mode 重建布局的分支未动 | — | 撤回误报 |
| D9-06 | `jni.rs:159` 动画窗口 260ms vs asset 320ms → 归 D3-07 主域（ROUND_24 D4-05 已记） | — | 跨域重复 |
| D9-07 | `render/gles.rs:21` button_hit 不走 ViewTransform → 归 D4-09 主域（ROUND_24 D4-03 已记） | — | 跨域重复 |
| D9-08 | `ui.rs:191` newgame_confirm 死代码 → 归 D10-10 主域（ROUND_24 D9-01 已记） | — | 跨域重复 |
| D9-09 | `ui.rs:183` difficulty_select 无条件重置 cfg → 归 D10-11 主域（ROUND_24 D9-04 已记） | — | 跨域重复 |
| D9-10 | `jni.rs:1281` 版本 1.6.8 硬编码 → 归 D10-12 主域（ROUND_24 D9-03 已记） | — | 跨域重复 |

## D10 真机与设备侧（3 真 / 2 撤回 / 5 跨域重复；全程只读，未连设备）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D10-01 | `db145cfc` + `GATE_REPORT.md:2,11` — 最新提交标注设备 `10.0.182.152:5555` 且 G5=SKIP，即**本轮零设备验证**；历史“带设备五判据全 PASS”绑定的是 dcc6df6f 及更早 so（`54c55747` 同 so 但 APK 已重签为 `81808a84`），不外推当前态 — `> 生成: 2026-11-25 15:42:49 / 设备: 10.0.182.152:5555` | P2 | 真问题（设备结论过期） |
| D10-02 | `jni.rs:409-410` — `jq.mutualtest_done` 先写后跑钩子体，若真机 Android 17 拒写 `jq.*`（ROOT_24 D10-02 已记的条件），done 留空 → 同 seq 每次进程重启重放；`mutualtest` 重放即改生产棋盘（叠加 D5-03） — `setprop("jq.mutualtest_done", &mseq.to_string())` | P3 | 真问题（条件性） |
| D10-03 | `e2e_touch_check.sh:25` — G5 的“单击即翻”判据在启动前清 `jq.mutualtest 0`/`jq.dumpseq 0`，但**不清** `jq.mutualtest_done`/`jq.dumpseq_done` 与任意 `jq.<name>_res`；跨脚本混用（rust_all.sh 刚写过 `endtest_res=ok` 等）时残留 res 会抑制钩子 — `rm -f …jq_hook_*; setprop jq.mutualtest 0; setprop jq.dumpseq 0` | P3 | 真问题（脚本时序） |
| D10-04 | `D10-R1`：怀疑最新提交设备 IP 又漂移导致无法验收 — 撤回：本轮未连设备、无 IP 实测，不据此判定；G5=SKIP 是 `--no-device` 主动选择（D10-01），与 IP 无关 | — | 撤回误报 |
| D10-05 | `D10-R2`：怀疑 `jq.mutualtest_res` 残留会抑制 mutualtest 钩子 — 撤回：`mutualtest` 走 seq 路径（非 `hook_triggered`），不受 `_res` 门控，只受 `_done` 影响 | — | 撤回误报 |
| D10-06 | `rust_all.sh:358` 真机路线只清触发文件不清 `_res` → 归 D10-03 主域（ROUND_24 D10-01 已记） | — | 跨域重复 |
| D10-07 | `jq.dumpseq_done` 先写后转储 → 归 D5-04 主域（ROUND_24 D10-02 已记） | — | 跨域重复 |
| D10-08 | `e2e_touch_check.sh:12` `prop()` 无 adb_ensure → 归 D8-03 主域（ROUND_24 D10-03 已记） | — | 跨域重复 |
| D10-09 | `e2e_touch_check.sh:32` tap 98 1470 为 900×1600 特化 → 归 D9-01 主域（ROUND_24 D10-04 已记） | — | 跨域重复 |
| D10-10 | `rust_all.sh:173-176` `wait_prop` 15×1s 无总超时 → 归 D8-03 主域（ROUND_24 D10-05 已记） | — | 跨域重复 |

---

## 核验结论（对“最近修复自洽性”主视角的逐条回答）

1. **dcc6df6f 的 P1 大本营门修复是否正确完整？** —— **不完整（D5-01/D5-02）**。`rules.rs:192-203`（ROUND_23）与 `:234-253`（ROUND_24）两道门语义等价；补 `dst.revealed` 的那道是冗余副本，净行为未变。新回归测试的“已翻明应拒”断言由前一道门满足，删掉被修代码仍 PASS——修复空转且判据无鉴别力。
2. **3d2c5920 的“钩子不碰生产 state”原则是否贯彻？** —— **否（D5-03）**。`endtest` 改成受控 probe，但同期已存在的 `jq.mutualtest`（ce2b01e5）仍直接写 `st.mode`/两格/turn，触发即毁当前局；`_done` 先写后跑的同型缺陷也被复制（D5-04）。
3. **3d2c5920 的三段终局守卫是否真覆盖“已决胜负不覆盖”？** —— **否（D5-05）**。`on_draw` 在 `stage!=Play` 即早退，钩子第三段与单测都把 stage 设为 Over，`:580` 的 winner 守卫不可达，该结论是空的。
4. **dcc6df6f 的 `inv_check` 结构级修复是否自洽？** —— **代码自洽、周边未同步**：4 处调用签名全改对、静态快照已删（D1-R1 撤回）；但头注释仍写 static（D1-01），补丁缩进断裂（D1-02），台账“无跨动作共享可变状态”绝对化（D1-04）。
5. **db145cfc 的 SPEC 同步是否到位？** —— **三处正文到位（D3-R1 撤回）**，但规格只描述一道门而代码有两道（D3-05），且 INDEX:28 规模数字两提交都没改（D3-01）。
6. **db145cfc 的“G0-G7 全PASS / 带设备全 PASS”是否成立？** —— **不成立（D2-01/D3-02/D8-01/D10-01）**。同提交 GATE_REPORT 明记 `G5 SKIP(--no-device)`，SKIP 不进 PENDING 计数 → 流水线报“全流程 PASS”；设备结论是上一提交的外推。
7. **哈希基准是否可信？** —— **实物一致但基准churn（D6-R1/R2 撤回 + D6-01）**：APK md5 两次提交间变化而源码零改、so 不变，构建非确定；哈希门禁又不覆盖 GATE_REPORT 语义与 phase0/1/2（D2-03/D6-03）。

## Top 优先修复（按 P 级 + 影响面）

1. **P1 — `jni.rs:393-425`（D5-03）**：`mutualtest` 钩子改为在 clone 的 probe 上跑 `try_move`，只把结果写属性，绝不改生产 `st`；与 3d2c5920 的 endtest/cfgtest 口径统一。当前触发即毁掉玩家正在下的局，是唯一具备“玩家数据丢失”潜质的项（静态证据充分，未连设备故不标 P0）。
2. **P2 — `rules.rs:192-203` / `:234-253`（D5-01/D5-02/D3-05）**：删掉其中一道冗余 cfg4 大本营门（保留有 `dst.revealed` 的 ROUND_23 那道即可），把回归测试改为“对**保留的那道门**做变异测试”（确定性探针：临时关掉该门断言测试 FAIL），否则修复空转。
3. **P2 — `rules.rs:576-585` + `jni.rs:463-470`（D5-05）**：`on_draw` winner 守卫的测试须把 `stage` 重置为 `Play` 且 `winner=Blue`，才能真正命中 `:580`；钩子第三段同理。
4. **P2 — `game_dev_pipeline.sh:208-210`（D2-01）**：G5=SKIP 应计入 `pending`（或引入 `SKIPPED` 总判定），禁止在设备段未跑时输出“全流程 PASS”；提交说明与 FORWARD_AUDIT.md 同步改为“G5 未验”。

次优先：D8-01（commit message 失真）、D3-01（INDEX 规模数字两次未修到目标行）、D6-01（构建非确定导致哈希churn）、D5-04（`_done` 先写后跑）。

## 方法论沉淀

- **diff 级自洽核验**：本轮不只“读当前代码”，而是 `git show <commit> -- <file>` 逐提交看改了什么、宣称改了什么、当前是否仍成立——抓出 3 类仅靠读当前文件看不见的问题：修复空转（双门）、跨提交原则不一致（钩子污染）、文档改了错行（INDEX:65 vs :28）。
- **变异测试意识**：新回归测试必须通过“删掉修复代码看它是否 FAIL”验证鉴别力；D5-01/D5-02 与 D5-05 都是“测试写得漂亮但恒真”的实例，与 CODE_STYLE §9 假绿三型同源。
- **命题 vs 证据**：FORWARD_AUDIT.md 的多数结论（三分支覆盖、催办取舍、三层一致）是断言不是证据；逐条要求给出 file:line 或实测输出才能关闭。
- **纪律**：35 真 / 26 撤回 / 39 跨域重复，全部“有 file:line 才计数”；10 域全开但 D4 新发现仅 2 条，如实记少。撤回项写明撤回理由，重复项归主域不重复计真。工作树源码 clean，未改任何生产文件、未 build/test、未连设备。

---

候选总数=100，真问题=35/撤回=26/跨域重复=39/未开域=0。
