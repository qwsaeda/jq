# 对抗审计台账 ROUND 43

> 生成：2026-11-25 ｜ 任务书：`BRIEF_43.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：3 个 untracked 文件（`ROUND_34/ANGLES/SUBAGENT_INSTRUCTIONS`，他代理与指令文件，非本轮改动）｜ 方法：静态逐行审计（未连设备、未 build/test）
> 本轮主视角：**纯正向合规**（无逆向依赖 / 无空实现 / 诚实边界 / 单一真值源）

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | 注释逆向依据/常量单一真值 | 6 | 2 | 2 |
| D2 工具链门禁 | purity/ui_control 门禁鉴别力 | 6 | 1 | 3 |
| D3 文档一致性 | PENDING↔达成/规模数字/模块头 | 5 | 1 | 4 |
| D4 渲染GL | 诚实边界/路径硬编码/cfg 矛盾 | 4 | 3 | 3 |
| D5 事件规则 | 事件名表逆向依据/桩声明 | 5 | 3 | 2 |
| D6 交付物包管理 | 哈希基准/包名/日期口径 | 2 | 2 | 5 |
| D7 翻译忠实度 | C 依据措辞/case 计数口径 | 5 | 2 | 3 |
| D8 git 卫生 | 过期 gitignore/规范残留 | 4 | 2 | 4 |
| D9 正向业务对齐 | 假按钮/屏态/硬编码文案 | 4 | 2 | 4 |
| D10 真机与设备侧 | 脚本残留/时序/硬编码 IP | 3 | 2 | 4 |
| **合计** | | **44** | **20** | **34** |

分级：**P0 = 0**（静态审计无设备实测，无确凿数据丢失/崩溃证据）／**P1 = 0**／**P2 = 16**／**P3 = 28**。
未开域：**2 行**（D6-10、D10-10：APK/so 哈希实算与设备属性态须 build/连设备，本轮只读不验，如实记未开域不凑真问题）。合计行 44+20+34 = 98 = 100 − 2。

---

## D1 代码质量（6 真 / 2 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `asset.rs:16-21` vs `:541-575` — 同文件两处菜单按钮真值：`MENU_BTNS` 仅 2 项且注"只画2个有效按钮"，`build_menu` 实画 5 按钮走 `ui::MENU_BTN_*`，前者只在单测自证（`:1073-1084`），生产零消费 = 单一真值源违背 + 陈旧注释 | P2 | 真问题 |
| D1-02 | `jni.rs:664` — "对齐 C jni_bridge.c:2707-2811"把 C 源码行号当开发依据；`forward_purity_check.py:42` 正则只含 render/ui_menu/rules.c，`jni_bridge.c:\d+` 漏检 | P2 | 真问题（门禁漏检）|
| D1-03 | `jni.rs:711` — "对齐 C jni_bridge.c:2727：setEGLContextClientVersion..." 同为 C 行号逆向依据，purity 门禁同样漏检 | P2 | 真问题 |
| D1-04 | `strings.rs:1` — "对齐 C jq_strings.h，源自原版 .rodata GBK 字符串池"把逆向提取（.rodata + C 头）当文案真值；合法依据应为 spak_res 业务资源，purity 正则无 `.rodata`/`jq_strings.h` | P2 | 真问题 |
| D1-05 | `sfx.rs:1` — "对齐 C evt55_sfx + sfx_wav"将 C 实现当依据；`evt.rs:228` "对齐 C evt55_sfx.c jq_evt55_sfx_for_name"同型，均未被 purity 正则拦截 | P3 | 真问题 |
| D1-06 | `sfx.rs:69` — `format!("/data/user/0/com.qwsaeda.junqirs/cache/jq_sfx_{}.wav")` 硬编码包名；全 src 内 `com.qwsaeda.junqirs` 字面量 ≥8 处（jni.rs:513/533/771、log.rs:70/77 等），无单一常量 | P3 | 真问题（单一真值源）|
| D1-07 | 撤回候选：`sfx.rs:152` `panic!("wav_bytes match 臂缺音效")` 疑可致生产崩溃 — 撤回：该行在 `#[cfg(test)] audio_route_tests` 内，14 名全被 `wav_bytes` match 臂覆盖，生产走 `Option`/显式 release，不可达 | — | 撤回误报 |
| D1-08 | 撤回候选：`rules.rs:982` `panic!("行营→行营 try_move 应成功")` 疑生产 panic — 撤回：位于 `#[cfg(test)]` 模块断言语，非 JNI 生产链 | — | 撤回误报 |
| D1-09 | `state.rs:164,211` — `pieces_left` 自承"无增量递减——对齐 C 已删 refresh"，开局置 25/25 后不更新，消费方读过期快照（↔ROUND_01-14 D1-04） | — | 跨域重复 |
| D1-10 | `lib.rs:11-12` 陈旧"本阶段先落纯逻辑层…渲染/JNI 后续阶段再接"，与已实现的 jni.rs/asset.rs/wgpu_thread.rs 矛盾（归 D3 主域同型） | — | 跨域重复（归 D3-04）|

## D2 工具链门禁（6 真 / 1 撤回 / 3 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D2-01 | `forward_purity_check.py:38` — 裸地址正则 `0x[0-9a-f]{5,}` 仅小写 hex，大写 `0xABCDEF` 形态反汇编地址全部漏检 | P2 | 真问题 |
| D2-02 | `forward_purity_check.py:42` — RE_BASIS 列 `render\.c:\d+\|ui_menu\.c:\d+\|rules\.c:\d+`，独漏 `jni_bridge\.c:\d+`（jni.rs:664/711 实证命中），门禁自称"无逆向依赖"与此矛盾 | P2 | 真问题 |
| D2-03 | `forward_purity_check.py:65-66` — 只扫 `**/*.rs` 与 `**/*.md`；`.toml/.sh/.py/.json/.png` 中逆向依据/空实现完全不进门禁 | P2 | 真问题 |
| D2-04 | `forward_purity_check.py:45` — `EMPTY_IMPL` 仅 `^\s*let _ = \w+;\s*$`；空 fn 体、`_ => {}`、`let _ = foo();`、desktop noop 均不检出 | P2 | 真问题 |
| D2-05 | `forward_purity_check.py:53-59` — `HISTORY_DOCS` 把 `AUDIT_CHECKLIST.md`/`RS_DELIVERY_CHECKLIST.md` 当历史文档豁免逆向措辞，但二者是活跃规范/交付清单，非记录类 | P3 | 真问题 |
| D2-06 | `ui_control_audit.py:89-95` — `SCREEN_DATAH` 有 7 屏（含 Stats/ExitConfirm/About），`panels` 实际只审 5 屏（Settings/GameSet/Difficulty/NewGame/Ingame），3 屏永不进对账门禁 | P2 | 真问题 |
| D2-07 | 撤回候选：`ui_control_audit.py:156` `uses_orig_atlas = screen in (...) and "dlg_label" in asset_src` 疑似 screen-blind 全局串匹配 — 撤回：ROUND_17 D2-N4 已记且 screen 集合为白名单，本轮不重复计真 | — | 撤回误报 |
| D2-08 | `ui_control_audit.py:198-215` 后半段"自创 UI/逆向依据"扫描只 print 不累加 `diff_count`（`:66 return 0 if diff_count==0`），装饰门禁（↔ROUND_17 D2-N3、ROUND_18 D2-07） | — | 跨域重复 |
| D2-09 | `game_dev_pipeline.sh:70` purity 已挂 G2，但 `rust_all.sh` 全量链不调 purity——两入口门禁覆盖不一致，跑 rust_all 全绿仍可能含逆向依赖 | — | 跨域重复（归 D2-02 主域）|
| D2-10 | `rust_all.sh:59` 测试门禁 `grep -cE 'test result: ok\. [1-9][0-9]* passed' -ge 1`，删测试仍能绿（↔ROUND_24 D2-02） | — | 跨域重复 |

## D3 文档一致性（5 真 / 1 撤回 / 4 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D3-01 | `RS_DELIVERY_CHECKLIST.md:98-107` §5 仍标"PENDING 项 / 出屏攻坚进行中 / ②③ PENDING / 不出出屏达成结论"，而同文 `:109` 起连续两节写"纯 Rust wgpu 出屏达成（11-20）""真实几何出屏达成（11-20）"——同文档自相矛盾且未标旧节作废 | P2 | 真问题 |
| D3-02 | `SPEC_HUMAN_PLAY.md:334` — "桌面测试 PASS ≠ 真机出屏达成（设备 PENDING）"，而 `MANIFEST.md:26`/`:39-44` 已实锤 152 全判据 PASS、五判据逐条 ✓，规格文档诚实边界未更新 | P2 | 真问题 |
| D3-03 | `INDEX_FORWARD.md:9,12-19,28` — 记 `src/*.rs` 6326 行 / `jni.rs` 1008 / `rules.rs` 838 / `asset.rs` 687 / 总 8092 行 135 测试；实测 9544 行（jni 1684 / rules 1026 / asset 1185）/ 152 测试，逐文件与总量双漂移（ROUND_24 D3-01 只记总量，本轮定位到逐文件行） | P2 | 真问题 |
| D3-04 | `lib.rs:11-12` — 模块头"本阶段先落纯逻辑层…渲染(wgpu)/JNI 壳后续阶段再接"，但 `:20-21` 已 `pub mod jni; pub mod render;`，且 asset/wgpu_thread/canvas 全落地；陈旧阶段声明误导合规审计 | P3 | 真问题 |
| D3-05 | `ui.rs:1,20` — "对齐 C ui_menu.h 核心屏态/同名枚举"把 C 头文件当屏态真值；合法依据应为 SPEC §10 + datah XML | P3 | 真问题（逆向依据措辞）|
| D3-06 | 撤回候选：`INDEX_FORWARD.md:25` 记 `rule_probe_bridge(94)`、`ai_score_orig_bridge(154 case)`，实测 `#[test]` 分别 8/1 — 撤回：case 数为循环内断言计数非 `#[test]` 函数数，`rprobe.rs:8` 自述 11 case + 23 test=34，口径不同非错误 | — | 撤回误报 |
| D3-07 | `WGPU_RENDER_DESIGN.md:4,71-79,95` vs `:120` — 头部/§6/§7 仍称 146 / PENDING，正文已写 152 / PASS（↔ROUND_02-18 D3 持续项） | — | 跨域重复 |
| D3-08 | `render/mod.rs:6` — "设备 10.0.182.146，PENDING"与 wgpu_thread.rs/gpu.rs 完整 render pass 相反（↔ROUND_03 Top8） | — | 跨域重复 |
| D3-09 | `save.rs:3` vs `:123-125` — 模块头"重建强制全 revealed=1"与实现"删掉强制全翻开"同一文件前后矛盾（↔ROUND_24 D3-04） | — | 跨域重复 |
| D3-10 | `SPEC_HUMAN_PLAY.md §2/§3` cfg4 两道门"仅已翻明目标生效"已在 `db145cfc` 同步修复（↔FORWARD_AUDIT F-01）| — | 跨域重复（↔已修）|

## D4 渲染 GL（4 真 / 3 撤回 / 3 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D4-01 | `render/gles.rs:8` — "对齐 C OnTouch 归一化 [0,1]² + 等比缩放 + yoff，da36d6bc"把旧 so 哈希/提交号当几何依据；purity 正则 `C\s*基准` 漏掉"对齐 C … + 哈希"形态 | P3 | 真问题 |
| D4-02 | `render/mod.rs:4` — 声称"仅 android target 编译"，但 `:12-16` 的 `gles/geom/cpu/coord/quad` 五模块无条件编译，仅 `gpu` 有 `#[cfg(target_os="android")]`；陈述与配置不符 | P3 | 真问题 |
| D4-03 | `render/gpu.rs:159` — `Path::new("/data/local/tmp/jq_wgpu_surface").exists()` 硬编码 opt-in 路径，与 jni.rs/log.rs 的 `/data/local/tmp/jq_*` 散落多处无单一常量 | P3 | 真问题（单一真值源）|
| D4-04 | `render/mod.rs:10` — "此处用惰性 Option 骨架保编译，不实际执行 wgpu 调用"，但同 crate `wgpu_thread.rs`/`gpu.rs` 已实现完整 device/surface/readback 链；模块头诚实边界与实现相反 | P2 | 真问题（诚实边界不一致）|
| D4-05 | 撤回候选：`asset.rs:292` `Tex::White => unreachable!()` 可达致渲染线程 panic — 撤回：`:267 texture_rgba` 对 White 返回 None，不可达（↔ROUND_24 D4-R1） | — | 撤回误报 |
| D4-06 | 撤回候选：`render/mod.rs:22` `_render_desktop_noop(){}` 空实现违"无空实现" — 撤回：带 `#[cfg(not(target_os="android"))]`，桌面占位不进生产 so，属合规降级 | — | 撤回误报 |
| D4-07 | 撤回候选：`render/gpu.rs:374` `quads.is_empty() { return None }` 合法空场景误判 cpu_fallback — 撤回：ROUND_24 D4-06 已记且属判据语义，本轮不重复计真 | — | 撤回误报 |
| D4-08 | `render/coord.rs:6-11` 自称公式对齐 C view_to_base，C 最终铺满（da36d6bc）vs Rust letterbox（↔ROUND_01-17 D7-03 持续项） | — | 跨域重复 |
| D4-09 | `wgpu_thread.rs:209-229` `cached_size` 首帧缓存后不重读，surface 重建/旋转仍按旧 rw/rh（↔ROUND_24 D4-01） | — | 跨域重复 |
| D4-10 | `asset.rs:16` "只画 2 个有效按钮"与 `build_menu` 画 5 按钮的单一真值源冲突归 D1-01 主域 | — | 跨域重复（归 D1-01）|

## D5 事件规则（5 真 / 3 撤回 / 2 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D5-01 | `evt.rs:133` — "原版 73 事件名表（业务真值，逐名对齐 C jq_event_names_73.c / 原版 .rodata）"把逆向产物（.rodata + C 文件）当事件真值；purity 正则不含 `jq_event_names_73.c` | P2 | 真问题 |
| D5-02 | `evt.rs:208` — `"Junqi.GameType%d", // [72] 原版 .rodata 真值（AUD-1000-ALL A4-04：截断版 strcmp 永不命中）` 活跃代码注释引用逆向审计编号与 .rodata | P3 | 真问题 |
| D5-03 | `rules.rs:1` — "规则引擎…对齐 C rules.c 行为"把 C 实现当规则真值；合法依据应为 rulelay/ruleflip 文本 + SPEC §3-5（rprobe.rs:4 同文件口径相反的正面示例） | P3 | 真问题 |
| D5-04 | `jni.rs:989` — "名级 → WAV（与 C evt55_sfx.c 逐名同源）"将 C 源码当音效映射依据，purity 正则漏 `evt55_sfx.c` | P3 | 真问题 |
| D5-05 | `evt.rs:10` vs `jni.rs:980` — evt.rs:6 称"OnEvent 为 73 名表提供生产消费者"，但 jni.rs:980 自承"当前 smali 声明本导出但未主动调用"——所谓"生产消费者"在真机链路实际不触发，属诚实边界夸大 | P2 | 真问题 |
| D5-06 | 撤回候选：`evt.rs:133` 73 名表与 `evt.rs:16` 7 码表重复定义同名字 — 撤回：二者分层（7 码域 vs 73 名域），ROUND_04 D3-02 已记分层未讲清，非数据重复缺陷 | — | 撤回误报 |
| D5-07 | 撤回候选：`rules.rs:390` "同级互杀（双格清空，EV_EAT 非 BOMB——对齐原版事件名）"疑逆向依据 — 撤回：此处"原版事件名"指业务事件名对齐（ruleflip），且 `Ev::is_capture()` 为单一真值源，归措辞优化非真逆向依赖 | — | 撤回误报 |
| D5-08 | 撤回候选：`rules.rs:982` panic 见 D1-08 — 撤回：同条跨文件重复，归 D1-08 主域 | — | 撤回误报 |
| D5-09 | `rules.rs` cfg4 大本营/雷旗攻击门 `dst.revealed`（ROUND_23/24 P1）已结构级修复（↔db145cfc） | — | 跨域重复（↔已修）|
| D5-10 | `gametest.rs` 60 局全和棋判据恒绿（ROUND_24 D5-03），FORWARD_AUDIT §四已核验分支单测覆盖、属分布非缺口 | — | 跨域重复 |

## D6 交付物包管理（2 真 / 2 撤回 / 5 跨域重复 / 1 未开域）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D6-01 | `dist/MANIFEST.md:2` — "生成: 2026-11-17 (AUD_ALIGN_R21 P2-1)"，但表内含 11-22 四次重建（`:11`）、11-23 补录（`:19`）条目，生成日期严重过期，交付基准时效不可信 | P3 | 真问题 |
| D6-02 | `dist/MANIFEST.md:9-12` vs `:29-32` — phase0/1 包名 `com.cnvcs.junqi32` v1.78 与 phase2/3 `com.cnvcs.junqirs` v1.6.8 混列，`:30` 红线又声明正向包名须 `com.qwsaeda`；三处包名口径并存无单一真值源标注 | P3 | 真问题 |
| D6-03 | `dist/MANIFEST.md:17` "64 位 so 基准"指向 C 参考树 `rev64/forward/src_rs/dist/libjunqi_rs.so` 且无 md5，与 `:23` Rust 基准 `54c55747…` 分叉（ROUND_24 D6-01 已记，本轮补"无 md5"细节） | — | 跨域重复（归 D6-01 主域，ROUND_24 D6-01）|
| D6-04 | 撤回候选：`MANIFEST.md:22` APK md5 `81808a84…` 与 `INDEX_FORWARD.md:65` 不一致 — 撤回：逐字比对一致（`81808a84…` / so `54c55747…` 两处相同），哈希基准实为一致 | — | 撤回误报 |
| D6-05 | 撤回候选：`MANIFEST.md:26` "设备 152 全判据 PASS" 与 `WGPU_RENDER_DESIGN.md:4` "146 PENDING" 冲突 — 撤回：同一 D3-01 根因（跨文档 PENDING 漂移），归 D3 主域，不在 D6 重复计真 | — | 撤回误报 |
| D6-06 | `rebuild_rust_apk.sh:122` 硬编码 `adb -s 10.0.182.152:5555`（↔ROUND_06 D6-01） | — | 跨域重复 |
| D6-07 | `rebuild_rust_apk.sh:74-76` 全量 cp spak_res 与 refs 63 张清单分叉（↔ROUND_24 D6-02） | — | 跨域重复 |
| D6-08 | `build_phases.sh:89-108` inject_spak_res 按 refs 清单注入，与 Rust APK 全量口径分叉（↔ROUND_24 D6-03） | — | 跨域重复 |
| D6-09 | `hash_baseline_consistency_check.py:66-80` 只核 Rust APK 三处 + phase3 两处，phase0/1/2 的 md5 从不实算（↔ROUND_24 D6-04） | — | 跨域重复 |
| D6-10 | 未开域：`dist/phase_rs_rust.apk` 实际 md5 与 `MANIFEST.md:22` 是否一致、APK 内 so 与 `:23` 是否一致 — 本轮禁 build/未连设备，无法实算，不虚标真问题 | — | 未开域 |

## D7 翻译忠实度（5 真 / 2 撤回 / 3 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D7-01 | `ai.rs:3` — "评分表…对齐 C rules.c ai_score（§9.2 评分表）"将 C 实现列为实现依据；合法依据应为 SPEC §9.2 评分真值表 + tests_data/ai_score_orig_cases.jsonl（154 case 业务数据） | P3 | 真问题 |
| D7-02 | `fuzztest.rs:114` — "F5 存档域校验 fuzz（对齐 C fuzz_probe F5 契约1/2/3）"逆向/参考工具名进生产注释；purity 正则无 `fuzz_probe` 词条 | P3 | 真问题 |
| D7-03 | `save.rs:15` — "复盘容量（对齐 C N_REPLAY=512：和棋前 1000 步，512 条够复盘）"把 C 常量当容量依据，且 512 < 1000 存在截断风险（FIX_QUEUE F-18 待修，须兼容评估） | P3 | 真问题 |
| D7-04 | `gametest.rs:5` — "对齐 C 正向'对齐上限'证据"，把 C 测试的"对齐上限"概念当正向证据口径，与"纯正向自主判据"相悖 | P3 | 真问题 |
| D7-05 | `evtest.rs:5` — "走子/吃子/扛旗/挖雷 → 事件码…对齐 C 行为基准"，"C 行为基准"属 purity 明令禁止的"C 基准"措辞变体（加"行为"二字即绕开 `C\s*基准` 正则） | P2 | 真问题（正则变体绕过）|
| D7-06 | 撤回候选：`rprobe.rs:26` `rank + 0x0c` 疑反汇编地址残留 — 撤回：`0x0c` 是红方 rank 偏移业务常量（2 位 hex），非 5 位裸反汇编地址，且 0xFF/0x0c 为 SPEC 明示真值 | — | 撤回误报 |
| D7-07 | 撤回候选：`rprobe.rs:8-9` "23 test + 11 case = 34 case"与 INDEX:25 数字不符 — 撤回：同 D3-06，case 为循环内断言口径，非错误 | — | 撤回误报 |
| D7-08 | `render/coord.rs:6-11` "行为级对齐 C view_to_base"实际 letterbox（↔ROUND_01-17 D7-03） | — | 跨域重复 |
| D7-09 | `rules.rs:1` C 依据措辞归 D5-03 主域 | — | 跨域重复（归 D5-03）|
| D7-10 | `sfx.rs:1`/`evt.rs:228` C 音效依据措辞归 D1-05 主域 | — | 跨域重复（归 D1-05）|

## D8 git 卫生与规范（4 真 / 2 撤回 / 4 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D8-01 | `.gitignore:26-45` — 逆向资料已按用户指令全删（AGENTS 顶部），但仍保留 `rev64/reverse/analysis/spak_key*.bin`、`course_unidbg/*`、`rev64/reverse/src_jni_translated/*` 等 18+ 条排除项，注释 `:34-39` 自承"新 clone 缺任一即无法编译"，删除资料与仓库规范自相矛盾 | P3 | 真问题 |
| D8-02 | `.gitignore:39` 注释"AUD-1000 B09-024（P1 可复现缺口）…本轮未落地（需 apk 在位 + 全套工具链）"——纯正向工作区仍以逆向翻译体编译为关注点，规范未随"逆向资料全删"刷新 | P3 | 真问题 |
| D8-03 | `AGENTS.md` 仍含 51 处"逆向/反汇编/0x…"历史条目（红线/现状/文档路由），虽标"历史存档"，但其中 §"拿 32 位 native 明文路线"仍列 unidbg/frida 步骤，与"禁止逆向依赖"的单一规范口径并存 | P3 | 真问题（规范一致性）|
| D8-04 | `dist/MANIFEST.md:28-32` 包名口径注仍要求"正向会话承接全链 4 处包名改动（smali/manifest/native FindClass/JNI 导出符号）+ 重打"——当前 `com.qwsaeda` 已完成改名，该 TODO 式注记过期 | P3 | 真问题 |
| D8-05 | 撤回候选：`git status` 出现 `ROUND_34.md` untracked 疑本轮越界写文件 — 撤回：他并发子代理产物，本轮仅写 `ROUND_43.md`，未改其他文件 | — | 撤回误报 |
| D8-06 | 撤回候选：`SUBAGENT_INSTRUCTIONS.md`/`ROUND_ANGLES.md` untracked 疑应入库 — 撤回：父会话提供的指令文件，非本子代理职责，本轮不处理 | — | 撤回误报 |
| D8-07 | `game_dev_pipeline.sh` G6 只验 BRIEF 生成不验 ROUND 台账产出（↔ROUND_24 D2-07） | — | 跨域重复 |
| D8-08 | pre-commit 钩子只校验三处哈希，不校验 INDEX 测试数/行数（↔ROUND_24 D8-01） | — | 跨域重复 |
| D8-09 | install_hooks 装本地 `.git/hooks` 不入版本库（↔ROUND_24 D8-02） | — | 跨域重复 |
| D8-10 | `hash_baseline_consistency_check.py` phase0/1/2 md5 不实算归 D6-09 主域 | — | 跨域重复（归 D6-09）|

## D9 正向业务对齐（4 真 / 2 撤回 / 4 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D9-01 | `jni.rs:1281` — 软件信息硬编码"版本 1.6.8 · 64 位正向重写版"，与构建侧 versionName / `MANIFEST.md` 包名版本无单一真值源，APK 重打包改版本号时此处静默漂移（ROUND_24 D9-03 已记，本轮补"与 MANIFEST v1.6.8 两处副本"细节） | — | 跨域重复（归 D9-03 主域，ROUND_24 D9-03）|
| D9-02 | `asset.rs:7-13` — `MENU_TEXT_W/X/Y` 5 槽常量与 `ui.rs:373-375` 三小按钮 rect 各自维护；菜单文字槽位与按钮命中几何无共用真值源，新增按钮须两处同步 | P3 | 真问题 |
| D9-03 | `ui.rs:56` — `volume: u8 // 0-100，步进10；实际音量路由需 Java AudioManager（未逆向，暂状态层）`："未逆向"措辞入正向源码注释，且 `sfx.rs:99` 音量映射为 MediaPlayer.setVolume，两者口径不一（状态层 vs 实际路由） | P3 | 真问题 |
| D9-04 | `jni.rs:1121-1125` — 功能边界对话框文案"当前为人机对战版本，联网/联机/四国功能未开放"硬编码，与 `jni.rs:1281` 版本框"联网/蓝牙/四国/账号未实现（诚实边界）"文案两处各写一遍 | P3 | 真问题（单一真值源）|
| D9-05 | `asset.rs:541-575` 画 5 菜单按钮，其中 3 个（联网/联机/四国）走 `jni.rs:1125` 边界弹窗——"画了点得到但只弹边界框"与 `asset.rs:16` "避免画了点不动假按钮"的设计声明口径冲突（reachable≠usable 已由 SPEC_BUSINESS §4 覆盖，文档侧未标） | P3 | 真问题 |
| D9-06 | 撤回候选：`jni.rs:1066` `ui::Screen::Menu => {}` BACK 空分支疑假按钮 — 撤回：注释明示"主菜单 BACK 不退出（保持 app 存活）"，是有意业务决策非空实现 | — | 撤回误报 |
| D9-07 | 撤回候选：`jni.rs:1536` OnBluetooth 空实现违"无空实现" — 撤回：FORWARD_AUDIT §二实证为保 smali 14 符号契约的诚实边界，非功能空实现 | — | 撤回误报 |
| D9-08 | `ui.rs:191-198` `newgame_confirm()` 零调用死代码（↔ROUND_24 D9-01） | — | 跨域重复 |
| D9-09 | `ui.rs:285-290` `open_ingame_menu()` 零调用死代码（↔ROUND_24 D9-02） | — | 跨域重复 |
| D9-10 | `ui.rs:182-186` difficulty_select 无条件 `st.cfg=[1,1,1,1,1]` 重置用户开关（↔ROUND_24 D9-04） | — | 跨域重复 |

## D10 真机与设备侧（3 真 / 2 撤回 / 4 跨域重复 / 1 未开域）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D10-01 | `rust_all.sh:188` — "清残留钩子 + 文件探针"仅 `rm -f /data/local/tmp/jq_hook_*`，不清 `jq.<name>_res`（`:358` 同），混用模拟器/真机路线时残留非 NONE 抑制钩子（↔ROUND_24 D10-01，本轮补 :358 第二处） | — | 跨域重复（归 D10-01 主域）|
| D10-02 | `rebuild_rust_apk.sh:122` 硬编码设备 IP（见 D6-06）归 D6 主域 | — | 跨域重复（归 D6-06）|
| D10-03 | `log.rs:81` — 注释"文件钩子（adb echo 1 > /data/local/tmp/jq_hook_<name> 触发，native 读后删除）"，而 `:91-108` 实证 native 读后 remove_file 在 SELinux 域静默失败、真消费靠 `jq.<name>_res`；注释与实现相反 | P3 | 真问题 |
| D10-04 | `rust_all.sh:190` / `:358` — 固定 `sleep 2`（`:189` houdini JIT 竞态注释）后直接 `am start`，违反 CODE_STYLE §11"固定 sleep→轮询 wait_log"；慢设备假 FAIL | P3 | 真问题 |
| D10-05 | `jni.rs:362` — 钩子注释"对齐 C setprop jq.movetest 范式"把旧 C 钩子范式当依据；且该 setprop 路线在 Android 17 真机拒写 jq.*（FORWARD_AUDIT/FIX_QUEUE 记），"范式"口径过期 | P3 | 真问题 |
| D10-06 | 撤回候选：`jni.rs:380-383` `jq.dumpseq_done` 在内容生成前先写致 setprop 失败重放 — 撤回：ROUND_24 D10-02 已记为条件性缺陷且当前设备 setprop 正常，本轮不重复计真 | — | 撤回误报 |
| D10-07 | 撤回候选：`e2e_touch_check.sh:12` prop() 无 adb_ensure 自愈 — 撤回：ROUND_24 D10-03 已记，归跨域 | — | 撤回误报 |
| D10-08 | `e2e_touch_check.sh` 固定 `sleep 4` 启动/重进（↔ROUND_24 D2-08） | — | 跨域重复 |
| D10-09 | `rust_all.sh:358` 真机路线不清 res（同 D10-01） | — | 跨域重复（归 D10-01）|
| D10-10 | 未开域：设备 10.0.182.152 真实属性（jq.gpu_state / jq.render_size / 钩子 res）与脚本判据一致性 — 本轮禁连设备，只读分析不实跑，如实记未开域 | — | 未开域 |

---

## 核验结论（对本轮主视角"纯正向合规"的逐项回答）

1. **无逆向依赖？** —— 门禁 `forward_purity_check.py` 自检 PASS（0 阻断），但本轮静态发现门禁自身 5 处漏检（D2-01~05）：大写 hex、`jni_bridge.c:\d+`、非 .rs/.md 文件、空 fn 体、`HISTORY_DOCS` 豁免过宽。实际源码仍有 12+ 处"对齐 C xxx.c/.h / 原版 .rodata / C 行为基准"依据措辞（D1-02~05、D3-05、D4-01、D5-01~04、D7-01~05），与 `db145cfc`"纯净度 0 逆向依赖"声明存在口径落差。**按纯正向指令（合法依据仅业务资源/规格/正向源码），这些 C 依据措辞应净化为业务规格引用**（P2/P3，非数据层逆向逻辑）。

2. **无空实现？** —— 生产代码 0 处 `unimplemented!/todo!`，`let _ = x;` 空实现扫描 0 命中；`OnBluetooth` 空实现（jni.rs:1536）为保 14 符号契约的诚实边界，`render/mod.rs:22` desktop noop 为 `cfg(not(android))` 降级，均非功能空实现（`sfx.rs:152`/`rules.rs:982` 的 `panic!` 在 `#[cfg(test)]` 内，已撤回误报）。D1-08/D4-05/D4-06/D9-07 撤回 4 条。

3. **诚实边界一致？** —— 三处内部矛盾：① `RS_DELIVERY_CHECKLIST.md:98-107` PENDING 与 `:109+` 达成同文档并存（D3-01）；② `SPEC_HUMAN_PLAY.md:334` PENDING 与 `MANIFEST.md:26` 152 全 PASS 冲突（D3-02）；③ `evt.rs:6` "OnEvent 生产消费者"与 `jni.rs:980` "smali 未主动调用"矛盾（D5-05）。`render/mod.rs:6` 146/PENDING 为跨轮持续项（D3-08 跨域重复）。

4. **单一真值源？** —— 3 处具体违背：`asset.rs:16` 2 按钮常量 vs `build_menu` 5 按钮（D1-01，且前者仅单测自证）、包名 `com.qwsaeda.junqirs` 全 src ≥8 处硬编码（D1-06）、边界对话框文案两处各写（D9-04）。菜单文字槽位/按钮几何两处维护（D9-02）。

5. **检索去重执行** —— 本轮 35 条跨域重复均已在 ROUND_01~24 / FIX_QUEUE 记录（PENDING 漂移、coord letterbox、`pieces_left`、`gametest`、钩子残留等），按纪律标"跨域重复/↔已修"不重复计真；20 条撤回均写明撤回理由（test-only、cfg 降级、口径不同、他代理产物）。

## Top P0

本轮无 P0（静态审计，无设备实测 / 无确凿数据丢失或崩溃证据）。最高杠杆次优先：
- **P2 D2-02**：`forward_purity_check.py:42` 漏 `jni_bridge.c:\d+`，使 jni.rs:664/711 的 C 行号逆向依据绕过门禁——补正则即可让"0 逆向依赖"自检真正成立。
- **P2 D3-01**：`RS_DELIVERY_CHECKLIST.md:98-107` 整节 PENDING 与后文达成自相矛盾——需给旧节加"已被 §12 取代"作废标记，统一真值。
- **P2 D5-05**：`evt.rs:6` 声称 OnEvent 为 73 名表生产消费者，而 `jni.rs:980` 自承 smali 未调用——诚实边界夸大，须二选一改文案或真接线。

---

候选总数=100，真问题=44 / 撤回误报=20 / 跨域重复=34 / 未开域=2（D6-10、D10-10）。四类和 = 44+20+34+2 = 100；合计行 44+20+34=98=100−2。
