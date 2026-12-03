# 军棋规则规格（原文驱动 · Spec-Driven）

> ★ 本文件是**规则层的规格正本**（single source of truth）。
> 编写方式与其它文档相反：**先有原文条款，再有实现，最后有判据**。
> 依据只有第一手业务资源：
> - `rev64/dist/spak_res/data_junqi_rulelay.txt`（GBK，解码后全文见 §附录 A）——明棋/布局玩法规则
> - `rev64/dist/spak_res/data_junqi_ruleflip.txt`（GBK，全文见 §附录 B）——暗棋/翻棋玩法规则
> - `rev64/dist/spak_res/d095_aligned.png` 等解包资源（原版棋盘底图，用于几何）
> - `rev64/dist/spak_res/datah_*.bin` / `data_*.bin`（原版 UI 定义，含玩法/难度/开关项）
>
> **禁止**：拿地址数值、翻译体、非第一手参照当规则依据（AGENTS.md 纯正向指令）。
> `SPEC_HUMAN_PLAY.md` 是**人机对战视角**的规格（面向实现者）；本文件是**规则条款视角**的规格
> （面向规则正确性）。两者冲突时，以本文件的原文条款为准。

## 0. 规格状态机

| 状态 | 含义 | 判定 |
|---|---|---|
| ✅ | 实现与原文一致，且有判据钉死 | 有 `#[test]` 锚点 + 机器校验通过 |
| ⚠️ | 实现与原文**不一致**（已知偏差） | 有判据记录当前行为 + 差异说明 |
| ❌ | 原文有、实现缺失 | 无判据 |
| ❓ | 原文未定义，**需裁决** | 登记在 §待裁决，不擅自实现 |

机器校验：`python3 rev64/tools/spec_trace_check.py`（追溯矩阵双向一致）
           `python3 rev64/tools/board_rail_probe.py --check`（铁路拓扑 vs 运行时底图像素）

**★ 行为维度纪律（ROUND_42/43 漏网根因，PIPELINE §四.4）**：`✅` 的定义不只是
"实现与原文一致 + 有判据"，而是**每个用户可观察行为都有独立判据**。规则条文是
条文级（"工兵铁路任意行走"），用户可观察是行为级（滑行到空格 / 滑行吃已翻敌子 /
中途被阻断 / 未翻不可攻）。spec_trace 只查判据**存在**不查**语义覆盖**，故每条
条款须在「实现位置」列标注行为清单，判据按行为拆分，防止"判据存在但行为漏测"。

---

## 1. 棋盘与拓扑（两份原文共有条款）

> 原文（两份完全一致）：
> 「行走路线包括公路线和铁路线，显示较细的是公路线，任何棋子在公路线上只能走一步；
>   显示为粗黑的是铁路线，铁路上没有障碍时，工兵可在铁路线上任意行走，
>   其它棋子在铁路线上只能直走，不能转弯。」

| ID | 条款 | 实现位置 | 判据 | 状态 |
|---|---|---|---|---|
| B-01 | 公路线：任何棋子**只能走一步** | `rules::move_legal` → `board::is_road_step` | `board::road_step` | ✅ |
| B-02 | 行营斜线：行营与对角邻格相连（用户 2026-11-25 指正"棋子对角不进行营"） | `board::is_road_step` | `board::road_step` | ✅ |
| B-03 | 铁路线：**工兵可任意行走（可拐弯）** | `rules::rail_path_engineer`（BFS 铁路网） | `rprobe::e2_worker_routes_around_camp` / `engineer_slide_blocked_by_intermediate_own_piece` | ✅ |
| B-04 | 铁路线：**其它棋子只能直走、不能转弯** | `rules::rail_path_straight` | `rules::non_engineer_no_turn` | ✅ |
| B-05 | **铁路段的实际分布**（哪些列/行是铁路） | `board::is_rail` / `board::rail_edge_h` | `board::rail` / `board::rail_edges_follow_pixel_truth` | ✅ 见 §1.2 |
| B-06 | 行营 10 格 = 安全岛：敌方棋子不能吃行营中的棋子 | `rules::move_legal`（行营门） | `ai_behavior_probe::probe_camp_safety_not_eaten_inside` | ✅ |
| B-07 | 大本营 4 格：进入后棋子不能再移动 | `rules::move_legal`（cfg[1] 门） | `rules::base_entered_freezes_initial_piece_moves` | ✅ |
| B-08 | 军旗必须放在大本营 | `rules::validate_layout` | `rules::layout_restrictions_follow_original_text` | ✅ |

### 1.2 铁路拓扑真值（像素级实测，可复现）

> ★ ROUND_36 SDD 落地：**旧 `board::is_rail` 声明（col0/2/4 纵 + row1/5/6/10 横）取错了图**——
> 它声称实测自 `spak_res/d095_aligned.png`，但**运行时渲染用的是
> `src_rs_rust/assets/board_bg.png`**（= 原版 pak `datax_177` 的无损 PNG 重编码，见
> ASSET_PROVENANCE.md）。两张图**几何不同**（d095_aligned 行距 63px、board_bg 行距 71px
> = `coord.rs` 的 `BG_ROW_H`），在 d095_aligned 上按 71px 采样会**错位打到别的元素**
> → 得出"col2 是铁路"的错误结论。
>
> 复现命令：`python3 rev64/tools/board_rail_probe.py`（以运行时底图为准）

**真值表（运行时底图像素实测，判据 = 粗黑/双线 vs 单细线）**：

| 方向 | 铁路（粗黑 / 双线） | 公路（单细线） |
|---|---|---|
| **横向**（row 内 col→col） | row **1 / 5 / 6 / 10**（双线轨道，暗带 2 条） | 其余 row 全部单线 |
| **纵向**（col 内 row→row） | col **0 / 4** 的 row **1↔5** 与 **6↔10** 段（14px 粗黑） | col 1/2/3 全部单线；col0/col4 的 row0↔1、row10↔11 段单线 |

- 结论：**原版棋盘的铁路 = 两条外侧纵线（col0/col4，各跨 row1-5 与 row6-10）+ 四条横线（row1/5/6/10）**。
- **col2 不是纵向铁路**（旧实现多算 → 非工兵可在 col2 竖直滑行，原版不允许）。
- 大本营行（row0/row11）**不是**铁路（col0/col4 在 row0↔1、row10↔11 段为单线）。

**实现约定**（`board.rs`）：
- `is_rail(row, col)`：该格是否**位于铁路网**上（横铁路行 ∪ 纵铁路列的铁路段）。
- 纵向"段"语义：**col0/col4 的 row1..row5 与 row6..row10** 内部互通；
  row0↔1 与 row10↔11 段**不互通**（原版是单线公路，一步）。
- `rail_edge_v(r, c)`：格 (r,c) 与 (r+1,c) 之间是否为铁路竖边（供直走/拐弯判定用）。

### 1.3 明暗两模式的拓扑差异（原文明确不同）
| ID | 条款 | 模式 | 实现 | 判据 | 状态 |
|---|---|---|---|---|---|
| B-09 | 行营**是**安全岛 | 两模式共有 | `move_legal` 行营门 | `ai_behavior_probe::probe_camp_safety_not_eaten_inside` | ✅ |
| B-10 | 大本营**是**安全岛（敌方不能吃其中棋子） | **仅暗棋** | `move_legal` 大本营门（`mode==FLIP && cfg[4]`） | `rules::base_gate_does_not_peek_hidden_rank` | ✅（R-02 已裁决 ROUND_41，判据已修正） |
| B-11 | 大本营的**地雷、军旗可以吃** | 仅暗棋 | `move_legal` 大本营门豁免雷/旗 | `rules::flag_capture_win` | ✅ |
| B-12 | 明棋下大本营**不是**安全岛 | 仅明棋 | 同上门控（`mode==FLIP`） | `rules::flag_capture_win` | ✅ |

---

## 2. 布局限制（仅 rulelay · 明棋/布局玩法）

> 原文：「棋子布局限制：炸弹不能放在第一行，地雷只能放在最后两行，军旗只能放在大本营。」

| ID | 条款 | 实现位置 | 判据 | 状态 |
|---|---|---|---|---|
| L-01 | 炸弹不能放在第一行 | `rules::validate_layout` | `rules::layout_restrictions_follow_original_text` | ✅ |
| L-02 | 地雷只能放在最后两行 | 同上 | 同上 | ✅ |
| L-03 | 军旗只能放在大本营 | 同上 | 同上 | ✅ |
| L-04 | 「将 25 枚棋子摆放在自己范围内的兵站和大本营中」 | `gametest::init_from_layout_30` | `gametest::flip_layout_all_unknown` | ✅ |
| L-05 | 口径：「第一行」/「最后两行」的行号基准 | `rules::validate_layout` 注释 | `rules::layout_restrictions_follow_original_text` | ✅（R-03 已固化 ROUND_37） |

---

## 3. 玩法 / 翻棋 / 吃子 / 胜负（逐条）

### 3.1 暗棋翻棋定色（ruleflip）
> 原文：「两个玩家轮流翻棋，先手玩家翻出第一个棋子后，则确定该玩家持此种颜色的棋子。」
>
> ★ ROUND_40（用户裁决「暗棋只有翻棋后才有业务」+ 选「任意暗子可先翻·贴原文」）：
> **翻棋前无任何阵营业务**——开局所有子 `side=SIDE_UNKNOWN`、`revealed=false`（背面），
> 不归属任何一方、不参与走子/AI 评估/困毙归属判断；首手可翻**任意**背面子，
> 翻出子的**暗藏颜色**（半区固定：row0-5 藏蓝、row6-11 藏红）决定先手方阵营，
> `ai_side` = 反色（人机时 AI 持反色）。之后每次翻子把该子从 UNKNOWN 定为暗藏色。
> **暗藏色按半区固定**保证每方恰 1 司令——杜绝旧版「翻到的子动态归翻子方」导致
> 一方抢两司令的 bug，同时满足「翻棋后才有业务」。

| ID | 条款 | 实现位置 | 判据 | 状态 |
|---|---|---|---|---|
| F-01 | 两个玩家**轮流**翻棋（翻一次切回合） | `rules::flip` | `rules::flip_0xff_fix_side` | ✅ |
| F-02 | **先手翻出第一个棋子后确定该玩家持此种颜色**（★ ROUND_40 用户裁决：贴 ruleflip 原文——未翻子 SIDE_UNKNOWN 零业务，首手可翻**任意**暗子，翻出的暗藏色定先手阵营，AI 方=反色） | `gametest::init_from_layout_30`（暗棋全 UNKNOWN）+ `rules::flip`（首翻定 ai_side） | `rules::first_flip_any_hidden_assigns_sides` + `ai_behavior_probe::probe_two_commanders_split_by_hidden_color` | ✅ |
| F-03 | 推论：任一方**不可能拿到两个司令**（暗藏色按半区固定：蓝半区藏蓝、红半区藏红，每半区恰 1 司令；翻只揭示不改藏色） | 同上 | 同上（回归判据） | ✅ |
| F-04 | ★ ROUND_40：任意暗子可翻（含首手翻对方半区）——翻棋前无阵营，不存在"己方/敌方"；翻出子按暗藏色定归属，不随翻子方改变 | `rules::can_flip` | `evtest::dark_flip` | ✅ |

### 3.2 吃子等级（两份原文共有）
> 原文：「司令 > 军长 > 师长 > 旅长 > 团长 > 营长 > 连长 > 排长 > 工兵」

| ID | 条款 | 实现位置 | 判据 | 状态 |
|---|---|---|---|---|
| C-01 | 等级序 = rank 小者为强 | `rules::try_move`（`sr < dr` 大压小） | `rules::settle_eat` | ✅ |
| C-02 | 材料估值须与等级序**同序**（评估层不得倒置） | `ai::material` | `ai::material_order_follows_original_rank_order` | ✅ |
| C-03 | 炸弹与任何棋子相遇**双方都消失** | `rules::try_move` 炸弹分支 | `rules::settle_bomb` | ✅ |
| C-04 | 炸弹与**军旗**相遇 → **不允许撞**（用户裁决覆盖原文"包括军旗"歧义） | `rules::move_legal` 拒 + `ai_score` 不给胜分 | `rules::bomb_cannot_destroy_flag` | ✅（R-04 已裁决） |

### 3.3 地雷与军旗（明暗两模式**明确不同**）
> rulelay（明棋）：「地雷小于工兵，大于所有其他棋子。**任何棋子都能扛军旗**。」
> ruleflip（暗棋）：「**地雷和军旗只有工兵能吃**。工兵挖完地雷后才能扛军旗。」

| ID | 条款 | 模式 | 实现 | 判据 | 状态 |
|---|---|---|---|---|---|
| M-01 | 地雷只有工兵能挖 | 两模式共有 | `rules::try_move` 雷分支（`sr==WORKER && cfg[2]`） | `rules::settle_mine_dead_mse_unchanged` | ✅ |
| M-02 | 地雷**大于**其他所有棋子（非工兵撞雷 = 送死，雷留存） | 两模式共有 | 同上 else 分支（`Ev::Dead`） | `rules::settle_mine_dead_mse_unchanged` | ✅ |
| M-03 | **任何棋子**都能扛军旗 | **仅明棋** | `rules::try_move` 旗分支（`cfg[3]` 门，不限兵种） | `rules::flag_capture_win` | ✅ |
| M-04 | **只有工兵**能吃军旗 | **仅暗棋** | `rules::move_legal`（`mode==FLIP && cfg[4]` → `sr==WORKER`） | `rules::flag_capture_win` / `rules::dark_non_engineer_cannot_capture_flag` | ✅ |
| M-05 | 工兵**挖完 3 雷**才能扛旗 | 仅暗棋 | `rules::move_legal`（`mines_cleared>=3`） | `rprobe::c6_worker_mine_try` / `rules::dark_engineer_cannot_capture_flag_before_3_mines` | ✅ |

### 3.4 胜负判决（两份原文共有）
> 原文：「棋子被吃光、军旗被扛、无棋可走都会被判负。连续 70 步没有吃子，判和。双方总步数达到 1000 步，判和。」

| ID | 条款 | 实现位置 | 判据 | 状态 |
|---|---|---|---|---|
| W-01 | 棋子被吃光 → 判负 | `rules::side_stalemated` | `rules::stalemate_no_moves` | ✅ |
| W-02 | 军旗被扛 → 判负 | `rules::on_flag_capture` | `rules::flag_capture_win` | ✅ |
| W-03 | 无棋可走 → 判负 | `rules::on_stalemate` | `rules::stalemate_no_moves` | ✅ |
| W-04 | 连续 **70** 步没有吃子 → 判和 | `rules::stalemate_after`（`DRAW_MOVES_SINCE_EAT`） | `rules::settle_tie` | ✅ |
| W-05 | 双方总步数达 **1000** → 判和 | 同上（`DRAW_TOTAL_MOVES`） | `rules::settle_tie` | ✅ |
| W-06 | 「杀光对方所有**能移动的**棋子则获得胜利」 | `rules::side_stalemated`（旗/雷不可动，不计入） | `rules::stalemate_no_moves` | ✅ |
| W-07 | 暗棋胜法二：工兵挖掉对方 **3 雷**后再扛旗 | `rules::move_legal`（`mines_cleared>=3`） | `rprobe::c6_worker_mine_try` / `rules::dark_engineer_cannot_capture_flag_before_3_mines` | ✅ |

### 3.5 规则开关（rulelay/ruleflip 无条件条款 vs 原版可配置项）
> 原文以"默认全开"表述；但原版 UI（`datah_065` 加入游戏 / `datah_069` 创建游戏）把
> **和棋 / 大本营 / 吃地雷 / 吃军旗** 做成**用户可切换项** → 开关是**原版产品特性**，非缺陷。

| ID | 条款 | 实现 | 判据 | 状态 |
|---|---|---|---|---|
| S-01 | cfg[0] 和棋开关（原文默认开） | `rules::stalemate_after` | `rules::settle_tie` | ✅ |
| S-02 | cfg[1] 大本营冻结开关 | `rules::move_legal` | `rules::base_entered_freezes_initial_piece_moves` | ✅ |
| S-03 | cfg[2] 吃地雷开关 | `rules::try_move` | `rules::settle_mine_dead_mse_unchanged` | ✅ |
| S-04 | cfg[3] 吃军旗开关 | `rules::try_move` | `rules::flag_capture_win` | ✅ |
| S-05 | cfg[4] 暗棋门槛开关（暗棋专属条款总门） | `rules::move_legal` 多处 | `evtest::run_case_flag_off` | ✅ |

---

## 3.7 大本营冻结口径裁决（R-06 → W-08）

> 原文（rulelay）：「进入任何大本营的棋子不能再移动」；原版布局限制（rulelay「棋子布局限制」）
> 只禁「炸弹放第一行 / 地雷不放最后两行 / 军旗不放大本营」，**未禁普通子摆入大本营**。
> 且 rulelay「将25枚棋子摆放在自己范围内的兵站和大本营中」明确大本营是合法摆子位。

| ID | 条款 | 实现 | 判据 | 状态 |
|---|---|---|---|---|
| W-08 | **只有本局移动进入大本营**的棋子冻结；开局摆入大本营的棋子可正常移动 | `state::enter_base: [bool;60]` 运行时标记 + `rules::move_legal` 冻结门 + `undo_restore` 同步 | `rules::base_entered_freezes_initial_piece_moves` | ✅ |

## 3.2b 工兵滑行吃子 + 死亡日志裁决（ROUND_42）

| ID | 条款 | 实现 | 判据 | 状态 |
|---|---|---|---|---|
| W-12 | **工兵可沿铁路滑行吃【已翻】敌子**【行为:5】（rulelay「工兵可在铁路线上任意行走」；未翻暗子零业务 ROUND_41 不可攻；★ ROUND_46 大本营源可滑行撞未翻出营；★ ROUND_2 中途被阻断：滑行不得穿过中途棋子） | `rules::rail_path_engineer`（滑行终点可为空格/已翻敌子） | `engineer_slide_empty` / `engineer_slide_capture_mine` / `engineer_slide_capture_flag` / `engineer_slide_unrevealed_rejected` / `engineer_slide_blocked_by_intermediate_own_piece` | ✅ |
| W-13 | **每个子怎么死的要有日志**：吃子/同归/扛旗/挖雷记死亡明细（攻方/受害 rank·side·格位 + victim GONE/SURVIVED）；异常消失走守恒看门狗 INV（jni 内部实现，函数名见源码，不在此锚定） | `rules::death_detail` + `jni::record_death_log`（logcat + `jq.death`）+ 守恒看门狗 | `rules::death_detail_reports_victim_and_attacker` | ✅ |
| W-14 | **非工兵可沿铁路直线滑行吃【已翻】敌子**【行为:4】（rulelay「其它棋子在铁路线上只能直走，不能转弯」——"直走"=滑行，非一步；未翻暗子 ROUND_41 不可攻、中途有子阻断、公路/行营/大本营仍一步或拒；★ ROUND_46 大本营源可直线滑行撞未翻出营） | `rules::rail_path_straight`（逐段判定铁路边 + 中途可通行；目标格可被占用=吃子） | `non_engineer_slide_capture` / `non_engineer_slide_empty` / `non_engineer_slide_blocked` / `non_engineer_no_turn` | ✅ 设备实锤（ROUND_43：RAIL ok ev=Eat dist=3 slid=true） |

## 3.4b 未翻暗子零业务裁决（R-02 / R-04 / ROUND_41）

| ID | 条款 | 实现 | 判据 | 状态 |
|---|---|---|---|---|
| W-11 | **未翻暗子零业务**：不能走（源）、不能被攻（目标）、唯一业务是 `flip` | `rules::move_legal` 未翻目标恒拒 + `rules::flip` | `rules::unflipped_piece_zero_business_only_flip` | ✅ |
| W-12 | **★ ROUND_46（用户裁决「大本营也是营，可以出营」）**：大本营翻出子可撞未翻暗子出营（翻开按 rank 结算），非大本营源维持 W-11 恒拒 | `rules::move_legal` 大本营源→未翻目标按连通放行 + `try_move` 揭示后重查（同色/安全岛回滚） | `rules::base_piece_can_leave_via_face_down_collision` | ✅ |
| W-13 | **★ ROUND_46 AI 不盲赌**：AI 不生成"撞未翻暗子"候选（赌局着 try_move 同色回滚无回退 → AI 卡死）；走标准暗棋先翻后走。玩家赌局由 jni ⓪ 分支承载 | `ai::gen_moves` 无条件过滤未翻目标（旧"根层放行吃未翻暗子"参数已删） | `gen_moves_prefilter_is_equivalent_to_brute_force`（暴力真值同口径） | ✅ |

## 3.5b 终局优先级裁决（R-08 / R-10）

| ID | 条款 | 实现 | 判据 | 状态 |
|---|---|---|---|---|
| W-09 | **双困毙 → 和棋** 优先于单方困毙判负（双方可动子都被杀光→谁也无法胜） | `rules::stalemate_after` 顺序：①双方无普通子→Draw ②单方困毙→负 ③70/1000步→和 | `rules::draw_no_normal` | ✅ |
| W-10 | **困毙判负优先于 70/1000 步和棋**（原文胜负句在和棋句之前） | 同上顺序 | `rules::stalemate_beats_draw_when_both_hit` | ✅ |

## 3.6 用户交互规格（非原文，来自用户实机指正，优先级同规格）

| ID | 条款 | 实现 | 判据 | 状态 |
|---|---|---|---|---|
| U-01 | **同分吃子取更远目标**（用户 2026-11-24 指正"直线只能一步吃子"）——避免 AI 一步一挪，应有沿铁路滑到位的走位感 | `ai::order_key` + `ai_pick` 贪心 `eff` 同口径（tie-break，幅度 << 最小吃子分） | `ai_pick_decision_check::c_equal_score_eat_prefers_farther_target` | ✅ |
| U-02 | 人机对战全流程可玩（装/进界面/下一局/退出/重进） | 全流程 G0–G7 | `game_dev_pipeline.sh` G5 设备验收 | ✅ |
| U-03 | 原版 4 档难度（datah_041）：新手/中级/高级/好友区，好友区须独立更强 | `ai::inner_search`（level4 = depth4 + 2× 预算） | `ai::level4_budget_exceeds_level3` | ✅ |

## 4. 待裁决（原文未定义 / 需产品决策，**不擅自实现**）

| ID | 事项 | 原文状况 | 我的实测证据 | 建议 |
|---|---|---|---|---|
| R-01 | **铁路段实际分布** | 原文只说"显示为粗黑的是铁路线"，未指明格位 | ★ 像素实测：横铁路 row1/5/6/10（双细带），纵铁路仅 col0/col4 的 row1-5/6-10（14px 粗黑），col2 全高单细线 | ★ 已裁决并修（ROUND_36）：`is_rail` 按段 + `rail_edge_v/h`；判据 `board::rail` / `board_rail_probe.py --check` 挂 G3 |
| R-02 | 暗棋大本营安全岛对**未翻暗子**是否生效 | ★ ROUND_41（用户裁决「未翻暗子只能翻成明子才有业务」）：未翻暗子**零业务**，任何地方（含大本营）不可被攻、只能翻 | 旧两套口径（大本营门带 `dst.revealed`、行营门无）已统一为"未翻目标恒拒" | ★ 已裁决（ROUND_41）：`move_legal` 未翻目标恒拒；判据 `unflipped_piece_zero_business_only_flip` + `base_gate_does_not_peek_hidden_rank`；★ ROUND_46 例外：大本营翻出子可撞未翻（出营裁决，W-12） |
| R-03 | 「第一行」/「最后两行」行号基准 | 原文未定义 | 现口径：己方大本营行（蓝 row0/红 row11）= 第一行；后两行 = 该行 + 相邻行 | ★ 已固化（ROUND_37）：原版 30 字节布局实测吻合（地雷落蓝 row0-1/红 row10-11，炸弹避开己方第一行），`rules::validate_layout` 注释 + `layout_restrictions_follow_original_text` 判据 |
| R-04 | 炸弹撞军旗 → **不允许撞**（用户 2026-11-29 裁决） | 用户裁决优先于原文歧义：rulelay「炸弹与任何棋子相遇双方都消失，包括军旗」与胜负段「军旗被扛判负」的边界，用户明确**旗不可被撞毁** | 旧实现撞旗→双方消失+攻方胜（违反裁决） | ★ 已裁决（ROUND_39/41）：①已翻明旗 `move_legal` 拒；②未翻暗旗**零业务**不可攻（ROUND_41，旧"撞暗旗→旗保留"路径随"未翻目标恒拒"删除）；③`ai_score` 炸旗给 None；判据 `bomb_cannot_destroy_flag` + `bomb_vs_hidden_flag_keeps_flag`（改断不可攻） |
| R-05 | 大本营**空格子**可否进入 | 原文未禁（只说"进入后不能再移动"） | 旧实现恒拒 → 旗被扛后该格永久封死 | ★ 已裁决并修（ROUND_37）：空大本营可进入（进入后 `enter_base` 冻结）；判据 `rprobe::a4_into_base_empty` |
| R-06 | 「进入任何大本营」是否含**开局摆入** | 原文「**进入**任何大本营的棋子不能再移动」——"进入"是移动动作；原版布局限制只禁炸弹第一行/地雷非后两行/军旗非大本营，**未禁**普通子摆入大本营 | 布局 byte28（排长）落蓝(0,3)/红(11,1) = 大本营 → 现实现下这 2 枚子**从开局就永久冻结**（暗棋下还在安全岛里不可被吃）= 明显缺陷 | ★ 已裁决（ROUND_37）：**开局摆入不算"进入"**，可正常移动；仅"本局移动进入大本营"冻结。修 `enter_base` 运行时标记 + `undo_restore` 同步；判据 `base_entered_freezes_initial_piece_moves` |
| R-07 | 同级棋子相遇如何结算 | 两份原文均只给严格大小序，未写同级 | 现实现：同级互杀（双格清空） | 保持登记（通行规则，无原文依据） |
| R-08 | 双方均无普通子 → 和棋 | 原文胜负段无此条 | ★ 可从「杀光对方所有能移动的棋子则胜」推导：双方可动子都被杀光 → 谁也无法达成胜法 → 和棋；且这是**双困毙特例**，须先于单方困毙判负 | ★ 已裁决（ROUND_37）：`stalemate_after` 双困毙优先；判据 `rules::draw_no_normal` |
| R-09 | 翻棋是否计入"步" | 原文只说"步"，未定义翻棋 | 现实现翻棋不计步（SPEC §4.2 历史口径） | 保持登记（需产品裁决） |
| R-10 | 70步判和 vs 困毙判负优先级 | ★ 原文**条款顺序**：「棋子被吃光、军旗被扛、无棋可走都会被判负。连续70步…判和」——胜负句在和棋句之前 | 旧实现先判和 → 同一手既困毙又到70步时误判和棋 | ★ 已裁决（ROUND_37）：困毙判负优先于和棋（双困毙特例除外）；判据 `rules::stalemate_beats_draw_when_both_hit` |
| R-11 | 行营之间斜线连通 | 原文只说"行营是安全岛" | 运行时底图像素确认行营与对角邻格有 X 形细斜线 | ★ 已固化（ROUND_36 像素实测）：`is_road_step` 允许行营斜线；判据 `board::road_step` |
| R-12 | 原版 **4 档难度** | datah_041 明确 4 档（新手/中级/高级/好友区） | ★ 已补：level4 = depth4 + 2× 节点预算（NodeBudget.limit），不选 depth5（真机 400ms 阀会退化） | ★ 已裁决并修（ROUND_36）；判据 `ai::level4_budget_exceeds_level3`；★ ROUND_52d 修正：level4 预算 2x→4x（2x=65536 仍不够 depth4 完整 ~72852 节点 → level4==level3 都 depth3 截断 = 假 4 档），4x 后 depth4 完整选着 (39,38)≠(46,45)；**行为判据** `ai::level4_plays_stronger_than_level3`（突变改回 2x → FAIL） |

---

## 附录 A · rulelay 全文（明棋/布局玩法）

```
棋盘：
行走路线包括公路线和铁路线，显示较细的是公路线，任何棋子在公路线上只能走一步；显示为粗黑的是铁路线，铁路上没有障碍时，工兵可在铁路线上任意行走，其它棋子在铁路线上只能直走，不能转弯。
棋子落点包括结点、行营、大本营，行营是个安全岛，进入以后，敌方棋子不能吃行营中的棋子，军旗必须放在大本营中，进入任何大本营的棋子不能再移动。
棋子布局限制：
炸弹不能放在第一行，地雷只能放在最后两行，军旗只能放在大本营。
玩法：
将25枚棋子摆放在自己范围内的兵站和大本营中。杀光对方所有能移动的棋子则获得胜利；或者扛走对方的军旗，也能获得胜利。
吃子规则：
司令 > 军长 > 师长 > 旅长 > 团长 > 营长 > 连长 > 排长 > 工兵，炸弹与任何棋子相遇时，双方都消失，包括军旗。
地雷小于工兵，大于所有其他棋子。任何棋子都能扛军旗。
胜负判决：
棋子被吃光、军旗被扛、无棋可走都会被判负。连续 70 步没有吃子，判和。双方总步数达到 1000 步，判和。
```

## 附录 B · ruleflip 全文（暗棋/翻棋玩法）

```
棋盘：
行走路线包括公路线和铁路线，显示较细的是公路线，任何棋子在公路线上只能走一步；显示为粗黑的是铁路线，铁路上没有障碍时，工兵可在铁路线上任意行走，其它棋子在铁路线上只能直走，不能转弯。
棋子落点包括结点、行营、大本营，行营、大本营是个安全岛，进入以后，敌方棋子不能吃其中的棋子；大本营的地雷、军旗可以吃。
玩法：
两个玩家轮流翻棋，先手玩家翻出第一个棋子后，则确定该玩家持此种颜色的棋子。杀光对方所有能移动的棋子则获得胜利；或者一方用工兵挖掉对方三颗地雷后再用工兵扛走对方的军旗，也能获得胜利。
吃子规则：
司令 > 军长 > 师长 > 旅长 > 团长 > 营长 > 连长 > 排长 > 工兵，炸弹与任何棋子相遇时，双方都消失。
地雷和军旗只有工兵能吃。工兵挖完地雷后才能扛军旗。
胜负判决：
棋子被吃光、军旗被扛、无棋可走都会被判负。连续 70 步没有吃子，判和。双方总步数达到 1000 步，判和。
```
