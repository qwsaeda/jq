# 对抗审计台账 ROUND 61

> 生成：2026-11-25 ｜ 任务书：`BRIEF_61.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：`?? ROUND_ANGLES.md` / `?? SUBAGENT_INSTRUCTIONS.md`（本轮必读输入文档，未入库），源码树无改动 ｜ 方法：静态逐行审计（未连设备、未 cargo build/test）
> 本轮主视角：**规则引擎真值（走子/吃子/炸弹/地雷/军旗/行营/困毙/终局）**（对照 `ROUND_ANGLES.md` 第 61 轮，与第 36 轮同视角）
> 去重范围：`ROUND_01.md`~`ROUND_24.md` + `FIX_QUEUE.md`（物理存在 24 份台账）；ROUND_23/24 为规则密集轮，已逐条对账，重复项如实标「↔」或「跨域重复」，不计新增真问题。

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | 所有权/快照/看门狗 | 3 | 3 | 4 |
| D2 工具链门禁 | 判据鉴别力/钩子/res | 4 | 2 | 4 |
| D3 文档一致性 | 规格↔实现/注释漂移 | 5 | 2 | 3 |
| D4 渲染 GL | 尺寸缓存/命中帧判据 | 3 | 3 | 4 |
| D5 事件规则 | ★规则引擎真值主域 | 5 | 3 | 4 |
| D6 交付物包管理 | 哈希基准/资源注入 | 3 | 3 | 4 |
| D7 翻译忠实度 | 规格追溯/评分口径 | 5 | 2 | 3 |
| D8 git 卫生与规范 | 钩子/工作树/基准 | 3 | 3 | 4 |
| D9 正向业务对齐 | cfg/复盘/行营/兵种 | 5 | 2 | 3 |
| D10 真机与设备侧 | 钩子/属性/只读分析 | 2 | 3 | 3 |
| **合计** | | **38** | **26** | **36** |

分级：**P0 = 0**（静态审计无设备实测，无确凿静态证据证明数据丢失/崩溃）／**P1 = 0**／**P2 = 15**／**P3 = 23**。
未开域：**0**（10 域全开；D10 只找到 2 条可复现低等级项，如实记少，不凑数）。

---

## D5 事件规则（5 真 / 3 撤回 / 4 跨域重复）★主域：规则引擎真值

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `rules.rs:342-351` — cfg3=1 扛旗：`on_flag_capture` 因 winner 已决早退时 stage 仍 Play，cells 未更新却返回 `Ok(Ev::Flag)`，调用方记事件/复盘/音效但盘面无变化 — `if st.stage==Over { st.cells[to]=src_cell; }` | P2 | 真问题（NEW，脏档 stage=Play+winner 已决；`check_enums` 允许该组合，见 D9-04） |
| D5-02 | `rules.rs:317-339` — 炸弹撞旗在 winner/stage 守卫之前无条件清空两格；脏档下守卫拒判胜但棋子已消失，与 D5-01 同族不同分支 — `st.cells[from]=empty; st.cells[to]=empty;` 在 `:333` 守卫前 | P2 | 真问题（NEW） |
| D5-03 | `rules.rs:97-99` — 工兵 BFS 容量 64 永不触发（棋盘仅 60 格，visited 上限 60），注释声称「对齐原 tail<64 截断」失真，属无效防御代码 — `if queue.len() < 64 { queue.push_back(...) }` | P3 | 真问题（NEW） |
| D5-04 | `rules.rs:56-60` vs `:114-126` — 工兵铁路滑行拒绝非空终点（只能相邻吃），非工兵直线滑行允许远程吃子，兵种间结算语义不对称；`SPEC_HUMAN_PLAY.md:108` 明示该设计，偏离现实军棋「工兵沿铁路远距吃」 — `if !dst.is_empty() { return false; }` | P2 | 真问题（NEW，业务对齐缺口，D9 关联；需业务核定后再改） |
| D5-05 | `ai.rs:144-149` — `ai_enabled` 只查 turn/stage/vs_ai，无 `winner==None` 守卫；脏档 stage=Play+winner 已决时 AI 继续落子并切 turn — `turn==RED && stage==Play && vs_ai` | P2 | 真问题（↔ROUND_23 D5-N2 持续未修，可复现定位） |
| D5-06 | `rules.rs:209-230` — 复检 cfg4 雷/旗攻击门：ROUND_23 D5-N1 已加 `dst.revealed`，旧「未翻暗雷被静默拒/可反推 rank」不成立 — `&& dst.revealed && (dr==MINE\|\|dr==FLAG)` | — | 撤回误报（↔已修，复检确认修复生效） |
| D5-07 | `rules.rs:245-253` — 复检大本营第二门：ROUND_24 D5-N1 已加 revealed 门，未翻暗普通子不再被透视 — `&& dst.revealed && d_rank!=MINE ...` | — | 撤回误报（↔ROUND_24 已修） |
| D5-08 | `rules.rs:362-375` — 曾疑「撞雷送死未清零 moves_since_eat」为漏算：`settle_mine_dead_mse_unchanged` 测试钉死其为 §4.2 S2 既定语义（雷未消失） — 测试 `:911 assert_eq!(mse,5)` | — | 撤回误报（规格既定行为，非 bug） |
| D5-09 | `rules.rs:190-203` 大本营门 cfg4 注释仍含旧「透视/info-leak」措辞，归 D3-03 文档域主域 — 同文件同主题 | — | 跨域重复 |
| D5-10 | `save.rs:512-513` stage/winner 独立反序列化、无交叉校验，归 D9-04 存档域主域 — 规则真值根因在 D9 | — | 跨域重复 |
| D5-11 | `gametest.rs:90-106` 60 局全和棋（胜/困毙分布 0）判据恒真，归 D2-02 门禁域主域 — 成因在 D5 分析 | — | 跨域重复 |
| D5-12 | `jni.rs:565-574` overtest 钩子直写 stage/winner 绕过终局收口，归 D10-01 设备钩子域主域 | — | 跨域重复 |

## D1 代码质量（3 真 / 3 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `jni.rs:604-634` — `board_snapshot` 四次独立 `with_lock` 分别取 sel/pending/state，渲染可能拿到跨临界区撕裂快照 — `:606 selected()` / `:629 pending()` / `:634 st.clone()` | P2 | 真问题（↔ROUND_24 D1-01 持续） |
| D1-02 | `jni.rs:222-229` — `record_move_fx` 用 `st.cells[to].is_empty()` 后置状态判同归，规则结算改动会静默失效 — `if st.cells[to].is_empty() { fx_mutual_from(from) }` | P3 | 真问题（↔ROUND_24 D1-07 持续） |
| D1-03 | `ui.rs:218-224` — `push_undo_at` 全量 `st.clone()` 含 cfg，悔棋会把会话设置一并回退 — `self.undo_stack.push(st.clone())` | P2 | 真问题（↔FIX_QUEUE F-41） |
| D1-04 | `rules.rs:301-306` — 曾疑 `try_move` 中 `!side_valid(me)` 分支可越界：ROUND_11 D1-N2 已证 move_legal(Some(turn)) 保证 me 合法 — 注释自承不可达 | — | 撤回误报（防御分支，非活代码） |
| D1-05 | `jni.rs:243-247` — 曾疑跨调用 static `INV_PREV` 判据假阳性：ROUND_24 已改动作内局部快照 — `fn inv_check(before, after, ...)` | — | 撤回误报（↔ROUND_24 D2-N1 已结构修） |
| D1-06 | `asset.rs:267,292` — 曾疑 `Tex::White => unreachable!()` 可达致渲染 panic：`:267` 已在 texture_rgba 对 White 返 None — `Tex::White => return None` | — | 撤回误报（↔ROUND_24 D4-R1） |
| D1-07 | `rules.rs:456-468` flip 收口（翻棋不计步）语义归 D5 主域 — 规则真值 | — | 跨域重复 |
| D1-08 | `ui.rs:252-256` `reset_for_new_game` 开局态重置归 D9 主域 | — | 跨域重复 |
| D1-09 | `log.rs:157-158` 重复 `#[cfg(target_os="android")]` 归 D3 文档域 | — | 跨域重复 |
| D1-10 | `wgpu_thread.rs:121` `attach_current_thread` 无 detach 归 D4 渲染域 | — | 跨域重复 |

## D2 工具链门禁（4 真 / 2 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `rust_all.sh:59` — 测试门禁只要求「至少 1 条 ok」，不校验测试总数；删测试/单 binary 失败仍可绿 — `grep -cE 'test result: ok\. [1-9][0-9]* passed' -ge 1` | P2 | 真问题（↔ROUND_24 D2-02 持续） |
| D2-02 | `rust_all.sh:244-253` — gametest 只验 `ok:*\|dark:*` 格式；设备 `0:0:60:0` 全和棋也 PASS，胜/困毙分支零覆盖 — `case "$GV" in ok:*\|dark:*)` | P2 | 真问题（↔ROUND_24 D2-03 / ROUND_23 D2-N2 持续） |
| D2-03 | `game_dev_pipeline.sh:152-158` — G6 只验 BRIEF 任务书生成成功，不验 `ROUND_XX.md` 台账产出；无子代理执行也可绿 — 注释自承「只证明任务书就绪」 | P3 | 真问题（↔ROUND_24 D2-07 持续） |
| D2-04 | `e2e_touch_check.sh:26-27,54-55` — 启动/重进固定 `sleep 4`，违反 CODE_STYLE §11「固定 sleep→轮询」；慢设备假 FAIL — `sleep 4` | P3 | 真问题（↔ROUND_24 D2-08 持续） |
| D2-05 | `rust_all.sh` 钩子 `jq.<name>_res` 机制 — 曾疑不写 res 的钩子永不触发：ROUND_24 D10-R1 已逐行核对 10 个调用点全写 — 10 `hook_triggered` 全配 `_res` | — | 撤回误报（ROUND_24 已证伪） |
| D2-06 | `jni.rs` `inv_check` over3 假阳性 — 曾疑悔棋/复盘后跨调用快照误报：ROUND_24 已结构改为动作内快照 — `let before = st.clone()` 在各动作内 | — | 撤回误报（↔已修） |
| D2-07 | `gametest.rs:90-106` 全和棋成因分析归 D5-11 主域 | — | 跨域重复 |
| D2-08 | `rust_all.sh:358` 真机路线 `_res` 残留归 D10-02 主域 | — | 跨域重复 |
| D2-09 | overtest 钩子写生产态归 D10-01 主域 | — | 跨域重复 |
| D2-10 | SPEC 同步缺口归 D3 文档域主域 | — | 跨域重复 |

## D3 文档一致性（5 真 / 2 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `INDEX_FORWARD.md:28` — 记「8092 行 / 135 测试」，实测源码 9544 行（`wc -l`）、测试数已增长；规模基准漂移 — `Rust 源码合计 8,092 行，#[test] 135` | P2 | 真问题（↔ROUND_24 D3-01 持续） |
| D3-02 | `save.rs:4` vs `:123-125` — 模块头仍称「复盘=明棋范式，重建强制全 revealed=1」，实现已删强制翻开按开局快照重放 — `:4 强制全 revealed=1` / `:123 删掉强制全翻开` | P3 | 真问题（↔ROUND_24 D3-04 / FIX_QUEUE F-19） |
| D3-03 | `rprobe.rs:172,180` — 注释「can_flip 白名单只排军旗」已失效：ROUND_20/21 后暗棋所有暗子含军旗均可翻 — `C3 雷可翻（白名单只排军旗）` | P3 | 真问题（↔ROUND_23 D3-06 持续） |
| D3-04 | `rprobe.rs:196,204` — C4b 标题「军旗不计可翻→困毙」与断言/注释「未翻军旗算可翻→未困毙」自相矛盾 — `assert!(!sm, ...)` | P3 | 真问题（↔ROUND_23 D3-06 同族） |
| D3-05 | `SPEC_HUMAN_PLAY.md:267` — §9.3 兜底仍写「无候选返回 -1」，Rust `ai::ai_pick` 返回 `Option<Move>`（None），无 -1 哨兵 — `-1（困局，等待对方/判困毙）` | P3 | 真问题（↔ROUND_23 D3-N2 持续） |
| D3-06 | `SPEC_HUMAN_PLAY.md:87-88` — 曾疑「暗棋 cfg4 雷/旗门未限定已翻」内部矛盾：ROUND_23 后已同步为「已翻明」口径 — `:88 目标为已翻明雷/旗` | — | 撤回误报（↔ROUND_23 D3-N1 已修） |
| D3-07 | `save.rs:3` 模块头复盘口径 — 与 D3-02 同文件同主题，不重复计真问题 | — | 撤回误报（同族合并） |
| D3-08 | `rules.rs:190-203` cfg4 注释漂移归 D5-09 主域 | — | 跨域重复 |
| D3-09 | `SPEC_BUSINESS.md:68` EV_DEAD 名级归属归 D7-02 主域 | — | 跨域重复 |
| D3-10 | `ai.rs:92` wf 取 eff 最大注释归 D7 主域（ROUND_23 D3-N3） | — | 跨域重复 |

## D4 渲染 GL（3 真 / 3 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `wgpu_thread.rs:209-224` — `cached_size` 首帧缓存后不重读；surface 重建/旋转尺寸变化仍按旧 rw/rh 渲染 — `if let Some(s)=cached_size { s }` | P2 | 真问题（↔ROUND_24 D4-01 持续） |
| D4-02 | `render/gles.rs:21-30` — `button_hit` 用 `vx/view_w` 朴素归一化，不走唯一真值源 `ViewTransform`（死代码） — `nx = vx as f32 / view_w as f32` | P3 | 真问题（↔ROUND_24 D4-03 持续） |
| D4-03 | `wgpu_thread.rs:300` — 帧末固定 `sleep 400ms`（≈2.5fps），与真人对局节奏目标不符 — `thread::sleep(Duration::from_millis(400))` | P3 | 真问题（↔ROUND_24 D4-07 持续） |
| D4-04 | `asset.rs:292` `Tex::White => unreachable!()` — 复检已被 `:267` 拦截，归 D1-06 主域 | — | 撤回误报（↔ROUND_24 D4-R1） |
| D4-05 | `asset.rs:170` `WINDOW_MS=320` vs 注释 260ms — 纯注释漂移，无功能差异，本轮降级不计真问题 — `const WINDOW_MS: u64 = 320` | — | 撤回误报（降级） |
| D4-06 | `render/gpu.rs:375` `quads.is_empty()` 返 None 记为 cpu_fallback — 复检为合法空场景防御兜底，非误判 — `if quads.is_empty() { return None; }` | — | 撤回误报（降级） |
| D4-07 | `wgpu_thread.rs:121` attach 无 detach 归 D1-10 主域 | — | 跨域重复 |
| D4-08 | `asset.rs:267,292` White 分支归 D1-06 主域 | — | 跨域重复 |
| D4-09 | `jni.rs:604-634` 快照撕裂归 D1-01 主域 | — | 跨域重复 |
| D4-10 | `e2e_touch_check.sh` 坐标特化归 D10 主域 | — | 跨域重复 |

## D6 交付物包管理（3 真 / 3 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `dist/MANIFEST.md:17` — 「64 位 so」基准仍指向 C 参考树 `src_rs/dist/libjunqi_rs.so`，非 Rust 交付 so 路径 — `64 位 so: rev64/forward/src_rs/dist/libjunqi_rs.so` | P2 | 真问题（↔ROUND_24 D6-01 持续） |
| D6-02 | `hash_baseline_consistency_check.py:22-52` — 哈希门禁只核 Rust APK 三处（实算/MANIFEST/INDEX），phase0/1/2 的 md5 从不实算比对 — 全文仅 `APK`/`MANIFEST`/`INDEX` 三路径 | P3 | 真问题（↔ROUND_24 D6-04 持续） |
| D6-03 | `rebuild_rust_apk.sh:74-76` — `cp -f $WS/rev64/dist/spak_res/*` 全量拷贝（含 manifest/脚本/非纹理素材），与 refs 清单 63 张口径分叉 — `cp -f .../spak_res/*` | P3 | 真问题（↔ROUND_24 D6-02 持续） |
| D6-04 | STORE/zipalign/双签链 — 曾疑静默降级：ROUND_05 已修（rm 旧产物+查 rc+后置 compress=0） | — | 撤回误报（↔已修） |
| D6-05 | MANIFEST phase0/1/2 md5 漂移 — 与 D6-02 同族，不重复计真问题 | — | 撤回误报（同族合并） |
| D6-06 | 设备装机 so 与 APK 内 so 哈希 — ROUND_24 已实锤三处一致，本轮无新证据 | — | 撤回误报（无新发现） |
| D6-07 | `build_phases.sh` 资源注入口径归 D6-03 主域 | — | 跨域重复 |
| D6-08 | `INDEX_FORWARD.md:28` 规模数字归 D3-01 主域 | — | 跨域重复 |
| D6-09 | `dist/phase_rs_rust.apk` 设备基准归 D10 主域 | — | 跨域重复 |
| D6-10 | `forward_purity_check.py` 门禁自身归 D8 主域 | — | 跨域重复 |

## D7 翻译忠实度（5 真 / 2 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `gametest.rs:11` — `ai_step` 的 `_me` 参数完全不用（只用 `st.turn`），函数签名暗示「指定方走子」而实际忽略 — `fn ai_step(st, _me: Side, level)` | P3 | 真问题（↔ROUND_24 D7-04 持续） |
| D7-02 | `SPEC_BUSINESS.md:68` — `EV_DEAD` 名级写「子被吃/同归」，但 `state.rs:158` 定义为「撞雷/撞炸弹送死」；同级互杀实际返 `Ev::Eat` — `子被吃/同归` vs `撞雷/撞炸弹送死` | P3 | 真问题（↔ROUND_24 D7-02 持续） |
| D7-03 | `state.rs:17-18` — `Rank::TOP` 与 `RANK_FLAG` 同为 12 的别名，判定「rank 达顶」时语义易混（脏值钳到 12=军旗） — `pub const TOP: Rank = Rank(12);` | P3 | 真问题（↔ROUND_23 D7-05 持续） |
| D7-04 | `rules.rs:618-624` — `winner_from_side` 对 `SIDE_UNKNOWN` 返 `Winner::Red`；当前调用点有 side 守卫不可达，但辅助函数默认值方向错误 — `if s==BLUE {Blue} else {Red}` | P3 | 真问题（↔ROUND_23 D7-08 持续） |
| D7-05 | `tests/ai_pick_decision_check.rs:71-83` — 断言「AI 不选吃未翻暗子」与 `SPEC_HUMAN_PLAY.md:261`（ROUND_22 后「未翻暗子可作目标」）相反，现 PASS 仅因空移距离奖励碰巧胜出 — `c_dark_target_excluded_from_candidates` | P2 | 真问题（↔ROUND_23 D2-N1 持续，假绿） |
| D7-06 | `tests/ai_score_orig_bridge.rs` 评分表交叉门禁 — 本轮逐 case 复核与 `ai.rs::ai_score` 一致，无新分叉 | — | 撤回误报（无新发现） |
| D7-07 | `tests/rule_probe_bridge.rs` 11 case — 复核覆盖 A2/D2/E3-E9/F3/G1，无缺口 | — | 撤回误报（无新发现） |
| D7-08 | `rprobe.rs:172` 注释漂移归 D3-03 主域 | — | 跨域重复 |
| D7-09 | `save.rs:4` 模块头归 D3-02 主域 | — | 跨域重复 |
| D7-10 | `rules.rs:56-60` 工兵滑行语义归 D5-04 主域 | — | 跨域重复 |

## D8 git 卫生与规范（3 真 / 3 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `rev64/tools/install_hooks.sh` 脚本头 — pre-commit 装在本地 `.git/hooks`（不入版本库），新 clone 不手动跑则哈希门禁完全缺席 — 头注「clone 后需 install」 | P3 | 真问题（↔ROUND_24 D8-02 / F-24 持续） |
| D8-02 | `.git/hooks/pre-commit:3-9` — 钩子仅校验三处哈希，不校验 `INDEX_FORWARD.md:28` 测试数/行数，规模漂移无法被拦 — 只调 `hash_baseline_consistency_check.py` | P3 | 真问题（↔ROUND_24 D8-01 持续） |
| D8-03 | `ROUND_ANGLES.md` / `SUBAGENT_INSTRUCTIONS.md` — 两份子代理必读纪律文件为 untracked（`git status ??`），未入库；从不同 clone 启动的审计子代理将缺必读规范 — `?? .../ROUND_ANGLES.md` | P3 | 真问题（NEW，可复现审计卫生缺口） |
| D8-04 | 怀疑工作树含生产代码改动 — 撤回：`git status --short` 仅两条 untracked 文档，src 无改动 | — | 撤回误报（实读工作树） |
| D8-05 | 怀疑哈希基准漂移 — 撤回：MANIFEST/INDEX/APK 三处一致（ROUND_24 实锤），本轮无新证据 | — | 撤回误报（无新发现） |
| D8-06 | 怀疑 pre-commit 未安装 — 撤回：文件存在且可执行（`-rwxr-xr-x`） | — | 撤回误报（实读文件系统） |
| D8-07 | 钩子基准三处归 D6-02 主域 | — | 跨域重复 |
| D8-08 | G6 台账判据归 D2-03 主域 | — | 跨域重复 |
| D8-09 | 文档规模数字归 D3-01 主域 | — | 跨域重复 |
| D8-10 | `forward_purity_check.py:38` 裸 0x 正则判据归 D9 合规域主域（本轮为规则真值视角，不展开） | — | 跨域重复 |

## D9 正向业务对齐（5 真 / 2 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `ui.rs:191-198` — `newgame_confirm` 只置 turn/stage/winner 不重建棋盘，且生产零调用（jni.rs:1188 走 difficulty_select），死代码制造维护歧义 — `pub fn newgame_confirm` 仅测试调用 | P3 | 真问题（↔ROUND_24 D9-01 持续） |
| D9-02 | `save.rs:106-141` — `rewind_to` 还原 cells/turn/mode/counter 但不还原 cfg；复盘重放用当前 cfg 而非开局 cfg → 与实战分叉 — 全文无 `self.cfg_init` | P2 | 真问题（↔FIX_QUEUE F-42 / ROUND_23 D5-01） |
| D9-03 | `ui.rs:183,277` — `difficulty_select`/`restart` 无条件 `st.cfg=[1,1,1,1,1]`，用户在 GameSet 关闭的规则开关被静默重置 — `st.cfg = [1, 1, 1, 1, 1];` | P2 | 真问题（↔ROUND_24 D9-04 持续） |
| D9-04 | `save.rs:512-513` — `stage`/`winner` 独立反序列化，`validate_state:185-187` 的 winner match 为空操作，无 stage×winner 交叉校验；脏档 stage=Play+winner 已决可读（D5-01/02 根因） — `let stage=Stage::from_raw(p(2)?)` | P2 | 真问题（↔ROUND_23 D5-N2 持续） |
| D9-05 | `SPEC_HUMAN_PLAY.md:104-106` — 「敌方棋子能否进入对方行营」仍登记为规格空缺（F-20），实现按业务原文允许进入、待原版实证收敛 — `规格空缺（BUSINESS_RISK_LEDGER P2-5）` | P3 | 真问题（↔FIX_QUEUE F-20 持续） |
| D9-06 | 两人新局沿用旧棋盘 — 撤回：`jni.rs:1188` 走 difficulty_select 重建布局，ROUND_24 D9-R1 已证伪 | — | 撤回误报（↔已证伪） |
| D9-07 | 大本营 cfg4 门未加 revealed — 撤回：`rules.rs:248` 已加，ROUND_24 已修 | — | 撤回误报（↔已修） |
| D9-08 | `ui.rs:218-224` cfg 被悔棋回退归 D1-03 主域 | — | 跨域重复 |
| D9-09 | `rules.rs:56-60` 兵种滑行语义归 D5-04 主域 | — | 跨域重复 |
| D9-10 | `jni.rs:565-574` overtest 钩子归 D10-01 主域 | — | 跨域重复 |

## D10 真机与设备侧（2 真 / 3 撤回 / 3 跨域重复；纯只读分析，未连设备）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `jni.rs:565-574` — `jq.overtest` 钩子直接写 `st.stage=Over; st.winner=Blue`，绕过 `on_draw`/`on_stalemate` 双守卫与复盘收口；设备判据消费的终局态非规则引擎产物 — `st.stage=Over; st.winner=Blue;` | P3 | 真问题（NEW，设备钩子纯度） |
| D10-02 | `rust_all.sh:358` — 真机无属性路线 `rm -f /data/local/tmp/jq_hook_*` 但不清 `jq.<name>_res`；混用模拟器/真机路线时残留非 NONE 值抑制钩子 — `rm -f ...jq_hook_*; am force-stop` | P3 | 真问题（↔ROUND_24 D10-01 持续） |
| D10-03 | 设备 IP 不可达导致本轮判据 FAIL — 撤回：本轮为纯静态审计，未连设备、未跑设备钩子，无设备侧 FAIL 可记 | — | 撤回误报（方法边界） |
| D10-04 | `jq.dumpseq_done` 残留时间戳抑制转储 — 撤回：ROUND_24 D10-R2 已证伪（新 seq≠done 即可触发） | — | 撤回误报（↔已证伪） |
| D10-05 | 真机 Android 17 拒写 jq.* 致 rust_all 必 FAIL — 撤回：F-06 已修 DEV_REAL 无属性截图+tombstone 分流 | — | 撤回误报（↔已修） |
| D10-06 | `rust_all.sh:244-253` 设备 gametest 判据归 D2-02 主域 | — | 跨域重复 |
| D10-07 | `e2e_touch_check.sh` 固定 sleep/坐标特化归 D2-04 主域 | — | 跨域重复 |
| D10-08 | `jq.<name>_res` 钩子标记机制归 D2-05 主域 | — | 跨域重复 |

---

## 核验结论（对主视角「规则引擎真值」的逐项回答）

1. **走子（can_move/move_legal）**：回合/阵营/军旗地雷不可动/大本营冻结/暗棋揭示门/行营安全岛/cfg4 三道门均有 `dst.revealed` 保护（D5-06/D5-07 复检为已修）。**新发现** D5-03（工兵 BFS 容量 64 死代码）、D5-04（兵种滑行吃子语义不对称，需业务核定）。
2. **吃子/炸弹/地雷/军旗结算**：`try_move` 五分支逐行核对。**新发现** D5-01（cfg3=1 扛旗在 winner 已决时返回成功但盘面不变）、D5-02（炸弹撞旗先清格后守卫，脏档丢子）。`moves_since_eat` 撞雷送死不变为规格既定（D5-08 撤回）。
3. **行营**：`is_road_step` 正交+行营斜线统一真值，`camp_to_camp_move_allowed` / `camp_piece_can_leave_and_eat_adjacent` 回归覆盖；敌方进对方行营仍为规格空缺 F-20（D9-05）。
4. **困毙/终局**：`side_stalemated`/`stalemate_after` 优先级（吃旗>和棋>困毙）正确；`ai_enabled` 缺 winner 守卫（D5-05）、`is_stalemate_terminal`Draw 细分把「双方无普通子死局」归为困毙（沿用 ROUND_06~22 持续项，未重复编号）；60 局全和棋判据恒真归 D2-02。
5. **存档↔规则真值**：`rewind_to` 不还原 cfg（D9-02）、stage/winner 无交叉校验（D9-04）为 D5-01/02 脏档根因，二者同源不同层。
6. **数据守恒看门狗**：`inv_check` 已改动作内局部快照（D1-05 撤回），`changed>3` 上限对当前引擎（最多 2 格）冗余但不致假绿（沿用 ROUND_24 D5-R3 撤回结论）。

## Top P0

本轮无 P0（静态审计，无设备实测，无确凿静态证据证明数据丢失/崩溃）。

**优先修复建议（非 P0，按影响面）**：
1. D5-01/D5-02（P2，NEW）：`try_move` 扛旗/炸旗路径在 `on_flag_capture` 早退时不应返回成功且不改盘面——建议让终局函数返回 `bool` 并在 try_move 未生效时统一走普通收口或返回 `Err(MoveError::IllegalTurn)`；同步在 `deserialize_state` 加 stage×winner 交叉校验（D9-04）从源头拒脏档。
2. D9-02/D9-04（P2）：复盘 cfg 快照 + 存档交叉校验，消除重放分叉与脏档继续走子。
3. D7-05（P2）：`tests/ai_pick_decision_check.rs:71-83` 旧断言与 SPEC:261 相反，属假绿，随 ROUND_23 修复收口。

## 方法论沉淀

- **主视角抓「谁读了隐藏/脏状态」横向扫**：ROUND_23 抓 `rank_of(dst)` 读隐藏 rank（已修）；本轮换问「终局函数早退后调用方是否仍声明成功」，抓到 D5-01/D5-02 两个同型分支——判据 = 列出所有 `on_*` 终局函数，逐一问「早退时 try_move 还改不改 cells、返不返 Ok」。
- **复检前轮修复的「第二阶效应」**：D5-06/D5-07/D1-05/D4-04 等 8 条复检确认为已修/已证伪，如实撤回，不把修复残留当新 bug。
- **纪律**：38 真 / 26 撤回 / 36 跨域重复，四类和 = 100；每条含 `文件:行` + ≤60 字证据摘录；10 域全开，未开域 = 0；P0 = 0（静态审计）。工作树未改任何生产文件，未提交，未 cargo build/test，未连设备。

---

候选总数=100，真问题=38/撤回=26/跨域重复=36/未开域=0。
