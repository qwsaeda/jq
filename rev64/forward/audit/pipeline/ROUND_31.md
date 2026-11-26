# 对抗审计台账 ROUND 31

> 生成：2026-11-25 ｜ 任务书：`BRIEF_31.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：审计起止均有并行子代理产物（`?? ROUND_ANGLES.md` / `?? SUBAGENT_INSTRUCTIONS.md` / 他轮台账），本轮只写本文件 ｜ 方法：静态逐行审计（未连设备、未 cargo build/test）
> 本轮主视角：**测试覆盖盲区（未测分支 / 门禁恒真 / 判据鉴别力）**

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | 测试代码自身恒真/重复/丢弃返回值 | 8 | 1 | 1 |
| D2 工具链门禁 | 门禁 PASS 条件/负向自检/截图判据 | 7 | 1 | 2 |
| D3 文档一致性 | 测试注释/声称覆盖数与实际不符 | 7 | 1 | 2 |
| D4 渲染 GL | 离线出图门/渲染模块零单测 | 7 | 1 | 2 |
| D5 事件规则 | 规则分支未测/判据只证存在 | 7 | 1 | 2 |
| D6 交付物包管理 | 签名对账/哈希出口/基准漂移 | 6 | 1 | 3 |
| D7 翻译忠实度 | 真值来源/夹具编码/跳过用例 | 6 | 1 | 3 |
| D8 git 卫生与规范 | 钩子触发条件/纪律文件入库/CI | 5 | 1 | 4 |
| D9 正向业务对齐 | 流程门未测分支/缓冲路径 | 6 | 1 | 3 |
| D10 真机与设备侧 | 属性轮询/残留污染/固定 sleep | 5 | 1 | 4 |
| **合计** | | **64** | **10** | **26** |

分级：**P0 = 0**（静态审计，无精确实测的崩溃/数据丢失）/ **P1 = 1** / **P2 = 22** / **P3 = 41**。
未开域：**0**（10 域全部开；D8 实际仅 5 条低等级真问题，如实记少，不凑数）。

---

## D1 代码质量（8 真 / 1 撤回 / 1 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `src/fuzztest.rs:48` — `assert!(steps <= 200)` 与循环条件 `steps < 200` 同义，恒真，不可能检出截断或异常提前退出 — `while st.stage == Stage::Play && steps < 200` / `assert!(steps <= 200, "guard 截断")` | P3 | 真问题 |
| D1-02 | `src/fuzztest.rs:110` — `assert!(n <= 64)` 在 `undo_stack.len()<=64` 与 pop 循环后恒真，测不出错误多弹 — `for _ in 0..70 { ui.push_undo }` / `assert!(n <= 64)` | P3 | 真问题 |
| D1-03 | `src/fuzztest.rs:34` — `assert!(st.turn.is_valid())` 对 enum 类型恒真（:35 注释已承认 Winner 同类断言被删，Side 这条漏删） — `assert!(st.turn.is_valid(), "turn 域（Side enum 类型安全）")` | P3 | 真问题 |
| D1-04 | `src/fuzztest.rs:73-75` — F2 触摸渗透只断言输出 finite，不校验落在棋盘/合法 cell 域；映射整体缩放或平移仍 PASS — `assert!(bx.is_finite() && by.is_finite(), ...)` | P3 | 真问题 |
| D1-05 | `src/fuzztest.rs:83-86` — F3 把 `sfx_for_code(code)` 结果丢弃，只验 `ev_name` 非空；音效映射错配零覆盖 — `let _ = sfx_for_code(code); assert!(!ev_name(code).is_empty())` | P3 | 真问题 |
| D1-06 | `src/fuzztest.rs:89-91` — 73 名表循环丢弃 `name_to_73_index` 结果，任何名字查不到也不 FAIL — `for name in JQ_EVENT_NAMES_73 { let _ = name_to_73_index(name); }` | P3 | 真问题 |
| D1-07 | `src/fuzztest.rs:129-132` — 契约1“零漂移”只比 cells/turn/mode，cfg、winner、moves_since_eat、total_moves 被 validate_state 改写不会被检出 — `&& st.turn == before.turn && st.mode == before.mode` | P2 | 真问题 |
| D1-08 | `src/save.rs:318-319` — 同一 `assert_eq!(st.mines_cleared, [0,0])` 连续重复两次，第二次永远冗余，反映断言复制未复核 — 两行完全相同 | P3 | 真问题 |
| D1-09 | `src/fuzztest.rs:38` — 疑 `rng.next().is_multiple_of(4)` 恒假致随机走子分支永不执行 — **撤回**：xorshift32 输出对 4 取模约 25% 成立，且无常量折叠依据，属误报 | — | 撤回误报 |
| D1-10 | `src/gametest.rs:11` — `ai_step(_me, …)` 参数未消费 → 归 D7-08 主域（ROUND_24 D7-04 已记录） | — | 跨域重复 |

## D2 工具链门禁（7 真 / 1 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `rev64/tools/fuzz_probe_check.py:100-102,123-125` — 7 个 P 渗透面 binary 缺失只打印 PENDING 且 `continue`，不进 `fails`；全部缺失时脚本仍 `判据: PASS` + rc=0，G7/fuzz_all 全绿 — `print('④ %s PENDING...'); continue` / `if not fails: return 0` | **P1** | 真问题 |
| D2-02 | `fuzz_probe_check.py:76-82` — “可复现性 OK”只比较 F1 一行；F2-F5 输出两次不一致仍判可复现 — `f1a = ...startswith('F1 ')[0]` / `if f1a == f1b:` | P2 | 真问题 |
| D2-03 | `rev64/tools/e2e_touch_check.sh:49-50` — 第③步“抓图人工核对”只重定向截图并 echo 路径，无任何自动像素断言，该步不可能 FAIL — `screencap -p >/tmp/e2e_mingqi.png` / `echo "截图...人工核对"` | P2 | 真问题 |
| D2-04 | `e2e_touch_check.sh:56-57` — 判据名“重进不崩”实际只 `pidof` 非空，无 Fatal/tombstone/出屏校验；进程存活但渲染线程崩仍 PASS — `[ -n "$PID" ] && pass "重进 pid=$PID"` | P2 | 真问题 |
| D2-05 | `rev64/tools/game_dev_pipeline.sh:61-68` — G0“需求/设计冻结”只检查 5 个文档 `-s` 非空；文档被截成一行标题或删掉规格条款仍 PASS — `[ -s "$WS/$f" ] \|\| { echo "缺文档"; ok=1; }` | P2 | 真问题 |
| D2-06 | `rev64/tools/gen_align_coverage.py:59-60` — 规则条款表对每条硬写 `✅ 有断言`，不检查任何用例是否引用该条款；条款覆盖矩阵恒绿 — `lines.append(f"\| {i} \| {c[:70]} \| ✅ 有断言 \|")` | P2 | 真问题 |
| D2-07 | `gen_align_coverage.py:41-44` — 注释自承 `git diff --exit-code` 新鲜度校验“由人工/CI 承担”，但仓库无 CI（见 D8-03）；矩阵可长期陈旧且无门禁发现 — `本行至少可 grep 时间戳判"是否再生过"` | P3 | 真问题 |
| D2-08 | `e2e_touch_check.sh:16` — 疑离线时 `prop()` 返回 `adb: device offline` 被当属性值 → 假 PASS — **撤回**：该字符串不可能等于期望值 `cell0`/`Flip`/`menu`，后果是假 FAIL 而非假 PASS；同类假 FAIL 已归 D10 跨域 | — | 撤回误报 |
| D2-09 | `rev64/tools/rust_all.sh:59` — 只要求 ≥1 个 test binary `ok. N passed` → 归 ROUND_24 D2-02 主域（删测试仍绿） | — | 跨域重复 |
| D2-10 | `rev64/tools/adversarial_audit_pipeline.sh:76-78` — `verify_round` 只查“域/撤回/P0”三锚点 → 归 ROUND_02 D2-09 主域 | — | 跨域重复 |

## D3 文档一致性（7 真 / 1 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `tests/rule_probe_bridge.rs:39-47` — 注释头仍写“E3 … CM 0”，正文断言已按真拓扑改为 CM=1；同一 case 真值前后矛盾 — `// E3: … = CM 0` / `assert!(... "E3 真拓扑下 CM=1")` | P3 | 真问题 |
| D3-02 | `fuzz_probe_check.py:3,13` — 模块头与用法说明写“4 变异器”，实际脚本跑 F1-F5 五变异器并打印“5 项全 PASS” — `4 变异器（不含蓝牙）` / `③ 渗透轮判据 5 项全 PASS` | P3 | 真问题 |
| D3-03 | `rev64/tools/fuzz_all.sh:12` 头仍宣称三段 A/B/C + 可选 D，而 `:46-48` 明写 B/C 已删；README 口径与实际执行面不一致 — `B 32 位翻译体渗透面 / C dispatch 表` vs `B/C 逆向渗透面已删` | P3 | 真问题 |
| D3-04 | `gen_align_coverage.py:148` — 自动生成的“覆盖缺口”硬编码“102 条中仅 16 条已实证”，不随分叉矩阵实际数据更新 — `gaps.append("分叉矩阵 102 条中仅 16 条已实证...")` | P3 | 真问题 |
| D3-05 | `rev64/forward/docs_rs/BUSINESS_COVERAGE_MATRIX.md:44` — 仍记“85 测试全绿”，HEAD 实为 152；同一文档 :65/:97/:105 还分别记 94/88/85 — `85 测试全绿 + 真机 5 验证钩子全 PASS` | P3 | 真问题 |
| D3-06 | `rev64/forward/docs_rs/RS_DELIVERY_CHECKLIST.md:6` — 标题仍写“13 模块 / 2914 行 / 82 测试全绿”，与当前 27 文件/152 测试不符 — `## 1. 全栈模块（13 模块 / 2914 行 / 82 测试全绿）` | P3 | 真问题 |
| D3-07 | `src/rprobe.rs:8` — 声明“覆盖 23 个 #[test] + bridge 11 case = 34”，但当前文件实际 `#[test]` 24 个；宣称数与实际数漂移 — `覆盖 23 个 #[test]`（实测 grep -c = 24） | P3 | 真问题 |
| D3-08 | `SPEC_HUMAN_PLAY.md:§2/§3` — 疑“cfg4 门槛未同步 revealed”仍滞后 — **撤回**：HEAD `db145cfc` 提交说明与 diff 显示已改“仅已翻明目标生效、未翻暗子跳过门槛”3 处，读码复核通过 | — | 撤回误报 |
| D3-09 | `INDEX_FORWARD.md:28` — “8092 行 / 135 测试”漂移 → 归 ROUND_24 D3-01 主域 | — | 跨域重复 |
| D3-10 | `rust_all.sh:94` — [4d] 注释声称覆盖 `ui_control_audit` 而该段未调用 → 归 ROUND_17 D2-17 主域 | — | 跨域重复 |

## D4 渲染 GL（7 真 / 1 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `examples/render_ui.rs:25-29` — 所有 10 个屏态都用 `State::new()` 空盘出图，Game/Replay 的棋子 quad 路径离线零覆盖；G3“出图门禁”只证空棋盘 — `let st = State::new();` 在 for 循环外 | P2 | 真问题 |
| D4-02 | `examples/render_ui.rs:30-34` — 唯一断言是 `rgba.len() == 900*1600*4`（由合成器签名保证恒真），无任何像素/色块判据；写 PNG 成功即“渲染门 PASS” — `assert_eq!(rgba.len(), 900 * 1600 * 4, ...)` | P2 | 真问题 |
| D4-03 | `src/render/gpu.rs:1-641` — 641 行 wgpu 真管线（顶点/纹理/错误处理）`grep -c '#\[test\]'` = 0；行为只靠设备属性 `jq.gpu_state`，桌面改动无回归 — 全文无 `#[test]` | P3 | 真问题 |
| D4-04 | `src/render/geom.rs:1-178` — 几何/网格生成 178 行零单测，与“单一真值源”常量改动无自动校验 — 全文无 `#[test]` | P3 | 真问题 |
| D4-05 | `src/render/cpu.rs:1-49` + `src/render/gles.rs:1-33` — CPU 兜底与 GLES20 桥两个模块合计 82 行零单测，降级路径只靠设备截图间接推断 — 两文件均无 `#[test]` | P3 | 真问题 |
| D4-06 | `src/render/quad.rs:128-148` — 纹理变体枚举靠 `split("//")` 文本解析比对；若变体行换成 `/* … */` 注释或新增带注解的行，解析出的变体集失真而门禁仍绿 — `.map(\|l\| l.split("//").next()...)` | P3 | 真问题 |
| D4-07 | `src/canvas.rs:1-90` — Java Canvas 桥 90 行零单测；`CanvasBridge` 数据打包/解包错误在桌面判据中不可见 — 全文无 `#[test]` | P3 | 真问题 |
| D4-08 | `render/gpu.rs` “零单测 ⇒ 渲染完全无门禁” — **撤回**：`rust_all.sh:219-233` 有 `jq.gpu_state=render_ok` + `jq.wgpu_state3=rendering` + 色数 ≥6 三重设备判据；本条收窄为“桌面单测覆盖为零”，不宣称无门禁 | — | 撤回误报 |
| D4-09 | `src/render/coord.rs:113-116` — `in_piece_ellipse` 无条件 true（标“废弃”）→ 归 ROUND_02/03/05/17 已记录主域 | — | 跨域重复 |
| D4-10 | `src/wgpu_thread.rs:209-229` — `cached_size` 首帧后不刷新 → 归 ROUND_24 D4-01 主域 | — | 跨域重复 |

## D5 事件规则（7 真 / 1 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `src/ai.rs:175-177` vs `:248-253` — `dst_rank > 24` 脏目标守卫（RRULE-009）有实现但 `score_dirty_input` 只测 src>24/负值/空源，未测 dst>24；删除该守卫测试仍全绿 — `if dst_rank > 24 { return None; }` / 测试仅 `ai_score(25,8,true)` | P2 | 真问题 |
| D5-02 | `src/ai.rs:274-283` — `ai_enabled` 三合一门控只覆盖 turn 与 stage 两个合取项，`vs_ai=false` 分支零测试 — `st.turn == SIDE_RED && matches!(Stage::Play) && vs_ai` | P3 | 真问题 |
| D5-03 | `tests/ai_pick_decision_check.rs:84-85` — 分支⑤只断言 `mv.is_some()`，未断言 AI 真选了暗子目标（选翻棋同样 PASS）；ROUND_22 D2-N1 修的是“从 None 到 Some”，残留鉴别力缺口 — `assert!(mv.is_some(), "AI 应有候选...")` | P3 | 真问题 |
| D5-04 | `tests/ai_pick_decision_check.rs:76-77` — 注释称“直接验证不透视核心”，但直接调 `ai_score(1,8,false)`，未验证生产 `ai_pick` 传入的 `d.revealed` 取自 state（:73 可改 true 而测试不过） — `assert_eq!(ai_score(1, 8, false), Some(2))` | P3 | 真问题 |
| D5-05 | `src/evtest.rs:65-71` — `ev_flag_off` 只断言 EV_FLAG，stage/winner 留空由另一个测试承担；本 case 无法发现 cfg3 关时的终局收口回归 — 函数体仅 `assert_eq!(ev, Ev::Flag, ...)` | P3 | 真问题 |
| D5-06 | `src/evt.rs:277-287` — 名级音效映射只验 7 个名字；`Junqi.Win`/`Junqi.Lose`/`Junqi.Resign`/`Junqi.GameOver`/`Junqi.Over` 五条分支零断言 — `sfx_for_name("Junqi.BlueWin")` / `sfx_for_name("Junqi.Draw")` 两条 | P3 | 真问题 |
| D5-07 | `src/fuzztest.rs:31-47` — F1 随机对弈无“终局收敛/状态机一致”断言：任何一步 `break`（含错误提前退出）都算通过，测不出“AI 卡住不走” — `} else { break; }` + 仅 `assert!(steps <= 200)` | P2 | 真问题 |
| D5-08 | `src/gametest.rs:47` — 疑 `Winner::None => true` 防御分支可达致统计假绿 — **撤回**：ROUND_10 D5-N1 已证实未收敛局被排除、该 match 臂不可达，且 :100-105 只对 `Stage::Over` 计数 | — | 撤回误报 |
| D5-09 | `src/gametest.rs:200-205` — `assert_eq!(total,60)` 恒真 → 归 ROUND_24 D5-03 主域（HEAD 已裁定转队列） | — | 跨域重复 |
| D5-10 | `src/rules.rs:736-763` — 大本营门补 revealed 的回归 → 归 ROUND_24 D5-01 主域（P1 已修） | — | 跨域重复 |

## D6 交付物包管理（6 真 / 1 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `rev64/tools/hash_baseline_consistency_check.py:67` — phase3 两处核对被 `if os.path.exists(p3_apk) and os.path.exists(MANIFEST)` 包裹；phase3.apk 缺失时整段跳过仍打印“✓ 哈希基准一致” — `if os.path.exists(p3_apk) and os.path.exists(MANIFEST):` | P2 | 真问题 |
| D6-02 | `rev64/tools/rebuild_rust_apk.sh:97` — 验签用 `grep -qE "Verified using v[0-9] scheme .*: true"`，任一方案 v1 为 true 即通过；v2=false（新系统安装失败根因）不被检出 — `grep -qE "Verified using v[0-9] scheme .*: true"` | P2 | 真问题 |
| D6-03 | `rebuild_rust_apk.sh:34-35` — JNI 符号门禁用 `-ge 14`，与 `rust_all.sh:80` 的 `== 14` 分叉；多导出一个符号时 G4 PASS 而 G2 FAIL — `[ "$NSYM" -ge 14 ] \|\| ...` | P3 | 真问题 |
| D6-04 | `rev64/tools/apk_so_hash_check.py:42-44` — `BASELINE` 漂移只打印 `DRIFT` 不置失败码，`return 0 if same else 2` 只看 so/apk 相等；基准过期无人阻断 — `"MATCH" if so_md5 == BASELINE else "DRIFT"` | P3 | 真问题 |
| D6-05 | `rev64/tools/sync_rust_hash_baseline.py:68-75` — phase3 回写同样以文件存在为条件， APK 缺失时既不回写也不报错，与 G4“打包后必须同步”承诺不符 — `if os.path.exists(phase_apk):` | P3 | 真问题 |
| D6-06 | `rebuild_rust_apk.sh:132` — 设备不可达时 so 对账仅打印 PENDING，脚本最终 exit 0；G4“打包交付”在无任何设备证据下仍判定 PASS（与 G5 离线 rc=3 口径分叉） — `log "（设备不可达，对账 PENDING）"` | P3 | 真问题 |
| D6-07 | 疑 HEAD 的 `dist/phase_rs_rust.apk` md5 与 MANIFEST/INDEX 漂移 — **撤回**：只读实算 `md5sum` = `81808a841b45fc56a9def23ac816856f`，与 MANIFEST:21、INDEX:65 一致 | — | 撤回误报 |
| D6-08 | `dist/MANIFEST.md:17` — “64 位 so”基准仍指向 C 参考树 → 归 ROUND_24 D6-01 主域 | — | 跨域重复 |
| D6-09 | `dist/MANIFEST.md:9-12` — phase0/1/2 md5 从不实算 → 归 ROUND_24 D6-04 主域 | — | 跨域重复 |
| D6-10 | `build_phases.sh:89-108` — 按 refs 清单注入与 Rust APK 全量口径分叉 → 归 ROUND_24 D6-03 主域 | — | 跨域重复 |

## D7 翻译忠实度（6 真 / 1 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `tests/ai_score_orig_bridge.rs:7-22,307` — 154 case 中 142 条标“域外”只 `fork += 1` 无任何断言，真值断言仅 12 条；对外宣称“154 case 行为对齐”掩盖 92% 用例零鉴别力 — `assert!(checked >= 12, ...)` / `fork += 1;` ×142 | P2 | 真问题 |
| D7-02 | `tests/rule_probe_bridge.rs:3` — 11 case 的“64 位真值”指向 `/tmp/opencode/probe64.txt`（临时目录、未入库、不可复现）；判据基准不可重建 — `真值来自 /tmp/opencode/probe64.txt（C 64 位探针实跑）` | P2 | 真问题 |
| D7-03 | `tests/ai_pick_decision_check.rs:1-5` — 声称按 C `ai_pick` “逐分支”构造，实际只 7 个 case；`level==1` 的 bf 兜底（ai.rs:108-112）、`ai_score` 返回 None 跳过（:73-76）等分支无对应用例 — `按 C ai_pick 源码逐分支构造局面` | P3 | 真问题 |
| D7-04 | `src/evtest.rs:2-5` — 头注称“移植 C evverify 174 断言核心”，实际仅 15 个 `#[test]`；声称规模无判据核对，删 case 仍绿 — `把 C 正向的"事件契约对齐"证据（evverify 174 断言核心）搬进 Rust` | P3 | 真问题 |
| D7-05 | `src/rules.rs:666` — `setup_ming()` 红子写 `Rank(8)` 而非红方编码 `8+0xc`；与同文件其它夹具（如 :823 `Rank(24)`）口径不一，吃子真值建立在非发货编码上 — `s.cells[30] = Cell { rank: Rank(8), side: SIDE_RED, ... }` | P2 | 真问题 |
| D7-06 | `src/ai.rs:10-18` — `rank_norm` 的三段钳位（>36 / >24 / 原值）无直接单测；中段 25..36 还原 `-0xc` 只被 bridge 的 12 条真值间接覆盖，且 :175 的 dst>24 守卫使其不可达 — `if v > RANK_TOP.0 as i32 + 0x0c { ... }` | P3 | 真问题 |
| D7-07 | `ai.rs:135-141` — 疑“空移兜底”分支可达且被测 — **撤回**：代码注释 RRULE-007 已论证 `bf=Some ⇒ bs>=1 ⇒ 前序 return`，且 `tests/` 无该分支构造，收窄为“死代码而非漏测” | — | 撤回误报 |
| D7-08 | `src/gametest.rs:11` — `_me` 参数与 C `ai_step(me)` 语义漂移 → 归 ROUND_24 D7-04 主域 | — | 跨域重复 |
| D7-09 | `SPEC_HUMAN_PLAY.md:§13` — 追溯矩阵缺新增测试 → 归 ROUND_24 D7-01 主域 | — | 跨域重复 |
| D7-10 | `rule_probe_compare.py --offline` — 4 基线分叉不阻断 → 归往轮 align_gate 主域 | — | 跨域重复 |

## D8 git 卫生与规范（5 真 / 1 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `.git/hooks/pre-commit:6` — 钩子仅在本次提交涉及 `MANIFEST.md`/`INDEX_FORWARD.md`/APK 时才校验哈希；只提交源码/so 变更（哈希基准本应同步）时完全跳过 — `if echo "$STAGED" \| grep -qE 'dist/MANIFEST.md\|INDEX_FORWARD.md\|...'; then` | P2 | 真问题 |
| D8-02 | `rev64/forward/audit/pipeline/SUBAGENT_INSTRUCTIONS.md:1` / `ROUND_ANGLES.md:1` — 审计纪律与视角轮换表仍是未跟踪文件（`git status` 实读 `??`），新 clone 的子代理无统一指令，99 轮流水线不可复现 — `?? rev64/forward/audit/pipeline/SUBAGENT_INSTRUCTIONS.md` | P2 | 真问题 |
| D8-03 | `game_dev_pipeline.sh:41-55` / `G0-G7` — 全部门禁只有手工入口；仓库无 `.github/workflows`（实读不存在），G1-G7 从未在提交时自动触发，所有“全 PASS”依赖人工执行 — `ls -la .github/workflows` 不存在 | P2 | 真问题 |
| D8-04 | `.gitignore:2` — `rev64/forward/audit/GATE_REPORT_G*.md` 被忽略，单阶段门禁报告不入库；历史 PASS/FAIL 证据只能靠提交说明文字，无法复核 — `rev64/forward/audit/GATE_REPORT_G*.md` | P3 | 真问题 |
| D8-05 | `game_dev_pipeline.sh:149-151` — G6 取“最大轮号 +1”推下一轮；当前 ROUND_34/47 已先于 31 写盘（并行子代理），G6 会生成 BRIEF_48 而 ROUND_31 的回路无任务书 — `local last=$(ls ... \| sort -n \| tail -1)` | P2 | 真问题 |
| D8-06 | 疑本轮工作树不 clean 属审计违规 — **撤回**：`?? SUBAGENT_INSTRUCTIONS.md`/`?? ROUND_ANGLES.md` 及他轮台账在审计开始前已存在（并行子代理产物）；本轮只新增 ROUND_31.md，未改生产代码 | — | 撤回误报 |
| D8-07 | `rev64/tools/install_hooks.sh:1-11` — 钩子需 clone 后手动安装 → 归 ROUND_24 D8-02 主域 | — | 跨域重复 |
| D8-08 | `.git/hooks/pre-commit` — 只校验三处哈希不校验测试数/行数 → 归 ROUND_24 D8-01 主域 | — | 跨域重复 |
| D8-09 | `game_dev_pipeline.sh:152-158` — G6 不调用 `--verify`、不验 ROUND 产出 → 归 ROUND_24 D2-07 主域 | — | 跨域重复 |
| D8-10 | `BRIEF_31.md` 已入库但 `ROUND_31.md` 审计期间未产出——G6 口径同样只认 BRIEF → 归 ROUND_24 D2-07 主域 | — | 跨域重复 |

## D9 正向业务对齐（6 真 / 1 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `examples/flow_test.rs:99-101` — “退出确认流程”只调 `exit_confirm(false)`（取消），`exit_confirm(true)` 确定退出分支零覆盖；ROUND_16 D9-N1 的出口清理问题无流程门回归 — `ui.exit_confirm(false); // 取消` | P3 | 真问题 |
| D9-02 | `flow_test.rs:62-64` — “有实际走子”只断言 `acted > 0`，一次动作即通过；40 步循环内死机/困毙/回退均不可见，对“完整对局流程”无鉴别力 — `check(..., acted > 0)` | P3 | 真问题 |
| D9-03 | `flow_test.rs:82-83` — 重开段只验 screen/子数/turn/stage/winner，不验 ROUND_24 D1-02 修复的 `pending_cell`/`selected` 清空；同屏重开残留旧点击在流程门不可见 — `check("重开=Game" ...)` 等五项，无 pending 断言 | P3 | 真问题 |
| D9-04 | `rev64/tools/e2e_touch_check.sh:29-36` — 暗棋单击即翻只验 `cell0` 与 `move=Flip`；不验 revealed 状态、不验其他 cell、不验 AI 应着，翻 A 亮 B 类错配无法由该门检出 — `tap 98 1470` / `[ "$T" = "cell0" ]` / `[ "$M" = "Flip" ]` | P3 | 真问题 |
| D9-05 | `flow_test.rs:37-39` — “开局50子”只数非空 cell，不校验 rank 域与双方 side 分布（红 +0xc、蓝 raw、各 25）；布局写错编码但数量正确仍 PASS — `check(..., piece_count(&st) == 50)` | P3 | 真问题 |
| D9-06 | `e2e_touch_check.sh:1-60` 全文 — 用户曾实测的 AI 延迟窗口连点缓冲（`fcce0f88` / `jq.drain` 钩子）在 E2E 中零覆盖：脚本只做串行单击，未验 pending 兑现或多点连发 — 全文无 `jq.drain`/`drain`/连点 | P2 | 真问题 |
| D9-07 | `flow_test.rs:38-39` — 疑 30 字节布局含 6 个 0 致“开局50子”恒 FAIL — **撤回**：ROUND_09 W-01 已实算为 5 个 0，25×2=50；断言正确 | — | 撤回误报 |
| D9-08 | `flow_test.rs:78-80` — `rules::on_draw` 强制终局 → 归 ROUND_09 D9-N3 主域 | — | 跨域重复 |
| D9-09 | `flow_test.rs:97-98` — 直接 `ui.screen = Screen::ExitConfirm` 绕过输入路径 → 归 ROUND_09 D9-N4 主域 | — | 跨域重复 |
| D9-10 | `src/jni.rs:1666-1684` — 14 JNI 导出无桌面测试 → 归 ROUND_01 D6-07 等往轮主域 | — | 跨域重复 |

## D10 真机与设备侧（5 真 / 1 撤回 / 4 跨域重复；只读分析，未连设备）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `rev64/tools/rust_all.sh:296-298` — “重开后棋盘可交互”只单次 `getprop jq.touch`，其余同类判据均轮询；慢帧下属性尚未写入即假 FAIL（CODE_STYLE §11） — `TC=$(adb shell getprop jq.touch)` 单次读取 | P2 | 真问题 |
| D10-02 | `rust_all.sh:302` vs `:224-225` — 重进前只清 `jq.gpu_state`，未清 `jq.wgpu_state3`；`wait_prop jq.wgpu_state3 rendering` 可能读到上一进程残留值 → 新进程未出屏仍判“出屏成功” — `setprop jq.gpu_state NONE; am force-stop` / `wait_prop jq.wgpu_state3 rendering` | P2 | 真问题 |
| D10-03 | `rust_all.sh:390-393` — 真机路线进对局三步用固定 `sleep 1`/`sleep 2`，与同脚本模拟器段的轮询化改造不一致；慢设备假 FAIL、快设备读到旧屏态 — `input tap $(tap 449 1131); sleep 1` | P2 | 真问题 |
| D10-04 | `rust_all.sh:399-405` — tombstone 判据只比“最新文件名”字符串，不校验 mtime/内容是否为本次进程；同序号覆盖或非本进程 tombstone 均误判 — `if [ "$TOMB_BEFORE" = "$TOMB_AFTER" ]; then` | P3 | 真问题 |
| D10-05 | `rust_all.sh:274` vs `e2e_touch_check.sh:46` — 同一“切明棋”判据一处只收 `1_0`，另一处接受 `1_0|3_0`；难度按钮真值口径分叉致 G5 假 FAIL/E2E 假 PASS 并存 — `wait_prop jq.difficulty 1_0` / `[[ "$D" == 1_0 \|\| "$D" == 3_0 ]]` | P3 | 真问题 |
| D10-06 | 疑 `jq.dumpseq_done` 残留时间戳抑制后续转储 — **撤回**：ROUND_24 D10-R2 已证伪（新 seq≠done 即可触发，E2E 也清 0），本轮不再计真问题 | — | 撤回误报 |
| D10-07 | `e2e_touch_check.sh:12` — `prop()` 无 adb_ensure → 归 ROUND_24 D10-03 主域 | — | 跨域重复 |
| D10-08 | `e2e_touch_check.sh:32` — `tap 98 1470` 900×1600 特化 → 归 ROUND_24 D10-04 主域 | — | 跨域重复 |
| D10-09 | `e2e_touch_check.sh:25` — 清触发文件不清 `jq.*_res` → 归 ROUND_24 D10-01 主域 | — | 跨域重复 |
| D10-10 | `e2e_touch_check.sh:27,55` — 固定 `sleep 4` → 归 ROUND_24 D2-08 主域 | — | 跨域重复 |

---

## 核验结论（对主视角“测试覆盖盲区”的逐条回答）

1. **哪些门禁判据恒真 / 鉴别力不足？** —— 最高杠杆：`fuzz_probe_check.py:100-102,123-125`（P 面全缺仍 rc=0，G7 绿）、`gen_align_coverage.py:59-60`（条款全打 ✅）、`.git/hooks/pre-commit:6`（只改源码跳过哈希校验）、`rebuild_rust_apk.sh:97`（任一签名方案 true 即过）、`examples/render_ui.rs:30-34`（只验 RGBA 长度）。
2. **未测分支集中在哪？** —— ① `ai.rs` 的 dst>24 守卫与 `vs_ai=false`；② `flow_test.rs` 的 `exit_confirm(true)` 与 pending 清空；③ `evt.rs` 名级音效另外五条分支；④ `render/gpu.rs`+`geom.rs`+`cpu.rs`+`canvas.rs` 四个渲染模块零单测；⑤ `ai_score_orig_bridge` 142/154 用例只 `fork += 1` 跳过。
3. **主视角内“声称覆盖 vs 实际覆盖”落差？** —— `fuzz_all.sh:12` 仍宣称 A/B/C 三段；`fuzz_probe_check.py:3` 宣称 4 变异器实跑 5；`evtest.rs:2` 宣称 174 断言核心实有 15 个测试；`rprobe.rs:8` 宣称 23 case 实有 24；`BUSINESS_COVERAGE_MATRIX.md:44` 等文档仍写 85/94/88 测试。
4. **有没有可复现的真问题证据？** —— 有：**D2-01** 由脚本控制流直接可读（PENDING 不进 `fails`，末尾 `if not fails: return 0`），无需设备即可判定；**D7-01** 由生成文件逐行可数（142 处 `fork += 1`、末尾 `checked >= 12`）。二者为本轮最高优先。
5. **未开域与去重纪律** —— 10 域全开；26 条跨域重复全部归往轮主域（ROUND_24 D2-02/D5-03/D6-0x、ROUND_17 D2-17、ROUND_09 D9-N3/N4、ROUND_02 D2-09 等），10 条撤回写明撤回原因，未把误报硬标成真问题。

## Top P0

本轮无 P0（静态审计，无精确实测的崩溃/数据丢失）。

**优先修复（按杠杆排序）**：
1. **P1 — `fuzz_probe_check.py:100-102,123-125`**：P 面 binary 缺失计入 `fails` 或明确以 rc=3 上抛，禁止“全 PENDING + `判据: PASS`”；补一条负向自检（临时移走 binary 验证 rc≠0）。
2. **P2 — `tests/ai_score_orig_bridge.rs:7-22,307`**：142 条域外用例不能只 `fork += 1`；要么给生产函数补域外哨兵断言，要么把对外口径改为“12 条真值断言 + 142 条作用域外跳过”，禁止用 154 虚高数宣称覆盖。
3. **P2 — `.git/hooks/pre-commit:6`**：改为“提交涉及源码/so 时同样校验哈希基准”，或把一致性门禁挂 G1 出口，消除只提交代码绕过同步的窗口。
4. **P2 — `rebuild_rust_apk.sh:97`**：验签必须分别断言 v1 与 v2 均为 true（当前 `v[0-9]` 单数匹配让 v2=false 漏检）。

---

候选总数=100，真问题=64/撤回=10/跨域重复=26/未开域=0。
自查：`grep -cE '^\| *[A-Z][0-9]+-[0-9]+ *\|'` = 100（10 域 × 10 行）；合计 64+10+26=100；锚点「域」「撤回」「P0」均存在。
