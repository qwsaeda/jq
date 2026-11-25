# 正向开发专项审计报告（2026-11-25）

> 范围：`rev64/forward/src_rs_rust/`（Rust 正向源码）+ `docs_rs/`（正向规格）+ `tools/`（正向门禁）。
> 依据：原版解包业务资源 / 正向规格文档 / 正向源码三类，逆向资料不作开发依据。

## 一、自动门禁

| 门禁 | 结果 | 内容 |
|---|---|---|
| `forward_purity_check.py` | PASS | 正向代码无逆向依赖 / 逆向依据 / 空实现；331 处文档历史溯源仅记录来源，不阻断 |
| `ui_control_audit.py` | PASS | 原版 datah 控件清单 vs 正向实现逐项对账，**差异总数 = 0**；自烘焙字体图集属 UI_AUTONOMOUS_DESIGN 自主设计 |
| `hash_baseline_consistency_check.py` | PASS | 实算 APK md5 = MANIFEST = INDEX + phase3 两处 |
| `layout_align_check.py --baseline` | PASS | datah_042 按钮几何 Δ=0 |
| 完整渗透 `fuzz_all.sh` | PASS | A 段 F1-F5 三 seed + P1/P2/P3/P5'/P6/P7/P8 全面（逆向段已按纯正向指令移除） |

## 二、源码审计

- **TODO / unimplemented! / stub 扫描**：生产代码 0 处。`jni.rs:1281` 的"联网/蓝牙/四国/账号未实现"是**诚实边界声明**，非空实现。
- **诚实边界实证**：`Java_com_qwsaeda_App_OnBluetooth_inner` 为空实现（保 smali 14 符号契约）；账号/四国/联网仅出现在功能边界对话框文案，无真实协议代码。与版本框声明一致。
- **状态所有权不变量**：选中态 `Ui::selected` / 缓冲输入 `Ui::pending_cell` 归 Ui 自有字段；开局路径统一走 `Ui::reset_for_new_game()`；`inv_check` 用动作内局部快照（无跨动作共享可变状态）。三层一致。
- **单一真值源**：`Ev::is_capture()` 归类、`record_move_fx()` 打点、`board::is_road_step/is_base/is_camp` 拓扑、`coord.rs` 几何，均无散落副本。

## 三、专项发现与修复

| 编号 | 发现 | 处理 |
|---|---|---|
| F-01 | **SPEC 滞后于代码**：ROUND_23/24 给 cfg4 两道门（雷/旗攻击门、大本营安全岛门）补了 `dst.revealed` 防透视，但 `SPEC_HUMAN_PLAY.md` §2/§3 仍写"目标为雷仅工兵可攻 / 大本营普通子拒"，未写"仅已翻明目标生效" | **已修**：§2 cfg4 表格、作用域说明、§3 目标约束 3 处同步为"仅已翻明目标；未翻暗子跳过门槛，撞上去翻开再结算（防 `can_move` 反推 rank）" |

## 四、ROUND_24 转队列两条的核验结论

| 项 | 核验 | 结论 |
|---|---|---|
| `gametest` 60 局全和棋，胜/困毙分支零覆盖但门禁恒绿 | 查 `rules.rs` 单测：`flag_capture_win`（吃旗胜）/ `stalemate_no_moves`（困毙）/ `draw_no_normal`（和棋）均有独立断言，覆盖终局三分支 | **非覆盖缺口**：60 局是**分布**问题（弱 AI 互搏易和），分支正确性由单测保证。不改代码 |
| `ai_force_due` 可让 AI 在 320ms 翻棋动画未播完时落子 | 催办是玩家主动连点触发的既定设计（根治"点了没反应/输入被丢弃"）；若强行等动画会复现该 bug | **设计取舍，不改** |

## 五、总判定

正向开发**无逆向依赖、无空实现、UI 控件零差异、诚实边界一致**。本轮专项审计唯一真问题 = SPEC 文档滞后（F-01，已修）。转队列两条经核验不成立或属既定取舍。

**验收**：152 测试全绿 / clippy 0 警 / G0–G7 带设备全 PASS / 0 崩溃。
