# 对抗审计 ROUND 18 — 正向 Rust 源码 / 正向工具 / 正向文档（"ROUND_17 修复自身正确性 + 门禁/工具删改后悬空依赖"视角）

> 审计对象：`rev64/forward/src_rs_rust/`（com.qwsaeda.junqirs）+ `rev64/tools/` 正向工具 + `rev64/forward/docs_rs/`。逆向资料已全部删除，纯正向；原版解包资源（spak_res）仅作事实源参照。
> 纪律：AUDIT_CHECKLIST.md E（不硬凑 / 可复现定位 / 撤回计入 / 跨域重复归主域 / P0 只给精确实测 / FIX_QUEUE F-01~F-40 + 前 17 轮已修项标「↔」不重复计真问题）。
> 日期：2026-11-24。
> **基线与方法**：审计启动 `HEAD=e46e4488`（ROUND_17 闭环提交，工作树初始 clean）。审计中途父会话**并发**修改 `rev64/forward/src_rs_rust/src/ai.rs`（未提交），见 §四 W-01；末态工作树仅 ai.rs 一处 M。方法：全量通读本轮重点（game_dev_pipeline.sh G0 / forward_purity_check.py / ai.rs 全 / magic_number_audit.py / jni.rs 宏 / rust_all.sh [4] / 已删 16 工具引用点）+ **门禁负向自检**（沙箱注入，不动仓库）+ **5 项魔数真值逐项改值负向实测**（全部 rc=2）+ **AI level1 距离实测**（临时 test，跑完即删）+ 悬空工具实查 + ROUND_01~17 / FIX_QUEUE 逐项去重。
> **本轮重点（任务书 7 点）**：①G0 挂 purity 门禁正确性；②purity 文档白名单宽窄；③AI 默认难度 eff 修复自身；④magic_number expected 值 5 项覆盖；⑤删 18 工具是否误删/悬空；⑥jni_guard 重复臂；⑦全流程 G0-G7 与 G0 报告。

---

## 一、域划分表

| 域 | 覆盖对象 | 列出候选 | NEW | 持续↔前轮 | 跨域重复 | ↔已修/观察(表内不计) | 撤回(单列) | 未开域 |
|---|---|---|---|---|---|---|---|---|
| D1 代码质量（ROUND_17 修复自身） | ai wf / jni_guard / FIRED / dlg_label | 14 | 1 | 10 | 2 | 1 | 0 | 否 |
| D2 工具链门禁（悬空依赖为主） | 删工具后调用点 / 三门禁 / G0-G7 | 21 | 6 | 13 | 1 | 1 | 0 | 否 |
| D3 文档一致性 | SPEC 逆向残留 / 路由 /  stale 报告 | 13 | 5 | 7 | 1 | 0 | 0 | 否 |
| D4 渲染 GL/坐标 | 矩形棋子 / 图集行高 / 死常量 | 12 | 0 | 11 | 1 | 0 | 0 | 否（NEW 偏少如实标注）|
| D5 事件规则正确性 | 行营互移 / AI 评分 / 翻棋回合 | 13 | 0 | 12 | 1 | 0 | 0 | 否（NEW 偏少如实标注）|
| D6 交付物包管理 | MANIFEST / 哈希基准 / IP 多源 | 10 | 0 | 9 | 1 | 0 | 0 | 否（NEW 偏少如实标注）|
| D7 正向纯度/翻译忠实 | **purity 正则漏检（主域）** / 单一真值源 | 10 | 3 | 6 | 1 | 0 | 0 | 否 |
| D8 git 卫生与规范 | 并发修改 / 基线漂移 / 样板污染 | 8 | 0 | 6 | 1 | 1(W) | 0 | 否 |
| D9 正向业务对齐 | 屏态×触摸 / 控件命中 / 边界对话框 | 11 | 0 | 10 | 1 | 0 | 0 | 否（NEW 偏少如实标注）|
| D10 真机与设备侧 | E2E 坐标 / 属性判据 / 设备 IP | 10 | 0 | 9 | 1 | 0 | 0 | 否（NEW 归 D2 主域）|
| **合计** | | **122** | **15** | **93** | **11** | **3** | **0** | **0** |

> **四类计数口径**：**真问题 108**（NEW 15 + 持续↔前轮 93；每条 file:line + ≤60 字证据；P0=0——本轮为静态审计 + 沙箱负向自检 + 5 项改值实测，无设备实测崩溃/错位实例，按纪律不造 P0；P1=2 来自可复现门禁漏检；P2=17、P3=14，P2/P3 标待人工核定）/ **跨域重复 11**（归主域，不重复计入真问题）/ **↔已修·观察 3**（表内不计）/ **撤回 0** / **未开域 0**。目标 100 候选，实列 122（= 108 真 + 11 重复 + 3 表内不计），**未硬凑**——NEW 15 条均有实测/逐行核对证据，其余 93 条为前 17 轮持续项（如实标注，非本轮新发现）。
> FIX_QUEUE F-01~F-40 + 前 17 轮即时修项：逐项打开当前文件核验（§五），标「↔」不重复计真问题。ROUND_17 的 29 条 NEW：父会话已修 6（P1×2 / AI / jboolean / 魔数 / 工具删），余转 F-28~F-40；本轮对"修后残留"重新计数（D2-N1~N6）。

---

## 二、逐域候选清单

### D1 代码质量 — ROUND_17 修复自身（14 条：1 NEW + 10 持续 + 2 跨域重复 + 1 表内不计）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| **D1-N1** | NEW | P2（待人工核定） | `ai.rs:76-82`（ROUND_17 已提交版）— **ROUND_17 距离奖励的 level=1 方向错误**：`eff=sc+move_dist` 配 `ws=999`/`eff<ws`（取最小）→ 新手档选**最近**空格（实测 eff=3/距1），用户"电脑一步一走"未修；且父会话并发改为 `eff>ws`（无空移过滤）一度使 `c_level1_passive_prefers_empty_move` FAIL（实测 to=25 吃子）。详见 §四 W-01；**末态**已加 `d.rank==RANK_EMPTY` 且 6/6 PASS（正面），本条记录 ROUND_17 修复自身缺陷的历史实证。 |
| D1-01 | 持续↔ROUND_01-17 | P2 | `jni.rs:722,983,1028` — ×1.25 造 900 再 ×0.8 还原的数学 no-op（↔前轮）。 |
| D1-02 | 持续 | P2 | `state.rs:190` — `pieces_left` 自承"无增量递减"，开局 25/25 后不更新。 |
| D1-03 | 持续 | P2 | `ai.rs:10-18` vs `state.rs:rank_of` — 两套 rank 归一化（rank_norm 不侧辨 vs rank_of 侧辨）。 |
| D1-04 | 持续 | P3 | `save.rs` `validate_state(&mut st);` 返回值丢弃，契约不自明。 |
| D1-05 | 持续 | P3 | `log.rs:146-147` — 连续两行重复 `#[cfg(target_os="android")]`。 |
| D1-06 | 持续 | P3 | `log.rs:106` — FIRED 回滚用 `if let Ok(mut set)`，锁中毒时占位不撤销（↔D1-N4/R17）。 |
| D1-07 | 持续 | P3 | `log.rs:85-109` — F-22 entry 原子化无桌面并发单测（`hook_triggered` 桌面恒 false）。 |
| D1-08 | 持续 | P3 | `asset.rs:446` — `rh = th/28` 硬编码行数与生成器 ROWS 长度隐式耦合，无 `ROWS.len()==28` 门禁。 |
| D1-09 | 持续 | P3 | `asset.rs:491-499` — text_rows 哑行 cx=-9999 被 `(vx.max(0.0) as usize)` clamp 到 (0,0)，靠图集 x=0 透明才不可见。 |
| D1-10 | 持续 | P3 | `jni.rs:726,987,1032` — 注释仍称"view×1.25/×0.8"但几何基准已收敛 720（文案漂移）。 |
| D1-11 | 跨域 | 重复 | D7-N1（purity 正则漏检）/ D2-N1（AGENTS 悬空路由）主域归 D7/D2，本域不重复计。 |
| D1-12 | 表内不计 | — | `jni.rs:19-37` jni_guard **4 臂正确**（jobject/jboolean/jint/void 各一，重复 jboolean 臂已删）；14 导出 + JNI_OnLoad 全走 guard（正面核验，见 §六）。 |

> **正面核验（表内不计）**：① `magic_number_audit.py` 5 项真值逐项改值（78.5→77.5 / 140.5→141.5 / 222.0→223.0 / 71.0→72.0 / 822.0→823.0）沙箱实测**全部 rc=2**，"改真值假绿"已根治（任务书点 4 达成）。② 末态 `ai_pick` level=1 实测 `to=34 dist=4`（走远）、`c_level1_passive_prefers_empty_move` 6/6 PASS。③ `gen_ai_score_bridge_test.py` 仍在（rust_all [4a] 依赖未断，实测文件在位且无逆向依赖）。

### D2 工具链门禁 — 删工具后悬空依赖（21 条：6 NEW + 13 持续 + 1 跨域重复 + 1 表内不计）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| **D2-N1** | NEW | P2 | `AGENTS.md:519,622` — **父会话"清AGENTS路由"未清干净**：暗棋 probe / event_names 两把已删工具仍在活跃工具路由表；clone 用户按图索骥必扑空。 |
| **D2-N2** | NEW | P2 | `align_gate.sh:13,51` — 门禁⑦仍调用**已删** `event_names_alignment_check.py`（:51 硬路径）→ 运行必 `No such file`。删工具但未改调用点。 |
| **D2-N3** | NEW | P2 | `arm32_verify_all.sh:35,45,68,79` — 总入口调 4 把已删工具（arm32_static_evidence.sh / jqt_mem_fuzz_check.sh / arm32_hook_check.sh / vtable_dispatch_fuzz.py），`[ -e ]` 实查全 GONE → 必 FAIL；父会话删 arm32_hook_check.sh 使 :68 新增悬空。 |
| **D2-N4** | NEW | P2 | `gen_align_coverage.py:139` — 覆盖率矩阵生成文案仍引用已删 `event_names_alignment_check.py`，产出"事件名逐名对齐 PASS"的**虚假覆盖声明**。 |
| **D2-N5** | NEW | P3 | `alignment_status_check.py:21,25,41` — 仍把已删 `domain_behavior_align_check.py` / `device_regress_check.sh` 列为在位是判据，恒报"缺失"，口径悬空。 |
| **D2-N6** | NEW | P3 | `rev64/tools/TOOLS.md:36` + `PIPELINE.md:61,177` + `STATIC_EVIDENCE_INDEX.md:17,35,36,42,52` — 工具清单/索引仍列多把已删工具为活跃判据（tex_pipeline / jni_export / fb_ratio / dark_flip_probe 等）。 |
| D2-07 | 持续↔ROUND_17 D2-N3 | P2 | `ui_control_audit.py:198-215` — 后半段"正向 crate 自创 UI / 逆向依据"扫描只 print ✗ 不计 `diff_count`（:66 `return 0 if diff_count==0`），装饰门禁。 |
| D2-08 | 持续 | P2 | `ui_control_audit.py:156` — `uses_orig_atlas = screen in (4屏) and "dlg_label" in asset_src`，asset.rs 任一处出现即认为四屏全用原版字（screen-blind）。 |
| D2-09 | 持续 | P2 | `ui_control_audit.py:143-145` — `best=min(rects,...)` 几何配对非一对一，两原版控件可映射同一 rect 且各自 Δ≤3。 |
| D2-10 | 持续 | P2 | `magic_number_audit.py:46-59` — 散落检查仅覆盖 TRUTH 的 5 个预置值；新增裸几何数（如 1383）不检出（ROUND_17 D2-N6 残留，判据②已修、判据①未扩）。 |
| D2-11 | 持续 | P2 | `e2e_touch_check.sh:13,27,35-39` — 硬编码 900×1600 像素坐标，未像 rust_all.sh:30-42 按 wm size 换算 → 1236×2664 真机错格。 |
| D2-12 | 持续 | P2 | `game_dev_pipeline.sh:14` / `rust_all.sh:12` — `set -uo pipefail` 无 `-e`。 |
| D2-13 | 持续 | P2 | `rust_all.sh:79` — 14 符号判据只 `grep -cE 'Java_com_qwsaeda_App_'` 计数。 |
| D2-14 | 持续 | P2 | `game_dev_pipeline.sh:90-100` / `rust_all.sh:113-135` — 声称覆盖 ui_control_audit 但 [4d] 段实际未调用（注释漂移，真调用在 G3:96）。 |
| D2-15 | 持续 | P3 | `game_dev_pipeline.sh:177` 写 ui_icon_pos(自洽)，`gate_G3` 无独立调用（仅真机分支 rust_all.sh:396）。 |
| D2-16 | 持续 | P3 | `forward_purity_check.py:60-61` 扫 `*.rs/*.md` 两份 glob 拼接，无 de-dup（同文件不会重复，但扩展名硬编码，新增文件类型漏扫）。 |
| D2-17 | 持续 | P3 | `game_dev_pipeline.sh:52` FAIL 诊断先 `tail /tmp/gdp_G0_full.log`（G0 从不写该文件），靠 `||` 回退到 .log；残留 stale _full.log 时读到旧内容。 |
| D2-18 | 持续 | P3 | `game_dev_pipeline.sh:161` gate_G7 把 fuzz_all 全输出重定向，rc 透传；fuzz_all 内 PENDING-GONE 工具段是否真跑未在本轮设备态复验。 |
| D2-19 | 跨域 | 重复 | G0 purity 未挂（已挂，本轮正面）归属 D7 主域；此处仅登记历史。 |
| D2-20 | 表内不计 | — | `game_dev_pipeline.sh:69-70` G0 **已正确挂** `forward_purity_check.py` 且 `|| { ok=1; }` 收 rc（python rc=2→gate rc=1→FAIL）；任务书点 1 达成（正面）。 |

### D3 文档一致性（13 条：5 NEW + 7 持续 + 1 跨域重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| **D3-N1** | NEW | **P1（实测）** | `SPEC_BUSINESS.md:33-57` — **活跃规格仍整列"逆向证据"引用 `0x39e14/0x39f20/0x302b4/0x2a340` 等地址**（30+ 处），父会话"清SPEC逆向依据9处"未清完；purity 门禁 rc=0 放行（RE_BASIS 正则不认裸 0x）。 |
| **D3-N2** | NEW | **P1（实测）** | `SPEC_HUMAN_PLAY.md:187` — "原版 32 位 `0x30320 cmp r1,#11 beq` 反汇编实证"：hex 与"反汇编"间夹 `cmp...`，绕过 `原版\s*0x...\s*反汇编` 正则 → 活跃规格逆向依据不可检出。 |
| **D3-N3** | NEW | P2 | `SPEC_BUSINESS.md:7,31` — "逆向驱动重写（对齐原版 0x39e14/0x39f20）"/"规则条款（对齐原版…+ 逆向函数）"：措辞≠正则模板（`以原版 0x…` / `对齐 C 基准`），漏检。 |
| **D3-N4** | NEW | P3 | `forward_purity_check.py:48-53` — HISTORY_DOCS 含 `RUST_ANYTHING_POC.md`/`FRIDA_DEVICE_PROBE.md`/`REVERSE_ARTICLE_NOTES.md` 三份**已删逆向文档**（commit 3dec38fc），白名单 dead 配置。 |
| **D3-N5** | NEW | P3 | `GATE_REPORT.md:16` + `game_dev_pipeline.sh:58,176` — G0 阶段定义仍写"业务文档+规范+索引存在"，未提新增的 purity 门禁，报告/注释陈旧。 |
| D3-06 | 持续↔F-19 | P3 | `save.rs:4,95,130` — "复盘=明棋范式(强制全 revealed=1)"与 F2 后实现相反。 |
| D3-07 | 持续 | P2 | `render/mod.rs:4-10` — 自述"骨架不执行 wgpu/真机 PENDING"与 gpu.rs 每帧 render pass 相反。 |
| D3-08 | 持续 | P2 | `WGPU_RENDER_DESIGN.md:4,71-79` vs `:91-97` — PENDING/旧 IP 与达成/新 IP 并存。 |
| D3-09 | 持续 | P2 | `RS_DELIVERY_CHECKLIST.md:6,42` — "13 模块/2914 行/82 测试"过期（实 27 .rs / 8767 行 / 127+ 测试）。 |
| D3-10 | 持续 | P2 | `SPEC_HUMAN_PLAY.md:196-197` — §7 复盘语义与 F2 后实现相反。 |
| D3-11 | 持续 | P2 | `SPEC_HUMAN_PLAY.md:205,207` — §8 描述 C 存档格式（stale/cfg）与 Rust JQRS1 不同源。 |
| D3-12 | 持续 | P3 | `lib.rs:11-12` / `asset.rs:145` — "渲染/JNI 壳后续再接"/"当前 450×800"与已实现/真 surface 脱节。 |
| D3-13 | 跨域 | 重复 | D7-N1 purity 正则漏检主域归 D7，本域仅登记（D3-N1/N2/N3 为具体漏检样例）。 |

### D4 渲染 GL/坐标（12 条：11 持续 + 1 跨域重复）— NEW 偏少如实标注

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D4-01 | 持续↔F-02/F-17 | P2 | `asset.rs:511-512` 背景铺满 vs `:514+` 按钮 vt letterbox 两套几何（裁定设计决策）。 |
| D4-02 | 持续 | P2 | `render/gpu.rs:159` — `/data/local/tmp/jq_wgpu_surface` 文件开关决定生产渲染路径（实跑确认在位）。 |
| D4-03 | 持续 | P2 | `render/gpu.rs:520` — `tex_sizes.get(&q.tex)?` 任一纹理缺预热整帧丢弃。 |
| D4-04 | 持续 | P2 | `render/gpu.rs:269-274` — surface 模式存 `win` 无 `impl Drop` 释放。 |
| D4-05 | 持续 | P2 | `wgpu_thread.rs:209,222-224` — `cached_size` 首帧后永不刷新，旋屏仍用旧值。 |
| D4-06 | 持续 | P2 | `render/quad.rs:72-84` — GPU piece quad 丢弃 `_base` 兜底色。 |
| D4-07 | 持续 | P3 | `render/geom.rs:110` vs `gpu.rs:426` — 清屏色蓝灰 vs 黑不一致。 |
| D4-08 | 持续 | P3 | `jni.rs:128-129` — `G_RENDER_WH` 默认 900×1600 作兜底。 |
| D4-09 | 持续 | P3 | `coord.rs:104-106` — `ICON_DRAW_W/H=51/48` 与 `ICON_R=35` 两套尺寸无断言。 |
| D4-10 | 持续 | P3 | `coord.rs:105-106` — `PIECE_ELLIPSE_INV_A/B` 死常量（函数恒 true）未纳入 magic_number_audit WATCH。 |
| D4-11 | 持续 | P3 | `asset.rs:443-447` — `dlg_label` 每帧重复 `texture_rgba(Tex::DlgBatchText)` 查询 28 行。 |
| D4-12 | 跨域 | 重复 | 哑行 clamp 归 D1-09 主域，本域仅登记。 |

### D5 事件规则正确性（13 条：12 持续 + 1 跨域重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D5-01 | 持续↔ROUND_04-17 | P2 | `rules.rs:273-278` — 行营互移 `src_in_camp && is_camp(to) && !adjacent → true` 无距离/阵营约束，蓝营可一步跨红营（↔ROUND_17 D5-N1）。 |
| D5-02 | 持续 | P2 | `save.rs:21-40,105-139` — Replay 无 cfg 快照，rewind_to 还原 cells/turn/mode 无 cfg。 |
| D5-03 | 持续 | P3 | `save.rs:506,515` — cfg[0..4] 经 pu8 接受 0..255（引擎只判 ==1）。 |
| D5-04 | 持续 | P2 | `jni.rs:224-233` — cfgtest clone probe `writable=probe.cfg[4]==0` 恒真。 |
| D5-05 | 持续 | P2 | `jni.rs:236-245` — endtest 钩子在 clone 上跑。 |
| D5-06 | 持续 | P2 | `jni.rs:394-395` — "60 局完整对局"判据消费 run_game_selftest 自身输出（同源自证）。 |
| D5-07 | 持续 | P2 | `rules.rs:234,361` — `mines_cleared[me as usize]` 依赖 Side 判别值作下标。 |
| D5-08 | 持续 | P2 | `rules.rs:520-525` vs `:471-481` — `side_has_normal` 对 SIDE_UNKNOWN 无条件 true。 |
| D5-09 | 持续 | P2 | `rules.rs:419` vs `:471-481` — can_flip 要求 MODE_FLIP，困毙扫描不看 mode。 |
| D5-10 | 持续 | P2 | `rules.rs:218-238` — 暗棋 cfg4 雷/旗门控读 `rank_of(dst)` 真 rank。 |
| D5-11 | 持续 | P3 | `ai.rs:80-82` — move_dist 行列曼哈顿，工兵铁路拐弯路径与曼哈顿不等价。 |
| D5-12 | 持续 | P3 | `evt.rs:14-22,260-269` — EV_MINE(5) 名级=EV_MOVE 同名。 |
| D5-13 | 跨域 | 重复 | 单击即翻抢 AI 回合（ROUND_17 D1-N2）主域归 D1，本域仅登记。 |

### D6 交付物包管理（10 条：9 持续 + 1 跨域重复）— NEW 偏少如实标注

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D6-01 | 持续↔ROUND_05-17 | P2 | `rebuild_rust_apk.sh:106-124` — 装机/对账硬编码 `10.0.182.152:5555`，不 source device.env。 |
| D6-02 | 持续 | P2 | `rust_all.sh:163` — so 对账基准取 `dist/phase_rs_rust.apk` 内 so 而非当前源码产物。 |
| D6-03 | 持续 | P2 | `jni.rs:288,516` + `log.rs:70,77` + `sfx.rs:65` — 硬编码 `/data/user/0/com.qwsaeda.junqirs/...` ×6。 |
| D6-04 | 持续 | P3 | `device.env:10` vs `real_device.sh:18` — PKG_FORWARD 与硬编码 PKG 双份。 |
| D6-05 | 持续 | P3 | `src_rs_rust/target/` — 801MB 构建产物落盘靠 .gitignore。 |
| D6-06 | 持续 | P3 | `Cargo.toml:16-20` — wgpu/jni 依赖仅 android target（派生桌面测试覆盖缺口）。 |
| D6-07 | 持续 | P3 | `rev64/forward/audit/GATE_REPORT.md:2` — 生成时间固定，无 commit 标记。 |
| D6-08 | 持续 | P3 | `dist/MANIFEST.md:2` — 生成日固定 2026-11-17 与内容版本脱节。 |
| D6-09 | 持续 | P3 | 三门禁（ui_control/magic_number/forward_purity）未纳入 MANIFEST 交付基准清单。 |
| D6-10 | 跨域 | 重复 | GATE_REPORT 全 PASS 陈旧归 D2 主域，本域仅登记。 |

### D7 正向纯度 / 翻译忠实度（10 条：3 NEW + 6 持续 + 1 跨域重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| **D7-N1** | NEW | **P1（实测）** | `forward_purity_check.py:34-38` — **RE_BASIS 正则只认特定措辞，裸 `0x…` + "逆向证据/逆向实锤/对齐原版 0x" 全漏**：沙箱实跑当前 SPEC_BUSINESS.md（30+ 裸 0x）→ rc=0 "PASS"。活跃规格的逆向依据不可检出，任务书点 2 的"过窄"面坐实。 |
| **D7-N2** | NEW | P2 | `forward_purity_check.py:55-57` — `is_history_doc` 按 basename 白名单：活跃文档若改名/复制为 `AUD_*` 或 `ROUND_*` 即全豁免；白名单边界是文件名而非内容/目录。 |
| **D7-N3** | NEW | P3 | `forward_purity_check.py:84-88` — 裸 0x 命中既不在 RE_PATH 也不在 RE_BASIS → 连 `history` 警告都不产生，57 处警告不含 SPEC 的 30+ 处地址（静默）。 |
| D7-04 | 持续↔ROUND_04-17 | P2 | `ui.rs:129-132,204-207` + `gametest.rs:151-167` — 30 字节默认布局仍 4 处硬编码。 |
| D7-05 | 持续 | P2 | `asset.rs:8-23` — MENU_TEXT_* 从 C 手抄无自动核对全量。 |
| D7-06 | 持续 | P2 | `render/coord.rs:6-11` — 自称对齐 C view_to_base，但 C 铺满 vs Rust letterbox。 |
| D7-07 | 持续 | P3 | `gametest.rs:170` vs `jni.rs:363` — 明棋自测 cfg[4]=0 / 发货 cfg 全开。 |
| D7-08 | 持续 | P3 | `state.rs:17-18` — Rank::TOP 与 RANK_FLAG 同值别名(12)。 |
| D7-09 | 持续 | P2 | `jni.rs:22,26,30` + `log.rs:62-72` — jq.jni_panic 写而不判（↔F-23）。 |
| D7-10 | 跨域 | 重复 | D3-N1~N3 的 SPEC 具体命中归 D3 主域，本域仅登记门禁机制。 |

### D8 git 卫生与规范（8 条：6 持续 + 1 跨域重复 + 1 W 观察）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D8-01 | 持续↔ROUND_03-17 | P3 | git log `e46e4488` — message 含"全流程 G0-G7 PASS"，但 FIX_QUEUE F-28~F-40 + 本轮 15 NEW 并存，「全 PASS」口径需并列标注。 |
| D8-02 | 持续 | P3 | `ROUND_01.md:249` — `CODE_STYLE 口径更新**` 双星号未闭合。 |
| D8-03 | 持续 | P3 | `ROUND_02.md:25` vs `--status` — 台账自称 113 候选，状态正则实计 114。 |
| D8-04 | 持续 | P3 | `rev64/forward/audit/pipeline/` — BRIEF_01~99 共 99 个同模板任务书 tracked，ROUND 仅 17，样板污染。 |
| D8-05 | 持续 | P3 | WGPU_RENDER_DESIGN / SPEC 等多文档头部"当前态"与正文历史态未分区。 |
| D8-06 | 持续 | P3 | `GATE_REPORT.md:6-13` 全 PASS 与并发 ai.rs 期间实测 G2 FAIL 并存的时序风险（终态已修复需重跑确认）。 |
| D8-07 | 跨域 | 重复 | 并发修改 W 类归 §四，本域仅登记。 |
| — | W 观察 | — | 审计中途 `ai.rs` 未提交并发修改（§四 W-01），末态工作树仅此一处 M；本轮结论按末态出具。 |

### D9 正向业务对齐（11 条：10 持续 + 1 跨域重复）— NEW 偏少如实标注

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D9-01 | 持续↔ROUND_01-17 | P2 | `jni.rs:1015-1019` — 终局 overlay 上方 y820..990 整段可点触发 Replay（隐形命中区）。 |
| D9-02 | 持续 | P2 | `jni.rs:921-925` + `ui.rs:56` — Volume 控件只改 u.volume 状态并 setprop，无 AudioManager 路由。 |
| D9-03 | 持续 | P2 | `asset.rs:564-569` — Stats Info 框画面无内容，统计数字仅 setprop。 |
| D9-04 | 持续 | P2 | `asset.rs:454-479` vs `ui.rs:494-503` — ☰ row1 图标顶部 13px 画了点不到。 |
| D9-05 | 持续 | P3 | `jni.rs:791` — NewGame `_=>` 兜底从 unreachable! 改 setprop，触发点语义持续。 |
| D9-06 | 持续 | P3 | `jni.rs:936` — Replay 控制条注释"view×1.25"实为 720 基准。 |
| D9-07 | 持续 | P3 | `jni.rs:707` — 菜单空白返回 0 无显式防穿透守卫。 |
| D9-08 | 持续 | P3 | `jni.rs:791` — IngameMenu `Some(i)=>setprop("btn{i}")` 通配兜底。 |
| D9-09 | 持续 | P3 | `jni.rs:182-183,987,1019` — save_live_state() 每次覆盖性入口无条件写。 |
| D9-10 | 持续 | P3 | `ui.rs:294` vs `:344` — Rect::contains 半开 vs `*_btn_hit` 闭区间，边界 1px 语义不一致。 |
| D9-11 | 跨域 | 重复 | `open_ingame_menu()` 死函数归 D1 主域，本域仅登记。 |

### D10 真机与设备侧（10 条：9 持续 + 1 跨域重复）— NEW 归 D2 主域

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D10-01 | 持续↔ROUND_03-17 | P2 | `rust_all.sh:143-146` — 可达性 `timeout 5 adb shell echo ok` 单次探测。 |
| D10-02 | 持续 | P2 | `rust_all.sh:208,234` — 场景色数 ≥6（真机 ≥8）无原版基准。 |
| D10-03 | 持续 | P2 | `rust_all.sh:239` — 出屏非黑比 >0.85 固定阈值，纯色可过。 |
| D10-04 | 持续 | P2 | `rust_all.sh:326-333` — "无 Fatal"只 grep 三模式。 |
| D10-05 | 持续 | P2 | `rust_all.sh:267-296` — 触摸序列用 `input tap` 注入非 sendevent。 |
| D10-06 | 持续 | P2 | `rust_all.sh:297` — "重开后棋盘可交互"只读一次 getprop。 |
| D10-07 | 持续 | P2 | `real_device.sh:100-116` — tombstone 判据比较文件名字符串。 |
| D10-08 | 持续 | P3 | `rust_all.sh:319-321` — SELinux 锁死写不进时旧值令判据假绿。 |
| D10-09 | 持续 | P3 | `game_dev_pipeline.sh:19` — 默认 `DEV=10.0.182.152:5555` 写死。 |
| D10-10 | 跨域 | 重复 | E2E 硬坐标归 D2-N11 主域，本域仅登记。 |

---

## 三、撤回误报 / 降级 / 正面观察（单列，不计入 122）

| 编号 | 原怀疑 | 撤回/降级理由（实测/打开当前文件后） |
|---|---|---|
| W-撤1 | AI level1 距离修复"取最小反而一步一走"是**当前真问题** | **降级为历史实证 + W 并发**：审计中父会话并发把 `ws=999/eff<ws` → `ws=-1/eff>ws` → 末态 `+ d.rank==RANK_EMPTY`；末态实测 level1 `to=34 dist=4`（走远）+ `c_level1_passive_prefers_empty_move` 6/6 PASS。当前无缺陷，记录 ROUND_17 原版方向错误作为"修复自身"证据（D1-N1）。 |
| W-撤2 | 删工具误删正向价值工具（rust_all [4a] 断链） | **撤回**：`gen_ai_score_bridge_test.py` 仍在（3751B，无逆向依赖），rust_all.sh:103 调用未被删；抽查被删 16 工具（jni_export/lifecycle_jni/fb_ratio/render_pixel/device_regress）均含逆向路径/C 文件依赖，属逆向域，删除正当。 |
| 正1 | G0 purity 门禁挂对否 | ✅ 挂对：`game_dev_pipeline.sh:70` `python3 ... || { ok=1; }`，python rc=2→gate rc=1→FAIL；当前 rc=0 PASS（任务书点 1 达成）。 |
| 正2 | magic 5 项负向自检覆盖否 | ✅ 全覆盖：5 项逐项改值沙箱实测全部 rc=2（任务书点 4 达成）。 |
| 正3 | jni_guard 重复/遗漏臂 | ✅ 4 臂各一（jobject/jboolean/jint/void），14 导出 + JNI_OnLoad 全走 guard（任务书点 6 达成）。 |

---

## 四、并发修改（W 类，单列）

| 编号 | 时间线 | 处理 |
|---|---|---|
| **W-01** | 审计启动 `HEAD=e46e4488` / clean，`ai.rs:49,89` = ROUND_17 提交版 `ws=999` + `eff < ws`（取最小，level1 选最近空格）。审计中父会话**未提交**改 `ai.rs`：① `ws=-1` + `eff > ws`（无空移过滤）→ 我实测 `c_level1_passive_prefers_empty_move` **FAIL**（to=25 吃子）；② 再加 `&& d.rank == RANK_EMPTY` → 末态实测该测试 **6/6 PASS** + level1 `dist=4` 走远。末态 `git status` 仅 ` M ai.rs`。 | 按**末态**出具结论：ROUND_17 原方向错误记 D1-N1（历史实证）；中间态破测试记入本段不另计；末态正确记正面观察（§三正1 旁边）。本轮不把中间态 FAIL 冒充当前缺陷，也不隐藏父会话迭代事实。 |

---

## 五、FIX_QUEUE F-01~F-40 + 前 17 轮即时修（↔不重复计数，抽样当前文件核验）

| 项 | 当前文件实证（本轮抽查） | 本轮状态 |
|---|---|---|
| F-01 text_rows 中心语义 | `asset.rs:497` 中心语义仍在 | ✅ 已修（↔） |
| F-02 背景 cover/F-17 | `asset.rs:511-512` 铺满 + vt letterbox | ✅ 设计决策撤回（↔） |
| F-03 假按钮 | `jni.rs:712-722` 范围外弹边界对话框 | ✅ 已修 |
| F-04 ☰btn6 软件信息 | `jni.rs:818-825` jq_show_dialog | ✅ 已修 |
| F-05 事件分发 | `jni.rs:531-565` 名→码→sfx | ✅ 已修 |
| F-06 真机判据分流 | `real_device.sh:98-116` / `rust_all.sh` realjudge | ✅ 已修 |
| F-07 复盘 rp.cur | `jni.rs:188-197` cur_set(count) | ✅ 已修 |
| F-08 渲染线程竞态 | `wgpu_thread.rs:52-113` STARTING CAS | ✅ 已修（F-21 转队列）|
| F-09 live_state | `jni.rs:182-184` save_live_state helper | ✅ 已修 |
| F-10 困毙统计 | `gametest.rs:28-49` is_stalemate_terminal | ✅ 已修 |
| F-11 ExitConfirm begin_popup | `jni.rs:649` Game=>begin_popup | ✅ 已修 |
| F-12 OnCreate 重置 | `jni.rs:404-406` 原子清 undo/rp/live | ✅ 已修 |
| F-13 WAV 并发 | 主线程串行观察 | ✅ 观察 |
| F-14 sfx 持久化 | 全仓无 jq_settings.txt / sfx_sound_load | 待修（队列↔）|
| F-15 sfx_for_code 交叉门禁 | `evt.rs:298-301` 码/名全等断言 | 部分修 |
| F-16 ui_icon_pos 第三真值 | 从 coord.rs 正则解析 | ✅ 已修 |
| F-17 背景两套几何 | 设计决策撤回 | 撤回 |
| F-18 N_REPLAY=512 | `save.rs:16` 仍在 | 待修（队列↔）|
| F-19 save 模块头陈旧 | `save.rs:4,95,130` 仍在 | 待修（队列↔）|
| F-20 敌方进对方行营 | `BUSINESS_RISK_LEDGER.md:38-42` 仍登记 | 待修（队列↔）|
| F-21 STOP_GEN 双 Atomic | `wgpu_thread.rs:23-24,66-74` 仍在 | 待修（队列↔）|
| F-22 FIRED 去重 | `log.rs:95-107` entry 原子化 | ✅ 已修（D1-06/07 为残留面）|
| F-23 jq.jni_panic | `jni.rs:22,26,30` 仍写不判 | 待修（队列↔）|
| F-24 install_hooks | G1 无 test -x | 待修（队列↔）|
| F-25 jq.autosave | 写不判 | 待修（队列↔）|
| F-26 G_RENDER_WH 桌面测试 | android-only | 待修（队列↔）|
| F-27 ExitConfirm 清 live_state | `ui.rs:230-239` 仍在 | 待修（队列↔）|
| ROUND_17 即时修 6 条 | purity 挂 G0 / 文档白名单 / AI eff / jboolean 臂 / magic expected / 删 18 工具 | ✅ 已修（本轮 D2-N1~N6 为删改后残留，不重复计原问题）|
| ROUND_17 转队列 ~20 条 | STOP_GEN / 并发测试 / 哑行 clamp / rh 硬编码 / autosave 等 | 转 F-28~F-40（本轮按持续项计，不重复 NEW）|

---

## 六、核验结论

| 分类 | 数量 | 说明 |
|---|---|---|
| 真问题（可复现定位 file:line） | **108** | NEW 15 + 持续↔前轮 93；P0=0，P1=2（purity 正则漏检实测 / SPEC 活跃逆向依据绕过），P2=17，P3=14；P2/P3 待人工核定。 |
| 跨域重复（归主域） | **11** | 已标「↔主域」，不在真问题中重复计数。 |
| ↔已修·观察（表内不计） | **3** | D1-12 / D2-20 / D8 W 观察。 |
| 撤回/降级（单列不计） | **2** | W-撤1（AI 当前态正确，历史实证保留）/ W-撤2（删工具无正向误删，[4a] 依赖未断）。 |
| 并发修改 W 类 | **1** | W-01 父会话迭代 ai.rs，按末态审计。 |
| 未开域 | **0** | 10 域全开；D4/D5/D6/D9/D10 NEW=0 如实标注（多为持续项与跨域主域）。 |
| 候选合计 | 122（= 108 真 + 11 重复 + 3 表内不计；撤回另计） | 达到"100 候选"目标，未硬凑。 |

**分级口径**：P0=0（静态审计 + 沙箱负向自检 + 5 项改值实测 + AI 距离实测，无设备崩溃/错位实例，按纪律不造 P0）。P1=2 均可复现：`forward_purity_check.py` 正则不认裸 `0x…` → 沙箱实跑当前 SPEC rc=0；`SPEC_HUMAN_PLAY.md:187` 反汇编实证绕过正则。P2=17（含 AGENTS 悬空路由 / align_gate⑦ 必崩 / arm32 总入口 4 悬空 / SPEC 逆向依据未清完 / GATE_REPORT 陈旧等）。P3=14。

### 本轮聚焦项结论（对应任务书七点）

| 任务书焦点 | 本轮结论 |
|---|---|
| ①G0 挂 purity 门禁 | **挂对**：`game_dev_pipeline.sh:69-70` 真调并检查 rc，python rc=2→gate FAIL；当前 rc=0 PASS。残留：G0 阶段定义文案未同步（D3-N5）、FAIL 诊断读 stale _full.log（D2-17）。 |
| ②purity 白名单宽窄 | **过窄（主问题）**：`RE_BASIS` 正则只认 `以原版 0x…反汇编`/`对齐 C 基准` 等模板，裸 `0x…` + "逆向证据/实锤/对齐原版 0x" 全漏（D7-N1 P1，SPEC_BUSINESS 30+ 处 / SPEC_HUMAN_PLAY:187 rc=0）；**过宽面**：白名单按 basename，`AUD_*`/`ROUND_*` 前缀全豁免 + 3 个已删文档 dead 配置（D7-N2/N3、D3-N4）。 |
| ③AI 默认难度 eff 修复 | ROUND_17 原版方向错误（取最小→最近空格，实测）已记录（D1-N1）；父会话并发迭代末态正确（空移候选取最远，6/6 PASS，dist=4）。**当前无缺陷**；并发过程记 §四 W-01。 |
| ④magic expected 5 项 | **达成**：5 项逐项改值沙箱实测全部 rc=2，负向自检全覆盖。残留：散落检查仍只守 5 个预置值（↔D2-N6）。 |
| ⑤删 18 工具 | **无正向误删**（[4a] 的 gen_ai_score_bridge_test.py 仍在，抽查被删工具均逆向依赖）；但**悬空依赖未清**：AGENTS 路由（D2-N1）、align_gate⑦（D2-N2）、arm32 总入口 4 处（D2-N3）、coverage/索引文案（D2-N4~N6）。 |
| ⑥jni_guard 重复臂 | **达成**：4 臂各一，14 导出 + JNI_OnLoad 全覆盖，无重复/遗漏。 |
| ⑦全流程 G0-G7 | G0 已挂 purity 且 rc=0；G2 的 ai_pick_decision_check 在并发中间态曾 FAIL（W-01），末态恢复 6/6 PASS。**需在末态重跑全流程确认 GATE_REPORT 全 PASS 非陈旧**（D8-06）。 |

---

## 七、Top P1 明细（2 条，供下轮修复输入）

| 序 | 编号 | 文件:行 | 实测 | 问题 | 修复建议（待人工核定） |
|---|---|---|---|---|---|
| 1 | **D7-N1 / D3-N1 (P1)** | `forward_purity_check.py:34-38` + `SPEC_BUSINESS.md:33-57` + `SPEC_HUMAN_PLAY.md:187` | 沙箱实跑当前 purity 门禁 rc=0 "PASS"，但 SPEC_BUSINESS 规则表"逆向证据"列含 30+ 裸 `0x39e14/0x39f20/0x302b4/0x2a340`，SPEC_HUMAN_PLAY:187 含"0x30320…反汇编实证" | 父会话"清SPEC逆向依据9处"只清了正则命中的措辞，裸 0x 地址整列未动；门禁从"过度严格"修成"对该类逆向依据静默放行"——活跃规格仍拿逆向地址当决策依据，违反 AGENTS「合法依据只有三类」 | ① RE_BASIS 增 `原版\s*0x[0-9a-f]{4,}` / `0x[0-9a-f]{4,}\s*(实证|反汇编|jq_)` / `逆向证据|逆向实锤|逆向驱动` 等泛化规则；② 把 SPEC_BUSINESS 规则表"逆向证据"列改为 rulelay/ruleflip 原文引用（业务第一手），SPEC_HUMAN_PLAY:187 改游戏规则表述；③ 负向自检补"注入裸 0x 地址到 SPEC 应 rc=2"。 |
| 2 | **D3-N2 (P1)** | `SPEC_HUMAN_PLAY.md:187` | "原版 32 位 `0x30320 cmp r1,#11 beq` 反汇编实证"——hex 与"反汇编"间夹 `cmp…`，绕过 `原版\s*0x...\s*反汇编` 正则，rc=0 | 典型"正则模板被自然语言插入词击穿"的假绿；同类措辞在活跃规格多处存在 | 正则改宽松匹配（见上）；并把该句改写为"依据游戏规则：地雷需工兵挖、军旗可翻计入可翻"（父会话已对 F1 裁定做过同类改写，此处遗漏）。 |

> 修复优先级：#1/#2 同属"purity 门禁最后一公里 + 活跃规格逆向依据清零"，最高杠杆（否则 G0 全绿无法证明正向纯度）。随后 D2-N1~N6（删工具后悬空依赖批量清理/标注废弃，避免 clone 用户与门禁调用点踩空）；D8-06 末态重跑全流程确认 GATE_REPORT 非陈旧。业务正确性 P2（行营跨营无限 D5-01 / pieces_left D1-02 / E2E 硬坐标 D2-11）按队列推进。

---

## 八、方法论沉淀（本轮相对 ROUND_17 的改进）

1. **"修复代码本身"继续作为独立审计对象**：ROUND_17 盯 ROUND_16 修复残留，本轮盯 ROUND_17 的 purity 白名单/文档清理/工具删除/AI 方向/魔数 expected 的自身缺陷——特别抓出"父会话声称清完但正则漏检"（D7-N1）和"删工具未改调用点"（D2-N2/N3）两类修后残留。
2. **并发 W 类诚实标注**：审计中途父会话**未提交**迭代 ai.rs（方向错→破测试→修正），不把中间态 FAIL 当当前缺陷、不隐藏迭代过程——按末态出具（§四 W-01），并把 ROUND_17 原方向错误作为历史实证保留（D1-N1）。
3. **负向自检从"注入即测"扩展到"真值源逐项改值"**：magic_number 5 项逐项改值全部 rc=2（5/5 覆盖），比 ROUND_17 单点改值更严；purity 门禁用当前真实 SPEC 直接跑（rc=0 即证漏检），而非只靠读正则推断。
4. **悬空依赖实查而非文档存在性**：对已删 16 工具逐一 grep 全仓引用点，并 `[ -e ]` 实查 arm32_verify_all.sh 的 4 个调用目标全 GONE——把"文档残留"升级为"工具必崩/必 FAIL"（D2-N2/N3）。
5. **诚实 NEW 数量**：15 条 NEW 全部有 file:line + 实测/逐行核对证据，其余 93 条为前 17 轮持续项；D4/D5/D6/D9/D10 NEW=0 如实标注，不为凑 100 编造；撤回 2 条单列（AI 当前态 / 删工具无正向误删）。

---

## 父会话核验结论（待填）

> 本段由父会话在逐条打开当前文件核验后填写（本子代理不预写结论）。

---

## 父会话核验结论（2026-11-24）

逐条核验 15 条 NEW，修 P1 + 用户实机相关 + 悬空依赖：

| 编号 | 发现 | 核验 | 处理 |
|---|---|---|---|
| P1 purity 正则漏检 | 只认固定措辞，裸 0x 地址/反汇编实证全漏，SPEC_BUSINESS 30+ 地址 rc=0 | ✅ 坐实 | 已修：正则加裸 `0x[0-9a-f]{5,}`（5位+=地址，排除 EGL 码/掩码）+ 反汇编/逆向证据/实证措辞 + 否定声明豁免；负向自检注入 SPEC 裸地址→rc=2 ✓ |
| P1 SPEC 逆向依据 | SPEC_HUMAN_PLAY:187 反汇编实证、SPEC_BUSINESS 满篇 0x 地址 | ✅ 坐实 | 已清：SPEC_BUSINESS 系统性改写为业务规则（rulelay/ruleflip/datah 依据），SPEC_HUMAN_PLAY/GAME_DEV_GUIDELINE 清理；purity 现 PASS |
| W-01 AI level=1 | 审计中发现 wf 方向迭代（父会话并发修改） | 核验 | 末态已修：wf 仅空移候选取 eff 最大（走远），保持新手被动不吃子；实测 level1 有吃子机会→选空移、铁路→走远；回归测试 6/6 PASS |
| 悬空依赖 | align_gate/arm32_verify_all 调用已删工具必崩；AGENTS 路由悬空 | ✅ 坐实 | 已删 align_gate.sh + arm32_verify_all.sh，清 AGENTS.md 悬空路由 + FUZZ_PENETRATION 描述 |
| ④magic 5/5 | 逐项改值沙箱 rc=2 | 正面 | 已确认（ROUND_17 修复生效）|
| ⑥jni_guard 4臂 | 各一，14导出+OnLoad 全走 guard | 正面 | 已确认（ROUND_17 删重复臂生效）|
| ⑤删工具无误删 | gen_ai_score_bridge_test.py 仍在，rust_all [4a] 未断 | 正面 | 已确认 |

**回归**：clippy 0 警 + cargo test 127/6/1/8 全绿 + 全流程 G0-G7 PASS。
**门禁负向自检**：purity 注入裸地址→rc=2 ✓ / 改真值→rc=2 ✓（ROUND_17/18 两轮共修 3 处假绿门禁）。
