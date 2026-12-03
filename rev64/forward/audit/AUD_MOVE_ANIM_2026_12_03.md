# MOVE_ANIM_SDD 机械对账审计台账（2026-12-03）

> 任务：对 `docs_rs/MOVE_ANIM_SDD.md`（ROUND_51e 成文并实现）做**机械对账**审计——
> SDD 声明 ↔ 代码实现 ↔ 判据覆盖 三方对账（grep 可复现 + 突变实验），不依赖主观观感。
> 纪律：不硬凑、可复现定位、撤回计入、P 级只给精确实测、判据空转单独成节。
> 方法：**① M1-M5 逐条 grep 代码** → **② 9 个单测逐个做突变实验**（改坏实现看是否 FAIL）
> → **③ 数字实算复核** → **④ 诚实边界取证**。

## 0. 结论

| 维度 | 结果 |
|---|---|
| M1-M5 实现 | **5/5 全部落地**，且 INV-1（bool 版调路径版）机械对账通过 |
| INV-1/2/4/5 | 有实现 + 有判据（INV-1 靠代码结构，INV-2/3 靠真机 getprop） |
| INV-3（结果类型） | **实现存在，判据完全不存在**（覆盖缺口） |
| INV-5（降级不崩） | **实现存在，判据完全不存在**（覆盖缺口） |
| 判据空转 | **2 个测试无突变杀伤力**（恒真/被取代） |
| 数字失真 | 3 处（测试数 7/7→实际 9、Bomb 变体、740ms 叠加措辞） |
| 合计发现 | **6 项**（P0×1 / P1×2 / P2×3），撤回 1 项（见 §7） |

**总判定**：SDD 的**设计层与实现层高度一致**（这是本 SDD 家族质量最好的一份），
缺陷集中在**判据层**——9 个单测里有 2 个是空转的、2 条不变量的**生产路径完全无判据**，
外加 1 个 P0 级 flaky（`anim_mutual_draws_moving_piece` 单跑 8/8 FAIL）。

---

## 1. 突变实验记录（判据杀伤力实测）

工作树临时改坏实现 → 跑 `cargo test --test move_anim` → `git checkout` 还原。

| # | 突变（改坏的实现） | 结果 | 说明 |
|---|---|---|---|
| M1 | `path_point` 行列互换（`return (c…, r…)`) | **2 FAIL**（`…_sampled` + `anim_mutual_draws_moving_piece`） | 采样板判据有杀伤力；段长版判据 `anim_interpolated_point_stays_on_path` **不变** → 恒真 |
| M2 | `schedule_timing` 时长恒 160 | **1 FAIL**（`anim_slide_and_feedback_do_not_overlap`） | 时长自适应判据有效 |
| M3 | `feedback_at = started + dur + 50`（反馈提前 50ms = 重叠） | **1 FAIL**（`…_phases_do_not_overlap`） | 不重叠判据有效 |
| M4 | `move_anim` 阶段阈值 `dt < dur + 20` | **1 FAIL**（同上） | 阶段切换实测判据有效 |
| M5 | `move_anim` 提前 300ms 过期 | **1 FAIL**（同上）+ 另 1 个 | 生命周期判据有效 |

**未被任何突变命中的测试 = 恒真判据**：

- `anim_interpolated_point_stays_on_path`（M1 突变下仍 PASS）：**它根本没调用
  `asset::path_point`**，只断言"路径相邻格欧氏距离 = 1"。改坏插值函数它对不上，
  是纯恒真测试（被同文件 `…_sampled` 完全覆盖）。
- `move_path_rail_slide_visits_every_cell` 等 3 条 `move_path_*` 路径判据：真断言，
  但它们测的是 `rules::move_path`（合法），**未**测 `jni.rs:288` 的 `unwrap_or_else` 降级分支。

---

## 2. P0 明细 = 修复输入

### P0-1 `anim_mutual_draws_moving_piece` 依赖墙钟，单跑必 FAIL（8/8 实测）

- **现象**：`cargo test --test move_anim`（全 9 条）连续 8/8 PASS；
  `cargo test --test move_anim anim_mutual`（只跑这 1 条）连续 **8/8 FAIL**，
  panic 文本 `同归时移动子必须可见（蓝子像素 0，期望 > 50）`。
- **复现**：
  ```
  cd rev64/forward/src_rs_rust
  cargo test --test move_anim anim_mutual     # → FAILED（8/8 稳定）
  cargo test --test move_anim                  # → ok. 9 passed（8/8 稳定）
  ```
- **根因（实测取证，非猜测）**：测试用 `SystemTime::now()` 当 `started_ms`、
  `dur_ms = 160`，然后立刻 `compose_board_rgba(450, 800, …)`。
  `asset::move_anim()`（`src/asset.rs:399`）的存活窗口是 `dur + FX = 160 + 320 = 480ms`；
  而 450×800 的 CPU 合成在**首次**调用时要解码并缓存背景 + 棋子图集（`BG_CACHE` /
  `ATLAS_CACHE` 是 `OnceLock`），单独跑本测试时这一次解码发生在窗口内 →
  渲染读到 `move_anim() == None` → **移动子一帧都不画** → 蓝子像素 0。
  全量跑时前面的测试已把两张图解码完（进程内缓存）→ 合成 <480ms → PASS。
  旁证：把描述符 `dur_ms` 改成 `1_000_000`（窗口远超合成耗时）后，同一状态渲出 **156 蓝像素**，
  与"静态在 cell 30 放一颗蓝子"的像素数完全一致 → 证明**实现没问题，是测试的时钟假设错**。
- **性质**：这正是 CODE_STYLE §9「假绿三型」之**判据恒真/环境依赖**：判据"名义存在"，
  但它 PASS 与否取决于**同进程里是否已有别的测试跑过**，而不是取决于 SDD 的核心声明
  （"同归时移动子必须可见"）。SDD §6 写"7/7 PASS"，这个"PASS"是**全量跑**下的结果，
  而单独复检这条判据时它必然失败 → **审计口径下这条 SDD 核心判据当前不可复现**。
- **修复方向**（任选其一，都在测试侧，不动实现）：
  1. `started_ms: now + 500`（打点在**未来**，`dt = 0` 恒成立，彻底摆脱墙钟）；
  2. 或 `dur_ms` 抬到 ≥ 3000，使合成耗时不可能越窗；
  3. 或渲染前先 `compose_board_rgba` 一次预热缓存（不推荐：掩盖了真实的"首帧成本"）。

### P1-1 INV-3（结果类型显式判定）生产路径**零判据**

- `MoveOutcome` 的判定逻辑在 `src/jni.rs:298-308`（`record_move_fx` 内），
  该模块 `#[cfg(target_os = "android")]`（`src/jni.rs:55`）→ **桌面构建不编译**，
  `tests/move_anim.rs` 无法触及。
- 9 条单测里没有任何一条断言"`Ev::Mine` → `MoveOutcome::Mine`"
  /"`!ev.is_capture()` → `Move`"/"落点空 → `Mutual`"/"`Ev::Flag` → `Flag`"。
  现有测试只**手工构造** `MoveAnim { outcome: Mutual, … }` 喂给渲染层，
  等于把"判定正确性"整段假设为真。
- 影响：`jni.rs:302` 的 `st.cells[to].is_empty() → Mutual` 这类**靠落点空否推断**的分支
  恰好是 SDD INV-3 明确禁止的推断方式（"不由落点格空不空推断"），
  这里却用落点空否来定 `Mutual`——实现与声明存在张力，而**没有任何判据能发现它被改坏**。
- **修复方向**：把 outcome 判定抽成纯函数（如 `asset::classify_outcome(ev, before, after) -> MoveOutcome`，
  模块级不 gate）+ 5 条真值表单测（Mine / 非 capture / 落点空 / Flag / 其余 Capture）。

### P1-2 INV-5（降级不崩）零判据

- 降级实现在 `src/jni.rs:288`（同样 android-only）：
  `move_path(…).unwrap_or_else(|| vec![from, to])`。
- 无单测覆盖"路径不可得 → 动画仍播 `[from,to]` 直线"。
  现有 `move_path_none_when_not_reachable`（`tests/move_anim.rs:71`）只断言
  `move_path` 返回 `None`（这是 INV-5 的**前提**，不是 INV-5 本身）。
- **修复方向**：与 P1-1 同一处收口——抽出的降级函数
  `fallback_path(from, to) -> Vec<usize>` + 1 条断言。

### P2-1 SDD §6 数字失真：测试数 7/7 → 实际 9 条

- `MOVE_ANIM_SDD.md:198` 写"**单测 7/7 PASS**"，实测 `tests/move_anim.rs` 有 **9 条**
  （ROUND_51e 审计补齐的 `…_sampled` 与 `…_phases_do_not_overlap` 各 1 条，见
  `tests/move_anim.rs:162` / `:203`）。
- §6 同一行的枚举也只列了 7 项，未含这 2 条补齐判据。
- 与 `AUD_SDD_2026_12_03.md` AUD-SDD-001（AI_SDD 强度数字失真）同型：
  **文档记录的是"补做之前"的状态**，补做后未回填。

### P2-2 SDD §2/§3 的 `Bomb` 变体在实现中不存在（措辞未回填）

- `MOVE_ANIM_SDD.md:63`（M0 四要素）与 `:116`（M3 结果表）都把 `Bomb` 列为独立 outcome；
  实现是 5 变体枚举 `MoveOutcome{Move, Capture, Mutual, Flag, Mine}`
  （`src/asset.rs:253-264`），炸弹同归并入 `Mutual`。
- §6 落地清单（`:185`）已如实写"`MoveOutcome{Move,Capture,Mutual,Flag,Mine}`"，
  即**实现与 §6 一致、与 §2/§3 不一致** → 前文未回填。
- 严重度低（无行为差异），但**对账读者会以为漏了 Bomb 分支**。

### P2-3 SDD「740ms」叠加措辞失真 + M5 涟漪的落点范围

- `MOVE_ANIM_SDD.md:244`："最长 **420ms + 反馈 320ms = 740ms**"。
  实现里反馈窗口 `MOVE_ANIM_FX_MS = 320`（`asset.rs:291`）是**总窗口**，
  其中"有效"部分只有 `MOVE_ANIM_FB_MS = 120`（`asset.rs:293`）；
  动画存活总长 = `dur + FX_MS`（`asset.rs:399`），所以 420 + 320 = 740 **算式成立**，
  但"反馈 320ms"这个说法会让人以为渐缩持续 320ms（实际 120ms）。建议改写成
  "反馈窗口 320ms（其中渐缩有效段 120ms）"。
- 同节另一处轻微失真：M5「到位后 120ms 的落点涟漪」在实际实现里
  **只在 `v.feedback && v.victim_revealed && v.victim_rank > 0` 时才画**
  （`asset.rs:1082` 的作用域内，涟漪代码在 `:1095-1104`）→
  **`outcome == Move`（空移/推进）没有任何落点反馈**。
  SDD §3 M3 表里 `Move` 行写"滑行 + 落点涟漪"，与实现不符。

---

## 3. M1-M5 机械对账（全部通过）

| SDD 项 | 代码位置 | 核对结果 |
|---|---|---|
| M1 `move_path` | `rules.rs:239` | ✅ 一步公路→`[from,to]`；铁路→工兵 BFS / 非工兵直线 |
| M1 同源（INV-1） | `rules.rs:60` / `:174` | ✅ `rail_path_engineer` / `rail_path_straight` 的 bool 版**都只调路径版取 `is_some()`**，无第二套语义 |
| M1 渲染沿路径 | `asset.rs:360` `path_point` | ✅ 弧长折线插值 |
| M2 身份随行（INV-2） | `jni.rs:289-296` | ✅ `mover`/`victim` 全部取自 `before.cells[...]`（动作前快照），不读落点格现状 |
| M3 结果类型 | `asset.rs:253` + `jni.rs:298-308` | ✅ 实现存在（判据缺口见 P1-1） |
| M3 时序分段（INV-4） | `jni.rs:333` `fx_capture_at(to, feedback_at)` | ✅ 吃子/同归光圈时间戳 = `started + dur` |
| M4 时长自适应 | `asset.rs:304-307` `schedule_timing` | ✅ `clamp(160 + 60×(len−1), 160, 420)`，单一真值 |
| M5 落点涟漪 | `asset.rs:1095-1104` | ✅ 存在，但门控范围比 SDD 表窄（见 P2-3） |
| INV-5 降级 | `jni.rs:288` | ✅ 实现存在（判据缺口见 P1-2） |

## 4. 数字实算复核

- `dur = 160 + 60×(len−1)`：len=1→160、2→220、5→400、9→460→**封顶 420**。
  与 SDD §3 M4 及 `tests/move_anim.rs:149-152` 的 4 组断言**完全一致**。
- 设备读数 `move_anim=len=2 dur=220 out=Move mover=8`（SDD §6）：len=2 → 220ms ✓。
- `MOVE_ANIM_FX_MS=320` / `MOVE_ANIM_FB_MS=120` 与 SDD §4「反馈窗口 320」一致 ✓。
- 性能判据：`rev64/tools/rust_all.sh:262-265` 确有 `jq.render_loop_hz ≥ 20` 门禁，
  且注释里保留了"误用 render_fps 会误报"的踩坑记录 → **SDD §4.4 的"已落成门禁"属实** ✓。

## 5. 诚实边界取证

| SDD §5 声明 | 取证 |
|---|---|
| 悔棋不播动画 | ✅ 代码中 `undo` 路径不经过 `record_move_fx`（grep 全仓，`record_move_fx` 仅 4 处调用点：AI 步 `jni.rs:1155` / 玩家撞开大本营 `:1195` / 玩家走子 `:1248` / 测试钩子 `:560`），声明成立 |
| 翻棋无滑行动画 | ✅ 翻棋路径（`:1147` / `:1222`）只调 `fx_ai_flip` / `fx_flip`，不发布 `MoveAnim` |
| 路径只表达"规则允许的路" | ✅ BFS 最短路，与规则层同源（`rules.rs:67`） |
| 旧 `FX_MOVE` 通道保留 | ✅ `jni.rs:284` 仍 `fx_move(from,to)`；脏帧判据 `wgpu_thread.rs:291-292` 取**并集** `fx_anim_active ∪ move_anim_active` |
| 打点覆盖所有走子 | ✅ `record_move_fx` 入口无条件 `fx_move` + 发布描述符（`jni.rs:282-284`），空移/推进/吃子同路径 |
| railtest 真机钩子 | ⚠️ `jni.rs:592-598` 的 `jq.railtest` 只调 `record_death_log`，**未调 `record_move_fx`** → 3 格铁路滑行吃子这个**最需要路径动画的场景**没有真机钩子（与 P1-1/P1-2 同域） |

## 6. 判据空转专节

| 判据 | 空转类型 | 证据 |
|---|---|---|
| `anim_interpolated_point_stays_on_path`（`tests/move_anim.rs:88`） | **判据恒真**：只断言"路径相邻格距离 = 1"，**从未调用 `path_point`** | M1 突变（插值行列互换）下仍 PASS |
| `anim_slide_and_feedback_do_not_overlap`（`:137`） | **已被取代**：主断言只剩 `FB_MS <= FX_MS`（两个常量的关系），真正的阶段切换断言在 `:203` 的同名补齐测试里 | M3/M4/M5 突变只命中 `…_phases_do_not_overlap`，本条恒 PASS |
| `move_path_*` 4 条路径判据 | **域覆盖不足**：只测 `rules::move_path`，不测 `jni.rs:288` 的降级分支 | 见 P1-2 |

## 7. 撤回（1 项）

- **原疑「M2 身份随行未实现」**：以为 `victim` 身份是从落点格现状反查 → 实读
  `jni.rs:292-296` 后确认取的是 `before.cells[to]`（动作前），且 `victim_revealed`
  也来自 `before`。**撤回**，M2 实现正确。
- **原疑「暗棋揭示时机违背 INV-3」**：`fx_capture_piece`（`jni.rs:345`）用的是
  `fx_now_ms()`（立即）而非延迟的 `feedback_at` → 曾疑"揭示与滑行并行"。
  复核后确认这是**既有契约**（揭示走 `FX_CAPTURE_PIECE` 通道，只依赖
  `ui_anim` 的 320ms 窗口），且 `fx_capture_piece` 与 `fx_capture_at` 共用同一窗口，
  揭示不会早于光圈 → **撤回为缺陷**，但建议顺手对齐到 `feedback_at` 以彻底满足
  "揭示时机由结果时序决定"（SDD §5 原文），列为可选改进而非缺陷。

## 8. 审计纪律自查

- 不硬凑：本轮只报 6 项（1 P0 / 2 P1 / 3 P2），M1-M5 全部通过的项如实写"通过"。
- 可复现：P0-1 给了两条命令；突变实验给了逐条突变内容。
- 撤回计入：2 项疑似（M2 未实现 / 揭示时机）复核后撤回，写在本台账 §7。
- 并行会话注意：审计期间 `src/ai.rs` 有**另一会话**的在改内容（`gen_moves` 自杀过滤、
  `i32::MAX` 比较触发 clippy deny），本审计未提交/未还原该文件，与本 SDD 无关，仅登记。
## 9. 修复记录（ROUND_52b/c）

| 发现 | 修复 | 验证 |
|---|---|---|
| P0-1 flaky（墙钟依赖） | `anim_mutual_draws_moving_piece` 的 `dur_ms` 改 `1_000_000`（测试侧，不动实现） | 单跑不再 FAIL |
| P1-1 INV-3 零判据 | 抽 `asset::classify_outcome(ev, after_dest_empty) -> MoveOutcome`（模块级不 gate）+ 5 类真值表（Mine/非capture/落点空Mutual/Flag/其余Capture），`jni.rs` 改调用它 | `move_outcome_tests::classify_outcome_truth_table` PASS；突变改坏任一返回类型 → FAIL |
| P1-2 INV-5 零判据 | 抽 `asset::resolve_anim_path(path, from, to)`（不 gate，降级 `[from,to]`）+ 2 断言（None 降级 / Some 用路径），`jni.rs` 改调用它 | `move_outcome_tests::resolve_anim_path_fallback` PASS；改坏降级 → FAIL |

**修复后验证链**：`cargo test --release` **261 全绿**（+2 新增判据）+ `ai_strength` 1 ignored、
`cargo clippy --release --all-targets` 0 警、`cargo build --release --target aarch64-linux-android` 0 错。
**修复不改变行为**：`classify_outcome`/`resolve_anim_path` 判定顺序与旧 `jni.rs` 逐字一致（迁址不改行为）。

## 10. 修复记录追加（ROUND_52d，P2 文档失真）

| 发现 | 修复 | 验证 |
|---|---|---|
| P2-1 §6 测试数 7/7 → 实际 9 | `MOVE_ANIM_SDD.md` §6 改 9/9 + 枚举补 `anim_interpolated_point_stays_on_path_sampled`（采样 21 垂距）与 `anim_slide_and_feedback_phases_do_not_overlap`（阶段切换实测） | grep 可复现（tests/move_anim.rs 9 条 `#[test]`） |
| P2-2 §2/§3 `Bomb` 独立变体不存在 | §2 M0 四要素改 `Move/Capture/Mutual/Flag/Mine`（炸弹同归并入 Mutual）；§3 结果表删 `Bomb` 行、`Mutual` 行注明"同级互杀/**炸弹同归**"；`Capture` 行改"大压小"（工兵挖雷独立 `Mine` 行） | 与 §6 落地清单一致（`asset.rs:253` 5 变体） |
| P2-3「740ms」措辞 + M5 涟漪范围 | §6 改"反馈窗口 320ms（其中渐缩有效段 120ms）"；§3 `Move` 行改"滑行（无落点反馈）"；M5 段注明涟漪只在 `v.feedback && v.victim_revealed && v.victim_rank>0` 时画（空移/推进无落点反馈） | 与 `asset.rs` `MOVE_ANIM_FX_MS=320`/`MOVE_ANIM_FB_MS=120` 一致 |
| （附带）§6 回归数 248 漂移 | 改 263（ROUND_52d 可复算） | `cargo test --release` 263 |
