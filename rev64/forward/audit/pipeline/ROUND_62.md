# 对抗审计台账 ROUND 62

> 生成：2026-11-25 ｜ 任务书：`BRIEF_62.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：多个未跟踪 `ROUND_*.md`（并行子代理写入）+ `ROUND_ANGLES.md` / `SUBAGENT_INSTRUCTIONS.md`（本流水线必读输入），源码树无改动 ｜ 方法：静态逐行审计（未连设备、未 build/test）
> 本轮主视角：**事件与反馈（Ev 分类 / 事件码 / FX / 音效映射 / 复盘记录）**（对照 `ROUND_ANGLES.md` 第 62 轮，与第 37/87 轮同视角）
> 去重范围：审计启动时物理存在的 `ROUND_01`~`ROUND_61` + 并行已落盘的 `ROUND_25`~`ROUND_96` + `FIX_QUEUE.md`；已记项标「跨域重复/↔已修」，不计新增真问题。

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | 事件统计所有权/FX 原子 | 1 | 2 | 7 |
| D2 工具链门禁 | 事件判据/钩子覆盖 | 0 | 2 | 8 |
| D3 文档一致性 | 事件规格/注释漂移 | 0 | 2 | 8 |
| D4 渲染 GL | 反馈绘制/动画窗口 | 1 | 2 | 7 |
| D5 事件规则 | ★Ev 分类/事件码/FX/音效主域 | 1 | 2 | 7 |
| D6 交付物包管理 | WAV 内嵌/哈希基准 | 0 | 1 | 9 |
| D7 翻译忠实度 | 73 名/7 码/规则文档依据 | 0 | 2 | 8 |
| D8 git 卫生 | 钩子/基准/未跟踪输入 | 0 | 1 | 9 |
| D9 正向业务对齐 | 战况统计语义/复盘记录 | 2 | 2 | 6 |
| D10 真机与设备侧 | 事件属性/钩子（只读分析） | 0 | 2 | 8 |
| **合计** | | **5** | **18** | **77** |

分级：**P0 = 0**（纯静态审计，无设备实测，按纪律不造 P0）／**P1 = 0**／**P2 = 2**（D1-01 / D9-01）／**P3 = 3**（D4-01 / D5-01 / D9-02）。
未开域：**0**（10 域全开；D2/D3/D6/D7/D8/D10 本轮新发现为 0，如实记少并用撤回/重复补足，不把误报硬标真问题）。本轮为 60+ 轮连续审计，事件/音效/复盘域前轮覆盖极密，NEW 仅 5 条，符合「挖不到如实标注」纪律。

---

## D1 代码质量（1 真 / 2 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `jni.rs:646-662` — OnCreate 统一重置 state/ui/undo/rp/live_state，唯独漏 `g.cnt`：Activity 重建或新局后 EventCounter 跨局累计（`:1270` 读它出统计） — `g.rp=Replay::new(st); g.live_state=None;` 无 cnt 重置 | P2 | 真问题（NEW） |
| D1-02 | `jni.rs:604-634` — board_snapshot 4 次独立 with_lock 分别取 sel/pending/state，渲染可拿跨临界区撕裂快照 — `:606 selected()` / `:629 pending()` / `:634 st.clone()` | — | 跨域重复（ROUND_24 D1-01 / ROUND_61 D1-01） |
| D1-03 | `jni.rs:222-229` — record_move_fx 以 try_move 后置 `cells[to].is_empty()` 反推同归，规则结算改动即静默失效 — `if st.cells[to].is_empty() { fx_mutual_from(from); }` | — | 跨域重复（ROUND_24 D1-07 / ROUND_61 D1-02） |
| D1-04 | `jni.rs:195-216` — 4 组 FX 的 cell/ms 两次独立 Release 写 / Acquire 读，渲染可拿「新 cell+旧 ms」撕裂动画对 — `G_FX_CAPTURE.store(cell)` / `capture_ms: ...load` | — | 跨域重复（ROUND_26 D1-01） |
| D1-05 | `asset.rs:110-142` — set_ui_fx 13 个 FX 原子全 Relaxed，与写入线程无 happens-before 保证 — `FX_CAPTURE.store(..., Relaxed)` | — | 跨域重复（ROUND_26 D1-02） |
| D1-06 | `jni.rs:303-316` + `:346-359` — with_lock / with_game 各复制一份 Game 懒初始化，单一真值源双写 — 两处 `get_or_insert_with(|| Game { ... })` | — | 跨域重复（ROUND_24 D1-09） |
| D1-07 | `log.rs:157-158` — 同一函数连续两行重复 `#[cfg(target_os="android")]` 属性 — 连续两行同属性 | — | 跨域重复（ROUND_24 D1-03） |
| D1-08 | `ui.rs:218-224` — push_undo_at 全量 `st.clone()` 含 cfg，悔棋把会话规则设置一并回退 — `self.undo_stack.push(st.clone())` | — | 跨域重复（FIX_QUEUE F-41 / ROUND_61 D1-03） |
| D1-09 | `evt.rs:76-80` — 疑 EventCounter u64 计数溢出/回绕 — 撤回：`by_code[i]+=1; total+=1` 属单调 u64 设计语义，ROUND_05 W-06 已撤 | — | 撤回误报 |
| D1-10 | `jni.rs:173-176` — 疑 fx_now_ms 用 SystemTime 非单调时钟会使 320ms 动画窗口失效 — 撤回：窗口内系统回跳极罕见且 `saturating_sub` 仅丢一次动画，静态无可复现危害 | — | 撤回误报 |

## D2 工具链门禁（0 真 / 2 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `rust_all.sh:330-340` — 六钩子判据族只跑 savetest/cfgtest/endtest/loadsave/undotest/replaytest，无 EventCounter/战况统计断言，D1-01 跨局累计统计不可检出 — `for h in savetest cfgtest endtest ...` | — | 跨域重复（ROUND_42 D6-01 `jq.stats` 零消费主域） |
| D2-02 | `rust_all.sh:337-339` — loadsave/undotest/replaytest 只要求 `_res` 非 NONE，`fail` 也当 PASS — `[ "$RV" != "NONE" ] && log "PASS 钩子"` | — | 跨域重复（ROUND_24 D2-01） |
| D2-03 | `rust_all.sh:59` — 测试门禁「至少 1 条 ok」即过，删测试仍绿 — `grep -cE 'test result: ok\. [1-9][0-9]* passed' -ge 1` | — | 跨域重复（ROUND_24 D2-02 / ROUND_61 D2-01） |
| D2-04 | `rust_all.sh:244-253` — gametest 只验 `ok:*|dark:*` 格式，全和棋也 PASS — `case "$GV" in ok:*\|dark:*)` | — | 跨域重复（ROUND_24 D2-03） |
| D2-05 | `game_dev_pipeline.sh:152-158` — G6 只验 BRIEF 任务书生成，不验 ROUND_XX 台账产出，无子代理执行也可绿 — 注释自承「只证明任务书就绪」 | — | 跨域重复（ROUND_24 D2-07） |
| D2-06 | `event_code_map_check.py:22,66` — ORIG_SO 硬编码 `/tmp/opencode/orig_so/...` 且无存在性检查 — `so = open(ORIG_SO,'rb').read()` | — | 跨域重复（ROUND_28/53/81 D2） |
| D2-07 | `event_code_map_check.py:44-49` — 只校验事件名覆盖不校验 code↔name 数值，互换两组 names 仍 0 缺口 — `miss = [x for x in all76 if x not in mapped_expand ...]` | — | 跨域重复（ROUND_81 D2-06） |
| D2-08 | `e2e_touch_check.sh:25` — 清 seq 钩子用 `setprop jq.mutualtest 0`，不清 `jq.<name>_res` — `rm -f jq_hook_*; setprop jq.mutualtest 0` | — | 跨域重复（ROUND_24 D2-04 / D10-01） |
| D2-09 | `event_code_map_check.py:42-44` — 疑 `%d` 单次 replace 漏匹配 — 撤回：谓词同时比对原串与去 token 串，两种形态都覆盖（ROUND_28 D2-07） | — | 撤回误报 |
| D2-10 | `rust_all.sh:330-339` — 疑 endtest 因 `_res` 门永不触发 — 撤回：触发循环前逐钩子 `setprop jq.${h}_res NONE`，含 endtest（ROUND_49 D2-04） | — | 撤回误报 |

## D3 文档一致性（0 真 / 2 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `INDEX_FORWARD.md:28` — 记「8092 行 / 135 测试」，实测源码 9544 行，规模基准漂移 — `Rust 源码合计 8,092 行，#[test] 135 个` | — | 跨域重复（ROUND_24 D3-01 / ROUND_61 D3-01） |
| D3-02 | `save.rs:4` vs `:123-125` — 模块头称「重建强制全 revealed=1」，实现已删强制翻开 — `:4 强制全 revealed=1` / `:123 删掉` | — | 跨域重复（ROUND_24 D3-04 / F-19） |
| D3-03 | `SPEC_HUMAN_PLAY.md:209` — §7 仍写「复盘=明棋范式，重建时强制全 revealed=1」，与实现相反 — `重建时强制全 revealed=1` | — | 跨域重复（ROUND_24 D7-03） |
| D3-04 | `SPEC_BUSINESS.md:73-78` vs `SPEC_HUMAN_PLAY.md:326` — 73 名合槽 vs 7 码分桶两口径冲突 — `EV_MINE→名索引 0 合槽` / `7 码独立计数` | — | 跨域重复（ROUND_32 D5/D9 主域） |
| D3-05 | `asset.rs:160-172` — ui_anim 注释「260ms 窗口」与实际 `WINDOW_MS=320` 口径漂移 — `/// 动画强度…（260ms 窗口内递减）` | — | 跨域重复（ROUND_24 D4-05） |
| D3-06 | `jni.rs:9-11` vs `:177-181` — 注释「玩家动画先播完→AI 应着」与 due=now 催办最短下一 tick 冲突 — `ai_force_due(): store(fx_now_ms())` | — | 跨域重复（ROUND_24 D3-05 / D5-05） |
| D3-07 | `log.rs:81-84` — 注释称钩子「native 读后删除」消费，实际靠 `jq.<name>_res` 标记 — `native 读后删除` | — | 跨域重复（ROUND_24 D3-06） |
| D3-08 | `evtest.rs:2-5` — 头注称「移植 C evverify 174 断言核心」，实际仅 15 个 `#[test]` — `把 C 正向的"事件契约对齐"证据…搬进 Rust` | — | 跨域重复（ROUND_31 D7-04） |
| D3-09 | `SPEC_BUSINESS.md:68` EV_DEAD 名级「同归」归属 vs `state.rs:158` — 撤回：`Ev::is_capture()` 单一真值已统一分类（ROUND_34 D7-01） | — | 撤回误报 |
| D3-10 | `save.rs:3` 模块头复盘口径 — 撤回：与 D3-02 同文件同主题，合并计主域不重复 | — | 撤回误报 |

## D4 渲染 GL（1 真 / 2 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `asset.rs:502-513` — draw_number 只检查 `dx+dw>canvas_w`，不检查 90px 信息框右边界；2+ 位统计数字（如总步数≥10）溢出框外压到面板/按钮 — `let dx = x + i*(dw+th); if dx+dw>canvas_w {break;}` | P3 | 真问题（NEW） |
| D4-02 | `wgpu_thread.rs:209-229` — cached_size 首帧缓存后永不重读，surface 重建/旋转仍按旧尺寸渲染 — `if let Some(s)=cached_size` | — | 跨域重复（ROUND_24 D4-01） |
| D4-03 | `wgpu_thread.rs:121-124` — attach_current_thread 无 detach，Activity 重建新增永久 attach 线程 — `vm.attach_current_thread()` | — | 跨域重复（ROUND_24 D4-02） |
| D4-04 | `render/gles.rs:21-30` — button_hit 用 `vx/view_w` 朴素归一化，不走唯一真值源 ViewTransform（死代码） — `nx = vx as f32 / view_w as f32` | — | 跨域重复（ROUND_24 D4-03） |
| D4-05 | `jni.rs:823` vs `:831` — 只有 AI 翻棋有橙脉冲，AI 走子复用玩家吃子环，视觉无法区分「电脑走的」 — `fx_ai_flip(mv.from)` 仅 flip 分支 | — | 跨域重复（ROUND_38 D4-04） |
| D4-06 | `jni.rs:195-216` + `asset.rs:645-685` — 吃子/同归/翻棋/AI 翻棋四路动画打点时间戳不同源，同归两格非严格同亮同灭 — `capture_ms` / `mutual_from_ms` 各自 `fx_now_ms()` | — | 跨域重复（ROUND_49 D4-02 同族） |
| D4-07 | `wgpu_thread.rs:300` — 帧末固定 `sleep 400ms`（≈2.5fps），与真人对局节奏目标不符 — `thread::sleep(Duration::from_millis(400))` | — | 跨域重复（ROUND_24 D4-07） |
| D4-08 | `asset.rs:267,292` — 疑 `Tex::White => unreachable!()` 可达致渲染线程 panic — 撤回：`:267` 已对 White 返 None（ROUND_24 D4-R1） | — | 撤回误报 |
| D4-09 | `render/gpu.rs:375` — 疑 `quads.is_empty()` 返 None 被记为 GPU 失败误判 — 撤回：合法空场景防御兜底（ROUND_61 D4-06） | — | 撤回误报 |
| D4-10 | `asset.rs:700` — 被缓冲输入的选中框只在 `!c.is_empty()` 时画，点在空格（合法落点）时无反馈 — `if !c.is_empty() && (ui_sel()==..)` | — | 跨域重复（ROUND_24 D4-04） |

## D5 事件规则（1 真 / 2 撤回 / 7 跨域重复）★主域

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `jni.rs:988-993` — OnEvent 对主事件名 `c.record(cv)` 再次计数，而生产步在 `:821/:828/:863/:898` 已 `cnt.record(ev)`；Java 一旦接线 OnEvent 即双计同一事件 — `if let Some(cv)=code { c.record(cv); }` | P3 | 真问题（NEW；潜伏：smali 当前未主动调 OnEvent，见 :980 注释） |
| D5-02 | `evt.rs:14-24` + `:260-269` — EV_MINE 名级=Junqi.Move，`code_for_event_name("Junqi.Move")` 恒归 EV_MOVE，按名上报的挖雷永久计入 Move — `EV_NAME[5]="Junqi.Move"` | — | 跨域重复（ROUND_01~14 D5-08~11 持续） |
| D5-03 | `jni.rs:243-257` — inv_check 的 `changed.len()>3` 判据在悔棋/复盘后假阳性（ROUND_24 已结构改动作内快照） — `fn inv_check(before, after, who, act)` | — | 跨域重复（ROUND_24 D2-N1，↔已修） |
| D5-04 | `rules.rs:289-396` — try_move 7 类事件分派（Move/Bomb/Flag/Mine/Dead/Eat），与 evt.rs 7 码真值同源，逐分支复核无新分叉 — `Ev::Bomb` / `Ev::Mine` / `Ev::Eat` | — | 跨域重复（ROUND_61 D5 主域，正面核验） |
| D5-05 | `rules.rs:342-351` — cfg3=1 扛旗在 winner 已决早退时 cells 未更新却返回 `Ok(Ev::Flag)`，调用方记事件/复盘/音效但盘面无变化 — `if st.stage==Over { st.cells[to]=src_cell; }` | — | 跨域重复（ROUND_61 D5-01） |
| D5-06 | `jni.rs:190-192` + `:808-812` — ai_force_due 把 due 设为 now，最短下一 tick（≤100ms）即落子，与玩家 320ms 翻棋动画窗口冲突 — `G_AI_DUE_MS.store(fx_now_ms(), Release)` | — | 跨域重复（ROUND_24 D5-05 / D3-05） |
| D5-07 | `jni.rs:884-912` — 走子第二步 take_selected 先消费选中态，can_move/try_move 失败则选中丢失，玩家须重选起点 — `let sel = with_lock(...take_selected())` | — | 跨域重复（ROUND_24 D5-07） |
| D5-08 | `jni.rs:222-229` — 疑 record_move_fx 在 `Ev::Dead` 误判同归 — 撤回：ROUND_24 D5-R1 host 实测 `from_empty=true/to_empty=false`，目标格非空 | — | 撤回误报 |
| D5-09 | `evt.rs:237` — 疑 `Ev::Mine => "move"` 与原版挖雷音不符 — 撤回：ROUND_47 D5-05 已核 C evt55_sfx 同名分流 | — | 撤回误报 |
| D5-10 | `gametest.rs:75-106` — 60 局全和棋判据恒真且无事件码分布断言 — `host: light=(0,0,10,0) dark=(0,0,10,0)` | — | 跨域重复（ROUND_24 D5-03 / ROUND_81 D5-04） |

## D6 交付物包管理（0 真 / 1 撤回 / 9 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `dist/MANIFEST.md:17` — 「64 位 so」基准仍指向 C 参考树 `src_rs/dist/libjunqi_rs.so`，非 Rust 交付 so — `64 位 so: rev64/forward/src_rs/dist/...` | — | 跨域重复（ROUND_24 D6-01） |
| D6-02 | `hash_baseline_consistency_check.py:66-80` — 哈希门禁只核 Rust APK 三处 + phase3 两处，phase0/1/2 md5 从不实算 — 全文仅 `p3_apk` / `APK` 两路径 | — | 跨域重复（ROUND_24 D6-04 / ROUND_61 D6-02） |
| D6-03 | `rebuild_rust_apk.sh:74-76` — `cp -f $WS/rev64/dist/spak_res/*` 全量拷贝入 assets，与 refs 清单 63 张口径分叉 — `cp -f .../spak_res/*` | — | 跨域重复（ROUND_24 D6-02） |
| D6-04 | `build_phases.sh:89-108` — inject_spak_res 按 refs 清单注入，与 Rust APK 全量口径分叉 — `inject_spak_res` | — | 跨域重复（ROUND_24 D6-03） |
| D6-05 | `sfx.rs:9-22` — 14 WAV 以 include_bytes 内嵌，缺逐资源内容哈希门禁（只验 len>44） — `"flip" => include_bytes!(...data_junqi_flip.wav)` | — | 跨域重复（ROUND_47 D2-02 WAV 判据主域） |
| D6-06 | `dist/MANIFEST.md:22-26` — Rust APK md5 / so md5 三处基准（本轮未实跑，引用前轮实证） — `81808a84…` / `54c55747…` | — | 跨域重复（ROUND_24 哈希三处一致实证） |
| D6-07 | `rev64/forward/src_rs/zipalign_apk.py` — STORE_EXT 曾漏 `.dex` 致 MuMu dexopt FATAL（ROUND_05 已修） — `STORE_EXT` | — | 跨域重复（↔已修，AGENTS 历史条目） |
| D6-08 | `dist/MANIFEST.md:26` — 交付基准宣称全链 PASS 但无事件/复盘/统计实证 — `走子/悔棋/终局/重进` | — | 跨域重复（ROUND_39 D6-01） |
| D6-09 | `rebuild_rust_apk.sh:74-79` — STORE→zipalign→v1+v2+v3 三件套，缺一装不上（本轮只读复核，无新缺口） — `store_compressed.py` + `zipalign -f -p 4` | — | 跨域重复（多轮持续项，正面核验） |
| D6-10 | MANIFEST phase0/1/2 md5 漂移 — 撤回：与 D6-02 同族合并（ROUND_61 D6-05） | — | 撤回误报 |

## D7 翻译忠实度（0 真 / 2 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `evt.rs:135-209` — 73 名表逐名对齐原版 .rodata（含 `Junqi.GameType%d`），但 `event_names_alignment_check.py` 已删仍被文档引用 — `JQ_EVENT_NAMES_73[72]="Junqi.GameType%d"` | — | 跨域重复（ROUND_17/18 D2 主域） |
| D7-02 | `evt.rs:16-24` — EV_NAME 7 码映射 EV_MINE=Junqi.Move，与 `SPEC_BUSINESS.md:64,70` 口径一致（正面核验） — `EV_NAME = ["Junqi.Move", ...]` | — | 跨域重复（ROUND_01+ D5 持续） |
| D7-03 | `state.rs:151-169` — Ev::is_capture 四类吃子分类，规格依据 ruleflip 原文 — `matches!(self, Eat|Bomb|Flag|Dead)` | — | 跨域重复（ROUND_24/49 分类主域） |
| D7-04 | `rules.rs:311-396` — try_move 事件分派与 C 正向行为级对齐（非汇编级逐指令） — `Ev::Mine` / `Ev::Bomb` 逐分支 | — | 跨域重复（多轮持续） |
| D7-05 | `evtest.rs:2-5` — 「C 行为基准」措辞变体，purity 正则变体绕过 — `对齐 C 行为基准` | — | 跨域重复（ROUND_43 D7-05 / ROUND_93 D7-09） |
| D7-06 | `save.rs:15-16` — N_REPLAY=512 < 和棋 1000 步，长局复盘静默截断 — `pub const N_REPLAY: usize = 512` | — | 跨域重复（FIX_QUEUE F-18） |
| D7-07 | `jni.rs:972-1005` — OnEvent 只做名→码→sfx→属性，账号/联机 43 名无业务实现（诚实边界） — `_ => None` in code_for_event_name | — | 跨域重复（ROUND_47 D5 / SPEC 诚实边界） |
| D7-08 | `sfx.rs:19-22` — 14 WAV 表中 click.wav 原版 SPAK 缺失，用 pop 替代 — `"pop" => include_bytes!(...data_ui_pop.wav)` | — | 跨域重复（ROUND_47 D2-04） |
| D7-09 | `rules.rs:322-328` 炸弹撞旗注释「依据 rulelay 原文」疑逆向依据残留 — 撤回：rulelay/ruleflip 是原版业务规格（AGENTS 合法事实源第一类），非反汇编地址 | — | 撤回误报 |
| D7-10 | `evt.rs:3-5` 注释「对齐 C evt55_dispatch.c」疑逆向依赖 — 撤回：C 正向参考树仅作事实源参照（AGENTS 明示），非逆向翻译体/反汇编依据 | — | 撤回误报 |

## D8 git 卫生与规范（0 真 / 1 撤回 / 9 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `.git/hooks/pre-commit` 仅校验三处哈希，不校验 `INDEX_FORWARD.md:28` 测试数/行数 — `hash_baseline_consistency_check.py` 只比 md5 | — | 跨域重复（ROUND_24 D8-01） |
| D8-02 | `rev64/tools/install_hooks.sh` 装钩到本地 `.git/hooks` 不入版本库，新 clone 需手动跑 — 脚本头自承 `clone 后需 install` | — | 跨域重复（ROUND_24 D8-02 / F-24） |
| D8-03 | `.gitignore` 排除 `*.so`/`*.apk` 等二进制，哈希基准文档入库必然漂移 — 多轮持续项 | — | 跨域重复（ROUND_12 D8-N1 主域） |
| D8-04 | `dist/MANIFEST.md:17` 64 位 so 指向 C 参考树，与 Rust 交付 so 双源 — `src_rs/dist/libjunqi_rs.so` | — | 跨域重复（ROUND_24 D6-01 主域） |
| D8-05 | `INDEX_FORWARD.md:28` 规模数字漂移未被 pre-commit 拦截 — `8,092 行 / 135 测试` | — | 跨域重复（ROUND_24 D3-01 主域） |
| D8-06 | 工作树多个未跟踪 `ROUND_*.md` + `ROUND_ANGLES.md` / `SUBAGENT_INSTRUCTIONS.md` — 并行审计流水线中间态 — `?? ROUND_25.md` 等 70 项 | — | 跨域重复（ROUND_61 工作树同项） |
| D8-07 | `adversarial_audit_pipeline.sh` verify 只查三锚点，空壳含「域/撤回/P0」即 PASS — `ROUND_02 D2-09` 实证 | — | 跨域重复（ROUND_02 D2-09） |
| D8-08 | `game_dev_pipeline.sh:152-158` G6 不验 ROUND 台账产出 — 注释自承「只证明任务书就绪」 | — | 跨域重复（ROUND_24 D2-07 主域） |
| D8-09 | `FIX_QUEUE.md:111` F-42（复盘不还原 cfg）仍标待修，与 `save.rs:106-141` 现行无 cfg 快照一致 — `| F-42 | P2 |` | — | 跨域重复（FIX_QUEUE 持续项） |
| D8-10 | 工作树两个未跟踪审计指令文件疑应提交 — 撤回：按本任务约束「只写 ROUND_62.md、不提交」，属临时输入而非 git 卫生缺陷 | — | 撤回误报 |

## D9 正向业务对齐（2 真 / 2 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `asset.rs:980` — 「步数」取 `st.total`（EventCounter.total，含 Flip），而 `rules.rs:455-468` 明定「翻棋不计步」；翻棋模式下显示的步数被 flip 事件抬高 — `for (v,..) in [(blue,560),(red,620),(st.total,680),(flips,718)]` | P2 | 真问题（NEW） |
| D9-02 | `asset.rs:979,1001` — 「回合」标签实际对应 `flips`（翻棋次数）而非回合数；蓝红交替 1 回合=2 步，语义错配 — `let flips = st.by_code[Flip]` / `(4,300,718,..) // 回合` | P3 | 真问题（NEW） |
| D9-03 | `asset.rs:975-979` — 「蓝方=Move+Eat / 红方=Bomb+Dead」按事件类型硬分阵营，Bomb/Dead 可由蓝方触发（玩家送死/同归），统计归属错 — `let red = st.by_code[Bomb]+st.by_code[Dead]` | — | 跨域重复（ROUND_40 D5-01） |
| D9-04 | `jni.rs:1270-1272` — jq.stats 拼 7 段统计串，工具侧无解析器，格式变更无门禁发现 — `format!("{}:{}:... t{}",...)` | — | 跨域重复（ROUND_42 D6-01 / ROUND_92 D9-06） |
| D9-05 | `jni.rs:1265-1273` — ☰ btn5 进 Stats 只 begin_popup，无 save_live_state（统一保存点只在 Stats→Replay 调用） — `u.set_screen(ui::Screen::Stats)` | — | 跨域重复（ROUND_07 D9-N5 / F-09） |
| D9-06 | `save.rs:21-36` — Replay 结构无终局成因字段（认输/和棋不记录），终局态靠 live_state 恢复 — `seq / is_flip / n / cur` 无终局字段 | — | 跨域重复（RSAVE-002 / FIX_QUEUE 持续） |
| D9-07 | `save.rs:106-141` — rewind_to 不还原 cfg，重放按当前 cfg 分叉；`jni.rs:1366/1400` 入口曾忽略返回值 — `st.cells = self.init_cells;` 无 `st.cfg` | — | 跨域重复（FIX_QUEUE F-42 / F-43 / ROUND_22 D5-01） |
| D9-08 | `jni.rs:1404-1406` — Stats「删除」只重建 rp，磁盘 autosave 未删，诊断标签 `delete` 语义误导 — `g.rp = Replay::new(&g.state)` | — | 跨域重复（ROUND_39 D9-04） |
| D9-09 | `jni.rs:1342-1386` — 疑复盘控制条 5 按钮有未接线假按钮 — 撤回：btn0~4 全有分支（菜单/prev/next/jump/返回），几何 datah_107 对齐 | — | 撤回误报 |
| D9-10 | `jni.rs:61` — 疑 sound_on=false 后走子仍播音效 — 撤回：`if !sound_on { return; }` 门控成立（ROUND_47 D9-05） | — | 撤回误报 |

## D10 真机与设备侧（0 真 / 2 撤回 / 8 跨域重复；本域只读分析，未连设备）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `jni.rs:1004` — jq.on_event 属性每次事件写，全 `rev64/tools` 零消费点 — `setprop("jq.on_event", format!("{}->{} idx73={:?}",...))` | — | 跨域重复（ROUND_72 D10-01 / ROUND_42 D1-06） |
| D10-02 | `jni.rs:940` — jq.drain 只在兑现时写，无入队计数，连点守恒不可核 — `setprop("jq.drain", &format!("cell{}",cell))` | — | 跨域重复（ROUND_38 D10-04 / ROUND_69 D2-01） |
| D10-03 | `jni.rs:1270` — jq.stats 属性真机侧无消费（同 D9-04，本域登记设备通道） — `setprop("jq.stats",...)` | — | 跨域重复（ROUND_42 D6-01 主域） |
| D10-04 | `rust_all.sh:351-354` — 真机（DEV=DEV_REAL）路线无属性判据，靠截图非黑比+pid+tombstone，事件/复盘/统计无像素判据 — `DEV_REAL` 分支 | — | 跨域重复（ROUND_24 D10 / 多轮持续） |
| D10-05 | `e2e_touch_check.sh:34-36` — 单击即翻判据固定 sleep 后只读一次属性，慢设备假 FAIL — `M=$(prop jq.move); T=$(prop jq.touch)` | — | 跨域重复（ROUND_81 D10-04） |
| D10-06 | `e2e_touch_check.sh:26-27` — 启动/重进固定 `sleep 4`，违反 CODE_STYLE §11「固定 sleep→轮询」 — `sleep 4` | — | 跨域重复（ROUND_24 D2-08） |
| D10-07 | `log.rs:62-72` — setprop 每次同时写私有目录探针，真机 Android 17 拒写 jq.* 时该探针仍可作为降级通道 — `File::create(...jq_native_probe)` | — | 跨域重复（ROUND_24 D1-05，条件性） |
| D10-08 | `jni.rs:362` — movetest 钩子注释「对齐 C setprop jq.movetest 范式」，真机 Android 17 拒写 jq.*（FIX_QUEUE F-23） — `setprop jq.movetest` | — | 跨域重复（ROUND_43 D10-05） |
| D10-09 | 疑 jq.touch 后缀污染 jq.move 判据 — 撤回：jq.move 由 apply_player_cell 独立写，互不干扰（ROUND_69 D10-02） | — | 撤回误报 |
| D10-10 | 疑 `wait_prop jq.move Move`（15×1s）被 500ms 延迟+100ms tick 拖超时 — 撤回：15s 余量充足（ROUND_69 D2-03） | — | 撤回误报 |

---

## 核验结论（对主视角「事件与反馈」的逐条回答）

1. **7 类事件码与名级映射是否自洽？** —— 自洽。`evt.rs:16-24` EV_NAME（0-6）与 `:31-58` `as_u8/from_u8`、`:230-240` `sfx_for_code`、`:243-256` `sfx_for_name` 逐码交叉断言（`:289-301`）成立；EV_MINE 名级=Junqi.Move 的同名分桶为既定设计（ROUND_01+ 持续项），本轮复核非新缺陷。
2. **`code_for_event_name` 是否失配？** —— 按名上报挖雷恒归 EV_MOVE（D5-02，持续）；终局名返回 None 不计 EventCounter（ROUND_47 D5-04）。两者均非本轮 NEW，归跨域重复。
3. **FX 打点（吃子环/同归起点/翻棋/AI 橙脉冲）是否忠实？** —— 判据链成立：`state.rs:167-169 is_capture` 四类分类 + `jni.rs:222-229` 落点后置判定 + `asset.rs:645-685` 四路消费。`Ev::Dead` 误判同归经 ROUND_24 D5-R1 决定性探针证伪（D5-08 撤回）；cell/ms 原子撕裂、同归两格时间戳不同源均为前轮已记（D1-04 / D4-06）。
4. **音效映射是否分叉？** —— 码/名两链 7 码逐码相等（evt.rs:299-300）；`Ev::Mine => move` 与原版同名分流一致（D5-09 撤回）；`GameOver/Over => draw` 而 over.wav 不使用为 ROUND_47 D5-03 已记，归跨域。
5. **复盘记录是否确定性？** —— 否，但根因已入 FIX_QUEUE：`Replay` 无 cfg 快照（F-42，D9-07）、复原不还原终局成因靠 live_state（RSAVE-002，D9-06）、返回游标复位已修（F-07）。本轮不重复计真问题。战况统计步数含翻棋 / 回合显示翻棋数（D9-01/02）与 draw_number 溢出（D4-01）为首轮发现的新反馈缺陷。
6. **事件统计的生命周期是否闭环？** —— 否（本轮最重要 NEW）：OnCreate 不重置 `g.cnt`（D1-01，P2）使统计跨局累计；OnEvent 接线后会与生产步双计（D5-01，P3，潜伏）；这两类「计数器所有权」缺口前轮未覆盖。

## Top 优先修复（按 P 级 + 影响面）

1. **P2 — `jni.rs:646-662`（D1-01）**：OnCreate/新局统一重置点补 `g.cnt = evt::EventCounter::new()`，与 state/ui/rp/live_state/undo 一起原子重置；否则旋屏重建或「再来一局」后战况统计把上一局事件累加，玩家可见错误数字。建议加桌面单测断言「重置后 `cnt.total==0`」。
2. **P2 — `asset.rs:980`（D9-01）**：「步数」改用真实走子计数（排除 Flip），或明确把翻棋作为独立维度；现用 `EventCounter.total`（含 flip）与 `rules.rs:455`「翻棋不计步」契约直接冲突。
3. **P3 — `asset.rs:502-513`（D4-01）**：draw_number 增加框宽边界（传入 box width 而非仅 canvas width），防 2+ 位统计数字溢出 90px 信息框。
4. **P3 — `jni.rs:988-993`（D5-01）**：OnEvent 的 `c.record(cv)` 应在「事件来自 Java 侧、生产步未计」时执行；若 Java 转发 native 已计事件，需去重（如只在 idx73 命中且非主 6 名时计），避免接线后双计。

## 方法论沉淀

- **主视角聚焦「事件的生产→计数→反馈→复盘」全链**：逐段核对 Ev 分类（state.rs）、事件码表（evt.rs）、结算分派（rules.rs）、FX 打点（jni.rs）、统计绘制（asset.rs）、记录重建（save.rs），而非只扫单一文件，因而抓到前轮未覆盖的「计数器生命周期」缺口（D1-01/D5-01）。
- **「数字正确」≠「标签正确」**：D9-01/02 不是数据丢失，而是 EventCounter 语义与 UI 标签语义错配；验证反馈层必须把「标签文案」与「数值来源」两列对照（蓝方/红方/步数/回合 ↔ Move+Eat/Bomb+Dead/total/flips）。
- **撤回纪律**：18 条撤回均写清撤回依据（host 实证 / 前轮证伪 / 设计语义 / 同族合并），包括多条反复出现的 `Ev::Dead` 同归误报与 u64 溢出疑点，不把已证伪项硬标真问题。
- **去重纪律**：77 条跨域重复逐条标注主域轮次（ROUND_24/26/32/38/40/42/47/49/61/69/81/92 等）与 FIX_QUEUE 编号（F-18/F-19/F-41/F-42/F-43），60+ 轮连续审计下如实标注重复是硬要求。
- **静态边界**：本轮未连设备、未 cargo build/test，P0=0；D10 全部为只读代码分析，不写任何 `jq.*` 属性、不污染生产态。工作树未改任何源码，仅新增本台账。

---

候选总数=100，真问题=5/撤回=18/跨域重复=77/未开域=0。
