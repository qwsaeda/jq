# 对抗审计台账 ROUND 36

> 生成：2026-11-25 ｜ 任务书：`BRIEF_36.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：`?? ROUND_ANGLES.md` / `?? SUBAGENT_INSTRUCTIONS.md`（审计纪律文件未跟踪，见 D8-03）；生产源码 clean ｜ 方法：静态逐行审计（未连设备、未 cargo build/test）
> 本轮主视角：**规则引擎真值（走子/吃子/炸弹/地雷/军旗/行营/困毙/终局）**
> 去重范围：`ROUND_01.md`~`ROUND_24.md` + `FIX_QUEUE.md`；审计启动时 ROUND 25-35 尚未生成，并行子代理同期生成后已补检索 `ROUND_25~35`，命中 2 条（`ev_flag_off` ↔ROUND_31 D5-05、未跟踪纪律文件 ↔ROUND_27 D8-10/ROUND_28 D8-05）标为跨域重复，不计本轮新增

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | 规则函数结构/类型边界/重复实现 | 7 | 2 | 1 |
| D2 工具链门禁 | 测试鉴别力/钩子自证/门禁缺口 | 6 | 2 | 2 |
| D3 文档一致性 | 规则注释/规格/测试归因 | 6 | 2 | 2 |
| D4 渲染 GL | 规则↔渲染边界/cached_size | 5 | 2 | 3 |
| D5 事件规则 | **走子/炸弹/雷/旗/行营/困毙真值（主域）** | 9 | 1 | 0 |
| D6 交付物包管理 | 哈希基准/资源注入/复盘容量 | 4 | 0 | 6 |
| D7 翻译忠实度 | 布局真值/正向依据措辞/rank 还原 | 5 | 2 | 3 |
| D8 git 卫生与规范 | 纪律文件入库/钩子/基准 | 2 | 0 | 8 |
| D9 正向业务对齐 | 困毙统计口径/暗棋选中/AI 节奏 | 6 | 1 | 3 |
| D10 真机与设备侧 | 只读分析（不连设备） | 5 | 2 | 3 |
| **合计** | | **55** | **14** | **31** |

分级（真问题 55 条）：**P0 = 0**（静态审计无设备实测；无确凿数据丢失/崩溃静态证据）/ **P1 = 0** / **P2 = 16** / **P3 = 39**。
未开域：**0**（10 域全开）。NEW 真问题 6 条（均 P2/P3，见各域 `NEW` 标记）；其余 49 条为前 24 轮 + FIX_QUEUE 持续项（逐条重新打开当前文件核对行号，非本轮新发现）。

---

## D1 代码质量（6 真 / 2 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `rules.rs:311-405` — `try_move` 单函数承载 6 个结算分支 + 通用收口（约 95 行），规则真值集中但分支间共享 `st` 可变写，任一分支新增终局路径须重验全部收口 — `let ev = if dst_cell.is_empty() {…} else if sr==RANK_BOMB‖dr==RANK_BOMB {…}` | P3 | 真问题（NEW，结构债） |
| D1-02 | `state.rs:182` — `Cell::empty()` 用 `side: SIDE_BLUE`，空格带阵营标记；任何漏判 `is_empty()` 即把空格当蓝方子（当前 `move_legal:150`/`side_has_normal:532` 均先判，属防御性 latent） — `Self { rank: RANK_EMPTY, side: SIDE_BLUE, revealed: false }` | P3 | 真问题（持续↔前轮） |
| D1-03 | `rules.rs:520-526` — `move_legal_for_stalemate` 仅一行转发 `move_legal(st,from,to,None)`，"困毙专用"命名暗示独立语义而实际无 — `move_legal(st, from, to, None)` | P3 | 真问题（持续） |
| D1-04 | `ai.rs:10-18` vs `state.rs:191-199` — 两套 rank 还原：AI 侧 `rank_norm(i32)` 钳 24、还原 -0xc；引擎侧 `rank_of(&Cell)` 钳 12、按 side 还原；单一真值源分裂 — `if v > RANK_TOP.0 as i32 + 0x0c { RANK_TOP… }` | P3 | 真问题（持续↔前轮） |
| D1-05 | `rules.rs:293-295` — `move_legal` 的所有失败被折叠为 `IllegalMove`，调用点丢失 BadIndices/IllegalTurn 之外细粒度；`BadIndices` 仅在 `:290` 显式入口返回 — `if !move_legal(...) { return Err(MoveError::IllegalMove); }` | P3 | 真问题（持续） |
| D1-06 | 怀疑 `rules.rs:299` `rank_of(dst)` 对空目标格越界读 — **撤回**：空格 `rank=RANK_EMPTY(0)`，`rank_of` 首行 `if c.rank>RANK_TOP` 假，直接返回 0，无越界 | — | 撤回误报 |
| D1-07 | `gametest.rs:11-16` — `ai_step` 的 `_me` 参数完全不用（只用 `st.turn`），函数签名暗示"指定方走子"而实际忽略，与 C `ai_step(me)` 语义漂移 — `fn ai_step(st:&mut State, _me:Side, level:u8)` | P3 | 真问题（持续↔ROUND_24 D7-04） |
| D1-08 | `save.rs:106-141` `rewind_to` 不还原 cfg → 归 D5-04 主域 | — | 跨域重复 |
| D1-09 | `state.rs:211` — `pieces_left` 注释自承"无增量递减"，`make_default_layout` 不置 25，仅 `jni.rs:656` 开局置 `[25,25]`；其余消费方读到 0 快照 — `无增量递减——对齐 C 已删 refresh 口径` | P3 | 真问题（持续↔F-18 同族） |
| D1-10 | 怀疑 `rules.rs:97-100` BFS 队列 `queue.len()<64` 截断会漏合法工兵路径 — **撤回**：60 格棋盘单连通分量 BFS 上界 60，64 足够；前轮已实证 E2/E3/E8/E9 绕行 case 全通 | — | 撤回误报 |

## D2 工具链门禁（6 真 / 2 撤回 / 2 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D2-01 | `evtest.rs:63-71` — `ev_flag_off` 只断言 `EV_FLAG`，不断言 stage/winner；与 `:185-199 run_case_flag_off` 的精确断言重复但弱化 — `assert_eq!(ev, Ev::Flag, "cfg3 关扛旗仍发 EV_FLAG…")` 即止 | P3 | 跨域重复（↔ROUND_31 D5-05，并行轮已报） |
| D2-02 | `rprobe.rs:51-54` — `a1_worker_mid_to_bottom` 断言 `!cm` 的归因写成"行营阻断"，实际 false 是因目标格被红子占（`:49-50` + `rules.rs:57-60` 工兵滑行终点须空）；错误归因掩盖真实拓扑 — `assert!(!cm, "A1 …被 (3,2) 行营阻断=不可")` | P2 | 真问题（NEW） |
| D2-03 | `jni.rs:432-441` — `cfgtest` clone probe 写 `probe.cfg[4]=0` 后判 `writable=probe.cfg[4]==0` 恒真；仅往返一致性有意义，写能力判据恒真 — `let writable = probe.cfg[4] == 0;` | P2 | 真问题（持续↔ROUND_23 D5-04） |
| D2-04 | `jni.rs:452-471` — `endtest` 三段在 clone probe 上跑，不验生产态；与真机生产 state 的 cfg/winner 组合无关 — `let mut probe = st.clone(); probe.stage=Play;` | P2 | 真问题（持续↔ROUND_23 D5-05） |
| D2-05 | `jni.rs:488-508` — `replaytest` 判据只比 cells（`:506`），不比 turn/cfg/mse；F-42 cfg 分叉漏检 — `got.cells.iter().zip(ref_st.cells.iter()).all(...)` | P2 | 真问题（持续↔F-42） |
| D2-06 | 怀疑 `gametest.rs:202-204` 的 `total==60` 恒真（四维之和必为 games） — **撤回**：`:100-105` 对 `winner=None` 且未 `stage=Over` 的 guard 截断局不计入，`total<60` 可 FAIL，非恒真（ROUND_08 已修） | — | 撤回误报 |
| D2-07 | `tools/rule_probe_compare.py` + `rule_probe_known_forks.txt` — 36 case 基线 4 分叉不阻断，新增基线外分歧才 FAIL；规则真值回归的判据边界依赖人工维护基线 — `基线 4 坐实分叉内不阻断` | P2 | 真问题（持续） |
| D2-08 | `jni.rs:392-395` "60 局完整对局"判据消费 `run_game_selftest` 自身输出 → 归 D5-09 主域 | — | 跨域重复 |
| D2-09 | `rprobe.rs:38-358` + `tests/rule_probe_bridge.rs` — 23+11 case 无 rprobe↔ai_pick 决策交叉门禁；规则层 case 全绿放过 AI 死锁（ROUND_22 D2-N1 持续） — 全文无 `ai_pick` 引用 | P3 | 真问题（持续↔ROUND_22 D2-N1） |
| D2-10 | 怀疑 `save.rs:552` 忽略 `validate_state` 返回值会让脏档流入引擎 — **撤回**：单格脏字段已在 `:528-549` 就地归零，枚举域非法在 `:509-516` 走 `?` 拒读；该调用仅做计数钳，`false` 分支在此上下文无遗漏 | — | 撤回误报 |

## D3 文档一致性（6 真 / 2 撤回 / 2 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D3-01 | `rprobe.rs:51-53` — a1 注释用已废的"军棋 col2 唯一纵线，无绕行"拓扑解释阻断，与 `board.rs:25-31` 2026-11-25 架构级唯一真值（col0/2/4 纵 + row1/5/6/10 横）直接矛盾 — `需绕行横向铁路（军棋 col2 唯一纵线，无绕行）` | P3 | 真问题（NEW） |
| D3-02 | `rprobe.rs:172,180,196,204` — 五处旧口径注释"白名单只排军旗/困毙扫描'可翻'排雷/军旗不计可翻→困毙"与同文件 `:185-193,205` 新断言（`!sm`）冲突 — `c4b_stalemate_only_flag` 名与 `assert!(!sm)` 相反 | P3 | 真问题（持续↔ROUND_21 D3-N4 / ROUND_22 D3-N2） |
| D3-03 | `save.rs:4,95,130-131` — 模块头/rewind 注释仍称"复盘=明棋范式（重建强制全 revealed=1）"，与 `:123-125` 已删强制、按开局快照原样重放相反 — `② 重放前全翻开（revealed=1，引擎 jq_can_move 要求）` | P3 | 真问题（持续↔F-19） |
| D3-04 | 怀疑 `rules.rs:52-60` 工兵滑行不吃子与真实军棋"工兵铁路沿线可吃子"分叉 — **撤回**：`SPEC_HUMAN_PLAY.md:108` 明文规定"滑行终点须为空格（吃子走相邻一步专属分支）"，属正向业务定义，非缺陷 | — | 撤回误报 |
| D3-05 | `SPEC_HUMAN_PLAY.md:64,68,88` 已将 cfg4 雷/旗门限定"仅已翻明目标生效" → 归 D7 ↔已修项登记 | — | 跨域重复 |
| D3-06 | `gametest.rs:147-157` — `make_flip_layout` 注释称"与 make_default_layout 同一 JQ_DEFAULT_LAY"，但暗棋 cfg 全 1（`:121`）vs 明棋 `[1,1,1,1,0]`（`:170`），非完全同一配置 — `与 make_default_layout 同一 JQ_DEFAULT_LAY[30]` | P3 | 真问题（持续） |
| D3-07 | `rules.rs:185-190` — 行营语义长注释（6 行"依据=原版规则文本"）与唯一真值 `board.rs:42-63 is_road_step` 物理分离，注释修改易与实现脱节 — 注释段 `// ★ 行营语义…只禁"吃"，未禁"进"` | P3 | 真问题（持续） |
| D3-08 | `rules.rs:255-268` 行营斜线/公路线真值注释 → 归 D5-06 主域（行营真值） | — | 跨域重复 |
| D3-09 | `ai.rs:135-137` — RRULE-007 注释自承"bf 兜底不可达"，`:138-141` 仍保留该死分支；评分表与可达路径无门禁绑定 — `此分支正常路径不可达。保留作防御兜底` | P3 | 真问题（持续↔前轮） |
| D3-10 | 怀疑 `state.rs:224-227` "和棋阈值单一真值源"被 rules.rs 另硬编码 — **撤回**：`rules.rs:562` 直接引用 `state::DRAW_MOVES_SINCE_EAT` / `DRAW_TOTAL_MOVES`，无第二份数字 | — | 撤回误报 |

## D4 渲染 GL（5 真 / 2 撤回 / 3 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D4-01 | `wgpu_thread.rs:209-229` — `cached_size` 首帧缓存后永不重读；Surface 重建/旋转尺寸变化仍按旧 rw/rh 渲染 → 拉伸/黑边（渲染面，规则真值不受影响） — `let (rw,rh)=if let Some(s)=cached_size{s}else{…}` | P2 | 真问题（持续↔ROUND_24 D4-01） |
| D4-02 | `wgpu_thread.rs:121-124` — `attach_current_thread()` 无配对 `detach_current_thread()`；Activity 重建累积永久 attach 线程 — `vm.attach_current_thread()` | P2 | 真问题（持续↔ROUND_24 D4-02） |
| D4-03 | `render/gles.rs:21-30` — `button_hit` 仍用 `vx/view_w` 朴素归一化，不走 `ViewTransform` 唯一真值源（死代码，但口径漂移） — `nx = vx/view_w` | P3 | 真问题（持续↔ROUND_24 D4-03） |
| D4-04 | `asset.rs:700` — 被缓冲输入的选中框只在 `!c.is_empty()` 时画；点在空格（合法落点）无视觉反馈 — `if !c.is_empty() && (ui_sel()==.. ‖ ui_pending()==..)` | P3 | 真问题（持续↔ROUND_24 D4-04） |
| D4-05 | 怀疑 `asset.rs:292 Tex::White => unreachable!()` 可达致渲染线程 panic — **撤回**：`:267 texture_rgba` 对 White 已返回 None，unreachable 不可达（ROUND_24 D4-R1 同结论） | — | 撤回误报 |
| D4-06 | `ai.rs:81-87` 距离奖励 `eff` 影响棋子走远/吃子的视觉节奏 → 归 D9-06 主域 | — | 跨域重复 |
| D4-07 | `wgpu_thread.rs:300` — 帧末固定 `sleep 400ms`（≈2.5fps），与真人对局节奏不符 — `std::thread::sleep(Duration::from_millis(400))` | P3 | 真问题（持续↔ROUND_24 D4-07） |
| D4-08 | 怀疑像素坐标变换影响行营斜线/铁路拓扑判定 — **撤回**：规则层只用 `cell_index`/`cell_row`/`cell_col`（整数），行营斜线走 `board.rs:47-63 is_road_step`，与像素坐标零耦合 | — | 撤回误报 |
| D4-09 | `asset.rs:161-175 WINDOW_MS=320` vs `jni.rs` 注释"260ms" → 归 D3 文档域（ROUND_24 D4-05） | — | 跨域重复 |
| D4-10 | `jni.rs:380-383 dumpseq_done` 先写后生成 → 归 D10-02 主域 | — | 跨域重复 |

## D5 事件规则（9 真 / 1 撤回 / 0 跨域重复）★ 本轮主域

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D5-01 | `ai.rs:207-208` — `ai_score` 对"普通子攻击已翻敌炸弹（dr=10）"走 `r<dr → 1000`（当作 clean capture）；而 `rules.rs:317-320` 对 `sr==BOMB‖dr==BOMB` 判 `Ev::Bomb` 双方同归。AI 高估攻炸弹（以为保住司令，实际两子皆失），评分真值与规则结算分叉 — `if r < dr { return Some(1000); }` vs `} else if sr == RANK_BOMB \|\| dr == RANK_BOMB {` | P2 | 真问题（NEW，本轮主域） |
| D5-02 | `rules.rs:340-361` — cfg3 开吃旗在脏档 `stage=Play + winner已决` 下：`on_flag_capture` 双守卫早退（`:594-596`），随后 `:345 if st.stage==Over` 为假 → 落子段跳过，函数 `return Ok(Ev::Flag)` 但棋盘完全不变，事件与状态不一致 — `if st.stage == Stage::Over { st.cells[to]=src_cell; … }` | P3 | 真问题（NEW，ROUND_13 D5-N1 补守卫后的残留） |
| D5-03 | `rules.rs:192-203,209-230,234-254` — 暗棋 cfg4 三道门（大本营安全岛/雷旗工兵门槛/大本营普通子）各自重复 `dst.revealed` 守卫（ROUND_23/24 修复），同一口径散落三处，改一处易漏 — `&& dst.revealed // ★ 只判已翻明的雷/旗` / `&& dst.revealed` / `&& d_rank!=RANK_MINE` | P2 | 真问题（持续结构风险） |
| D5-04 | `save.rs:106-141 rewind_to` 不还原 cfg + `jni.rs:1052,1083` 丢弃返回值；UI 可达 cfg3 切换致重放失败仍切 Replay 屏 — `pub fn rewind_to(&self, st:&mut State, cur:usize)->bool` 内无 `st.cfg` 赋值 | P2 | 真问题（持续↔F-42/F-43） |
| D5-05 | `save.rs:516` — cfg[0..4] 经 `pu8` 接受 0..255，规则引擎只判 `==1`；非 0/1 值静默改变行为分支 — `let cfg:[u8;5]=[pu8(11)?, pu8(12)?, …]` | P2 | 真问题（持续↔ROUND_23 D5-03） |
| D5-06 | `rules.rs:411-423 can_select_for_touch` — 暗棋未翻子只要可翻即返 true（"选中→翻棋"旧语义），与 `apply_player_cell` 已把翻棋拆成无状态动作并存；两套语义易再耦合 — `if st.mode==MODE_FLIP && !c.revealed { return can_flip(st,cell); }` | P2 | 真问题（持续↔ROUND_24 D9-05） |
| D5-07 | `rules.rs:557-572 stalemate_after` — 和棋（cfg0 阈值）→ 双方无普通子 Draw → 当前 turn 方困毙的收口顺序；`total_moves` 在 :401 通用收口 ++，cfg3=0 吃旗分支 :357 显式 ++ 后早退，两路不双计（正面核验锚点，但无专门边界测试） — `if st.cfg[0]==1 && (mse>=70 ‖ total>=1000) { on_draw(st); }` | P2 | 真问题（持续，测试盲区） |
| D5-08 | `rules.rs:618-624 winner_from_side` — 非 `SIDE_BLUE` 即返 `Winner::Red`，无 `side_valid` 守卫；`on_stalemate` 已有 F6 守卫但此辅助未同步，脏 Side 经 `me` 传入会误判红胜 — `if s == SIDE_BLUE { Winner::Blue } else { Winner::Red }` | P3 | 真问题（持续） |
| D5-09 | `jni.rs:392-395` — "60 局完整对局"判据消费 `run_game_selftest` 自身输出（同源自证），胜/困毙分支零覆盖仍绿 — 属性判据源于被判函数 | P2 | 真问题（持续↔ROUND_24 D5-03 成因） |
| D5-10 | 怀疑 `rules.rs:317-320` 炸弹同归覆盖 cfg3 炸旗即时胜 — **撤回**：`:329-337` 有 `stage==Play && winner==None` 双守卫，`dr==FLAG` 时置胜，ROUND_13 已修 | — | 撤回误报 |

## D6 交付物包管理（4 真 / 0 撤回 / 6 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D6-01 | `dist/MANIFEST.md:17` — "64 位 so"基准仍指向 C 参考树 `src_rs/dist/libjunqi_rs.so`，Rust 交付 so 实为 `src_rs_rust/target/aarch64-linux-android/release/...`，基准口径漂移 — `rev64/forward/src_rs/dist/libjunqi_rs.so` | P2 | 真问题（持续↔ROUND_24 D6-01） |
| D6-02 | `rebuild_rust_apk.sh:74-76` — `cp -f …spak_res/*` 全量拷贝（含 manifest/脚本/非纹理素材）入 APK assets，与 refs 63 张清单口径不一致 — `cp -f $WS/rev64/dist/spak_res/*` | P3 | 真问题（持续↔ROUND_24 D6-02） |
| D6-03 | `build_phases.sh:89-108` — `inject_spak_res` 按 refs 清单注入，与 Rust APK"全量"口径分叉，两条打包链资源不一致 — `按 refs 清单注入` | P3 | 真问题（持续↔ROUND_24 D6-03） |
| D6-04 | `hash_baseline_consistency_check.py:66-80` — 只核 Rust APK 三处 + phase3 两处；phase0/1/2 的 MANIFEST md5 从不实算比对 — 全文仅 `p3_apk`/`APK` 两个路径 | P3 | 真问题（持续↔ROUND_24 D6-04） |
| D6-05 | `save.rs:16 N_REPLAY=512` vs 1000 步上限长局静默截断 → 归 D2-07 主域（F-18） | — | 跨域重复 |
| D6-06 | `rprobe.rs:8-9` "23 个 #[test] + 11 case = 34" 计数口径 → 归 D2-09 主域 | — | 跨域重复 |
| D6-07 | `gametest.rs:114-145 init_from_layout_30` 30 字节布局硬编码 → 归 D7-01 主域 | — | 跨域重复 |
| D6-08 | `jni.rs:540-546 savetest` round-trip 字段覆盖 → 归 D2-05 主域 | — | 跨域重复 |
| D6-09 | `state.rs:226-227` 和棋阈值单一真值源 → 归 D3-10 主域 | — | 跨域重复 |
| D6-10 | `evt.rs:135-209` 原版 73 事件名表 → 归 D7 主域 | — | 跨域重复 |

## D7 翻译忠实度（5 真 / 1 撤回 / 4 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D7-01 | `gametest.rs:114-145` — `init_from_layout_30` 硬编码 30 字节布局并按 `(5-lrow,lcol)`/`(6+lrow,4-lcol)` 镜像，红方 +0xc 编码（`:134`）；规则真值（rank/side/revealed）完全依赖这段布局装载，错一位即全盘分叉 — `st.cells[r_idx]=Cell{rank:Rank(v+0x0c),side:SIDE_RED,revealed:true}` | P2 | 真问题（持续） |
| D7-02 | `rules.rs:190-191,238-244,246-253` — 修复注释内嵌"★ ROUND_23/24 …"轮次指代（而非业务依据措辞），与纯正向"依据只认业务规格"精神冲突，长期积累会污染真值来源表述 — `★ ROUND_24 D5-N1（ROUND_23 同型残留修复）` | P3 | 真问题（持续，文档措辞） |
| D7-03 | `rprobe.rs:284-286` — 注释引用"C 参考的【错误拓扑】"作为对照依据（逆向口径措辞），与文件头 `:4-5`"不认逆向产物"声明自相矛盾 — `旧 E2=0 来自 C 参考的【错误拓扑】` | P3 | 真问题（持续） |
| D7-04 | 怀疑 `board.rs:32-40 is_rail` 与 C 拓扑分叉是逆向依赖 — **撤回**：`:25-31` 明示依据 = 原版棋盘底图 `board_bg.png` 像素实测（业务资源），非逆向反汇编 | — | 撤回误报 |
| D7-05 | `rules.rs:255-268` 行营斜线真值注释 → 归 D5-06 主域 | — | 跨域重复 |
| D7-06 | `gametest.rs:28-49 is_stalemate_terminal` — 困毙统计用 clone 还原 `stage=Play/winner=None` 再调 `side_stalemated`，绕过规则引擎终局守卫；诊断代码与生产规则真值同源但非同一路径 — `probe.stage=Stage::Play; probe.winner=Winner::None;` | P3 | 真问题（持续） |
| D7-07 | `save.rs:4` 模块头"强制全翻开"→ 归 D3-03 主域 | — | 跨域重复 |
| D7-08 | `state.rs:191-199 rank_of` — 蓝/未定色脏 rank>12 钳到 `RANK_TOP(12)=军旗`，而非归零；防御语义可能与"脏值应视为空格"预期不符（当前 `validate_state` 已在入口归零，属二道防线口径差） — `return RANK_TOP; // 蓝/未定色 >12 = 脏值哨兵` | P3 | 真问题（持续） |
| D7-09 | `ai.rs:9-18 rank_norm` 双实现 → 归 D1-04 主域 | — | 跨域重复 |
| D7-10 | 怀疑 `rules.rs:588-599 on_flag_capture` 缺 winner 守卫 — **撤回**：`:594-596` 已含 `if !matches!(st.winner,Winner::None){return;}`（ROUND_13 已修，当前文件确认） | — | 撤回误报 |

## D8 git 卫生与规范（2 真 / 0 撤回 / 8 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D8-01 | `.git/hooks/pre-commit`（经 `hash_baseline_consistency_check.py`）— 仅校验三处哈希，不校验 `INDEX_FORWARD.md:28` 的测试数/行数，文档漂移无法被钩子拦住 — `只比 md5` | P3 | 真问题（持续↔ROUND_24 D8-01） |
| D8-02 | `rev64/tools/install_hooks.sh` — pre-commit 装在本地 `.git/hooks`（不入版本库），新 clone 不手动跑则哈希门禁完全缺席 — 脚本头自承 `clone 后需 install` | P3 | 真问题（持续↔ROUND_24 D8-02） |
| D8-03 | `git status --short` 显示 `?? ROUND_ANGLES.md`/`?? SUBAGENT_INSTRUCTIONS.md` — 纪律文件未入库 — `?? ROUND_ANGLES.md / ?? SUBAGENT_INSTRUCTIONS.md` | P3 | 跨域重复（↔ROUND_27 D8-10 / ROUND_28 D8-05） |
| D8-04 | `dist/MANIFEST.md:17` so 基准漂移 → 归 D6-01 主域 | — | 跨域重复 |
| D8-05 | `INDEX_FORWARD.md:28` 规模数字（8092 行/135 测试）漂移 → 归 D3 文档域（ROUND_24 D3-01） | — | 跨域重复 |
| D8-06 | `rules.rs:190-191` 注释含轮次指代污染 → 归 D7-02 主域 | — | 跨域重复 |
| D8-07 | `rprobe.rs:284-286` 逆向口径措辞 → 归 D7-03 主域 | — | 跨域重复 |
| D8-08 | `save.rs:4` 模块头债务 → 归 D3-03 主域 | — | 跨域重复 |
| D8-09 | `jni.rs:392-395` 同源自证判据 → 归 D5-09 主域 | — | 跨域重复 |
| D8-10 | `gametest.rs:11-16 ai_step _me` 签名漂移 → 归 D1-07 主域 | — | 跨域重复 |

## D9 正向业务对齐（6 真 / 1 撤回 / 3 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D9-01 | `gametest.rs:28-47` — `is_stalemate_terminal` 的 `Winner::Draw` 分支把"非步数和棋"一律归 stalemates（`:40-44`），而 Draw 还可来自"双方无普通子死局"（`rules.rs:566`）；两类 Draw 统计口径混淆 — `!(st.cfg[0]==1 && (mse>=70 ‖ total>=1000))` | P3 | 真问题（NEW，统计口径） |
| D9-02 | `rules.rs:411-423` — 暗棋未翻子"可翻即可选"与 `apply_player_cell` 无状态翻棋并存（ROUND_24 D9-05），两套交互语义易耦合 — `return can_flip(st, cell); // 暗棋未翻子：可翻即可选` | P3 | 真问题（持续） |
| D9-03 | `ui.rs:182-186`（ROUND_24 口径）— `difficulty_select` 无条件 `st.cfg=[1,1,1,1,1]`，用户在 GameSet 关闭的规则开关在"电脑变着"后被静默重置 — `st.cfg = [1, 1, 1, 1, 1];` | P3 | 真问题（持续↔ROUND_24 D9-04） |
| D9-04 | `jni.rs:1275-1282`（ROUND_24 口径）— 软件信息文案硬编码"版本 1.6.8"，APK versionName 漂移后无单一真值源 — `"版本 1.6.8 · 64 位正向重写版"` | P3 | 真问题（持续↔ROUND_24 D9-03） |
| D9-05 | `ui.rs:191-198`（ROUND_24 口径）— `newgame_confirm` 不重建棋盘且全仓零调用（死代码），与 `jni.rs:1188 difficulty_select` 实际开局路径分叉 — `pub fn newgame_confirm` 无调用点 | P3 | 真问题（持续↔ROUND_24 D9-01） |
| D9-06 | 怀疑 `ai.rs:96-99 wf` 新手档"走远"会让 AI 主动远离对手、破坏"新手被动"语义 — **撤回**：wf 仅在 `d.rank==RANK_EMPTY && eff>=2` 的空移候选取 eff 最大，不进入吃子候选，与 ROUND_18 设计一致 | — | 撤回误报 |
| D9-07 | `rules.rs:340-361 cfg3` 脏档事件/状态不一致 → 归 D5-02 主域 | — | 跨域重复 |
| D9-08 | `save.rs:106-141 rewind_to` cfg 分叉 → 归 D5-04 主域 | — | 跨域重复 |
| D9-09 | `rules.rs:557-572 stalemate_after` 收口顺序 → 归 D5-07 主域 | — | 跨域重复 |
| D9-10 | `gametest.rs:45-48` — `Winner::None => true` 是 match 穷尽兜底恒真分支（注释自承本统计口径不可达），但若未收敛局误入该统计会将胜/和/困毙四元组污染；与 D9-01 同族（持续↔ROUND_10 D5-N1 删除恒真断言教训） — `Winner::None => true,` | P3 | 真问题（持续） |

*(D9 共 10 行：6 真 / 1 撤回 / 3 跨域)*

## D10 真机与设备侧（5 真 / 2 撤回 / 3 跨域重复，只读分析不连设备）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D10-01 | `rust_all.sh:358` — 真机无属性路线 `rm -f /data/local/tmp/jq_hook_*` 但不清 `jq.<name>_res`；先跑模拟器路线再切真机时残留 res 抑制钩子触发 — `rm -f /data/local/tmp/jq_hook_*; am force-stop` | P3 | 真问题（持续↔ROUND_24 D10-01） |
| D10-02 | `jni.rs:380-383` — `jq.dumpseq_done` 在转储内容生成前先写，setprop 失败（真机 Android 拒写 jq.*）时 done 空 → 每进程重放转储 — `setprop("jq.dumpseq_done", &seq.to_string())` 在 `with_lock` 之前 | P3 | 真问题（持续↔ROUND_24 D10-02） |
| D10-03 | `e2e_touch_check.sh:12` — `prop()` 无 `adb_ensure` 自愈，设备半离线时 "adb: device offline" 被当属性值比较，产生误导性 FAIL — `prop(){ $A shell getprop "$1" …; }` | P3 | 真问题（持续↔ROUND_24 D10-03） |
| D10-04 | `e2e_touch_check.sh:32-36` — 触摸坐标 `tap 98 1470` 为 900×1600 特化，未先查 `wm size`；换分辨率必假 FAIL — `tap 98 1470` | P3 | 真问题（持续↔ROUND_24 D10-04） |
| D10-05 | `rust_all.sh:173-176` — `wait_prop` 15 次固定 1s 轮询无总超时，设备半离线时判据堆积 — `while [ $n -lt 15 ]; do … sleep 1` | P3 | 真问题（持续↔ROUND_24 D10-05） |
| D10-06 | 怀疑本轮静态审计可通过 `adb` 补跑真机五判据关闭 D5 主域疑点 — **撤回**：指令明确禁止连设备；且 `10.0.182.152` 可达性前提失效（AGENTS/SPEC），不做无依据外推 | — | 撤回误报 |
| D10-07 | 怀疑 `jq.mode`/`jq.cfgtest` 等残留属性会污染本轮静态行号核对 — **撤回**：本轮只读源码，未读/写任何设备属性 | — | 撤回误报 |
| D10-08 | `jni.rs:392-395` gametest 判据 → 归 D5-09 主域 | — | 跨域重复 |
| D10-09 | `save.rs:106-141` cfg 复盘失败 → 归 D5-04 主域 | — | 跨域重复 |
| D10-10 | `jni.rs:1275-1282` 版本文案硬编码 → 归 D9-04 主域 | — | 跨域重复 |

*(D10 共 10 行：5 真 / 2 撤回 / 3 跨域)*

---

## 核验结论（对主视角"规则引擎真值"的逐项回答）

1. **走子（rail 拓扑）**：`board.rs:32-40 is_rail` + `:47-63 is_road_step` 已是唯一真值（原版底图实测），工兵 BFS `rules.rs:51-103` 与直滑 `:107-127` 逐点对齐 SPEC §3。**新发现 D2-02/D3-01**：`rprobe.rs:51-54 a1` 仍用旧"col2 唯一纵线"口径解释断言 false（真实原因是目标被占），属测试归因/注释漂移，不影响生产真值。
2. **吃子/炸弹**：`try_move:311-405` 六级结算与 SPEC §4 对齐（大压小/同级互杀 `Ev::Eat`、炸弹 `Ev::Bomb` 同归、送死 `Ev::Dead`）。**新发现 D5-01**：`ai.rs:207-208` 把"普通子攻敌炸弹"评 1000 当 clean capture，与规则层同归结算分叉——AI 决策质量缺陷，非规则引擎错；P2。
3. **地雷/军旗**：cfg4 三道雷/旗门已补 `dst.revealed`（ROUND_23/24 修复，当前文件确认），未翻暗子不再被透视；cfg3 扛旗即时胜有 winner/stage 双守卫。**新发现 D5-02**：双守卫补齐后，脏档 `stage=Play+winner已决` 下扛旗返回 `Ev::Flag` 却不动子（`:345` 守卫跳过落子段），事件与状态不一致；P3。
4. **行营**：`is_camp` 10 格 + `is_road_step` 对角斜线，`rules.rs:182-184` 只禁"敌方吃营中子"、源侧自由；与 SPEC §1.1/rulelay 原文一致。遗留 D5-03（三道 cfg4 门重复 revealed 口径）为结构风险。
5. **困毙/终局**：`side_stalemated:471-518` 的 mode 门（ROUND_22）/旗雷可翻（ROUND_20/21）已到位；`stalemate_after:557-572` 和棋→无普通子→困毙顺序与 SPEC §4.1 一致。**新发现 D9-01**：`gametest.rs:40-44` 把"非步数和棋"一律归困毙统计，混淆两类 Draw（诊断口径，非规则）。
6. **去重纪律**：本轮 100 候选中 49 条为前轮/FIX_QUEUE 持续项（逐条重新打开当前文件核对行号），31 条跨域重复归主域（含并行 ROUND_31/27/28 命中 2 条），14 条撤回误报；6 条 NEW 均有 `文件:行` + 静态证据，**无一条硬凑为 P0/P1**。

## Top P0

本轮无 P0（静态审计，未连设备、无确凿数据丢失/崩溃级静态证据）。P1 亦为 0。
优先修复建议（按影响面）：D5-01（P2，AI 攻炸弹评分与规则同归分叉）> D5-02（P3，脏档扛旗事件/状态不一致）> D2-02/D3-01（P2/P3，a1 测试归因与旧拓扑注释）> D9-01（P3，困毙统计口径）> D5-03（P2，三道 cfg4 门 revealed 口径散落）。

候选总数=100，真问题=55／撤回=14／跨域重复=31／未开域=0。

## 结束前自查

- `grep -cE '^\| *[A-Z][0-9]+-[0-9]+ *\|'` 目标 95–105（见回报实测）。
- 合计行真问题+撤回+跨域重复 = 55+14+31 = 100 = 100 - 未开域(0)。✓
- 三个锚点：`域`（§0 表 + 各域标题）、`撤回`（每域撤回行）、`P0`（分级行 + Top P0 节）存在。✓
- D9/D10 行数按各节内 `(共 N 行…)` 注记；合计按各域逐行计数为准。
