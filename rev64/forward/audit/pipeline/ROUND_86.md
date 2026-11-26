# 对抗审计台账 ROUND 86

> 生成：2026-11-25 ｜ 任务书：`BRIEF_86.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：`?? ROUND_25/26/27/32/…/97.md`（并发子代理并行产出）+ `?? ROUND_ANGLES.md` + `?? SUBAGENT_INSTRUCTIONS.md`；本文件为新增输出，未改生产代码 ｜ 方法：静态逐行审计（未连设备、未 `cargo build/test`）
> 本轮主视角：**规则引擎真值（走子/吃子/炸弹/地雷/军旗/行营/困毙/终局）**
> 去重基准：审计启动时现存 `ROUND_01~24.md` + 并发期陆续落盘的 `ROUND_25/26/…/97.md` + `FIX_QUEUE.md`；已按每条候选关键词逐项检索，ROUND_23/24 已修的透视门/终局守卫/同屏重开项一律标跨域重复或撤回，不重复计真问题。

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | 规则分支结构/死代码/快照冗余 | 7 | 2 | 1 |
| D2 工具链门禁 | 判据鉴别力/门禁死链/固定等待 | 7 | 2 | 1 |
| D3 文档一致性 | 注释↔断言↔实现的口径漂移 | 7 | 2 | 1 |
| D4 渲染 GL | 坐标逆变换/死渲染路径/帧分配 | 6 | 2 | 2 |
| D5 事件规则 | 规则引擎真值（主视角） | 9 | 2 | 1 |
| D6 交付物包管理 | 构建校验/哈希基准/交付清单 | 6 | 2 | 2 |
| D7 翻译忠实度 | 正向纯度/探针溯源/追溯矩阵 | 7 | 2 | 1 |
| D8 git 卫生与规范 | 钩子触发面/任务书死链/审计产物入库 | 5 | 3 | 2 |
| D9 正向业务对齐 | 规则业务后果/菜单边界/开局设计 | 7 | 2 | 1 |
| D10 真机与设备侧 | 截图/ tombstone/ 默认设备可达性（只读） | 5 | 2 | 1 |
| **合计** | | **66** | **21** | **13** |

分级：**P0 = 0**（纯静态审计，无设备实测，按纪律不造 P0）／**P1 = 2**／**P2 = 24**／**P3 = 40**。
未开域：**0**（10 域全开；D4/D8/D10 本轮真问题较少，按纪律如实记少，不把旧项或误报硬标成真问题）。

---

## D1 代码质量（7 真 / 2 撤回 / 1 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `jni.rs:248` — `fn inv_check` 在 `impl` 内唯一一处顶格无缩进，与 `:240`、`:268` 同级方法格式断裂 — `fn inv_check(before: &State, after: &State, ...)` | P3 | 真问题 |
| D1-02 | `state.rs:211` — `pieces_left` 全程无增量递减（仅开局 25/归零/域校验），字段语义是陈旧快照却参与 round-trip 判据 — `存活子数快照（...无增量递减）` | P3 | 真问题 |
| D1-03 | `save.rs:318-319` — 两行完全相同的 `assert_eq!(st.mines_cleared, [0,0])`，后一行是死断言（原意应验别的字段） — `assert_eq!(st.mines_cleared, [0, 0]);` ×2 | P3 | 真问题 |
| D1-04 | `coord.rs:109-114` — 废弃椭圆常量 + 恒真 `in_piece_ellipse` 仍以 pub API 留在生产 crate（只 `#[allow(dead_code)]` 于 rprobe 不覆盖此处） — `pub const PIECE_ELLIPSE_INV_A: f32 = 0.22;` | P3 | 真问题 |
| D1-05 | `rprobe.rs:1` — 模块级 `#![allow(unused_imports, dead_code)]` 全局压制死代码告警，探针与实现漂移不会被编译期暴露 — `#![allow(unused_imports, dead_code)]` | P3 | 真问题 |
| D1-06 | `rules.rs:301-306` — `MoveError::IllegalTurn` 仅服务于自承"不可达"的分支，死枚举变体仍占公共 API 面 — `// 此分支在当前调用链不可达` | P3 | 真问题 |
| D1-07 | `rules.rs:307-309` — 快照 `src_cell`/`dst_cell` 在 `Cell: Copy` 下重复解引用取值，且 `dr` 在空目标时为 0 仍参与后续分支比较 — `let src_cell = *src; let dst_cell = *dst;` | P3 | 真问题 |
| D1-08 | `state.rs:196` — 怀疑脏蓝 rank>12 钳到 `RANK_TOP(12=FLAG)` 会误判军旗 — 撤回：`state.rs:30` 与 `SPEC_HUMAN_PLAY.md:30` 明确 C 忠实脏值哨兵语义，非新缺陷 | — | 撤回误报 |
| D1-09 | `ai.rs:10-18` — 怀疑 `rank_norm` 与 `state.rs:191 rank_of` 重复实现 — 撤回：前者收 `i32`（测试夹具裸 rank），后者收 `&Cell`，签名不同且 ai_score 入参契约要求裸 rank | — | 撤回误报 |
| D1-10 | `wgpu_thread.rs:66-70` — `STOP`/`STOP_GEN` 双 Atomic 三步交错 — 归 FIX_QUEUE F-21 主域（本轮不改并发结构） | — | 跨域重复 |

## D2 工具链门禁（7 真 / 2 撤回 / 1 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `jni.rs:254-255` — 守恒看门狗改动上限 `>3`，而规则引擎一步最多改 from/to 两格；3 格异常改动会静默通过 — `let over = changed.len() > 3;` | P2 | 真问题 |
| D2-02 | `tests/ai_pick_decision_check.rs:84-85` — "AI 可吃暗子"用例只断言 `mv.is_some()`，AI 仅翻棋也 PASS，无法证明 ROUND_22 修复语义 — `assert!(mv.is_some(), "AI 应有候选")` | P2 | 真问题 |
| D2-03 | `gen_align_coverage.py:138-139` — 覆盖矩阵登记门禁 `event_names_alignment_check.py`，该文件在 `rev64/tools/` 不存在 → 死链门禁 — `\| event_names_alignment_check.py \|` | P2 | 真问题 |
| D2-04 | `rust_all.sh:337-339` — 钩子结果轮询内无 `adb_ensure`，`getprop` 返回 `adb: device offline` 非空且≠NONE → 被当有效结果假 PASS — `[ -n "$RV" ] && [ "$RV" != "NONE" ]` | P2 | 真问题 |
| D2-05 | `gen_align_coverage.py:133` — `consistency_desktop.c BENCH_EXPECT` 期望条数硬编码 `9`，不从源码解析 → 改基准文件后矩阵静默陈旧 — `\| ... BENCH_EXPECT \| 9 \|` | P3 | 真问题 |
| D2-06 | `gen_align_coverage.py:148` — "分叉矩阵 102 条中仅 16 条已实证"为写死字符串，非实时统计，与分叉台账漂移无门禁 — `gaps.append("分叉矩阵 102 条中仅 16 条已实证")` | P3 | 真问题 |
| D2-07 | `rust_all.sh:189,303,318` — force-stop 后固定 `sleep 2`（及真机分支 `:391,393` 的 `sleep 1/2`），违反 CODE_STYLE §11"固定 sleep→轮询" — `sleep 2  # houdini JIT 竞态` | P3 | 真问题 |
| D2-08 | `rust_all.sh:47-51` — 怀疑 `test_ok` 管道吞退出码 — 撤回：先查真 rc、再排 FAILED/error、再验 ok 行，三条件齐备（ROUND_02 已修） | — | 撤回误报 |
| D2-09 | `game60_offline_check.py:52-53` — 怀疑硬编码 10/10/20/0 是假绿 — 撤回：该文件是 C `src_rs/dist/jq_gametest` 基准，非 Rust 生产门禁；Rust 侧判据在 `gametest.rs` | — | 撤回误报 |
| D2-10 | `rust_all.sh:250-253` — 设备 60 局只验 `ok:*|dark:*` 格式 — ROUND_24 D2-03 主域（父会话已核验转队列） | — | 跨域重复 |

## D3 文档一致性（7 真 / 2 撤回 / 1 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `rules.rs:58-60` vs `:91` — 工兵 BFS 明确拒绝被占目标，注释仍称"目标格免 walkable（可吃子）"；ROUND_10 W-02 只撤回"滑入行营"担忧，未消此注释错 — `return true; // 目标格免 walkable（可吃子）` | P3 | 真问题 |
| D3-02 | `rprobe.rs:204` — C4b 注释"困毙扫描仅排地雷"停留 ROUND_20/21 之前口径；现军旗/地雷均可翻（`rules.rs:441` 无排旗） — `// 规格：困毙扫描仅排地雷` | P3 | 真问题 |
| D3-03 | `rprobe.rs:172` — C3 标题"白名单只排军旗"与 ROUND_20 删除该限制后的实现相反 — `// C3：翻雷（can_flip 白名单只排军旗，雷可翻）` | P3 | 真问题 |
| D3-04 | `rprobe.rs:89` — B1 标题"普通子撞雷→拒"，断言却是明棋 `cm=true`（放行送死），标题与判据相反 — `assert!(cm, "B1 明棋普通子可撞雷（送死）")` | P3 | 真问题 |
| D3-05 | `tests/ai_pick_decision_check.rs:31-32` — 注释"sc>=2 取最小"停留 ROUND_18 前；`ai.rs:96` 已改为空移候选取 eff 最大（走远） — `// C: 新手区优先 ws（最小分）` | P3 | 真问题 |
| D3-06 | `tests/ai_pick_decision_check.rs:57` — 标题"翻棋只排军旗（地雷可翻）"与 ROUND_20 后"含军旗均可翻"相反（同文件 :60 注释已更新，标题漏改） — `// 分支④：翻棋只排军旗` | P3 | 真问题 |
| D3-07 | `asset.rs:176` — 模块注释"所有坐标均为画布像素（当前 450×800）"，实际基准 720×1280、设备 900×1600/1236×2664 — `/// 所有坐标均为画布像素（当前 450×800）` | P3 | 真问题 |
| D3-08 | `save.rs:4` / `:94-97` — "重建强制全 revealed=1"旧口径 — 撤回：ROUND_24 D3-04/D7-03 已记，且 `:124-125` 已改成按开局快照重放，本轮不重复计 | — | 撤回误报 |
| D3-09 | `SPEC_HUMAN_PLAY.md:68` — 怀疑 cfg4"仅已翻明目标生效"仍未同步 — 撤回：基准提交 `db145cfc` 已按 ROUND_23/24 同步该段 3 处 | — | 撤回误报 |
| D3-10 | `INDEX_FORWARD.md:12-19` — 逐文件行数整体陈旧（jni.rs 1008→1684、rules.rs 838→1026 等） — ROUND_82 D3-02 主域 | — | 跨域重复 |

## D4 渲染 GL（6 真 / 2 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `jni.rs:1101` — 菜单触摸逆变换用常量 `x*VIRTUAL_720`（=0.8），仅在 view=900×1600 成立；20:9 设备（1236×2664，真机分支自承该尺寸）须用 `ViewTransform::to_base`，否则菜单命中整体错位 — `let (bx, by) = (x * VIRTUAL_720, y * VIRTUAL_720);` | **P2** | 真问题 |
| D4-02 | `render/geom.rs:14-147` — `#[deprecated]` 的 134 行 wgpu 矩形绘制仍编进生产 crate（deprecated 只在调用点告警，未 `cfg(feature)` 剔除） — `#[deprecated(note="UI-09: 未引用的历史几何绘制")]` | P3 | 真问题 |
| D4-03 | `render/cpu.rs:3-4` — 同型死渲染实现，非 android 分支直接 `vec![]`，仍占 so 源码面与 clippy 目标 — `pub fn cpu_board_rgba(_w, _h, _b) -> Vec<u8> { vec![] }` | P3 | 真问题 |
| D4-04 | `canvas.rs:31-37` — 每帧 `new_int_array(w*h)` + `set_int_array_region`，720p 下每帧 ~4MB 托管数组分配/回收，与"每帧 11MB 分配根因已修"口径不完全一致 — `let arr = env.new_int_array(n as jni::sys::jsize)` | P3 | 真问题 |
| D4-05 | `coord.rs:21-27` — `s = sx.min(sy).max(1e-6)` 对极小 surface 把缩放钳到 1e-6，`to_base` 除以该值放大 1e6 倍，无最小尺寸守卫 — `let s = sx.min(sy).max(1e-6);` | P3 | 真问题 |
| D4-06 | `canvas.rs:22-25` — 入口无条件清挂起 JNI 异常，会吞掉上游调用者的真实错误（只该在自身 lockCanvas/drawBitmap 失败路径清） — `if env.exception_check()... { let _ = env.exception_clear(); }` | P3 | 真问题 |
| D4-07 | `render/gles.rs:21-30` — 怀疑 `button_hit` 不走 ViewTransform — 撤回：ROUND_24 D4-03 已记且该函数在 android-only 生产链无调用点，属死代码 | — | 撤回误报 |
| D4-08 | `wgpu_thread.rs:209-229` — 怀疑 `cached_size` 永不刷新 — 撤回：ROUND_24 D4-01 主域已记，本轮不重复计真问题 | — | 撤回误报 |
| D4-09 | `render/gpu.rs:375` — `quads.is_empty() → None` 被当 GPU 失败 — ROUND_24 D4-06 主域 | — | 跨域重复 |
| D4-10 | `asset.rs:699` — 被缓冲选中框只在非空格画 — ROUND_24 D4-04 主域 | — | 跨域重复 |

## D5 事件规则（9 真 / 2 撤回 / 1 跨域重复）★主视角

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `rules.rs:317-338` — 炸弹分支在 `:319-320` 先清空双方格子，`:333` 才做 `stage==Play && winner==None` 守卫；脏档 stage=Play+winner 已决时棋子凭空消失但不判胜，随后 `:399-403` 仍切 turn/计步 — `st.cells[from]=empty; st.cells[to]=empty;` 在守卫前 | **P1** | 真问题 |
| D5-02 | `rules.rs:340-351` — cfg3=1 扛旗：`on_flag_capture` 因 winner 已决提前返回，`:345 if st.stage==Over` 不成立 → 棋子不落位、不切 turn、不计数，却 `return Ok(Ev::Flag)`；ROUND_13 建议的"返回 Ev::Flag 但棋盘不变不误导"未闭合 — `if st.stage == Stage::Over { st.cells[to]=src_cell; ... }` | **P1** | 真问题 |
| D5-03 | `ai.rs:164-217` — `ai_score` 完全不读 `st.cfg[2]`：工兵撞已翻雷恒给 700，而 `rules.rs:364` 在 cfg2=0 时判 `Ev::Dead` 送死；玩家在 GameSet 关"吃雷"后 AI 仍优先派工兵自杀（154 case 桥接夹具 cfg 恒默认，盲区） — `if r == RANK_WORKER.0 as i32 { return Some(700); }` | P2 | 真问题 |
| D5-04 | `rules.rs:129-134` — `move_legal` 只查 `stage==Play`，从不查 `winner`；脏档 stage=Play+winner 已决时普通走子/吃子照常执行并切 turn（仅旗/炸弹分支有 winner 守卫） — `if st.stage != Stage::Play { return false; }` | P2 | 真问题 |
| D5-05 | `rules.rs:456-468` / `:448-452` — 暗棋 0xFF 子被任意一方翻时一律 `c.side = st.turn`（定色归翻子方）；按 ruleflip"翻出第一个棋子定色"，后续背面子应归其半场阵营，现红方可翻蓝方半场暗子并归红 → 阵营归属被对手改写 — `if c.side == SIDE_UNKNOWN { c.side = st.turn; }` | P2 | 真问题 |
| D5-06 | `rules.rs:225-227` — 扛旗工兵门槛要求 `mines_cleared[me]>=3`；若某方工兵全部阵亡（无子可挖雷），该方永远无法扛旗，只能等和棋/困毙 = 事实不可胜局面，无兜底 — `if side_valid(me) && st.mines_cleared[me as usize] < 3 { return false; }` | P2 | 真问题 |
| D5-07 | `rules.rs:192-230` — 大本营门与 cfg4 雷/旗门都判 `dst.revealed && cfg4 && mode==FLIP`，条件重叠但作用域不同（前者额外要求 is_base && dst.side!=me），两段同型逻辑散落，未来改一处另一处静默漂移 — 两处 `&& dst.revealed` 判定 | P3 | 真问题 |
| D5-08 | `gametest.rs:40-44` — `Winner::Draw` 成因判定把"非步数和棋"一律归困毙；`rules.rs:566` 的"双方无普通子"死局和棋被误计入 stalemates 维度，统计口径失真 — `!(st.cfg[0]==1 && (...))` | P3 | 真问题 |
| D5-09 | `rules.rs:618-623` — `winner_from_side(s)` 仅 `s==Blue→Blue`，其余（含 `Unknown`）一律 `Red`；`on_flag_capture(me)` 未校验 `me` 合法性，外部绕过 move_legal 传 Unknown 会静默判红胜 — `fn winner_from_side(s: Side) -> Winner { if s == SIDE_BLUE {...} else { Winner::Red } }` | P3 | 真问题 |
| D5-10 | `rules.rs:51-103` — 怀疑 `rail_path_engineer` 容量上限 64 会截断合法长路径 — 撤回：棋盘 60 格、起点 visited 后最多入队 59 格，`queue.len()<64` 不触发截断；注释明确对齐原 tail<64 语义 | — | 撤回误报 |
| D5-11 | `rules.rs:426-453` — 怀疑 `can_flip` 仍排军旗导致 softlock — 撤回：ROUND_20 已删该限制，现仅排空格/已翻与回合不符，暗军旗/暗雷均可翻 | — | 撤回误报 |
| D5-12 | `gametest.rs:90-108` — 60 局全和棋、胜/困毙分支零覆盖 — ROUND_24 D5-03 主域（父会话核验转队列） | — | 跨域重复 |

## D6 交付物包管理（6 真 / 2 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `hash_baseline_consistency_check.py:65-83` — phase3 哈希对账被 `os.path.exists(p3_apk)` 守卫，APK 缺失时整段跳过仍打印 `✓ 哈希基准一致` → 删产物可让门禁假绿 — `if os.path.exists(p3_apk) and os.path.exists(MANIFEST):` | P2 | 真问题 |
| D6-02 | `build_phases.sh:153-156` — `minsdk` 仅 echo 不判；phase0(minSdk19)/phase2/3(minSdk21,targetSdk34) 配置漂移仍可 verify PASS — `local minsdk=$(aapt dump badging ... | grep sdkVersion)` | P2 | 真问题 |
| D6-03 | `build_phases.sh:218-228` — arm64 so md5 与 `SRC_RS` 不等时只打印"重编前缀对齐版"即放行，无 MANIFEST 基准实算，任意同 JNI 前缀 so 可替换交付物 — `echo "arm64 so = 重编前缀对齐版"` | P2 | 真问题 |
| D6-04 | `dist/MANIFEST.md:5-10` — 四阶段 APK 包名仍为 `com.cnvcs.*`（旧口径），正向当前唯一包名 `com.qwsaeda.junqirs`；虽有包名口径注，交付基准与当前包不一致 — `\| phase3 \| com.cnvcs.junqirs (v1.6.8) \|` | P3 | 真问题 |
| D6-05 | `dist/MANIFEST.md:41` — 记"10.0.182.152 全判据 PASS / GPU render_ok"，但当前设备离线（AGENTS 记 8 步全链 PENDING），历史 PASS 未标前提失效 — `\| 真机实证 \| 10.0.182.152 全判据 PASS` | P3 | 真问题 |
| D6-06 | `build_phases.sh:23` — `ZIPALIGN` 首选路径写死 overlayfs snapshot id `741`，环境重建后该路径失效只能回退 PATH zipalign，版本可能不一致 — `.../snapshots/741/fs/opt/android/build-tools/36.0.0/zipalign` | P3 | 真问题 |
| D6-07 | `dist/MANIFEST.md:20` — "64 位 so 指向 C 参考树且无 md5" — 撤回：ROUND_24 D6-01 已记，本轮仅实算复核（`7c073000`）不重复计 | — | 撤回误报 |
| D6-08 | `dist/MANIFEST.md:35` — 怀疑 Rust APK md5 `81808a84` 漂移 — 撤回：实算 `phase_rs_rust.apk`=`81808a84…`、APK 内 so=`54c55747…`，与 MANIFEST/INDEX 完全一致 | — | 撤回误报 |
| D6-09 | `hash_baseline_consistency_check.py:60-64` — phase0/1/2 md5 从不实算 — ROUND_24 D6-04 主域 | — | 跨域重复 |
| D6-10 | `rebuild_rust_apk.sh:74-76` — spak_res 全量拷贝与 refs 清单口径分叉 — ROUND_24 D6-02 主域 | — | 跨域重复 |

## D7 翻译忠实度（7 真 / 2 撤回 / 1 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `forward_purity_check.py:55-60` — `HISTORY_DOCS` 白名单把 `PIPELINE.md`/`RS_DELIVERY_CHECKLIST.md`/`UI_COMPARE.md` 等活跃文档当"历史记录"，其中的逆向措辞非阻断；实测 `PIPELINE.md` 命中 6 处 0x/反汇编措辞仍判纯净 — `return bn in HISTORY_DOCS or re.match(...)` | P2 | 真问题 |
| D7-02 | `forward_purity_check.py:47` — 空实现正则 `^\s*let _ = \w+;\s*$` 只匹配简单丢弃，`let _ = foo(...)`/`let _: T = ...` 调用式空实现全漏 — `EMPTY_IMPL = re.compile(r"^\s*let _ = \w+;\s*$")` | P3 | 真问题 |
| D7-03 | `rprobe.rs:1` — 探针模块 `#![allow(dead_code)]` 使"新增 case 未接线/旧 case 失效"不被编译期发现，与 D7 忠实度门禁目标相悖 — 同 D1-05（本条从溯源角度计，主域 D1） | P3 | 真问题 |
| D7-04 | `rprobe.rs:345-357` — G4 主动承认 C 64 位基准 `SM_red=0` 与 Rust 实时扫描 `true` 分叉（R-018），仅以"探针 stale 缓存伪影"注释带过，无对应 rprobe case 锁定该差异边界 — `// 64 位 R-018 基准 SM=0（32 位=1 分叉）` | P3 | 真问题 |
| D7-05 | `tests/rule_probe_bridge.rs:1-4` — 头部称"32 位原版 rule_probe_shared.inc 真值"，但 E3（`:42-47`）已按 2026-11-25 原版底图把期望从 CM=0 改成 CM=1；真值来源从探针迁移到底图，头部未改 — `真值来自 /tmp/opencode/probe64.txt（C 64 位探针实跑）` | P3 | 真问题 |
| D7-06 | `gametest.rs:1-5` — 模块头称"对齐 C 正向对齐上限证据"，但 60 局实测全和棋（ROUND_24 D5-03），"上限"声明缺可复现分支证据 — `把行为对齐深度拉高（单测 42 → 完整对局回归）` | P3 | 真问题 |
| D7-07 | `rules.rs:1` — 模块头"对齐 C rules.c 行为"用兄弟实现路径措辞，纯正向纪律要求依据只认 rulelay/ruleflip + SPEC；`forward_purity_check.py` 的 `RE_BASIS` 只拦带行号的 `rules.c:\d+`，此处无行号绕过 — `//! rules — ...（规格 §3-§5，对齐 C rules.c 行为）` | P3 | 真问题 |
| D7-08 | `gametest.rs:11-16` — `_me` 参数完全不用 — 撤回：ROUND_24 D7-04 已记，本轮不重复 | — | 撤回误报 |
| D7-09 | `SPEC_HUMAN_PLAY.md:340-341` — 追溯矩阵漏新增测试 — 撤回：ROUND_24 D7-01 已记，且 db145cfc 已补 SPEC 同步 | — | 撤回误报 |
| D7-10 | `save.rs:4` / `:124-125` — 模块头"强制全 revealed=1" vs 实现"删强制" — ROUND_24 D3-04/D7-03 主域 | — | 跨域重复 |

## D8 git 卫生与规范（5 真 / 3 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `pre_commit_hash_guard.sh:6-8` — 钩子仅当 staged 文件含 `dist/MANIFEST.md|INDEX_FORWARD.md|phase_rs_rust.apk` 才校验；仅改 `src_rs_rust/src/*.rs` 后 G4 未同步哈希的提交可绕过门禁 — `if echo "$STAGED" \| grep -qE 'dist/MANIFEST.md\|...'` | P2 | 真问题 |
| D8-02 | `BRIEF_86.md:23` — 任务书写"逆向参考：`rev64/forward/docs_rs/INDEX_REVERSE_REFERENCE.md`"，该文件不存在（纯正向已删逆向索引）→ 审计作业入口死链 — `逆向参考：rev64/forward/docs_rs/INDEX_REVERSE_REFERENCE.md` | P3 | 真问题 |
| D8-03 | `pre_commit_hash_guard.sh:4` — `cd "$(git rev-parse --show-toplevel)" || exit 0`：git 命令失败时钩子静默返回 0，任何提交都放行 — `cd "$(git rev-parse --show-toplevel)" || exit 0` | P3 | 真问题 |
| D8-04 | `install_hooks.sh:6-8` + `.git/hooks/pre-commit` — 安装时直接 `cp`，不校验已装钩子与仓库版 `pre_commit_hash_guard.sh` 的哈希；旧版钩子可长期驻留而无人察觉 — `cp rev64/tools/pre_commit_hash_guard.sh "$HOOKS/pre-commit"` | P3 | 真问题 |
| D8-05 | `rev64/forward/audit/pipeline/ROUND_84.md:1`（`git status --short` 显示 `?? ROUND_84.md`）— 已产出审计台账未入库（`ROUND_25/…/97.md` 全部 untracked），新 clone 失去审计证据链 — `?? rev64/forward/audit/pipeline/ROUND_84.md` | P3 | 真问题 |
| D8-06 | `.git/hooks/pre-commit` — 怀疑钩子不校验测试数/行数导致 `INDEX_FORWARD.md:28` 漂移不可拦 — 撤回：ROUND_24 D8-01 已记，本轮不重复 | — | 撤回误报 |
| D8-07 | `git status --short` — 怀疑生产源码有未提交修改 — 撤回：仅有并发子代理的 `?? ROUND_XX.md` 输出与两份纪律文件，无 `M`/` D` 生产文件改动 | — | 撤回误报 |
| D8-08 | `git log -1 db145cfc` — 怀疑 commit message 与改动不符 — 撤回：message 自述 SPEC cfg4 同步 + 4 类核验，与 `SPEC_HUMAN_PLAY.md:68` 实读一致 | — | 撤回误报 |
| D8-09 | `install_hooks.sh:1-8` — clone 后需手动安装钩子 — ROUND_24 D8-02 / FIX_QUEUE F-24 主域 | — | 跨域重复 |
| D8-10 | `hash_baseline_consistency_check.py:55-58` — 仅校验三处 md5 不校验规模数字 — ROUND_24 D8-01 主域 | — | 跨域重复 |

## D9 正向业务对齐（7 真 / 2 撤回 / 1 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `rules.rs:225-227` — 组合 D5-06 业务后果：扛旗需 3 雷已挖，若本方工兵全灭则军旗永不可扛，对局只剩和棋/困毙，玩家视角"赢不了" — `st.mines_cleared[me as usize] < 3 → false` | P2 | 真问题 |
| D9-02 | `rules.rs:456-465` — 组合 D5-05 业务后果：0xFF 背面子定色归翻子方而非按半场归属，暗棋阵营可被对手主动改写，与 ruleflip"轮流翻棋定色"业务语义有分叉 — `c.side = st.turn; // 先手翻子定色` | P2 | 真问题 |
| D9-03 | `ai.rs:104-112` — level=1 只要有任一空移候选 `wf` 就 return，即便 `bf` 是 1000 分扛旗；新手档 AI 永远不主动吃子/扛旗，只能靠和棋或玩家失误收束 — `if let Some((f,t)) = wf { return Some(...) }` | P3 | 真问题 |
| D9-04 | `asset.rs:561-572` — 主菜单仍绘制"联网/联机/四国/房子"4 个范围外美术按钮，`jni.rs:1123-1126` 仅弹统一边界文案；画面持续预告未开放功能，与"人机对战范围"声明语义冲突 — `t.blit(Tex::MenuSmall, ...)` + `Tex::House` | P3 | 真问题 |
| D9-05 | `jni.rs:1123-1126` — 4 类范围外按钮（net/local/four/house）共用同一句"联网/联机/四国功能未开放"，house 被错误归进联网文案 — `("功能边界", "当前为人机对战版本，联网/联机/四国功能未开放")` | P3 | 真问题 |
| D9-06 | `rules.rs:535-537` — `side_has_normal` 对 `SIDE_UNKNOWN` 无条件返回 true（双方视角皆然），叠加 D9-02 的定色归翻子方，只要盘面还有任一暗子，"双方无普通子"和棋条件永不成立 — `if c.side == SIDE_UNKNOWN { return true; }` | P3 | 真问题 |
| D9-07 | `gametest.rs:150-157` — `make_flip_layout` 与 `make_default_layout` 共用同一份 `JQ_DEFAULT_LAY[30]` 且无随机化，暗棋每局开局完全相同（固定 30 字节布局），与"翻棋暗子随机分布"的暗棋业务预期不符 — `let lay: [u8; 30] = [3,7,6,5,8,...];` | P3 | 真问题 |
| D9-08 | `ui.rs:183` — `difficulty_select` 无条件 `st.cfg=[1,1,1,1,1]` — 撤回：ROUND_24 D9-04 已记，本轮不重复 | — | 撤回误报 |
| D9-09 | `jni.rs:1101` — 怀疑菜单坐标逆变换错误 — 撤回该视角的重复计数：命中错位根因已归 D4-01 主域，本域只承接其业务后果（D9-04/05），不重复报 | — | 撤回误报 |
| D9-10 | `rules.rs:404-423` — `can_select_for_touch` 选/翻双语义并存 — ROUND_24 D9-05 主域 | — | 跨域重复 |

## D10 真机与设备侧（5 真 / 2 撤回 / 1 跨域重复，只读分析未连设备）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `rust_all.sh:394` — 真机路线 `real_cap board >/dev/null 2>&1` 丢弃 rc；截图失败时 `:396` 的 `ui_icon_pos_check.py --render /tmp/jq_ra_real_board.png` 会读上一轮陈旧 PNG → 图标判据假 PASS — `real_cap board >/dev/null 2>&1` | P2 | 真问题 |
| D10-02 | `rust_all.sh:399-406` — 崩溃判据只比对最新 tombstone 文件名；无 dump 的 native abort/ANR 不产生 tombstone，会漏判为"无 Fatal" — `[ "$TOMB_BEFORE" = "$TOMB_AFTER" ]` | P3 | 真问题 |
| D10-03 | `rust_all.sh:390-393` — 真机进对局两步 tap 后用固定 `sleep 1`/`sleep 2` 等渲染，慢设备截图可能落在过渡帧；与同脚本 `:381-385` 的出屏轮询判据口径不一致 — `sleep 2` | P3 | 真问题 |
| D10-04 | `rev64/tools/device.env:7` — `DEV_DEFAULT=$DEV_SIM`（10.0.182.152）已离线；`rust_all.sh --device` 默认必走 PENDING(rc=3)，设备判据长期无法刷新却不算 FAIL — `DEV_DEFAULT=$DEV_SIM` | P3 | 真问题 |
| D10-05 | `rust_all.sh:360,399` — tombstone 路径写死 `/data/tombstones/tombstone_*` 并 `grep -v pb`；Android 15+ 部分 ROM 目录/命名不同则前后都空字符串相等 = 假 PASS（同 D10-02 根因不同面） — `ls -t /data/tombstones/tombstone_* | grep -v pb` | P3 | 真问题 |
| D10-06 | `rust_all.sh:188` — 清钩子只 `rm /data/local/tmp/jq_hook_*` 不清 `jq.*_res` — 撤回：ROUND_24 D10-01 已记，本轮不重复 | — | 撤回误报 |
| D10-07 | `e2e_touch_check.sh:12` — `prop()` 无 adb_ensure — 撤回：ROUND_24 D10-03 已记；本轮 D2-04 记的是 `rust_all.sh:337` 另一处 | — | 撤回误报 |
| D10-08 | `rust_all.sh:337-339` — 钩子结果 offline 字符串假 PASS — 归 D2-04 主域 | — | 跨域重复 |

---

## 核验结论（主视角逐项）

1. **走子/吃子/炸弹/地雷/军旗真值**：`try_move` 的炸弹分支把"清盘"放在终局守卫之前（D5-01，P1），扛旗分支在守卫拒绝后返回 `Ok(Ev::Flag)` 却不动棋盘（D5-02，P1）——两条都是 ROUND_13"终局守卫三函数对称"修复的**顺序/副作用残留**：守卫存在≠副作用被守卫覆盖。静态证据确凿（先 `:319-320` 后 `:333`；先 `on_flag_capture` 早退后 `:345` 条件不成立），本轮静态审计按纪律不给 P0，但 P1 两项建议优先结构级修复（把守卫提到任何 `cells[]` 写入之前，或让守卫拒绝路径返回 `Err`/noop 且显式不记录复盘步）。
2. **AI 与规则配置的真值链**：`ai_score` 不读 cfg2（D5-03）——玩家关"吃雷"后 AI 仍给工兵挖雷 700 分，执行时按 `rules.rs:364` 判送死。154 case 桥接测试夹具 cfg 恒默认，故门禁不可见。这是"评分真值表对齐"与"规则实时 cfg"两条真值源未合流的典型。
3. **行营/困毙/终局**：行营斜线拓扑（`board.rs:47`）与本轮无关的历史补丁已清；新发现集中在困毙统计口径（D5-08）、`winner_from_side` 对 Unknown 的静默红胜兜底（D5-09），以及暗棋 0xFF 定色归属（D5-05 / D9-02）——后者是业务语义分叉而非编译错误，需产品决策后改。
4. **去重纪律**：ROUND_23/24 已修的大本营两道 `dst.revealed` 门、同屏重开 pending 残留、`inv_check` 跨调用 static 快照、gametest 60 局全和棋，均按"已修/主域"标撤回或跨域，不计新增真问题；父会话 `db145cfc` 明确转队列的两条（60 局分支覆盖、催办节奏）亦未重复报。
5. **P0**：本轮无精确实测证据（未连设备、未跑测试），按纪律 P0=0。

## Top P0

本轮无 P0（静态审计）。最高优先为两条 P1：

1. **D5-01** `rules.rs:317-338`：把 `stage==Play && winner==None` 守卫提到炸弹分支任何 `cells[]` 写入之前，避免脏档"棋子消失但不判胜"。
2. **D5-02** `rules.rs:340-351`：`on_flag_capture` 守卫拒绝时不要让 `try_move` 返回 `Ok(Ev::Flag)` 而棋盘不变；应返回 `Err(MoveError::IllegalTurn)` 或在入口统一终局守卫，并补脏档单测（ROUND_13 已提出该建议，本轮复核仍未闭合）。

次优先：D5-03（AI 评分读 cfg2）、D2-01（守恒看门狗阈值收紧到 ≤2）、D6-01（phase3 APK 缺失仍报哈希一致）、D8-01（钩子按 staged 文件触发的绕过面）。

## 方法论沉淀

- **顺序即语义**：终局守卫的"存在性"审计（ROUND_13/14）之后，必须再做"守卫相对副作用的顺序"审计——本轮两条 P1 都是守卫太晚。
- **真值源合流检查**：评分表（`ai_score`）与规则执行（`try_move`）各自持有一部分 cfg 真值，任何一侧新增 cfg 门都要回查另一侧（D5-03）。
- **业务后果层**：规则层的"合法"不等于业务层"可赢"（D5-06/D9-01 工兵全灭→军旗永不可扛），审计应把规则约束推演到终局可达性。
- **假绿锚点**：缺失文件被 `os.path.exists` 守卫跳过后仍打印 PASS（D6-01）、截图 rc 被丢弃后读陈旧 PNG（D10-01）、任务书引用不存在的索引（D8-02）——均为"判据看着在、实际没跑"。

---

候选总数=100，真问题=66/撤回=21/跨域重复=13/未开域=0。
