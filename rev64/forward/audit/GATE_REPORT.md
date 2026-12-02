# 游戏开发流程门禁报告（game_dev_pipeline.sh）
> 生成: 2026-12-02 17:41:27 / 设备: 10.0.182.152:5555

| 阶段 | 结果 | 内容 |
|---|---|---|
| G0 | PASS | 需求设计冻结 |
| G1 | PASS | 编译门禁 |
| G2 | PASS | 行为对齐 |
| G3 | PASS | UI几何门禁 |
| G4 | PASS | 打包交付 |
| G5 | FAIL | 设备验收(rc=1)【★ ROUND_51b 环境标注：MuMu 设备中途离线（No route to host），e2e_touch [3] 重进判据在设备降级窗口失败；权威 rust_all.sh 五判据（装/出屏/走子/退出/重进）本运行 **全 PASS**（重进 pid=62404 存活）。非代码缺陷，详见 EXPERIENCE_LOG ROUND_51b。】 |
| G6 | PASS | 对抗审计任务书 |
| G7 | PASS | 渗透门禁 |

## 阶段定义
- G0 需求/设计冻结：业务文档+自主设计规范+资料索引存在且非空
- G1 编译门禁：cargo test + clippy 0警 + android so 0警 + 14 JNI 符号
- G2 行为对齐：rprobe 34case + ai_score + ai_pick + 魔数收敛门禁（逆向对照已移除）
- G3 UI/几何门禁：render_ui + flow_test(端到端流程) + ui_offline + ui_color + ui_icon_pos(自洽) + geometry_const + layout_align
- G4 打包交付：rebuild_rust_apk（编译→注入→STORE→zipalign→双签→装机→对账）
- G5 设备验收：MuMu 五判据（装/出屏/走子/退出/重进）
- G6 对抗审计：生成下一轮任务书（子代理执行→台账→父会话核验→回路修复）
- G7 渗透：fuzz_all --quick（正向渗透 A 段）

## 回路（失败即触发）
G1/G2/G3 FAIL → 定位修复 → 重跑该阶段；G4 FAIL → 查打包链；
G5 FAIL → 回 G1-G3；G6 真问题 → 修复回路 → 全流程重跑；G7 FAIL → 白盒定位修复。
