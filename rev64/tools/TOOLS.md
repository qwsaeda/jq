# rev64/tools 工具清单（机械化工具，别再手写内联脚本）

> ★ 2026-11-26 纯正向重整（用户指令"逆向资料全删，只留正向开发的资料"）：
> 本清单**只列正向开发在用工具**。原清单里的 32 位翻译体 / 影子运行时 / dispatch /
> 反汇编静态分析 / 32-64 对照类工具已随逆向资料整段删除（删除清单见
> `rev64/forward/docs_rs/REVERSE_HISTORY.md`）。逆向历史索引见同文档。

## 正向主战场（Rust `src_rs_rust`）

| 工具 | 用途 | 用法 |
|---|---|---|
| `game_dev_pipeline.sh` | **正向开发总入口** G0 需求冻结→G1 编译→G2 行为对齐→G3 UI几何→G4 打包→G5 设备验收→G6 对抗审计→G7 渗透，产出 `audit/GATE_REPORT.md` | `bash rev64/tools/game_dev_pipeline.sh [--device <addr>] [--to Gx] [--no-device]` |
| `rust_all.sh` | Rust 侧一键全量回归（cargo test + clippy 0 警 + android 编译/14 符号 + 正向对齐判据 + 设备侧） | `bash rev64/tools/rust_all.sh [--quick] [--device]` |
| `adversarial_audit_pipeline.sh` | 对抗审计回路编排（任务书 → 子代理执行 → 台账 → 父会话核验 → 修复回路） | `bash rev64/tools/adversarial_audit_pipeline.sh` |
| `reverse_purity_check.py` | **全仓逆向纯净度门禁**（禁逆向产物/工具/文档回流；豁免历史台账与本门禁自身） | `python3 rev64/tools/reverse_purity_check.py` |
| `forward_purity_check.py` | 正向代码/文档纯净度（无逆向依据 / 无空实现；溯源提及不阻断） | `python3 rev64/tools/forward_purity_check.py` |
| `ui_source_check.py` | **UI 出处溯源门禁**（2026-12-07 用户"所有UI都要有出处和证明"）：弹窗/皮肤/图集必须在 UI_SOURCE_TRACE.md 有出处或诚实边界，资源引用必须真实存在 | `python3 rev64/tools/ui_source_check.py` |
| `ui_control_audit.py` | 原版 datah 控件清单 vs 正向实现逐项对账（差异 0） | `python3 rev64/tools/ui_control_audit.py` |
| `hash_baseline_consistency_check.py` | 交付哈希三处一致（实算 = MANIFEST = INDEX + phase3） | `python3 rev64/tools/hash_baseline_consistency_check.py` |
| `pre_commit_hash_guard.sh` | pre-commit 哈希基准门禁（防 git add 早于 G4 同步） | 由 `install_hooks.sh` 安装 |
| `layout_align_check.py` | 布局/按钮几何对账（Δ=0 + 截图按钮区非黑比） | `python3 rev64/tools/layout_align_check.py --baseline` |
| `geometry_const_check.py` | 几何常量单一真值源（唯一源 = `coord.rs`） | `python3 rev64/tools/geometry_const_check.py` |
| `magic_number_audit.py` | 魔数收敛门禁（值全部等于原版基准，无漂移/散落） | `python3 rev64/tools/magic_number_audit.py` |
| `jni_method_audit.py` | JNI 反射方法调用点审计（Java 侧调用 vs native 声明一致性） | `python3 rev64/tools/jni_method_audit.py` |
| `ui_offline_check.py` / `ui_color_check.py` / `ui_icon_pos_check.py` / `ui_pixel_diff.py` / `ui_static_cmp.py` / `ui_truth_verify.py` | UI 离线出图 / 配色 / 图标位置 / 像素差判据 | 见各脚本 `--help` |
| `rebuild_rust_apk.sh` | Rust 交付物构建链（编译 → 注入 → STORE → zipalign → 双签 → 装机 → 对账） | `bash rev64/tools/rebuild_rust_apk.sh` |
| `sync_rust_hash_baseline.py` | 交付哈希基准同步（MANIFEST / INDEX / phase3） | `python3 rev64/tools/sync_rust_hash_baseline.py` |
| `gen_ai_score_bridge_test.py` | 由原版录制的 154 case 生成 `ai_score_orig_bridge` 测试 | `python3 rev64/tools/gen_ai_score_bridge_test.py` |
| `gen_align_coverage.py` | 对齐覆盖矩阵自动生成 | `python3 rev64/tools/gen_align_coverage.py` |

## 行为对齐判据（正向，设备无关）

| 工具 | 用途 |
|---|---|
| `event_code_map_check.py` | 事件名 → 事件码映射（Junqi 主链 0 缺口） |
| `sfx_map_check.py` / `sfx_coverage_check.py` / `sfx_play_chain_check.py` | 音效映射 / 覆盖率 / 播放链判据 |
| `game60_offline_check.py` | 60 局离线对局收束判据 |
| `e2e_touch_check.sh` | 真机触摸端到端（暗棋单击即翻 / 切明棋 / 重进不崩） |
| `device_input_probe.sh` | 设备输入通路探测（真实触摸 vs 注入） |
| `real_device.sh` | 真机验收 SOP（哈希对账 + 崩溃统计 + 出屏） |
| `shot_check.py` | 截图像素判定（非黑比例 + 分类读图） |
| `walk_coords.py` | 触摸坐标换算（720 基准 ↔ 设备尺寸） |

## 渗透轮（正向 A 段）

| 工具 | 用途 |
|---|---|
| `fuzz_probe_check.py` | 正向 C 渗透判据（F1 随机对弈 / F2 触摸 / F3 事件 / F4 undo / F5 存档 round-trip，ASan 防假绿） |
| `fuzz_all.sh` | 渗透轮单一入口（逆向段已随纯正向指令移除，只留 A 段） |

## 资源与 UI 素材（正向事实源 = 原版解包业务资源）

| 工具 | 用途 |
|---|---|
| `spak_unpack.py` | SPAK 业务资源解包（正向第一手依据来源） |
| `spak2ui.py` / `spak_strings.py` / `spak_ui_assets.py` / `lay_extract.py` | 解包产物的 UI 资产 / 字符串 / 布局提取 |
| `spak_regen_check.py` / `verify_asset_chain.py` | 资源链可复现性与完整性判据 |
| `make_*.py`（21 个） | UI 文字图集烘焙（自主设计口径，见 `UI_AUTONOMOUS_DESIGN.md`） |
| `bake_btn_skin.py` / `bake_gameset_title.py` / `gen_dialog_batch.py` / `gen_forward_text_atlas.py` | 皮肤 / 标题 / 对话框批量烘焙 |

## C 正向参考链（`rev64/forward/src_rs/`，Rust 之外的参考实现）

| 工具 | 用途 |
|---|---|
| `rs_cycle.sh` / `rs_logic_align.sh` / `rs_ui_verify.sh` | C 参考链全周期 / 逻辑对齐 / 真机 UI 对比 |
| `src_rs_check.py` / `glview_smali_check.py` | C 参考链红线防回归审计 / smali 出帧驱动链完整性 |
| `mumu_swap_so.sh` / `mumu_evtest.sh` / `mumu_fulltest.sh` / `mumu_regress.sh` / `mumu_walktest.sh` / `mumu_verify.sh` / `mumu_bt_test.sh` / `bt_undorestart_check.py` | C 参考链设备侧回归（事件 / 全量 / 悔棋重开 / 蓝牙） |
| `build_phases.sh` / `build_phase23_so.py` / `pack_phase.sh` / `sign_apk.sh` / `store_compressed.py` | 四阶段交付物构建与签名 |
| `fuzz_probe_check.py` / `bt_smali.sh` / `patch_hp_guard.sh` / `patch_rust_app_guards.sh` | 渗透 / 蓝牙 smali 注入 / 沉浸式与 JNI 容错补丁 |

## 共享辅助

| 工具 | 用途 |
|---|---|
| `so_link_check.py` | **正向构建门禁**：arm64 so 的 UND GL/EGL 符号能否被设备系统库解析（`dlopen failed to link` 防回归） |
| `apk_so_hash_check.py` / `phase_jni_prefix_check.py` | APK 内 so 哈希 / JNI 前缀一致性 |
| `clean_guard.py` | 产物清理守卫 |
| `install_hooks.sh` | 安装 pre-commit 哈希门禁 |
| `audit_pipeline_summary.py` | 审计台账汇总 |
| `dlg_text_index.py` / `render_map.py` / `dialog`-类烘焙脚本 | 弹窗文字索引 / 渲染映射 |
| `gl_probe.c` / `aeabi_compat.S` | GL 出帧能力探测 / 汇编兼容片段 |
| `device.env` | 设备地址等环境默认值 |

## 工具链依赖

- MuMu 符号缓存：`/tmp/opencode/mumu_und_syms/all_syms.json`（`so_link_check.py --update-syms` 生成/刷新）
- MuMu GL 库本地缓存：`/tmp/opencode/mumu_glesv1_cm.so`（`so_link_check.py` 直接复用，免 pull）
