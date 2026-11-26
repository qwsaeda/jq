# 对抗审计台账 ROUND 68

> 生成：2026-11-25 ｜ 任务书：`BRIEF_68.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：`?? .../pipeline/{ROUND_ANGLES.md, SUBAGENT_INSTRUCTIONS.md, ROUND_34.md}`（其余 clean）｜ 方法：静态逐行审计（未连设备、未 cargo build/test）
> 本轮主视角：**纯正向合规（无逆向依赖 / 无空实现 / 诚实边界 / 单一真值源）**

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | 代码注释中的逆向/C 依据 / 静默丢弃 | 4 | 3 | 3 |
| D2 工具链门禁 | 纯净度门禁正则/空实现判据盲区 | 3 | 2 | 5 |
| D3 文档一致性 | 诚实边界文档自身陈旧 / 时间戳 | 3 | 2 | 5 |
| D4 渲染 GL | 单一真值源 / 回读丢弃 | 2 | 3 | 5 |
| D5 事件规则 | 事件表逆向来源被业务化 / 审计痕迹入常量 | 3 | 2 | 5 |
| D6 交付物包管理 | 正向清单混列逆向基准 | 1 | 4 | 5 |
| D7 翻译忠实度 | C 参考树当"对齐真值" | 3 | 2 | 5 |
| D8 git 卫生与规范 | 审计治理文件未入库 / 99 轮口径 | 2 | 3 | 5 |
| D9 正向业务对齐 | 生产消费点 C 依赖 / 空实现无边界声明 | 3 | 2 | 5 |
| D10 真机与设备侧 | 设备结论双口径 / 判据恒真风险（只读） | 2 | 3 | 5 |
| **合计** | | **26** | **26** | **48** |

分级：**P0 = 0**（纯静态审计，无设备实测，按纪律不造 P0）／**P1 = 1**／**P2 = 8**／**P3 = 17**。
未开域：**0**（10 域全开；D6 本轮只找到 1 条可复现真问题，如实记少，不把误报硬标真问题）。

---

## D1 代码质量（4 真 / 3 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `asset.rs:576` — 正向代码注释以 C 参考树函数+行号作"真值"依据，纯正向合法依据仅 spak_res / 正向文档 / 正向源码 — `C rs_popup_shell:4024-4110 真值` | P3 | 真问题 |
| D1-02 | `ui.rs:53` — 声音设置三控件决策依据写"原版 .rodata 实证"（逆向字符串池），非 rulelay 业务规则文本 — `原版 .rodata 实证 SoundMgr/SoundConfig/BtnSound` | P3 | 真问题 |
| D1-03 | `strings.rs:1` — 文案表头把逆向 .rodata GBK 池 + C 头文件当真值源，与"原版解包资源"口径混用 — `对齐 C jq_strings.h，源自原版 .rodata GBK 字符串池` | P3 | 真问题 |
| D1-04 | `jni.rs:941` — 兑现 pending 的 `apply_player_cell` 结果被 `let _ =` 吞掉，失败无诊断且 pending 静默丢失 — `let _ = apply_player_cell(env, cell);` | P2 | 真问题 |
| D1-05 | `fuzztest.rs:44-45` — 疑空实现 `let _ = rules::flip/try_move` — 撤回：fuzz 变异器有意忽略结果只探崩溃，非生产控件丢弃 | — | 撤回误报 |
| D1-06 | `jni.rs:69,999,1142` — 疑 sfx `let _ = play` 为空实现 — 撤回：best-effort 音效，紧随 exception_clear，属有意丢弃 | — | 撤回误报 |
| D1-07 | `asset.rs:292` — 疑 `Tex::White => unreachable!()` 可达致 panic — 撤回：`:267 texture_rgba` 对 White 先返 None（ROUND_24 D4-R1） | — | 撤回误报 |
| D1-08 | `jni.rs:629` — board_snapshot 三次独立 with_lock 取撕裂快照 — ROUND_24 D1-01 | — | 跨域重复 |
| D1-09 | `ui.rs:256-269` — restart 同屏 pending_cell 残留（已修）— ROUND_24 D1-02 | — | 跨域重复 |
| D1-10 | `log.rs:157-158` — 同一函数重复 `#[cfg(target_os="android")]` — ROUND_24 D1-03 | — | 跨域重复 |

## D2 工具链门禁（3 真 / 2 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `forward_purity_check.py:34-44` — RE_BASIS 不认 `.rodata` / `C <func>:<行号>` / `C *.c`（无行号）措辞；本轮实跑 rc=0 PASS，而生产代码存在 12 处此类依据注释 — `render\.c:\d+` 仅认文件+行号 | P1 | 真问题 |
| D2-02 | `forward_purity_check.py:45` — EMPTY_IMPL 只匹配 `let _ = \w+;`，漏 `let _ = func(...)`（jni.rs:941）与 `with_lock(|..| {})`（jni.rs:1013/1527） — `^\s*let _ = \w+;\s*$` | P2 | 真问题 |
| D2-03 | `ui_control_audit.py:202-203` — 逆向依据 rev_pat 同样漏 `.rodata`/`C evt`/`rs_popup_shell`/`jq_strings`；`:6` 自承只证"我==我常量"，不证"常量==原版控件" — `inc:\d\|0x…\|game_logic\.c\|C 版\|C 基准` | P3 | 真问题 |
| D2-04 | `forward_purity_check.py:37` — 疑裸 0x 地址仍漏检 — 撤回：ROUND_18 已加 5 位地址正则，前轮负向注入实测 rc=2，本轮复跑基准 PASS | — | 撤回误报 |
| D2-05 | `rebuild_rust_apk.sh:78` — 疑 zipalign 管道吞 rc — 撤回：`:7 set -uo pipefail` 生效（ROUND_34 D2-04 已核） | — | 撤回误报 |
| D2-06 | `rust_all.sh:59` — 测试门禁"至少 1 条 ok"即过，删测试仍能绿 — ROUND_24 D2-02 | — | 跨域重复 |
| D2-07 | `rust_all.sh:337-339` — 钩子写 fail 也被当 PASS — ROUND_24 D2-01 | — | 跨域重复 |
| D2-08 | `game_dev_pipeline.sh:152-158` — G6 只验 BRIEF 生成，不验台账产出 — ROUND_24 D2-07 / ROUND_34 D2-09 | — | 跨域重复 |
| D2-09 | `e2e_touch_check.sh:27,55` — 固定 sleep 4 违反 CODE_STYLE §11 — ROUND_24 D2-08 | — | 跨域重复 |
| D2-10 | `adversarial_audit_pipeline.sh:94` — `grep -cE` 双 "0" 输出致计数失真 — ROUND_34 D2-01 | — | 跨域重复 |

## D3 文档一致性（3 真 / 2 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `WGPU_RENDER_DESIGN.md:4,71-79` — 活跃渲染设计仍写设备 146 / No route to host = PENDING，而 `MANIFEST.md:26` 记 152 五判据全 PASS；诚实边界文档自身陈旧 — `当前 No route to host = PENDING` | P2 | 真问题 |
| D3-02 | `WGPU_RENDER_DESIGN.md:103-105` — 待办指向不存在的 `src/render.rs`，且称 OnTouch 反射"已注释待真机补全"，实测 `jni.rs:1597` 已接线 — `src/jni.rs OnTouch（完整反射已注释，真机补全）` | P2 | 真问题 |
| D3-03 | `MANIFEST.md:2` vs `:14` — 清单头"生成 2026-11-17"但正文"2026-11-23 补录"，交付文档时间戳自相矛盾 — `# 生成: 2026-11-17` / `★ 2026-11-23 补录` | P3 | 真问题 |
| D3-04 | `INDEX_FORWARD.md:9,28` — 疑 6326 行 vs 8092 行自相矛盾 — 撤回：`:9` 仅统计 `src/*.rs`，`:28` 含 render/ + tests/，口径不同非矛盾 | — | 撤回误报 |
| D3-05 | `ui_control_audit.py:6` — 疑"从不断言常量==原版控件"是缺陷声明 — 撤回：工具自承只做几何自证，属诚实边界非缺陷；真问题归 D2-03 | — | 撤回误报 |
| D3-06 | `INDEX_FORWARD.md:28` — 规模/测试数漂移 — ROUND_24 D3-01 | — | 跨域重复 |
| D3-07 | `EXPERIENCE_LOG.md:7857` vs `INDEX_FORWARD.md:28` — 150/135 测试数冲突 — ROUND_24 D3-02 | — | 跨域重复 |
| D3-08 | `SPEC_HUMAN_PLAY.md:271-276` — §9.4 未同步 pending/催办 — ROUND_24 D3-03 | — | 跨域重复 |
| D3-09 | `save.rs:3` vs `:123-125` — 复盘"强制全 revealed"注释与实现相反 — ROUND_24 D3-04 | — | 跨域重复 |
| D3-10 | `SPEC_HUMAN_PLAY.md:187` — 反汇编实证逆向依据（已清）— ROUND_17 D3-N1 / ROUND_18 D3-N2 | — | 跨域重复 |

## D4 渲染 GL（2 真 / 3 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `jni.rs:1655` — `render_size()` 硬编码 (900,1600) 于 jni.rs 而非 coord.rs 唯一真值源；被 `jni.rs:1088`/`wgpu_thread.rs:184` 消费 — `fn render_size() -> (u32, u32) { (900, 1600) }` | P2 | 真问题 |
| D4-02 | `render/gpu.rs:512` — `let _ = self.readback_bytes;` 静默丢弃回读缓冲，失败无诊断 — `let _ = self.readback_bytes;` | P3 | 真问题 |
| D4-03 | `asset.rs:971` — 疑注释中的 `let _ = st;` 是现存空实现 — 撤回：该行是历史修复说明（Info 框已重写），非生产代码 | — | 撤回误报 |
| D4-04 | `render/geom.rs:135-137` / `render/gpu.rs:495` — 疑 map_async 回调 `let _ = tx.send(r)` 吞错 — 撤回：异步 fire-and-forget 有意设计，recv 侧判 None | — | 撤回误报 |
| D4-05 | `WGPU_RENDER_DESIGN.md:104` — 疑 OnTouch 未接线 — 撤回：归 D3-02 主域，不在渲染域重复计真 | — | 撤回误报 |
| D4-06 | `wgpu_thread.rs:209-229` — cached_size 首帧后永不重读 — ROUND_24 D4-01 | — | 跨域重复 |
| D4-07 | `wgpu_thread.rs:121-124` — attach_current_thread 无 detach — ROUND_24 D4-02 | — | 跨域重复 |
| D4-08 | `render/gles.rs:25-28` — button_hit 朴素归一化绕开 ViewTransform（死代码）— ROUND_24 D4-03 | — | 跨域重复 |
| D4-09 | `render/gpu.rs:374` — quads.is_empty 合法空场景误判 GPU 失败 — ROUND_24 D4-06 | — | 跨域重复 |
| D4-10 | `wgpu_thread.rs:300` — 帧末固定 sleep 400ms（≈2.5fps）— ROUND_24 D4-07 | — | 跨域重复 |

## D5 事件规则（3 真 / 2 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `evt.rs:3` — 事件分发模块头把 C 参考树 `evt55_dispatch.c` 当对齐真值，违反纯正向依据三类 — `对齐 C evt55_dispatch.c jq_evt55_count_7code` | P3 | 真问题 |
| D5-02 | `evt.rs:133` — 73 事件名表标"业务真值"却注明"逐名对齐 C jq_event_names_73.c / 原版 .rodata"，逆向来源被业务化措辞遮蔽 — `业务真值，逐名对齐 C jq_event_names_73.c` | P3 | 真问题 |
| D5-03 | `evt.rs:208` — 生产事件名表条目内嵌审计台账编号，审计痕迹混入业务常量 — `[72] 原版 .rodata 真值（AUD-1000-ALL A4-04…）` | P3 | 真问题 |
| D5-04 | `jni.rs:972-1006` — 疑 OnEvent 空实现 — 撤回：F-05 已接线名→code→sfx 真通路，inner 有生产消费者 | — | 撤回误报 |
| D5-05 | `jni.rs:281` — 疑 record_move_fx 在 Ev::Dead 误判 — 撤回：ROUND_24 D5-R1 host 实测目标格非空 | — | 撤回误报 |
| D5-06 | `jni.rs:247-291` — inv_check changed>3 跨快照假阳性（已改局部快照）— ROUND_24 D5-02 | — | 跨域重复 |
| D5-07 | `gametest.rs:75-106` — 60 局全和棋、胜/困毙分支零覆盖但门禁恒绿 — ROUND_24 D5-03 | — | 跨域重复 |
| D5-08 | `jni.rs:190-192,947-953` — ai_force_due 与 320ms 动画窗口冲突 — ROUND_24 D5-05 | — | 跨域重复 |
| D5-09 | `rules.rs:234-247` — 大本营第二道门缺 revealed（已修）— ROUND_24 D5-01 | — | 跨域重复 |
| D5-10 | `rules.rs:259-261` — is_camp 冗余收口 — ROUND_24 D5-08 | — | 跨域重复 |

## D6 交付物包管理（1 真 / 4 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `MANIFEST.md:22` — 正向交付清单把 32 位逆向翻译体 so 与正向 Rust APK 并列为基准，未分节标注逆向/正向边界，交付口径混用 — `32 位翻译体 so: rev64/dist/libjunqi_arm32_aligned.so` | P3 | 真问题 |
| D6-02 | `dist/phase*.apk` — 疑 MANIFEST md5 陈旧 — 撤回：本轮实算 5 个 APK md5 与 MANIFEST 逐字节一致（f47d204d…/81808a84…） | — | 撤回误报 |
| D6-03 | `MANIFEST.md:13-14` — 疑 STORE/双签缺失 — 撤回：验签段 + 前轮 apksigner verify 已 PASS，本轮未发现矛盾 | — | 撤回误报 |
| D6-04 | `build_phases.sh:193-205` — 疑 STORE 无后置校验 — 撤回：`:194` 捕获压缩 so 列表非空即 FAIL（ROUND_34 D6-03） | — | 撤回误报 |
| D6-05 | `hash_baseline_consistency_check.py:57-63` — 疑实算==MANIFEST==INDEX 失败 — 撤回：实算 md5=MANIFEST=INDEX 前缀一致（本轮 md5sum 佐证） | — | 撤回误报 |
| D6-06 | `MANIFEST.md:17` — 64 位 so 基准仍指 C 参考树 `src_rs/dist/` — ROUND_24 D6-01 | — | 跨域重复 |
| D6-07 | `rebuild_rust_apk.sh:74-76` — `cp spak_res/*` 全量注入与 refs 清单口径分叉 — ROUND_24 D6-02 | — | 跨域重复 |
| D6-08 | `build_phases.sh:89-108` — inject_spak_res 按 refs 清单与全量口径分叉 — ROUND_24 D6-03 | — | 跨域重复 |
| D6-09 | `hash_baseline_consistency_check.py:66-80` — 只核 3 处哈希，phase0/1/2 漂移不可检出 — ROUND_24 D6-04 | — | 跨域重复 |
| D6-10 | `build_phases.sh:130` — zipalign 用 `-f 4` 无 `-p`，页对齐口径分叉 — ROUND_34 D6-01 | — | 跨域重复 |

## D7 翻译忠实度（3 真 / 2 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `sfx.rs:1` — 音效模块头把 C 参考树 `evt55_sfx`/`sfx_wav` 当业务真值依据 — `业务真值：事件→WAV，对齐 C evt55_sfx + sfx_wav` | P3 | 真问题 |
| D7-02 | `evt.rs:228` — 事件→WAV 映射注释注明对齐 C `evt55_sfx.c jq_evt55_sfx_for_name`，忠实度依据非正向文档 — `对齐 C evt55_sfx.c jq_evt55_sfx_for_name` | P3 | 真问题 |
| D7-03 | `jni.rs:1414` — 终局重开命中区注释以 `C render.c x35%-65% y62%-72%` 为对齐依据（无行号故 gate 漏检）— `C render.c x35%-65% y62%-72% @900×1600` | P3 | 真问题 |
| D7-04 | `RS_DELIVERY_CHECKLIST.md:132-133` — 疑把简化版包装成完整版 — 撤回：明文"纯 64 位单源码…32 位设备走原版/逆向"，诚实边界在位 | — | 撤回误报 |
| D7-05 | `rprobe.rs:5` — 疑规则探针用 C oracle 逆向依据 — 撤回：头注释明确"不认逆向产物"，依据为 SPEC_HUMAN_PLAY | — | 撤回误报 |
| D7-06 | `SPEC_HUMAN_PLAY.md:358-359` — §13 追溯矩阵漏列新增测试 — ROUND_24 D7-01 | — | 跨域重复 |
| D7-07 | `SPEC_BUSINESS.md:68` — EV_DEAD 同归归属两文档不一致 — ROUND_24 D7-02 | — | 跨域重复 |
| D7-08 | `SPEC_HUMAN_PLAY.md:209` — 复盘"强制 revealed=1"与 save.rs 相反 — ROUND_24 D7-03 | — | 跨域重复 |
| D7-09 | `gametest.rs:11-16` — ai_step `_me` 参数忽略，语义漂移 — ROUND_24 D7-04 | — | 跨域重复 |
| D7-10 | `SPEC_HUMAN_PLAY.md:187` — 反汇编实证逆向依据（已清）— ROUND_18 D3-N2 / D7-N1 | — | 跨域重复 |

## D8 git 卫生与规范（2 真 / 3 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `git status --short` — 审计视角/纪律/既有台账三文件未入库，新 clone 拿不到治理文档，审计不可复现 — `?? .../ROUND_ANGLES.md` + `?? .../SUBAGENT_INSTRUCTIONS.md` + `?? .../ROUND_34.md` | P2 | 真问题 |
| D8-02 | `INDEX_FORWARD.md:52` — 声称"99 轮 × 100 候选"流水线，实存仅 ROUND_01-24+34（26 份），25-33/35-67 缺档，规模口径失实 — `pipeline/：对抗审计流水线（99 轮 × 100 候选` | P3 | 真问题 |
| D8-03 | `.git/hooks/pre-commit` — 疑未安装 — 撤回：ROUND_34 D8 已确认钩子在位且执行哈希校验 | — | 撤回误报 |
| D8-04 | `git status --short` — 疑生产源码被本轮改动 — 撤回：仅 3 个审计文档 untracked，src_rs_rust / tools 无改动 | — | 撤回误报 |
| D8-05 | `git status --short` — 疑有已 staged 未提交变更 — 撤回：暂存区为空（输出仅 `??`） | — | 撤回误报 |
| D8-06 | `.git/hooks/pre-commit` — 只校验三处哈希，不拦规模漂移 — ROUND_24 D8-01 | — | 跨域重复 |
| D8-07 | `install_hooks.sh` — clone 后不自动安装钩子，新 clone 门禁缺席 — ROUND_24 D8-02 | — | 跨域重复 |
| D8-08 | `game_dev_pipeline.sh:149-158` — G6 不调用 --verify，缺轮次不报 — ROUND_34 D8-01 | — | 跨域重复 |
| D8-09 | `game_dev_pipeline.sh:29-34` — --stage/--to 同传时静默取 STAGE，报告名与运行范围分叉 — ROUND_34 D2-02 | — | 跨域重复 |
| D8-10 | `forward_purity_check.py:53-62` — HISTORY_DOCS 含三份已删逆向文档，白名单 dead 配置 — ROUND_18 D3-N4 | — | 跨域重复 |

## D9 正向业务对齐（3 真 / 2 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `jni.rs:989` — 事件→WAV 生产调用点注释"与 C evt55_sfx.c 逐名同源"，消费点仍挂 C 参考依赖 — `名级 → WAV（与 C evt55_sfx.c 逐名同源）` | P3 | 真问题 |
| D9-02 | `jni.rs:1318` — 声音设置业务注释以"原版 .rodata 实证"支撑三配置独立，逆向证据当业务依据 — `原版 .rodata 实证 SoundMgr/SoundConfig/BtnSound` | P3 | 真问题 |
| D9-03 | `jni.rs:1008/1013,1520/1527` — OnInput/OnResult inner 为空 `with_lock(|_s,_u,_c| {})` 且无诚实边界声明（对比 OnBluetooth `:1536` 有） — `with_lock(|_s, _u, _c| {});` | P3 | 真问题 |
| D9-04 | `jni.rs:5` — 疑"砍蓝牙"空实现违反 14 符号契约 — 撤回：明示"导出空实现保 smali 契约"，符合 AGENTS 范围 | — | 撤回误报 |
| D9-05 | `ui.rs:52-56` — 疑音量路由未实现却声称对齐 — 撤回：注释明示"未逆向，暂状态层"，诚实边界在位 | — | 撤回误报 |
| D9-06 | `jni.rs:1275` — 版本 "1.6.8" 硬编码，无单一真值源 — ROUND_24 D9-03 | — | 跨域重复 |
| D9-07 | `ui.rs:191-198` — newgame_confirm 零调用死代码 — ROUND_24 D9-01 | — | 跨域重复 |
| D9-08 | `ui.rs:272-276` — open_ingame_menu 零调用死代码 — ROUND_24 D9-02 | — | 跨域重复 |
| D9-09 | `ui.rs:182-186` — difficulty_select 无条件重置 cfg — ROUND_24 D9-04 | — | 跨域重复 |
| D9-10 | `rules.rs:404-416` — can_select_for_touch 暗棋旧语义并存 — ROUND_24 D9-05 | — | 跨域重复 |

## D10 真机与设备侧（2 真 / 3 撤回 / 5 跨域重复，只读分析）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `SPEC_HUMAN_PLAY.md:334` vs `MANIFEST.md:26` — 活跃规格仍写"设备 PENDING"，交付清单记同设备 152 五判据全 PASS；正向设备结论双口径 — `桌面测试 PASS ≠ 真机出屏达成（设备 PENDING）` | P2 | 真问题 |
| D10-02 | `MANIFEST.md:26` vs `jni.rs:1655` — 判据"jq.render_size == wm size"用常量 render_size()（恒 900×1600）比对，非 900×1600 设备该判据不可信（判据恒真/假绿风险） — `jq.render_size == wm size` + `render_size() { (900, 1600) }` | P2 | 真问题 |
| D10-03 | 设备连接 — 疑本轮连设备取证 — 撤回：按任务约束未连设备、未 setprop，D10 全为只读静态分析 | — | 撤回误报 |
| D10-04 | `10.0.182.146/152` — 疑 IP 口径冲突未标注 — 撤回：`MANIFEST.md:27` 明示 146→152 漂移，历史引用为环境存档 | — | 撤回误报 |
| D10-05 | `nemuinput/uinput` 链路 — 疑当前设备手点断 — 撤回：AGENTS 已标环境史，本轮无设备实测不新增结论 | — | 撤回误报 |
| D10-06 | `rust_all.sh:358` — 真机路线清钩子文件却不清 `_res` — ROUND_24 D10-01 | — | 跨域重复 |
| D10-07 | `jni.rs:380-383` — dumpseq_done 在转储内容生成前先写 — ROUND_24 D10-02 | — | 跨域重复 |
| D10-08 | `e2e_touch_check.sh:12` — prop() 无 adb_ensure 自愈 — ROUND_24 D10-03 | — | 跨域重复 |
| D10-09 | `e2e_touch_check.sh:32-36` — tap 98 1470 分辨率特化 — ROUND_24 D10-04 | — | 跨域重复 |
| D10-10 | `rust_all.sh:173-176` — wait_prop 15×1s 无总超时保护 — ROUND_24 D10-05 | — | 跨域重复 |

---

## 核验结论（对主视角"纯正向合规"的逐条回答）

1. **两道正向门禁是否真拦住逆向/C 参考依赖？** —— **否（D2-01，P1）**。本轮实跑 `forward_purity_check.py` rc=0 "PASS"，但生产代码存在 12 处 `原版 .rodata` / `C evt55_*` / `C rs_popup_shell:<行号>` / `C render.c x%` / `jq_strings.h` 依据注释。`RE_BASIS`（:34-44）只认 `render.c:<数字>` 等"文件+行号"模板，不认 `.rodata`、函数名+行号、无行号的 `C *.c`；`ui_control_audit.py:202-203` 的 rev_pat 同型漏检。
2. **是否发现生产代码的逆向决策依据？** —— 是，全部为注释级：`asset.rs:576/1015`、`ui.rs:53`、`strings.rs:1`、`sfx.rs:1`、`evt.rs:3/133/208/228`、`jni.rs:989/1318/1414`。均为说明性注释，不改变运行时行为，故多为 P3；但把 C 参考树 / 逆向 .rodata 写成"业务真值/对齐依据"违反 AGENTS「合法依据只有三类」。`rprobe.rs:5`（"不认逆向产物"）为纪律宣示，撤回。
3. **空实现是否有违规？** —— `OnEvent`（F-05）已接线，撤回；`OnBluetooth:1536` 有诚实边界声明，撤回；`OnInput:1013`/`OnResult:1527` 为空 `with_lock(|..|{})` 且无边界声明（D9-03）。纯净度门禁的 EMPTY_IMPL 正则（:45）只认 `let _ = <标识符>;`，识别不到这两类（D2-02）。
4. **单一真值源是否成立？** —— 棋盘几何 5 常量集中在 `coord.rs`（`magic_number_audit.py` 负向自检已验证），成立；但 `render_size()`（jni.rs:1655）把 900×1600 硬编码在 jni.rs，绕开 coord.rs（D4-01），并与设备判据 `MANIFEST.md:26` 构成恒真风险（D10-02）。
5. **诚实边界是否自洽？** —— 多数在位（`RS_DELIVERY_CHECKLIST.md:132-133`、`ui.rs:56`、`jni.rs:5` 均明示边界，撤回相应怀疑）；但 `WGPU_RENDER_DESIGN.md:4/71-79` 停留在旧设备 146/PENDING，`SPEC_HUMAN_PLAY.md:334` 仍写 PENDING，与 `MANIFEST.md:26` 的 152 全 PASS 双口径并存（D3-01/D10-01）。
6. **交付物哈希/签名是否漂移？** —— 否。本轮只读实算 5 个 APK md5，与 MANIFEST 逐字节一致；STORE/双签/4B 对齐前轮已验，本轮无矛盾（D6-02~05 撤回）。

## Top P0

本轮无 P0（纯静态审计，未连设备、未 cargo build/test，按纪律不造 P0）。

最高杠杆（结构性，供父会话参考）：
1. **P1 — `forward_purity_check.py:34-45`**：把 `.rodata` / `C <func>:<行号>` / `C *.c`（无行号）纳入 RE_BASIS，EMPTY_IMPL 扩到 `let _ = <expr>;` 与 `with_lock(|..| {})`；否则 G0 全绿不能证明正向纯度，且 12 处代码注释依据会持续沉淀。同步清理上述 12 处注释为 spak_res / 正向规格表述。
2. **P2 — `jni.rs:1655` + `MANIFEST.md:26`**：`render_size()` 收编进 `coord.rs` 单一真值源，设备判据改为"动态取自 `jq.render_size` 实际 surface 值"而非与常量比对，消除判据恒真风险。
3. **P2 — `WGPU_RENDER_DESIGN.md:4,71-79`、`SPEC_HUMAN_PLAY.md:334`**：设备口径统一到"真机 152，五判据 PASS（MANIFEST:26）"，旧 146/PENDING 明确标为历史环境存档，避免诚实边界文档自身失实。

## 方法论沉淀

- **主视角定向 grep**：`\.rodata|C [a-z_]+|game_logic|render\.c|rs_popup_shell|jq_strings|let _ =|with_lock` 逐文件扫出 12 处注释级依据 + 6 处空实现候选，逐条 `sed -n` 打开确认，不凭记忆。
- **门禁实跑负向对照**：正向纯净度门禁 rc=0 PASS 与 12 处真实注释形成"门禁绿灯 / 代码有依赖"反差，是本轮 P1 的实证基础（非臆测）。
- **只读哈希佐证**：`md5sum dist/*.apk` 5/5 匹配 MANIFEST，撤回 4 条"哈希陈旧"疑点，避免把误报硬标真问题。
- **去重纪律**：26 真 / 26 撤回 / 48 跨域重复逐条对照 ROUND_01-24 + ROUND_34 + FIX_QUEUE；同一问题（如 `render_size` 代码事实 vs 设备判据）分归 D4/D10 不同文件不同面，其余归主域不重复计真。
- **工作树**：审计结束未改生产代码、未提交、未 cargo build/test、未连设备；仅新增本台账文件。

---

候选总数=100，真问题=26 / 撤回=26 / 跨域重复=48 / 未开域=0。
