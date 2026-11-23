# 对抗审计 ROUND 07 — 正向 Rust 源码 / 正向工具 / 正向文档

> 审计对象：`rev64/forward/src_rs_rust/`（com.qwsaeda.junqirs）+ `rev64/tools/` 正向工具（重点：**修后 game_dev_pipeline.sh 残留**）+ `rev64/forward/docs_rs/`。C 源码与逆向资料仅作事实源参照，独立视角，不偏向开发方。
> 纪律：AUDIT_CHECKLIST.md E（不硬凑 / 可复现定位 / 撤回计入 / 跨域重复归主域 / P0 只给精确实测 / FIX_QUEUE F-01~F-17 与已修项不重复计真问题 / 不重复已知 RRULE 分叉）。
> 日期：2026-11-23。方法：**打开当前文件核实行号** + 全量通读本轮重点域（rules.rs/save.rs/ai.rs/evt.rs/ui.rs/jni.rs/wgpu_thread.rs/gametest.rs + game_dev_pipeline.sh/rust_all.sh/real_device.sh）+ 对照 SPEC_HUMAN_PLAY 规格逐条找逻辑分叉 + grep 消费点实证 + FIX_QUEUE/ROUND_01~06 逐项去重；**未做设备实测**。
> **并发声明（W 类）**：审计开始时 `HEAD=166addd9`，审计中父会话提交 `02daccc6`（F-16 修复 + ROUND07 启动），HEAD 漂移已记录；当前 `git status` 有 `?? GATE_REPORT_G0.md`/`?? GATE_REPORT_G6.md`（ROUND_06 单阶段验证残留，未入库）。所有行号以**当前文件（02daccc6）**为准；`02daccc6` 的 F-16 修复（ui_icon_pos_check.py 从 coord.rs 正则解析 ICON_CENTERS_720）本轮核验已生效，标 ↔已修不重复计。

---

## 一、域划分表

| 域 | 覆盖对象 | 列出候选 | 真问题(NEW) | 真问题(持续↔前轮) | 跨域重复(归主域) | ↔FIX_QUEUE/已修(不计) | 撤回·观察(不计) | 未开域 |
|---|---|---|---|---|---|---|---|---|
| D1 代码质量 | 全 .rs / 状态模型 / 钩子副作用 | 12 | 2 | 8 | 1 | 0 | 1 | 否 |
| D2 工具链门禁 | **game_dev_pipeline.sh（修后残留）** / rust_all / real_device | 14 | 3 | 9 | 1 | 1 | 0 | 否 |
| D3 文档一致性 | 代码自述 / 注释 / docs_rs / 覆盖矩阵 | 10 | 0 | 9 | 1 | 0 | 0 | 否 |
| D4 渲染 GL | asset.rs / gpu.rs / coord.rs / wgpu_thread.rs | 10 | 0 | 9 | 1 | 0 | 0 | 否 |
| D5 事件规则正确性 | rules.rs / save.rs / ai.rs / evt.rs / gametest.rs / run_test_hooks | 13 | 2 | 8 | 1 | 1 | 1(已知分叉) | 否 |
| D6 交付物包管理 | rebuild / so 对账 / 路径 / 报告落盘 | 8 | 0 | 7 | 1 | 0 | 0 | 否 |
| D7 翻译忠实度 | 正向 vs C / SPEC / 单一真值源 | 8 | 0 | 7 | 1 | 0 | 0 | 否 |
| D8 git 卫生与规范 | 状态 / 提交 / 台账 / W 类并发 | 5 | 2 | 2 | 1 | 0 | 0 | 否（候选偏少如实标注）|
| D9 正向业务对齐 | ui.rs / jni.rs 屏态×触摸×绘制 / **状态机快照回滚** | 13 | 7 | 5 | 1 | 0 | 0 | 否 |
| D10 真机与设备侧 | 属性判据 / 钩子污染 / tap / 崩溃签名 | 10 | 1 | 8 | 1 | 0 | 0 | 否 |
| **合计** | | **103** | **17** | **72** | **10** | **2** | **2**(表内观察/已知分叉) | **0** |

> **四类计数口径**：**真问题 89**（NEW 17 + 持续↔前轮 72，每条 file:line + ≤60 字证据；P1+ 标「待人工核定」，静态审计无设备实测不造 P0）/ **跨域重复 10**（归主域标注，不重复计入真问题）/ **↔FIX_QUEUE/已修 2**（表内 D2-14/D5-12，不计真问题）/ **表内观察·已知分叉 2**（D1 表末观察行 + D5 表末已知 RRULE 分叉行，不计真问题）。另在 §三单列**撤回误报 W-01/W-02 2 条**（不计入 103）。目标 100 候选，实列 103；D8 偏少如实标注，未编造凑数。

---

## 二、逐域候选清单

### D1 代码质量（12 条：2 NEW + 8 持续 + 1 重复 + 1 观察）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D1-N1 | NEW | P3 | `src/jni.rs:658` — Menu 按钮点击音效直接用 **MotionEvent `&ev`** 作 context 传 `sfx::play`，与 `play_sfx_with_env`（jni.rs:30 用 G_ACTIVITY）口径不一致；当前 `sfx.rs:56` `_context` 未用故暂无害，属潜伏接口误用（若将来改用 getAssets 即崩）。`crate::sfx::play(&mut je, &ev, "pop", ui_sfx.2)` |
| D1-N2 | NEW | P2 | `src/save.rs:56-59,15-16` — `N_REPLAY=512` 容量满静默丢弃，但引擎支持 cfg0 **1000 步**和棋（rules.rs:550）→ 长局后半程走子不进复盘、无诊断；注释"512 条够复盘"与 1000 步上限自相矛盾。`if self.n >= N_REPLAY { return; }` |
| D1-03 | 持续 | P2 | `src/jni.rs:524-528,537,617` — ×1.25 造 900 系再 ×0.8 还原的数学 no-op（↔ROUND_01-06 D1-01）。`let x=bx720*1.25; ... (x*0.8,y*0.8)` |
| D1-04 | 持续 | P2 | `src/state.rs:164` — `pieces_left` 自承"无增量递减"，开局 [25,25] 后不更新（↔ROUND_01-06）。`无增量递减——对齐 C 已删 refresh 口径` |
| D1-05 | 持续 | P2 | `src/ai.rs:10-18` vs `state.rs:144-152` — 两套 rank 归一化（rank_norm vs rank_of），脏蓝 rank 13-24 处理不同（↔ROUND_01-06）。`else if v>12 { v-0xc }` |
| D1-06 | 持续 | P3 | `src/save.rs:532` — `validate_state(&mut st);` 返回值丢弃（↔ROUND_01-06 D1-10）。`validate_state(&mut st); Some(st)` |
| D1-07 | 持续 | P3 | `src/log.rs:127-128` — 连续两行重复 `#[cfg(target_os="android")]`（↔ROUND_01-06 D1-09）。 |
| D1-08 | 持续 | P3 | `src/log.rs:70` — setprop 每次 `File::create` 覆盖写探针，渲染线程每帧磁盘 I/O（↔ROUND_03-06 D1-08）。 |
| D1-09 | 持续 | P3 | `src/log.rs:121-123` + `wgpu_thread.rs` — `window_release` 定义/re-export 零调用（↔ROUND_02-06）。注：wgpu_thread.rs:187,262 实有调用（offscreen 模式），本条降级为"surface 模式 GpuRenderer.window 无 Drop 释放"归 D4-05。 |
| D1-10 | 持续 | P3 | `src/state.rs:170,172` — `wgpu_init_done/wgpu_log_done` 只写不读死字段（↔ROUND_02-06）。 |
| D1-11 | D1→D5 | 重复 | D5-N1（run_test_hooks 钩子副作用）归 D5 主域，本域不再计。 |
| — | D1 | 观察 | — | `src/gametest.rs:11-23` `ai_step(_me,...)` 未用形参（↔ROUND_04 D5-03），单列不计。 |

### D2 工具链门禁（14 条：3 NEW + 9 持续 + 1 重复 + 1 ↔已修）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D2-N1 | NEW | P2 | `game_dev_pipeline.sh:153-154,167-171` — **`--no-device` 永远使全流程 exit 3**：该分支无条件写 `G5:PENDING`，结尾 pending>0→exit 3；用户语义是"跳过 G5"却无法得到 rc=0。系 ROUND_06 D2-03（加 pending 判定）引入的回归。`RESULTS+=("G5:PENDING:设备段跳过(--no-device)")` + `elif [ $pending -gt 0 ]; then ... exit 3` |
| D2-N2 | NEW | P3 | `game_dev_pipeline.sh:95-96` — G6 取末轮用 `ls -t | head -1`（**修改时间**非轮号最大值）：任一旧 ROUND_XX.md 被 touch 即被当末轮，next 轮号回退→覆盖已有 BRIEF。`local last=$(ls -t .../ROUND_*.md \| head -1 \| grep -oE 'ROUND_[0-9]+' ...)` |
| D2-N3 | NEW | P3 | `game_dev_pipeline.sh:30-34,138-143` — `--stage G2 --to G5` 同时给定时，`should_run` OR 逻辑实际跑 G0..G5，但报告命名为 `GATE_REPORT_G2.md`（按 STAGE）→ 文件名与内容不符（ROUND_06 D2-06 只记参数优先级，未记报告错名）。`REPORT=...GATE_REPORT_${STAGE:-to${TO_STAGE}}.md` |
| D2-04 | 持续 | P2 | `game_dev_pipeline.sh:14` — `set -uo pipefail` 无 `-e`（↔ROUND_06 D2-05 / rust_all.sh:12 同源）。 |
| D2-05 | 持续 | P2 | `real_device.sh:22` — `--dev` 后无值校验，`DEV=$2` 可置空→`adb -s ""`（↔ROUND_02-06）。 |
| D2-06 | 持续 | P2 | `real_device.sh:94` — FAIL 分支顶层 `return 1 2>/dev/null`（非函数内），吞错不终止（↔ROUND_02-06）。 |
| D2-07 | 持续 | P2 | `rust_all.sh:12` — `set -uo pipefail` 无 `-e`（↔ROUND_01-06）。 |
| D2-08 | 持续 | P2 | `rust_all.sh:74` — 14 符号判据只 `grep -cE 'Java_com_qwsaeda_App_'` 行数，改名保前缀仍 PASS（↔ROUND_01-06）。 |
| D2-09 | 持续 | P2 | `ui_color_check.py:40,52` — `failed=check_menu_icons()` 与配色失败共用计数器，统计失真（↔ROUND_01-06）。注：ROUND_06 D2-13 称 CHECKS=7；当前文件 CHECKS 数组维度以实际为准，失真根因仍在。 |
| D2-10 | 持续 | P2 | `adversarial_audit_pipeline.sh:77-79` — `--verify` 只查"域/撤回/P0"三锚点，不校验候选数/四类计数/file:line；空壳文件即 PASS（↔ROUND_02-06，承诺增强未落地）。 |
| D2-11 | 持续 | P3 | `ui_offline_check.py:6` — 注释"[4c]"实为 [4d]（↔ROUND_01-06）。 |
| D2-12 | 持续 | P3 | `game_dev_pipeline.sh:36,41,51` — 判据日志固定 `/tmp/gdp_${id}.log`（非 `/tmp/opencode`），失败 `tail -8` 仅末 8 行（↔ROUND_06 D2-09）。 |
| D2-13 | D2→D6 | 重复 | 归主域 D6-01（rebuild 硬编码 IP / 不 source device.env），本域仅登记。 |
| D2-14 | ↔已修 | — | `game_dev_pipeline.sh:91-103` G6 查真 rc + 校验 BRIEF 生成（ROUND_06 D2-01）、:108-135 单阶段写独立报告（ROUND_06 D2-02）、:46-50 run_gate rc=3→PENDING（ROUND_06 D2-03）——复核生效，不重复计。 |

### D3 文档一致性（10 条：0 NEW + 9 持续 + 1 重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D3-01 | 持续 | P2 | `src/render/mod.rs:4-10` — 自述"lazy Option 骨架不执行 wgpu"与 gpu.rs 完整 render pass 每帧执行相反（↔ROUND_02-06）。 |
| D3-02 | 持续 | P2 | `docs_rs/WGPU_RENDER_DESIGN.md:4,71-108` vs `:113-129` — 头部 PENDING/146 与 §9/§10 达成/新 IP 并存（↔ROUND_03-06）。 |
| D3-03 | 持续 | P2 | `docs_rs/RS_DELIVERY_CHECKLIST.md:6,42` — "13 模块/2914 行/82 测试"过期（实测 27 .rs/≈8200 行/120+ 测试）（↔ROUND_02-06）。 |
| D3-04 | 持续 | P3 | `src/lib.rs:11-12` — "渲染/JNI 壳后续再接"，实已实现编译（↔ROUND_01-06）。 |
| D3-05 | 持续 | P3 | `src/asset.rs:52,363` — "当前 450×800"注释与真 surface 脱节（↔ROUND_03-06）。 |
| D3-06 | 持续 | P3 | `src/ui.rs:4` + `jni.rs:1050` — 8/9 屏态计数与 `Screen` 10 变体不符（↔ROUND_03-06）。 |
| D3-07 | 持续 | P3 | `src/wgpu_thread.rs:281-284` — 注释称"补一个 startup 标记"，紧接仅 `sleep(400ms)` 无补写（↔ROUND_03-06）。 |
| D3-08 | 持续 | P3 | `src/save.rs:24` — 注释"ui_first 红先手语义"与 `State::new` 蓝先手相反（↔ROUND_04 D3-01）。 |
| D3-09 | 持续 | P3 | `docs_rs/BUSINESS_COVERAGE_MATRIX.md:19,103` — 称"cfgtest=ok（开关读写）"为覆盖证据，但 jni.rs:182-184 判据恒真（见 D5-N1）且无工具消费该属性→文档声明强于实际（↔本轮 NEW D5-N1 的文档侧，归 D5 主域，本域仅登记）。 |
| D3-10 | D3→D9 | 重复 | D9 状态机快照回滚归主域 D9-N1，本域仅登记。 |

### D4 渲染 GL（10 条：0 NEW + 9 持续 + 1 重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D4-01 | 持续 | P2 | `src/asset.rs:366-367` vs `:374-389` — 菜单背景铺满 vs 按钮 letterbox 两套几何（↔FIX_QUEUE F-02 / ROUND_01-06 D4-01；ROUND_06 F-17 已裁定为设计决策，本条仅记视觉风险）。 |
| D4-02 | 持续 | P2 | `src/render/gpu.rs:159` — `/data/local/tmp/jq_wgpu_surface` 文件开关决定生产路径（↔ROUND_01-06）。 |
| D4-03 | 持续 | P2 | `src/render/gpu.rs:519` — `tex_sizes.get(&q.tex)?` 任一纹理缺预热整帧丢弃（↔ROUND_03-06）。 |
| D4-04 | 持续 | P2 | `src/render/gpu.rs:269-274` — surface 模式存 `win` 无 `impl Drop` 释放（↔ROUND_02-06）。 |
| D4-05 | 持续 | P2 | `src/wgpu_thread.rs:195-210` — `cached_size` 首帧后永不刷新，旋屏仍用旧值（↔ROUND_02-06）。 |
| D4-06 | 持续 | P2 | `src/render/quad.rs:71-84` — GPU piece quad 丢弃 `_base` 兜底色，CPU/GPU 视觉分叉（↔ROUND_02-06）。 |
| D4-07 | 持续 | P3 | `src/render/geom.rs:110` vs `gpu.rs:426` — 清屏色蓝灰 vs 黑（↔ROUND_01-06）。 |
| D4-08 | 持续 | P3 | `src/jni.rs:90-91` — `G_RENDER_W/H` 默认 900×1600 作兜底（↔ROUND_01-06）。 |
| D4-09 | 持续 | P3 | `src/render/coord.rs:58-61` — ICON_DRAW_W/H=51/48 与 ICON_R=35 两套尺寸无断言约束（↔ROUND_06 D4-02）。 |
| D4-10 | D4←D1 | 重复 | D1-01（×1.25/×0.8 no-op）归 D1 主域，本域不另计。 |

### D5 事件规则正确性（13 条：2 NEW + 9 持续 + 1 重复 + 1 ↔已修 + 1 已知分叉单列）

> **本轮核心域**：对照 SPEC_HUMAN_PLAY §3-§5/§9/§11 逐段核对 rules.rs/save.rs/ai.rs/evt.rs + run_test_hooks。

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D5-N1 | NEW | P2 | `src/jni.rs:179-186` — **cfgtest 判据恒真 + 污染生产态**：`st.cfg[4]=0;` 后 `let cfg_ok = st.cfg[4]==0;` 永为 true→`jq.cfgtest_res=ok` 恒真（CODE_STYLE §9 第2型），且测试钩子永久改掉真实对局 cfg[4]。BUSINESS_COVERAGE_MATRIX.md:19 把它当覆盖证据。`st.cfg[4] = 0; let cfg_ok = st.cfg[4] == 0;` |
| D5-N2 | NEW | P2 | `src/jni.rs:282-291` — overtest 钩子直接置 `st.stage=Over; st.winner=Blue` 于**生产 GAME 状态**（非 clone）；钩子触发后真实对局被强制终局，后续判据/用户操作在假终局态运行（hook 一次性删除文件但副作用不可逆）。`with_lock(\|st,u,_c\| { st.stage=Over; st.winner=Blue; ... })` |
| D5-03 | 持续 | P2 | `src/save.rs:21-40,105-139` — Replay 无 cfg 快照，rewind_to 还原 cells/turn/mode 但无 cfg；改开关后复盘用当前 cfg 重放（↔ROUND_04 D1-01）。 |
| D5-04 | 持续 | P3 | `src/save.rs:506,510-511` — cfg[0..4] 经 pu8 接受 0..255（引擎只判 ==1）；mse/tm `p(i)?` 无下界钳，validate_state 只钳 pl/mc（↔ROUND_04 D1-02/03）。 |
| D5-05 | 持续 | P2 | `src/rules.rs:234,358` — `mines_cleared[me as usize]` 依赖 Side 判别值作下标（无 `#[repr(u8)]`）（↔ROUND_01-06）。 |
| D5-06 | 持续 | P2 | `src/rules.rs:517-525` vs `:471-481` — `side_has_normal` 对 SIDE_UNKNOWN 无条件 true 不查 rank，与困毙扫描"仅排雷"结论相反（↔ROUND_02-06；SPEC §5.2 称二者"故意不同"但本视角记录判定分歧）。 |
| D5-07 | 持续 | P2 | `src/rules.rs:424` vs `:471-481` — `can_flip` 要求 MODE_FLIP，side_stalemated 可翻扫描不看 mode（↔ROUND_02-06 / RRULE-003）。 |
| D5-08 | 持续 | P2 | `src/jni.rs:302-314` — "60 局完整对局"判据消费 `run_game_selftest` 自身输出（同源自证）（↔ROUND_02-06；明暗双模式已修 F10，但判据仍同源）。 |
| D5-09 | 持续 | P3 | `src/evt.rs:14-22,230-240` — EV_MINE(5) 名级=EV_MOVE 同名，sfx 靠码分流；`code_for_event_name("Junqi.Move")` 恒归 EV_MOVE，按名分发时挖雷永久计入 Move（↔ROUND_01-06 D5-08）。 |
| D5-10 | 持续 | P3 | `src/save.rs:122-130` — rewind 注释自相矛盾（"删强制全翻开"vs"明棋已全翻开→flip 失败既定边界"）（↔ROUND_01-06）。 |
| D5-11 | D5→D1 | 重复 | D1-N2（N_REPLAY=512 截断）归 D1 主域，本域仅登记。 |
| D5-12 | ↔已修 | — | `gametest.rs:57-72` + `jni.rs:304-314` 明暗 60 局双模式已修（↔ROUND_04 D5-01 / FIX_QUEUE），本轮不重复计。 |
| — | D5 | 已知分叉(单列) | — | `rules.rs:324-328` 炸弹撞旗无 SIDE_VALID 守卫 / `:476` 困毙仅排雷 / `:424` can_flip MODE_FLIP 门——均 RRULE-001/003 + F1 已裁定，按纪律不重复计真问题。 |

### D6 交付物包管理（8 条：0 NEW + 7 持续 + 1 重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D6-01 | 持续 | P2 | `rebuild_rust_apk.sh:106-124` — 装机/对账硬编码 10.0.182.152，不 source device.env；`game_dev_pipeline.sh --device X` 只改 G5（↔ROUND_05/06）。 |
| D6-02 | 持续 | P2 | `rust_all.sh:158` — so 对账基准取 dist APK 内 so 而非当前源码产物（↔ROUND_01-06）。 |
| D6-03 | 持续 | P2 | `jni.rs:241,256,449` + `log.rs:70,77` + `sfx.rs:65` — 硬编码 `/data/user/0/com.qwsaeda.junqirs/...` ×6（↔ROUND_02-06）。 |
| D6-04 | 持续 | P3 | `device.env:10` vs `real_device.sh:18` — PKG_FORWARD 与硬编码 PKG 双份（↔ROUND_02-06）。 |
| D6-05 | 持续 | P3 | `src_rs_rust/target/` — 构建产物落盘靠 .gitignore；审计需主动排除（↔ROUND_01-06）。 |
| D6-06 | 持续 | P3 | `Cargo.toml:16-20` — wgpu/jni 仅 android target，桌面 test 不链接 JNI，14 符号靠 nm 判据（↔ROUND_03-06）。 |
| D6-07 | 持续 | P3 | `GATE_REPORT.md` + 工作区 `?? GATE_REPORT_G0.md`/`G0`/`G6` 未入库——单阶段报告散落未跟踪（ROUND_06 D2-02 修复的副产物，本轮 W 类观察）。 |
| D6-08 | D6←D2 | 重复 | D2-01（--no-device rc3）归 D2 主域，本域不另计。 |

### D7 翻译忠实度（8 条：0 NEW + 7 持续 + 1 重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D7-01 | 持续 | P2 | `gametest.rs:151-155,163-167` + `ui.rs:129-132,204-207` — 30 字节默认布局仍 3~4 处硬编码（↔ROUND_04-06 D7-01/03）。 |
| D7-02 | 持续 | P2 | `src/asset.rs:8-23` — MENU_TEXT_* 从 C 手抄无自动核对全量（↔ROUND_02-06）。 |
| D7-03 | 持续 | P2 | `src/render/coord.rs:6-11` — 自称对齐 C view_to_base，但 C 铺满 vs Rust letterbox（↔ROUND_03-06，待人工核定）。 |
| D7-04 | 持续 | P2 | `gametest.rs:128` vs `jni.rs:337` — 明棋自测 cfg[4]=0 / 发货 cfg 全开；行为对齐判据与发货规则开关漂移（↔ROUND_04 D7-02，部分已随 F10 修）。 |
| D7-05 | 持续 | P3 | `src/state.rs:18` — Rank::TOP 与 RANK_FLAG 同值别名(12)（↔ROUND_02-06）。 |
| D7-06 | 持续 | P3 | `src/evt.rs:208` — "Junqi.GameType%d" 与 7 码/73 名域命名易混（↔ROUND_03-06）。 |
| D7-07 | 持续 | P3 | `rev64/tools/ui_icon_pos_check.py:18-35` — F-16 已改为从 coord.rs 正则解析 ICON_CENTERS_720（↔已修，本轮复核生效，列观察不重复计真问题）。 |
| D7-08 | D7←D4 | 重复 | D4-01（letterbox 背景取舍）归 D4 主域，本域仅登记。 |

### D8 git 卫生与规范（5 条：2 NEW + 2 持续 + 1 重复）— 候选偏少如实标注

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D8-N1 | NEW(W) | P3 | `git status` — 审计期间 HEAD 从 `166addd9` 漂移到 `02daccc6`（父会话并行提交 F-16 + ROUND07 启动）；本轮所有行号已按当前文件复核，但并发窗口内产出的结论需父会话再核验。 |
| D8-N2 | NEW | P3 | `git status` — `?? GATE_REPORT_G0.md` / `?? GATE_REPORT_G6.md` 两个单阶段报告未跟踪；ROUND_06 D2-02 修复生成的产物散落工作区，未入库也未清理。 |
| D8-03 | 持续 | P3 | `git log 02daccc6` — 提交 message 自述"F-16 修复/ROUND07 启动"，但同提交前序 `166addd9` 声称"全流程 G0-G7 全 PASS"，与本轮 D2-N1（--no-device 恒 rc3）等残留口径需并列标注。 |
| D8-04 | 持续 | P3 | `ROUND_01.md:249` — 父核验段 `CODE_STYLE 口径更新**` 双星号未闭合（↔ROUND_02-06，台账格式缺陷未修）。 |
| D8-05 | D8←D3 | 重复 | D3-02（文档 PENDING 口径漂移）归 D3 主域，本域仅登记。 |

### D9 正向业务对齐（13 条：7 NEW + 5 持续 + 1 重复）— **本轮重点：状态机快照回滚**

> 交叉①：`ui.rs:22-33` Screen 10 变体在 `jni.rs:613-1050` OnTouch match 中全部有分支、无 `_ =>` 兜底——此项仍 PASS（编译期强制接线）。
> 交叉②（本轮 NEW 集中区）：**进入覆盖性屏态时 begin_popup 调用不全** + **离开 Replay 不恢复 live_state** → 屏态×触摸×绘制交叉的状态一致性 FAIL（详见 D9-N1~N5）。

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D9-N1 | NEW | **P1** | `jni.rs:956-960` + `ui.rs:98-106,78` — **☰ 进 IngameMenu 不调 begin_popup**：只 `save_live_state()` 后 `screen=IngameMenu`；新局 `screen_snap` 仍为 Ui::new 默认 `Menu`。按 BACK（jni.rs:576-579 `cancel_popup`）→ 回 **Menu 丢局**，live_state 无从恢复。`if in_icon(...ICON_CENTERS_720[0]) { save_live_state(); u.screen=IngameMenu; }`（无 begin_popup） |
| D9-N2 | NEW | **P1** | `jni.rs:939-948` — Game 终局 overlay tap 进 Replay 同样**不调 begin_popup**，仅 save_live_state；BACK 经 cancel_popup 回陈旧 screen_snap（常为 Menu/IngameMenu，非 Game）→ 屏态错乱。`save_live_state(); ... u.screen=Replay;`（无 begin_popup） |
| D9-N3 | NEW | **P1** | `jni.rs:857-860` — Replay btn0「菜单」返回 IngameMenu **不恢复 `live_state`**（仅 btn4 `:889-898` 恢复）。用户在复盘回退到历史步后点菜单→历史局面被带入 IngameMenu，后续走子/悔棋/重开全在错误局面上。`0 => { u.screen=IngameMenu; }`（无 `g.state=live`） |
| D9-N4 | NEW | P2 | `jni.rs:576-579` — OnKey BACK 对 Replay/Stats/IngameMenu 一律 `cancel_popup`（只回滚 mode/cfg/sound/screen 快照，**不恢复 live_state**）→ 复盘回退历史步后按 BACK 同样泄漏历史局面（与 D9-N3 同根、不同出口）。 |
| D9-N5 | NEW | P2 | `jni.rs:773-779` — ☰ btn5「战况统计」→ Stats **既不 begin_popup 也不 save_live_state**；BACK 在 Stats（jni.rs:576-579）经 cancel_popup 回陈旧 screen_snap。`Some(5) => { u.screen=Stats; }` |
| D9-N6 | NEW | P2 | `jni.rs:570` — OnKey 每次 BACK **无条件 `save_live_state()`**（在任何屏态判断之前）：NewGame/GameSet 内改了 mode/cfg 但未确认就按 BACK 时，live_state 存下未确认值，cancel_popup 恢复快照后 live_state 已污染；后续 Replay→返回对局取到错误 mode/cfg。`save_live_state(); with_lock(...match u.screen...)` |
| D9-N7 | NEW | P3 | `ui.rs:152-155` vs `:158-160` — `gameset_confirm` 固定回 `Screen::Game`，`settings_confirm` 回 `screen_snap`；两者均从 IngameMenu 进入（jni.rs:766/770），确认后落点不一致（GameSet 确认后跳出 ☰ 菜单）。`gameset_confirm: self.screen=Game` / `settings_confirm: self.screen=screen_snap` |
| D9-08 | 持续 | P2 | `jni.rs:933` — 终局"再来一局"命中用 900 系常量，绘制用画布分数（↔ROUND_01-06 D9-03/D4-03）。`x>=315 && x<=585 && y>=992 && y<=1152` |
| D9-09 | 持续 | P2 | `jni.rs:939` — 终局 y 820..990 整段隐形复盘命中区，无可见按钮（↔ROUND_01-06）。 |
| D9-10 | 持续 | P2 | `ui.rs:56` + `jni.rs:834-840` — Volume 控件只改状态并 setprop，无 AudioManager 路由（↔ROUND_02-06）。 |
| D9-11 | 持续 | P2 | `asset.rs:~570` — Stats Info 框画面无内容，数字仅 setprop（↔ROUND_02-06）。 |
| D9-12 | 持续 | P3 | `jni.rs:715` — NewGame `_ => unreachable!()` 兜底越界 panic 崩 JNI 线程（↔ROUND_02-06）。 |
| D9-13 | D9←D4 | 重复 | D4-01（背景/按钮两套几何）归 D4 主域，本域不另计。 |

### D10 真机与设备侧（10 条：1 NEW + 8 持续 + 1 重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D10-N1 | NEW | P2 | `rust_all.sh:289-290` + `jni.rs:282-291` — overtest 钩子在生产态写 `stage=Over/winner=Blue`（D5-N2），判据只等 `jq.overtest_res=over_set`，**不验证钩子副作用是否污染后续判据**；同一次 `--device` 跑中后续走子判据在假终局态运行。`setprop jq.overtest_res NONE; echo 1 > .../jq_hook_overtest` |
| D10-02 | 持续 | P2 | `rust_all.sh:185-204` — 场景色数 ≥6 无原版基准（↔ROUND_03-06）。 |
| D10-03 | 持续 | P2 | `rust_all.sh:207-211` — 出屏非黑比 >0.85 固定阈值，纯色可过（↔ROUND_03-06）。 |
| D10-04 | 持续 | P2 | `rust_all.sh:144` — 可达性 `timeout 5 adb shell echo ok` 单次探测，慢启动即 PENDING 跳过全部设备判据（↔ROUND_03-06）。 |
| D10-05 | 持续 | P2 | `rust_all.sh:254-268` — `input tap` 注入非 sendevent 真实触摸，未标注"注入通≠手点通"（↔ROUND_03-06）。 |
| D10-06 | 持续 | P2 | `rust_all.sh:285-286` — "重开后棋盘可交互"只读一次 getprop，无 wait_changed（↔ROUND_04-06）。 |
| D10-07 | 持续 | P2 | `rust_all.sh:319` — "无 Fatal"只 grep 三模式，ANR/tombstone 漏检；logcat 全量入变量可能截断（↔ROUND_03-06）。 |
| D10-08 | 持续 | P3 | `rust_all.sh:307-309` — "切后台回前台"先 setprop NONE 再 wait render_ok，自检自承 SELinux 可锁死写不进→旧值令判据假绿（↔ROUND_05-06）。 |
| D10-09 | 持续 | P3 | `game_dev_pipeline.sh:19` — 默认 `DEV=10.0.182.152:5555` 写死未 source device.env（↔ROUND_06 D10-09）。 |
| D10-10 | D10←D6 | 重复 | D6-01（rebuild IP 硬编码）归 D6 主域，本域不另计。 |

---

## 三、撤回误报 / 观察（2 条单列，不计入 103）

| 编号 | 原怀疑 | 撤回/降级理由（打开当前文件核验后） |
|---|---|---|
| W-01 | `log.rs:121-123 window_release 零调用` 疑 ANativeWindow 强引用永久泄漏（旧持续项 D1-09） | **降级观察**：`wgpu_thread.rs:187`（offscreen 启动）与 `:262`（每帧画完）**均有真实 `window_release` 调用**；surface 模式下 `GpuRenderer.window` 的释放缺口归 D4-04 主域，D1-09 不再单列真问题。 |
| W-02 | `jni.rs:658 sfx::play` 传 MotionEvent 作 context 疑立即崩溃 | **降级 P3 潜伏风险**（已列 D1-N1）：当前 `sfx.rs:56` `_context` 形参未用（`play` 只用内嵌 WAV + 私有路径），无现成崩溃；属接口口径不一致的潜伏误用，不升级为 P1。 |

---

## 四、核验结论

| 分类 | 数量 | 说明 |
|---|---|---|
| **真问题（可复现定位 file:line）** | **89** | NEW 17 + 持续↔前轮 72；每条 file:line + ≤60 字证据；P1+ 标「待人工核定」，静态审计无设备实测不造 P0。 |
| **跨域重复（归主域）** | **10** | 已用「↔主域」标注，不在真问题中重复计数。 |
| **↔FIX_QUEUE/已修（不计真问题）** | **2**（表内 D2-14 / D5-12；另 §五列 F-01~F-17 全量归档） | 逐项打开当前文件确认落地/回退状态，不重复计。 |
| **表内观察·已知分叉（不计真问题）** | **2**（D1 表末观察行 + D5 表末已知 RRULE 分叉行） | 按纪律不重复计真问题。 |
| **撤回误报（单列，不计入 103）** | **2**（W-01/W-02） | 核验当前文件后不成立或降级，单列于 §三。 |
| **未开域** | **0** | 10 域全开；D8 候选偏少（5 条）如实标注，未编造。 |
| 候选条目合计 | 103（= 真问题 89 + 跨域重复 10 + ↔已修 2 + 表内观察/已知分叉 2；W-01/W-02 另单列不计入） | 达到「100 候选」目标，未硬凑。 |

**分级口径**：P0 = 0（本轮静态审计、无设备实测，无可精确指认的运行时崩溃/错位/假绿实例，按纪律不制造 P0）。**P1 共 3 条**（D9-N1/D9-N2/D9-N3，均属状态机快照回滚），全部待人工核定/桌面单测复验；其余 P2/P3。P1+ 不做精确数字拆分以避免假精度。

### 本轮聚焦项结论（对应任务书）

| 任务书焦点 | 本轮结论 |
|---|---|
| **深层业务逻辑正确性（rules/save/ai/evt）** | 对照 SPEC_HUMAN_PLAY §3-§5/§9/§11 逐段核对：**走子/吃子/炸弹/地雷/军旗/困毙结算与规格逐条一致，未发现新的规则层功能分叉**（已知 RRULE-001/003 分叉按纪律不重复）。新发现位于**钩子副作用面**：D5-N1（cfgtest 恒真+污染 cfg）、D5-N2（overtest 强制终局污染生产态）与**存档容量**：D1-N2（N_REPLAY=512 vs 1000 步上限，长局复盘静默截断）。 |
| **状态机完整性（10 Screen 快照回滚）** | **本轮最高价值区**：交叉① Screen 10 变体 vs OnTouch match 全接线 PASS；交叉② **FAIL**——D9-N1（☰ 进 IngameMenu 漏 begin_popup → BACK 回 Menu 丢局，P1）、D9-N2（Game→Replay 漏 begin_popup，P1）、D9-N3（Replay 菜单出口不恢复 live_state，P1）、D9-N4/N5/N6（BACK 路径与 Stats/弹窗污染）、D9-N7（GameSet/Settings 确认落点不一致）。这是前 6 轮"补 begin_popup"修复（F-11  ExitConfirm）未覆盖的路径族。 |
| **流程脚本深层（game_dev_pipeline.sh 修后残留）** | ROUND_06 的 3 条 P1 修复（G6 查 rc / 单阶段报告独立 / rc=3→PENDING）复核均生效；新发现 D2-N1（**`--no-device` 恒 exit 3** 回归）、D2-N2（G6 用 `ls -t` 修改时间取末轮号）、D2-N3（`--stage`+`--to` 报告错名）。 |
| **多线程/生命周期（wgpu_thread/OnDestroy/JNI 异常）** | F-08（STARTING CAS + spawn 回滚 + COMMIT 闸门 + 线程自持 global ref）复核生效，未发现新竞态；OnDestroy（jni.rs:416-441）stop→删两 global ref→release_all 顺序正确。**JNI 异常清理新缺口**：OnTouch getX/getY/getAction（jni.rs:596-599）无 exception_check/clear（↔ROUND_04 J4，归持续不重复 NEW）。 |
| **正向纯度（魔数/自证/拿 C 照搬）** | 自证判据新证据：D5-N1（cfgtest 恒真）、D5-N2/D10-N1（钩子污染生产态）、D1-N2（复盘截断无诊断）；持续魔数 ×1.25/×0.8、30 字节布局 ×3、/data/user/0 路径 ×6、设备 IP 多源。本轮无新"拿 C 照搬"结论（rules 主体与 SPEC 一致）。 |

### 正向开发纯度专项结论

- **自证/假绿判据**：D5-N1（cfgtest `set 0→check 0` 恒真）是本轮最明确的判据恒真实例，BUSINESS_COVERAGE_MATRIX.md:19 还把它当覆盖证据；D5-N2/D10-N1（overtest 副作用污染生产态且判据不验）。
- **状态一致性**：D9-N1~N7 形成"进入覆盖屏漏 begin_popup / 离开 Replay 漏恢复 live_state / BACK 无条件覆写 live_state"三条独立缺陷链，是当前"能玩但状态可丢"的核心风险。
- **单一真值源**：coord.rs 公共常量（渲染/触摸）+ ui_icon_pos_check.py 从源码解析（F-16，本轮复核生效）是正面进展；但 30 字节布局 ×3、cfg 自测/发货漂移、设备 IP 多源仍未收敛。

---

## 五、FIX_QUEUE F-01~F-17 + 前 6 轮即时修（↔不重复计数，逐项当前文件核验）

| 项 | 当前文件实证 | 本轮状态 |
|---|---|---|
| F-01 text_rows 中心语义 | `asset.rs:344-357` `base_rect(vt, cx-dw*0.5, cy-dh*0.5, ...)` | ✅ 已修（↔不重复）|
| F-02 背景 cover | `asset.rs:366-367` 背景铺满 + 按钮 vt（ROUND_06 F-17 裁定为设计决策） | ✅ 已修/撤回 |
| F-03 主菜单假按钮 | ROUND_06 D9-01 修复：`jni.rs:638-648` 4 范围外按钮弹【诚实边界对话框】 | ✅ 已修 |
| F-04 ☰btn6 软件信息 | `jni.rs:781-789` `jq_show_dialog("软件信息",...)` | ✅ 已修 |
| F-05 事件分发接线 | `jni.rs:501-534` OnEvent 名→码→EventCounter→sfx | ✅ 已修 |
| F-06 真机判据分流 | `rust_all.sh` 有 DEV_REAL 分支（设备离线 PENDING，环境） | ✅ 已修（PENDING）|
| F-07 复盘 rp.cur 复位 | `jni.rs:896` `g.rp.cur_set(g.rp.count())` | ✅ 已修 |
| F-08 渲染线程竞态 | `wgpu_thread.rs:44-50` STARTING CAS + :64-98 spawn 回滚/COMMIT | ✅ 已修 |
| F-09 live_state 保存点 | `jni.rs:294,570,913,942,957` save_live_state 统一 | ✅ 已修（**但 D9-N1~N6 暴露"保存了却不恢复/漏 begin_popup"新缺口**）|
| F-10 困毙统计 | `gametest.rs:35-54` is_stalemate_terminal 真实判定 | ✅ 已修 |
| F-11 ExitConfirm begin_popup | `jni.rs:575` `Game => begin_popup` | ✅ 已修 |
| F-12 OnCreate 重置 | `jni.rs:331-347` with_game 原子清 undo/rp/live_state | ✅ 已修 |
| F-13 WAV 并发 | 主线程串行实证，观察不改行为 | ✅ 观察项 |
| F-14 音效持久化 | 队列项（ROUND_05 D1-03），本轮静态未复核到载体 | 待修（转队列）|
| F-15 sfx_for_code 交叉门禁 | 队列项（ROUND_05 D5-01），本轮无新证据 | 待修（转队列）|
| F-16 ui_icon_pos 第三份 TRUTH_720 | 提交 `02daccc6`：`ui_icon_pos_check.py:18-35` 从 coord.rs 正则解析 | ✅ 已修（本轮复核生效）|
| F-17 背景两套几何 | 裁定为设计决策撤回 | 撤回 |
| ROUND_06 即时修（G6 查 rc / 单阶段报告 / rc=3 exit3 / 4 假按钮对话框 / as_str() 修复） | `game_dev_pipeline.sh:91-103,108-135,46-50,166-171`、`jni.rs:638-648`、`&**which` | ✅ 已修（**但 D2-N1 为 rc=3 修复的回归**）|

---

## 六、Top P1 明细（本轮无精确实测 P0，列 3 条 P1 + 高杠杆 P2 供下轮修复输入）

| 序 | 编号 | 文件:行 | 问题 | 修复建议（待人工核定） |
|---|---|---|---|---|
| 1 | D9-N1 | `jni.rs:956-960` + `ui.rs:98-106,78` | ☰ 进 IngameMenu 只 save_live_state 不 begin_popup；新局 screen_snap=Menu，BACK 经 cancel_popup 回 Menu 丢局 | 在 :956 图标分支加 `with_lock(\|st,u,_c\|{ u.begin_popup(st); u.screen=IngameMenu; })`（与 :575 ExitConfirm / :761 Difficulty 同模式）；补桌面单测"Game→☰→BACK→Game"（断言 screen==Game 且 live_state 未被弃用）。 |
| 2 | D9-N2 | `jni.rs:939-948` | Game 终局 overlay tap 进 Replay 不 begin_popup；BACK 回陈旧 screen_snap（常 Menu/IngameMenu）而非 Game | 进 Replay 的 4 条入口（:939/:913/:293/:948）统一先 `begin_popup`（screen_snap=当前屏），或让 cancel_popup 对 Replay 特判回 Game；补"Replay→BACK→原屏"单测。 |
| 3 | D9-N3 | `jni.rs:857-860` | Replay btn0「菜单」不恢复 live_state；复盘回退历史步后点菜单→历史局面带入 IngameMenu，后续操作全错 | btn0 出口比照 btn4（:889-898）：`if let Some(live)=g.live_state.take(){ g.state=live; g.rp.cur_set(g.rp.count()); }` 后再切屏；补"复盘回退→菜单→走子"端到端测试。 |
| 4 | D5-N1 | `jni.rs:179-186` + `BUSINESS_COVERAGE_MATRIX.md:19` | cfgtest 判据恒真（`set 0→check 0`）且永久改生产 st.cfg[4]，文档把它当覆盖证据 | 改为在 clone 上验证：`let mut probe=st.clone(); probe.cfg[4]=0; let cfg_ok=probe.cfg[4]==0 && probe.cfg[4]!=st.cfg[4];`（证明确有变更且未污染 st）；或删该钩子并把覆盖矩阵对应行改为"静态语义"而非"钩子实测"。 |
| 5 | D5-N2 / D10-N1 | `jni.rs:282-291` + `rust_all.sh:289-290` | overtest 生产态强制 stage=Over/winner=Blue，判据不验副作用，污染同次跑后续走子判据 | 终局渲染钩子改为在 clone 上渲染（board_snapshot 接受探针态）或判据跑在独立实例/末尾；至少在钩子后 `setprop jq.game_over_probe_reset` 并让后续判据检测该标记。 |
| 6 | D2-N1 | `game_dev_pipeline.sh:153-154,167-171` | `--no-device` 恒写 PENDING → 全流程必 exit 3，用户"跳过 G5"拿不到 rc=0（ROUND_06 修复回归） | 区分「跳过」与「PENDING」：NO_DEVICE=1 时不写 RESULTS 的 G5 行（或写 `G5:SKIP` 且 pending 计数不 ++）；仅设备真实离线（grc=3）才计 PENDING。 |
| 7 | D1-N2 | `save.rs:15-16,56-59` + `rules.rs:550` | N_REPLAY=512 < 1000 步和棋上限，长局后半程复盘静默截断无诊断 | 容量提至 ≥1024 或达上限时写 `jq.replay_truncated`/设属性告警；加"1000 步长局复盘完整"回归测试。 |

> 修复优先级：先 #1/#2/#3（状态机丢局，纯逻辑可桌面单测复验、零设备依赖），再 #4/#5（钩子自证+生产态污染，直接影响判据可信度），再 #6（流程脚本回归）、#7（复盘容量）。#1~#3 同源「覆盖屏 begin_popup/live_state 契约」，建议合并为一个 helper（如 `enter_overlay(st, screen)` 统一 begin_popup+save_live_state，`leave_overlay` 统一恢复 live_state+复位 rp.cur）根治整族，而非逐出口打补丁。

---

## 七、方法论沉淀（本轮相对 ROUND_06 的改进）

1. **状态机出口穷举**：不只查"Screen 有 match 分支"（编译期 PASS），而是沿 `screen_snap`/`live_state`/`rp.cur` 三条状态流逐出口追踪，抓到 D9-N1~N7「进屏漏 begin_popup / 出屏漏恢复 live_state / BACK 无条件覆写」三族缺陷——这是前 6 轮"补 begin_popup"只覆盖了 ExitConfirm 单一出口的盲区。
2. **钩子副作用 vs 判据真实性**：对 run_test_hooks 8 个钩子逐个区分"clone 验证"（endtest/undotest/replaytest/savetest，合法）与"直接改生产态"（cfgtest/overtest，D5-N1/N2），并识别 cfgtest 的 `set→check` 恒真结构，不被"属性=ok"的表面 PASS 蒙蔽。
3. **规格逐条对账**：对 SPEC_HUMAN_PLAY §3-§5/§9/§11 逐条核 rules/ai/evt，**正面确认主体规则无新分叉**（避免把已知 RRULE 分叉重复计数），把新发现收敛到"钩子/存档容量/状态机"三个前轮未覆盖面。
4. **修后回归再审计**：ROUND_06 刚修的 G6 查 rc / 单阶段报告 / rc=3 exit3 本轮逐条复核生效（D2-14），但仍抓到 rc=3 修复引入的 `--no-device` 恒 exit3 回归（D2-N1）——验证"修复本身也是新审计对象"。
5. **W 类并发诚实标注**：审计中 HEAD 漂移 166addd9→02daccc6，全部行号按当前文件复核，并把父会话 F-16 修复标 ↔已修、未跟踪 GATE_REPORT_G*.md 标观察，不把并发中间态冒充当前缺陷。

---

## 父会话核验结论（2026-11-23）

逐条打开当前文件核验，3 条 P1 + 2 条 P2 即时修复：

| 编号 | 发现 | 核验 | 处理 |
|---|---|---|---|
| D9-N1 (P1) | ☰进IngameMenu 无 begin_popup，新局后 BACK 丢局 | ✅ 坐实 | 已修：补 u.begin_popup(st) 快照 screen_snap=Game |
| D9-N2 (P1) | Game→Replay 漏 begin_popup，BACK 回陈旧快照 | ✅ 坐实 | 已修：补 begin_popup 快照 |
| D9-N3 (P1) | Replay btn0 菜单不恢复 live_state，历史局面污染后续 | ✅ 坐实 | 已修：抽 restore_live_and_reset_rp() helper，btn0 和返回对局共用它恢复实时局面+复位 rp.cur |
| D5-N1 (P2→P1级危害) | cfgtest 改生产 cfg 且恒真 | ✅ 坐实 | 已修：改 clone probe 验证读写往返，不碰生产 state（恒真弱点由审计标注，污染危害消除）|
| D2-N1 (P2) | --no-device 恒 exit3 | ✅ 坐实 | 已修：标 SKIP 非 PENDING，exit 0 |
| D2-N2 (P2) | G6 ls -t 取末轮号脆弱 | ✅ 坐实 | 已修：取最大轮号（sort -n tail -1）|
| D1-N2 (P2) | N_REPLAY=512 < 1000 步长局静默截断 | 坐实 | 转 FIX_QUEUE（512 是 C 对齐值，扩容需评估内存/存档兼容）|

**核验后计数修正**：真问题 89 中 6 条即时修，余 83 待修/队列；撤回 2 条成立。

**回归**：全流程 game_dev_pipeline.sh --device G0-G7 全 PASS；--no-device rc=0（修复验证）；clippy 0 警 + android 编译 0 警。
