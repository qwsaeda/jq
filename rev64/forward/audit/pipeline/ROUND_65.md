# 对抗审计台账 ROUND 65

> 生成：2026-11-25 ｜ 任务书：`BRIEF_65.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：`pipeline/` 下多份并行子代理未跟踪 ROUND_XX + 两份审计指令文件（非本轮写入）；生产源码无改动 ｜ 方法：静态逐行审计（未连设备、未 cargo build/test）
> 本轮主视角：**屏态与状态机（Screen×Stage / 切换 / 不变量 / 同屏 no-op）**（与 ROUND_40 同视角，已逐项对照去重）

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | 快照栈/同屏 no-op/常量副本 | 3 | 3 | 4 |
| D2 工具链门禁 | 轮号/判据覆盖/测试锚 | 1 | 3 | 6 |
| D3 文档一致性 | 屏态枚举/规格追溯/索引 | 3 | 2 | 5 |
| D4 渲染 GL | 屏态×绘制×终局覆盖 | 2 | 3 | 5 |
| D5 事件规则 | OnKey/OnTimer/AI 屏态门 | 3 | 3 | 4 |
| D6 交付物包管理 | 基准日期/路径/哈希 | 1 | 3 | 6 |
| D7 翻译忠实度 | 规格↔实现契约落点 | 2 | 2 | 6 |
| D8 git 卫生与规范 | 并发台账/未跟踪/钩子 | 1 | 4 | 5 |
| D9 正向业务对齐 | Screen×Stage/跨局串扰 | 4 | 3 | 3 |
| D10 真机与设备侧 | 属性/地址/时序（只读） | 0 | 5 | 5 |
| **合计** | | **20** | **31** | **49** |

分级：**P0 = 0**（静态审计，无设备崩溃/数据丢失实测；按纪律不造 P0）／**P1 = 0**／**P2 = 7**／**P3 = 13**。
未开域：**0**（10 域全开；D10 真问题为 0，如实记少，不把"疑似设备问题"硬标真问题）。

---

## D1 代码质量（3 真 / 3 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `ui.rs:147-155` — `cancel_popup` 恢复 mode/cfg/sound 并 `set_screen(screen_snap)`，但**不写回 screen_snap**；嵌套弹窗（IngameMenu→Difficulty/GameSet/Settings/Stats）取消后 screen_snap 停留子屏，回到 IngameMenu 再按 BACK 经 `jni.rs:1063 cancel_popup` → `set_screen(IngameMenu)` 同屏 no-op，菜单无法用 BACK 退出 — `self.set_screen(self.screen_snap);`（无 `self.screen_snap =`） | P2 | 真问题（新；ROUND_40 穷举同屏入口未覆盖快照粘滞） |
| D1-02 | `ui.rs:178-181` 与 `ui.rs:272-275` — `difficulty_select`/`restart` 各持一份完全相同的 30 项开局布局数组，单一真值源被复制两份，改一处漏一处即两开局路径盘面分叉 — 两处均 `let layout = [3u8,7,6,5,8,10,0,...]` | P3 | 真问题 |
| D1-03 | `state.rs:124,136` — `Stage::is_valid()`/`Winner::is_valid()` 恒返 true，且只在 `state.rs:315/319` 的恒真断言里被消费，对非法判别值零检出能力 — `pub fn is_valid(self) -> bool { true }` | P3 | 真问题 |
| D1-04 | `ui.rs:103-109` — 疑 `set_screen` 同屏 no-op 残留 selected/pending → 撤回：ROUND_24 `reset_for_new_game` 已覆盖三开局入口，ROUND_40/69 覆盖 loadsave/OnCreate；本轮不再把它当新问题 — `if self.screen != s { ... }` | — | 撤回误报（往轮已记） |
| D1-05 | `ui.rs:119-121` — 疑 `take_selected` 非 Game 屏消费选中丢失 → 撤回：方法内 `if self.screen == Screen::Game` 守卫，非 Game 返 None — `if self.screen == Screen::Game { self.selected.take() }` | — | 撤回误报 |
| D1-06 | `state.rs:256-260` — 疑 `undo_restore` 自赋值未定义行为 → 撤回：有 `std::ptr::eq(self, snap)` 自赋值保护 — `if std::ptr::eq(self, snap) { return; }` | — | 撤回误报 |
| D1-07 | `jni.rs:518` loadsave 同屏 `set_screen(Game)` 不清 pending — 归 ROUND_39 D1-01 / ROUND_40 D1-01 主域 | — | 跨域重复 |
| D1-08 | `jni.rs:657,663` OnCreate 同屏 no-op 只清 selected — 归 ROUND_40 D1-02 / ROUND_69 D1-01 主域 | — | 跨域重复 |
| D1-09 | `jni.rs:884` 走子第二步 `take_selected` 先消费后校验失败丢选中 — 归 ROUND_24 D5-07 主域 | — | 跨域重复 |
| D1-10 | `asset.rs:700` 被缓冲输入落在空格无选中框反馈 — 归 ROUND_24 D4-04 主域 | — | 跨域重复 |

## D2 工具链门禁（1 真 / 3 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `e2e_touch_check.sh:38-46` — 明棋切换判据只验 `jq.difficulty`/`jq.ingame_act` 属性，不验切屏后的 `jq.touch_screen`；难度弹窗确认落 Game、面板外落 IngameMenu 两种屏态均未断言，"切明棋成功"无法证明屏态正确 — `waitp jq.ingame_act difficulty 5` 后直接 tap 438 659 | P3 | 真问题（新） |
| D2-02 | `game_dev_pipeline.sh:149` — 疑 G6 取末轮号 `sort -n` 仍有八进制/空值风险 → 撤回：ROUND_08 已加 `10#`、ROUND_06 已修空值；当前脚本确为 `10#${last:-0}` | — | 撤回误报 |
| D2-03 | `e2e_touch_check.sh:14-18` — 疑 `waitp` 固定 1s 轮询违反 CODE_STYLE §11 → 撤回：它是"轮询直到期望值"，非固定 sleep 后一次性判定，语义合规 | — | 撤回误报 |
| D2-04 | `game_dev_pipeline.sh:14` — 疑缺 `set -e` 导致单步失败不中止 → 撤回：`run_gate` 显式判 rc 并置 `fail=1`，末段统一 exit 1，非 set -e 风格 | — | 撤回误报 |
| D2-05 | `game_dev_pipeline.sh:149-152` 并行子代理未跟踪 ROUND 影响 next 轮号 — 归 ROUND_26 D8-01 / ROUND_31 D8-05 主域 | — | 跨域重复 |
| D2-06 | `game_dev_pipeline.sh:74` G1 `--quick` 不代表全量测试 — 归 ROUND_24 D2-06 主域 | — | 跨域重复 |
| D2-07 | `game_dev_pipeline.sh:149-158` G6 只验 BRIEF 不验 ROUND 产出 — 归 ROUND_24 D2-07 主域 | — | 跨域重复 |
| D2-08 | `rust_all.sh:337-339` 钩子写 `fail` 被当 PASS — 归 ROUND_24 D2-01 主域 | — | 跨域重复 |
| D2-09 | `rust_all.sh:59` 测试数弱 grep（≥1 条 ok）— 归 ROUND_24 D2-02 主域 | — | 跨域重复 |
| D2-10 | `e2e_touch_check.sh:25-27,27,55` 固定 sleep 4 — 归 ROUND_24 D2-08 / D10-04 主域 | — | 跨域重复 |

## D3 文档一致性（3 真 / 2 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `SPEC_HUMAN_PLAY.md:305` — §10.2 把 `UI_OVER(终局)` 列为独立屏态，但实现无 `Screen::Over`（`ui.rs:22-33` 仅 10 变体），终局是 `Screen::Game + Stage::Over` 组合（state.rs:95-99）→ 规格枚举与实现模型不一致 — `| UI_OVER(终局) | 触摸 | "再来一局" |` | P3 | 真问题 |
| D3-02 | `SPEC_HUMAN_PLAY.md:302` — §10.2 要求"UI_GAME 左上角重开按钮 stage==PLAY && screen==UI_GAME 双守卫"，Rust Game 屏只画 ☰/↩ 两图标（coord.rs:100 `ICON_CENTERS_720` 两项），无该重开按钮，规格条目无实现载体 — `左上角重开按钮 ... 双守卫 → restart` | P2 | 真问题 |
| D3-03 | `INDEX_FORWARD.md:52` — 记 "BRIEF_01..99 + ROUND_XX 99 轮，本轮新增"；实测审计期跟踪 ROUND_01..24，其余为并行子代理 `??` 未跟踪且大量缺号 → 索引"99 轮已建"与实物不符 — `pipeline/：对抗审计流水线（99 轮 × 100 候选…）` | P2 | 真问题 |
| D3-04 | `SPEC_HUMAN_PLAY.md:334` vs `MANIFEST.md:39-43` — 疑"桌面 PASS ≠ 真机出屏"与 MANIFEST 真机 PASS 冲突 → 撤回：前者是通用诚实边界口径，后者是具体设备实证，语义不冲突 | — | 撤回误报 |
| D3-05 | `SPEC_HUMAN_PLAY.md:308` — 疑"可写测试用例锚定"是空承诺 → 撤回：§13（:346-361）确列真实测试函数名，承诺有落点 | — | 撤回误报 |
| D3-06 | `SPEC_HUMAN_PLAY.md:299-300` 面板外回 UI_MENU vs `ui.rs:154` 回 screen_snap — 归 ROUND_40 D3-03 主域 | — | 跨域重复 |
| D3-07 | `ui.rs:206-209 settings_confirm` 注释"保存"实仅切屏 — 归 ROUND_97 D3-06 / FIX_QUEUE F-14 主域 | — | 跨域重复 |
| D3-08 | `save.rs:3` 模块头复盘口径矛盾 — 归 ROUND_24 D3-04 主域 | — | 跨域重复 |
| D3-09 | `SPEC_HUMAN_PLAY.md:271-276` §9.4 未同步 pending/催办 — 归 ROUND_24 D3-03 主域 | — | 跨域重复 |
| D3-10 | `INDEX_FORWARD.md:28` 规模数字（8092 行/135 测试）漂移 — 归 ROUND_24 D3-01 主域 | — | 跨域重复 |

## D4 渲染 GL（2 真 / 3 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `asset.rs:926-938` — 终局覆盖只判 `board.stage==Over`，不判 screen；Game→☰（stage 未重置）→Stats/Settings/GameSet 等屏仍叠加终局横幅与绿色"再来一局"矩形，而该矩形命中只在 `jni.rs:1417` Game 分支 → 弹窗屏出现"画了点不动"按钮 — `if st.stage == Stage::Over { t.fill(...); }` | P2 | 真问题（新；屏态×绘制×触摸交叉） |
| D4-02 | `save.rs:117,122` + `asset.rs:926` — `rewind_to` 把 stage 强制 Play、winner 清 None；终局横幅在 Replay 屏永不出现 → 复盘最后一帧看不到胜负归属，与"完整复盘记录"语义不符 — `st.winner = Winner::None;` / `st.stage = Stage::Play;` | P3 | 真问题（新） |
| D4-03 | `asset.rs:933-936` — 疑终局按钮绘制用画布分数 vs 命中 900 系必然错位 → 撤回：9:16 基准下两者精确重合；非 9:16 错位已由 ROUND_02 D4-03 / ROUND_03 D9-06 记录，本轮不重复 — `t.fill((w*0.35), (h*0.62), ...)` | — | 撤回误报 |
| D4-04 | `asset.rs:917-924` — 疑 Replay 控制条相邻按钮命中区 `<=` 双端包含致双命中 → 撤回：按钮 stride 94 > width 84，边界 94/188 落在间隙内，不重叠 — `bx >= x0 && bx <= x0+84.0` | — | 撤回误报 |
| D4-05 | `render/gles.rs:21-30 button_hit` — 疑本轮屏态几何错 → 撤回：该函数全仓零调用（死代码），不参与生产命中；已记 ROUND_24 D4-03 | — | 撤回误报 |
| D4-06 | `wgpu_thread.rs:209-229` cached_size 首帧缓存后不刷新 — 归 ROUND_24 D4-01 主域 | — | 跨域重复 |
| D4-07 | `wgpu_thread.rs:121` attach 无 detach — 归 ROUND_24 D4-02 主域 | — | 跨域重复 |
| D4-08 | `wgpu_thread.rs:300` 帧末固定 sleep 400ms — 归 ROUND_24 D4-07 主域 | — | 跨域重复 |
| D4-09 | `render/gpu.rs:374` quads 空返 None 误记 cpu_fallback — 归 ROUND_24 D4-06 主域 | — | 跨域重复 |
| D4-10 | `asset.rs:560-573` 菜单画 3 小按钮+房子 — 归 FIX_QUEUE F-03 / ROUND_06 主域（已接边界对话框，非假按钮） | — | 跨域重复 |

## D5 事件规则（3 真 / 3 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `jni.rs:792-837 run_ai_reply` + `:947` — 应着路径只判 `ai_enabled(st,u.vs_ai)`，**无 `screen==Game` 门**；OnTimer 每 100ms 无条件调用。在 IngameMenu/Difficulty/GameSet/Settings/Stats/ExitConfirm/Replay 屏（stage=Play 且 turn=RED）到期仍落子并写 `g.rp`/FX/cnt，弹窗背后棋盘静默变化 — `fn run_ai_reply(force: bool)` 参数无 screen；`:947 let (ai_ev,..) = run_ai_reply(false)` | P2 | 真问题（新；屏态门缺口） |
| D5-02 | `jni.rs:1479,190-192,952-953` — AI 回合点击存入 pending 并 `ai_force_due()`（due=now）；若用户在同一 tick 内打开 ☰，`set_screen` 清 pending 发生在锁内，但 OnTimer 的 `drain_pending_player_cell` 在锁外调用 `apply_player_cell`，存在"due 到期→切屏→drain 兑现"的窗口，非 Game 屏仍可改棋盘 — `if my_turn { drain_pending_player_cell(env); }` | P3 | 真问题（竞态窗口） |
| D5-03 | `jni.rs:1235-1244` + `ui.rs:237-239` — 终局悔棋守卫在 IngameMenu 分支与 `undo_with_rp` 内**重复实现**：`over` 判定两处各写一次，任一处调整（如允许终局悔棋）即产生双层行为分叉 — `let over = with_game(|g| g.state.stage == Stage::Over);` / `if st.stage == Stage::Over { return (false,None); }` | P3 | 真问题 |
| D5-04 | `rules.rs:130-134` — 疑 AI 在 stage=Over 仍走子 → 撤回：`move_legal` 早退 + `can_flip`(:428) 均要求 `stage==Play`，ai_pick 必得 None | — | 撤回误报 |
| D5-05 | `jni.rs:1349-1383` — 疑 Replay 控制条 btn 索引 4 落 `_` 兜底会误触发 → 撤回：数组恰 5 项，`_` 仅 =4（返回对局），无越界 | — | 撤回误报 |
| D5-06 | `jni.rs:1081` — 疑 `action != 0` 丢弃 UP 致走子无反馈 → 撤回：设计只消费 ACTION_DOWN，UP 交由系统，无状态机依赖 | — | 撤回误报 |
| D5-07 | `jni.rs:885-912` take_selected 先消费后校验失败丢选中 — 归 ROUND_24 D5-07 主域 | — | 跨域重复 |
| D5-08 | `jni.rs:940-942` AI 回合未落子时 pending 不兑现也不清 — 归 ROUND_24 D5-06 主域 | — | 跨域重复 |
| D5-09 | `jni.rs:1423-1436` 终局复盘隐形命中区 — 归 ROUND_01-18 D9-02 持续主域 | — | 跨域重复 |
| D5-10 | `jni.rs:1044-1047` BACK 非 Replay 无条件 save_live_state 污染 — 归 ROUND_07 D9-N6 / ROUND_09 D9-10 主域 | — | 跨域重复 |

## D6 交付物包管理（1 真 / 3 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `dist/MANIFEST.md:2` — 文件头"生成: 2026-11-17"，但 §19-26 内容为 2026-11-23 补录、§54-57 含 2026-11-22 实证；清单"生成日期"不随补录更新，读者误判基准新鲜度 — `# 生成: 2026-11-17 (AUD_ALIGN_R21 P2-1)` | P3 | 真问题 |
| D6-02 | `dist/MANIFEST.md:22` vs `INDEX_FORWARD.md:65` — 疑 APK md5 漂移 → 撤回：实读两者前缀均 `81808a84`，一致 | — | 撤回误报 |
| D6-03 | `MANIFEST.md:40,45` vs AGENTS 146 — 疑设备 IP 矛盾 → 撤回：`:45` 已明确记 146→152 漂移，属环境史，非缺陷 | — | 撤回误报 |
| D6-04 | `hash_baseline_consistency_check.py:36-46` — 疑正则格式脆弱会假绿 → 撤回：未匹配时 `man/idx=None` 走 :58-59 返回 2，失败闭合 | — | 撤回误报 |
| D6-05 | `MANIFEST.md:17` 64 位 so 基准指向 C 树 — 归 ROUND_24 D6-01 主域 | — | 跨域重复 |
| D6-06 | `rebuild_rust_apk.sh:74-76` 全量 spak_res 拷贝 — 归 ROUND_24 D6-02 主域 | — | 跨域重复 |
| D6-07 | `build_phases.sh:89-108` refs 清单注入与 Rust APK 全量口径分叉 — 归 ROUND_24 D6-03 主域 | — | 跨域重复 |
| D6-08 | `hash_baseline_consistency_check.py:66-80` 只核 phase3 两处 — 归 ROUND_24 D6-04 主域 | — | 跨域重复 |
| D6-09 | `rebuild_rust_apk.sh:132` 对账 PENDING 仍 exit 0 — 归 ROUND_31 D6-06 主域 | — | 跨域重复 |
| D6-10 | `game_dev_pipeline.sh:111` G4 未传 --device/--no-install — 归 ROUND_58 D6-03 主域 | — | 跨域重复 |

## D7 翻译忠实度（2 真 / 2 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `ui.rs:157-167` — `menu_human`/`menu_two_player` 只切屏+vs_ai，mode/cfg 快照责任在调用方（`jni.rs:1104/1107 begin_popup`）；契约写在调用点而非 Ui 方法内，任何新增调用点（测试/钩子）漏 begin_popup 即回退脏快照 — `pub fn menu_human(&mut self) { self.vs_ai=true; self.set_screen(Difficulty); }` | P3 | 真问题 |
| D7-02 | `SPEC_HUMAN_PLAY.md:299` — §10.2 写难度选定 "vs_ai=1 + restart + UI_GAME"，实现 `difficulty_select`（ui.rs:170-188）直接 `*st = init_from_layout_30` 重建，未走 `restart`（ui.rs:267）；两条重建路径在 cfg/winner/count 重置上同源但代码分离，规格术语"restart"无对应调用 — `vs_ai=1 + restart(mode=md,level=lv) + →UI_GAME` | P3 | 真问题 |
| D7-03 | `SPEC_HUMAN_PLAY.md:360` — 疑 §13 追溯矩阵漏 ROUND_24 两测试 → 撤回：本轮改列"同族缺口已记 ROUND_24 D7-01"，不重复为真问题 | — | 撤回误报 |
| D7-04 | `ui.rs:191-198 newgame_confirm` — 疑两人新局沿用旧棋盘 → 撤回：`jni.rs:1188` 实际走 `difficulty_select` 重建，该函数为死路径（ROUND_24 D9-01 已记） | — | 撤回误报 |
| D7-05 | `ui.rs:285-289 open_ingame_menu` 死函数 — 归 ROUND_24 D9-02 主域 | — | 跨域重复 |
| D7-06 | `ui.rs:183` difficulty_select 重置 cfg — 归 ROUND_24 D9-04 主域 | — | 跨域重复 |
| D7-07 | `SPEC_BUSINESS.md:68` EV_DEAD 同归归属 — 归 ROUND_24 D7-02 主域 | — | 跨域重复 |
| D7-08 | `gametest.rs:11-16 ai_step` 忽略 `_me` — 归 ROUND_24 D7-04 主域 | — | 跨域重复 |
| D7-09 | `save.rs:3` 模块头复盘口径 — 归 ROUND_24 D3-04 / FIX_QUEUE F-19 主域 | — | 跨域重复 |
| D7-10 | `ui.rs:206-209 settings_confirm` 不落盘 — 归 ROUND_95 D9-01 / FIX_QUEUE F-14 主域 | — | 跨域重复 |

## D8 git 卫生与规范（1 真 / 4 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `ROUND_ANGLES.md:28,40` + `SUBAGENT_INSTRUCTIONS.md:17-21` — 视角表把 40/65/90 三轮都设为"屏态与状态机"，纪律只要求按 NN 去重、未规定**同视角轮次须差异化子角度或交叉复核**；本轮与 ROUND_40 实测需人工逐条比对才能避免重复计数 — `| 65 | 屏态与状态机… |` + `用 grep -rn 在 ROUND_01..NN-1 检索` | P3 | 真问题（流程规范缺口） |
| D8-02 | `git status --short` — 疑本轮改动生产源码 → 撤回：仅 `?? pipeline/` 并行台账与两份指令文件，无 ` M src/`/` M tools/` | — | 撤回误报 |
| D8-03 | `ROUND_ANGLES.md` / `SUBAGENT_INSTRUCTIONS.md` 未跟踪 — 撤回：属父编排本批注入的审计元数据，多轮已记，本轮不再计新 | — | 撤回误报 |
| D8-04 | `git status --short` 大量 `?? ROUND_XX.md` — 撤回：并行子代理在途产物，按流水线设计不提交，不计本轮缺陷 | — | 撤回误报 |
| D8-05 | `git status --short` 出现 ROUND_65 自身 — 撤回：本轮唯一写入文件，属预期产物 | — | 撤回误报 |
| D8-06 | `.git/hooks/pre-commit` 仅校验哈希 — 归 ROUND_24 D8-01 主域 | — | 跨域重复 |
| D8-07 | `install_hooks.sh:8` 钩子装本地 `.git/hooks` 未入库 — 归 ROUND_24 D8-02 主域 | — | 跨域重复 |
| D8-08 | `game_dev_pipeline.sh:149` 并发未跟踪 ROUND 致轮号跳号 — 归 ROUND_26 D8-01 / ROUND_31 D8-05 主域 | — | 跨域重复 |
| D8-09 | `INDEX_FORWARD.md:47-52` 审计台账数量未含新增文件 — 归 ROUND_48 D8-08 主域 | — | 跨域重复 |
| D8-10 | `hash_baseline_consistency_check.py` 只核三处哈希不核规模数字 — 归 ROUND_24 D8-01 主域 | — | 跨域重复 |

## D9 正向业务对齐（4 真 / 3 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `jni.rs:1443-1447` + `:327-329,333-340` — Game→☰ 先 `save_live_state()` 存当前 cfg/mode，之后 IngameMenu→GameSet 改 cfg 并确认回 Game；live_state 仍是**改前** cfg，进入 Replay 再点"返回对局"时 `restore_live_and_reset_rp()` 全量恢复旧 cfg → 用户规则开关静默丢失。与 FIX_QUEUE F-41/F-42（undo/replay 快照含 cfg）同族但载体是 live_state 全量恢复 — `g.live_state = Some(g.state.clone())` | P2 | 真问题（新） |
| D9-02 | `ui.rs:252-256`（`reset_for_new_game`）与 `jni.rs:181-192,646-663` — 三个开局入口/OnCreate 清 undo/selected/pending，但**不清 `G_AI_DUE_MS` 与 `G_FX_*` 动画原子**；`loadsave` 钩子显式清 due（jni.rs:524）证明该不变量存在。新局首帧可能残留上一局 AI 应着排期与吃子/翻棋动画 — `G_AI_DUE_MS.store(0, ...)` 仅在 loadsave 分支出现 | P2 | 真问题（跨局串扰） |
| D9-03 | `ui.rs:22-33` vs `asset.rs:609,728,760,833,866,885,917,940,965,1016` — OnTouch 用穷尽 `match`（`jni.rs:1097-1493` 无 `_` 兜底，编译期强制接线），但绘制用 10 处 `if screen == ...` 分派；新增 Screen 变体编译期只强制"能点"，不强制"能画"，AUDIT_CHECKLIST E-7 的画点对称保证只覆盖一半 — `if screen == crate::ui::Screen::Menu { build_menu(...); return; }` | P2 | 真问题（结构性） |
| D9-04 | `state.rs:237-253 State::new()` — 默认 `cells` 全空 + `mode=MODE_FLIP`；`with_lock`/`with_game` 懒初始化（jni.rs:308-314,351-357）用它构造 Game，仅 OnCreate（:651 `make_flip_layout`）补真开局盘。任一 JNI 入口在 OnCreate 之前触发（渲染线程钩子/OnGraphChange）即渲染空棋盘 — `cells: [Cell::empty(); N_CELLS]` | P3 | 真问题（条件性） |
| D9-05 | `ui.rs:201-204 gameset_confirm` vs `:207-209 settings_confirm` 确认落点不对称 → 撤回：ROUND_07 D9-N7 / ROUND_40 D9-02 已持续记录，本轮不重复 | — | 撤回误报 |
| D9-06 | `jni.rs:1095-1096` 疑每帧 OnTouch 写屏态属性致污染 → 撤回：这是判据可读属性（jq.touch_screen），非生产状态写入；文件 I/O 开销已记 ROUND_24 D1-05 | — | 撤回误报 |
| D9-07 | `ui.rs:267-282 restart` 同屏 no-op 残留 → 撤回：ROUND_24 D1-02 已修（reset_for_new_game + 回归） | — | 撤回误报 |
| D9-08 | `jni.rs:518` loadsave 同屏 no-op 残留 pending — 归 ROUND_40 D1-01 主域 | — | 跨域重复 |
| D9-09 | `jni.rs:1423-1436` 终局复盘隐形命中区 — 归 ROUND_01-18 D9-02 持续主域 | — | 跨域重复 |
| D9-10 | `ui.rs:183` difficulty_select 重置用户 cfg — 归 ROUND_24 D9-04 主域 | — | 跨域重复 |

## D10 真机与设备侧（0 真 / 5 撤回 / 5 跨域重复，仅只读分析）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `rebuild_rust_apk.sh:107,122` — 疑硬编码 10.0.182.152:5555 是设备侧缺陷 → 撤回：IP 漂移属环境史（MANIFEST.md:45 已记），脚本无 `--device` 注入已归 D6-10 主域，本轮不重复 | — | 撤回误报 |
| D10-02 | `e2e_touch_check.sh:32,40-44` tap 坐标 900 系特化 — 撤回：ROUND_24 D10-04 已记，本轮无设备实测不升级 | — | 撤回误报 |
| D10-03 | `game_dev_pipeline.sh:209-216` --no-device 记 SKIP — 撤回：ROUND_07 已修 SKIP 语义，非恒 exit 3 | — | 撤回误报 |
| D10-04 | `rebuild_rust_apk.sh:138` 装机失败 exit 1 — 撤回：RTEST-006 修后行为正确，非吞码 | — | 撤回误报 |
| D10-05 | `jni.rs:378` setprop dumpseq_done 在内容生成前写 — 撤回：ROUND_24 D10-02 已记条件性风险，本轮无新证据 | — | 撤回误报 |
| D10-06 | `rebuild_rust_apk.sh:132` 对账 PENDING 仍 exit 0 — 归 ROUND_31 D6-06 主域 | — | 跨域重复 |
| D10-07 | `e2e_touch_check.sh:12` prop() 无 adb_ensure — 归 ROUND_24 D10-03 主域 | — | 跨域重复 |
| D10-08 | `rust_all.sh:173-176` wait_prop 15×1s 无总超时 — 归 ROUND_24 D10-05 主域 | — | 跨域重复 |
| D10-09 | `rust_all.sh:358` 真机路线不清 `jq.<name>_res` — 归 ROUND_24 D10-01 主域 | — | 跨域重复 |
| D10-10 | `MANIFEST.md:39-43` 真机五判据历史 PASS — 归 AGENTS/SPEC 设备史存档，非本轮可复现缺陷 | — | 跨域重复 |

---

## 核验结论（对主视角「屏态×Stage / 切换 / 不变量 / 同屏 no-op」的逐条回答）

1. **Screen×Stage 交叉是否完整？** —— 否：`ui.rs:22-33` 无 `Screen::Over`（规格 SPEC:305 有 UI_OVER），终局用 `Screen::Game + Stage::Over` 表达；`asset.rs:926` 的终局覆盖不判屏态，导致弹窗屏叠加终局横幅/不可点的"再来一局"（D3-01/D4-01）。
2. **屏态切换不变量是否成立？** —— 部分成立：`selected`/`pending` 由 `set_screen` 清理且三开局入口+loadsave/OnCreate 已补齐（往轮），但 `screen_snap` 是**单槽且 cancel 不回写**（D1-01）；嵌套弹窗取消后二次 BACK 在同屏 no-op，菜单退不出去。这是本轮主视角最高价值发现，ROUND_40 穷举 `set_screen` 调用点未覆盖"快照粘滞"。
3. **同屏 no-op 是否还有新入口？** —— 未发现新的 `set_screen` 同屏入口；ROUND_40/69 已覆盖 loadsave/OnCreate，本轮将其标跨域重复，不重复计真问题。
4. **AI 与屏态是否隔离？** —— 否：`run_ai_reply`（jni.rs:792-837）只判 `ai_enabled`，OnTimer（:947）无 `screen==Game` 门，弹窗屏背后仍可落子（D5-01）。`can_move`/`can_flip` 的 stage 门只防终局，不防弹窗屏（D5-04 撤回证实）。
5. **跨局状态是否干净？** —— 否：新局入口/OnCreate 清 undo/selected/pending 但不清 `G_AI_DUE_MS`/FX 原子（D9-02），且 live_state 全量恢复会回退用户在 GameSet 改过的 cfg（D9-01）。
6. **"画=点"交叉的编译期保证是否对称？** —— 否：OnTouch 穷尽 match 有编译期兜底，绘制是 10 处 `if screen ==`（D9-03），新增屏态会"能点不能画"。AUDIT_CHECKLIST E-7 的保证只覆盖触摸半边。
7. **前轮修复是否复验生效？** —— ROUND_24 D1-02（`reset_for_new_game`）、ROUND_07 begin_popup 族、ROUND_20 Replay BACK 修复均逐行复核生效；未把它们重报为真问题。

## Top 优先修复（按影响面；本轮无 P0）

1. **P2 — `ui.rs:147-155`（D1-01）**：`cancel_popup` 恢复后写回 `self.screen_snap = self.screen` 之前的原上层屏（或在每个出口显式重设），并加"Game→IngameMenu→Difficulty→cancel→BACK→Game"链回归断言。根治单槽快照粘滞，避免同屏 no-op 卡菜单。
2. **P2 — `jni.rs:792-837,947`（D5-01）**：`run_ai_reply` 入口加 `u.screen == Screen::Game` 守卫（或 OnTimer 判屏后调用）；进入覆盖性屏态时可顺带取消 AI due，杜绝弹窗背后改棋盘。
3. **P2 — `asset.rs:926-938`（D4-01）**：终局覆盖加 `screen == Screen::Game` 条件，与 `jni.rs:1417` 的命中门对称；把"画了点不动"的 green rect 从非 Game 屏移除。
4. **P2 — `jni.rs:1443-1447,327-340`（D9-01）**：`save_live_state` 改为只存棋盘/turn/stage 等对局事实，cfg/sound 等 UI 设置不进 live_state（或返回时只恢复对局字段），与 F-41/F-42 的 cfg 快照治理合并考虑。
5. **P2 — `ui.rs:252-256,157-188,267-282` + `jni.rs:646-663`（D9-02）**：抽 `new_game_common` 统一清 undo/selected/pending + `G_AI_DUE_MS=0` + FX 原子归零，三开局入口与 OnCreate 全走它（loadsave 已有先例）。

## 方法论沉淀

- **同视角差异化**：ROUND_40（同视角）穷举 `set_screen` 调用点；本轮改沿 `screen_snap` 的写入/读取流追踪，抓到"快照粘滞 + 同屏 no-op"组合，避免与 40 轮重复。
- **去重纪律**：20 真 / 31 撤回 / 49 跨域重复，均按"有 file:line 才计数"执行；并发子代理已产出 ROUND_25..97，逐条 grep 后把 loadsave/OnCreate 同屏 no-op、G6 轮号、未跟踪指令文件、终局隐形命中区等归主域或标已修，未重复计真问题。
- **诚实边界**：静态审计无设备实测，P0=0；D10 真问题为 0（如实记少），不把历史环境史当当前缺陷；所有证据行号按当前文件复核。
- **只读纪律**：仅写入 `ROUND_65.md`；未改其它文件、未 `git add/commit`、未 cargo build/test、未连设备。

---

候选总数=100，真问题=20／撤回=31／跨域重复=49／未开域=0。
