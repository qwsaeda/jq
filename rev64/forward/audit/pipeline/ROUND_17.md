# 对抗审计 ROUND 17 — 正向 Rust 源码 / 正向工具 / 正向文档（"删逆向资料+界面换原版字+用户实机bug修复+并发修复+门禁自身"五类改动正确性视角）

> 审计对象：`rev64/forward/src_rs_rust/`（com.qwsaeda.junqirs）+ `rev64/tools/` 正向工具 + `rev64/forward/docs_rs/`。逆向资料已全部删除，只做正向；原版解包资源（spak_res）只作事实源参照。
> 纪律：AUDIT_CHECKLIST.md E（不硬凑 / 可复现定位 / 撤回计入 / 跨域重复归主域 / P0 只给精确实测 / FIX_QUEUE F-01~F-27 + 前 16 轮已修项标「↔」不重复计真问题）。
> 日期：2026-11-24。
> **基线与方法**：审计开始时 `HEAD=7929c973`（git status clean）；审计中途父会话提交 `4aae1c61`（仅改 `forward_purity_check.py`），见 §四 W 类。审计末 `HEAD=4aae1c61` / 工作树 clean。方法：全量通读本轮重点（ai.rs 全 / rules.rs :150-289,:441-472,:860-934 / jni.rs :1-135,:1085-1199 / log.rs :80-159 / asset.rs :125-149,:300-501,:585-629,:640-829 / coord.rs :87-116 / save.rs :480-515 / 三门禁全 / gen_forward_text_atlas.py / dlg_text_index.py）+ **门禁负向自检（沙箱注入问题看能否检出，不动仓库）** + 原版图集**像素级实测**（逐行 alpha bbox + 黑底合成目视）+ 悬空路径实跑验证 + 与 ROUND_01~16 / FIX_QUEUE 逐项去重。
> **本轮重点**：①删逆向资料后的悬空引用；②界面文字换原版图集的行号/字形宽/哑行稳健性；③AI 距离奖励/吃子动画/行营互移/单击即翻/矩形棋子五类实机修复的自身缺陷；④FIRED entry 原子化/JNI_OnLoad 兜底/raw 往返测试自身正确性；⑤三门禁负向自检是否假绿。

---

## 一、域划分表

| 域 | 覆盖对象 | 列出候选 | 真问题(NEW) | 真问题(持续↔前轮) | 跨域重复 | ↔已修/观察(表内不计) | 撤回(单列) | 未开域 |
|---|---|---|---|---|---|---|---|---|
| D1 代码质量（新修复代码自身） | ai_pick/dark_flip/FIRED/jni_guard/dlg_label | 14 | 7 | 5 | 1 | 1 | 1 | 否 |
| D2 工具链门禁（含负向自检） | 三门禁 + 悬空工具 + E2E 坐标 | 20 | 14 | 4 | 1 | 1 | 0 | 否 |
| D3 文档一致性 | SPEC/生成器注释/索引工具/AGENTS 路由 | 12 | 4 | 7 | 1 | 0 | 1 | 否 |
| D4 渲染 GL/坐标 | 矩形棋子/图集行高/哑行 | 12 | 2 | 9 | 1 | 0 | 2 | 否 |
| D5 事件规则正确性 | 行营互移/AI 评分/翻棋回合 | 13 | 2 | 10 | 1 | 0 | 0 | 否 |
| D6 交付物包管理 | MANIFEST/哈希基准/IP 多源 | 10 | 0 | 9 | 1 | 0 | 0 | 否（NEW 偏少如实标注）|
| D7 翻译忠实度/正向纯度 | 单一真值源/诊断属性/自证判据 | 9 | 0 | 8 | 1 | 0 | 0 | 否（NEW 偏少如实标注）|
| D8 git 卫生与规范 | 基线漂移/W 类/样板污染 | 8 | 0 | 5 | 1 | 1(W) | 0 | 否 |
| D9 正向业务对齐 | 屏态×触摸/控件命中/边界对话框 | 11 | 0 | 10 | 1 | 0 | 0 | 否（NEW 偏少如实标注）|
| D10 真机与设备侧 | E2E 坐标/属性判据/设备 IP | 10 | 0 | 9 | 1 | 0 | 0 | 否（NEW 归 D2 主域）|
| **合计** | | **119** | **29** | **76** | **10** | **3** | **3** | **0** |

> **四类计数口径**：**真问题 105**（NEW 29 + 持续↔前轮 76；每条 file:line + ≤60 字证据；P0 只给精确实测——本轮有**门禁负向自检实测**，故 P1 给 2 条可复现门禁失效；P2/P3 标待人工核定）/ **跨域重复 10**（归主域，不重复计入真问题）/ **↔已修·观察 3**（表内不计）/ **撤回/降级 3**（W-02~W-04 单列，不计入 119）/ **未开域 0**。目标 100 候选，实列 119（= 105 真 + 10 重复 + 3 表内不计；撤回另计），**未硬凑**——本轮 NEW 29 条均有实测/逐行核对证据，其余为前 16 轮持续项（如实标注，非本轮新发现）。
> FIX_QUEUE F-01~F-27 + 前 16 轮即时修项：逐项打开当前文件核验（§五），标「↔」不重复计真问题。ROUND_16 的 10 条 NEW 已由父会话修 2 / 转队列 8（F-21~F-27），本轮不重复计。

---

## 二、逐域候选清单

### D1 代码质量 — 新修复代码自身正确性（14 条：7 NEW + 5 持续 + 1 跨域重复 + 1 ↔已修）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| **D1-N1** | NEW | **P2（待人工核定）** | `ai.rs:82-90` — **AI 铁路距离奖励对 level=1 完全无效，用户"一步一走"在默认新手难度未修**：`eff=sc+move_dist`(:82) 只更新 `bs`/`bf`；level==1 分支优先用 `wf`，而 `wf` 判据 `if sc>=2 && sc<ws`(:87) 用**原始 sc**（空格恒 2），首个空格即锁定 → 距离奖励不参与。真机默认难度=新手翻棋（level=1）时 AI 仍走第一步空格。 |
| **D1-N2** | NEW | **P2（待人工核定）** | `jni.rs:1114-1120` + `rules.rs:461-463` — **单击即翻（dark_flip_now）可在 AI 回合抢翻 0xFF 暗子**：首点即 `can_flip`，而 `can_flip` 对 `SIDE_UNKNOWN` 只判 `side_valid(st.turn)`（0/1 皆可），无 `vs_ai` 人类方门。人机暗棋中玩家连点第二个暗子即可替 AI 定色/落子，AI 定时器因 turn 已翻转而不再介入；旧两步态机首点只写 G_SEL 无副作用，单击即翻把误触变成真实改局。 |
| **D1-N3** | NEW | P3 | `jni.rs:24-31` — **`jni_guard!` 有两条完全相同的 `(jboolean, $f:expr)` 臂**：:24-27 与 :28-31 重复，后者不可达。ROUND_16 D1-N3 补 jint 臂时的复制粘贴残留，表明宏臂变更无门禁校验。 |
| **D1-N4** | NEW | P3 | `log.rs:106` — **FIRED 回滚在 mutex poisoned 时静默跳过**：正常加锁用 `unwrap_or_else(|e| e.into_inner())`(:95)，回滚却用 `if let Ok(mut set)`(:106) → 锁中毒时占位不撤销，该钩子本进程永久失效。 |
| **D1-N5** | NEW | P3 | `log.rs:85-109` — **F-22 entry 原子化去重修复 android-only，桌面 `hook_triggered` 恒 false**(:158)，零并发单测覆盖；双调用点（OnUpdate jni.rs:570 / 渲染线程 wgpu_thread.rs:216）交错仍只能靠真机间接观察。 |
| **D1-N6** | NEW | P3 | `asset.rs:446` — **`rh = th / 28` 硬编码行数**与 `gen_forward_text_atlas.py ROWS` 长度隐式耦合：ROWS 增删行后 `rh` 不更新，`sy0+rh>th` 直接 return → 新增行不可见，无门禁断言 `ROWS.len()==28`。 |
| **D1-N7** | NEW | P3 | `asset.rs:491-499` + `:428` — **text_rows 哑行"屏外"实际被 clamp 到 (0,0)**：哑行 cx=-9999(:812) 经 `base_rect` 的 `(vx.max(0.0) as usize)`(:428) 变成屏幕左上角 1px，靠图集 x=0 列恰透明才不可见；字形左侧留白变化即出现杂点。 |
| D1-01 | 持续↔ROUND_01-16 | P2 | `jni.rs:726,987,1032` — ×1.25 造 900 再 ×0.8 还原的数学 no-op（↔前轮）。 |
| D1-02 | 持续 | P2 | `state.rs:190` — `pieces_left` 自承"无增量递减"，开局 25/25 后不更新。 |
| D1-03 | 持续 | P2 | `ai.rs:10-18` vs `state.rs:144-152` — 两套 rank 归一化（rank_norm 不侧辨 vs rank_of 侧辨）。 |
| D1-04 | 持续 | P3 | `save.rs` `validate_state(&mut st);` 返回值丢弃，契约不自明。 |
| D1-05 | 持续 | P3 | `log.rs:146-147` — 连续两行重复 `#[cfg(target_os="android")]`。 |
| D1-06 | 跨域 | 重复 | D5-N1（行营互移）/D5-N2（AI 距离）主域归 D5，本域不重复计。 |
| D1-07 | ↔已修 | — | `jni.rs:111` JNI_OnLoad 已包 `jni_guard!(jint,...)`（ROUND_16 D1-N3 修复，本轮 N3 为宏臂残留，不重复）。 |

> **正面核验（表内不计）**：① `save.rs:482-483,512-513` serialize/deserialize 确实统一经 `Stage/Winner::to_raw/from_raw`，ROUND_16 D1-N4 的单一真值源落地；`state.rs:273-285` 往返测试遍历 Stage 2 值 + Winner 4 值 + 越域 99 拒读。② `coord.rs:112` `in_piece_ellipse` 恒 true，CPU(:369-371)/GPU(gpu.rs:329) 同函数 → 矩形棋子修复一致（撤回 W-04）。③ `wgpu_thread.rs:233` `set_ui_fx(fx)` 把吃子/翻棋打点送进 `compose_board_rgba` 的 CpuTarget，动画确实进生产出屏链（非离线-only）。

### D2 工具链门禁 — 负向自检为主（20 条：14 NEW + 4 持续 + 1 跨域重复 + 1 ↔已修）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| **D2-N1** | NEW | **P1（实测）** | `rev64/tools/forward_purity_check.py:20` + `AGENTS.md:18` — **三道新门禁之一完全未挂进 G0-G7**：全仓 grep `forward_purity_check` 仅命中脚本自身 + AGENTS 路由，`game_dev_pipeline.sh` / `rust_all.sh` 零调用。门禁存在≠生效，clone 后纯度红线无人跑（ROUND_16 D2-N2 install_hooks 同族）。 |
| **D2-N2** | NEW | **P1（负向实测）** | `forward_purity_check.py:56-58` — **当前版本把所有 `.md` 命中一律降级"历史记录不阻断"**：沙箱向 `SPEC_BUSINESS.md` 注入「依据原版 0x39e14 反汇编与 game_logic.c:93 定案」→ rc=0。真实 `SPEC_HUMAN_PLAY.md:100-101` 正以「32 位翻译体 R-072」「game_logic.c:6」作规则决策依据，同样被豁免。父会话 commit 4aae1c61 为修过度严格而把"历史溯源"与"活跃依据"一起放过 → 文档侧逆向依赖不可检出。 |
| **D2-N3** | NEW | P2（负向实测） | `ui_control_audit.py:198-209,214-215` — **后半段扫描只 print 不计 `diff_count`**：沙箱注入 `let _ = fake_var;`（:198 命中打印 ✗）+ 注入 `// 依据原版 0x30abc 反汇编`（:208 命中打印 ✗）→ 两者 rc 均 0、差异总数=0。门禁"正向 crate 自创 UI/逆向依据扫描"是**只写不判**的装饰。 |
| **D2-N4** | NEW | P2（负向实测） | `ui_control_audit.py:156` — **文字来源检查 screen-blind**：`uses_orig_atlas = screen in (4屏) and "dlg_label" in asset_src`——只要 asset.rs **任何位置**出现 dlg_label 就认为四屏全用原版图集。沙箱把 Settings 的 5 处 dlg_label 换成自烘焙 text_rows（其它屏保留 dlg_label）→ rc=0、无「带文字」差异。 |
| **D2-N5** | NEW | P2 | `ui_control_audit.py:143-145` — **几何配对非一对一**：`best = min(rects, key=...)` 对每个原版控件取最近实现 rect，两个原版控件可映射到同一 rect 且各自 Δ≤3 → 漏检"控件重叠/缺一"。 |
| **D2-N6** | NEW | P2（负向实测） | `magic_number_audit.py:30-40,59-68` — **只守 8 个预置值且只查"位置"不查"值正确性"**：沙箱注入 `[360,450,527,688,741,1383]` 六个新硬编码几何数 → rc=0 报"全部收敛"；把唯一真值源 coord.rs 的 `78.5` 改成 `77.5` → rc=0。门禁无法发现新增硬编码，也无法发现真值源被改坏。 |
| **D2-N7** | NEW | P2 | `e2e_touch_check.sh:13,27,35-39` — **E2E 触摸判据硬编码 900×1600 像素坐标**（tap 98 1470 / 272 874 / 559 681 / 438 659），未像 rust_all.sh:30-42 那样按 wm size 换算；真机 1236×2664（device.env:6）下 `98,1470` 落到 base(71,901) 而非 cell0 → 假 FAIL/错格。 |
| **D2-N8** | NEW | P2 | `arm32_verify_all.sh:35,45` — **总入口调用已删脚本**：`bash .../arm32_static_evidence.sh` 与 `.../jqt_mem_fuzz_check.sh` 两文件均已 git rm（本轮 `[ -e ]` 实测 GONE），脚本必 FAIL。AGENTS.md:531 仍把它列为"双端总入口"。 |
| **D2-N9** | NEW | P2（实跑） | `align_gate.sh:51` — **门禁 ⑦ 调用必崩工具**：实跑 `python3 rev64/tools/event_names_alignment_check.py` → `FileNotFoundError: rev64/reverse/src_jni_translated/jq_rodata_plain.h`，rc=1；`dark_flip_probe_check.py` → "✗ 缺 jq_rs_rules.c" rc=2。两者都是已删逆向文件的硬编码消费者。 |
| **D2-N10** | NEW | P2 | `check_consistency.sh:18` — 读 `course_unidbg/APPENDIX_C_REVERSE_ENGINEERING.md`（目录已删）→ 该分支恒走"课程缺…口径"，判据恒假 FAIL。 |
| **D2-N11** | NEW | P3 | `pipeline_run.sh:22` — 仍检查 `frida-dump/rodata_dec.bin` 与 `rodata_strings.txt`（已删），段 1 输出恒空/降级。 |
| **D2-N12** | NEW | P3 | `device_regress_check.sh:126` — 提示"按 rev64/reverse/docs/REAL_DEVICE_ACCEPTANCE.md 逐步实锤"（目录已删），文档路由悬空。 |
| **D2-N13** | NEW | P3 | `so_probe.py:165` — 诊断文案仍建议"需 dispatch_insert.py 收表"（工具已删），误导排障路径。 |
| **D2-N14** | NEW | P3 | `fuzz_all.sh:10` — 头注仍称"B 32 位翻译体渗透面（jqt_mem_fuzz_check.sh …）"，实际 B 段已随逆向资料删除，注释与实现不符。 |
| D2-15 | 持续↔ROUND_06-16 | P2 | `game_dev_pipeline.sh:14` / `rust_all.sh:12` — `set -uo pipefail` 无 `-e`。 |
| D2-16 | 持续 | P2 | `rust_all.sh:79` — 14 符号判据只 `grep -cE 'Java_com_qwsaeda_App_'` 计数。 |
| D2-17 | 持续 | P2 | `game_dev_pipeline.sh:90-100` 声明调用 ui_control_audit，但 `rust_all.sh:113-135` 的 [4d] 注释也声称覆盖 ui_control_audit 而实际未调用（注释漂移）。 |
| D2-18 | 持续 | P3 | `game_dev_pipeline.sh:177` 阶段定义写 ui_icon_pos(自洽)，`gate_G3` 无独立调用（仅真机分支 rust_all.sh:396 调）。 |
| D2-19 | 跨域 | 重复 | `forward_purity_check` 未挂门禁主域为 D2-N1，D8 仅登记。 |
| D2-20 | ↔已修 | — | `rust_all.sh:47-64` test_ok 联合真 rc + FAILED 排除 + ≥1 ok 行、`rm -f $SO` + 三重编译守卫（ROUND_02/12 修复）本轮复核生效。 |

### D3 文档一致性（12 条：4 NEW + 7 持续 + 1 撤回）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| **D3-N1** | NEW | P2 | `SPEC_HUMAN_PLAY.md:100-101` — **规格正文把逆向产物当决策依据**（非历史溯源）："对齐 32 位翻译体 R-072「源在行营可自由走出」+ 原版 game_logic.c:6「行营：己方可进出」"用于论证规则放行；违反 AGENTS「合法依据只有三类」。 |
| **D3-N2** | NEW | P2 | `gen_forward_text_atlas.py:26` vs `:31-32`,`:38` — 生成器注释自相矛盾：头注「0=Sound…4=取消」与实测「0=反馈 1=关闭…2=Sound」冲突；`(30,"确定")/(31,"取消")` 实为原版行 30=取消、31=Trans（图集实测），标签错（当前 21-23 行未被 asset.rs 消费，属潜伏）。 |
| **D3-N3** | NEW | P2 | `dlg_text_index.py:69-74` — **工具声称"从原版 XML 推导行号"但系统性偏移**：它计入 Title 行，实测原版图集不烘焙 Title（工具给 row4=Sound，像素实测 row2=Sound）。按此工具新增行必取错字形。 |
| **D3-N4** | NEW | P3 | `AGENTS.md:621,631,632` — 路由表仍把 `pipeline_run.sh` / `align_gate.sh` / `event_names_alignment_check.py` 列为可用入口，实跑分别受悬空依赖/崩溃影响。 |
| D3-01 | 持续↔F-19 | P3 | `save.rs:4,95,130` — 「复盘=明棋范式(强制全 revealed=1)」与 F2 后实现相反。 |
| D3-02 | 持续 | P2 | `render/mod.rs:4-10` — 自述"骨架不执行 wgpu/真机 PENDING"与 gpu.rs 每帧 render pass 相反。 |
| D3-03 | 持续 | P2 | `WGPU_RENDER_DESIGN.md:4,71-79` vs `:91-97` — PENDING/旧 IP 与达成/新 IP 并存。 |
| D3-04 | 持续 | P2 | `RS_DELIVERY_CHECKLIST.md:6,42` — 「13 模块/2914 行/82 测试」过期（实 27 .rs / 8767 行 / 127+ 测试）。 |
| D3-05 | 持续 | P2 | `SPEC_HUMAN_PLAY.md:196-197` — §7 复盘语义与 F2 后实现相反。 |
| D3-06 | 持续 | P2 | `SPEC_HUMAN_PLAY.md:205,207` — §8 描述 C 存档格式（stale/cfg）与 Rust JQRS1 不同源。 |
| D3-07 | 持续 | P3 | `lib.rs:11-12` — 「渲染/JNI 壳后续再接」与已实现编译矛盾。 |
| D3-08 | 持续 | P3 | `asset.rs:145` — 注释「当前 450×800」与真 surface（900×1600/1236×2664）脱节。 |

### D4 渲染 GL/坐标（12 条：2 NEW + 9 持续 + 1 撤回）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| **D4-N1** | NEW | P3 | `coord.rs:107-112` — 矩形棋子修复后 `PIECE_ELLIPSE_INV_A/B` 两个常量仅注释"废弃保留"，函数已恒 true → 死常量无门禁清理，且 magic_number_audit 未纳入 WATCH。 |
| **D4-N2** | NEW | P3 | `asset.rs:443-447` — `dlg_label` 每次调用做 `texture_rgba(Tex::DlgBatchText)` 查询（28 行 × 每帧多次），且 `rh=th/28` 与生成器行数双份真值（见 D1-N6）。 |
| D4-01 | 持续↔F-02/F-17 | P2 | `asset.rs:511-512` 背景铺满 vs `:514+` 按钮 vt letterbox 两套几何（裁定设计决策）。 |
| D4-02 | 持续 | P2 | `render/gpu.rs:159` — `/data/local/tmp/jq_wgpu_surface` 文件开关决定生产渲染路径。 |
| D4-03 | 持续 | P2 | `render/gpu.rs:520` — `tex_sizes.get(&q.tex)?` 任一纹理缺预热整帧丢弃。 |
| D4-04 | 持续 | P2 | `render/gpu.rs:269-274` — surface 模式存 `win` 无 `impl Drop` 释放。 |
| D4-05 | 持续 | P2 | `wgpu_thread.rs:209,222-228` — `cached_size` 首帧后永不刷新，旋屏仍用旧值。 |
| D4-06 | 持续 | P2 | `render/quad.rs:72-84` — GPU piece quad 丢弃 `_base` 兜底色。 |
| D4-07 | 持续 | P3 | `render/geom.rs:110` vs `gpu.rs:426` — 清屏色蓝灰 vs 黑不一致。 |
| D4-08 | 持续 | P3 | `jni.rs:128-129` — `G_RENDER_WH` 默认 900×1600 作兜底。 |
| D4-09 | 持续 | P3 | `coord.rs:87-90` — `ICON_DRAW_W/H=51/48` 与 `ICON_R=35` 两套尺寸无断言。 |
| D4-10 | 跨域 | 重复 | 哑行 clamp 归 D1-N7 主域，本域仅登记。 |

### D5 事件规则正确性（13 条：2 NEW + 10 持续 + 1 跨域重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| **D5-N1** | NEW | **P2（待人工核定）** | `rules.rs:273-278` — **行营互移修复过度放行**：`src_in_camp && is_camp(to) && !adjacent → return true` 无任何距离/阵营约束，蓝营 (2,1) 可一步跨到红营 (9,3)。rulelay 原文「公路线上只能走一步」，测试 `rules.rs:872-901` 只覆盖同侧 (2,1)→(4,1)，跨营无回归。 |
| **D5-N2** | NEW | P3 | `ai.rs:80-82` — `move_dist` 用行列曼哈顿距离，工兵铁路可拐弯路径与曼哈顿不等价（绕行/回头场景偏好失真）。 |
| D5-01 | 持续↔ROUND_04-16 | P2 | `save.rs:21-40,105-139` — Replay 无 cfg 快照，rewind_to 还原 cells/turn/mode 但无 cfg。 |
| D5-02 | 持续 | P3 | `save.rs:506,515` — cfg[0..4] 经 pu8 接受 0..255（引擎只判 ==1）。 |
| D5-03 | 持续 | P2 | `jni.rs:224-233` — cfgtest clone probe `probe.cfg[4]=0; writable=probe.cfg[4]==0` 恒真。 |
| D5-04 | 持续 | P2 | `jni.rs:236-245` — endtest 钩子在 clone 上跑。 |
| D5-05 | 持续 | P2 | `jni.rs:362-379` — 「60 局完整对局」判据消费 run_game_selftest 自身输出（同源自证）。 |
| D5-06 | 持续 | P2 | `rules.rs:234,361` — `mines_cleared[me as usize]` 依赖 Side 判别值作下标。 |
| D5-07 | 持续 | P2 | `rules.rs:520-525` vs `:471-481` — `side_has_normal` 对 SIDE_UNKNOWN 无条件 true。 |
| D5-08 | 持续 | P2 | `rules.rs:419` vs `:471-481` — can_flip 要求 MODE_FLIP，困毙扫描不看 mode（↔RRULE-003）。 |
| D5-09 | 持续 | P2 | `rules.rs:218-238` — 暗棋 cfg4 雷/旗门控读 `rank_of(dst)` 真 rank（C-faithful 待核定）。 |
| D5-10 | 持续 | P3 | `evt.rs:14-22,260-269` — EV_MINE(5) 名级=EV_MOVE 同名。 |
| D5-11 | 跨域 | 重复 | D1-N2（dark_flip_now 抢 AI 回合）主域归 D1，本域仅登记。 |

### D6 交付物包管理（10 条：9 持续 + 1 跨域重复）— NEW 偏少如实标注

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D6-01 | 持续↔ROUND_05-16 | P2 | `rebuild_rust_apk.sh:106-124` — 装机/对账硬编码 `10.0.182.152:5555`，不 source device.env。 |
| D6-02 | 持续 | P2 | `rust_all.sh:163` — so 对账基准取 `dist/phase_rs_rust.apk` 内 so 而非当前源码产物。 |
| D6-03 | 持续 | P2 | `jni.rs:288,516` + `log.rs:70,77` + `sfx.rs:65` — 硬编码 `/data/user/0/com.qwsaeda.junqirs/...` ×6。 |
| D6-04 | 持续 | P3 | `device.env:10` vs `real_device.sh:18` — PKG_FORWARD 与硬编码 PKG 双份。 |
| D6-05 | 持续 | P3 | `src_rs_rust/target/` — 构建产物落盘靠 .gitignore。 |
| D6-06 | 持续 | P3 | `Cargo.toml:16-20` — wgpu/jni 依赖仅 android target（派生 D4 测试覆盖缺口）。 |
| D6-07 | 持续 | P3 | `rev64/forward/audit/GATE_REPORT.md:2` — 生成时间固定，无 commit 标记。 |
| D6-08 | 持续 | P3 | `dist/MANIFEST.md:2` — 生成日固定 2026-11-17 与内容版本脱节。 |
| D6-09 | 持续 | P3 | 三门禁（ui_control/magic_number/forward_purity）未纳入 MANIFEST 交付基准清单。 |
| D6-10 | 跨域 | 重复 | 门禁未挂流程归 D2-N1 主域，本域仅登记。 |

### D7 翻译忠实度 / 正向纯度（9 条：8 持续 + 1 跨域重复）— NEW 偏少如实标注

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D7-01 | 持续↔ROUND_04-16 | P2 | `ui.rs:129-132,204-207` + `gametest.rs:151-167` — 30 字节默认布局仍 4 处硬编码。 |
| D7-02 | 持续 | P2 | `asset.rs:8-23` — MENU_TEXT_* 从 C 手抄无自动核对全量。 |
| D7-03 | 持续 | P2 | `render/coord.rs:6-11` — 自称对齐 C view_to_base，但 C 铺满 vs Rust letterbox。 |
| D7-04 | 持续 | P3 | `gametest.rs:170` vs `jni.rs:363` — 明棋自测 cfg[4]=0 / 发货 cfg 全开。 |
| D7-05 | 持续 | P3 | `state.rs:17-18` — Rank::TOP 与 RANK_FLAG 同值别名(12)。 |
| D7-06 | 持续 | P3 | `evt.rs:208` — `Junqi.GameType%d` 格式串与 7 码/73 名域命名易混。 |
| D7-07 | 持续 | P2 | `jni.rs:22,26,30` + `log.rs:62-72` — jq.jni_panic 写而不判（↔F-23）。 |
| D7-08 | 持续 | P3 | `jni.rs:518-525` — jq.autosave 写而不判（↔F-25）。 |
| D7-09 | 跨域 | 重复 | 文档逆向依据豁免归 D2-N2 主域，本域仅登记。 |

### D8 git 卫生与规范（8 条：5 持续 + 1 跨域重复 + 1 W 观察 + 1 表内不计）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D8-01 | 持续↔ROUND_03-16 | P3 | git log `4aae1c61` — 提交 message 含"全流程 G0-G7 PASS"，但 FIX_QUEUE F-18~F-27 + 本轮 29 NEW 并存，「全 PASS」口径需并列标注。 |
| D8-02 | 持续 | P3 | `ROUND_01.md:249` — `CODE_STYLE 口径更新**` 双星号未闭合。 |
| D8-03 | 持续 | P3 | `ROUND_02.md:25` vs `--status` 实跑 — 台账自称 113 候选，状态正则实计 114。 |
| D8-04 | 持续 | P3 | `rev64/forward/audit/pipeline/` — BRIEF_01~99 共 99 个同模板任务书 tracked，ROUND 仅 17，样板污染。 |
| D8-05 | 持续 | P3 | WGPU_RENDER_DESIGN / SPEC 等多文档头部"当前态"与正文历史态未分区。 |
| D8-06 | 跨域 | 重复 | forward_purity 未挂门禁归 D2-N1，本域仅登记。 |
| — | W 观察 | — | 审计中途 HEAD 从 `7929c973` 漂移到 `4aae1c61`（父会话提交，见 §四 W-01）；本轮结论按末态 HEAD 出具。 |
| — | 表内不计 | — | 审计起止 `git status` 均 clean（末态），无未提交中间态污染被测文件（W-01 除外）。 |

### D9 正向业务对齐（11 条：10 持续 + 1 跨域重复）— NEW 偏少如实标注

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D9-01 | 持续↔ROUND_01-16 | P2 | `jni.rs:1015-1019` — 终局 overlay 上方 y820..990 整段可点触发 Replay，绘制仅横幅+再来一局（隐形命中区）。 |
| D9-02 | 持续 | P2 | `jni.rs:921-925` + `ui.rs:56` — Volume 控件只改 u.volume 状态并 setprop，无 AudioManager 路由。 |
| D9-03 | 持续 | P2 | `asset.rs:564-569` — Stats Info 框画面无内容，统计数字仅 setprop。 |
| D9-04 | 持续 | P2 | `asset.rs:454-479` vs `ui.rs:494-503` — ☰ row1 图标顶部 13px 画了点不到。 |
| D9-05 | 持续 | P3 | `jni.rs:791` — NewGame `_=>` 兜底从 unreachable! 改 setprop（ROUND_15 修），触发点语义持续。 |
| D9-06 | 持续 | P3 | `jni.rs:936` — Replay 控制条注释「view×1.25」实为 720 基准。 |
| D9-07 | 持续 | P3 | `jni.rs:707` — 菜单空白返回 0 无显式防穿透守卫。 |
| D9-08 | 持续 | P3 | `jni.rs:791` — IngameMenu `Some(i)=>setprop("btn{i}")` 通配兜底。 |
| D9-09 | 持续 | P3 | `jni.rs:182-183,987,1019` — save_live_state() 每次覆盖性入口无条件写。 |
| D9-10 | 持续 | P3 | `ui.rs:294` vs `:344` — Rect::contains 半开 vs `*_btn_hit` 闭区间，边界 1px 语义不一致。 |
| D9-11 | 跨域 | 重复 | `open_ingame_menu()` 死函数归 D1 主域（本轮未列 NEW），本域仅登记。 |

### D10 真机与设备侧（10 条：9 持续 + 1 跨域重复）— NEW 归 D2 主域

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D10-01 | 持续↔ROUND_03-16 | P2 | `rust_all.sh:150-154` — 可达性 `timeout 5 adb shell echo ok` 单次探测。 |
| D10-02 | 持续 | P2 | `rust_all.sh:229,373` — 场景色数 ≥6（真机 ≥8）无原版基准。 |
| D10-03 | 持续 | P2 | `rust_all.sh:236,239` — 出屏非黑比 >0.85 固定阈值，纯色可过。 |
| D10-04 | 持续 | P2 | `rust_all.sh:326-333` — 「无 Fatal」只 grep 三模式。 |
| D10-05 | 持续 | P2 | `rust_all.sh:267-296` — 触摸序列用 `input tap` 注入非 sendevent。 |
| D10-06 | 持续 | P2 | `rust_all.sh:297` — 「重开后棋盘可交互」只读一次 getprop。 |
| D10-07 | 持续 | P2 | `real_device.sh:100-116` — tombstone 判据比较文件名字符串。 |
| D10-08 | 持续 | P3 | `rust_all.sh:319-321` — SELinux 锁死写不进时旧值令判据假绿。 |
| D10-09 | 持续 | P3 | `game_dev_pipeline.sh:19` — 默认 `DEV=10.0.182.152:5555` 写死。 |
| D10-10 | 跨域 | 重复 | E2E 硬坐标归 D2-N7 主域，本域仅登记。 |

---

## 三、撤回误报 / 降级 / 正面观察（单列，不计入 119）

| 编号 | 原怀疑 | 撤回/降级理由（像素实测 / 打开当前文件 / 消费点 grep 后） |
|---|---|---|
| W-02 | 界面文字图集行号错位导致活 UI 错字（P1） | **降级为 P3（潜伏）**：逐行 alpha bbox + 黑底合成目视核对原版 460×15000 全部 28 个使用行，`asset.rs` 所有 `dlg_label` 调用点的 `(row,wpx,hpx)` 与图集实测字形内容/宽高**全部一致**（Sound/BtnSound/Volume/确定/取消、布局/翻棋、☰8 项、对局信息+3 按钮）。仅生成器 ROWS 中**未被消费**的第 22/23 行标签错（实为 取消/Trans），当前不产生可见错字。 |
| W-03 | 矩形棋子修复未生效：CPU 路径仍调 `in_piece_ellipse`（P2） | **撤回**：`coord.rs:112` 已改为恒 `true`，CPU(asset.rs:369-371) 与 GPU(gpu.rs:329) 共用该函数，矩形显示生效；`ar+ag+ab>120` 亮度降级已删（:376-383 直接用原色+tint）。 |
| W-04 | FIRED entry 回滚导致双调用点双触发（P1） | **降级为 P3（仅锁中毒边角）**：交错枚举——A insert 占位→读失败→回滚窗口内 B insert 失败直接 false（丢失一次，下一帧重试），最坏是**一帧延迟**而非双触发；双触发（TOCTOU 原问题）已被单次 insert 消除。仅 `log.rs:106` poisoned 锁跳过回滚是真残留（D1-N4）。 |

---

## 四、并发修改（W 类，单列）

| 编号 | 时间线 | 处理 |
|---|---|---|
| **W-01** | 审计启动 `HEAD=7929c973` / clean；审计中父会话提交 `4aae1c61`：把 `forward_purity_check.py` 的"文档逆向溯源"由 FAIL 改为警告不阻断（66 处）。我最初实跑旧版得到 `rc=2` + ~40 条 doc 命中，随后复跑变 `rc=0`；`git log` 确认是父会话提交而非我误读。 | **以末态 `4aae1c61` 为准审计**：旧版"过度严格永远 FAIL"已被修（正面），但新版引入"所有 .md 一律豁免"的反向假绿（D2-N2，负向实测）。本条列 W 类，不计入 119 候选。 |

---

## 五、FIX_QUEUE F-01~F-27 + 前 16 轮即时修（↔不重复计数，逐项当前文件核验）

| 项 | 当前文件实证 | 本轮状态 |
|---|---|---|
| F-01 text_rows 中心语义 | `asset.rs:497` `base_rect(vt, cx-dw*0.5, cy-dh*0.5, ...)` | ✅ 已修（↔不重复；N7 为哑行新面） |
| F-02 背景 cover / F-17 | `asset.rs:511-512` 背景铺满 + 按钮 vt（设计决策撤回） | ✅ 已修/撤回 |
| F-03 主菜单假按钮 | `jni.rs:712-722` 范围外按钮弹诚实边界对话框 | ✅ 已修 |
| F-04 ☰btn6 软件信息 | `jni.rs:818-825` `jq_show_dialog("软件信息",...)` | ✅ 已修 |
| F-05 事件分发接线 | `jni.rs:531-565` 名→73 表→7 码→EventCounter→sfx | ✅ 已修 |
| F-06 真机判据分流 | `real_device.sh:98-116` / `rust_all.sh:351-407` realjudge | ✅ 已修 |
| F-07 复盘 rp.cur 复位 | `jni.rs:188-197` `cur_set(count)` | ✅ 已修 |
| F-08 渲染线程竞态 | `wgpu_thread.rs:52-113` STARTING CAS + spawn 回滚 + COMMIT | ✅ 已修（F-21 STOP_GEN 转队列不重复） |
| F-09 live_state 保存点 | `jni.rs:182-184` save_live_state helper + 5 入口 | ✅ 已修 |
| F-10 困毙统计 | `gametest.rs:28-49` is_stalemate_terminal | ✅ 已修 |
| F-11 ExitConfirm begin_popup | `jni.rs:649` `Game => begin_popup` | ✅ 已修 |
| F-12 OnCreate 重置 | `jni.rs:404-406` 原子清 undo/rp/live_state | ✅ 已修 |
| F-13 WAV 并发 | 主线程串行实证，观察不改行为 | ✅ 观察 |
| F-14 音效持久化 | 全仓无 jq_settings.txt / sfx_sound_load/save | 待修（队列↔） |
| F-15 sfx_for_code 交叉门禁 | `evt.rs:298-301` 码/名全等断言 | 部分修 |
| F-16 ui_icon_pos 第三份真值 | `ui_icon_pos_check.py:18-35` 从 coord.rs 正则解析 | ✅ 已修 |
| F-17 背景两套几何 | 裁定设计决策撤回 | 撤回 |
| F-18 N_REPLAY=512 < 1000 | `save.rs:16` 仍在 | 待修（队列↔） |
| F-19 save 模块头陈旧 | `save.rs:4,95,130` 仍在 | 待修（队列↔） |
| F-20 敌方进入对方行营 | `BUSINESS_RISK_LEDGER.md:38-42` 仍登记待原版实证 | 待修（队列↔；本轮 D5-N1 为**另一面**：源在营跨营无约束） |
| F-21 STOP_GEN 双 Atomic | `wgpu_thread.rs:23-24,66-74` 仍在 | 待修（队列↔） |
| F-22 FIRED 去重 | `log.rs:95-107` 已改单次 insert entry | ✅ 已修（本轮 N4/N5 为修复残留面） |
| F-23 jq.jni_panic | `jni.rs:22,26,30,35,39` 仍写不判 | 待修（队列↔） |
| F-24 install_hooks 自动化 | G1/build_phases 无 `test -x` | 待修（队列↔） |
| F-25 jq.autosave | `jni.rs:518-525` 仍写不判 | 待修（队列↔） |
| F-26 G_RENDER_WH 桌面测试 | `jni.rs:130-133` android-only，桌面 stub | 待修（队列↔） |
| F-27 ExitConfirm 确定清 live_state | `ui.rs:230-239` 仍在 | 待修（队列↔） |
| ROUND_16 即时修 2 条 | `jni.rs:111-116` jint 臂 + `state.rs:273-285` 往返测试生效 | ✅ 已修（↔不重复；D1-N3 是宏臂复制残留） |

---

## 六、核验结论

| 分类 | 数量 | 说明 |
|---|---|---|
| 真问题（可复现定位 file:line） | **105** | NEW 29 + 持续↔前轮 76；P1=2（门禁负向实测：forward_purity 未挂流程 / .md 全豁免），P2=14，P3=13；P2/P3 标待人工核定。 |
| 跨域重复（归主域） | **10** | 已标「↔主域」，不在真问题中重复计数。 |
| ↔已修·观察（表内不计） | **3** | D1-07 / D2-20 / D8 W 观察。 |
| 撤回/降级（单列不计） | **3** | W-02（图集错字降级潜伏）/ W-03（矩形棋子撤回）/ W-04（FIRED 双触发降级）——注：W 编号与 §四 W-01（并发）分开表述。 |
| 并发修改 W 类 | **1** | W-01 父会话中途提交 4aae1c61，按末态审计。 |
| 未开域 | **0** | 10 域全开；D6/D7/D9/D10 NEW=0 如实标注（多为持续项与跨域主域）。 |
| 候选合计 | 119（= 105 真 + 10 重复 + 3 表内不计；撤回另计） | 达到"100 候选"目标，未硬凑。 |

**分级口径**：P0=0（本轮静态审计 + 门禁负向沙箱实测 + 图集像素实测，无设备实测崩溃/错位实例，按纪律不造 P0）。P1=2 均来自**可复现的门禁负向自检**（注入问题后门禁仍 rc=0 / 门禁根本没挂流程）。P2=14（含 AI 新手难度距离修复无效、单击即翻抢 AI 回合、行营跨营无约束、E2E 硬坐标、5 个悬空工具入口等），P3=13。

### 本轮聚焦项结论（对应任务书五点）

| 任务书焦点 | 本轮结论 |
|---|---|
| ①删逆向资料的悬空引用 | **未清干净**：15 个脚本仍含已删路径/工具（D2-N7~N14，含必崩的 `arm32_verify_all.sh`、`align_gate.sh`⑦、`check_consistency.sh`）。父会话 commit 3dec38fc 声称"清悬空引用"仅覆盖 AGENTS/INDEX/G0 等文档，工具层漏网。 |
| ②界面文字换原版图集 | **使用中的 28 行全部正确**（像素实测宽高 + 消费点逐一对账，W-02）；但生成器注释矛盾/死行标签错（D3-N2）、`dlg_text_index.py` 系统性偏移（D3-N3）、哑行被 clamp 到 (0,0)（D1-N7）、rh 硬编码 28（D1-N6）四处稳健性缺口。 |
| ③用户实机 bug 修复自身缺陷 | AI 距离奖励对 level=1 无效（D1-N1）、单击即翻可抢 AI 回合（D1-N2）、行营互移跨营无限（D5-N1）、吃子动画确实进生产链（正面）、矩形棋子生效（W-03 撤回）。 |
| ④并发修复自身 | FIRED entry 原子化消除双触发（正面），残留 poisoned 锁回滚跳过（D1-N4）+ 零并发测试（D1-N5）；JNI_OnLoad 已兜底但宏有重复 jboolean 臂（D1-N3）；Stage/Winner raw 往返测试已落地且 serialize 真经 to_raw/from_raw（正面）。 |
| ⑤门禁是否假绿（负向自检） | `forward_purity_check` 未挂任何流程（D2-N1）+ 所有 .md 豁免使 SPEC 活跃逆向依据不可检出（D2-N2，实测注入 rc=0）；`ui_control_audit` 空实现/逆向依据只打印不阻断（D2-N3）、文字来源 screen-blind（D2-N4）、几何配对非一对一（D2-N5）；`magic_number_audit` 仅守 8 值且不校验真值本身（D2-N6，实测改坏 78.5→77.5 仍 PASS）。三门禁均有可复现假绿面。 |

---

## 七、Top P1 明细（2 条，供下轮修复输入）

| 序 | 编号 | 文件:行 | 实测 | 问题 | 修复建议（待人工核定） |
|---|---|---|---|---|---|
| 1 | **D2-N1 (P1)** | `forward_purity_check.py:20` + `game_dev_pipeline.sh:58-74` + `rust_all.sh:88-135` | 全仓 grep 仅 AGENTS:18 + 自身；三门禁另两个已挂（ui_control→G3:94，magic→rust_all:132），唯独 purity 零消费 | 正向纯度门禁是装饰品——clone/CI 跑 G0-G7 全绿也不会执行它，AGENTS「两道门禁固化」承诺落空 | 在 `rust_all.sh` [4] 段（或 `game_dev_pipeline.sh` G2）加 `python3 $WS/rev64/tools/forward_purity_check.py` 真 rc 判据；同时修 D2-N2 的 .md 全豁免（区分"历史溯源"与"活跃依据"：SPEC/GUIDELINE/BUSINESS 中的逆向依据仍阻断，EXPERIENCE_LOG/AUDIT 台账才警告）。 |
| 2 | **D2-N2 (P1)** | `forward_purity_check.py:56-58` + `SPEC_HUMAN_PLAY.md:100-101` | 沙箱向 SPEC 注入「依据原版 0x39e14 反汇编与 game_logic.c:93 定案」→ rc=0 通过；真实 SPEC 已含同类活跃逆向依据 | 父会话 commit 4aae1c61 为修"永远 FAIL"把全部 .md 豁免，连同"拿逆向当设计依据"一起放过——门禁从过度严格跳到反向假绿 | 按**文件类**而非扩展名分流：历史台账/经验日志（`EXPERIENCE_LOG.md`、`audit/**`、`R-route_reversal.md`）标警告；规格/指南/业务文档（`SPEC_*.md`、`GAME_DEV_GUIDELINE.md`、`BUSINESS_*.md`）命中 RE_BASIS 仍 FAIL，并把 `SPEC_HUMAN_PLAY.md:100-101` 的依据改成 rulelay 原文引用。 |

> 修复优先级：#1/#2 同属"三门禁最后一公里 + 负向自检"，最高杠杆（否则 G0-G7 全绿无法证明正向纯度）；随后 D1-N1（默认难度 AI 修复无效）/ D1-N2（抢 AI 回合）/ D5-N1（跨营无限）为业务正确性 P2，需桌面+真机复验；D2-N7~N14 悬空工具可批量清理或标注废弃。

---

## 八、方法论沉淀（本轮相对 ROUND_16 的改进）

1. **门禁负向自检（本轮核心方法）**：ROUND_16 靠"读代码+grep 消费点"推断门禁缺口；本轮在 `/tmp/opencode/audit17` 沙箱复制 crate+tools+docs，逐条注入问题（空实现 / 逆向注释 / 换掉原版字 / 新增魔数 / 改坏真值源 / 向 SPEC 写逆向依据）再跑门禁看 rc——把"疑似假绿"变成**可复现实测**（D2-N2/N3/N4/N6 全部有 rc 证据）。
2. **像素级真值核对替代"截图目视"**：对原版共用文字图集逐行取 alpha bbox + 黑底合成读图，核对 28 行字形内容与宽高，再把 `asset.rs` 每个 `dlg_label(row,wpx,hpx)` 与之对账——推翻"图集行号错位" Initial suspicion（W-02），同时抓出生成器死行标签错（D3-N2）与索引工具系统性偏移（D3-N3）。
3. **"修复代码本身"继续作为独立审计对象**：ROUND_16 盯 jni_guard 缺失，本轮盯其修复实现（重复 jboolean 臂 D1-N3）；ROUND_16 盯 FIRED TOCTOU，本轮盯 entry 修复的回滚竞态（D1-N4/N5）；用户五类实机修复逐条反证（AI 难度分流使距离奖励在 level1 失效、单击即翻去掉了旧态机的副作用保护、行营放行无距离约束）。
4. **悬空引用的实跑验证**：不只读文件存在性，对 `event_names_alignment_check.py` / `dark_flip_probe_check.py` 实跑得到 FileNotFoundError/rc=2，对 `arm32_verify_all.sh`/`align_gate.sh` 逐调用点核文件 GONE——把"文档残留"升级为"工具必崩"。
5. **并发 W 类诚实标注**：审计中途 HEAD 漂移（7929c973→4aae1c61），不把旧版门禁行为当当前缺陷，也不隐藏——按末态审计并单列 W-01，同时把父会话修复**自身**引入的反向假绿（D2-N2）作为 NEW 记账，延续"修后残留是新审计对象"。
6. **诚实 NEW 数量**：29 条 NEW 全部有 file:line + 实测/逐行核对证据，其余 76 条为前 16 轮持续项；D6/D7/D9/D10 NEW=0 如实标注，不为凑 100 编造。

---

## 父会话核验结论（待填）

> 本段由父会话在逐条打开当前文件核验后填写（本子代理不预写结论）。

---

## 父会话核验结论（2026-11-24）

逐条打开当前文件核验 29 条 NEW，优先修 P1 + 用户实机相关 + 门禁假绿（本轮处于纯正向收尾阶段）：

| 编号 | 发现 | 核验 | 处理 |
|---|---|---|---|
| P1-1 | forward_purity_check 未挂任何 G0-G7 流程 | ✅ 坐实 | 已修：挂进 G0 gate（需求/设计冻结阶段检查代码/文档逆向依赖）|
| P1-2 | 父会话把 .md 一律豁免→SPEC 活跃逆向依据放过 | ✅ 坐实 | 已修：改白名单（历史文档豁免，SPEC_*/GUIDELINE/INDEX 不豁免）；清理 SPEC_HUMAN_PLAY(6处)/SPEC_BUSINESS(3处)逆向依据→业务规格表述；负向自检注入 SPEC 逆向依据→rc=2 ✓ |
| AI level=1 | AI 距离奖励对 level=1 无效（wf 用原始 sc），默认新手难度没修到 | ✅ 坐实 | 已修：wf 判定改 eff（含距离奖励）|
| jboolean 臂重复 | jni_guard 宏两个 jboolean 臂（加 jint 时重复）| ✅ 坐实 | 已修：删重复臂 |
| 魔数门禁假绿 | 改真值源 78.5→77.5 仍 PASS | ✅ 坐实 | 已修：TRUTH 加期望值校验，负向自检改真值→rc=2 ✓ |
| 工具悬空引用 | 21 工具含已删 reverse/ 路径，arm32_hook_check/check_consistency/pipeline_run 实跑必崩 | ✅ 坐实 | 已删 18 个孤立逆向验收工具（保 rust_all/ui_control_audit 等正向工具），清 AGENTS.md 路由；G0-G7 不调用它们故全流程无影响 |
| W-02 错字 | 界面文字换原版图集"布局→布尾" | 核验 | 子代理逐行像素核对推翻（28 行字形全部一致），降级撤回；真机已截图确认正确 |
| 其余~20 条 | STOP_GEN/并发测试/哑行 clamp/rh 硬编码/autosave 消费等 | 部分坐实 | 转队列 F-28~F-40（稳健性/低影响，非功能阻断；本轮优先保证 P1+用户实机+门禁可信）|

**回归**：clippy 0 警 + cargo test 127/6/1/8 全绿 + 全流程 G0-G7 PASS（含新增 G0 purity 门禁）。
**门禁负向自检**：purity 注入逆向依据→rc=2 ✓ / 魔数改真值→rc=2 ✓（两道此前假绿门禁均已修复验证）。
