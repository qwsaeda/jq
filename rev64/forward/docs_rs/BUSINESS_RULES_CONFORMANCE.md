# 军棋规则符合性报告（机器生成）

> 由 `rev64/tools/rules_conformance_report.py` 生成，勿手改。
> 证据链：规则原文（spak_res rulelay/ruleflip）→ 条款映射（BUSINESS_RULES_SDD §1）
> → 测试实测（本报告）。「无判据」= 诚实缺口，不是通过。

| 条款 | 说明 | 判据测试 | 实测 |
|---|---|---|---|
| A1 | 公路线一步 | rprobe::a1_worker_mid_to_bottom=ok rprobe::e1_worker_same_seg=ok non_engineer_slide_empty=ok | ✅ |
| A2 | 铁路直走不转弯 | non_engineer_no_turn=ok rprobe::e1_worker_same_seg=ok rprobe::e2_worker_routes_around_camp=ok | ✅ |
| A3 | 工兵铁路任意 | rprobe::e2_worker_routes_around_camp=ok engineer_slide_capture_mine=ok engineer_slide_capture_flag=ok move_path_engineer_follows_rail_not_straight_line=ok | ✅ |
| A4 | 行营安全岛 | rprobe::a3_worker_into_camp=ok camp_piece_can_leave_and_eat_adjacent=ok camp_to_camp_move_allowed=ok | ✅ |
| A5 | 大本营 | rprobe::a4_into_base_empty=ok base_gate_does_not_peek_hidden_rank=ok base_entered_freezes_initial_piece_moves=ok layout_restrictions_follow_original_text=ok | ✅ |
| B1 | 炸弹不第一行 | layout_restrictions_follow_original_text=ok | ✅ |
| B2 | 地雷最后两行 | layout_restrictions_follow_original_text=ok | ✅ |
| B3 | 军旗大本营 | layout_restrictions_follow_original_text=ok | ✅ |
| C1 | 25枚摆自己范围 | layout_restrictions_follow_original_text=ok state::random_flip_layout_legal=ok layout_has_standard_25_piece_set_in_own_half=ok | ✅ |
| C2 | 杀光可动子胜 | rprobe::g4_kill_all_stalemate=ok rprobe::c4_stalemate_mine_included=ok rprobe::c4b_stalemate_only_flag=ok stalemate_no_moves=ok | ✅ |
| C3 | 明棋扛旗胜（任何子） | rprobe::b4_normal_vs_flag=ok flag_capture_win=ok | ✅ |
| D1 | 吃子序 | settle_eat=ok non_engineer_slide_capture=ok state::is_capture_classification=ok | ✅ |
| D2 | 明棋炸弹炸旗 | rprobe::b3_bomb_vs_flag=ok bomb_cannot_destroy_flag=ok | ✅ |
| D3 | 雷仅工兵吃 | rprobe::b1_normal_vs_mine=ok rprobe::b2_worker_vs_mine=ok rprobe::c6_worker_mine_try=ok engineer_slide_capture_mine=ok | ✅ |
| D4 | 明棋扛旗不限工兵 | rprobe::b4_normal_vs_flag=ok flag_capture_win=ok | ✅ |
| E1 | 70步判和 | draw_no_normal=ok on_draw_three_stage_guard=ok | ✅ |
| E2 | 1000步判和 | on_draw_three_stage_guard=ok | ✅ |
| F1 | 暗棋首翻定色 | rprobe::f1_flip_first_side=ok first_flip_any_hidden_assigns_sides=ok state::dark_random_board_first_flip_assigns_side=ok | ✅ |
| F2 | 暗棋轮流翻棋 | rprobe::f1_flip_first_side=ok first_flip_any_hidden_assigns_sides=ok flip_0xff_fix_side=ok | ✅ |
| F3 | 暗棋工兵挖3雷+扛旗 | dark_engineer_cannot_capture_flag_before_3_mines=ok engineer_slide_capture_flag=ok | ✅ |
| G2 | 暗棋炸弹不炸旗 | rprobe::b3_bomb_vs_flag=ok bomb_cannot_destroy_flag=ok bomb_vs_hidden_flag_keeps_flag=ok | ✅ |
| G3 | 暗棋雷/旗仅工兵 | dark_non_engineer_cannot_capture_flag=ok dark_engineer_can_carry_flag_without_3_mines_when_cfg4_off=ok dark_cfg4_off_reverts_to_open_semantics=ok | ✅ |
| H1 | 暗棋大本营雷旗可吃 | base_gate_does_not_peek_hidden_rank=ok base_piece_can_leave_via_face_down_collision=ok rprobe::g2_enemy_dark_collision=ok | ✅ |
| I1 | 无棋可走负 | stalemate_no_moves=ok rprobe::c4_stalemate_mine_included=ok rprobe::c5_stalemate_side_ne_turn=ok | ✅ |

## 汇总

- 条款总数：24
- 有判据且全部 PASS：24
- 判据 FAIL：0
- **无判据（缺口，如实暴露）**：0

