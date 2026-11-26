# 对抗审计台账 ROUND 90

> 生成：2026-11-25 ｜ 任务书：`BRIEF_90.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：多个 pipeline 台账/指令文件 untracked（并行子代理产物，本代理只读，仅写 ROUND_90.md）｜ 方法：静态逐行审计（未连设备、未 cargo build/test）
> 本轮主视角：**屏态与状态机（Screen×Stage / 切换 / 不变量 / 同屏 no-op）**
> 去重基准：`ROUND_01~89`（含同视角 `ROUND_40`/`ROUND_65`）+ `FIX_QUEUE.md`；已记项标「跨域重复/↔已修」，不计新增真问题。

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | 快照字段所有权/同屏 no-op/坐标口径 | 3 | 2 | 5 |
| D2 工具链门禁 | 屏态流程门深度/脚本时序 | 2 | 3 | 5 |
| D3 文档一致性 | SPEC §10 ↔ 代码屏态语义 | 2 | 2 | 6 |
| D4 渲染 GL | 分屏绘制/stage 覆盖层/命中几何 | 2 | 2 | 6 |
| D5 事件规则 | 回合×Stage/缓冲输入兑现/统计分流 | 3 | 2 | 5 |
| D6 交付物包管理 | 哈希基准/交付路径 | 0 | 3 | 7 |
| D7 翻译忠实度 | 正向规格 vs 屏态实现/死代码 | 1 | 2 | 7 |
| D8 git 卫生与规范 | 并行产物/任务书死链 | 2 | 2 | 6 |
| D9 正向业务对齐 | **嵌套 begin_popup/屏态出口/Stage×屏** | 4 | 1 | 5 |
| D10 真机与设备侧 | 属性/脚本时序（只读分析） | 1 | 2 | 7 |
| **合计** | | **20** | **21** | **59** |

分级：**P0 = 0**（静态审计无设备实测，无确凿数据丢失/崩溃证据）／**P1 = 1**／**P2 = 2**／**P3 = 17**。
未开域：**0**（10 域全部开；D6 本轮未找到新增真问题，如实记 0，不把历史项冒充新增）。

---

## D1 代码质量（3 真 / 2 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `ui.rs:362-364` vs `ui.rs:415,433` — `Rect::contains` 用半开 `[x,x+w)`，而 `settings_btn_hit`/`newgame_btn_hit` 用闭区间 `x<=x1`；同一坐标落在按钮右/下边界时两路径判定不一致，边界点击可穿透面板外取消 — `px < self.x+self.w` vs `x <= x1` | P3 | 真问题（新） |
| D1-02 | `ui.rs:43,49` — `mode_snap`/`screen_snap` 是**所有弹窗共用**的单字段，嵌套覆盖时先前的回滚目标被静默改写（详见 D9-01 数据流） — `mode_snap: u8` / `screen_snap: Screen` | P2 | 真问题（新，结构级） |
| D1-03 | `jni.rs:1095` — 屏态先 `with_lock` 读出，再在锁外 `match screen` 分发；读与分发分属两个临界区，渲染线程经钩子改屏态时存在 TOCTOU 窗口 — `let screen = with_lock(...u.screen); match screen {...}` | P3 | 真问题（新） |
| W1-01 | 疑 `Screen` 10 变体有 OnTouch 漏分支致卡死 — 撤回：`jni.rs:1097-1493` 九臂覆盖全部 10 变体（GameSet\|Settings 合并），无 `_ =>` 兜底 | — | 撤回误报 |
| W1-02 | 疑 `undo_restore` 自赋值缺守护 — 撤回：`state.rs:257-260` 有 `std::ptr::eq` 早退，非缺陷 | — | 撤回误报 |
| X1-01 | `ui.rs:228-230` `undo()` 丢弃复盘游标 — 归 ROUND_39 D1-05 主域 | — | 跨域重复 |
| X1-02 | `jni.rs:518` loadsave 同屏 `set_screen(Game)` no-op — 归 ROUND_40 D1-01 主域 | — | 跨域重复 |
| X1-03 | `jni.rs:657,663` OnCreate 重建只清 selected 不清 pending — 归 ROUND_40 D1-02 主域 | — | 跨域重复 |
| X1-04 | `state.rs:182` `Cell::empty()` 带 SIDE_BLUE — 归 ROUND_36 D1-02 主域 | — | 跨域重复 |
| X1-05 | `jni.rs:303-316`/`:345-359` 两处重复 Game 懒初始化 — 归 ROUND_24 D1-09 主域 | — | 跨域重复 |

## D2 工具链门禁（2 真 / 3 撤回 / 5 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D2-01 | `game_dev_pipeline.sh:161` — G7 渗透门固定 `--quick`，与 G2 全量不对称；深度变异（长局/双端）被跳过仍报全流程 PASS — `gate_G7(){ bash $TOOLS/fuzz_all.sh --quick ... }` | P3 | 真问题（新，不同阶段；ROUND_24 D2-06 仅记 G1） |
| D2-02 | `rust_all.sh:189` — force-stop 后固定 `sleep 2` 等 houdini JIT，违反 CODE_STYLE §11 固定 sleep→轮询；慢设备假 FAIL — `sleep 2  # houdini JIT 竞态` | P3 | 真问题（新，不同脚本；ROUND_24 D2-08 记 e2e_touch_check） |
| W2-01 | 疑设备 tap 坐标硬编码未适配分辨率 — 撤回：`rust_all.sh:25-28` `tap()` 按 `wm size` 与 ViewTransform 换算 | — | 撤回误报 |
| W2-02 | 疑 `apktool b` 管道吞码 — 撤回：`rebuild_rust_apk.sh:61-63` 取 `PIPESTATUS[0]` 并校验产物 | — | 撤回误报 |
| W2-03 | 疑 STORE 转换管道吞码 — 撤回：`rebuild_rust_apk.sh:75-76` 同样检查 `PIPESTATUS` | — | 撤回误报 |
| X2-01 | `rust_all.sh:59` 测试数 ≥1 即通过 — 归 ROUND_24 D2-02 主域 | — | 跨域重复 |
| X2-02 | `rust_all.sh:338-339` 钩子结果非 NONE 即 PASS — 归 ROUND_24 D2-01 主域 | — | 跨域重复 |
| X2-03 | `rust_all.sh:173-177` `wait_prop` 15×1s 无总超时 — 归 ROUND_24 D10-05 / ROUND_40 D10-04 主域 | — | 跨域重复 |
| X2-04 | `game_dev_pipeline.sh:152-157` G6 只验 BRIEF 不验 ROUND — 归 ROUND_24 D2-07 主域 | — | 跨域重复 |
| X2-05 | `rust_all.sh:244` gametest 判据只验 `total==60` — 归 ROUND_24 D2-03 主域 | — | 跨域重复 |

## D3 文档一致性（2 真 / 2 撤回 / 6 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D3-01 | `SPEC_HUMAN_PLAY.md:291` — §10.1 称「所有设置类弹窗（游戏设置/音效/亮度/图像/规则）点面板外=取消」，但代码仅实现 GameSet/Settings 两类，其余屏态在非正向范围，文档列举误导 — `所有设置类弹窗（游戏设置/音效/亮度/图像/规则）` | P3 | 真问题（新，范围表述） |
| D3-02 | `SPEC_HUMAN_PLAY.md:304` — §10.2 写 Settings「确定 → 持久化」，但 `ui.rs:207-209` `settings_confirm` 只 `set_screen(screen_snap)`，未写任何配置载体；持久化缺口已在 FIX_QUEUE F-14 登记，规格仍写已完成语义 — `确定 → 持久化 + →原屏` | P3 | 真问题（新，规格↔实现语义；不重复 F-14 代码缺口本身） |
| W3-01 | 疑 SPEC §10 缺 UI_OVER 行 — 撤回：`:288` 有「终局 OVER」行 | — | 撤回误报 |
| W3-02 | 疑 `save.rs:123-125` 注释与实现仍矛盾 — 撤回：已改为「删掉强制全翻开」，与 D3 记录一致 | — | 撤回误报 |
| X3-01 | `SPEC_HUMAN_PLAY.md:280-288` §10 表仅 7 屏 vs 代码 10 变体 — 归 ROUND_40 D3-01 主域 | — | 跨域重复 |
| X3-02 | `SPEC_HUMAN_PLAY.md:302` 左上角重开双守卫无实现 — 归 ROUND_40 D3-02 主域 | — | 跨域重复 |
| X3-03 | `SPEC_HUMAN_PLAY.md:299` 面板外→UI_MENU vs 代码回 `screen_snap` — 归 ROUND_40 D3-03 主域 | — | 跨域重复 |
| X3-04 | `ui.rs:4`/`jni.rs:1493` 屏态计数 8/9 vs 10 — 归 ROUND_03~40 D3 主域 | — | 跨域重复 |
| X3-05 | `asset.rs:933-936` 终局画布分数 vs 900 系命中 — 归 ROUND_01 D4-02/03 主域 | — | 跨域重复 |
| X3-06 | `coord.rs:22-27` letterbox vs C 铺满口径 — 归 ROUND_03 D7-03 主域 | — | 跨域重复 |

## D4 渲染 GL（2 真 / 2 撤回 / 6 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D4-01 | `jni.rs:1224` — `ingame_hit(bx as i32, by as i32)` 将 720 基准浮点直接截断为整数，按钮边界精度损失 <1px；与同文件其余 `contains(f32)` 判定口径不统一 — `let hit = ui::ingame_hit(bx as i32, by as i32);` | P3 | 真问题（新） |
| D4-02 | `jni.rs:1462` — `view_to_cell(raw_x,raw_y,vw,vh)` 依赖 `render_size()`；而 `rust_all.sh:255-256` 自承 `jq.graph_size` 因 smali 回调断裂恒 NONE，尺寸真值退化到兜底时触摸几何失配 — `render::view_to_cell(..., vw as i32, vh as i32)` | P3 | 真问题（新，静态交叉） |
| W4-01 | 疑弹窗屏不画棋子 — 撤回：`asset.rs:625` `show_pieces=!Menu` 覆盖全部非 Menu 屏 | — | 撤回误报 |
| W4-02 | 疑动画绘制在 `is_empty→continue` 之后 — 撤回：`asset.rs:645-682` 动画早于 `:710 continue` | — | 撤回误报 |
| X4-01 | `asset.rs:625,926-937` 新局弹窗残局/终局覆盖层不看 screen — 归 ROUND_40 D4-01 主域 | — | 跨域重复 |
| X4-02 | `asset.rs:917-924` 空复盘仍画控制条 — 归 ROUND_40 D4-02 主域 | — | 跨域重复 |
| X4-03 | `asset.rs:933-936` overlay 画布分数不走 ViewTransform — 归 ROUND_40 D4-03 主域 | — | 跨域重复 |
| X4-04 | `asset.rs:699-700` 选中/缓冲框空格不画 — 归 ROUND_24 D4-04 主域 | — | 跨域重复 |
| X4-05 | `render/gles.rs:21-22` button_hit 朴素归一化 — 归 ROUND_24 D4-03 主域 | — | 跨域重复 |
| X4-06 | `wgpu_thread.rs:209` cached_size 首帧不刷新 — 归 ROUND_24 D4-01 主域 | — | 跨域重复 |

## D5 事件规则（3 真 / 2 撤回 / 5 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D5-01 | `jni.rs:952-953` — OnTimer 的 `my_turn=!ai_enabled` 在 `stage=Over` 时为真（ai_enabled 含 Play 门），会 drain 缓冲输入并调 `apply_player_cell`：规则层虽拒动作，但 `jq.drain` 仍写、`pending` 被消费，「玩家输入永不丢弃」不变量在终局被静默破坏 — `if my_turn { drain_pending_player_cell(env); }` | P3 | 真问题（新，Stage×pending 交叉；ROUND_40 D1-05 仅撤回了「弹窗内兑现」断言） |
| D5-02 | `jni.rs:990-991` — `OnEvent` 在任意屏态都把事件码记入 `EventCounter`，若 Java 在 Menu/Stats 调 OnEvent，Stats 面板（`asset.rs:975-984`）会把非对局事件算进对局统计 — `if let Some(cv) = code { c.record(cv); }` | P3 | 真问题（新） |
| D5-03 | `save.rs:117-122` — `rewind_to` 无条件把 `stage=Play,winner=None`，Replay 屏永远看不到终局横幅（`asset.rs:926-937` 依赖 stage=Over）；从终局进复盘回看最后一手时胜负信息消失 — `st.winner = Winner::None; … st.stage = Stage::Play;` | P3 | 真问题（新，屏态内可见性断言；ROUND_40 D5-05 撤回的是「污染实时终局」） |
| W5-01 | 疑 `Ev::Dead` 同归误判 — 撤回：`state.rs:167-169 is_capture` 分类明确，ROUND_24 D5-R1 已实证 | — | 撤回误报 |
| W5-02 | 疑 Stage::Over 下 ↩ 反终局 — 撤回：`ui.rs:237-239` 守卫拒绝 | — | 撤回误报 |
| X5-01 | `jni.rs:1479-1482` AI 回合连点覆盖 pending — 归 ROUND_24 D5-04 主域 | — | 跨域重复 |
| X5-02 | `jni.rs:870-871,904-905` AI 催办排期 — 归 ROUND_24 D5-05 主域 | — | 跨域重复 |
| X5-03 | `asset.rs:975-979` Stats 事件分阵营错 — 归 ROUND_40 D5-01 主域 | — | 跨域重复 |
| X5-04 | `jni.rs:1450-1459` AI 回合 ↩ 留过期排期 — 归 ROUND_40 D5-02 主域 | — | 跨域重复 |
| X5-05 | `save.rs:106-141` rewind_to 不还原 cfg — 归 ROUND_04~23 D5-01 / F-42 主域 | — | 跨域重复 |

## D6 交付物包管理（0 真 / 3 撤回 / 7 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| W6-01 | 疑 APK md5 与 INDEX 漂移 — 撤回：`hash_baseline_consistency_check.py:60-64` 实算三处一致，本轮未改源码/APK | — | 撤回误报 |
| W6-02 | 疑 pre-commit 钩子缺失 — 撤回：`.git/hooks/pre-commit` 实存 | — | 撤回误报 |
| W6-03 | 疑 phase0-3 APK 被本轮重建 — 撤回：本轮静态审计，未运行打包脚本 | — | 撤回误报 |
| X6-01 | `dist/MANIFEST.md:17` 64 位 so 基准指 C 参考树 — 归 ROUND_24 D6-01 / ROUND_40 D6-01 主域 | — | 跨域重复 |
| X6-02 | `rebuild_rust_apk.sh:74-76` spak_res 全量拷贝与 refs 清单分叉 — 归 ROUND_24 D6-02 主域 | — | 跨域重复 |
| X6-03 | `build_phases.sh:89-108` 注入口径分叉 — 归 ROUND_24 D6-03 主域 | — | 跨域重复 |
| X6-04 | `hash_baseline_consistency_check.py:66-80` 只核 5 处哈希 — 归 ROUND_24 D6-04 主域 | — | 跨域重复 |
| X6-05 | `MANIFEST.md:21-25` 无版本语义标记 — 归 ROUND_40 D6-02 主域 | — | 跨域重复 |
| X6-06 | `MANIFEST.md:4` 日期过期 — 归 ROUND_40 D6-10 主域 | — | 跨域重复 |
| X6-07 | `rebuild_rust_apk.sh:108` 装机 IP 硬编码 — 归 ROUND_24 D10 设备 IP 漂移族 | — | 跨域重复 |

## D7 翻译忠实度（1 真 / 2 撤回 / 7 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D7-01 | `SPEC_HUMAN_PLAY.md:360` — §13 追溯矩阵只列 `menu_to_difficulty`/`difficulty_start_game`/`newgame_outside_rollback`/`gameset_outside_rollback` 四个屏态测试，未列 `ui.rs:462` `new_game_clears_pending_even_on_same_screen`、`:488` `selection_cleared_on_every_screen_transition` 两个结构性回归 — 全文无这两个测试名 | P3 | 真问题（新，屏态结构性回归未入追溯） |
| W7-01 | 疑 `difficulty_select` 未清 undo 违反 §6 — 撤回：`ui.rs:173 reset_for_new_game()` 已清 | — | 撤回误报 |
| W7-02 | 疑 `newgame_confirm` 沿用旧棋盘是生产 bug — 撤回：生产走 `jni.rs:1188 difficulty_select` 重建 | — | 撤回误报 |
| X7-01 | `ui.rs:191-198` newgame_confirm 死代码 — 归 ROUND_40 D7-01 主域 | — | 跨域重复 |
| X7-02 | `ui.rs:285-289` open_ingame_menu 死代码 — 归 ROUND_40 D7-02 主域 | — | 跨域重复 |
| X7-03 | `SPEC_HUMAN_PLAY.md:358-359` §13 漏新测试（旧 4 项） — 归 ROUND_24 D7-01 主域 | — | 跨域重复 |
| X7-04 | `SPEC_BUSINESS.md:68` EV_DEAD 同归归属矛盾 — 归 ROUND_24 D7-02 主域 | — | 跨域重复 |
| X7-05 | `SPEC_HUMAN_PLAY.md:209` §7 明棋范式与 save.rs 相反 — 归 ROUND_24 D7-03 主域 | — | 跨域重复 |
| X7-06 | `gametest.rs:11-16` ai_step `_me` 不用 — 归 ROUND_24 D7-04 主域 | — | 跨域重复 |
| X7-07 | `ui.rs:4` 8 屏态注释漂移 — 归 ROUND_40 D3-08 主域 | — | 跨域重复 |

## D8 git 卫生与规范（2 真 / 2 撤回 / 6 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D8-01 | `rev64/forward/audit/pipeline/BRIEF_90.md:23` — 任务书「逆向参考：`INDEX_REVERSE_REFERENCE.md`」指向纯正向指令已删除的逆向索引；任务书自身是死链，子代理按图索骥会找不到资料 — `逆向参考：rev64/forward/docs_rs/INDEX_REVERSE_REFERENCE.md` | P3 | 真问题（新） |
| D8-02 | `rev64/forward/audit/pipeline/ROUND_ANGLES.md:40` — 第 90 轮主视角与第 40/65 轮完全相同（「屏态与状态机」），25 轮间隔内第三次重复同一视角，降低对抗覆盖增量 — `| 90 | 屏态与状态机（Screen×Stage/切换/不变量/同屏 no-op） |` | P3 | 真问题（新，流程观察） |
| W8-01 | 疑本代理改动生产代码/其它台账 — 撤回：本轮只写 ROUND_90.md，未 git add/commit | — | 撤回误报 |
| W8-02 | 疑工作树 untracked 由本轮引入 — 撤回：写入前的 `git status` 已含并行子代理产物 | — | 撤回误报 |
| X8-01 | `.git/hooks/pre-commit` 只校验三处哈希 — 归 ROUND_24 D8-01 主域 | — | 跨域重复 |
| X8-02 | `install_hooks.sh` 钩子不入版本库 — 归 ROUND_24 D8-02 主域 | — | 跨域重复 |
| X8-03 | 并行子代理同目录写台账时序风险 — 归 ROUND_40 D8-01 主域 | — | 跨域重复 |
| X8-04 | `SUBAGENT_INSTRUCTIONS.md` 未入库（untracked） — 归 ROUND_40 D8-01 同族 | — | 跨域重复 |
| X8-05 | G6 只验 BRIEF 不验 ROUND 产出 — 归 ROUND_24 D2-07 主域 | — | 跨域重复 |
| X8-06 | `ROUND_ANGLES.md:44` 99 轮后无 100 轮台账收口设计 — 归 D8-02 主域登记 | — | 跨域重复 |

## D9 正向业务对齐（4 真 / 1 撤回 / 5 跨域重复）— 本轮主视角

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D9-01 | `jni.rs:1397-1402` + `ui.rs:140` — **嵌套 begin_popup 覆盖 screen_snap（本轮头条）**：`IngameMenu→Stats` 先 `begin_popup`（screen_snap=IngameMenu）；`Stats→Replay` 再 `begin_popup`（:1398）把 screen_snap 改成 Stats。Replay 经 BACK（`jni.rs:1058 cancel_popup`）回到 Stats 后，screen_snap 仍为 Stats；再按 BACK（`jni.rs:1062 Stats => cancel_popup`）→ `set_screen(Stats)` 同屏 no-op（`ui.rs:104`），BACK 键在 Stats 上失效、用户需改点「返回」才能离开。`g.ui.begin_popup(&g.state); … g.ui.set_screen(Replay);` | **P1** | 真问题（新；ROUND_12 D9-N1 补的正是 :1398 这次 begin_popup，属该修复的二阶回归，01~89 均未记） |
| D9-02 | `jni.rs:1398` + `ui.rs:138-143` — 同一次嵌套 begin_popup 同时覆盖 `cfg_snap`/`mode_snap`/`sound_snap`：Replay BACK 回 Stats 后 `cancel_popup` 用 Stats→Replay 时刻的快照回滚，若弹窗期间状态已变（如 AI 落子），静默回滚用户规则开关 — `self.cfg_snap = st.cfg; self.screen_snap = self.screen;` | P2 | 真问题（新，同根不同断言：D9-01 是屏态卡死，本条是配置回滚） |
| D9-03 | `jni.rs:1227` + `jni.rs:327-329` — IngameMenu「重新开始」只 `u.restart(st); reset_replay()`，不清 `g.live_state`；旧局的实时快照残留，若后续 Replay 出口在 `save_live_state()` 之前发生（如钩子直入）会恢复上一局棋盘 — `with_lock(|st,u,_c| { u.restart(st); }); reset_replay();` | P3 | 真问题（新，潜伏） |
| D9-04 | `jni.rs:1423-1424` vs `:1393-1402` — 同为进入 Replay，Game 终局入口要求 `rp.count()>0`，Stats「复盘」入口无此检查；空复盘从 Stats 进入后各按钮全 no-op（与 ROUND_40 D4-02 的绘制断言不同，本条是**入口条件不对称**） — `let has = with_game(|g| g.rp.count() > 0);` | P3 | 真问题（新） |
| W9-01 | 疑 10 Screen 有 OnTouch 漏分支致卡死 — 撤回：`jni.rs:1097-1493` 全接线无兜底（与 W1-01 同根，归本域登记） | — | 撤回误报 |
| X9-01 | `jni.rs:792-797,1443` AI 回合弹窗背后落子 — 归 ROUND_40 D9-01 主域 | — | 跨域重复 |
| X9-02 | `ui.rs:201-209` GameSet/Settings 确认落点不对称 — 归 ROUND_40 D9-02 / ROUND_07 D9-N7 主域 | — | 跨域重复 |
| X9-03 | `jni.rs:1210-1217` ExitConfirm 退出不清 live_state/undo/rp — 归 ROUND_40 D9-03 主域 | — | 跨域重复 |
| X9-04 | `ui.rs:124-130,106` pending 在 ☰ 被清 — 归 ROUND_40 D9-04 主域 | — | 跨域重复 |
| X9-05 | `jni.rs:1416-1421` 终局再来一局绝对像素口径 — 归 ROUND_40 D9-05 主域 | — | 跨域重复 |

## D10 真机与设备侧（1 真 / 2 撤回 / 7 跨域重复，只读分析）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D10-01 | `rust_all.sh:289-294` — 终局钩子 `jq.overtest_res=over_set` 与「再来一局」tap 判据在同一屏态链上先后执行，但 `overtest` 钩子（`jni.rs:568-570`）只设 stage/winner 并 `set_screen(Game)`，同屏 no-op 不清 pending/selected；设备判据依赖前序状态干净才稳定 — `st.stage=Over; u.set_screen(Game);` | P3 | 真问题（新，只读分析，未连设备） |
| W10-01 | 疑设备本轮可达可实测 — 撤回：纪律禁止连设备，全部为只读静态分析 | — | 撤回误报 |
| W10-02 | 疑 `jq.touch_screen` 会污染生产态 — 撤回：`jni.rs:1096` 只读写诊断属性，不改 state/ui | — | 撤回误报 |
| X10-01 | `jni.rs:1096` `jq.touch_screen` Debug 名与规格术语分叉 — 归 ROUND_40 D10-01 主域 | — | 跨域重复 |
| X10-02 | `jni.rs:378-378` dumpseq_done 提前写 — 归 ROUND_40 D10-02 主域 | — | 跨域重复 |
| X10-03 | `e2e_touch_check.sh:12` prop() 无 adb_ensure — 归 ROUND_40 D10-03 主域 | — | 跨域重复 |
| X10-04 | `rust_all.sh:173-176` wait_prop 无总超时 — 归 ROUND_40 D10-04 主域 | — | 跨域重复 |
| X10-05 | `rust_all.sh:358` 清触发文件不清 `_res` — 归 ROUND_24 D10-01 主域 | — | 跨域重复 |
| X10-06 | `e2e_touch_check.sh:32` 坐标 900×1600 特化 — 归 ROUND_24 D10-04 主域 | — | 跨域重复 |
| X10-07 | `jq.graph_size` 幻影属性 — 归 ROUND_42 D10-02 / ROUND_46 D9-01 主域 | — | 跨域重复 |

---

## 核验结论（对主视角「屏态×Stage / 切换 / 不变量 / 同屏 no-op」的逐条回答）

1. **Screen 变体 vs OnTouch/OnBack 分支是否完备？** —— 完备。`jni.rs:1097-1493` 九臂覆盖 10 变体（GameSet|Settings 合并），无 `_ =>` 兜底；W1-01/W9-01 撤回。无 P0 卡死。
2. **屏态切换是否清输入不变量？** —— `ui.rs:103-109 set_screen` 仅在**屏态变化**时清 selected/pending；三开局入口的 `reset_for_new_game` 补偿与 loadsave/OnCreate 漏网均属 ROUND_24/40 已记（X1-02/X1-03）。
3. **★ 嵌套覆盖性屏态（本轮头条 D9-01）** —— 发现新缺陷：`IngameMenu→Stats→Replay` 连续两次 `begin_popup`（`jni.rs:1268` / `:1398`）把单一 `screen_snap` 从 IngameMenu 覆盖成 Stats；Replay BACK 回 Stats 后第二次 BACK 因 `set_screen(Stats)` no-op 失效。ROUND_12 D9-N1 为 `:1398` 补的 begin_popup 正是此二阶回归的来源，01~89 均未记录。
4. **Stage×屏态交叉门控？** —— 终局 `rules::try_move`/`can_flip` 有 stage 门（X5-02 撤回），但 `jni.rs:952-953` 在 stage=Over 时 drain 缓冲输入（D5-01）、`save.rs:117-122` 让 Replay 永不显终局（D5-03）；两条为本轮新断言。
5. **同屏 no-op 的其它落点？** —— `jni.rs:1227` restart 不清 `g.live_state`（D9-03）；`jni.rs:1462` 触摸尺寸依赖已知断裂的 graph_size（D4-02）。
6. **规格/测试是否覆盖嵌套与 Stage 交叉？** —— 否。SPEC §10 仅 7 屏（X3-01）；追溯矩阵缺两个结构性屏态回归（D7-01）；`spring` 持久化语义写「确定→持久化」而代码只切屏（D3-02）。
7. **工作树/任务书卫生？** —— `BRIEF_90.md:23` 指向已删的逆向索引（D8-01）；ROUND_ANGLES 第 90 轮与 40/65 轮视角三度重复（D8-02）；未改生产代码、未连设备。

## Top P0

本轮无 P0（静态审计，无设备实测、无确凿数据丢失/崩溃证据）。
最高优先：**P1 — D9-01**（嵌套 begin_popup 覆盖 `screen_snap` 致 BACK 在 Stats 上 no-op 卡死）；次优先 D9-02（同根配置回滚）、D1-02（单快照字段结构脆弱）、D5-01（终局 drain 破坏「输入不丢弃」不变量）。

## 方法论沉淀

- **视角轮换的边际收益递减**：ROUND_40/65 已穷举屏态出口，本轮把 59 条历史项如实标跨域重复，仅 20 条新增真问题；重复不是偷懒，是 65 轮连续审计的客观结果。
- **修复的二阶回归**：头条 D9-01 来自 ROUND_12 对 `:1398` 的「补 begin_popup」修复——补快照解决了旧 bug，却与已有的 `IngameMenu→Stats` 快照形成嵌套覆盖。教训：快照类字段（`screen_snap`/`cfg_snap`/`mode_snap`）须用栈而非单槽，或显式禁止嵌套 begin_popup。
- **撤回纪律**：21 条初疑经逐行读码撤回（含 10 屏态漏分支、动画顺序、面板外早退等），未硬凑真问题。
- **零设备/零编译**：按指令未连 adb、未 cargo build/test；D10 全部只读静态分析。

---

候选总数=100，真问题=20/撤回=21/跨域重复=59/未开域=0。
