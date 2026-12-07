# 正向开发资料归整索引（主战场）

> 定位：**正向开发是当前唯一目标**（AGENTS.md 2026-11-22）。主战场 = `rev64/forward/src_rs_rust/`（Rust 64 位）+ `com.qwsaeda.junqirs`（新军棋）。C 源码 `src_rs/` 只作参考。逆向资料已按用户指令全删（纯正向开发）。
> 数据来自 2026-11-23 实盘扫描（**2026-11-26 纯正向整收后更新**：逆向资料已全删，
> 逆向历史索引 = `REVERSE_HISTORY.md`，全仓结构层门禁 = `rev64/tools/reverse_purity_check.py`）。

## 1. Rust 正向主源码 `rev64/forward/src_rs_rust/`（PRIMARY）
Crate `junqi_rs` v1.0.0，cdylib+rlib；Android 依赖 jni0.21/wgpu30(gles)/pollster/raw-window-handle。

### `src/*.rs`（20 文件 6,326 行）
| 文件 | 行 | 职责 |
|---|---|---|
| `jni.rs` | 1008 | JNI 壳，14 个 `Java_com_qwsaeda_App_*` 导出，smali 0 改动 |
| `rules.rs` | 838 | 走子/吃子/翻棋/困毙/胜负规则（spec §3-5）|
| `asset.rs` | 687 | SPAK 资源解码 + 单一真值 `build_scene`（720 基准+ViewTransform）|
| `save.rs` | 600 | 存档校验(§8)+复盘重建(§7) |
| `ui.rs` | 574 | 人机 UI 状态机(§10)，`*_ORIG` 常量多源于 datah |
| `rprobe.rs` | 356 | 规则行为探针（34 case，C oracle）|
| `evt.rs` 270 / `ai.rs` 270 / `evtest.rs` 260 / `gametest.rs` 237 | — | 事件契约/贪心AI/事件副作用回归/60局自测 |
| `wgpu_thread.rs` 235 / `state.rs` 236 / `fuzztest.rs` 158 / `sfx.rs` 132 / `log.rs` 141 / `board.rs` 99 / `canvas.rs` 90 / `gles.rs` 36 / `lib.rs` 45 / `strings.rs` 54 | — | 渲染线程/状态/渗透fuzz/音效/logcat桥/棋盘几何/Java Canvas桥/GLES20桥/crate根/原文案真值 |

### `src/render/*.rs`（7 文件 1,236 行）
`gpu.rs` 631（真 wgpu 管线）/ `geom.rs` 178 / `quad.rs` 163（显示列表）/ `gles.rs` 98（触摸→cell）/ **`coord.rs` 71（唯一坐标变换 ViewTransform，720 基准）** / `mod.rs` 46 / `cpu.rs` 49。

### tests/examples/assets
- `tests/` 3 文件 488 行：`ai_score_orig_bridge`(154 case) / `rule_probe_bridge`(94) / `ai_pick_decision_check`(87)
- `examples/render_ui.rs` 42（离线 UI 出图门禁）
- `assets/`：16 PNG + `wav/` 14 WAV（2.2MB）；`tests_data/` 154 case jsonl
- **Rust 源码合计 8,092 行，#[test] 135 个，14 JNI 导出**

## 2. C 正向参考 `rev64/forward/src_rs/`（REFERENCE）
48 .c / 44,249 行 + 23 .h / 13,366 行 = **57,615 行**。最大：`render.c`(11229)/`jni_bridge.c`(11046)/`evverify.c`(7004)/`ui_menu.c`(2523)/`rules.c`(1313)。
子目录：`dark_align/`（86 .c 暗棋场景探针）/`bt_java/`(BtSpp.java 243)/`android_stub/`/`dist/`。
`CONSISTENCY.md`（47 行，行为级重写对齐口径）。

## 3. 正向文档 `rev64/forward/docs_rs/`（24 md / 12,751 行 + uicmp 25 PNG）
| 类别 | 文档 |
|---|---|
| **业务规格** | `SPEC_BUSINESS.md`(330, src_rs 基准) / `SPEC_HUMAN_PLAY.md`(341, Rust 基准,13章) |
| `SPEC_RULES.md` | **规则正本（原文驱动 · SDD）**——原版 `rulelay/ruleflip` 逐条对账：ID + 原文条款 + 实现 + 判据 + 状态（✅一致/⚠️偏差/❌缺失/❓待裁决）+ 待裁决台账 |
| `BUSINESS_RULES_SDD.md` | **业务规则 SDD（ROUND_58）**——`rulelay`(明)/`ruleflip`(暗) GBK 原文全文 + 明暗差异表 + §1 逐条条款核对表 A1-I1 22 条（实现入口+真实测试名）+ §2 差异清单 + §3 用户裁决 + §4 诚实边界 |
| `SDD_WORKFLOW.md` | **正向开发约定 · Spec-Driven**——三份规格文件职责、6 条写规格硬规则、4 项机器门禁、工作流顺序、判据质量红线 |
| **开发规范** | `CODE_STYLE.md`(179, 假绿四型/JNI反射/链接安全) / `GAME_DEV_GUIDELINE.md`(221) / `PIPELINE.md`(221, 四段流水线) |
| **经验库** | `EXPERIENCE_LOG.md`(7483, 单一经验源) / `RUST_IDIOM_REFACTOR.md`(190) |
| **对齐/UI** | `UI_COMPARE.md`(563) / `AUDIT_LAYOUT_ALIGN.md`(1353) / `UI_BUTTON_LEDGER.md`(203) / `UI_SELF_DRAWN_AUDIT.md`(155) / `BUSINESS_COVERAGE_MATRIX.md`(164) / `ASSET_PROVENANCE.md`(29) / `uicmp/`(25 PNG 原版对照) |
| **渲染** | `WGPU_RENDER_DESIGN.md`(129) |
| **审计纪律** | `AUDIT_CHECKLIST.md`(94, D1-D8 八域+纪律) / `AUDIT_BUTTONS.md`(67) / `BUSINESS_RISK_LEDGER.md`(76) / `FUZZ_PENETRATION.md`(+`REVERSE_HISTORY.md` 归档段) |
| **设备/工具** | `RS_DELIVERY_CHECKLIST.md`(181) |
| **索引** | 本文件（纯正向；逆向资料已删除，历史索引见 `REVERSE_HISTORY.md`） |

## 4. 审计台账 `rev64/forward/audit/`（40 md / 12,214 行）
- 根：`AUDIT_DEEP_39.md`(39 真问题) / `AUD_RUST_2026_11_22.md`(33) / `AUD_PENETRATION_2026_11_22.md`(25)
- `r2/`：`AUD_AUTO.md`(5771) / `AUD_RULES.md`(1072) / `AUD_BUILD_PKG.md`(936) 等
- `r3/`：`AUD_1000.md`(1534, B01-B10 千条台账)
- `r4/`：`AUD_ALIGN_R1..R26.md`（26 轮对齐审计，每轮约100条，R26 最新）+ 覆盖矩阵
- **`pipeline/`：对抗审计流水线（99 轮 × 100 候选，`BRIEF_01..99.md` + `ROUND_XX.md`），本轮新增**

## 5. 正向工具 `rev64/tools/`（约 60 个正向相关 / 共 216）
| 类别 | 工具 |
|---|---|
| Rust 总入口/门禁 | `rust_all.sh`(一键全量) / `game_dev_pipeline.sh`(G0-G7 总入口) / `rebuild_rust_apk.sh` / `real_device.sh` / `patch_rust_app_guards.sh` |
| **纯正向门禁** | `forward_purity_check.py`(代码/文档层) / **`reverse_purity_check.py`(全仓结构层：禁逆向产物·工具·依赖回流 + 禁悬空引用)** / `ui_control_audit.py` / **`ui_source_check.py`(UI 出处溯源：2026-12-07 用户"所有UI都要有出处和证明"，防无出处元素回流)** |
| 真值对齐 | `gen_ai_score_bridge_test.py` / `layout_align_check.py` / `geometry_const_check.py` / `event_code_map_check.py` / `magic_number_audit.py` |
| UI/像素判据 | `ui_static_cmp.py` / `ui_truth_verify.py` / `ui_pixel_diff.py` / `ui_icon_pos_check.py`(像素位置) / `ui_offline_check.py` / `ui_color_check.py` / `render_pixel_check.py` |
| 蓝图生成 | 21 个 `make_*_atlas.py`（UI 文字图集烘焙）|
| C src_rs 周期 | `rs_cycle.sh` / `rs_logic_align.sh` / `rs_ui_verify.sh` / `rebuild_rs_apk.sh` / `align_gate.sh` |
| **审计流水线** | `adversarial_audit_pipeline.sh`（100 轮编排）|
| **工具清单** | `rev64/tools/TOOLS.md`（唯一权威清单，逆向专用工具已删）|

## 6. 交付物 `dist/`
- `phase_rs_rust.apk`（27MB，md5 `5b30e2ea…`，包名 com.qwsaeda.junqirs，arm64 so `4e50913b…`，v1+v2+v3）
- phase0-3.apk（四阶段）、`MANIFEST.md`（57 行，哈希基准 + 真机五判据）

## 规模汇总
| 类别 | 文件 | 行 |
|---|---|---|
| Rust src | 27 | 7,562 |
| Rust tests/examples | 4 | 530 |
| C src_rs | 71 | 57,615 |
| C dark_align | 86 | 9,435 |
| docs_rs | 24 md + 25 PNG | 12,751 |
| audit | 40 md | 12,214 |
| 正向工具 | ~60 | — |
| **合计** | — | **~100k 行正向代码+文档** |
