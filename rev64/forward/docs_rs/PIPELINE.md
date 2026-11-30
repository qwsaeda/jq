# 正向开发流水线（PIPELINE）

> ★ 2026-11-26 纯正向整收：原「逆向→正向 四段流水线」设计文档依赖已删除的逆向产物
> （二进制提取 / 双端对照 / 动态插桩补差异），整段归档至 `REVERSE_HISTORY.md` 附录 F
> （仅供考古）。**当前正向开发的唯一流程 = `rev64/tools/game_dev_pipeline.sh`（G0–G7）。**

## 一、总入口

```bash
bash rev64/tools/game_dev_pipeline.sh --device <addr>   # 全流程 G0→G7
bash rev64/tools/game_dev_pipeline.sh --to G3            # 只跑到某阶段
bash rev64/tools/game_dev_pipeline.sh --no-device        # 跳过 G5 设备段
```

产出：`rev64/forward/audit/GATE_REPORT.md`（每阶段 PASS/FAIL + 判据说明）。

## 二、八阶段与判据

| 阶段 | 内容 | 判据来源 |
|---|---|---|
| G0 | 需求设计冻结 | 业务文档 + 自主设计规范 + 资料索引存在且非空 |
| G1 | 编译门禁 | `cargo test` + `clippy -D warnings` 0 警 + android 交叉编译 0 错 + 14 JNI 符号 |
| G2 | 行为对齐 | rprobe 34 case + rule_probe_bridge 11 case + ai_score_orig_bridge + ai_pick 决策分支 |
| G3 | UI/几何 | render_ui + flow_test + ui_offline + ui_color + ui_icon_pos + geometry_const + layout_align |
| G4 | 打包交付 | rebuild_rust_apk（编译→注入→STORE→zipalign→双签→装机→哈希对账） |
| G5 | 设备验收 | 五判据（装/出屏/下一局/退出/重进）+ 真实触摸端到端 |
| G6 | 对抗审计 | 任务书 → 子代理执行 → 台账 → 父会话核验 → 修复回路 |
| G7 | 渗透 | `fuzz_all.sh --quick`（正向 A 段） |

## 三、三条回流回路（失败即触发）

1. **G1/G2/G3 FAIL** → 定位修复 → 重跑该阶段（不跳段）。
2. **G4 FAIL** → 查打包链（STORE 对齐 / 双签 / 哈希基准三处一致）。
3. **G5 FAIL** → 回 G1–G3 复核；**G6 真问题** → 修复回路 → 全流程重跑；**G7 FAIL** → 白盒定位修复。

## 四、四条固化原则

1. **不包装"简化版"成"完整版"**（诚实边界进交付物口径）。
2. **每个阶段都要有可复跑判据**，且判据失败必须让流程失败（禁"看起来过了"）。
3. **判据自身也要被审计**：判据恒真 / 静默降级 / 管道吞码三型假绿必须每次审计复查
   （见 `CODE_STYLE.md` §9）。
4. **★ 规格必须覆盖"用户可观察行为"维度，判据按行为拆分**（ROUND_42/43 漏网根因）：
   - SDD 规格 ≠ 只抄规则条文。规则条文是**条文级**（"工兵铁路任意行走"），
     但用户可观察的是**行为级**（滑行到空格 / 滑行吃已翻敌子 / 中途被阻断 / 未翻不可攻）。
   - **每条款标注可观察行为清单**，每个行为必须有**独立判据**（spec_trace 只查
     "判据存在"，不查"判据覆盖全部行为"——这正是工兵滑行吃子、死亡日志漏网的原因）。
   - **用户报告的行为必须能映射到规格+判据**：映射不上 = 规格缺口，先补规格再补判据，
     不许只改代码。棋子无故消失 / 只能一步吃 / 无死亡日志 三条报告即按此补 W-12/W-13/W-14。
   - 判据预期从**规格字面**生成，不从实现者理解生成（判据自证 = 用实现验证实现 = 结构性盲区）。

## 五、门禁清单（防漏挂）

| 门禁 | 作用 |
|---|---|
| `rev64/tools/reverse_purity_check.py` | 全仓结构层：无逆向产物/工具/依赖回流，无悬空引用 |
| `rev64/tools/forward_purity_check.py` | 正向代码/文档层：无逆向依据、无空实现 |
| `rev64/tools/ui_control_audit.py` | 原版 datah 控件清单 vs 正向实现逐项对账（差异 0） |
| `rev64/tools/hash_baseline_consistency_check.py` | 交付哈希三处一致 |
| `rev64/tools/rust_all.sh` | Rust 全量回归（桌面 + 设备侧） |
