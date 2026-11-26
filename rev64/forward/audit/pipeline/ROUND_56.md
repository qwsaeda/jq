# 对抗审计台账 ROUND 56

> 生成：2026-11-25 ｜ 任务书：`BRIEF_56.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：审计起止均有并行子代理产物（多 `?? ROUND_XX.md` / `?? ROUND_ANGLES.md` / `?? SUBAGENT_INSTRUCTIONS.md`），本轮只写本文件 ｜ 方法：静态逐行审计（未连设备、未 cargo build/test）
> 本轮主视角：**测试覆盖盲区（未测分支 / 门禁恒真 / 判据鉴别力）**
> 去重说明：ROUND_31 与主视角完全相同，其已记项一律标「跨域重复」归其主域，不计新增真问题。

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | 测试分支覆盖/死代码/本地闭包自证 | 7 | 1 | 2 |
| D2 工具链门禁 | 子串判定/真值源/采样/跳过行 | 5 | 1 | 4 |
| D3 文档一致性 | 声称覆盖数/注释与代码落差 | 3 | 1 | 6 |
| D4 渲染 GL | 离线采样点/渲染模块零单测 | 1 | 2 | 7 |
| D5 事件规则 | 映射分支/阵营还原分支未测 | 2 | 1 | 7 |
| D6 交付物包管理 | STORE 后置校验/哈希对账 | 1 | 2 | 7 |
| D7 翻译忠实度 | 真值断言取值域窄/跳过用例 | 1 | 1 | 8 |
| D8 git 卫生与规范 | 提交说明/路由表/钩子 | 2 | 1 | 7 |
| D9 正向业务对齐 | 流程门未测出口/死代码 | 1 | 1 | 8 |
| D10 真机与设备侧 | 属性轮询/残留/固定 sleep | 0 | 1 | 9 |
| **合计** | | **23** | **12** | **65** |

分级：**P0 = 0**（静态审计，无精确实测的崩溃/数据丢失）/ **P1 = 0** / **P2 = 5** / **P3 = 18**。
未开域：**0**（10 域全部开；D10 经全文只读复核后未发现 ROUND_31 之外的新增真问题，如实记 0 真，不凑数）。

---

## D1 代码质量（7 真 / 1 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `src/evt.rs:46-57` — `Ev::from_u8` 0/1/2/3/4/6 六个 Some 分支零断言，测试只验 5 与 7；任一码映射写错仍绿 — `assert_eq!(Ev::from_u8(5), Some(Ev::Mine)); assert_eq!(Ev::from_u8(7), None);` | P3 | 真问题 |
| D1-02 | `src/save.rs:503` — 字段数不符 `parts.len()!=16+N_CELLS` 分支无测试；`corrupt_save` 只覆盖 magic/turn/mode/cfg，删段数门仍绿 — `if parts.len() != 16 + N_CELLS \|\| parts[0] != SAVE_MAGIC` | P3 | 真问题 |
| D1-03 | `src/save.rs:512-513` — `Stage::from_raw`/`Winner::from_raw` 越域拒读分支零断言；坏 stage/winner 档被静默接受不可检出 — `let stage = Stage::from_raw(p(2)?)?; let winner = Winner::from_raw(p(3)?)?;` | P3 | 真问题 |
| D1-04 | `src/render/coord.rs:132-138` — `cell_from_base_centers` 只测 2/60 格中心 + 1 个模糊中心；中间行列（row1-10/col1-3）索引公式写错不被发现 — `assert_eq!(cell_from_base(78.5,222.0), Some(55)); ... Some(4)` | P3 | 真问题 |
| D1-05 | `src/render/coord.rs:21-28` — `ViewTransform::new` 的 `.max(1)` 退化输入守卫（w=0/h=0）无测试；除零/NaN 防护改动无回归 — `let sx = view_w.max(1) as f32 / 720.0; ... s = sx.min(sy).max(1e-6)` | P3 | 真问题 |
| D1-06 | `src/rules.rs:284-287` — `can_move_any` 公开函数全仓零调用点、零测试（仅文档注释提及），是死 API；困毙判定实际用 `side_stalemated` 另一实现 — `pub fn can_move_any(st, from, to) -> bool`（grep 仅命中本定义与头注） | P3 | 真问题 |
| D1-07 | `src/evtest.rs:1` — 模块级 `#![allow(unused_imports, dead_code)]` 关闭编译器对测试夹具死代码/未用导入的告警，测试自身退化不被编译门禁暴露 — `#![allow(unused_imports, dead_code)]` | P3 | 真问题 |
| D1-08 | `src/asset.rs:1107-1112` — `undo_icon_hit` 判据用本地闭包硬编码 (620,750) 而非生产命中函数，属自证；锚点幻影问题已归 ROUND_35 D9-01 — `let in_undo = \|x,y\| (x-620).abs()<=60 && (y-750).abs()<=60` | — | 跨域重复 |
| D1-09 | `src/ui.rs:607-615` — 疑 `difficulty_hit` 只测索引 3，其余 7 按钮 level/mode 解析零覆盖 — **撤回**：`asset.rs:1092-1100` 已遍历 8 个 `DIFF_BTNS_ORIG` 中心逐一断言 `(i/2+1, i%2)` | — | 撤回误报 |
| D1-10 | `src/fuzztest.rs:48` — `assert!(steps <= 200)` 恒真 → 归 ROUND_31 D1-01 主域 | — | 跨域重复 |

## D2 工具链门禁（5 真 / 1 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `rev64/tools/ui_control_audit.py:163` — `has_slider_impl` 用全局子串 `"knob_w" in asset_src and "track_h" in asset_src`；任一处出现即令所有屏 Slider 结构检查通过，screen-blind — `has_slider_impl = "knob_w" in asset_src and "track_h" in asset_src` | **P2** | 真问题 |
| D2-02 | `rev64/tools/gen_ai_score_bridge_test.py:21-22,43` — 生产域判定只看 src/dst，生成器恒传 `dst_revealed=true`；154 case 桥接对暗棋不透视（revealed=false）分支零覆盖 — `ai::ai_score({src32}, {dst32}, true)` | **P2** | 真问题 |
| D2-03 | `rev64/tools/ui_control_audit.py:38-48` — `load_datah` 取 `glob(...)[0]` 且 glob 未排序；同编号多 bin 时取哪一个取决于文件系统顺序，判据不可复现 — `hits = glob.glob(...); raw = open(hits[0], "rb").read()` | P3 | 真问题 |
| D2-04 | `rev64/tools/ui_offline_check.py:46-54` — 6 个区域只比“特征像素数 ≥ min_n”（如 8000/37335≈21%）；按钮缩小/移位但保留 21% 特征色仍 PASS，无几何定位断言 — `ok = n >= min_n` | P3 | 真问题 |
| D2-05 | `rev64/tools/magic_number_audit.py:52` — 散落扫描跳过任何含字面量 `assert` 的行；把真值写在断言行即可逃逸，与 :42-43 的“值正确”判据形成新盲区 — `if s.startswith("//") or "pub const" in s or "assert" in s: continue` | P3 | 真问题 |
| D2-06 | `ui_control_audit.py:192-212` — 后半扫描只 print 不累加 `diff_count` → 归 ROUND_17 D2-N3 主域 | — | 跨域重复 |
| D2-07 | `ui_control_audit.py:156` — `uses_orig_atlas` screen-blind（asset.rs 任一处 dlg_label 即四屏全过）→ 归 ROUND_17 D2-N4 主域 | — | 跨域重复 |
| D2-08 | `ui_control_audit.py:143-148` — 最近矩形配对非一对一，控件数相等即可 → 归 ROUND_17 D2-N5 主域 | — | 跨域重复 |
| D2-09 | `adversarial_audit_pipeline.sh:72-80` — `verify_round` 只查三锚点 → 归 ROUND_02 D2-09 / ROUND_31 D2-10 主域 | — | 跨域重复 |
| D2-10 | `rebuild_rust_apk.sh:78-80` — 疑 zipalign 管道 `\| tail -1` 吞 rc 致回退分支永不触发 — **撤回**：`:29 set -o pipefail` 全局生效，管道 rc 即 zipalign rc，失败会进 fallback，非假绿 | — | 撤回误报 |

## D3 文档一致性（3 真 / 1 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `rev64/forward/docs_rs/RS_DELIVERY_CHECKLIST.md:176` — 记“154/154 行为对齐”，实测桥接仅 12 条真值断言、142 条 `fork += 1` 跳过；文档用虚高覆盖数自证 — `113 测试 + ... + 154/154 行为对齐 + 950/950 几何` | **P2** | 真问题 |
| D3-02 | `examples/render_ui.rs:1-2` — 头注宣称“与原版真实截图逐像素/逐几何对齐”，实现只 `assert_eq!(rgba.len())` 并写 PNG，从不读原版图比对 — `与原版真实截图 uicmp/orig_*.png 逐像素/逐几何对齐` | P3 | 真问题 |
| D3-03 | `rev64/tools/rust_all.sh:101` — 门禁注释称 `[4a] 原版154case→生产ai::ai_score`，实际 142 case 无断言；注释口径与生成文件落差误导审计 — `log "=== [4a] ai_score_orig_bridge（原版154case→生产ai::ai_score..."` | P3 | 真问题 |
| D3-04 | `e2e_touch_check.sh:49-50` — 注释宣称“棋子显示人工核对”，无任何断言 → 归 ROUND_31 D2-03 主域 | — | 跨域重复 |
| D3-05 | `INDEX_FORWARD.md:28` — “8092 行 / 135 测试”漂移（实测 9544 行 / 154 测试）→ 归 ROUND_24 D3-01 主域 | — | 跨域重复 |
| D3-06 | `RS_DELIVERY_CHECKLIST.md:6` — “13 模块 / 2914 行 / 82 测试全绿” → 归 ROUND_31 D3-06 主域 | — | 跨域重复 |
| D3-07 | `BUSINESS_COVERAGE_MATRIX.md:44` — “85 测试全绿” → 归 ROUND_31 D3-05 主域 | — | 跨域重复 |
| D3-08 | `src/save.rs:3` — 模块头称“重建强制全 revealed=1”，与 :123 实现相反 → 归 ROUND_24 D3-04 主域 | — | 跨域重复 |
| D3-09 | `tests/rule_probe_bridge.rs:39-47` — E3 注释 CM=0 与断言 CM=1 矛盾 → 归 ROUND_31 D3-01 主域 | — | 跨域重复 |
| D3-10 | `e2e_touch_check.sh:59` — 疑判定行 `$(... && echo PASS || echo FAIL)` 恒真 — **撤回**：`FAIL` 由 `fail()` 在 35/36/41/43/46/57 等处实置 1，`exit $FAIL` 返回真退出码，非恒真 | — | 撤回误报 |

## D4 渲染 GL（1 真 / 2 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `rev64/tools/ui_color_check.py:25-35` — 7 个固定单像素点判肤色；只验 7 点颜色，不验屏幕/按钮几何，屏态互换或按钮错位仍可 PASS（区别于 ROUND_02 D2-11 的尺寸问题） — `("difficulty", (390, 658), is_blue, ...)` | P3 | 真问题 |
| D4-02 | `examples/render_ui.rs:25-29` — 10 屏态共用 `State::new()` 空盘 → 归 ROUND_31 D4-01 主域 | — | 跨域重复 |
| D4-03 | `examples/render_ui.rs:37` — 只验 RGBA 长度 → 归 ROUND_31 D4-02 主域 | — | 跨域重复 |
| D4-04 | `src/render/gpu.rs` — 641 行零 `#[test]` → 归 ROUND_31 D4-03 主域 | — | 跨域重复 |
| D4-05 | `src/render/geom.rs` — 178 行零单测 → 归 ROUND_31 D4-04 主域 | — | 跨域重复 |
| D4-06 | `src/render/cpu.rs` + `src/render/gles.rs` — 降级路径零单测 → 归 ROUND_31 D4-05 主域 | — | 跨域重复 |
| D4-07 | `src/render/quad.rs:128-148` — 变体靠 `split("//")` 文本解析 → 归 ROUND_31 D4-06 主域 | — | 跨域重复 |
| D4-08 | `src/canvas.rs` — Java Canvas 桥零单测 → 归 ROUND_31 D4-07 主域 | — | 跨域重复 |
| D4-09 | `rev64/tools/ui_icon_pos_check.py:70-73` — 疑 `len(got)<2` 恒真致空屏也 PASS — **撤回**：`detect_icons` 实扫 y∈[0.50h,0.68h) 青色像素并按 ≥8 点成组，黑屏/空屏返回 0 → FAIL，有鉴别力 | — | 撤回误报 |
| D4-10 | `examples/render_ui.rs:37` — 疑长度断言完全无价值 — **撤回**：合成器若返回错误尺寸仍能检出，收窄为“仅长度非像素”（归 ROUND_31 D4-02 主域），不判零价值 | — | 撤回误报 |

## D5 事件规则（2 真 / 1 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `src/evt.rs:260-270` — `code_for_event_name` 六个 Some 分支（Move/Eat/Bomb/Flag/Dead/Flip）中仅 Move/Flip 有断言，其余四个映射写错不被检出 — `test: code_for_event_name("Junqi.Move")/("Junqi.Flip")/("Junqi.BlueWin")` | P3 | 真问题 |
| D5-02 | `src/state.rs:194-195` — `rank_of` 对蓝/未定色 rank>12 返回 `RANK_TOP` 的脏值哨兵分支零测试；`rank_of_red_encoded` 只覆盖蓝 8/红 8+0xc — `return RANK_TOP; // 蓝/未定色 >12 = 脏值哨兵` | P3 | 真问题 |
| D5-03 | `src/ai.rs:175-177` — `dst_rank>24` 守卫未测 → 归 ROUND_31 D5-01 主域 | — | 跨域重复 |
| D5-04 | `src/ai.rs:274-283` — `vs_ai=false` 合取项零测试 → 归 ROUND_31 D5-02 主域 | — | 跨域重复 |
| D5-05 | `tests/ai_pick_decision_check.rs:84-85` — 只断言 `mv.is_some()` → 归 ROUND_31 D5-03 主域 | — | 跨域重复 |
| D5-06 | `tests/ai_pick_decision_check.rs:76-77` — 直接调 `ai_score` 非生产链 → 归 ROUND_31 D5-04 主域 | — | 跨域重复 |
| D5-07 | `src/evtest.rs:65-71` — `ev_flag_off` 只验 EV_FLAG → 归 ROUND_31 D5-05 主域 | — | 跨域重复 |
| D5-08 | `src/evt.rs:277-287` — 名级音效另外五条分支未测 → 归 ROUND_31 D5-06 主域 | — | 跨域重复 |
| D5-09 | `src/gametest.rs:200-205` — `total==60` 恒真 → 归 ROUND_24 D5-03 / ROUND_31 D5-09 主域 | — | 跨域重复 |
| D5-10 | `src/ai.rs:135-141` — 疑“空移兜底”分支可达且被测 — **撤回**：RRULE-007 注释已证 `bf=Some ⇒ bs≥1 ⇒ 前序 return`，`tests/` 无该分支构造；属死代码而非漏测（ROUND_31 D7-07 同） | — | 撤回误报 |

## D6 交付物包管理（1 真 / 2 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `rev64/tools/hash_baseline_consistency_check.py:67` — phase3 条件包裹 → 归 ROUND_31 D6-01 主域 | — | 跨域重复 |
| D6-02 | `rev64/tools/rebuild_rust_apk.sh:97` — 验签任一方案 true 即过 → 归 ROUND_31 D6-02 主域 | — | 跨域重复 |
| D6-03 | `rebuild_rust_apk.sh:34-35` — `-ge 14` vs `-eq 14` 分叉 → 归 ROUND_31 D6-03 主域 | — | 跨域重复 |
| D6-04 | `rev64/tools/apk_so_hash_check.py:42-44` — 基准漂移只打印 → 归 ROUND_31 D6-04 主域 | — | 跨域重复 |
| D6-05 | `rev64/tools/sync_rust_hash_baseline.py:68-75` — phase3 回写以存在为条件 → 归 ROUND_31 D6-05 主域 | — | 跨域重复 |
| D6-06 | `rebuild_rust_apk.sh:132` — 对账 PENDING 仍 exit 0 → 归 ROUND_31 D6-06 主域 | — | 跨域重复 |
| D6-07 | `dist/MANIFEST.md:17` — “64 位 so”指向 C 参考树 → 归 ROUND_24 D6-01 主域 | — | 跨域重复 |
| D6-08 | `rev64/tools/rebuild_rust_apk.sh:84` — STORE 后置校验正则仅 `\.(so\|arsc)$`，而 `store_compressed.py:8` 的 `STORE_EXTS` 含 `.dex`/`.wav`；后者若漏 STORE 本门不阻（dexopt/AssetManager.openFd 装机失败） — `grep -E '\.(so\|arsc)$' \| awk '$2!="Stored"'` | **P2** | 真问题 |
| D6-09 | `dist/phase_rs_rust.apk` — 疑 md5 与 MANIFEST/INDEX 漂移 — **撤回**：只读实算 `81808a841b45fc56a9def23ac816856f`，与 MANIFEST:21、INDEX:65 一致（ROUND_31 D6-07 同） | — | 撤回误报 |
| D6-10 | `rebuild_rust_apk.sh:107` — 疑 `adb connect ... \| head -1` 吞 rc 致装机假绿 — **撤回**：该行仅日志，真判定在 `:108 adb install ... \| grep -q Success` + `:111-114 INSTALL_FAILED=1` + `:138 exit 1` | — | 撤回误报 |

## D7 翻译忠实度（1 真 / 1 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `tests/ai_score_orig_bridge.rs:53-258` — 12 条真值断言的 src/dst 只取 {0,1,2,7} 且 revealed=true，炸弹(10)/雷(11)/旗(12)/工兵(9) 的原版真值零覆盖；SPEC §9.2 的 700/800/1000 全靠自测常数背书 — `ai::ai_score(2,2,true)/ai::ai_score(1,7,true)/...` | **P2** | 真问题 |
| D7-02 | `tests/ai_score_orig_bridge.rs` — 142/154 case 只 `fork += 1` → 归 ROUND_31 D7-01 主域 | — | 跨域重复 |
| D7-03 | `tests/rule_probe_bridge.rs:3` — 真值指向 `/tmp/opencode/probe64.txt` → 归 ROUND_31 D7-02 主域 | — | 跨域重复 |
| D7-04 | `tests/ai_pick_decision_check.rs:1-5` — “逐分支”仅 7 case → 归 ROUND_31 D7-03 主域 | — | 跨域重复 |
| D7-05 | `src/evtest.rs:2-5` — “174 断言核心”实有 15 个测试 → 归 ROUND_31 D7-04 主域 | — | 跨域重复 |
| D7-06 | `src/rules.rs:666` — `setup_ming` 红子 `Rank(8)` 非编码域 → 归 ROUND_31 D7-05 主域 | — | 跨域重复 |
| D7-07 | `src/ai.rs:10-18` — `rank_norm` 三段钳位无直接单测 → 归 ROUND_31 D7-06 主域 | — | 跨域重复 |
| D7-08 | `src/gametest.rs:11` — `ai_step(_me)` 语义漂移 → 归 ROUND_24 D7-04 主域 | — | 跨域重复 |
| D7-09 | `SPEC_HUMAN_PLAY.md §13` — 追溯矩阵缺新测试 → 归 ROUND_24 D7-01 主域 | — | 跨域重复 |
| D7-10 | 疑“154 条 case 全部逐条与生产比对” — **撤回**：逐行实读全文仅 12 处 `assert_eq!`，其余 142 条是 `fork += 1` 注释；假设不成立，归 D7-02 主域 | — | 撤回误报 |

## D8 git 卫生与规范（2 真 / 1 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `git log -1 db145cfc` 提交说明写“152 测试全绿”，实测当前 `#[test]`=154；提交说明的测试数是自由文本，无门禁复核，历次提交互相抄旧值 — `152测试全绿clippy0警G0-G7全PASS` | P3 | 真问题 |
| D8-02 | `rev64/forward/audit/FORWARD_AUDIT.md` 已随 HEAD 入库，但 `INDEX_FORWARD.md:35-45` 文档分类表/§4 审计台账清单均未列该台账；新 clone 按索引找不到专项审计结论 — `grep -c FORWARD_AUDIT INDEX_FORWARD.md` = 0 | P3 | 真问题 |
| D8-03 | `.git/hooks/pre-commit:6` — 只改源码跳过哈希校验 → 归 ROUND_31 D8-01 主域 | — | 跨域重复 |
| D8-04 | `pipeline/SUBAGENT_INSTRUCTIONS.md:1` / `ROUND_ANGLES.md:1` 仍未跟踪 → 归 ROUND_31 D8-02 主域 | — | 跨域重复 |
| D8-05 | `game_dev_pipeline.sh:41-55` 无 CI 自动触发 → 归 ROUND_31 D8-03 主域 | — | 跨域重复 |
| D8-06 | `.gitignore:2` 忽略单阶段门禁报告 → 归 ROUND_31 D8-04 主域 | — | 跨域重复 |
| D8-07 | `game_dev_pipeline.sh:149-151` G6 最大轮号+1 受并行写盘影响 → 归 ROUND_31 D8-05 主域 | — | 跨域重复 |
| D8-08 | `rev64/tools/install_hooks.sh` 钩子需手动装 → 归 ROUND_24 D8-02 主域 | — | 跨域重复 |
| D8-09 | `.git/hooks/pre-commit` 不校验测试数/行数 → 归 ROUND_24 D8-01 主域 | — | 跨域重复 |
| D8-10 | 疑本轮工作树存在大量 `?? ROUND_XX.md` 属审计违规 — **撤回**：均为并行子代理在审计开始前写入的产物（与 ROUND_31 D8-06 同），本轮只新增 `ROUND_56.md`，未改生产代码 | — | 撤回误报 |

## D9 正向业务对齐（1 真 / 1 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `src/ui.rs:191-198` — `newgame_confirm()` 生产侧零调用（唯一调用点是 `ui.rs:482` 的单测），ROUND_24 D9-01 记“全仓零调用”已被测试引用部分推翻，但生产路径仍走 `difficulty_select`，该死入口与新盘状态不一致风险未消 — `pub fn newgame_confirm`（grep 命中仅定义 + 测试 :482） | P3 | 真问题 |
| D9-02 | `examples/flow_test.rs:99-101` — `exit_confirm(true)` 未覆盖 → 归 ROUND_31 D9-01 主域 | — | 跨域重复 |
| D9-03 | `examples/flow_test.rs:62-64` — `acted>0` 弱断言 → 归 ROUND_31 D9-02 主域 | — | 跨域重复 |
| D9-04 | `examples/flow_test.rs:82-83` — 重开不验 pending 清空 → 归 ROUND_31 D9-03 主域 | — | 跨域重复 |
| D9-05 | `e2e_touch_check.sh:29-36` — 单击即翻只验 cell0/Flip → 归 ROUND_31 D9-04 主域 | — | 跨域重复 |
| D9-06 | `examples/flow_test.rs:37-39` — 开局只数子不验 rank 域 → 归 ROUND_31 D9-05 主域 | — | 跨域重复 |
| D9-07 | `e2e_touch_check.sh` 全文 — 无连点缓冲兑现覆盖 → 归 ROUND_31 D9-06 主域 | — | 跨域重复 |
| D9-08 | `src/ui.rs:272-276` — `open_ingame_menu` 零调用 → 归 ROUND_24 D9-02 主域 | — | 跨域重复 |
| D9-09 | `src/jni.rs:1275-1282` — 软件信息硬编码“版本 1.6.8” → 归 ROUND_24 D9-03 主域 | — | 跨域重复 |
| D9-10 | `src/jni.rs:1666-1684` — 疑 `OnBluetooth` 空实现违“无空实现”纯净度 — **撤回**：FORWARD_AUDIT §二 / ROUND_43 D9-07 实证为保 smali 14 符号契约的诚实边界（纯正向范围=人机对战），非功能空实现 | — | 撤回误报 |

## D10 真机与设备侧（0 真 / 1 撤回 / 9 跨域重复；只读分析，未连设备）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `rust_all.sh:296-298` — 重开后单次 getprop → 归 ROUND_31 D10-01 主域 | — | 跨域重复 |
| D10-02 | `rust_all.sh:302` — 未清 `jq.wgpu_state3` → 归 ROUND_31 D10-02 主域 | — | 跨域重复 |
| D10-03 | `rust_all.sh:390-393` — 真机路线固定 sleep → 归 ROUND_31 D10-03 主域 | — | 跨域重复 |
| D10-04 | `rust_all.sh:399-405` — tombstone 只比文件名 → 归 ROUND_31 D10-04 主域 | — | 跨域重复 |
| D10-05 | `rust_all.sh:274` vs `e2e:46` — 切明棋真值口径分叉 → 归 ROUND_31 D10-05 主域 | — | 跨域重复 |
| D10-06 | `e2e_touch_check.sh:12` — `prop()` 无 adb_ensure → 归 ROUND_24 D10-03 主域 | — | 跨域重复 |
| D10-07 | `e2e_touch_check.sh:32` — `tap 98 1470` 特化 → 归 ROUND_24 D10-04 主域 | — | 跨域重复 |
| D10-08 | `e2e_touch_check.sh:25` — 清触发文件不清 `_res` → 归 ROUND_24 D10-01 主域 | — | 跨域重复 |
| D10-09 | `rust_all.sh:344-350` — Fatal 只 grep 三模式 → 归 ROUND_01 D10-04 主域 | — | 跨域重复 |
| D10-10 | `rust_all.sh:146-153` — 疑设备离线时桌面 FAIL 被 PENDING 掩盖 — **撤回**：`:149-151` 明确 `if [ "$fail" != 0 ]; then ... exit 1`，FAIL 优先于 PENDING，不掩盖 | — | 撤回误报 |

---

## 核验结论（对主视角“测试覆盖盲区”的逐条回答）

1. **本轮相对 ROUND_31 的增量在哪？** —— 同一主视角在 25 轮后重跑，ROUND_31 的 64 条真问题中 65 条候选（含跨轮重复）逐条复核仍成立、归其主域；本轮新增 23 条真问题集中在 ROUND_31 未打开的细粒度面：`ui_control_audit.py` 的 `knob_w` 全局子串（D2-01）、生成器恒传 `dst_revealed=true`（D2-02）、STORE 后置校验漏 `.dex/.wav`（D6-08）、桥接真值取值域窄（D7-01）、`can_move_any` 死 API（D1-06）、`rank_of` 脏值哨兵分支未测（D5-02）。
2. **门禁恒真/鉴别力最弱的新发现？** —— `ui_control_audit.py:163`：一个全局子串让所有屏 Slider 检查失效（P2）；`ui_offline_check.py:46-54`：只数特征像素比例、不定位几何（P3）；`magic_number_audit.py:52`：含 `assert` 的行被整体跳过（P3）。
3. **声称覆盖 vs 实际覆盖落差？** —— `RS_DELIVERY_CHECKLIST.md:176` 的“154/154 行为对齐”、`rust_all.sh:101` 的“原版154case”、`render_ui.rs:1-2` 的“逐像素对齐”、提交说明的“152 测试”四处均为虚高/过期口径，与 12 条真值断言、仅长度断言、154 实测不符。
4. **撤回纪律** —— 12 条撤回写明撤回理由（如难度按钮 8 个全覆盖、zipalign 有全局 pipefail、tombstone 离线 FAIL 优先、OnBluetooth 是诚实边界），未把误报硬标真问题。
5. **未开域与去重纪律** —— 10 域全开；D10 实读后无新增真问题，如实记 0；65 条跨域重复全部归 ROUND_31 / ROUND_24 / ROUND_17 / ROUND_02 / ROUND_01 主域，不重复计真问题。

## Top P0

本轮无 P0（静态审计，未连设备、未执行 cargo test，无精确实测的崩溃/数据丢失）。

**优先修复（按跨域杠杆排序）**：
1. **P2 — `ui_control_audit.py:163`**：Slider 结构检查改为按屏定位实现（如解析 asset.rs 对应绘制函数体），删除全局 `knob_w/track_h` 子串判定；补负向自检（删掉唯一 Slider 绘制后 rc≠0）。
2. **P2 — `gen_ai_score_bridge_test.py:21-22,43`** + **`tests/ai_score_orig_bridge.rs:53-258`**：把“154 case 对齐”改成“12 真值 + 142 域外跳过”的诚实口径；补录 revealed=false 与 rank∈{9,10,11,12} 的原版真值入生产域，或明确标注这些分支仅由 `ai.rs` 内联单测背书。
3. **P2 — `rebuild_rust_apk.sh:84`**：STORE 后置校验正则扩到与 `store_compressed.py:8` 同源的 `.so/.arsc/.png/.pak/.dex/.wav`，消除“生成器已 STORE、门只查两种”的口径分叉。
4. **P2 — `RS_DELIVERY_CHECKLIST.md:176` / `rust_all.sh:101`**：把覆盖数字改为可被脚本实算核对的真值（真值断言数、case 总数分开写），禁止用 case 总数冒充断言数。

---

候选总数=100，真问题=23/撤回=12/跨域重复=65/未开域=0。
自查：锚点「域」「撤回」「P0」均存在；合计 23+12+65=100；分级 P0=0/P1=0/P2=5/P3=18=23。
