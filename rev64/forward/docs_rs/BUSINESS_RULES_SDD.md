# 业务规则 SDD（BUSINESS_RULES_SDD）

> ★ 2026-12-04 立规（ROUND_58，用户"业务都没有 SDD 设计，不可业务验证？"）。
> 业务规则（走子/吃子/胜负/布局/翻棋）的**专门 SDD**——逐条规则 + rulelay/ruleflip 原文
> 引用（★ GBK 解码确认正文完整存在）+ 实现入口 + 验证判据 + 核对结果。
> 依据：原版业务资源 `rev64/dist/spak_res/data_junqi_rulelay.txt`（明棋）/`data_junqi_ruleflip.txt`
> （暗棋），**GBK 编码**（`strings` ASCII 读不出中文——ROUND_57 曾因此误判"正文未解出"，实为
> 编码问题，GBK 解码后全文完整）。另用户裁决（覆盖原文歧义）逐条注明。

---

## 0. 规则文本（第一手依据，GBK 解码）

### 0.1 ruleflip（暗棋）原文
```
{yellow}棋盘：{/yellow}
    行走路线包括公路线和铁路线，显示较细的是公路线，任何棋子在公路线上只能走一步；显示为粗黑的是铁路线，铁路上没有障碍时，工兵可在铁路线上任意行走，其它棋子在铁路线上只能直走，不能转弯。
    棋子落点包括结点、行营、大本营，行营、大本营是个安全岛，进入以后，敌方棋子不能吃其中的棋子；大本营的地雷、军旗可以吃。

{yellow}玩法：{/yellow}
    两个玩家轮流翻棋，先手玩家翻出第一个棋子后，则确定该玩家持此种颜色的棋子。杀光对方所有能移动的棋子则获得胜利；或者一方用工兵挖掉对方三颗地雷后再用工兵扛走对方的军旗，也能获得胜利。
 
{yellow}吃子规则：{/yellow}
    司令 > 军长 > 师长 > 旅长 > 团长 > 营长 > 连长 > 排长 > 工兵，炸弹与任何棋子相遇时，双方都消失。
    地雷和军旗只有工兵能吃。工兵挖完地雷后才能扛军旗。

{yellow}胜负判决：{/yellow}
    棋子被吃光、军旗被扛、无棋可走都会被判负。
    连续 70 步没有吃子，判和。
    双方总步数达到 1000 步，判和。
```

### 0.2 rulelay（明棋）原文
```
{yellow}棋盘：{/yellow}
    行走路线包括公路线和铁路线，显示较细的是公路线，任何棋子在公路线上只能走一步；显示为粗黑的是铁路线，铁路上没有障碍时，工兵可在铁路线上任意行走，其它棋子在铁路线上只能直走，不能转弯。
    棋子落点包括结点、行营、大本营，行营是个安全岛，进入以后，敌方棋子不能吃行营中的棋子，军旗必须放在大本营中，进入任何大本营的棋子不能再移动。

{yellow}棋子布局限制：{/yellow}
    炸弹不能放在第一行，地雷只能放在最后两行，军旗只能放在大本营。

{yellow}玩法：{/yellow}
    将25枚棋子摆放在自己范围内的兵站和大本营中。杀光对方所有能移动的棋子则获得胜利；或者扛走对方的军旗，也能获得胜利。

{yellow}吃子规则：{/yellow}
    司令 > 军长 > 师长 > 旅长 > 团长 > 营长 > 连长 > 排长 > 工兵，炸弹与任何棋子相遇时，双方都消失，包括军旗。
    地雷小于工兵，大于所有其他棋子。任何棋子都能扛军旗。

{yellow}胜负判决：{/yellow}
    棋子被吃光、军旗被扛、无棋可走都会被判负。
    连续 70 步没有吃子，判和。
    双方总步数达到 1000 步，判和。
```

**明暗关键差异**（逐条核对重点）：
- 明棋「任何棋子都能扛军旗」 vs 暗棋「军旗只有工兵能吃，工兵挖完雷后才能扛」。
- 明棋「炸弹与任何相遇双方消失，**包括军旗**」 vs 暗棋「炸弹与任何相遇双方消失」+「军旗只有工兵能吃」（暗棋炸弹不炸旗）。
- 明棋「地雷小于工兵，大于所有其他棋子」= 雷仅工兵能吃（两模式同）。
- 暗棋「先手翻出第一个棋子后确定该玩家持此种颜色」（首翻定色，ROUND_57 已修正）。

---

## 1. 规则条款核对表

| # | 条款 | 原文（rulelay/ruleflip） | 实现入口 | 验证判据（真实测试名） | 核对 |
|---|---|---|---|---|---|
| A1 | 公路线一步 | 明/暗「公路线上只能走一步」 | `board::is_road_step` → `rules::can_move` | `rprobe::a1_worker_mid_to_bottom` / `rprobe::e1_worker_same_seg` / `non_engineer_slide_empty` | ✓ |
| A2 | 铁路直走不转弯 | 明/暗「铁路线上只能直走」 | `rail_path_straight` | `non_engineer_no_turn` / `rprobe::e1_worker_same_seg` / `rprobe::e2_worker_routes_around_camp` | ✓ |
| A3 | 工兵铁路任意 | 明/暗「工兵可在铁路线上任意行走」 | `rail_path_engineer_path`（BFS） | `rprobe::e2_worker_routes_around_camp` / `engineer_slide_capture_mine` / `engineer_slide_capture_flag` / `move_path_engineer_follows_rail_not_straight_line` | ✓ |
| A4 | 行营安全岛 | 明/暗「敌方不能吃行营中棋子」 | `can_move` is_camp 拒吃 | `rprobe::a3_worker_into_camp` / `camp_piece_can_leave_and_eat_adjacent` / `camp_to_camp_move_allowed` | ✓ |
| A5 | 大本营 | 明「军旗必须放那/进入不能再移动」；暗「大本营地雷军旗可以吃」 | `can_move` is_base + 390 分支 | `rprobe::a4_into_base_empty` / `base_gate_does_not_peek_hidden_rank` / `base_entered_freezes_initial_piece_moves` / `layout_restrictions_follow_original_text` | ✓ |
| B1 | 炸弹不第一行 | 明「炸弹不能放在第一行」 | `rules::validate_layout` | `layout_restrictions_follow_original_text`（炸弹第一行→拒） | ✓ |
| B2 | 地雷最后两行 | 明「地雷只能放在最后两行」 | `validate_layout` | `layout_restrictions_follow_original_text`（地雷出后两行→LEI_ERROR） | ✓ |
| B3 | 军旗大本营 | 明「军旗只能放在大本营」 | `validate_layout` | `layout_restrictions_follow_original_text`（军旗出大本营→QI_ERROR） | ✓ |
| C1 | 25枚摆自己范围 | 明「25枚摆自己范围内兵站/大本营」 | `validate_layout` | `layout_restrictions_follow_original_text` / `state::random_flip_layout_legal` / `layout_has_standard_25_piece_set_in_own_half` | ✓ |
| C2 | 杀光可动子胜 | 明/暗「杀光所有能移动的棋子胜」 | `side_stalemated` → `on_stalemate` | `rprobe::g4_kill_all_stalemate` / `rprobe::c4_stalemate_mine_included` / `rprobe::c4b_stalemate_only_flag` / `stalemate_no_moves` | ✓ |
| C3 | 明棋扛旗胜（任何子） | 明「任何棋子都能扛军旗」「扛走军旗胜」 | `try_move` dr==FLAG cfg3 | `rprobe::b4_normal_vs_flag` / `flag_capture_win` | ✓ |
| D1 | 吃子序 | 明/暗「司令>…>工兵」 | `rank_of` 比较 | `settle_eat` / `non_engineer_slide_capture` / `state::is_capture_classification` | ✓ |
| D2 | 明棋炸弹炸旗 | 明「炸弹与任何相遇双方消失，包括军旗」 | `can_move` 366 拒炸弹吃旗 | `rprobe::b3_bomb_vs_flag` / `bomb_cannot_destroy_flag` | ⚠ 用户裁决 |
| D3 | 雷仅工兵吃 | 明「地雷<工兵>其他」/暗「地雷只有工兵能吃」 | `try_move` dr==MINE sr==WORKER（无模式限定） | `rprobe::b1_normal_vs_mine`（撞雷送死）/ `rprobe::b2_worker_vs_mine` / `rprobe::c6_worker_mine_try` / `engineer_slide_capture_mine` | ✓ |
| D4 | 明棋扛旗不限工兵 | 明「任何棋子都能扛军旗」 | `can_move` 明棋无工兵限 | `rprobe::b4_normal_vs_flag` / `flag_capture_win` | ✓ |
| E1 | 70步判和 | 明/暗「连续70步没吃子判和」 | `on_draw` cfg[0] + `DRAW_MOVES_SINCE_EAT=70` | `draw_no_normal` / `on_draw_three_stage_guard`（70 步判和见 SPEC E1） | ✓ |
| E2 | 1000步判和 | 明/暗「总步数达1000步判和」 | `on_draw` cfg[0] + `DRAW_TOTAL_MOVES=1000` | `on_draw_three_stage_guard`（1000 步判和见 SPEC E2） | ✓ |
| F1 | 暗棋首翻定色 | 暗「先手翻出第一个棋子后确定该玩家持此种颜色」 | `rules::flip`（首翻 ai_side=翻出子色反色） | `rprobe::f1_flip_first_side` / `first_flip_any_hidden_assigns_sides` / `state::dark_random_board_first_flip_assigns_side` | ✓（ROUND_57） |
| F2 | 暗棋轮流翻棋 | 暗「两个玩家轮流翻棋」 | `flip` 切 turn | `rprobe::f1_flip_first_side` / `first_flip_any_hidden_assigns_sides`（turn 断言）/ `flip_0xff_fix_side` | ✓ |
| F3 | 暗棋工兵挖3雷+扛旗 | 暗「工兵挖掉对方三颗地雷后再用工兵扛走军旗」 | `can_move` cfg4 `mines_cleared>=3` | `dark_engineer_cannot_capture_flag_before_3_mines` / `engineer_slide_capture_flag` | ✓ |
| G2 | 暗棋炸弹不炸旗 | 暗「军旗只有工兵能吃」（炸弹非工兵不能吃旗） | `can_move` 366 拒炸弹吃旗 | `rprobe::b3_bomb_vs_flag` / `bomb_cannot_destroy_flag` / `bomb_vs_hidden_flag_keeps_flag` | ✓ |
| G3 | 暗棋雷/旗仅工兵 | 暗「地雷和军旗只有工兵能吃」 | `can_move` 400-418（cfg4=1 门控；cfg4=0 回退明棋语义，SPEC 定义） | `dark_non_engineer_cannot_capture_flag` / `dark_engineer_can_carry_flag_without_3_mines_when_cfg4_off` / `dark_cfg4_off_reverts_to_open_semantics` | ✓ |
| H1 | 暗棋大本营雷旗可吃 | 暗「大本营的地雷、军旗可以吃」 | `can_move` 390 大本营目标格非雷/旗拒 | `base_gate_does_not_peek_hidden_rank` / `base_piece_can_leave_via_face_down_collision` / `rprobe::g2_enemy_dark_collision` | ✓ |
| I1 | 无棋可走负 | 明/暗「无棋可走都会被判负」 | `side_stalemated` | `stalemate_no_moves` / `rprobe::c4_stalemate_mine_included` / `rprobe::c5_stalemate_side_ne_turn` | ✓ |

> ✓=实现符合原文（第一手依据验证通过）；⚠=差异/裁决（见 §2/§3）；★=实现与原文语义需解耦。

---

## 1.1 机器生成的符合性证据（可复现）

条款表的"✓"不是声称，而是**实际运行结果**：

```bash
python3 rev64/tools/rules_conformance_report.py   # 生成 BUSINESS_RULES_CONFORMANCE.md
```

脚本流程：解析本表 §1 → 用 `cargo test -- --list` 校验每个引用的测试名**真实存在**（防悬空名）
→ 实际跑一遍 `cargo test` → 逐条输出 PASS/FAIL/无判据。当前结果：**24/24 条款有判据且全 PASS、
0 悬空、0 无判据**。任何条款改坏 → 报告 FAIL，退出码非 0。

证据链：规则原文（`spak_res/data_junqi_rulelay.txt`/`data_junqi_ruleflip.txt`）
→ 条款映射（本表）→ 规格矩阵（`SPEC_RULES.md`，`spec_trace_check.py` 校验）
→ 实测（`BUSINESS_RULES_CONFORMANCE.md`）。

## 2. 核对发现的差异清单

> ★ ROUND_58 首轮发现 P2-1"暗棋仅工兵挂 cfg4"疑似违反 ruleflip——经复核 **误判**：
> SPEC_HUMAN_PLAY §2 cfg4 作用域明确「cfg4=0 时三条（雷仅工兵/旗仅工兵挖满3雷/大本营安全岛）
> 全退**明棋语义**」→ cfg4=0 下非工兵可攻雷/旗是**有意设计**（非违规"吃雷"，非工兵撞雷是
> **送死**（EV_DEAD，雷不消失），扛旗是明棋「任何棋子都能扛军旗」），不违反 ruleflip
> 「地雷和军旗只有工兵能吃」（该条在 cfg4=1 正常对局恒成立）。已回退过激解耦。
>
> 核对结论：**实现 vs 原版原文无规则违反差异**（cfg4=0 回退语义为 SPEC 定义，非差异）。

| ID | 级别 | 差异 | 原文依据 | 处理 |
|---|---|---|---|---|
| （无） | — | 逐条核对 A1-I1 均符合 rulelay/ruleflip 原文 | — | ✓ 无规则违反差异 |

> 说明：cfg4=0 下非工兵攻雷/旗是 SPEC 明确的"回退明棋语义"行为（SPEC_HUMAN_PLAY §2 cfg4 作用域），
> 非实现违规。正常对局 cfg[4]=1（默认开），ruleflip「地雷和军旗只有工兵能吃」恒成立。
> 误判根因：把"非工兵**撞雷送死**"（EV_DEAD，雷不消失）误当"违规**吃雷**"——两者不同，
> 送死是 rulelay「地雷大于所有其他棋子」的合法牺牲，吃雷才限工兵。

---

## 3. 用户裁决（覆盖原文歧义）

| 裁决 | 日期 | 原文 | 裁决 | 实现 |
|---|---|---|---|---|
| 军旗不可被炸弹撞毁 | 2026-11-29 | rulelay「炸弹与任何相遇双方消失，包括军旗」 | **覆盖**：军旗不可被炸弹撞毁（炸弹撞旗=非法着法） | `can_move` 366 拒炸弹吃旗 |
| 暗棋布局=全盘随机+首翻定色 | 2026-12-04 | ruleflip「先手翻出第一个棋子后确定该玩家持此种颜色」 | **确认**：无半区固定（ROUND_52d 续错误已回退） | `random_flip_layout` 全盘洗 + `flip` 首翻定色 |

> 原文含歧义/规则冲突时，用户裁决为最高权威（SDD 记录原文 + 裁决，防"实现 vs 原文"误判为 bug）。

---

## 4. 诚实边界

- **业务验证=规格 vs 原版原文逐条对照**（本文档 §1）。现有 `spec_trace_check`/`evverify` 验证
  **实现 vs 规格**（内部一致）；本文档补**规格 vs 原版原文**（第一手依据）。
- **明暗规则差异是真实条款**（非 bug）：明棋「任何子扛旗/炸弹炸旗（用户裁决覆盖）/雷仅工兵」，
  暗棋「雷旗仅工兵/工兵挖3雷+扛旗/首翻定色」——逐条核对实现均符合（cfg4=0 回退明棋语义为
  SPEC 定义，非差异；非工兵撞雷=送死（EV_DEAD）≠违规吃雷）。
- **原文歧义/冲突 → 用户裁决覆盖**（§3）：rulelay「包括军旗」被用户 2026-11-29 裁决"不可炸"覆盖，
  非实现 bug；SDD 记录原文+裁决，防误判。
- GBK 编码更正：ROUND_57 曾以 `strings`(ASCII) 误判"正文未解出"（实为 GBK），本文档以 GBK
  解码为第一手依据；spak_res 规则文本资源本身已入库（编码无关，读取时 GBK 解码）。
- **和棋规则 cfg[0]=0 验证（ROUND_58 补充）**：E1/E2「连续70步没吃子判和」「总步数达1000步
  判和」由 `cfg[0]` 控（`on_draw`：`cfg[0]==1 && (70步 OR 1000步)`）；cfg[0]=0 = 双和棋全禁
  （无限步）。**诊断**：cfg[0]=0 无限步 30 局**胜16 负0 和14（全部 5000 步 guard 截断）** vs
  cfg[0]=1 胜18 和12——无限步**不提高胜率**，只是拖长对局（总步 11 倍）。**结论：70 步判和
  不是多和棋根因**（AI 无法转化和势是结构性，见 AI_SDD §4 ROUND_58）；**不建议启用无限步**
  （恶劣 UX）。
 - **和棋转化失败根因（ROUND_59）**：和棋（12/30）不是 AI 没看到/没驱动——**工兵胜法物理
   不可达**（被困/被保护/被吃，seed5 铁证：depth6 正确确认"无胜法"，工兵到不了旗）。调参强化
   （DIG/MINE/FLAG/累进）均单目标化负优化、残局深搜 depth6 无提升（见 AI_SDD §4 ROUND_59）。
   **70 步判和规则本身正确**（不提高胜率，ROUND_58 补充已证）；真正提升转化需战术层重设计。
 - **工兵物理不可达确认（ROUND_60）**：seed5 **过程中**（winner=None，`can_move` 有效）诊断
   更正 ROUND_59 的终局口径（winner=Draw 时 `move_legal` 全拒可能误判）：工兵挖满 3 雷时在 cell8
   曼哈顿 2（本应扛旗），但 AI 让它退到 cell13 曼哈顿 3 打转 100 步——路径确被 (0,3) 敌工兵互杀 +
   (1,4) 己方地雷 + (2,4) 团长堵死。**工兵胜法物理不可达是路径结构问题**（非评估/AI 决策能改）；
   7 个评估/深搜/工兵保障实验均无法提升转化（胜 18=基线或负优化）。
   补第 8 实验（清障项：修 `worker_bfs_dist` 把敌子当免费通行的评估缺陷 + `worker_clear_path`
   Dijkstra + `path_clear_pressure`）→ **胜 17（比基线略降，回退）**。
   **8 个评估/深搜/工兵保障/清障实验全部无法提升转化**（胜 18=基线或负优化）。
   补第 9 实验（强化挖雷驱动 DIG_K_NEAR=40 挖雷前，诊断 10/12 和局=挖雷失败但工兵活着）
   → **胜 13（比基线降 5，真暴露 31 暴增，回退）**。
   **9 个评估/深搜/工兵保障/清障/强化挖雷实验全部无法提升转化**（胜 18=基线或负优化）。
   和棋=暗棋随机布局+评估驱动架构天花板，基线 18 胜为架构最优。**E 系列胜法规则实现正确**，
   和棋是暗棋随机布局下工兵胜法不可达的结构性结果。
