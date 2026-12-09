# AI 规则对齐 SDD（AI_RULES_ALIGNMENT_SDD）

> 用户 2026-12-09 指令：「按这个规则，做为准则，对齐这些行为，别你妈傻逼乱加，每个都要有SDD设计文档，可以有出处的」。
>
> 本文档的约束：**AI 的每一项行为改动都必须能追溯到原版规则原文（rulelay/ruleflip）的条款**，
> 或在无法追溯时**明确标注「设计参数」并给出可复现的实测依据**（SDD_WORKFLOW §2.5）。
> 规则原文（第一手）：`rev64/dist/spak_res/data_junqi_rulelay.txt`（明棋）/
> `data_junqi_ruleflip.txt`（暗棋），全文见 `SPEC_RULES.md` 附录 A/B。
>
> **不是规则的东西必须叫它本名**：AI 的材料分/威胁罚/进攻性权重是「启发式设计参数」，
> 不是军棋规则；军棋规则的唯一真值是 `rules/`。

## 0. 原文条款（本文档引用到的，逐字摘录）

| 条款 | 原文（逐字） | 出处 |
|---|---|---|
| A-公路 | 「任何棋子在公路线上只能走一步」 | rulelay + ruleflip |
| A-铁路 | 「铁路上没有障碍时，工兵可在铁路线上任意行走，其它棋子在铁路线上只能直走，不能转弯」 | rulelay + ruleflip |
| A-行营 | 「行营是个安全岛，进入以后，敌方棋子不能吃行营中的棋子」 | rulelay |
| A-大本营安全岛 | 「行营、大本营是个安全岛，进入以后，敌方棋子不能吃其中的棋子」 | ruleflip |
| D-位阶 | 「司令 > 军长 > 师长 > 旅长 > 团长 > 营长 > 连长 > 排长 > 工兵」 | rulelay + ruleflip |
| D-炸弹 | 「炸弹与任何棋子相遇时，双方都消失，包括军旗」 | rulelay（暗棋版无"包括军旗"） |
| D-雷旗 | 「地雷小于工兵，大于所有其他棋子」/「地雷和军旗只有工兵能吃」 | rulelay / ruleflip |
| W-杀光 | 「杀光对方所有能移动的棋子则获得胜利」 | rulelay + ruleflip |

## 1. 行为项（每项：规则依据 → 设计 → 实现 → 判据 → 状态）

### AL-1 威胁判定必须建模「铁路滑行」

- **规则依据**：A-铁路（铁路滑行吃子是规则内的合法吃子方式，`rules::can_move_any` 是唯一真值）。
- **问题（实锤）**：`piece_threatener` 只看一步相邻（`is_road_step`）→ 军长沿铁路滑 4 格吃师长
  这类**最常见的真实威胁完全不可见** → AI 认为「出营安全」而把大子放进滑行射程（用户
  「让大子出行营送死」）。
- **设计**：对高价值子（材料 ≥ `HANG_MIN_MATERIAL`）沿 4 直线找**第一个**挡线棋子；若为敌已翻子，
  用 `rules::can_move_any`（规则单一真值，含铁路滑行/工兵路径/行营斜线）精确判可达。
  反吃豁免沿用现有语义（我能吃它 → 交换，交搜索权衡）。
- **实现**：`ai/evaluate.rs::piece_threatener`。
- **判据**：`ai::tests::piece_threatener_sees_rail_slide`（突变删铁路扩展 → FAIL，已实测）。
- **设计参数**：`HANG_MIN_MATERIAL = 160`（原文未定义"大子"，按材料表取团长以上；热路径成本限制）。

### AL-2 空移落点危险审计（贪心路径）

- **规则依据**：D-位阶 + A-铁路（落点若被更高位阶的敌子可达，下一步必被吃）。
- **问题（实锤）**：`exchange_adjust` 只评估**吃子**落点；空移（最常见着法）完全不评估危险 →
  大子被"走得远"奖励拉进敌铁路射程。
- **设计**：`destination_risk(from,to,me)`：`rules::try_move` 真值走一遍；对敌已翻明子用
  `can_move_any` 精确判可达；敌能吃我且我不能反吃 → 返回材料损失。仅对大子
  （≥ `HANG_MIN_MATERIAL`）计罚；炸弹/雷/旗不计；**不透视**未翻暗子。
- **实现**：`ai/evaluate.rs::destination_risk`；贪心 `ai/greedy.rs::ai_pick` 空移扣分。
- **判据**：`destination_risk_detects_rail_slide_hang`（师长滑到军长射程 → 220；安全竖线 → 0）、
  `small_piece_hang_not_penalized`（排长炮灰不罚）、`greedy_avoids_hanging_big_piece`
  （突变删审计 → 选 28 送死 → FAIL，已实测）。
- **诚实边界**：只防「已翻明」敌子的确定性反吃；不建模未翻暗子（不透视）。
  搜索路径（level≥2）由 negamax 自身看见反吃（判据 `search_avoids_hanging_big_piece` 回归锁定）。

### AL-3 工兵盲撞暗子（**撤回**，不实现）
- **曾试**：暗棋下工兵盲撞暗子罚分。
- **撤回原因**：突变**存活**（暗子目标本就只有 flat 保守分 2，永远输给空移 2+距离）→
  不改变任何决策的可验证判据不存在 → 按诚实原则删除，不留无法证明的调参。
- **现状**：工兵与任何子一样可撞暗子（规则层允许；暗子=未知，不透视，`ai_score` 暗目标恒 2）。

### AL-4 同被威胁时先保高价值子（已验证，行为锁定）

- **规则依据**：D-位阶（司令>军长>…>工兵）+ 材料表顺序（位阶越高越宝贵）。
- **问题**：用户「不知道保大子，有时候保小子」。
- **验证**：构造「蓝军长被红司令威胁 + 蓝连长被红团长威胁」局面，
  判据 `saves_big_piece_before_small_when_both_threatened` 断言 level1/level3 着法后
  军长不再处于被吃范围（先救军长而非连长）。
- **结果**：当前实现**两档均通过**（威胁罚按材料加权 + 搜索看见反吃）。
  本项为**行为锁定**（防未来回归），未新增代码。

## 2. 明棋/暗棋原文差异（AI 必须尊重的规则事实）

- 大本营安全岛：**仅 ruleflip**（明棋只列行营）。实现按 `cfg[4]` 门控，见 `move_legal`。
- 炸弹 vs 军旗：rulelay 原文「包括军旗」，但**用户裁决 R-04（2026-11-29）覆盖**：旗不可被炸弹撞毁
  （`SPEC_RULES.md` §4 R-04，判据 `bomb_cannot_destroy_flag`）。AI 不炸旗（`ai_score` 给 None）。

## 3. 判据（全部可复现）

```bash
cd rev64/forward/src_rs_rust && cargo test --lib "rail_slide"   # AL-1
cargo test --lib "hang"                                          # AL-2
cargo test --release --test ai_strength -- --ignored --nocapture  # 纪律样本（不输/零送死/炸弹纪律）
```

**实测记录（2026-12-09，AL-1+AL-2 落地后）**：
- 纪律样本（lvl3 vs lvl1，30 局）：**胜12 负0 和18**、送死=0、炸弹吃子 10（强子 10）、营内率 77.2%。
  硬门禁全过（不输/零送死/炸弹纪律）。改动前基线：胜18/负0/和12。
  胜数转和棋的诚实解释：样本对手正是 lvl1（贪心），AL-2 让**对手**也少送子 → 更难赢；
  按既定口径胜率为信息性指标（ROUND_52 基线重定位），纪律门禁才是硬指标。
- 单测：`piece_threatener_sees_rail_slide` / `destination_risk_detects_rail_slide_hang` /
  `small_piece_hang_not_penalized` / `greedy_avoids_hanging_big_piece` /
  `search_avoids_hanging_big_piece` 全 PASS，且 AL-1/AL-2 各自突变均被杀伤（已实测）。

## 4. 诚实边界

- 威胁模型是**静态一步/滑行**近似，不含多步战术组合（搜索负责）；材料分是设计参数不是规则。
- 暗子不透视（2026-12-09 **更正**：此前登记"深搜盲翻保留真实 rank"是**误读**）：
  `apply_flip_blind` 翻完会**还原暗态**（rank/side/revealed 复位）；`gen_moves` 永不展开
  "攻击暗子"（`!d.revealed → continue`）；`evaluate` 跳过未翻子；暗子 side 计数只依赖
  **公开多重集**（全套 − 已翻明 − 已阵亡）。故搜索层也不读暗子身份。
  **证据判据**：`ai_pick_ignores_hidden_identity`（把全部暗子 (rank,side) 整体轮换 →
  level1/3 选着必须不变；实测：偷看 rank 的突变 → FAIL，判据非空转）。
  **尝试记录（AL-5，撤回）**：本欲给翻棋分支做 expectimax 确定性化采样，实测发现翻棋分支
  本来就不读暗子内容（K 份采样值恒等）→ 2 倍成本零行为变化 → 按诚实原则**回退**。
  真正剩余局限：AI 对暗子**无任何信息**（不知道里面是什么），这是信息不完备下的保守处理，
  不是透视。
- 强度样本为行为级统计（非机械对拍），`#[ignore]` 手动跑，不作默认门禁。
