# 对抗审计 ROUND 14 — 正向 Rust 源码 / 正向工具 / 正向文档 / 交付清单

> 审计对象：`rev64/forward/src_rs_rust/`（com.qwsaeda.junqirs）+ `rev64/tools/` 正向工具 + `rev64/forward/docs_rs/` + `dist/MANIFEST.md`。C 源码与逆向资料仅作事实源参照，独立视角，不偏向开发方。
> 纪律：AUDIT_CHECKLIST.md E（不硬凑 / 可复现定位 / 撤回计入 / 跨域重复归主域 / P0 只给精确实测 / FIX_QUEUE F-01~F-19 与前 13 轮已修项标「↔」不重复计真问题 / 不重复已知 RRULE 分叉）。
> 日期：2026-11-24。方法：打开当前文件核实行号（审计起止 `HEAD=c4084ab8`，即父会话 ROUND_13 闭环提交；`git status` 全程 clean，无 HEAD 漂移、无并行源码改动，**无 W 类中间态**）+ 全量通读本轮重点域（save.rs 全 631 行 / coord.rs 全 95 行 / gles.rs 全 98 行 / state.rs 全 230 行 / jni.rs 关键段 1-354 + 450-799 + 900-1059 / ui.rs 关键段 / rust_all.sh 关键段 / game_dev_pipeline.sh 全门 / sync_rust_hash_baseline.py / MANIFEST.md）+ `grep` 消费点/测试锚点实证 + 与 ROUND_01~13 / FIX_QUEUE 逐项去重；**未做设备实测**。
> **本轮重点（前 13 轮换视角）**：① 存档 round-trip 深层不变量（serialize_state/deserialize_state 字段完备性：turn/stage/winner/mode/cfg/mse/tm/mc/pl + JQRS1 版本 + 文件大小边界）② 复盘 Replay 数据结构（record/rewind_to/truncate_to/cur_set 容量边界、seq/is_flip 双数组、复盘↔undo 游标交互）③ tile/坐标变换边界（ViewTransform 极端尺寸、view_to_cell 边界格命中、ICON_R 命中区重叠）④ 配置 cfg/mode 持久化（sfx_sound_load/save 容错、g_opt_mode 钩子）⑤ JNI 导出 14 符号完整性（nm -D 逐个 vs smali native 声明、JNI_OnLoad 异常清理）⑥ 工具链覆盖盲区（rust_all --quick/--device 分支、game60 单跑、sfx/JQRS1 round-trip 测试是否挂门禁）⑦ 正向纯度（魔数/单一真值源/自证判据）。

---

## 一、域划分表

| 域 | 覆盖对象 | 列出候选 | 真问题(NEW) | 真问题(持续↔前轮) | 跨域重复 | ↔已修/已知分叉/观察(不计) | 撤回(单列) | 未开域 |
|---|---|---|---|---|---|---|---|---|
| D1 代码质量 | save round-trip 钩子 / cells 净化 / sfx / 死码 | 14 | 2 | 10 | 0 | 2 | 0 | 否 |
| D2 工具链门禁 | rust_all / game_dev_pipeline / game60 / 钩子判据消费 | 15 | 1 | 10 | 1 | 3 | 0 | 否 |
| D3 文档一致性 | save 模块头 vs OnPause / MANIFEST / SPEC / docs_rs | 13 | 1 | 9 | 1 | 2 | 0 | 否 |
| D4 渲染 GL/坐标 | **view_to_cell 边界** / coord / asset / gpu / quad / wgpu_thread | 11 | 1 | 9 | 1 | 0 | 0 | 否 |
| D5 事件规则正确性 | rules / save / evt / gametest（终局守卫已修） | 13 | 0 | 11 | 1 | 1 | 0 | 否 |
| D6 交付物包管理 | **MANIFEST 哈希基准** / rebuild / G4 同步 | 11 | 1 | 8 | 1 | 1 | 0 | 否 |
| D7 翻译忠实度 | 单一真值源 / C 手抄 / 命名 | 9 | 0 | 6 | 1 | 2 | 0 | 否 |
| D8 git 卫生与规范 | HEAD / 提交 / 台账 / BRIEF 样板 | 6 | 0 | 4 | 1 | 1 | 0 | 否（持续项偏少如实标注）|
| D9 正向业务对齐 | 屏态 / 假按钮 / 终局 undo（已修）/ 配置持久化 | 13 | 0 | 11 | 1 | 1 | 0 | 否 |
| D10 真机与设备侧 | 属性判据 / tap / 崩溃签名 / tombstone | 11 | 0 | 9 | 1 | 1 | 0 | 否 |
| **合计** | | **116** | **6** | **87** | **9** | **14**(表内) | **3**(单列 W) | **0** |

> **四类计数口径**：**真问题 93**（NEW 6 + 持续↔前轮 87，每条 file:line + ≤60 字证据；P0 只给精确实测，本轮静态审计无设备实测不造 P0，P1+ 标「待人工核定」）/ **跨域重复 9**（主域标注，不重复计入真问题）/ **↔已修·已知分叉·观察 14**（表内，不计真问题：ROUND_13 的 7 条 NEW 已由父会话即时修 + ROUND_13 表内 D1-11/D2-12/D7-07/D5 已知分叉 4 条 + D6 正面核验 1 条 + D7 F-16 观察 1 条 + D10 其它 1 条）/ **撤回误报 3**（W-01~W-03 单列，不计入 116）/ **未开域 0**。目标 100 候选，域表实列 116，**未硬凑**——前 13 轮累计 ~87 持续项，本轮可复现的新问题仅 6 条（3 P2 + 3 P3），如实标注而不编造。
> FIX_QUEUE F-01~F-19 + 前 13 轮即时修项：本轮逐项打开当前文件确认均已落地/裁定/转队列，标「↔」不重复计真问题（§五逐项归档）。ROUND_13 的 7 条 NEW（终局守卫三函数对称 / 终局 undo 反终局 / build_phases STORE 判据 / SPEC §13 锚点 / spak_res 判据 / cell.flags 幻影 / sfx 失败 release）本轮复核全部生效，转「↔已修」。F-18（N_REPLAY=512）/ F-19（save 明棋范式模块头）本轮复核仍在。

---

## 二、逐域候选清单

### D1 代码质量（14 条：2 NEW + 10 持续 + 2 ↔已修）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D1-N1 | NEW | P2（待人工核定） | `src/jni.rs:289-293` — **savetest 设备钩子 round-trip 判据字段不全（自证假绿）**：真 round-trip 只比对 turn/winner/mode/cells，漏 stage/cfg/mse/tm/mc/pl；若 serialize/deserialize 对这些字段丢损（如 stage 恒还原 Play、cfg 全 0），钩子仍写 `jq.savetest_res=ok`。这些字段恰是本轮任务点名的 round-trip 深层不变量，且 :482-491/:511-521 对它们有钳位改写风险。`g.turn == st.turn && g.winner == st.winner && g.mode == st.mode && g.cells.iter().zip(...)` |
| D1-N2 | NEW | P3 | `src/save.rs:561-572` — **`full_state_roundtrip` 名为"全字段"却只断言 5 类字段**：仅 cells/turn/winner/cfg/total_moves，未断言 stage/mode/moves_since_eat/mines_cleared/pieces_left（均在 :482-491 序列化、:511-521 反序列化并经 validate_state 钳位）；测试覆盖不全使这些字段的无损性无判据。`assert_eq!(got.turn, st.turn); assert_eq!(got.winner, st.winner); assert_eq!(got.cfg, st.cfg); assert_eq!(got.total_moves, st.total_moves);` |
| D1-01 | 持续↔ROUND_01-13 | P2 | `src/jni.rs:642-643,652` — ×1.25 造 900 系再 ×0.8 还原的数学 no-op，命中口径依赖≈1.0 浮点积。`let x=bx720*1.25; ... (bx,by)=(x*0.8,y*0.8)` |
| D1-02 | 持续 | P2 | `src/state.rs:164` — `pieces_left` 自承「无增量递减」，开局 [25,25] 后不更新。`无增量递减——对齐 C 已删 refresh 口径` |
| D1-03 | 持续 | P2 | `src/ai.rs:10-18` vs `src/state.rs:144-152` — 两套 rank 归一化（rank_norm 不侧辨 vs rank_of 侧辨）。`else if v>12 { v-0xc }` |
| D1-04 | 持续 | P3 | `src/save.rs:551` — `validate_state(&mut st);` 返回值丢弃，契约不自明（W-01 已论证当前无实际危害，P3）。`validate_state(&mut st); Some(st)` |
| D1-05 | 持续 | P3 | `src/log.rs:141-142` — 连续两行重复 `#[cfg(target_os="android")]`。 |
| D1-06 | 持续 | P3 | `src/log.rs:70` — setprop 每次 `File::create` 覆盖写单键探针，渲染线程每帧磁盘 I/O。 |
| D1-07 | 持续 | P3 | `src/state.rs:170,172` + `jni.rs:475` — `wgpu_init_done/wgpu_log_done` 只写不读死字段。 |
| D1-08 | 持续 | P2 | `src/canvas.rs:1-90` / `src/gles.rs:1-36` + `render/mod.rs:1` — 两整模块死代码 + `#![allow(dead_code)]` 全局吞告警。 |
| D1-09 | 持续 | P3 | `src/ui.rs:142-149` — `newgame_confirm` 定义零调用，且只置 turn/stage/winner 不重建布局。 |
| D1-10 | 持续 | P2 | `src/jni.rs:631-634` — OnTouch getAction/getX/getY 用 `.ok()` 吞 Err 但无 `exception_check/clear`；:632 早退时 pending 异常必带出 JNI 边界（↔ROUND_08 D1-N2，仍存活）。`if action != 0 { return 0; }` |
| D1-11 | ↔已修 | — | `src/sfx.rs:70-92` MediaPlayer 失败路径不 release（ROUND_13 D1-N1，父会话已修 fail 闭包 release，↔不重复计）。 |

### D2 工具链门禁（15 条：1 NEW + 10 持续 + 1 跨域重复 + 3 ↔已修）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D2-N1 | NEW | P2（待人工核定） | `rev64/tools/rust_all.sh:248-340`（设备判据段）— **JNI 钩子结果属性写而不判**：jni.rs:209/278/294 写入 `jq.cfgtest_res`/`jq.loadsave_res`/`jq.savetest_res`，设备段只读 `jq.gametest_res`(:253) 与 `jq.overtest_res`(:297)，其余 7 个钩子结果无任何门禁消费；RUST_IDIOM_REFACTOR.md:163 却称"存档判据已确认"。设备侧存档/配置/读档实证等于没验。`case "$GV" in ok:*\|dark:*)` / `wait_prop jq.overtest_res over_set` |
| D2-01 | 持续↔ROUND_06-13 | P2 | `rev64/tools/game_dev_pipeline.sh:14` — `set -uo pipefail` 无 `-e`，靠手工判据，新增调用漏判即静默降级。 |
| D2-02 | 持续 | P2 | `rev64/tools/rust_all.sh:12` — 同上无 `-e`。 |
| D2-03 | 持续 | P2 | `rev64/tools/rust_all.sh:79` — 14 符号判据只 `grep -cE 'Java_com_qwsaeda_App_'` 计数，改名保前缀仍 PASS（本轮实核 nm -D 14 个与 smali 14 个 native 声明逐名一致，当前无实际缺陷，但判据口径仍弱）。`S=$(nm -D "$SO" ... grep -cE 'Java_com_qwsaeda_App_')` |
| D2-04 | 持续 | P2 | `rev64/tools/real_device.sh:22` — `--dev` 后无值校验，`DEV=$2` 可置空→`adb -s ""`。 |
| D2-05 | 持续 | P2 | `rev64/tools/real_device.sh:94` — FAIL 分支顶层 `return 1 2>/dev/null`（非函数内），吞错不终止。 |
| D2-06 | 持续 | P2 | `rev64/tools/ui_color_check.py:40,52` — `failed=check_menu_icons()` 与配色失败共用计数器，统计失真。 |
| D2-07 | 持续 | P2 | `rev64/tools/adversarial_audit_pipeline.sh:73-81` — `--verify` 只查「域/撤回/P0」三锚点，不校验候选数/四类计数/file:line；含三词的空壳文件即 PASS。 |
| D2-08 | 持续 | P3 | `rev64/tools/rust_all.sh:113-116` — ui_offline_check 失败置 fail=1 后仍跑读同批陈旧 PNG 的 ui_color_check，级联假判据。 |
| D2-09 | 持续 | P3 | `rev64/tools/game_dev_pipeline.sh:139,158` — GATE_REPORT 阶段定义写 G3 含「ui_icon_pos(自洽)」，但 `gate_G3` 无独立调用（仅 ui_color_check 间接消费）。 |
| D2-10 | 持续 | P3 | `rev64/tools/ui_offline_check.py:6` — 注释「[4c]」实为 [4d]。 |
| D2-11 | D2→D1 | 重复 | 钩子结果属性写而不判归 D2-N1 主域，D1 不再计。 |
| D2-12 | ↔已修 | — | `rust_all.sh:71-77` android 编译 rc + 删旧 so（ROUND_12 D2-N1 已修，↔不重复计）。 |
| D2-13 | ↔已修 | — | `build_phases.sh:188-195/183-186` STORE/spak_res 判据（ROUND_13 D2-N1/N2 已修，父会话 --verify-only 实测，↔不重复计）。 |
| D2-14 | ↔前轮定位 | — | game60_offline_check 单跑（ROUND_12 D2-N2 已修 subprocess 双跑；本轮 W-02 核实的"不在 Rust 门禁链"属 C 产物定位，非新缺陷）。 |

### D3 文档一致性（13 条：1 NEW + 9 持续 + 1 跨域重复 + 2 ↔已修）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D3-N1 | NEW | P3 | `src/jni.rs:483` vs `src/save.rs:6-8` — **OnPause 非原子写存档，与模块头声明的"原子写 tmp+rename"相反**：模块头称文件 I/O「原子写 tmp+rename … 留后续 NDK 阶段接 std::fs」，但 OnPause 已用 `std::fs::write` 直接覆写（无 tmp+rename）；进程在后台被杀时存档可被截断，与 §8「原子语义」自述冲突。`let _ = std::fs::write("/data/user/0/.../jq_rust_save.txt", saved.as_bytes());` |
| D3-01 | 持续↔F-19 | P3 | `src/save.rs:4,95,130` — 模块头「复盘=明棋范式(强制全 revealed=1)」/rewind 契约②「重放前全翻开」/flip 步注释「明棋范式下已全翻开→flip 失败属既定边界」，三处均与 :123-125 已删强制翻开的 F2 实现相反（↔F-19，本轮复核仍在）。 |
| D3-02 | 持续 | P2 | `src/render/mod.rs:4-10` — 自述「lazy Option 骨架不执行 wgpu / 真机 PENDING」与 gpu.rs 完整 render pass 每帧执行相反。 |
| D3-03 | 持续 | P2 | `docs_rs/WGPU_RENDER_DESIGN.md:4,71-79` vs `:91-97` — 头部 PENDING/146 与后段达成/新 IP 并存。 |
| D3-04 | 持续 | P2 | `docs_rs/RS_DELIVERY_CHECKLIST.md:6,42` — 「13 模块/2914 行/82 测试」过期（本轮实算源码 27 .rs / 8千+ 行 / 121+ 测试）。 |
| D3-05 | 持续 | P2 | `docs_rs/SPEC_HUMAN_PLAY.md:196-197` — §7 复盘语义（明棋范式/暗棋不可回放）与 F2 后实现相反。 |
| D3-06 | 持续 | P2 | `docs_rs/SPEC_HUMAN_PLAY.md:205,207` — §8 描述 C 存档格式（stale 缓存/stage 0..2）与 Rust `JQRS1` 自有格式不同源。 |
| D3-07 | 持续 | P3 | `src/lib.rs:11-12` — 「渲染/JNI 壳后续再接」，实已实现编译。 |
| D3-08 | 持续 | P3 | `src/asset.rs:58,421` — 「当前 450×800」注释与真 surface 脱节。 |
| D3-09 | 持续 | P3 | `src/ui.rs:4` + `src/jni.rs:1083` — 模块头列 8 屏态 / JNI 尾注 9 屏态，与 `Screen` 10 变体不符。 |
| D3-10 | D3→D9 | 重复 | 配置持久化/屏态快照归 D9 主域，本域仅登记。 |
| D3-11 | ↔已修 | — | `docs_rs/SPEC_HUMAN_PLAY.md:328-341` §13 追溯矩阵锚点（ROUND_13 D3-N1 已改真实测试名 38 个，↔不重复计）。 |
| D3-12 | ↔已修 | — | `docs_rs/SPEC_HUMAN_PLAY.md:17` cell.flags 幻影（ROUND_13 D3-N2 已加注说明，↔不重复计）。 |

> **本轮正面核验（表内不计）**：JQRS1 版本号 `SAVE_MAGIC="JQRS1"`（save.rs:476）+ 字段数校验 `parts.len()!=16+N_CELLS`（:503）+ 分隔符恒定分段（文本格式无转义歧义）——存档 magic/分段边界自洽，无 NEW。存档文件大小边界：16 头 + 60 格 ×固定三段，无动态扩容/截断逻辑（JQRS1 与 512 复盘容量无关，F-18 不重复）。

### D4 渲染 GL/坐标（11 条：1 NEW + 9 持续 + 1 跨域重复；本域本轮重点）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D4-N1 | NEW | P2（待人工核定） | `src/render/gles.rs:16-24` — **view_to_cell 的 clamp 先于 None 判定，越棋盘触摸全落边缘格**：col 与 image_row 均先 `.round().clamp()` 到合法域，:24 的 `if device_row<0||...return None` 永不可达；Game 屏点状态栏/黑边/棋盘外任意处会选中边缘 cell（col 0/4、row 0/11），进而可触发误走子。生产链 jni.rs:1013 直接调用，且全仓无 view_to_cell 边界单测（fuzztest.rs:66-73 只测 touch_base_coord 不崩）。`let col = ((bx-78.5)/140.5).round().clamp(0.0,4.0) as i32; ... if device_row<0...{ return None; }` |
| D4-01 | 持续↔F-02/F-17 | P2 | `src/asset.rs:366-367` vs `:374-389` — 菜单背景铺满 vs 按钮 letterbox 两套几何（裁定设计决策，仅记视觉风险）。`blit(...,0,0,w,h)` vs `base_rect(&vt,...)` |
| D4-02 | 持续 | P2 | `src/render/gpu.rs:159` — `/data/local/tmp/jq_wgpu_surface` 文件开关决定生产渲染路径。 |
| D4-03 | 持续 | P2 | `src/render/gpu.rs:519` — `tex_sizes.get(&q.tex)?` 任一纹理缺预热整帧丢弃。 |
| D4-04 | 持续 | P2 | `src/render/gpu.rs:269-274` — surface 模式存 `win` 无 `impl Drop` 释放。 |
| D4-05 | 持续 | P2 | `src/wgpu_thread.rs:195,208-210` — `cached_size` 首帧后永不刷新，旋屏仍用旧值。 |
| D4-06 | 持续 | P2 | `src/render/quad.rs:72-84` — GPU piece quad 丢弃 `_base` 兜底色，CPU/GPU 视觉分叉。 |
| D4-07 | 持续 | P3 | `src/render/geom.rs:110` vs `gpu.rs:426` — 清屏色蓝灰 vs 黑不一致。 |
| D4-08 | 持续 | P3 | `src/jni.rs:90-91,94-95` — `G_RENDER_W/H` 默认 900×1600 作兜底。 |
| D4-09 | 持续 | P3 | `src/render/coord.rs:58-61` — `ICON_DRAW_W/H=51/48` 与 `ICON_R=35` 两套尺寸无断言约束。 |
| D4-10 | D4←D1 | 重复 | ×1.25/×0.8 no-op 归 D1-01，本域不另计。 |

> **本轮正面核验（表内不计）**：① `ViewTransform::new` 极端尺寸不崩——`view_w.max(1)/720`、`view_h.max(1)/1280`、`s=min(sx,sy).max(1e-6)`（coord.rs:22-26），<720 / >1600 / 非 9:16 均有有限正值，`to_base` 逆变换 :76-87 测试覆盖 16:9/20:9/1:1 精确对称，无 NEW。② ICON_R 命中区无重叠——`ICON_CENTERS_720=[(217.6,699.2),(500,698.4)]` 两心距≈282.4 ≫ `2×ICON_R=70`（coord.rs:58-59），命中区不相交，无 NEW。③ `button_hit`（gles.rs:36-45）用归一化坐标、20:9 屏与 letterbox 几何不符，但该函数在 deprecated 0 引用模块，仅观察不计。

### D5 事件规则正确性（13 条：11 持续 + 1 跨域重复 + 1 已知分叉；本轮无 NEW）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D5-01 | 持续↔ROUND_04-13 | P2 | `src/save.rs:21-40,105-139` — Replay 无 cfg 快照，rewind_to 还原 cells/turn/mode 但无 cfg；改开关后复盘用当前 cfg 重放。 |
| D5-02 | 持续 | P3 | `src/save.rs:506,515` — cfg[0..4] 经 pu8 接受 0..255（引擎只判 ==1）；mse/tm `p(i)?` 解析（ROUND_11 已加上界钳）。 |
| D5-03 | 持续 | P2 | `src/jni.rs:200-209` — cfgtest clone probe 判据恒真：`probe.cfg[4]==0`（设 0 后判 0）永 true，还原后 `probe.cfg==st.cfg` 永 true（污染已消除但恒真未修）。 |
| D5-04 | 持续 | P2 | `src/jni.rs:309-317` — overtest 钩子直接置生产 `st.stage=Over/winner=Blue`（单次不可逆污染）。 |
| D5-05 | 持续 | P2 | `src/jni.rs:332-343` — 「60 局完整对局」判据消费 `run_game_selftest` 自身输出（同源自证）。 |
| D5-06 | 持续 | P2 | `src/rules.rs:234,361` — `mines_cleared[me as usize]` 依赖 Side 判别值 0/1 作下标（无 `#[repr(u8)]`）。 |
| D5-07 | 持续 | P2 | `src/rules.rs:520-525` vs `:471-481` — `side_has_normal` 对 SIDE_UNKNOWN 无条件 true 不查 rank，与困毙扫描「仅排雷」结论相反。 |
| D5-08 | 持续 | P2 | `src/rules.rs:419` vs `:471-481` — `can_flip` 要求 MODE_FLIP，side_stalemated 可翻扫描不看 mode（↔RRULE-003）。 |
| D5-09 | 持续 | P2 | `src/rules.rs:218-238` — 暗棋 cfg4 雷/旗门控读 `rank_of(dst)`（真实 rank），即便 `!dst.revealed` 仍按真 rank 决定攻击门槛（待人工核定 C-faithful）。 |
| D5-10 | 持续 | P3 | `src/evt.rs:14-22,260-269` — EV_MINE(5) 名级=EV_MOVE 同名；`code_for_event_name("Junqi.Move")` 恒归 EV_MOVE。 |
| D5-11 | 持续 | P3 | `src/save.rs:16` — N_REPLAY=512 < 1000 步和棋上限，长局后半程静默截断（↔F-18，需兼容评估）。 |
| D5-12 | D5←D1 | 重复 | rank_norm vs rank_of 双实现归 D1-03 主域，本域仅登记。 |
| — | D5 | 已知分叉(表内不计) | `rules.rs:316-332` 炸弹撞旗 / `:476` 困毙仅排雷 / `:419` can_flip MODE_FLIP 门 —— RRULE-001/003 + F1 已裁定，按纪律不重复计真问题。 |

> **本轮正面核验（表内不计）**：终局守卫三函数对称性（ROUND_13 D5-N1 已修）本轮逐函数复核生效——on_draw/on_stalemate/on_flag_capture 三守卫 + 炸弹撞旗内联分支 stage/winner 双守卫齐备；deserialize:511-512 的 stage/winner 交叉校验未加（父会话选择了守卫侧修复），脏档 stage=Play+winner 已决仍可读，但三入口已挡住 winner 覆盖，当前无可达危害，不升级 NEW。

### D6 交付物包管理（11 条：1 NEW + 8 持续 + 1 跨域重复 + 1 正面核验）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D6-N1 | NEW | P3 | `dist/MANIFEST.md:41` — **phase3 md5 基准内部不一致且不在同步门禁内**：:41 硬编码「phase3.apk (md5 ba5322b3…)」，与同文件 :12 表内 phase3 md5 `98f56e7f…` 矛盾；sync_rust_hash_baseline.py:59-62 只回写 :22/:23（Rust APK/so），不覆盖 :41 → 该值永久陈旧且不在「三方哈希核对」门禁覆盖内。`phase3.apk (md5 ba5322b3, targetSdk34, cnvcs so) 装机 Success` |
| D6-01 | 持续↔ROUND_05-13 | P2 | `rev64/tools/rebuild_rust_apk.sh:106-124` — 装机/对账硬编码 `10.0.182.152:5555`，从不 source device.env。 |
| D6-02 | 持续 | P2 | `rev64/tools/rust_all.sh:163` — so 对账基准取 `dist/phase_rs_rust.apk` 内 so 而非当前源码产物；APK 陈旧时匹配旧包即 PASS。 |
| D6-03 | 持续 | P2 | `src/jni.rs:264,283,484` + `src/log.rs:70,77` + `src/sfx.rs:65` — 硬编码 `/data/user/0/com.qwsaeda.junqirs/...` 路径 ×6。 |
| D6-04 | 持续 | P3 | `rev64/tools/device.env:10` vs `real_device.sh:18` — PKG_FORWARD 与硬编码 PKG 双份。 |
| D6-05 | 持续 | P3 | `rev64/forward/src_rs_rust/target/` — 构建产物落盘靠 .gitignore；审计需主动排除。 |
| D6-06 | 持续 | P3 | `Cargo.toml:16-20` — wgpu/jni 依赖仅 android target，桌面 cargo test 不链接 JNI，14 导出靠 nm 判据无测试覆盖。 |
| D6-07 | 持续 | P3 | `rev64/forward/audit/GATE_REPORT.md:2` — 生成时间固定，无「哪次 commit 生成」标记。 |
| D6-08 | 持续 | P3 | `dist/MANIFEST.md:2` — 生成日固定 2026-11-17，但 :22-23 哈希已由 sync 脚本回写，生成日期与内容版本脱节。 |
| D6-09 | D6←D2 | 重复 | build_phases STORE/spak 门禁缺口归 D2（ROUND_13 D2-N1/N2 已修），本域不再计。 |
| — | D6 | 正面核验(表内不计) | 本轮实算 `dist/phase_rs_rust.apk` 现值 md5/APK 内 so 与 MANIFEST:22-23 一致（sync 脚本 G4 自动同步生效，ROUND_12 D8-N1 门禁已挂），D6-N1 针对的是未被同步的 :41 硬编码值。 |

### D7 翻译忠实度（9 条：6 持续 + 1 跨域重复 + 2 ↔观察）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D7-01 | 持续↔ROUND_04-13 | P2 | `src/ui.rs:129-132,204-207` + `gametest.rs:151-167` — 30 字节默认布局仍 4 处硬编码。`let lay:[u8;30]=[3,7,6,5,...]` |
| D7-02 | 持续 | P2 | `src/asset.rs:8-23` — MENU_TEXT_* 从 C 手抄无自动核对全量。 |
| D7-03 | 持续 | P2 | `src/render/coord.rs:6-11` — 自称对齐 C view_to_base，但 C 铺满 vs Rust letterbox（待人工核定是否刻意）。 |
| D7-04 | 持续 | P2 | `gametest.rs:170` vs `jni.rs:363` — 明棋自测 cfg[4]=0 / 发货 cfg 全开；行为对齐判据与发货规则开关漂移。 |
| D7-05 | 持续 | P3 | `src/state.rs:17-18` — Rank::TOP 与 RANK_FLAG 同值别名(12)。 |
| D7-06 | 持续 | P3 | `src/evt.rs:208` — `Junqi.GameType%d` 格式串与 7 码/73 名域命名易混。 |
| D7-07 | D7←D4 | 重复 | letterbox 背景取舍归 D4-01，本域仅登记。 |
| D7-08 | ↔已修(观察) | — | `rev64/tools/ui_icon_pos_check.py:18-35` F-16 已改为从 coord.rs 正则解析 ICON_CENTERS_720（本轮复核生效，↔已修列观察）。 |
| D7-09 | ↔已知分叉 | — | RRULE-001/003 + F1 已裁定的炸弹撞旗/困毙/can_flip 分叉（↔不重复计真问题，表内登记）。 |

### D8 git 卫生与规范（6 条：4 持续 + 1 跨域重复 + 1 观察）— 持续项偏少如实标注

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D8-01 | 持续↔ROUND_03-13 | P3 | `git log c4084ab8` — 提交 message 自述「全流程 G0-G7 PASS」，但 FIX_QUEUE F-18/F-19 待修 + 本轮 NEW 6 条并存，「全 PASS」口径需并列标注待修。 |
| D8-02 | 持续 | P3 | `ROUND_01.md:249` — 父核验段 `CODE_STYLE 口径更新**` 双星号未闭合（台账格式缺陷未修）。 |
| D8-03 | 持续 | P3 | `ROUND_02.md:25` vs `--status` 实跑 — 台账自称 113 候选，status 正则实计 114。 |
| D8-04 | 持续 | P3 | `rev64/forward/audit/pipeline/` — BRIEF_01~99 共 99 个同模板任务书 tracked，ROUND 仅 14 轮，生成型样板污染仓库。 |
| D8-05 | D8←D3 | 重复 | 文档 PENDING / 追溯矩阵漂移归 D3 主域，本域仅登记。 |
| — | D8 | 观察(表内不计) | 本轮 `git status` 全程 clean、HEAD 无漂移，无 W 类中间态，审计基线可信（正面观察）。 |

### D9 正向业务对齐（13 条：11 持续 + 1 跨域重复 + 1 ↔已修）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D9-01 | 持续↔ROUND_01-13 | P2 | `src/jni.rs:974-989` — 终局 overlay 上方 y 820..990 整段可点触发 Replay，但绘制仅横幅与「再来一局」——隐形命中区。 |
| D9-02 | 持续 | P2 | `src/jni.rs:860-874` + `ui.rs:56` — Volume 控件只改 u.volume 状态并 setprop，无 AudioManager 路由（KNOWN D9-02 勿重复计为新问题）。 |
| D9-03 | 持续 | P2 | `src/asset.rs:564-569` — Stats Info 框画面无内容，统计数字仅 setprop。 |
| D9-04 | 持续 | P2 | `src/asset.rs:454-479` vs `ui.rs:494-503` — ☰ row1 图标顶部 13px 画了点不到。 |
| D9-05 | 持续 | P3 | `src/jni.rs:750` — NewGame `_ => unreachable!()` 兜底，越界按钮值 panic 崩 JNI 线程。 |
| D9-06 | 持续 | P3 | `src/jni.rs:875-877` — Replay 控制条注释「view×1.25」实为 720 基准。 |
| D9-07 | 持续 | P3 | `src/jni.rs:659` — 菜单空白返回 0 无显式防穿透守卫。 |
| D9-08 | 持续 | P3 | `src/jni.rs:827` — IngameMenu `Some(i)=>setprop("btn{i}")` 通配兜底吸收任意未来索引仅记录。 |
| D9-09 | 持续 | P3 | `src/jni.rs:154-156,605` — `save_live_state()` 每次 BACK 无条件覆盖，cancel_popup 回滚快照后 live_state 已污染。 |
| D9-10 | 持续 | P3 | `src/ui.rs:294` vs `:344` — `Rect::contains` 半开 `[x,x+w)` vs `*_btn_hit` 闭区间 `<=x1`，边界 1px 语义不一致。 |
| D9-11 | 持续 | P3 | `src/ui.rs:217-221` — `open_ingame_menu()` 定义零调用死函数。 |
| D9-12 | D9←D4 | 重复 | 背景/按钮两套几何归 D4-01，本域仅登记。 |
| D9-13 | ↔已修 | — | `src/jni.rs:987,994-1002` 终局 undo 可达（ROUND_13 D9-N1 已修：ui::undo_with_rp stage==Over 守卫 + flow_test 两模式断言，本轮 :188-190 复核生效，↔不重复计）。 |

> **配置持久化专项结论（对应任务书焦点④）**：全仓 grep `jq_settings.txt`/`sfx_sound_load`/`sfx_sound_save` 零命中——Rust 正向 app **未实现** C 版音效开关/卷/配置文件读写，sound_on/volume/btn_sound_on 仅在 Ui 内存（jni.rs:79-81 / ui.rs:51-58），进程重启即丢；此为 FIX_QUEUE **F-14「音效开关持久化」待修项**（↔不重复计 NEW）。cfg/mode 本身经 State 随 OnPause 自动存档（jni.rs:482-486 → serialize_state 含 mode/cfg），但读档仅 jq.loadsave 测试钩子触发、非 UX 自动恢复（:481-482 注释），故「配置持久化」对用户实际路径不完整（持续项，归 F-14/ROUND_08 D3-06 主题）。g_opt_mode 默认 1（暗棋）在 state.rs:182-194 / gametest.rs / jni.rs:364 三处一致，无 NEW。

### D10 真机与设备侧（11 条：9 持续 + 1 跨域重复 + 1 ↔观察）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D10-01 | 持续↔ROUND_03-13 | P2 | `rev64/tools/rust_all.sh:150-154` — 可达性 `timeout 5 adb shell echo ok` 单次探测，慢启动即 PENDING 跳过全部设备判据。 |
| D10-02 | 持续 | P2 | `rev64/tools/rust_all.sh:229,373` — 场景色数 ≥6（真机 ≥8）无原版基准。 |
| D10-03 | 持续 | P2 | `rev64/tools/rust_all.sh:236,239` — 出屏非黑比 >0.85 固定阈值，纯色可过。 |
| D10-04 | 持续 | P2 | `rev64/tools/rust_all.sh:326-333` — 「无 Fatal」只 grep 三模式，ANR/tombstone 其他签名漏检。 |
| D10-05 | 持续 | P2 | `rev64/tools/rust_all.sh:267-296` — 触摸序列用 `input tap` 注入非 sendevent；AGENTS 已固化「注入通≠手点通」。 |
| D10-06 | 持续 | P2 | `rev64/tools/rust_all.sh:297` — 「重开后棋盘可交互」只读一次 getprop，无 wait_changed。 |
| D10-07 | 持续 | P2 | `rev64/tools/real_device.sh:90-116` / `rust_all.sh:384-385` — tombstone 判据比较文件名字符串，系统轮转覆写同名漏检新崩溃。 |
| D10-08 | 持续 | P3 | `rev64/tools/rust_all.sh:319-321` — 切后台回前台先 setprop jq.gpu_state NONE 再 wait render_ok；SELinux 锁死写不进时旧值令判据假绿。 |
| D10-09 | 持续 | P3 | `rev64/tools/game_dev_pipeline.sh:19` — 默认 `DEV=10.0.182.152:5555` 写死未 source device.env。 |
| D10-10 | D10←D6 | 重复 | rebuild 硬编码 IP 归 D6-01，本域不再计。 |
| — | D10 | 观察(表内不计) | 本轮静态审计未连设备；MANIFEST:26 的「152 全判据 PASS」为历史实证，不外推当前设备态（设备 IP 漂移环境史）。 |

---

## 三、撤回误报 / 正面观察（W-01~W-03 单列，不计入 116）

| 编号 | 原怀疑 | 撤回/降级理由（打开当前文件核验后） |
|---|---|---|
| W-01 | JNI 导出 14 符号与 smali native 声明数/名不符，疑漏符号致 UnsatisfiedLinkError（P2） | **撤回**：实跑 `grep -rhoE 'Java_com_qwsaeda_App_' src/jni.rs | sort -u` = 14 个；`grep -c '\.method.*native' dec_rs/.../App.smali` = 14 个，逐名（OnCreate/OnDestroy/OnPause/OnResume/OnTimer/OnUpdate/OnEvent/OnInput/OnKey/OnTouch/OnGraphCreate/OnGraphChange/OnResult/OnBluetooth）完全对应。当前无实际缺陷；判据只数前缀的弱点已列 D2-03 持续项，不重复 NEW。 |
| W-02 | game60_offline_check.py 未挂进正向 G1-G7 门禁，疑「60 局对弈」无门禁（P2） | **撤回**：该脚本测的是 `rev64/forward/src_rs/dist/jq_gametest`（**C 正向** binary，非 Rust src_rs_rust），属 C 产物/32 位静态证据链（arm32_static_evidence.sh:709），本就不在 Rust 门禁链；Rust 侧 `game_selftest_60`/`game_selftest_60_dark` 由 cargo test（G1/G2）+ jq.gametest 设备钩子（rust_all.sh:251）双覆盖。无 gap。 |
| W-03 | ICON_R=35 命中区可能与相邻图标/棋盘格重叠致误命中（P2） | **撤回**：`ICON_CENTERS_720` 两心距≈282.4（coord.rs:58），`2×ICON_R=70`，命中圆不相交；☰/↩ 命中先于 view_to_cell（jni.rs:995-1011），与棋盘格无半径交叠。无 NEW（但 D4-N1 的"棋盘外触摸落边缘格"独立成立）。 |

---

## 四、核验结论

| 分类 | 数量 | 说明 |
|---|---|---|
| **真问题（可复现定位 file:line）** | **93** | NEW 6 + 持续↔前轮 87；每条 file:line + ≤60 字证据；P0=0（静态审计，无设备实测），P1+ 标「待人工核定」。 |
| **跨域重复（归主域）** | **9** | 已用「↔主域」标注，不在真问题中重复计数。 |
| **↔已修·已知分叉·观察（不计真问题）** | **14** | ROUND_13 的 7 条 NEW 已由父会话即时修（D1-11/D2-13/D3-11/D3-12/D5 表内/D9-13 等对应）+ ROUND_13 表内 4 条 + D6/D8/D10 正面观察 3 条。 |
| **撤回误报（单列，不计入 116）** | **3** | W-01~W-03，打开当前文件/实跑命令核验后不成立。 |
| **未开域** | **0** | 10 域全开；D8 候选偏少（4 持续）如实标注，未编造。 |
| 候选条目合计 | 116（= 真问题 93 + 跨域重复 9 + 表内不计 14；W-01~W-03 另单列不计） | 达到「100 候选」目标，未硬凑。 |

**分级口径**：P0 = 0（本轮静态审计、当前编译/回归 PASS，无可精确指认的运行时崩溃/错位实例，按纪律不造 P0）。P1 = 0（本轮 NEW 均为 P2/P3，需人工核定或桌面复验，不冒充实测）。**NEW 6 条：P2×3（D4-N1 view_to_cell 边界漏判 / D2-N1 钩子属性写而不判 / D1-N1 savetest 判据字段不全）+ P3×3（D1-N2 full_state_roundtrip 覆盖不全 / D3-N1 OnPause 非原子写 / D6-N1 MANIFEST md5 失同步——其中 D1-N1 与 D1-N2 同属 round-trip 判据族）**，均待人工核定/桌面单测复验。

### 本轮聚焦项结论（对应任务书 7 大重点）

| 任务书焦点 | 本轮结论 |
|---|---|
| **存档 round-trip 深层不变量** | serialize/deserialize 主链字段完备（16 头 + 60 格，magic/段数/枚举域硬拒 + cells 软净化 + 计数钳分层正确，W-01 旁证）；JQRS1 magic + 固定文件大小自洽。**NEW D1-N2**：`full_state_roundtrip` 只断言 5/10 字段；**NEW D1-N1**：设备 savetest 钩子只验 turn/winner/mode/cells，stage/cfg/mse/tm/mc/pl 无损性无判据（自证）。stage/winner 交叉校验未加但三入口守卫已挡（ROUND_13 D5-N1 修复），当前无可达危害。 |
| **复盘 Replay 数据结构** | `record`/`cur_set`/`truncate_to`/`rewind_to` 的 seq/is_flip 双数组长度一致性由构造保证（record 同步 push、truncate 同步 truncate、n 同源），无失配路径（正面观察）；复盘↔undo 游标双栈同步（ROUND_13 正面核验）。F-18（N_REPLAY=512）持续，不重复。本轮无 NEW。 |
| **tile/坐标变换边界** | **NEW D4-N1**：view_to_cell clamp 先于 None 判定 → 棋盘外触摸全落边缘格（生产链 jni.rs:1013，无边界单测）。ViewTransform 极端尺寸（<720/>1600/非9:16）逆变换对称成立（正面核验）；ICON_R 命中区无重叠（W-03 撤回）。 |
| **配置 cfg/mode 持久化** | 全仓无 `jq_settings.txt`/`sfx_sound_load/save`（F-14 待修，↔不重复 NEW）；cfg/mode 随 OnPause 存档但读档仅测试钩子非 UX 自动恢复（持续）；g_opt_mode 默认 1 三处一致。**NEW D2-N1**：钩子结果属性（含 cfgtest/loadsave/savetest_res）写而不判，设备侧配置/存档实证无消费。 |
| **JNI 导出 14 符号完整性** | nm -D 14 个与 smali 14 个 native 声明逐名完全一致（W-01 撤回）；JNI_OnLoad（jni.rs:82-85）只存 VM 指针、无异常路径，无需清理。判据只数前缀（D2-03 持续）——本轮无 NEW。 |
| **工具链覆盖盲区** | `--quick` 跳过 rust_anything 但保留 cargo test/clippy/14符号（合理）；game60 属 C 链（W-02 撤回）。**NEW D2-N1**：7 个 `*_res` 钩子属性无门禁消费。ROUND_12/13 修项（android rc / game60 单跑 / build_phases 判据 / SPEC 锚点）本轮逐条复核生效。 |
| **正向纯度** | 单一真值源不达标（30 字节布局 ×4、设备 IP 多源、/data/user/0 路径 ×6、MENU_TEXT_* 手抄、规模汇总静态值）持续；自证判据持续（cfgtest 恒真 D5-03 / overtest 污染 D5-04 / 60 局同源 D5-05 / 追溯矩阵已修）。**NEW D1-N1/D1-N2/D2-N1/D6-N1** 为"判据字段不全/写而不判/基准失同步"新实例。 |

### 正向开发纯度专项结论

- **单一真值源**：coord.rs 公共常量 + F-16（正面）；30 字节布局 ×4、设备 IP 三源、路径 ×6、SPEC 幻影字段已修/追溯矩阵已修；MANIFEST:41 硬编码 md5 与表内 :12 双源漂移（D6-N1 NEW）是新增实例。
- **自证/假绿判据**：D1-N1（savetest 字段不全）、D2-N1（钩子属性写而不判）、D5-03（cfgtest 恒真）、D5-04（overtest 污染）、D5-05（60 局同源）、D10-08（SELinux 属性锁死假绿）——多域扩散；本轮 D1-N1/D2-N1 聚焦"round-trip 判据只验部分字段"与"设备钩子结果无消费者"两种新形态。
- **拿 C 照搬当依据**：D3-06（SPEC §8 描述 C 存档格式）持续；本轮 round-trip/坐标/持久化对照未发现新反汇编照搬结论。
- **修后代码的再审计**：ROUND_13 的 7 项即时修本轮逐条复核全部生效（终局守卫三函数对称 / undo_with_rp 守卫 / build_phases STORE+spak 判据 / SPEC §13 锚点 38 个 / cell.flags 澄清 / sfx fail release；↔表内标注）。沿"修一层后落到未覆盖面"的方法，本轮在 round-trip 判据字段、钩子结果消费、MANIFEST 基准位置三处发现新缺口。

---

## 五、FIX_QUEUE F-01~F-19 + 前 13 轮即时修（↔不重复计数，逐项当前文件核验）

| 项 | 当前文件实证 | 本轮状态 |
|---|---|---|
| F-01 text_rows 中心语义 | `asset.rs:344-357` `base_rect(vt, cx-dw*0.5, cy-dh*0.5, ...)` | ✅ 已修（↔不重复） |
| F-02 背景 cover / F-17 | `asset.rs:366-367` 背景铺满 + 按钮 vt（裁定设计决策撤回） | ✅ 已修/撤回 |
| F-03 主菜单假按钮 | `jni.rs:664-683` 4 范围外按钮弹【诚实边界对话框】 | ✅ 已修 |
| F-04 ☰btn6 软件信息 | `jni.rs:818-825` `jq_show_dialog("软件信息",...)` | ✅ 已修 |
| F-05 事件分发接线 | `jni.rs:531-565` OnEvent 名→73 表→7 码→EventCounter→sfx | ✅ 已修 |
| F-06 真机判据分流 | `rust_all.sh` DEV_REAL 无属性路线 | ✅ 已修 |
| F-07 复盘 rp.cur 复位 | `jni.rs:171,924` `rp.cur_set(rp.count())` | ✅ 已修 |
| F-08 渲染线程竞态 | `wgpu_thread.rs:44-99` STARTING CAS + spawn 回滚 + COMMIT | ✅ 已修 |
| F-09 live_state 保存点 | `jni.rs:158-159,321,605,937,970,988` save_live_state 统一 | ✅ 已修 |
| F-10 困毙统计 | `gametest.rs:28-49` is_stalemate_terminal 真实判定 | ✅ 已修 |
| F-11 ExitConfirm begin_popup | `jni.rs:610` `Game => begin_popup` | ✅ 已修 |
| F-12 OnCreate 重置 | `jni.rs:361-377` with_game 原子清 undo/rp/live_state | ✅ 已修 |
| F-13 WAV 并发 | 主线程串行实证，观察不改行为 | ✅ 观察项 |
| F-14 音效持久化 | 全仓无 jq_settings.txt / sfx_sound_load/save（本轮 grep 复核） | 待修（队列，↔不重复 NEW） |
| F-15 sfx_for_code 交叉门禁 | `evt.rs:298-301` 单测码/名全等交叉断言 | 部分修 |
| F-16 ui_icon_pos 第三份 TRUTH_720 | `ui_icon_pos_check.py:18-35` 从 coord.rs 正则解析（本轮复核生效） | ✅ 已修 |
| F-17 背景两套几何 | 裁定设计决策撤回 | 撤回 |
| F-18 N_REPLAY=512 < 1000 步 | `save.rs:16 N_REPLAY=512` 仍在（本轮复核） | 待修（需兼容评估） |
| F-19 save 模块头明棋范式陈旧 | `save.rs:4,95,130` 仍在（本轮复核）；D3-N1 的 OnPause 非原子写是不同断言 | 待修（文档债务） |
| ROUND_13 即时修 7 条（终局守卫三函数对称 / 终局 undo 根因守卫+flow_test / build_phases STORE 判据+spak_res 判据 / SPEC §13 锚点 / cell.flags 澄清 / sfx fail release） | `rules.rs on_flag_capture + 炸弹分支双守卫` / `ui.rs:188-190 stage==Over 守卫` / `build_phases.sh:183-195` / `SPEC_HUMAN_PLAY.md:328-341 真实测试名` / `SPEC:17 注记` / `sfx.rs:70-92 fail 闭包 release` —— 本轮逐条打开当前文件复核均生效 | ✅ 已修（↔不重复；本轮在 round-trip 判据字段/钩子消费/MANIFEST 基准发现未覆盖面见 NEW） |

---

## 六、Top P2 明细（本轮无 P0/P1，列 3 条 NEW P2 + 3 条 NEW P3 供下轮修复输入）

| 序 | 编号 | 文件:行 | 问题 | 修复建议（待人工核定） |
|---|---|---|---|---|
| 1 | D4-N1 | `src/render/gles.rs:13-28` | view_to_cell 先 clamp 后 None 判定，越棋盘触摸（状态栏/黑边/棋盘外）全落边缘格，可触发误走子；:24 None 分支死码 | 把边界判定提到 clamp 之前：先算 `col_f=(bx-78.5)/140.5`、`row_f`，判 `col_f∈[-0.5,4.5] && by∈[186.5,1212.5]`（格中心±半距）否则 `return None`，再 round 取格；或删 `.clamp()` 保留 `if col<0||col>=5||...return None` 原生语义。加 `view_to_cell` 边界单测：view 顶/底/左右黑边各点断言 `None`，格中心断言对应 cell。零设备依赖可复现。 |
| 2 | D2-N1 | `rev64/tools/rust_all.sh:248-340` + `jni.rs:209,278,294` | 7 个 `*_res` 钩子属性（cfgtest/endtest/undotest/replaytest/savetest/loadsave/replayuitest）被 jni 写入但设备段只读 gametest_res/overtest_res，RUST_IDIOM_REFACTOR.md:163 却称"存档判据已确认"——设备侧 round-trip/配置实证写而不判 | 在设备段仿 `wait_prop jq.overtest_res over_set` 逐一加 `wait_prop jq.<hook>_res ok/fail` 判据（savetest/cfgtest/loadsave/replaytest/undotest/endtest 共 6 项），触发钩子前置属性 NONE、失败置 fail=1；或诚实把 RUST_IDIOM_REFACTOR.md:163 改为"钩子已实现但无门禁消费，仅人工看属性"，不声明"已验证"。 |
| 3 | D1-N1 | `src/jni.rs:289-293` | savetest round-trip 只验 turn/winner/mode/cells，stage/cfg/mse/tm/mc/pl 丢损仍报 ok（自证假绿） | 判据补 6 字段：`g.stage==st.stage && g.cfg==st.cfg && g.moves_since_eat==st.moves_since_eat && g.total_moves==st.total_moves && g.mines_cleared==st.mines_cleared && g.pieces_left==st.pieces_left`；与 D1-N2 单测同步加全字段断言，两者用同一字段集防再漂移。 |
| 4 | D1-N2 | `src/save.rs:561-572` | `full_state_roundtrip` 名为全字段只断言 5 类，stage/mode/mse/mc/pl 无损性无判据 | 补全 5 字段断言（同 #3 字段集）；另加一条"stage=Over+winner=Red+cfg=[1,0,1,0,1]+非零计数"的脏组合 round-trip case，验证钳位后值可预期（钳位字段需按钳位后期望断言而非原值）。 |
| 5 | D3-N1 | `src/jni.rs:483` vs `src/save.rs:6-8` | OnPause 非原子写存档，与模块头"原子写 tmp+rename"声明相反，进程被杀可截断 | 实现 tmp+rename：写 `jq_rust_save.txt.tmp` → `std::fs::rename` 覆盖目标（同目录原子替换）；并把 save.rs:6-8 注释从"留后续 NDK 阶段"改为"已在 jni::OnPause/loadsave 钩子实现（tmp+rename）"，消除声明落差；加"写入中途杀进程→旧档仍完整"的可复现测试（非设备可观察则降级 P3 观察）。 |
| 6 | D6-N1 | `dist/MANIFEST.md:41` | phase3 md5 硬编码 ba5322b3 与 :12 表内 98f56e7f 矛盾，且不在 sync 门禁回写范围，永久陈旧 | 删除 :41 的硬编码 md5 改为引用 :12 表值（单一真值源）；或在 sync_rust_hash_baseline.py 增一条对 phase3 段的回写+一致性断言并挂 G4，防再漂移。 |

> 修复优先级：先 #1/#2（触摸边界真实功能缺陷 + 设备判据写而不判，纯逻辑+脚本可复现），再 #3/#4（同一 round-trip 字段集一并补，避免两处口径再漂移），最后 #5/#6（非原子写 + 文档基准，P3 可并入批处理）。#3/#4/#5 同属"存档可信度"主题，建议合并一次改完并补全字段 round-trip + 原子写测试。

---

## 七、方法论沉淀（本轮相对 ROUND_13 的改进）

1. **边界函数的"clamp vs None"审计**：D4-N1 不满足于"函数返回 Option 所以有边界保护"，而是逐行核对 clamp 与 return None 的先后——clamp 把越界值先拉回合法域，使 None 分支成死码。"签名是 Option"≠"真有越界拒绝"，这是前轮"屏态×触摸×绘制"三维交叉未覆盖的**坐标域**维度。
2. **round-trip 判据的字段级对账**：D1-N1/D1-N2 不采信"roundtrip 测试通过"，而是把 serialize 写出的字段集（16 头 + 60 格）与测试断言的字段集逐项相减——发现 stage/cfg/mse/mc/pl 五个字段"写了、读回、但没人验无损"。延续 ROUND_09"净化策略穿透到字段级"的方法，本轮穿透到"判据字段集 vs 序列化字段集"。
3. **判据的"写 vs 读"两端分离**：D2-N1 把 JNI 钩子分"写属性端"（jni.rs:209/278/294）与"读属性消费端"（rust_all.sh 设备段）两端核对，抓到 6 个钩子只写不读——"钩子写了结果属性"≠"门禁消费了该结果"。与 ROUND_13"打印 vs 判定"二分同源但对象不同（属性判据 vs 文本判据）。
4. **哈希基准的"覆盖位置"核对**：D6-N1 不满足于"sync 脚本回写了 MANIFEST"，而是列出 MANIFEST 中所有 md5 出现位置（:12/:22/:23/:41），核对 sync 的 re.sub 正则覆盖了哪几处——发现 :41 的 phase3 md5 在同步范围外，成为永久陈旧的第二真值源。
5. **诚实撤回不凑数**：W-01（14 符号逐名实跑一致）/ W-02（game60 属 C 链非 Rust gap）/ W-03（ICON_R 命中区无重叠）三条初疑经实跑命令/代数核验后撤回，不把已正确实现当缺陷计数——延续 ROUND_04+ 的撤回纪律。
6. **诚实 NEW 数量**：前 13 轮累计 ~87 持续项，本轮可复现的新问题仅 6 条（P2×3 / P3×3），如实标注而不编造；116 候选主要由持续项 + 跨域重复 + ↔已修构成，符合"挖不到如实标注，绝不编造凑数"的纪律。

---

## 父会话核验结论（待填）

> 本段由父会话在逐条打开当前文件核验后填写（本子代理不预写结论）。

---

## 父会话核验结论（2026-11-24）

逐条打开当前文件核验，6 条 NEW：2 条 P2 修 + 1 条 P2 假绿修 + 3 条 P3 修。

| 编号 | 发现 | 核验 | 处理 |
|---|---|---|---|
| D4-N1 (P2) | view_to_cell 先 clamp 后 None 判定成死码，棋盘外触摸误命中边缘格，生产链无边界单测 | ✅ 坐实 | 已修：边界几何提取为平台无关 coord::cell_from_base（未 clamp 浮点判断 ±0.5 格容差），gles::view_to_cell（android-only）调用它，桌面加 2 个边界单测（棋盘外 None/中心命中）；单一真值源，修了即可测 |
| D2-N1 (P2) | rust_all.sh 设备段只读 gametest/overtest 属性，6 个 *_res 钩子无门禁消费（写而不判假绿） | ✅ 坐实 | 已修：设备段末尾（回前台后新进程）批量触发 6 钩子，savetest/cfgtest/endtest 强制 ok，loadsave/undotest/replaytest 条件结果只要求链路活着（非 NONE）；G5 实跑 PASS |
| D1-N1 (P2) | savetest round-trip 只验 turn/winner/mode/cells，漏 6 字段 | ✅ 坐实 | 已修：补 stage/cfg/mse/total/mines_cleared/pieces_left 全 10 类字段比对（wgpu_* 运行时标记排除）|
| D1-N2 (P3) | full_state_roundtrip 名为全字段只断言 5/10，且漏字段留默认值测不出 | ✅ 坐实 | 已修：mse/mc/pl 设非默认值 + 10 字段逐一断言 |
| D3-N1 (P3) | OnPause 非原子 std::fs::write，与模块头原子写声明不符 | ✅ 坐实 | 已修：改 tmp 写 + rename 原子替换（对齐 C save.c 口径，防半截坏档）|
| D6-N1 (P3) | MANIFEST phase3 md5 第12行 98f56e7f vs 第41行 ba5322b3 自相矛盾，不在 sync 范围 | ✅ 坐实 | 已修：第41行更新为实测 98f56e7f；sync 脚本扩为同步 phase3 两处（表格+实证段），一致性门禁加 phase3 两处校验 |

**核验后计数修正**：真问题 93 中 6 条即时修，余 87 待修/队列（多为持续项）；撤回 3 条成立（14 JNI 符号完整 / game60 属 C 链 / ICON_R 无重叠）。

**回归**：全流程 G0-G7 全 PASS（含 G5 设备段 6 钩子消费判据）；clippy 0 警 + android 0 警 + cargo test 123/6/1/8 全绿（含 2 个新边界单测）+ 哈希三处一致（含 phase3 两处）。
