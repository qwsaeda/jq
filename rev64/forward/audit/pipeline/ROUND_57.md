# 对抗审计台账 ROUND 57

> 生成：2026-11-25 ｜ 任务书：`BRIEF_57.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：仅 `??` 审计基础设施文件（ROUND_ANGLES / SUBAGENT_INSTRUCTIONS / ROUND_32/34/43/47），无 `.rs`/`.md` 源码 M ｜ 方法：静态逐行审计（未连设备、未 cargo build/test）
> 本轮主视角：文档↔代码漂移（SPEC / GUIDELINE / INDEX / 注释 / 规格追溯）
> 去重基准：`ROUND_01~24.md` + 并发产出的 `ROUND_32/34/43/47.md` + `FIX_QUEUE.md`（ROUND_32 与本轮同视角，交叉项一律归其主域）

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | 源码注释↔实现 | 4 | 1 | 5 |
| D2 工具链门禁 | 脚本注释/工具清单↔实存 | 9 | 0 | 1 |
| D3 文档一致性 | INDEX / SPEC / 设计文档规模与口径 | 8 | 0 | 2 |
| D4 渲染 GL | WGPU 设计文档↔渲染源码/交付清单 | 6 | 1 | 3 |
| D5 事件规则 | 事件计数/码域↔规格 | 3 | 2 | 5 |
| D6 交付物包管理 | 交付清单↔实测哈希/测试总量 | 1 | 1 | 8 |
| D7 翻译忠实度 | 规格追溯/模块表↔真实测试 | 8 | 1 | 1 |
| D8 git 卫生与规范 | 审计基础设施/HEAD/批次台账 | 3 | 0 | 7 |
| D9 正向业务对齐 | UI 设计文档↔屏态/按钮口径 | 2 | 1 | 7 |
| D10 真机与设备侧 | 当前态权威字段↔设备实证 | 2 | 1 | 7 |
| **合计** | | **46** | **8** | **46** |

分级：**P0 = 0** / **P1 = 0** / **P2 = 6** / **P3 = 40**（本轮静态审计、无设备实测、未编译，按纪律不造 P0）。
未开域：**0**（10 域全开；D6 仅找到 1 条本轮新增真问题，其余如实记跨域重复，不凑数）。

---

## D1 代码质量（4 真 / 1 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `ai.rs:41` — 注释「新手区记 sc>=2 取最小（ws）被动游走」与 :96 `eff > ws`（取最大=走远）语义相反，注释停留 ROUND_18 前 — `新手区额外记"sc>=2 取最小"（ws）` | P3 | 真问题 |
| D1-02 | `ai.rs:28` — 注释称「遍历所有合法 (from,to) 取 ai_score 最高分者」，但 level==1 由 wf 空移最远优先（:104-106），非最高分 — `取 ai_score 最高分者` | P3 | 真问题 |
| D1-03 | `ui.rs:13` / `:28` — 注释「原 4 开关」「4 规则开关」与 `cfg_snap: [u8;5]` 及 SPEC_HUMAN_PLAY §2 cfg0-4 共 5 开关矛盾 — `恢复原 4 开关` / `4 规则开关` | P3 | 真问题 |
| D1-04 | `strings.rs:14` — `GAME_TYPE_LAY` 文案「布局 - 暗棋」与 SPEC_HUMAN_PLAY §5.1 明棋 LAY 语义相反（LAY=明棋布局），错误文案经 jni 难度弹窗出屏 — `GAME_TYPE_LAY: "布局 - 暗棋"` | P3 | 真问题 |
| D1-05 | `coord.rs:53-57` — 怀疑注称「消除 jni.rs 8 处裸 0.8 魔数」未落地 — 撤回：实读 jni.rs 10 处均用 `VIRTUAL_720` 常量，无裸 0.8 | — | 撤回误报 |
| D1-06 | `lib.rs:11-12` — 「先落纯逻辑层，渲染/JNI 后续阶段再接」与已实现的 20 个 `pub mod` 矛盾，归 ROUND_43 D1-10 主域 | — | 跨域重复 |
| D1-07 | `save.rs:95` / `:130` — 复盘注释「重放前全翻开 / flip 失败既定边界」与 :123 已删强制翻开相反，归 ROUND_32 D1-02/03 | — | 跨域重复 |
| D1-08 | `render/mod.rs:4/6/10` — 「41 测试 / 骨架不执行 wgpu / PENDING」过期，归 ROUND_32 D1-04/05、D4-03 | — | 跨域重复 |
| D1-09 | `log.rs:81` — 注释「native 读后删除」与 :90-97 结果属性消费机制不符，归 ROUND_24 D3-06 | — | 跨域重复 |
| D1-10 | `jni.rs:159` / `:1679` — 动画窗口「260ms」与 `asset.rs:161 WINDOW_MS=320` 冲突，归 ROUND_24 D4-05 | — | 跨域重复 |

## D2 工具链门禁（9 真 / 0 撤回 / 1 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `rust_all.sh:9` — 用法注释「--quick 跳过耗时的 154 case 行为对齐」，但 [4/4] 已移除，全脚本无 154 case 消费点 — `--quick 跳过耗时的 154 case` | P3 | 真问题 |
| D2-02 | `rust_all.sh:98` — 段注「[4b] 棋盘几何 950 case + 32/64 位规则双端（-m32）」与 :127-130「已移除」自相矛盾 — `棋盘几何 950 case + 32/64 位规则双端` | P3 | 真问题 |
| D2-03 | `rust_all.sh:92` — 注释「rprobe.rs 23 case + rule_probe_bridge 11 case」与实算 24 / 8 个 `#[test]` 不符 — `rprobe.rs 23 case + rule_probe_bridge 11 case` | P3 | 真问题 |
| D2-04 | `rust_all.sh:120` — 注释「几何常量 vs datah 真值（25 项）」与 `geometry_const_check.py` 仅 7 处 `check()` 不符，虚高判据规模 — `几何常量…（25 项，防常量漂移）` | P3 | 真问题 |
| D2-05 | `rust_all.sh:126` — 日志「ai_pick …（6 分支）」与 `ai_pick_decision_check.rs` 7 个测试不符 — `选着对齐C语义（6分支）` | P3 | 真问题 |
| D2-06 | `INDEX_FORWARD.md:58` — 列 `event_names_alignment_check.py` 为真值对齐门禁，`find` 全仓 0 命中；AGENTS.md 路由表仍称其 PASS 门禁 — `event_names_alignment_check.py` | P2 | 真问题 |
| D2-07 | `INDEX_FORWARD.md:58` — 列 `rules_fork_check.py` 为活跃门禁，文件不存在；AGENTS 仍引用其分叉分类 — `rules_fork_check.py` | P2 | 真问题 |
| D2-08 | `INDEX_FORWARD.md:59` — 列 `render_pixel_check.py` 为像素判据，文件不存在 — `render_pixel_check.py` | P3 | 真问题 |
| D2-09 | `INDEX_FORWARD.md:58` — 列 `rap_desktop_compare.sh`，文件不存在（rust_all.sh:128 写的是 `rp_desktop_compare`，名称亦漂移） — `rap_desktop_compare.sh` | P3 | 真问题 |
| D2-10 | `INDEX_FORWARD.md:57` — 已删工具 rust_anything/geom_check 与 305/123/138 行数漂移，归 ROUND_32 D2-01~05 主域 | — | 跨域重复 |

## D3 文档一致性（8 真 / 0 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `INDEX_FORWARD.md:31` — C 参考树规模「48 .c / 44,249 行」实算 51 .c / 44,252 行（.h 13,366→13,367） — `48 .c / 44,249 行 + 23 .h / 13,366 行` | P3 | 真问题 |
| D3-02 | `INDEX_FORWARD.md:39` — `GAME_DEV_GUIDELINE.md` 标 221 行，实算 67 行（文档已大幅精简，索引未回写） — `GAME_DEV_GUIDELINE.md(221)` | P3 | 真问题 |
| D3-03 | `INDEX_FORWARD.md:40` — `EXPERIENCE_LOG.md` 标 7,483 行，实算 7,902 行 — `EXPERIENCE_LOG.md(7483, 单一经验源)` | P3 | 真问题 |
| D3-04 | `INDEX_FORWARD.md:41` — `UI_COMPARE.md` 标 563 行，实算 608 行 — `UI_COMPARE.md(563)` | P3 | 真问题 |
| D3-05 | `INDEX_FORWARD.md:39` — `PIPELINE.md` 标 221 行，实算 227 行 — `PIPELINE.md(221, 四段流水线)` | P3 | 真问题 |
| D3-06 | `GAME_DEV_GUIDELINE.md:62-64` — 「事件验证 172/172（事件/业务 40/40 + 几何 132/132）」与 `SPEC_BUSINESS.md:16` 权威口径 174/174（42+132）矛盾 — `事件验证 172/172（40/40 + 132/132）` | P3 | 真问题 |
| D3-07 | `WGPU_RENDER_DESIGN.md:46` — 将「EGL surface 0x3000 自愈（3000 帧→1s）」列为 wgpu 关键不变量，`wgpu_thread.rs` 全文无 3000/0x3000 自愈实现 — `EGL surface 0x3000 自愈：…3000 帧→1s` | P3 | 真问题 |
| D3-08 | `WGPU_RENDER_DESIGN.md:13` — feature 表写「std + gles」，实读 `Cargo.toml:18` features=[std, gles, wgsl]，漏 wgsl — `feature: std + gles` | P3 | 真问题 |
| D3-09 | `INDEX_FORWARD.md:28` — 「8,092 行 / 135 测试」漂移，归 ROUND_24 D3-01 / ROUND_32 D3-09 主域 | — | 跨域重复 |
| D3-10 | `RS_DELIVERY_CHECKLIST.md:6/43/45` — 13 模块/2914 行/82 测试、so d2934742、APK 20M 三处漂移，归 ROUND_32 D6-02~05 | — | 跨域重复 |

## D4 渲染 GL（6 真 / 1 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `WGPU_RENDER_DESIGN.md:15` — so 产物写作 `libjunqi_rs.so`（替换 C 版同名），实际交付 `MANIFEST.md:23` APK 内为 `lib/arm64-v8a/libjunqi.so`，smali loadLibrary("junqi") — `libjunqi_rs.so（arm64 cdylib）替换 C 版` | P2 | 真问题 |
| D4-02 | `WGPU_RENDER_DESIGN.md:89-90` — 实锤写「APK 20M + so libjunqi_rs.so 469968B」，与 `MANIFEST.md:22-23` 27MB + libjunqi.so 54c55747 冲突 — `dist/phase_rs_rust.apk 20M…469968B` | P3 | 真问题 |
| D4-03 | `WGPU_RENDER_DESIGN.md:103` — 待办①定位 `src/render.rs` 的 build_pipeline/render，实际源码为 `src/render/{gpu,geom,quad,cpu,gles,coord,mod}.rs`，无 render.rs — `src/render.rs build_pipeline/render` | P3 | 真问题 |
| D4-04 | `WGPU_RENDER_DESIGN.md:104` — 待办②写「OnTouch 完整反射已注释，真机补全」，同文 §9:118 已记「已接通 + jq.move=Move」，前后矛盾 — `jni.rs OnTouch（完整反射已注释）` | P3 | 真问题 |
| D4-05 | `WGPU_RENDER_DESIGN.md:22` — 渲染基准写 C 式 `BG_IMG_H=1280 / aPos.y=iy/1280*view_h`，实际 `coord.rs:21-27` 用 s=min(vw/720,vh/1280) 等比+居中留边，两套几何口径 — `C aPos.y = iy/1280*view_h` | P3 | 真问题 |
| D4-06 | `WGPU_RENDER_DESIGN.md:115` — 「15 张纹理预热」与 `render/gpu.rs:548-555` ALL_TEX 实算 23 项（含 DlgBatchText/BtnNormal/BtnColor2 等）不符 — `15 张纹理预热 + 顶点批次` | P3 | 真问题 |
| D4-07 | `WGPU_RENDER_DESIGN.md:24` — 怀疑 cell 中心公式与 `coord.rs:59-63` 常量冲突 — 撤回：222+row*71 与 BG_ROW0_CY=222 / BG_ROW_H=71 / BG_ROW6_CY=822 逐值一致 | — | 撤回误报 |
| D4-08 | `RS_DELIVERY_CHECKLIST.md:163` — 「纹理预热 15 张」同口径漂移，归 D4-06 主域 | — | 跨域重复 |
| D4-09 | `render/gles.rs:21-30` — button_hit 朴素归一化不走 ViewTransform，归 ROUND_24 D4-03 | — | 跨域重复 |
| D4-10 | `WGPU_RENDER_DESIGN.md:4/71-79` — 5 判据全 PENDING 与 §9/§10 达成态矛盾，归 ROUND_32 D4-01/D10-04 | — | 跨域重复 |

## D5 事件规则（3 真 / 2 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `evt.rs:5` / `:63-64` — 注释「事件码→统计计数，EV_MINE 与 EV_MOVE 同名但码不同按码分桶」与 `SPEC_BUSINESS.md:74/78` 已收敛的「73 名域合槽 g_event_cnt[0]」相反（Rust 实按 7 码分桶） — `计数按码` / `by_code: [u64; 7]` | P2 | 真问题 |
| D5-02 | `SPEC_BUSINESS.md:314` — 同句「12 业务码（0-11）、code 12-16 预留」与本文 :108「17 事件码（0..16）」并存，码域口径自相矛盾 — `code 12-16 预留（SPEC §3.1 口径 17 事件码）` | P3 | 真问题 |
| D5-03 | `SPEC_BUSINESS.md:282` — 「全 67 code 均返回成功」与同文 :92/:309 反复写的「55 code」数量冲突（33/35 已改 67，此段未同步） — `全 67 code 均返回成功` | P3 | 真问题 |
| D5-04 | `evt.rs:64` — 怀疑 `by_code[7]` 与 `SPEC_HUMAN_PLAY.md:326`「7 码独立计数」冲突 — 撤回：两者一致；冲突方是 C 基准 SPEC_BUSINESS，已归 ROUND_32 D9-01 | — | 撤回误报 |
| D5-05 | `rules.rs:197/214/248` — 怀疑暗棋大本营/雷/旗门缺 `dst.revealed` — 撤回：ROUND_32 D5-06 已逐处证伪三处均含该条件 | — | 撤回误报 |
| D5-06 | `SPEC_BUSINESS.md:66` — EV_BOMB 触发栏填占位文案，归 ROUND_32 D5-04 | — | 跨域重复 |
| D5-07 | `SPEC_BUSINESS.md:45/53` — 铁路拓扑旧口径（row0/11、col2），归 ROUND_32 D5-01/02 | — | 跨域重复 |
| D5-08 | `SPEC_BUSINESS.md:28` — rank「0-9 普通」与 SPEC_HUMAN_PLAY:14 冲突，归 ROUND_32 D5-03 | — | 跨域重复 |
| D5-09 | `SPEC_HUMAN_PLAY.md:209-210` — §7「强制全 revealed=1」与 save.rs:123-125 相反，归 ROUND_24 D7-03 | — | 跨域重复 |
| D5-10 | `SPEC_BUSINESS.md:68` — EV_DEAD「同归」归属，归 ROUND_24 D7-02 | — | 跨域重复 |

## D6 交付物包管理（1 真 / 1 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `RS_DELIVERY_CHECKLIST.md:176` — 全量回归摘要「113 测试 + 154/154 行为对齐 + 950/950 几何」与 INDEX:28 标 135 / 实算 138 不符，且 154/950 case 在本轮 `rust_all.sh` 已无消费点（[4/4]/[4b] 移除） — `113 测试…154/154…950/950` | P3 | 真问题 |
| D6-02 | `INDEX_FORWARD.md:65` / `MANIFEST.md:22` — 怀疑 Rust APK md5 漂移 — 撤回：实算 `81808a841b45fc56…` 三方一致（ROUND_32 D3-10/D6-06 同类） | — | 撤回误报 |
| D6-03 | `MANIFEST.md:17` — 64 位 so 基准仍指向 C 参考树 `src_rs/dist/libjunqi_rs.so`，归 ROUND_24 D6-01 | — | 跨域重复 |
| D6-04 | `RS_DELIVERY_CHECKLIST.md:45` — APK「20M」vs MANIFEST:22「27MB」，归 ROUND_32 D6-03 | — | 跨域重复 |
| D6-05 | `RS_DELIVERY_CHECKLIST.md:43` — so「764K d2934742」vs :177 28d28de5 vs MANIFEST:23 54c55747，归 ROUND_32 D6-04 | — | 跨域重复 |
| D6-06 | `RS_DELIVERY_CHECKLIST.md:6` — 「13 模块/2914 行/82 测试」vs 实算 20 文件/9,544 行/138，归 ROUND_32 D6-05 | — | 跨域重复 |
| D6-07 | `RS_DELIVERY_CHECKLIST.md:98-107` — §5 三项 PENDING 与 §109-177 达成态并存，归 ROUND_32 D6-02 | — | 跨域重复 |
| D6-08 | `MANIFEST.md:2` — 生成日期 2026-11-17 与 §19/§54 补录日期并存，归 ROUND_32 D6-01 | — | 跨域重复 |
| D6-09 | `WGPU_RENDER_DESIGN.md:89-90` — APK/so 规模与名称漂移，归 D4-02 主域 | — | 跨域重复 |
| D6-10 | `hash_baseline_consistency_check.py:66-80` — 只核 Rust APK+phase3，归 ROUND_24 D6-04 | — | 跨域重复 |

## D7 翻译忠实度 / 规格追溯（8 真 / 1 撤回 / 1 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `RS_DELIVERY_CHECKLIST.md:10` — 模块表 board.rs 标「93 行/4 测试」，实算 148 行/5 测试 — `board.rs | 93 | 4` | P3 | 真问题 |
| D7-02 | `RS_DELIVERY_CHECKLIST.md:11` — state.rs 标「169/2」，实算 325/4 — `state.rs | 169 | 2` | P3 | 真问题 |
| D7-03 | `RS_DELIVERY_CHECKLIST.md:12` — rules.rs 标「760/14」，实算 1,026/20 — `rules.rs | 760 | 14` | P3 | 真问题 |
| D7-04 | `RS_DELIVERY_CHECKLIST.md:14` — save.rs 标「278/6」，实算 643/14 — `save.rs | 278 | 6` | P3 | 真问题 |
| D7-05 | `RS_DELIVERY_CHECKLIST.md:15` — ui.rs 标「282/7」，实算 718/13 — `ui.rs | 282 | 7` | P3 | 真问题 |
| D7-06 | `RS_DELIVERY_CHECKLIST.md:19` — rprobe.rs 标「337/23」，实算 359/24；`rust_all.sh:92` 又写 23 case — `rprobe.rs | 337 | 23` | P3 | 真问题 |
| D7-07 | `RS_DELIVERY_CHECKLIST.md:20` — jni.rs 标「191 行/0 测试」，实算 1,684/2（含 ai 节奏测试） — `jni.rs | 191 | 0` | P3 | 真问题 |
| D7-08 | `RS_DELIVERY_CHECKLIST.md:21` — render.rs 标「230/1」，实际该单体文件不存在，已拆 7 文件共 10 测试 — `render.rs | 230 | 1` | P3 | 真问题 |
| D7-09 | `SPEC_HUMAN_PLAY.md:346-361` — 怀疑 §13 追溯矩阵 39 锚点失效 — 撤回：逐名 grep 全命中（ROUND_32 D7-05 已证） | — | 撤回误报 |
| D7-10 | `SPEC_HUMAN_PLAY.md:346-361` — §13 漏列新增测试 `base_gate_*` / AI 延迟 / GPU 预热，归 ROUND_32 D7-01~03 | — | 跨域重复 |

## D8 git 卫生与规范（3 真 / 0 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `RS_DELIVERY_CHECKLIST.md:48` — 「全推 origin/main（HEAD b1c9fb8）」，本轮实算 HEAD=`db145cfc`，交付清单 git 锚点过期 — `全推 origin/main（HEAD b1c9fb8）` | P3 | 真问题 |
| D8-02 | `pipeline/` 目录 — BRIEF_25..99 共 99 个全部 tracked，ROUND 仅 24 tracked + 4 untracked；批次口径「99 轮×100 候选」无产出门禁拦截，未产轮次可被当作已完成 — `briefs tracked: 99 / rounds tracked: 24` | P2 | 真问题 |
| D8-03 | `BRIEF_57.md:1-5` — 任务书纪律 5 条未含 `SUBAGENT_INSTRUCTIONS.md:8` 的硬约束（禁改其它文件/禁 commit/禁 cargo build,test/禁连设备/禁容器），两处纪律文本不对等 — `1. 目标 100 个候选…5. 跨域重复归主域` | P3 | 真问题 |
| D8-04 | `ROUND_ANGLES.md` / `SUBAGENT_INSTRUCTIONS.md` — `??` 未入库，归 ROUND_32 D8-02 | — | 跨域重复 |
| D8-05 | `INDEX_FORWARD.md:52` — 「99 轮已产出」前瞻写成完成态，归 ROUND_32 D8-03 | — | 跨域重复 |
| D8-06 | `BRIEF_57.md:23` — 指向已 git rm 的 `INDEX_REVERSE_REFERENCE.md`，归 ROUND_32 D8-01 | — | 跨域重复 |
| D8-07 | `INDEX_FORWARD.md:57` — 已删工具列活跃门禁，归 ROUND_32 D8-04 / D2-01/02 | — | 跨域重复 |
| D8-08 | `.git/hooks/pre-commit` — 只校三处哈希，不校规模/测试数，归 ROUND_24 D8-01 | — | 跨域重复 |
| D8-09 | `install_hooks.sh` — clone 后不自动安装，归 ROUND_24 D8-02 | — | 跨域重复 |
| D8-10 | `git status` — 本轮复核仍无 `.rs`/`.md` 源码 M，与 ROUND_32 D8-05 结论一致（本行仅登记） | — | 跨域重复 |

## D9 正向业务对齐（2 真 / 1 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `UI_AUTONOMOUS_DESIGN.md:25` vs `FIX_QUEUE.md:12` — 前者称「5 按钮全画回」，后者记 F-03 已修为「只画 2 有效大按钮，3 小+房子删除」，两份活跃文档对当前行为描述相反 — `5 按钮全画回` / `只画 2 有效大按钮` | P3 | 真问题 |
| D9-02 | `UI_AUTONOMOUS_DESIGN.md:16` — 引「SPEC_HUMAN_PLAY §10（7 逻辑态/迁移守卫）」，实读 `ui.rs:22-33` Screen 10 变体（含 Replay/Stats），规格↔实现屏态数漂移 — `SPEC_HUMAN_PLAY §10（7 逻辑态）` | P3 | 真问题 |
| D9-03 | `RS_DELIVERY_CHECKLIST.md:64` — 怀疑「rebuild_rust_apk.sh 已更新」到 152 为假 — 撤回：实读脚本 :106/:107/:108/:122/:124 全用 152，ROUND_32 D9-04 所引 :22 行号已失效 | — | 撤回误报 |
| D9-04 | `FIX_QUEUE.md:12` — 代码侧 5 按钮 vs 2 按钮矛盾，归 ROUND_43 D1-01 主域 | — | 跨域重复 |
| D9-05 | `SPEC_BUSINESS.md:74/78` — 事件计数名级合槽，归 ROUND_32 D9-01 | — | 跨域重复 |
| D9-06 | `SPEC_BUSINESS.md:76` — jq_try_move 返回 0-5 漏 EV_FLIP=6，归 ROUND_32 D9-02 | — | 跨域重复 |
| D9-07 | `SPEC_BUSINESS.md:39` — cfg4 门槛未写「仅已翻明目标」，归 ROUND_32 D9-03 | — | 跨域重复 |
| D9-08 | `jni.rs:1281` — 软件信息硬编码版本 1.6.8，归 ROUND_24 D9-03 | — | 跨域重复 |
| D9-09 | `ui.rs:4` — 模块头 8 屏态 vs 10 变体，归 ROUND_32 D9-10 | — | 跨域重复 |
| D9-10 | `BUSINESS_COVERAGE_MATRIX.md:95` — 文案「布局 - 暗棋」与 SPEC §5.1 冲突，归 D1-04 主域 | — | 跨域重复 |

## D10 真机与设备侧（2 真 / 1 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `SPEC_BUSINESS.md:218-219` — 「当前态权威字段 = PENDING / device=10.0.182.146 / as_of=2026-11-19」与 `MANIFEST.md:26/39-43`「152 全判据 PASS（2026-11-22）」互斥；当前态权威未随设备恢复回写 — `current_state = PENDING（设备不可达）…as_of=2026-11-19` | P2 | 真问题 |
| D10-02 | `WGPU_RENDER_DESIGN.md:91` — 「[5/6] 装机+对账 = 10.0.182.146 No route to host PENDING」与 `MANIFEST.md:26` 152 全判据 PASS 矛盾，签名/打包段未回写 — `146 No route to host PENDING` | P3 | 真问题 |
| D10-03 | `rust_all.sh:140-141` — 怀疑默认 DEV 硬编码 152 与 `device.env` 漂移 — 撤回：:140 先 source device.env，:141 用 `${DEV_DEFAULT}`，单一真值源成立 | — | 撤回误报 |
| D10-04 | `WGPU_RENDER_DESIGN.md:4/71-79` — PENDING 未回写，归 ROUND_32 D4-01/D10-04 | — | 跨域重复 |
| D10-05 | `SPEC_HUMAN_PLAY.md:334` — §12「设备 PENDING」归 ROUND_32 D4-02 | — | 跨域重复 |
| D10-06 | `mumu_regress.sh:11` — 默认 DEV=146，归 ROUND_32 D10-01 | — | 跨域重复 |
| D10-07 | `rule_probe_compare.py:37` — DEV=146，归 ROUND_32 D10-02 | — | 跨域重复 |
| D10-08 | `rs_cycle.sh:14` — 默认 DEV=146，归 ROUND_32 D10-03 | — | 跨域重复 |
| D10-09 | `MANIFEST.md:45` — 146→152 IP 漂移注记，归 ROUND_32 D10-05（撤回项） | — | 跨域重复 |
| D10-10 | `e2e_touch_check.sh:32-36` — tap 900×1600 特化，归 ROUND_24 D10-04 | — | 跨域重复 |

---

## 核验结论（对主视角「文档↔代码漂移」的逐条回答）

1. **源码注释是否仍与实现同步？** —— 否。`ai.rs:41/28` 的 AI 走位注释停留 ROUND_18 前；`ui.rs:13/28` 的「4 开关」与 5 元素 cfg 不符；`strings.rs:14` 把明棋 LAY 写成「暗棋」。4 条新增真问题均可定位。
2. **工具脚本自述与真实判据是否一致？** —— 否。`rust_all.sh:9/98/92/120/126` 五处规模/分支数虚高或自相矛盾（154/950 已删、23/11 vs 24/8、25 vs 7、6 vs 7），另 `INDEX_FORWARD.md:58-59` 四个指向不存在文件的门禁，其中两个被 AGENTS.md 当活跃门禁引用（P2）。
3. **INDEX_FORWARD 规模表可信吗？** —— 否，但大部分已被 ROUND_32 记录。本轮新增的是 C 参考树 51 .c/44,252、`GAME_DEV_GUIDELINE` 67、`EXPERIENCE_LOG` 7,902、`UI_COMPARE` 608、`PIPELINE` 227 五处（D3-01~05）。
4. **两份 SPEC / GUIDELINE 口径是否收敛？** —— 否。`GAME_DEV_GUIDELINE.md:62-64` 172/172（40+132）vs `SPEC_BUSINESS.md:16` 174/174（42+132）；`SPEC_BUSINESS.md:314` 12 码预留 vs :108 17 码；:282 67 code vs :92/:309 55 code。
5. **WGPU 设计文档与渲染源码/交付清单漂移？** —— 是且较集中：so 文件名（libjunqi_rs.so vs libjunqi.so）、APK 20M vs 27MB、`src/render.rs` 已拆目录、OnTouch「未注释」与 §9「已接通」矛盾、15 vs 23 张纹理、0x3000 自愈代码不存在、C 式 y 公式 vs ViewTransform（D4-01~06、D3-07）。
6. **§13 追溯矩阵 / 模块表是否齐全？** —— 39 个旧锚点全命中（撤回 D7-09）；但 `RS_DELIVERY_CHECKLIST.md:10-21` 八行模块规模/测试数为旧快照（board 93/4 vs 148/5 … jni 191/0 vs 1684/2），新增真问题 8 条。
7. **当前态权威与交付实证互斥？** —— 是。`SPEC_BUSINESS.md:218-219` 仍钉 PENDING@146/2026-11-19，`MANIFEST.md:26/39` 已记 152 全判据 PASS；`WGPU_RENDER_DESIGN.md:91` 同型未回写（D10-01/02）。
8. **去重纪律落实情况** —— ROUND_32 与本轮同视角，其 47 条真问题覆盖大量 INDEX/SPEC/交付清单漂移；本轮将其全部降为「跨域重复」，仅保留其未覆盖的 46 条新增真问题。ROUND_43 D1-01/D1-10、ROUND_24 D4-05 亦按主域归并。8 条撤回均为本轮实读后主动证伪（含 ROUND_32 D9-04 行号失效一条）。

## Top P0

本轮无 P0（静态审计，未连设备，未做 `cargo build/test`，按纪律不造 P0）。最高杠杆的 P2 修复输入（按影响面排序）：
1. **D2-06/D2-07** —— `INDEX_FORWARD.md:58` 两个不存在的门禁文件仍被 AGENTS.md 当活跃判据引用；从索引与路由表同步删除或重建，否则文档级「门禁已覆盖」为假。
2. **D4-01** —— WGPU 设计文档 so 名（libjunqi_rs.so）与交付 APK 实际注入名（libjunqi.so）分叉，易误导后续打包/签名对账。
3. **D5-01** —— `evt.rs` 码级计数注释与 SPEC_BUSINESS 收敛后的「73 名合槽」相反，需在说明层标注 C/Rust 两域差异或统一。
4. **D10-01** —— `SPEC_BUSINESS.md` 当前态权威字段（PENDING@146）未随设备恢复到 152 后回写，导致新判据读旧口径。

候选总数=100，真问题=46/撤回=8/跨域重复=46/未开域=0。

## 结束前自查

- `grep -cE '^\| *[A-Z][0-9]+-[0-9]+ *\|' ROUND_57.md` = **100**（满足 95 ≤ n ≤ 105）。
- 合计行 46 + 8 + 46 = 100 - 0（未开域）= 100 ✓。
- 三锚点「域」「撤回」「P0」均存在 ✓。
- 未改任何其它文件；未 `git add` / `git commit`；未编译；未连设备 ✓。
