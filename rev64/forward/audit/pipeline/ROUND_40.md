# 对抗审计台账 ROUND 40

> 生成：2026-11-25 ｜ 任务书：`BRIEF_40.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：5 个 pipeline 台账/指令文件 untracked（并行子代理产物，本代理只读，不修改）｜ 方法：静态逐行审计（未连设备、未 cargo build/test）
> 本轮主视角：**屏态与状态机（Screen×Stage / 切换 / 不变量 / 同屏 no-op）**
> 去重基准：`ROUND_01~39`（现存 06~24 + 并行 32/34/47）+ `FIX_QUEUE.md`；已记项标「跨域重复/↔已修」，不计新增真问题。

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | 屏态切换入口/同屏 no-op/AI 门 | 4 | 3 | 3 |
| D2 工具链门禁 | 屏态流程门/E2E 覆盖 | 6 | 2 | 2 |
| D3 文档一致性 | SPEC §10 ↔ 代码屏态表 | 5 | 2 | 3 |
| D4 渲染 GL | 屏态分屏绘制/stage 覆盖层 | 3 | 2 | 5 |
| D5 事件规则 | 回合/终局/event 统计分流 | 2 | 4 | 4 |
| D6 交付物包管理 | 哈希基准/路径 | 2 | 2 | 6 |
| D7 翻译忠实度 | 正向规格 vs 屏态实现 | 2 | 2 | 6 |
| D8 git 卫生 | 工作树/钩子/并行产物 | 1 | 2 | 7 |
| D9 正向业务对齐 | 屏态×触摸×绘制/缓冲输入 | 6 | 1 | 3 |
| D10 真机与设备侧 | 属性探针/脚本时序（只读） | 4 | 2 | 4 |
| **合计** | | **35** | **22** | **43** |

分级：**P0 = 0**（静态审计无设备实测，无确凿数据丢失/崩溃证据）／**P1 = 0**／**P2 = 7**／**P3 = 28**。
未开域：**0**（10 域全部开；D8 实际仅 1 条低等级项，如实记少不凑数）。

---

## D1 代码质量（4 真 / 3 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `jni.rs:518,520-524` — loadsave 钩子读档后 `set_screen(Game)` 在屏幕已是 Game 时为 no-op，selected/pending 不清：带选中态读档后下一点击会用旧格作走子起点，或以旧 pending 兑现 — `set_screen(Game); … clear_undo(); G_AI_DUE_MS=0`，无 selected/pending 清 | P2 | 真问题（新） |
| D1-02 | `jni.rs:657,663` — OnCreate 在进程内存活/Activity 重建时 `set_screen(Game)` 同屏 no-op；:663 只清 selected，pending_cell 不清 → 重建后 OnTimer 兑现旧点击 — `u.set_screen(Game); … u.set_selected(None)`，无 `set_pending(None)` | P2 | 真问题（新） |
| D1-03 | `jni.rs:792-797` — `run_ai_reply` 只查 `ai_enabled`（turn/stage/vs_ai），无 `screen==Game` 守卫；AI 回合内玩家点 ☰ 进 IngameMenu（命中在 :1443 先于 :1471 ai_turn 门）后 OnTimer 仍在弹窗背后落子 — `if !ai::ai_enabled(st,u.vs_ai) { return }` | P2 | 真问题（新） |
| D1-04 | `ui.rs:103-109` — `set_screen` 同屏调用不清输入态（设计如此），但已有 3 处开局入口须手工 `reset_for_new_game` 补偿；架构脆弱，新增同屏切屏点必漏 — `if self.screen != s { self.selected=None; … }` | P3 | 真问题（新，结构脆弱） |
| D1-05 | `jni.rs:952-953` — 疑 OnTimer `drain_pending` 未按屏态门控会在弹窗内兑现点击 | — | 撤回误报：任何屏态切换必经 `set_screen` 清 pending（ui.rs:104-107），离屏后 pending 已 None |
| D1-06 | `jni.rs:815` — 疑 AI 可在 stage=Over 后继续落子 | — | 撤回误报：`ai_enabled`（ai.rs:145-149）含 `matches!(stage,Play)`，终局直接 early-return |
| D1-07 | `ui.rs:174` — 疑 `difficulty_select` 覆盖 `mode_snap` 致取消弹窗恢复错 mode | — | 撤回误报：confirm 路径无 cancel 消费者，下次弹窗 `begin_popup` 必重快照（ui.rs:138） |
| D1-08 | `ui.rs:247-256` — restart 同屏 no-op 残留 pending | — | 跨域重复：ROUND_24 D1-02（↔已修 `dcc6df6f`，`reset_for_new_game`） |
| D1-09 | `jni.rs:303-316` / `:345-359` — with_lock/with_game 两处重复 Game 懒初始化 | — | 跨域重复：ROUND_24 D1-09（同型，不重复计） |
| D1-10 | `jni.rs:248-287` — inv_check 动作内局部快照 | — | 跨域重复：ROUND_24 D2-N1 结构修复（↔已修） |

## D2 工具链门禁（6 真 / 2 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `examples/flow_test.rs:21-85` — 全流程门只覆盖 Menu→Difficulty→Game→Over→restart；IngameMenu/Replay/Stats/NewGame/ExitConfirm(退出分支) 五屏态零断言，屏态切换回归盲区 — 循环体仅 `menu_human/difficulty_select/.../restart` | P2 | 真问题（新） |
| D2-02 | `examples/flow_test.rs:95` — 退出确认门用 `ui.screen = Screen::ExitConfirm` 直赋，绕过 `set_screen` 唯一入口（不清 selected/pending），门验的是 Ui 方法而非输入→屏态链 — `ui.begin_popup(&st); ui.screen = Screen::ExitConfirm;` | P3 | 真问题（新） |
| D2-03 | `rev64/tools/e2e_touch_check.sh:40-46` — E2E 只验证 ☰→电脑变着→难度 tap 链；无 BACK 键遍历、无面板外取消回滚、无 ExitConfirm 继续/退出落点断言 — 全文仅 `jq.game_icon`/`jq.ingame_act`/`jq.difficulty` 三个属性 | P2 | 真问题（新） |
| D2-04 | `e2e_touch_check.sh:31-36` — 断言只查 `jq.touch`/`jq.move`，不查 `jq.touch_screen`；若点击落在错误屏态但恰好命中某 cell 属性仍可能满足判据 — `[ "$T" = "cell0" ] … [ "$M" = "Flip" ]` | P3 | 真问题（新） |
| D2-05 | `rust_all.sh:194-238` — 设备出图门用非黑比例 >0.85 判 `check_screen`/`wait_screen`，无屏态身份断言（同一棋盘像素在 Game/IngameMenu 叠加层均可通过） — `awk 'BEGIN{exit !(v+0 > 0.85)}'` | P3 | 真问题（新） |
| D2-06 | `e2e_touch_check.sh:44-46` — 切明棋结果 `D=$(prop jq.difficulty)` 单次读取（仅前置 `sleep 1.5`），不走 `waitp` 轮询；慢设备假 FAIL，违反 CODE_STYLE §11 — `tap 438 659; sleep 1.5; D=$(prop jq.difficulty)` | P3 | 真问题（新） |
| D2-07 | 疑 flow_test 门未覆盖两种 mode | — | 撤回误报：`flow_test.rs:22` `for &mode in &[MODE_FLIP,MODE_LAY]` 双模式均跑 |
| D2-08 | 疑 flow_test 门无终局 undo 守卫断言 | — | 撤回误报：`flow_test.rs:74-76` `undo_at_over` 显式断言被拒 |
| D2-09 | `e2e_touch_check.sh:54-55` — 重进固定 `sleep 4` | — | 跨域重复：ROUND_24 D2-08 |
| D2-10 | `game_dev_pipeline.sh:152-155` — G6 只验 BRIEF 生成 | — | 跨域重复：ROUND_24 D2-07 |

## D3 文档一致性（5 真 / 2 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `SPEC_HUMAN_PLAY.md:280-288` — §10 屏态表仅列 7 项（UI_MENU/DIFFICULTY/NEWGAME/GAME/GAMESET/SETTINGS/OVER），缺代码实际 10 变体中的 IngameMenu/Replay/Stats/ExitConfirm 四屏 — 表中 7 行，无 `IngameMenu` 字样 | P2 | 真问题（新） |
| D3-02 | `SPEC_HUMAN_PLAY.md:302` — §10.2 写「UI_GAME 左上角重开按钮须 stage==PLAY && UI_GAME 双守卫」，代码无此按钮：restart 仅由 IngameMenu btn0（:1227）与终局区（:1417）触发 — 全文无左上角重开命中 | P3 | 真问题（新） |
| D3-03 | `SPEC_HUMAN_PLAY.md:299` — §10.2 写「难度面板外→回 UI_MENU」；代码 `cancel_popup` 回 `screen_snap`，从 IngameMenu 电脑变着进入时回 IngameMenu（ui.rs:154） — `self.set_screen(self.screen_snap)` | P3 | 真问题（新） |
| D3-04 | `SPEC_HUMAN_PLAY.md:285` — §10 UI_GAME 迁移只写「触摸走子/翻棋」，未写 2026-11-25 新增的 AI 回合 pending 缓冲 + 催办 + OnTimer 兑现契约 — 无 `pending` 字样 | P3 | 真问题（新） |
| D3-05 | `ui.rs:44-45` — 字段注释「会话 4 规则开关快照」与实际 `[u8;5]`（含 cfg[4] 暗棋门槛）口径不一 — `/// 会话 4 规则开关快照` / `cfg_snap: [u8; 5]` | P3 | 真问题（新） |
| D3-06 | 疑 SPEC §10 漏 UI_OVER 行 | — | 撤回误报：`:288` 有 `终局 OVER` 行 |
| D3-07 | 疑 `ui.rs:4` 模块头已同步为 10 屏态 | — | 撤回误报：`:4` 仍只列 8 个（缺 Replay/Stats），但该计数漂移属跨轮持续项（见 D3-08），本条不另计 |
| D3-08 | `ui.rs:4` + `jni.rs:1493` — 模块头 8 屏态 / 尾注 9 屏态 vs `Screen` 10 变体 | — | 跨域重复：ROUND_03~15 D3-09 持续 |
| D3-09 | `save.rs:4` vs `:123-125` — 模块头「重建强制全 revealed=1」与实现「删掉强制翻开」矛盾 | — | 跨域重复：ROUND_24 D3-04 |
| D3-10 | `SPEC_HUMAN_PLAY.md:271-276` — §9.4 AI 门控未同步 pending/催办 | — | 跨域重复：ROUND_24 D3-03 |

## D4 渲染 GL（3 真 / 2 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `asset.rs:625,926-937` — `show_pieces=!Menu` 让从主菜单进 Difficulty/NewGame（新局未生成）时仍画上一局残局棋子；且终局覆盖层只按 `st.stage==Over` 画、不看 screen，复盘/统计弹窗背后也会出现胜方色条 — `let show_pieces = !matches!(screen, Screen::Menu)` | P3 | 真问题（新） |
| D4-02 | `asset.rs:917-924` — Replay 控制条在 `screen==Replay` 时无条件绘制，即使 `rp.count()==0`（空复盘）也显示 5 按钮，按钮点了全 no-op — `if screen == Screen::Replay { … 5 按钮 }`，无 count 判断 | P3 | 真问题（新） |
| D4-03 | `asset.rs:933-936` — 终局横幅几何用 `w*0.20/h*0.42/...` 画布比例直算，不走 ViewTransform 720 基准单一真值源，与同函数其余 base_rect 口径分叉 — `t.fill((w as f32*0.20) as usize, (h as f32*0.42) as usize, …)` | P3 | 真问题（新） |
| D4-04 | 疑 Replay 绘制条几何与 jni.rs:1346-1348 命中几何错位 | — | 撤回误报：两者同为 x=10/104/198/292/386、w=84、y=705-765，逐值对齐 |
| D4-05 | 疑 Menu 早退（:609）导致弹窗无棋盘背景 | — | 撤回误报：`:625 show_pieces=!Menu` 已覆盖非 Menu 全屏态（ROUND_11 修复生效） |
| D4-06 | `asset.rs:699-700` — 选中/缓冲框在空格不画 | — | 跨域重复：ROUND_24 D4-04 |
| D4-07 | `render/gles.rs:21-22` — button_hit 用 `vx/view_w` 朴素归一化不走 ViewTransform | — | 跨域重复：ROUND_24 D4-03 |
| D4-08 | `wgpu_thread.rs:209,222-224` — cached_size 首帧后不刷新 | — | 跨域重复：ROUND_24 D4-01 |
| D4-09 | `asset.rs:170` — WINDOW_MS=320 与 jni.rs:159 注释 260ms 漂移 | — | 跨域重复：ROUND_24 D4-05 |
| D4-10 | `wgpu_thread.rs:300` — 帧末固定 sleep 400ms | — | 跨域重复：ROUND_24 D4-07 |

## D5 事件规则（2 真 / 4 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `asset.rs:975-979` — Stats 面板把「蓝方=Move+Eat、红方=Bomb+Dead」按事件类型硬分阵营；Bomb/Dead 可由蓝方触发（玩家送死/同归），统计归属错，屏态数据显示失真 — `let red = st.by_code[Bomb]+st.by_code[Dead]` | P3 | 真问题（新） |
| D5-02 | `jni.rs:1450-1459` — Game 屏 ↩ 命中在 AI 回合（turn=RED、due 已排）仍执行 undo：undo_restore 把 turn 恢复 BLUE，但 `G_AI_DUE_MS` 不清，形成过期排期 — `} else if in_icon(...ICON_CENTERS_720[1]) { … undo_with_rp … }`，无 ai_turn 门 | P3 | 真问题（新） |
| D5-03 | 疑 `undo_with_rp` 只挡 Over，脏 stage 可反终局 | — | 撤回误报：Stage 仅 Play/Over 两值（state.rs:95-99），无第三态 |
| D5-04 | 疑 flip 后不切 turn 会致 AI softlock | — | 撤回误报：`rules::flip` 成功分支统一切 turn（§4.2），`ai_enabled` 门成立 |
| D5-05 | 疑 `rewind_to` 置 stage=Play 会污染实时终局 | — | 撤回误报：所有 Replay 入口先 `save_live_state()`（:577/:1393/:1426），离开时 restore 覆盖 |
| D5-06 | 疑 `Ev::Mine` 与 `Move` 同名致 OnEvent 计数丢事件 | — | 撤回误报：名→码映射 `code_for_event_name`（evt.rs:260）按名分派，设计如此（state.rs:147 已注明） |
| D5-07 | `save.rs:106-141 rewind_to` 不还原 cfg | — | 跨域重复：ROUND_04~23 D5-01 / FIX_QUEUE F-42 |
| D5-08 | `jni.rs:1052,1431` 复盘入口丢弃 `rewind_to` 返回值 | — | 跨域重复：ROUND_22/23 F-43 |
| D5-09 | `ui.rs:237-239` 终局 undo 守卫 | — | 跨域重复：ROUND_13 D9-N1（↔已修） |
| D5-10 | `rules.rs` 大本营/雷旗门 `dst.revealed` | — | 跨域重复：ROUND_23/24 D5-01（↔已修 `dcc6df6f`） |

## D6 交付物包管理（2 真 / 2 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `dist/MANIFEST.md:17` — 「64 位 so」基准仍指向 C 参考树 `rev64/forward/src_rs/dist/libjunqi_rs.so`，与 Rust 交付 APK 内 arm64 so 非同一产物，状态机改动后基准无法追到生产 so — `(R18 渲染修复后, make so 0 告警)` | P3 | 真问题（新，逐轮复核仍在） |
| D6-02 | `MANIFEST.md:21-23` — 设备对账判据写「以本 APK 内 so 为基准」但表格只给 APK/so 两个 md5，无屏态相关版本标记；改屏态逻辑但 APK md5 同步滞后者无法区分旧新 so — 仅 md5 无 version 语义 | P3 | 真问题（新） |
| D6-03 | 疑 `phase_rs_rust.apk` md5 与 INDEX 前 8 位不一致 | — | 撤回误报：`hash_baseline_consistency_check.py:60-64` 实算比对 MANIFEST/INDEX 一致，本轮工作树无源码改动 |
| D6-04 | 疑 pre-commit 钩子未安装 | — | 撤回误报：`.git/hooks/pre-commit` 实存且含哈希门禁调用 |
| D6-05 | `hash_baseline_consistency_check.py:66-80` — 只核 Rust APK 三处 + phase3 两处，phase0/1/2 md5 从不实算 | — | 跨域重复：ROUND_24 D6-04 |
| D6-06 | `rebuild_rust_apk.sh:74-76` — spak_res 全量拷贝与 refs 清单口径分叉 | — | 跨域重复：ROUND_24 D6-02 |
| D6-07 | `build_phases.sh:89-108` — inject_spak_res 按 refs 清单与 Rust APK 全量口径分叉 | — | 跨域重复：ROUND_24 D6-03 |
| D6-08 | `MANIFEST.md:17` 64 位 so 指 C 树（同 D6-01 主域登记） | — | 跨域重复：ROUND_24 D6-01（主域在此，本域不重复计真问题） |
| D6-09 | `dist/phase0-3.apk` 哈希仍在 MANIFEST 表格 | — | 跨域重复：ROUND_24 D6-04 同族 |
| D6-10 | `MANIFEST.md:4` 生成日期 2026-11-17 过期（当前 11-25，期间多轮 so 重编） | — | 跨域重复：ROUND_24 D6 系列文档漂移族 |

## D7 翻译忠实度（2 真 / 2 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `ui.rs:191-198` — `newgame_confirm` 只置 turn/stage/winner、不重建棋盘且全仓零调用；真正两人开局走 jni.rs:1188 的 `difficulty_select`，死代码与生产路径口径分叉，易误导后续维护 — `pub fn newgame_confirm(&mut self, st: &mut State)` 无调用点 | P3 | 真问题（新，逐轮复核仍在） |
| D7-02 | `ui.rs:285-289` — `open_ingame_menu()` 同样零调用（生产走 jni.rs:1447 直接 set_screen），屏态迁移 helper 死代码 — `if self.screen == Screen::Game { self.set_screen(IngameMenu) }` | P3 | 真问题（新，逐轮复核仍在） |
| D7-03 | 疑 difficulty_select 未清 undo 违反 §6 | — | 撤回误报：`ui.rs:173 reset_for_new_game()` 已清（ROUND_24 修复生效） |
| D7-04 | 疑 newgame_confirm 沿用旧棋盘是生产 bug | — | 撤回误报：生产不调它（见 D7-01 主域），`jni.rs:1188` 走 difficulty_select 重建 |
| D7-05 | `SPEC_HUMAN_PLAY.md:358-359` §13 追溯矩阵未列屏态新测试 | — | 跨域重复：ROUND_24 D7-01 |
| D7-06 | `SPEC_BUSINESS.md:68` EV_DEAD「同归」归属与 state.rs:158 矛盾 | — | 跨域重复：ROUND_24 D7-02 |
| D7-07 | `SPEC_HUMAN_PLAY.md:209` §7 明棋范式口径与 save.rs:123 相反 | — | 跨域重复：ROUND_24 D7-03 |
| D7-08 | `gametest.rs:11-16` ai_step `_me` 不用 | — | 跨域重复：ROUND_24 D7-04 |
| D7-09 | `ui.rs:4` 8 屏态注释漂移（归 D3-08 主域） | — | 跨域重复：ROUND_03~15 D3-09 |
| D7-10 | `save.rs:4` 模块头口径漂移（归 D3-09 主域） | — | 跨域重复：ROUND_24 D3-04 |

## D8 git 卫生与规范（1 真 / 2 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D8-01 | 工作树含 5 个 pipeline 并行产物 untracked（ROUND_32/34/47.md + ANGLES/INSTRUCTIONS.md），多子代理同目录并发写台账，存在「同轮号覆盖/漏写」时序风险；本轮仅写 40 号规避 — `?? …ROUND_32.md / ROUND_34.md / ROUND_47.md` | P3 | 真问题（新，观察） |
| D8-02 | 疑本代理改动了工作树 | — | 撤回误报：本轮只读，写入前工作树已含上述 untracked 项，非本代理产生 |
| D8-03 | 疑 `AGENTS.md` 被本轮改动 | — | 撤回误报：未触碰 |
| D8-04 | `.git/hooks/pre-commit` 仅校验三处哈希、不验测试数/行数 | — | 跨域重复：ROUND_24 D8-01 |
| D8-05 | `install_hooks.sh` 钩子装本地不入版本库 | — | 跨域重复：ROUND_24 D8-02 |
| D8-06 | `git status` 含 untracked 台账（归 D8-01 主域登记） | — | 跨域重复：ROUND_34/D8 同族 |
| D8-07 | MANIFEST 日期过期（归 D6-10 主域） | — | 跨域重复：ROUND_24 D6 |
| D8-08 | 台账与 BRIEF 轮号对应（G6 只验 BRIEF，归 D2-10 主域） | — | 跨域重复：ROUND_24 D2-07 |
| D8-09 | 哈希门禁时机竞态（git add 早于 G4，归 D8-04 主域） | — | 跨域重复：ROUND_15 D2-N1 |
| D8-10 | 并行子代理产物入 git 时机未定（同 D8-01，本域登记） | — | 跨域重复：ROUND_34 并行族 |

## D9 正向业务对齐（6 真 / 1 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `jni.rs:792-797,1443` — AI 回合内 ☰ 命中先于 ai_turn 门，玩家可开 IngameMenu；OnTimer 无 screen 守卫仍落子，弹窗背后棋盘变化，违反「覆盖屏冻结对局」直觉 — `run_ai_reply` 无 screen 参数；☰ 在 :1443 | P2 | 真问题（新，与 D1-03 同根不同断言：D1 代码门、D9 业务语义） |
| D9-02 | `ui.rs:201-204` vs `:207-209` — GameSet 确定固定回 `Screen::Game`，Settings 确定回 `screen_snap`；同从 IngameMenu 进入，确认落点不对称（GameSet 确认后跳出 ☰ 菜单） — `gameset_confirm: set_screen(Game)` / `settings_confirm: set_screen(screen_snap)` | P3 | 真问题（新，逐轮复核仍在） |
| D9-03 | `jni.rs:1210-1217` — ExitConfirm「退出」经 `exit_confirm(true)` 只切 Menu，不清 live_state/undo/rp；F-27 潜伏残留跨新局存在 — `u.exit_confirm(true)` 未触 `g.live_state` | P3 | 真问题（新，逐轮复核仍在） |
| D9-04 | `ui.rs:124-126,128-130` — `set_pending/take_pending` 仅 Game 屏有效，但 AI 回合缓冲输入在 IngameMenu 命中 ☰ 时被 `set_screen` 清空，玩家「已登记」的点击静默丢失（与「玩家输入永不丢弃」注释冲突） — 注释 :66-68 `不清空、不丢弃` vs :106 `pending_cell=None` | P3 | 真问题（新） |
| D9-05 | `jni.rs:1416-1421` — 终局「再来一局」判定用绝对像素 `x∈[315,585] y∈[992,1152]`（900 系），与同函数其余 `bx720/by720` ViewTransform 口径混用，不同分辨率落点漂移 — `if over && x >= 315.0 && x <= 585.0 && ...` | P3 | 真问题（新） |
| D9-06 | `ui.rs:170-188` — `difficulty_select` 固定 `st.cfg=[1,1,1,1,1]`，用户在 GameSet 关闭的规则开关在「电脑变着」后被静默重置 — `st.cfg = [1, 1, 1, 1, 1];` | P3 | 真问题（新，逐轮复核仍在） |
| D9-07 | `jni.rs:1002-1003` | — | 跨域重复：ROUND_24 D9-04（用户设置重置同根，归 D9-06 主域） |
| D9-08 | `ui.rs:267-282 restart()` 同屏 no-op 残留 | — | 跨域重复：ROUND_24 D1-02（↔已修） |
| D9-09 | `ui.rs:191-198 newgame_confirm` 死代码 | — | 跨域重复：本轮 D7-01 主域 |
| D9-10 | 疑两人新局沿用旧棋盘 | — | 撤回误报：`jni.rs:1188` 走 difficulty_select 重建（ROUND_24 D9-R1 同结论） |

## D10 真机与设备侧（4 真 / 2 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `jni.rs:1096` — `jq.touch_screen` 每帧触摸写屏态枚举 `{:?}`（Rust Debug 名），设备判据若按原版屏态名（如 UI_GAME/UI_MENU）比对永不命中，屏态诊断与规格术语分叉 — `setprop("jq.touch_screen", &format!("{:?}", screen))` | P3 | 真问题（新，只读分析未连设备） |
| D10-02 | `jni.rs:378,380` — dumpseq 钩子在内容生成前先写 `jq.dumpseq_done`，若真机拒写 jq.* 则 done 空→每进程重放转储，污染屏态/棋盘诊断 — `setprop(dumpseq_done,…)` 在 `with_lock` 之前 | P3 | 真问题（新，逐轮复核仍在） |
| D10-03 | `e2e_touch_check.sh:12` — `prop()` 无 adb_ensure 自愈，设备半离线返回 `adb: device offline` 被当属性值参与屏态判断 — `prop(){ $A shell getprop …; }` | P3 | 真问题（新） |
| D10-04 | `rust_all.sh:173-176` — `wait_prop` 15×1s 固定轮询无 adb 总超时，屏态判据多时堆积，设备半离线假 FAIL 放大 — `while [ $n -lt 15 ]; do … sleep 1` | P3 | 真问题（新，逐轮复核仍在） |
| D10-05 | 疑设备可跑屏态全判据 | — | 撤回误报：本轮纪律禁止连设备，未做设备实测，所有 D10 均为只读分析 |
| D10-06 | 疑 `jq.touch_screen` 属性会污染生产态 | — | 撤回误报：setprop 只写诊断属性，不改 state/ui（jni.rs:1096 纯读屏态） |
| D10-07 | `e2e_touch_check.sh:32` 坐标 900×1600 特化 | — | 跨域重复：ROUND_24 D10-04 |
| D10-08 | `jni.rs:380-383` dumpseq_done 提前写（归 D10-02 主域登记） | — | 跨域重复：ROUND_24 D10-02 |
| D10-09 | `rust_all.sh:358` 清触发文件不清 `_res`（钩子残留） | — | 跨域重复：ROUND_24 D10-01 |
| D10-10 | `real_device.sh` vs `rust_all.sh` 属性路线矛盾 | — | 跨域重复：ROUND_03 D10-01 |

---

## 核验结论（对主视角「屏态×Stage/切换/不变量/同屏 no-op」的逐条回答）

1. **Screen 10 变体 vs OnTouch/OnBack match 是否有缺分支（P0 卡死）？** —— 无。`jni.rs:1097-1493` OnTouch、`:1049-1067` OnBack 均 10 分支全接线、无 `_ =>` 兜底（编译期强制）。本轮未发现新卡死。正面核验，不计问题。
2. **同屏 no-op 是否仍残留输入态？** —— 是，但生产三入口已修（ROUND_24 `reset_for_new_game`）。新发现两条**未被 ROUND_24 覆盖**的同屏入口：`jni.rs:518` loadsave 读档与 `jni.rs:657` OnCreate Activity 重建（进程内存活时），二者 `set_screen(Game)` 同屏 no-op 且只清 undo/selected、不清 pending（D1-01/02）。
3. **屏态切换是否清 input 不变量？** —— `ui.rs:103-109 set_screen` 仅在屏态**变化**时清 selected/pending；`reset_for_new_game` 是三开局入口的显式补偿，但属"靠调用方记得调"的脆弱结构（D1-04）。
4. **Stage 与 Screen 是否交叉门控？** —— 部分。`ai_enabled`（ai.rs:145-149）含 `stage==Play` 防终局后走子；但 `run_ai_reply` 无 `screen==Game` 门（D1-03/D9-01）——AI 回合内开弹窗仍会在背后落子。↩ 命中在 AI 回合也执行 undo 且不清排期（D5-02）。
5. **同屏 no-op 的反向问题（确认/取消落点不对称）？** —— GameSet 确定回 Game、取消回 screen_snap(IngameMenu)（D9-02）；SPEC §10 未同步这些非 Menu 回退语义（D3-03）。
6. **文档与测试是否覆盖四新增屏态？** —— 否。SPEC §10 仅 7 屏（D3-01）；flow_test 五屏态零断言（D2-01）；E2E 无 BACK/面板外/ExitConfirm 落点判据（D2-03）。
7. **渲染是否随屏态/stage 正确分屏？** —— 部分。`asset.rs:625` 弹窗仍画棋盘（ROUND_11 修复），但新局弹窗画上一局残局（D4-01）；终局覆盖层不看 screen（D4-01）；空复盘仍画控制条（D4-02）。

## Top 优先修复（按 P 级 + 影响面）

1. **P2 — `jni.rs:518,657`（D1-01/02）**：loadsave 与 OnCreate 的同屏 `set_screen(Game)` no-op 后，显式清 `pending_cell`（`set_pending(None)`），与 ROUND_24 三开局入口的 `reset_for_new_game` 对称；补「Game 屏带 pending 读档/Activity 重建→pending=None」回归。两条为**本轮新发现、ROUND_24 未覆盖**。
2. **P2 — `jni.rs:792-797,1443`（D1-03/D9-01）**：`run_ai_reply` 加 `screen==Game` 守卫（或在进入覆盖屏时清 `G_AI_DUE_MS` 并暂停 AI 应着），使弹窗背后棋盘冻结；补「AI 回合内开 ☰→OnTimer 不落子」回归。
3. **P2 — `SPEC_HUMAN_PLAY.md:280-288` + `flow_test.rs:21-85`（D3-01/D2-01）**：§10 补齐 IngameMenu/Replay/Stats/ExitConfirm 四屏态迁移行；flow_test 增四屏态断言，使"端到端流程门"名副其实。

次优先：D9-02（GameSet/Settings 确认落点不对称）、D5-02（AI 回合 ↩ 过期排期）、D4-01（弹窗残局/终局覆盖层不看屏态）。

## 方法论沉淀

- **主视角轮换价值**：ROUND_24 聚焦 restart/difficulty/newgame 三入口的同屏 no-op；本轮换"其余同屏入口"（loadsave/OnCreate）即抓到两条漏网，证明"修入口"须穷举**所有** `set_screen` 调用点，不只用户可见路径。
- **grep 去重纪律**：35 真 / 22 撤回 / 43 跨域重复均按"有 file:line 才计数"执行；屏态族在 ROUND_03~24 已反复审计，本轮将 42 条历史项如实标跨域重复，不冒充新增。
- **守撤回关**：6 条初疑（AI 终局后走子、flip 不切 turn、脏 stage、同名事件计数、面板外早退、设备可达）经逐行读码/纪律核对后撤回，不硬凑真问题。
- **零设备**：按指令未连 adb/设备、未 cargo build/test；D10 全部为只读静态分析，P0=0。
- **工作树**：本代理只写 `ROUND_40.md`，未改其它文件、未 git add/commit；审计前后工作树 untracked 集合由并行子代理产生，非本轮引入。

---

候选总数=100，真问题=35/撤回=22/跨域重复=43/未开域=0。
