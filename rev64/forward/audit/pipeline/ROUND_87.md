# 对抗审计台账 ROUND 87

> 生成：2026-11-25 ｜ 任务书：`BRIEF_87.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：生产代码 clean；`pipeline/` 下并轮子代理 ROUND_25~97 台账及本轮指令文件 untracked（未改生产代码）｜ 方法：静态逐行审计（未连设备、未 cargo build/test）
> 本轮主视角：**事件与反馈（Ev 分类 / 事件码 / FX / 音效映射 / 复盘记录）**
> 去重基准：`ROUND_01..97.md` + `FIX_QUEUE.md` 全量 grep；已记项一律标「跨域重复/持续」，不重复计新增真问题。

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | FX 原子/捕获/单一真值源/锁毒化 | 3 | 2 | 5 |
| D2 工具链门禁 | 事件注入 fuzz / 门禁死变量 / 事件分流 | 3 | 2 | 5 |
| D3 文档一致性 | SPEC §11/§13 追溯 / 注释口径 | 3 | 1 | 6 |
| D4 渲染 GL | FX 打点/数值合成/动画窗口 | 2 | 2 | 6 |
| D5 事件规则 | Ev 分类/码分流/反馈/复盘计数 | 6 | 2 | 2 |
| D6 交付物包管理 | 清单日期/哈希/复盘判据 | 1 | 2 | 7 |
| D7 翻译忠实度 | 码/名计数口径/fuzz 模式/头注 | 2 | 2 | 6 |
| D8 git 卫生与规范 | 审计指令文件入库/工作树 | 1 | 2 | 7 |
| D9 正向业务对齐 | 复盘入口守卫/AI 音/控制条语义 | 3 | 1 | 6 |
| D10 真机与设备侧 | 事件分流只读判据/E2E 模式 | 2 | 2 | 6 |
| **合计** | | **26** | **18** | **56** |

分级：**P0 = 0**（静态审计，无设备实测，按纪律不造 P0）／**P1 = 1**（D7-01 码/名计数口径与「对齐 C」声明实质分叉）／**P2 = 6**／**P3 = 19**。
未开域：**0**（10 域全开；D6 仅 1 条低等级真问题，哈希实算全一致，如实记少，不凑数）。

---

## D1 代码质量（3 真 / 2 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `sfx.rs:107` — `if let Ok(mut pool) = MP_POOL.lock()` 在锁中毒时静默跳过入池；此时 `start()` 已成功的 MediaPlayer 既不归池也未 release → 泄漏。同文件 `release_all:43-46` 与 `log.rs:43` 均有 `into_inner()` poison 恢复，唯此处无 — `if let Ok(mut pool) = MP_POOL.lock()`；ROUND_15 D3-N1 只补了 `new_global_ref` 失败分支，未覆盖 poison | P3 | 真问题（新，可复现定位） |
| D1-02 | `jni.rs:248` — `fn inv_check` 相对同 `imp` 模块内其他函数（`:240 cell_eq` 4 空格缩进）整体左移 0 缩进，rustfmt 契约漂移；ROUND_24 改局部快照时残留的排版伤疤，易误导读者误判函数已出模块 — `fn inv_check(before: &State, after: &State, ...)` 顶格 | P3 | 真问题（新） |
| D1-03 | `asset.rs:975-978` — Stats 数值索引用 `Ev::Move as usize` 裸判别值转下标，而 `evt.rs:33` 已有 `Ev::as_u8()` 单一真值源；同一判别知识两处硬编码，枚举序调整时统计静默错位（ROUND_40 已记该段「归属分阵营错」，本条为同行的**索引来源**缺口，不重复计其归属结论） — `st.by_code[crate::state::Ev::Move as usize]` | P3 | 真问题（新） |
| D1-04 | `rules.rs:372-374` — 疑 `Ev::Dead` 送死清 from 但不清 `moves_since_eat` 与 `is_capture()=true` 矛盾 — 撤回：`src_rs/rules.c:845-847` 明确「EV_DEAD 送死无子被吃**不**清零 moves_since_eat」（AUD-1000 B01-022 已修），Rust 忠实，非缺陷 | — | 撤回误报 |
| D1-05 | `evt.rs:76-79` — 疑 `EventCounter::record` u64 无上限会溢出 — 撤回：ROUND_05 W-06 已裁定 u64 单调递增属设计语义，无溢出可达路径 | — | 撤回误报 |
| D1-06 | `jni.rs:160-171` FX cell/ms 分两次 Release 写 / 两次 Acquire 读，渲染可拿「新 cell+旧 ms」撕裂对 — 归 ROUND_26 D1-01 主域 | — | 跨域重复 |
| D1-07 | `jni.rs:60-73` vs `:994-1002` 事件音效与 OnEvent 各写一份 `G_ACTIVITY.load→play→exception_clear` — 归 ROUND_97 D1-02 主域 | — | 跨域重复 |
| D1-08 | `sfx.rs:36-38` `unsafe impl Send/Sync for SharedGlobalRef` 冗余 unsafe — 归 ROUND_97 D1-05 主域 | — | 跨域重复 |
| D1-09 | `log.rs:70` `setprop()` 每次调用 `File::create` 写私有目录，事件高频时 I/O 放大 — 归 ROUND_24 D1-05 主域 | — | 跨域重复 |
| D1-10 | `jni.rs:222-229` `record_move_fx` 判据 `st.cells[to].is_empty()` 依赖 try_move 后置状态 — 归 ROUND_24 D1-07 主域 | — | 跨域重复 |

## D2 工具链门禁（3 真 / 2 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `fuzztest.rs:81-92` F3「事件注入」只验 `ev_name` 非空 + 映射函数不 panic，**无任何映射真值断言**：把 `sfx_for_code(Eat)` 改成 `"move"`、把 `ev_name(Mine)` 改成 `"Junqi.Eat"` 均不失败；`evt.rs:94-102` 的单测只覆盖固定 7 码，fuzz 层无法检出系统性错映射 — `let _ = ev_name(code); let _ = sfx_for_code(code); assert!(!ev_name(code).is_empty());` | P2 | 真问题（新，判据鉴别力） |
| D2-02 | `event_code_map_check.py:24` `EVT_NAMES = os.path.join(ROOT, "rev64/dist/event_names_76.json")` 定义后全文零消费（`:26-89` 只读 `MAP` 与 `ORIG_SO`），死变量掩盖「76 名清单未参与门禁」事实 — `EVT_NAMES = ...` 仅此一处 | P3 | 真问题（新） |
| D2-03 | `rust_all.sh:278-282` — E2E 清 `jq.move NONE` 后单次 tap 等 `jq.move=Move`，只覆盖 7 码中的 Move；主视角的 Flip/Eat/Bomb/Dead/Mine 五码在设备端无等价只读判据（暗棋默认下该 tap 实为 Flip → 该判据与模式强耦合） — `wait_prop jq.move Move && log "PASS 走子 Move"` | P2 | 真问题（新） |
| D2-04 | `sfx.rs:142-154` — 疑 `sound_xml_names_covered` 未挂 cargo test 门禁 — 撤回：ROUND_15 D2-N2 修后直接调 `wav_bytes` 验 match 臂，ROUND_95 D2-05 已复核随全量 cargo test 跑 | — | 撤回误报 |
| D2-05 | `event_code_map_check.py:22` — 疑硬编码 `/tmp/opencode/orig_so/...` 构成门禁假绿 — 撤回：本轮实读该文件存在（1435156B），且缺文件时脚本抛 `FileNotFoundError` 非零退出 = FAIL 而非静默绿；其脆弱性归 ROUND_28 D10-05 跨域，不重复计 | — | 撤回误报 |
| D2-06 | `sfx_map_check.py:66-69` 判据④ `miss_ev` 算出后从不写入 `fails`，恒真 — 归 ROUND_97 D2-01 主域 | — | 跨域重复 |
| D2-07 | `sfx_map_check.py:29,34` 门禁基准取 C 树 `src_rs/jni_bridge.c`，完全不读 Rust `sfx.rs`/`evt.rs` — 归 ROUND_97 D2-02 主域 | — | 跨域重复 |
| D2-08 | `sfx_play_chain_check.py:34-37` 播放入口判据只列 8 名，缺 eat/bomb/flag/dead/flip — 归 ROUND_72 D2-03 主域 | — | 跨域重复 |
| D2-09 | 三音频脚本（sfx_map/sfx_play_chain/sfx_coverage）零挂载进 rust_all — 归 ROUND_72 D2-06 主域 | — | 跨域重复 |
| D2-10 | `jni.rs:428-439` cfgtest clone probe `writable=probe.cfg[4]==0` 恒真 — 归 ROUND_23 D5-04 主域 | — | 跨域重复 |

## D3 文档一致性（3 真 / 1 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `SPEC_HUMAN_PLAY.md:361` §13 追溯矩阵 §11 事件行只列 `counter_by_code`/`ev_name_mapping`/`ev_code_values`/`names_73_count_and_key`，漏 `evt.rs:289 event_name_dispatch_chain` 与 `sfx_tests::sfx_mapping_matches_original`（commit 42018cf2/ce5dc7f 后新增）— `§11 事件 | evt::counter_by_code / ev_name_mapping / ev_code_values / names_73_count_and_key` | P3 | 真问题（新） |
| D3-02 | `SPEC_HUMAN_PLAY.md:312-327` §11「事件契约（音效/统计）」只写 7 码/名映射与计数，**无 FX 反馈层条款**：`Ev::is_capture()` 四类吃子环、`G_FX_AI_FLIP` 橙色脉冲、`G_FX_MUTUAL_FROM` 双格同亮三条用户可感知反馈在规格中零锚点 — 全节 grep 无 `吃子环`/`橙`/`mutual` | P3 | 真问题（新） |
| D3-03 | `gametest.rs:150` 注释写 `C evverify run_case("bomb", 27, 32, EV_EAT, ...)`，但紧邻测试名 `run_case_tie_eat` 且断言为同级互杀 EV_EAT；注释保留旧 case 名「bomb」易误导读者以为测的是炸弹 — `// C evverify run_case("bomb", 27, 32, EV_EAT ... )` | P3 | 真问题（新，注释口径） |
| D3-04 | `sfx_for_name` 与 C `evt55_sfx.c` 逐名分叉 — 撤回：ROUND_05 W-01 / ROUND_97 D3-R1 已逐名核对 Lose/Resign/ResignConfirm 三归并臂全等，本轮复核无新分叉 | — | 撤回误报 |
| D3-05 | `save.rs:4,95,130` 三处「复盘=明棋范式(强制全 revealed=1)」与 `:123-125` 已删强制相反 — 归 ROUND_01 D5-07 / ROUND_36 D3-03 主域 | — | 跨域重复 |
| D3-06 | `SPEC_HUMAN_PLAY.md:209` §7 强制 revealed=1 与 save.rs 相反 — 归 ROUND_24 D7-03 / F-19 主域 | — | 跨域重复 |
| D3-07 | `INDEX_FORWARD.md:28` 「8,092 行 / 135 测试」与实测 ~10,056 行 / 152 测试漂移 — 归 ROUND_24 D3-01 主域 | — | 跨域重复 |
| D3-08 | `jni.rs:980` 注释自承 smali 未调用 OnEvent，与 F-05「已接线」口径矛盾 — 归 ROUND_47 D3-10 主域 | — | 跨域重复 |
| D3-09 | `evt.rs:3` 头注把 C 参考树 `evt55_dispatch.c` 当对齐真值 — 归 ROUND_68 D5-01 主域（本轮 D7-01 记其行为分叉，不重复计合规口径） | — | 跨域重复 |
| D3-10 | `SPEC_HUMAN_PLAY.md:271-276` §9.4 AI 门控未写 500ms 应着/催办/输入缓冲 — 归 ROUND_24 D3-03 主域（db145cfc 已部分同步 §2/§3） | — | 跨域重复 |

## D4 渲染 GL（2 真 / 2 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `asset.rs:645,659,672,685` 四类 FX（capture/mutual/flip/ai_flip）各走一次 `ui_anim`，每帧从 `jni.rs:160-171` 的四组 static 手工搬运（`set_ui_fx:127-141`）；**重开/读档/换局路径 grep 全仓无 `G_FX_*.store(-1)`**，若新局在旧动画 320ms 窗口内开始，旧吃子环/橙脉冲闪在新盘上 — `grep 'G_FX_.*store(-1)'` 零命中；`ui_anim:170 WINDOW_MS=320` | P3 | 真问题（新，grep 决定性） |
| D4-02 | `asset.rs:975-979` 数值框 4 项（蓝/红/步/回合）统一 `draw_number(t, v, ...)`，`v` 是 u64 累计事件数；`draw_number:504` 挡 `>9_999_999` 后无法表达，超长对局（多局累计不重置 cnt）统计静默失真 — `if v > 9_999_999 { return; }` 与 OnCreate 未清 cnt | P3 | 真问题（新） |
| D4-03 | `asset.rs:684-694` — 疑 AI 橙脉冲画在棋子下方被盖住 — 撤回：ROUND_88 D4-05 已证绘制在棋子之后且 pad 外扩 10px，实际可见 | — | 撤回误报 |
| D4-04 | `asset.rs:292 Tex::White => unreachable!()` — 疑可达致渲染线程 panic — 撤回：ROUND_24 D4-R1 已证 `:267 texture_rgba` 对 White 返回 None，不可达 | — | 撤回误报 |
| D4-05 | `wgpu_thread.rs:209-229` `cached_size` 首帧后永不重读 — 归 ROUND_24 D4-01 主域 | — | 跨域重复 |
| D4-06 | `wgpu_thread.rs:121-124` `attach_current_thread` 无 detach — 归 ROUND_24 D4-02 主域 | — | 跨域重复 |
| D4-07 | `render/gles.rs:21-30` `button_hit` 不走 ViewTransform（死代码） — 归 ROUND_24 D4-03 主域 | — | 跨域重复 |
| D4-08 | `asset.rs:160` 注释「260ms 窗口」vs `:170 WINDOW_MS=320` / `jni.rs:159` 260ms — 归 ROUND_24 D4-05 主域 | — | 跨域重复 |
| D4-09 | `asset.rs:162-172` `ui_anim` 墙钟回拨 + `saturating_sub` 令动画窗口异常 — 归 ROUND_41 D5-01 / ROUND_88 D4-03 主域 | — | 跨域重复 |
| D4-10 | `jni.rs:196,204` `fx_capture`/`fx_mutual_from` 各调一次 `fx_now_ms()`，同归双格窗口起点差数毫秒 — 归 ROUND_49 D4-02 主域 | — | 跨域重复 |

## D5 事件规则（6 真 / 2 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `jni.rs:222-229` `record_move_fx` 仅对 `ev.is_capture()`（Eat/Bomb/Flag/Dead）打点；`Ev::Mine` 被 `state.rs:167-169` 明确归为非吃子（`雷本身不参与棋子环反馈`），于是**工兵挖雷拆掉一颗雷时 capture/mutual 两通道都不亮**，玩家看不到关键交互结果。14 WAV 中无专属 mine 音，视觉是唯一可补反馈 — `if ev.is_capture() { fx_capture(to); ... }`，Mine 分支无通道 | P3 | 真问题（新，反馈缺失） |
| D5-02 | `jni.rs:1404-1406` Stats「删除」只 `g.rp = Replay::new(&g.state)`，**不清 `g.cnt`（EventCounter）也不清 FX statics**；随后打开 Stats 仍显示已「删除」记录对应的累计事件数，反馈自相矛盾（ROUND_39 D9-04 只记「未删磁盘 autosave」，本条为同出口的统计/FX 残留，不同对象） — `with_game(|g| { g.rp = crate::save::Replay::new(&g.state); });` | P3 | 真问题（新） |
| D5-03 | `jni.rs:863` 玩家翻棋 `cnt.record(Ev::Flip)` 与 `:821` AI 翻棋 `cnt.record(Ev::Flip)` 共用同一码桶；FX 层已用 `G_FX_FLIP`（白）/`G_FX_AI_FLIP`（橙）两通道区分「我翻 vs 电脑翻」，统计层却无法回答同一问题 — `cnt.record(crate::state::Ev::Flip)` 两处同码 | P3 | 真问题（新，反馈不对称） |
| D5-04 | `jni.rs:991` OnEvent 只对 `code_for_event_name` 命中的 6 个主名 record；`evt.rs:260-269` 明确 Win/Lose/Draw/GameOver 等终局名返回 None → 名级事件分发即便接线，终局事件在 EventCounter 中永久缺席，「事件链统计」覆盖不全 — `_ => None` in `code_for_event_name` | P3 | 真问题（新，与 ROUND_47 D5-04 同根但本条从名级表设计侧定位） |
| D5-05 | `evtest.rs:250-259` `run_case_mine_off` 注释引用 C `run_case("mine-off", 49, 54, EV_DEAD, STG_OVER, SIDE_BLUE)`，但函数体只断言 `ev == Ev::Dead`，**stage/winner 两维无断言**；C 侧的三元组契约在 Rust 回归中退化为单维，cfg2 关时的困毙收口无回归保护 — `assert_eq!(ev, Some(Ev::Dead), ...)` 为唯一断言 | P3 | 真问题（新，回归维度缺失） |
| D5-06 | `fuzztest.rs:23-49` F1 随机对弈固定 `st.cfg = [1,1,1,1,0]`（明棋），而 `state.rs:247` 发货默认 `MODE_FLIP`；flip/EV_FLIP/0xFF 定色这条玩家必经事件链在渗透轮零覆盖（ROUND_38 D2-04 只记复盘 AI level 固定，未记模式） — `st.cfg = [1, 1, 1, 1, 0];` | P3 | 真问题（新） |
| D5-07 | `asset.rs:975-979` Stats 把 Move+Eat 当蓝方、Bomb+Dead 当红方，事件码无阵营属性 → 红方吃子计入蓝方 — 归 ROUND_40 D5-01 主域 | — | 跨域重复 |
| D5-08 | `evt.rs:76-79` EventCounter 不在 `undo_restore` 范围，悔棋回退后统计仍含撤销步 — 归 ROUND_39 D5-01 主域 | — | 跨域重复 |
| D5-09 | `Ev::Dead` 送死不清 `moves_since_eat` — 撤回：C `rules.c:845-847` 明确该语义正确（见 D1-04），本域不重复撤回理由 | — | 撤回误报 |
| D5-10 | `sfx_for_code(Ev::Mine)="move"` 缺专属挖雷音 — 撤回：原版 14 WAV 无 mine 资源，属诚实边界且 `evt.rs:9` 已有注，非缺陷 | — | 撤回误报 |

## D6 交付物包管理（1 真 / 2 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `dist/MANIFEST.md:2` 头部「生成: 2026-11-17」陈旧：`:19-26` Rust 交付物 11-23 补录、`:39-56` 真机五判据 11-22 复验、`:54-57` 防抖轮次，清单实际跨越 11-17~11-25；审计追责时「生成日」不可信 — `# 生成: 2026-11-17 (AUD_ALIGN_R21 P2-1)` | P3 | 真问题（新） |
| D6-02 | `MANIFEST.md:9-12` — 疑四阶段 APK md5 与实物漂移 — 撤回：本轮实算 phase0=f47d204d / phase1=726264f1 / phase2=e399b495 / phase3=98f56e7f 与清单逐字节一致 | — | 撤回误报 |
| D6-03 | `MANIFEST.md:22` — 疑 `phase_rs_rust.apk` md5 漂移 — 撤回：实算 `81808a841b45fc56a9def23ac816856f` 与清单一致 | — | 撤回误报 |
| D6-04 | `MANIFEST.md:17` 64 位 so 基准仍指向 C 树 `src_rs/dist/libjunqi_rs.so` 且无 md5 — 归 ROUND_24 D6-01 主域 | — | 跨域重复 |
| D6-05 | `rebuild_rust_apk.sh:74-76` 全量拷贝 spak_res（含非纹理）与 refs 63 张口径分叉 — 归 ROUND_24 D6-02 主域 | — | 跨域重复 |
| D6-06 | `build_phases.sh:89-108 inject_spak_res` 按 refs 清单注入，与 Rust APK 全量口径分叉 — 归 ROUND_24 D6-03 主域 | — | 跨域重复 |
| D6-07 | `hash_baseline_consistency_check.py:66-80` 只核 Rust APK 三处 + phase3 两处，phase0/1/2 从不实算 — 归 ROUND_24 D6-04 主域 | — | 跨域重复 |
| D6-08 | `MANIFEST.md:26` 「悔棋 PASS」无存档/复盘链实证证据 — 归 ROUND_39 D6-01 主域 | — | 跨域重复 |
| D6-09 | `MANIFEST.md:43` movetest「复盘 n=3」是走子测试记录数，非复盘链判据 — 归 ROUND_39 D6-07 主域 | — | 跨域重复 |
| D6-10 | `MANIFEST.md:29-32` 四阶段包名仍 `com.cnvcs` 旧口径，与当前正向 `com.qwsaeda` 分叉（清单已诚实标注待同步） — 归 AGENTS 包名规范 / ROUND_21 主域 | — | 跨域重复 |

## D7 翻译忠实度（2 真 / 2 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `evt.rs:5,60-86` 头注/实现声称「对齐 C `jq_evt55_count_7code`、按码分流 EV_MINE 与 EV_MOVE 分桶」，但 C `evt55_dispatch.c:173-177` 实际 `ev7_name[5]="Junqi.Move"` 后走 `jq_evt55_count_by_name`，把挖雷折进 name idx 0（与 `SPEC_BUSINESS.md:78` 的「名级投影合槽」一致）；Rust `by_code[0]`/`by_code[5]` 分开计。**声明的行为与实际 C 运行时行为实质分叉**，静态判据无法检出 — 头注 `:5` `计数按码` vs C `:177 jq_evt55_count_by_name(ev7_name[ev])` | P1 | 真问题（新，口径决定性） |
| D7-02 | `save.rs:130` 注释「暗棋翻棋步：明棋范式下已全翻开 → flip 失败属既定边界」，与同函数 `:123-125`「删掉强制全翻开、按开局快照原样重放」逐字相反；读者据该注释会把正确的 flip 回放误判为违规（ROUND_01 D5-07 / ROUND_36 D3-03 记的是 `:4,95,130` 三处整体漂移，本条锁定 `:130` 对**执行分支**的误导） — `// 暗棋翻棋步：明棋范式下已全翻开 → flip 失败属既定边界` | P3 | 真问题（新，逐行定位） |
| D7-03 | `sfx_for_name` 与 C `evt55_sfx.c` 映射分叉 — 撤回：ROUND_05 W-01 / ROUND_97 D7-R2 已逐名一致，本轮复核无新增 | — | 撤回误报 |
| D7-04 | `wav_bytes` 14 臂与 sound.xml 14 名不符 — 撤回：ROUND_15 D2-N2 `sound_xml_names_covered` 逐臂验 >44B，ROUND_97 D7-R2 复核 click.wav 缺失有据 | — | 撤回误报 |
| D7-05 | `evt.rs:3` 把 C 参考树当正向真值（纯正向合规） — 归 ROUND_68 D5-01 主域 | — | 跨域重复 |
| D7-06 | `gametest.rs:11 ai_step(_me)` 忽略指定方参数，与 C `ai_step(me)` 语义漂移 — 归 ROUND_24 D7-04 主域 | — | 跨域重复 |
| D7-07 | `jni.rs:976 _value` 全函数零消费 vs C `on_event(n,v,env)` 传值 — 归 ROUND_55 D5-01/D7-01 主域 | — | 跨域重复 |
| D7-08 | `evt.rs:230-240 sfx_for_code` 无 C 真值源/交叉门禁 — 归 ROUND_05 D5-01 主域（ROUND_97 D7-01 记终局归并覆盖缺口） | — | 跨域重复 |
| D7-09 | `evt.rs:131-226` 73 名表「逐名对齐原版」只到静态字符串层 — 归 FIX_QUEUE F-05 / ROUND_03 D7-01 主域 | — | 跨域重复 |
| D7-10 | `save.rs:4,95` 明棋范式头注漂移（与 D7-02 的 `:130` 执行注释区分） — 归 ROUND_01 D5-07 主域 | — | 跨域重复 |

## D8 git 卫生与规范（1 真 / 2 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `rev64/forward/audit/pipeline/SUBAGENT_INSTRUCTIONS.md:1` 与 `ROUND_ANGLES.md:1` 在 `git status --short` 为 `??`（untracked）：子代理纪律/视角轮换表不入版本库，新 clone 后无法复现「100 候选/四类计数/去重」审计规范（ROUND_97 D8 只核 `sfx_map_check.py` 是否跟踪，未覆盖这两个文件） — `?? rev64/forward/audit/pipeline/SUBAGENT_INSTRUCTIONS.md` / `?? .../ROUND_ANGLES.md` | P3 | 真问题（新，工作树实测） |
| D8-02 | `ROUND_87.md` 自身未 commit — 撤回：本轮子代理任务明确「只写这一个文件、不提交」，未提交是纪律要求非缺陷 | — | 撤回误报 |
| D8-03 | 工作树大量 `?? ROUND_XX.md` — 撤回：均为并轮子代理台账产出，无生产代码修改；本轮开始时 `git status` 生产代码 clean | — | 撤回误报 |
| D8-04 | `.git/hooks/pre-commit` 只校验三处哈希，不校验 INDEX 规模数字 — 归 ROUND_24 D8-01 主域 | — | 跨域重复 |
| D8-05 | `install_hooks.sh` 钩子装本地不入版本库，新 clone 不自动安装 — 归 ROUND_24 D8-02 / F-24 主域 | — | 跨域重复 |
| D8-06 | 审计台账 ROUND_25~97 普遍 untracked，99 轮产出不入库即不可复现 — 归 ROUND_34 / ROUND_84 主域 | — | 跨域重复 |
| D8-07 | `sfx_map_check.py` 是否入库 — 撤回式登记：ROUND_97 D8-08 已 `git ls-files` 实锤已跟踪，本域仅登记不重复计 | — | 跨域重复 |
| D8-08 | commit `db145cfc` 自述「SPEC 滞后于代码已同步 §2/§3」但未复核 §6/§7/§8 的复盘/存档断言 — 归 ROUND_39 D8-01 主域 | — | 跨域重复 |
| D8-09 | `adversarial_audit_pipeline.sh:76-78 --verify` 仅查三锚点、空壳即 PASS — 归 ROUND_84 D2-05 / ROUND_03 D2-03 主域 | — | 跨域重复 |
| D8-10 | 本轮 ROUND_87.md 不触发 pre-commit（未 git add），哈希基准不受影响 — 正面说明：归 D8-02 同一结论，不另计 | — | 跨域重复 |

## D9 正向业务对齐（3 真 / 1 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `jni.rs:1392-1402` Stats「复盘」按钮无条件进 Replay，而 `:1424` Game→Replay 入口有 `g.rp.count() > 0` 守卫；rp 为空（终局但无走子记录，如纯翻棋未成步）时仍切 Replay 屏，`rewind_to(_, 0)` 把 g.state 重置为开局快照，玩家看到「棋盘回到开局」却无任何复盘可操作 — `if in_btn(175.0, 285.0) { save_live_state(); ... set_screen(Replay); }` 无 count 判据 | P2 | 真问题（新，屏态入口不对称） |
| D9-02 | `jni.rs:1357-1374` Replay 控制条 btn3 注释为「跳转」，实现 `target = g.rp.count()` 即**永远跳到最新步**，与 datah_107 五按钮语义「首/退/进/末」中的「跳」应到任意指定步不符，且等价于 btn4「返回终局」；用户点「跳」无可见中间态 — `_ => g.rp.count(),` 与 `_ => ... "jump_end"` | P3 | 真问题（新） |
| D9-03 | `jni.rs:878` 玩家翻棋播 `Ev::Flip` 的 `flip.wav`，`:948` AI 翻棋经 `play_sfx_with_env(ai_ev=Flip)` **播同一 WAV**；FX 层已用橙脉冲区分「电脑翻的」，听觉层无区分，用户「翻A亮B」辨识只完成一半 — `play_sfx_with_env(env, sound_on, Some(Ev::Flip))` 与 `if sound_on { play_sfx_with_env(env, sound_on, ai_ev); }` | P3 | 真问题（新） |
| D9-04 | `sfx_for_name` 对 44 个账号/联机名兜底 move.wav — 撤回：ROUND_97 D5-02 已记且 C `evt55_sfx.c:29-30` 明示为诚实边界，非本轮新增 | — | 撤回误报 |
| D9-05 | `ui.rs:182-186 difficulty_select` 无条件 `st.cfg=[1,1,1,1,1]` 重置用户规则开关 — 归 ROUND_24 D9-04 主域 | — | 跨域重复 |
| D9-06 | `jni.rs:1275-1282` 软件信息硬编码「版本 1.6.8」无单一真值源 — 归 ROUND_24 D9-03 主域 | — | 跨域重复 |
| D9-07 | `jni.rs:1423` 终局 y820-990 整段隐形复盘命中区，绘制仅横幅+再来一局 — 归 ROUND_01 D9-03 持续项 | — | 跨域重复 |
| D9-08 | `jni.rs:1404-1406` Stats「删除」只重建 rp、未删磁盘存档 — 归 ROUND_39 D9-04 主域（本轮 D5-02 记统计/FX 残留，不同对象） | — | 跨域重复 |
| D9-09 | `ui.rs:56` + `jni.rs:1140` Volume 只改状态 + setprop，无 AudioManager 系统音量路由 — 归 ROUND_23 D9-03 / FIX_QUEUE F-14 主域 | — | 跨域重复 |
| D9-10 | `SPEC_BUSINESS.md:154` 「UI 2 close/pop」而 `sfx.rs:138-145` 注释称 Ui SoundSet 3 项（Click 缺失用 pop 替代） — 归 ROUND_97 D7-R2 撤回结论（口径已说明） | — | 跨域重复 |

## D10 真机与设备侧（2 真 / 2 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `rust_all.sh:278-282` — 设备事件判据只验 `jq.move=Move` 单码：默认暗棋（`state.rs:247 MODE_FLIP`）下该 tap 实为 Flip，判据与模式强耦合；本轮主视角 7 码（Eat/Bomb/Flag/Dead/Mine/Flip）在设备端无只读属性判据，事件分流错误漏检 — `setprop jq.move NONE; ... input tap; wait_prop jq.move Move` | P2 | 真问题（新，设备判据盲区） |
| D10-02 | `jni.rs:940 setprop("jq.drain", &format!("cell{}", cell))` 写而不判：AI 回合缓冲输入兑现是用户「点了没反应」修复链的关键路径，设备侧无任何 grep/文件判据消费该属性，回归只能靠 logcat 肉眼 — 全文仅此一处写 `jq.drain`（ROUND_42 D9-05 记「写而不判族」总量，本条定位到本视角关键路径） | P3 | 真问题（新，逐属性定位） |
| D10-03 | 真机 OnEvent 终局音不可验证 — 撤回：本轮静态审计未连设备，沿用 ROUND_47 D10-03 / ROUND_97 D10 主域结论，不重复计 | — | 撤回误报 |
| D10-04 | 设备 IP 漂移致判据失效 — 撤回：`MANIFEST.md:45` 已记录 146→152 环境史，属环境非本轮代码缺陷 | — | 撤回误报 |
| D10-05 | `jni.rs:980` OnEvent 在出厂 dec_rs 无生产者，终局音设备侧无从触发 — 归 ROUND_47 D5-01/D10-10 主域 | — | 跨域重复 |
| D10-06 | `sfx.rs:9-22` include_bytes 内嵌 WAV vs `sfx_map_check.py:30` 读 spak_res，设备推资源副本不改变实播字节 — 归 ROUND_97 D10-02 主域 | — | 跨域重复 |
| D10-07 | `rust_all.sh:358` 真机路线清 `jq_hook_*` 不清 `jq.<name>_res`，混用路线残留抑制钩子 — 归 ROUND_24 D10-01 主域 | — | 跨域重复 |
| D10-08 | `e2e_touch_check.sh:26-27,54-55` 固定 `sleep 4`，违反 CODE_STYLE §11 — 归 ROUND_24 D2-08 主域 | — | 跨域重复 |
| D10-09 | `jni.rs:1004` 每次 OnEvent `setprop jq.on_event` 触发 log.rs:70 写盘，真机事件高频放大 I/O — 归 ROUND_24 D1-05 主域 | — | 跨域重复 |
| D10-10 | `event_code_map_check.py:22` 依赖宿主 `/tmp/opencode/orig_so`，新 clone/真机侧不可复跑事件码门禁 — 归 ROUND_28 D10-05 主域 | — | 跨域重复 |

---

## 核验结论（对主视角「事件与反馈」的逐条回答）

1. **Ev 分类是否可信？** —— `Ev::is_capture()` 四类/三类划分与 `ruleflip` 业务文本一致（ROUND_16 已钉死），但**反馈层未全覆盖**：`Ev::Mine` 拆雷无视觉/听觉反馈（D5-01），玩家/AI 翻棋同音效反馈不对称（D9-03）。
2. **事件码分流是否与 C 对齐？** —— **否**。Rust `EventCounter` 按码 0/5 分桶，C `jq_evt55_count_7code` 按名把 EV_MINE 折进 name0；`evt.rs:5` 的「对齐 C」声明与 C 运行时行为实质分叉（D7-01，本轮唯一 P1）。
3. **FX 反馈是否有单一真值源？** —— 否且更弱：`asset.rs` 与 `jni.rs` 各持一套 FX static 镜像每帧搬运（ROUND_88 已记），且全仓无 `G_FX_*.store(-1)`，重开新局无清场（D4-01）。
4. **音效映射是否有门禁？** —— 三个音频脚本全部只读 C 树/原版 so/s pak_res，Rust 生产侧 `sfx.rs`/`evt.rs` 零门禁覆盖（ROUND_72/97 已记）；本轮新增 F3 注入 fuzz 无真值断言（D2-01）与门禁死变量（D2-02）两条派生证据。
5. **复盘记录链是否自洽？** —— 主体自洽（ROUND_39 已逐链审计）；本轮新定位 Stats→Replay 缺 `rp.count()>0` 守卫（D9-01）、控制条「跳转」语义退化（D9-02）、删除复盘不清统计/FX（D5-02）三处入口/反馈不对称。
6. **设备侧能否验证事件分流？** —— 不能。`rust_all.sh` 只验 Move 单码（D10-01），缓冲兑现 `jq.drain` 写而不判（D10-02）。

## Top P0

本轮无 P0（静态审计，无设备实测，按纪律不造 P0）。

**次优先（按 P 级 + 影响面）**：
1. **P1 — D7-01**：`evt.rs:5,60-86` 与 C `evt55_dispatch.c:173-177` 的计数口径分叉，改声明或改实现须二选一并补「码/名投影」交叉判据。
2. **P2 — D2-01 / D10-01**：F3 事件 fuzz 无真值断言 + 设备只验 Move 单码，二者叠加使事件码错映射在桌面与设备两端均不可检出。
3. **P2 — D9-01**：Stats→Replay 空复盘入口缺守卫，可把 g.state 重置为开局快照。

## 纪律自检

- 候选行数：`grep -cE '^\| *[A-Z][0-9]+-[0-9]+ *\|'` = **100**（10 域 × 10 行，含真/撤回/跨域三类编号行）。
- 合计：真问题 26 + 撤回误报 18 + 跨域重复 56 = **100**；未开域 0。
- 三锚点：`域`（§0 表头）、`撤回`（各域行内）、`P0`（分级行 + Top P0）均存在。
- 去重：`ROUND_01..97.md` + `FIX_QUEUE.md` 逐关键词 grep；56 条已记项标跨域重复/持续，18 条为主动怀疑后证伪撤回，均未硬标真问题。
- 写入范围：仅本文件；未改其它文件、未 git add/commit、未 cargo build/test、未连设备。

候选总数=100，真问题=26/撤回=18/跨域重复=56/未开域=0。
