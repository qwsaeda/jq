# 对抗审计流水线终态汇总（ROUND 01–99）

> 生成：2026-11-26 ｜ 范围：`rev64/forward/src_rs_rust/`（com.qwsaeda.junqirs 纯正向）+ `rev64/tools/` + `rev64/forward/docs_rs/` + `dist/`。
> 纪律：`AUDIT_CHECKLIST.md` §E（不硬凑 / 可复现定位 / 撤回计入 / 跨域重复归主域 / P0 只给精确实测）。
> 本会话（2026-11-25~26）派出 75 个子代理补齐 ROUND 25–99，每轮独立视角（见 `ROUND_ANGLES.md`），只写自己的 `ROUND_NN.md`。

## 一、完成度

| 项 | 结果 |
|---|---|
| 轮次 | **99 / 99 全部落盘**，缺失 0 |
| `--verify` 格式校验 | **缺/坏 0 轮**（三锚点「域/撤回/P0」齐备） |
| 候选行数合计 | 9773 |
| 本会话新轮 25–99 | 每轮恰好 100 候选（10 域×10），四类计数和 = 100，全部自查通过 |
| 历史轮 01–24 | 旧格式（行数 58–114，缺「候选总数」行），按旧口径如实记录、不强制 100 |

## 二、四类计数

**本会话新轮 25–99（共 75 轮 × 100 = 7500 候选，格式统一、可机读）**：

| 分类 | 数量 |
|---|---:|
| 真问题 | 2172 |
| 撤回误报 | 1498 |
| 跨域重复 | 3783 |
| 未开域 | 47 |
| **合计** | **7500** |

全 99 轮（含历史旧格式轮，逐行结论列统计）：真 3171 / 撤回 1514 / 跨域 4109 / 未开域 47；其余为历史轮旧表格结构（末列为问题描述、无结论列）未分类行，不计入机读四类。

**P0 合计 = 0**：99 轮均为静态只读审计（无设备实测、无崩溃/数据丢失级精确实测），按纪律 P0 只给精确实测，故一律记 0；分级集中在 P1（少量精确实证缺陷）与 P2/P3。

## 三、跨轮收敛的高价值真问题（多轮独立复现，建议优先处理）

> 以下均为多轮子代理从不同视角独立定位、带 `文件:行` + 证据，非单轮臆断。仅记录，本会话按纪律**未改生产代码**（子代理只写台账）。

1. **审计/门禁自身假绿（D2/D8 多轮）**：`ui_control_audit.py:203-209`、`forward_purity_check.py:53-62`、`pre_commit_hash_guard.sh` — 逆向依据/空实现扫描只 print 不入 `diff_count` 或列 HISTORY_DOCS 豁免，命中仍 rc=0；`rust_all.sh` 多处「失败即成功」（tombstone 读失败判 PASS、截图 rc 丢弃读旧图、14 符号只数前缀不校名）。
2. **OnEvent 生产链不可达（D5/D9/D10 多轮）**：`OnEvent` 导出实现完整但 smali 全仓零调用点，73 事件名表 / 7 个终局/UI WAV（win/lose/draw/start/select）生产不可达；`mumu_evtest.sh` 硬判据来自 C `jni_bridge.c:1116`，Rust 侧无该日志 → 设备音效判据恒假 FAIL。
3. **终局/规则守卫顺序与副作用残留（D5）**：`rules.rs` 炸弹分支先清盘后守卫、扛旗守卫拒绝后仍返回 `Ok(Ev::Flag)` 却不动盘面；`ai.rs` 评分不读 cfg2（关吃雷后派工兵送死）；AI 评分与规则结算分叉（普通子攻炸弹评 1000 vs `Ev::Bomb` 同归）。
4. **状态机同屏 no-op 二阶回归（D9，多轮）**：`IngameMenu→Stats→Replay` / loadsave / undo / OnCreate 多处 `set_screen` 同屏 no-op 致 `pending_cell`/`screen_snap` 残留；`cancel_popup` 不回写 `screen_snap`；`run_ai_reply`/OnTimer 无 `screen==Game` 门。Round 24 修复 `reset_for_new_game` 后仍有未覆盖入口。
5. **设备侧脚本与正向包名/契约冲突（D10）**：`mumu_evtest.sh` 仍用旧包名 `com.cnvcs.junqirs`（正向为 `com.qwsaeda.junqirs`）致事件回归恒 FAIL；`jq.*` 钩子 `_done`/`_res` 跨进程残留抑制；tombstone 仅比文件名。
6. **UI 几何/单一真值源（D4）**：`coord.rs:73-77` 河界空带 y∈(612.5,786.5) 误映射棋盘格（实算 `cell_from_base(360,699)=cell22`，距绘制中心 194px）；`render_size()` 硬编码绕开 coord.rs；CPU 最近邻 vs GPU Linear 采样分叉；暗子图集 UV 分叉。
7. **纯正向合规措辞（D7/D3）**：生产注释残留 12+ 处 `.rodata`/`C evt55_*`/`rs_popup_shell:<行>`/`C render.c x%` 逆向依据措辞，两道正向门禁正则均漏检；`RS_DELIVERY_CHECKLIST`/`SPEC`/`MANIFEST` 设备口径陈旧、`refresh_movable_counts` 幽灵函数。

## 四、纪律落实

- 子代理只写各自 `ROUND_NN.md`，未改生产代码、未 git add/commit、未 cargo build/test、未连设备。
- 同视角轮（如 25/50、32/57/82、41/66/91、54/79 等）后轮逐条 grep 前轮 + `FIX_QUEUE` 去重，已记项标「跨域重复」归主域，不重复计真问题；证伪怀疑标「撤回误报」并写明理由；需 build/连设备才能验的标「未开域」如实记少。
- 本会话新增辅助文件：`ROUND_ANGLES.md`（视角轮换表）、`SUBAGENT_INSTRUCTIONS.md`（通用指令）、`rev64/tools/audit_pipeline_summary.py`（汇总校验）。

**总判定：99 轮对抗审计全部完成，格式校验 0 坏轮，汇总 PASS。**
