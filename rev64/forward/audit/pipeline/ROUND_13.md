# 对抗审计 ROUND 13 — 正向 Rust 源码 / 正向工具 / 正向文档 / 交付清单

> 审计对象：`rev64/forward/src_rs_rust/`（com.qwsaeda.junqirs）+ `rev64/tools/` 正向工具（重点 **rebuild_rust_apk.sh / build_phases.sh**）+ `rev64/forward/docs_rs/`（重点 **SPEC_HUMAN_PLAY §0-13**）+ `dist/MANIFEST.md`。C 源码与逆向资料仅作事实源参照，独立视角，不偏向开发方。
> 纪律：AUDIT_CHECKLIST.md E（不硬凑 / 可复现定位 / 撤回计入 / 跨域重复归主域 / P0 只给精确实测 / FIX_QUEUE F-01~F-19 与前 12 轮已修项标「↔」不重复计真问题 / 不重复已知 RRULE 分叉）。
> 日期：2026-11-24。方法：**打开当前文件核实行号**（审计起止 `HEAD=06101254`，即父会话 ROUND_12 闭环提交；`git status` 全程 clean，无 HEAD 漂移、无并行源码改动，**无 W 类中间态**）+ 全量通读本轮重点域（ui.rs 全 574 行 / save.rs 全 631 行 / rules.rs 全 841 行 / sfx.rs 全 141 行 / jni.rs 全 1154 行 / SPEC_HUMAN_PLAY 全 341 行 / rebuild_rust_apk.sh 全 139 行 / build_phases.sh 全 261 行）+ `grep` 消费点/测试锚点实证 + 与 ROUND_01~12 / FIX_QUEUE 逐项去重；**未做设备实测**。
> **本轮重点（前 12 轮未覆盖区，换视角）**：① 悔棋/复盘深度交互（undo_with_rp 双栈 / truncate_to / 终局后 undo 可达性）② 游戏结束判定守卫对称性（on_draw/on_stalemate/on_flag_capture/炸弹撞旗的 winner 双守卫；70·1000 步边界）③ 音频生命周期（sfx::play 失败路径 MediaPlayer 释放 / 14 WAV 表 / OnDestroy release 顺序）④ JNI 字符串与异常逐入口覆盖（14 导出 / read_jstring_raw / OnTouch getter）⑤ 打包脚本健壮性（rebuild / build_phases 的 STORE 后置校验 / rc / 路径 / 设备 IP）⑥ 文档-代码规格对齐（SPEC §0-13 逐条 + §13 追溯矩阵锚点）⑦ 正向纯度。

---

## 一、域划分表

| 域 | 覆盖对象 | 列出候选 | 真问题(NEW) | 真问题(持续↔前轮) | 跨域重复 | ↔已修/已知分叉/观察(不计) | 撤回(单列) | 未开域 |
|---|---|---|---|---|---|---|---|---|
| D1 代码质量 | 悔棋双栈 / sfx 生命周期 / jni 异常 / 死代码 | 12 | 1 | 10 | 0 | 1 | 0 | 否 |
| D2 工具链门禁 | **build_phases** / rebuild / rust_all / game_dev_pipeline / *_check | 14 | 2 | 10 | 1 | 1 | 0 | 否 |
| D3 文档一致性 | **SPEC §0-13** / 追溯矩阵 / save 注释族 / docs_rs | 12 | 2 | 9 | 1 | 0 | 0 | 否 |
| D4 渲染 GL | coord / asset / gpu / quad / wgpu_thread | 10 | 0 | 9 | 1 | 0 | 0 | 否 |
| D5 事件规则正确性 | **终局守卫对称性** / rules / save / evt / gametest | 14 | 1 | 11 | 1 | 1 | 0 | 否 |
| D6 交付物包管理 | rebuild / MANIFEST / so 对账 / G4 同步 | 9 | 0 | 8 | 1 | 0 | 0 | 否 |
| D7 翻译忠实度 | 单一真值源 / C 手抄 / 命名 | 8 | 0 | 7 | 1 | 0 | 0 | 否 |
| D8 git 卫生与规范 | HEAD / 提交 / 台账 / BRIEF 样板 | 5 | 0 | 4 | 1 | 0 | 0 | 否（候选偏少如实标注）|
| D9 正向业务对齐 | **终局后 undo 可达性** / 屏态 / 假按钮 | 13 | 1 | 11 | 1 | 0 | 0 | 否 |
| D10 真机与设备侧 | 属性判据 / tap / 崩溃签名 / tombstone | 10 | 0 | 9 | 1 | 0 | 0 | 否 |
| **合计** | | **107** | **7** | **87** | **9** | **4**(表内) | **3**(单列 W) | **0** |

> **四类计数口径**：**真问题 94**（NEW 7 + 持续↔前轮 87，每条 file:line + ≤60 字证据；P0 只给精确实测，本轮静态审计无设备实测不造 P0，P1+ 标「待人工核定」）/ **跨域重复 9**（主域标注，不重复计入真问题）/ **↔已修·已知分叉·观察 4**（D1-11 / D2-12 / D7-07 / D5-13，不计真问题）/ **撤回误报 3**（W-01~W-03 单列，不计入 107）/ **未开域 0**。目标 100 候选，域表实列 107，**未硬凑**——前 12 轮累计 ~87 持续项，本轮可复现的新问题仅 7 条（4 P2 + 3 P3），如实标注而不编造。
> FIX_QUEUE F-01~F-19 + 前 12 轮即时修项：本轮逐项打开当前文件确认均已落地/裁定/转队列，标「↔」不重复计真问题（§五逐项归档）。F-18（N_REPLAY=512）/ F-19（save 明棋范式模块头）本轮复核仍在。

---

## 二、逐域候选清单

### D1 代码质量（12 条：1 NEW + 10 持续 + 1 ↔已修）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D1-N1 | NEW | P3 | `src/sfx.rs:70-92` — **MediaPlayer 失败路径不 release 泄漏 native 播放器**：setDataSource/prepare/setVolume/start 四条失败分支均 `clear(env); return Ok(false)`，创建的 `mp` 不进 MP_POOL 也不 `release()`，只能靠 GC finalizer 回收；与 JNI-09「显式 release 根治 finalizer 累积」设计目标直接矛盾。成功路径(:95-102)才入池供 release_all；失败越频繁滞留越多。`if !ok_ds { clear(env); return Ok(false); }` |
| D1-01 | 持续 | P2 | `src/jni.rs:642-643,652` — ×1.25 造 900 系再 ×0.8 还原的数学 no-op，命中口径依赖≈1.0 浮点积（↔ROUND_01-12 D1-01）。`let x=bx720*1.25; ... (bx,by)=(x*0.8,y*0.8)` |
| D1-02 | 持续 | P2 | `src/state.rs:164` — `pieces_left` 自承「无增量递减」，开局 [25,25] 后不更新（↔ROUND_01-12）。`无增量递减——对齐 C 已删 refresh 口径` |
| D1-03 | 持续 | P2 | `src/ai.rs:10-18` vs `src/state.rs:144-152` — 两套 rank 归一化（rank_norm 不侧辨 vs rank_of 侧辨），脏蓝 rank 13-24 处理不同（↔ROUND_01-12）。`else if v>12 { v-0xc }` |
| D1-04 | 持续 | P3 | `src/save.rs:551` — `validate_state(&mut st);` 返回值丢弃，契约不自明（↔ROUND_01-12）；本轮 W-01 论证当前无实际危害，降级 P3。`validate_state(&mut st); Some(st)` |
| D1-05 | 持续 | P3 | `src/log.rs:141-142` — 连续两行重复 `#[cfg(target_os="android")]`（本轮当前文件复核仍在，↔ROUND_01-12 D1-09）。 |
| D1-06 | 持续 | P3 | `src/log.rs:70` — setprop 每次 `File::create` 覆盖写单键探针，渲染线程每帧/每触屏磁盘 I/O（↔ROUND_03-12）。 |
| D1-07 | 持续 | P3 | `src/state.rs:170,172` + `jni.rs:475` — `wgpu_init_done`/`wgpu_log_done` 只写不读死字段（OnDestroy 写 false，无任何读点）（↔ROUND_02-12）。 |
| D1-08 | 持续 | P2 | `src/canvas.rs:1-90` / `src/gles.rs:1-36` + `render/mod.rs:1` — 两整模块死代码 + `#![allow(dead_code)]` 全局吞告警（↔ROUND_01-12）。 |
| D1-09 | 持续 | P3 | `src/ui.rs:142-149` — `newgame_confirm` 定义零调用（grep 实证：jni.rs:744 仅 setprop 字符串同名，非调用），且只置 turn/stage/winner 不重建布局（对照 :133/:208 均调 `init_from_layout_30`）——若将来接上会开旧/空棋盘（↔ROUND_02-12 死函数项，本轮补"不重建布局"证据）。 |
| D1-10 | 持续 | P2 | `src/jni.rs:631-632` — OnTouch `getAction/getX/getY` 用 `.ok()` 吞 Err 但全函数无 `exception_check/clear`；:632 `if action != 0 { return 0; }` 早退时 pending 异常**必**带出 JNI 边界（下次 JNI 调用 "No pending exception" abort）（↔ROUND_04 J4 / ROUND_08 D1-N2，仍存活）。 |
| D1-11 | ↔已修 | — | `src/jni.rs:66-71` read_jstring_raw MUTF-8 解码错配（ROUND_11 D1-N1，父会话核验为 ASCII 事件名不可达并加注释，↔不重复计真问题）。 |

### D2 工具链门禁（14 条：2 NEW + 10 持续 + 1 跨域重复 + 1 ↔已修）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D2-N1 | NEW | P2 | `rev64/tools/build_phases.sh:188-195` — **四阶段交付物 STORE 后置校验缺失（只打印不判）**：`verify_one` 的 python 仅 `print("★压缩" if c!=0)`，不返回失败；若 .so/.arsc 被压缩（targetSdk≥31 装必失败）仍 `return 0` → `build_phases` 报「✓ 完成」。对照同仓 `rebuild_rust_apk.sh:82-85` 有 `BAD_STORE` 门禁失败即 exit 1——两套打包脚本口径不一（同 ROUND_12 D2-N1 门禁对照法）。`print(f'... {\"STORE\" if c==0 else \"★压缩\"} ...')` |
| D2-N2 | NEW | P3 | `rev64/tools/build_phases.sh:183-186` — **spak_res 条目数只打印不判**：`nspak` 与 `refs_n60` 仅 `echo` 对比，无 `return 1`；`inject_spak_res`(:107) 虽校验构建树，但 apktool b 丢资源/清单漂移时 verify 不阻断，仍报构建成功（同类「只打印不判」）。`echo "  [$phase] spak_res 条目=$nspak（预期 $refs_n60...）"` |
| D2-01 | 持续 | P2 | `rev64/tools/game_dev_pipeline.sh:14` — `set -uo pipefail` 无 `-e`，靠手工判据，新增调用漏判即静默降级（↔ROUND_06-12）。 |
| D2-02 | 持续 | P2 | `rev64/tools/rust_all.sh:12` — 同上无 `-e`（↔ROUND_01-12）。 |
| D2-03 | 持续 | P2 | `rev64/tools/rust_all.sh:74` — 14 符号判据只 `grep -cE 'Java_com_qwsaeda_App_'` 计数，改名保前缀仍 PASS（↔ROUND_01-12；`rebuild_rust_apk.sh:34-35` 同款弱判据，本轮补同仓对照）。 |
| D2-04 | 持续 | P2 | `rev64/tools/real_device.sh:22` — `--dev` 后无值校验，`DEV=$2` 可置空→`adb -s ""`（↔ROUND_02-12）。 |
| D2-05 | 持续 | P2 | `rev64/tools/real_device.sh:94` — FAIL 分支顶层 `return 1 2>/dev/null`（非函数内），吞错不终止（↔ROUND_02-12）。 |
| D2-06 | 持续 | P2 | `rev64/tools/ui_color_check.py:40,52` — `failed=check_menu_icons()` 与配色失败共用计数器，统计失真（↔ROUND_01-12）。 |
| D2-07 | 持续 | P2 | `rev64/tools/adversarial_audit_pipeline.sh:73-81` — `--verify` 只查「域/撤回/P0」三锚点，不校验候选数/四类计数/file:line；含三词的空壳文件即 PASS（↔ROUND_02-12，承诺增强未落地）。 |
| D2-08 | 持续 | P3 | `rev64/tools/rust_all.sh:113-116` — ui_offline_check 失败置 fail=1 后仍跑读同批陈旧 PNG 的 ui_color_check，级联假判据（↔ROUND_04-12）。 |
| D2-09 | 持续 | P3 | `rev64/tools/game_dev_pipeline.sh:139` — GATE_REPORT 阶段定义写 G3 含「ui_icon_pos(自洽)」，但 `gate_G3` 无独立调用（仅 ui_color_check 间接消费）（↔ROUND_06-12）。 |
| D2-10 | 持续 | P3 | `rev64/tools/ui_offline_check.py:6` — 注释「[4c]」实为 [4d]（↔ROUND_01-12）。 |
| D2-11 | D2→D6 | 重复 | build_phases STORE/spak 门禁缺口归 D2-N1/N2 主域，D6 不再计。 |
| D2-12 | ↔已修 | — | `rust_all.sh:71-77` android 编译 rc + 删旧 so（ROUND_12 D2-N1 已修，父会话故意语法错误实证 FAIL，↔不重复计）。 |

### D3 文档一致性（12 条：2 NEW + 9 持续 + 1 跨域重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D3-N1 | NEW | P2 | `docs_rs/SPEC_HUMAN_PLAY.md:328-341` — **§13 追溯矩阵 12 个测试锚点全部不存在**：逐名 `grep -rn` 于 `src/` 命中数均 0（`test_endgame_priority` / `test_flip_vs_stalemate_set` / `test_undo_roundtrip` / `test_score_table` / `test_ev_name_mapping` …）；实际测试名无 `test_` 前缀且分属不同模块（`flag_capture_win` / `undo_roundtrip_vs_c_baseline` / `score_table` / `ev_name_mapping`）。「规格↔测试」可追溯性是自证，读者按矩阵找不到任何锚点。`| §13 追溯矩阵 | rules::test_endgame_priority |` |
| D3-N2 | NEW | P3 | `docs_rs/SPEC_HUMAN_PLAY.md:17` — **幻影字段 `cell.flags`**：§0 数据模型表列 `cell.flags u8 0 冗余位`，但 Rust `Cell`（`state.rs:127-131`）仅 rank/side/revealed 三字段，序列化 `serialize_state:491` 也无 flags 列。与 F-19（save 模块头幻影 stale）同族但**不同文件/不同字段**，独立计。`| cell.flags | u8 | 0 | 冗余位（可由 rank 派生…） |` |
| D3-01 | 持续↔F-19 | P3 | `src/save.rs:4,95,130` — 模块头「复盘=明棋范式(强制全 revealed=1)」/rewind 契约②「重放前全翻开」/flip 步注释「明棋范式下已全翻开→flip 失败属既定边界」，三处均与 :123-125 已删强制翻开的 F2 实现相反（↔F-19，本轮复核仍在）。 |
| D3-02 | 持续 | P2 | `src/render/mod.rs:4-10` — 自述「lazy Option 骨架不执行 wgpu / 真机 PENDING」与 gpu.rs 完整 render pass 每帧执行相反（↔ROUND_02-12）。 |
| D3-03 | 持续 | P2 | `docs_rs/WGPU_RENDER_DESIGN.md:4,71-79` vs `:91-97` — 头部 PENDING/146 与后段达成/新 IP 并存（↔ROUND_03-12）。 |
| D3-04 | 持续 | P2 | `docs_rs/RS_DELIVERY_CHECKLIST.md:6,42` — 「13 模块/2914 行/82 测试」过期（本轮实算源码 27 .rs / 8千+ 行 / 121+ 测试）（↔ROUND_02-12）。 |
| D3-05 | 持续 | P2 | `docs_rs/SPEC_HUMAN_PLAY.md:196-197` — §7 复盘语义（明棋范式/暗棋不可回放）与 F2 后实现相反（↔ROUND_08-12 D3-N1）。 |
| D3-06 | 持续 | P2 | `docs_rs/SPEC_HUMAN_PLAY.md:205,207` — §8 描述 C 存档格式（stale 缓存/stage 0..2）与 Rust `JQRS1` 自有格式不同源（↔ROUND_08-12）。 |
| D3-07 | 持续 | P3 | `src/lib.rs:11-12` — 「渲染/JNI 壳后续再接」，实已实现编译（↔ROUND_01-12）。 |
| D3-08 | 持续 | P3 | `src/asset.rs:58,421` — 「当前 450×800」注释与真 surface 脱节（↔ROUND_03-12）。 |
| D3-09 | 持续 | P3 | `src/ui.rs:4` + `src/jni.rs:1083` — 模块头列 8 屏态 / JNI 尾注 9 屏态，与 `Screen` 10 变体不符（↔ROUND_03-12）。 |
| D3-10 | D3→D9 | 重复 | 终局 undo / 屏态快照归 D9 主域，本域仅登记。 |

### D4 渲染 GL（10 条：9 持续 + 1 跨域重复；本轮无 NEW）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D4-01 | 持续 | P2 | `src/asset.rs:366-367` vs `:374-389` — 菜单背景铺满 vs 按钮 letterbox 两套几何（↔F-02/F-17 裁定设计决策，仅记视觉风险）。`blit(...,0,0,w,h)` vs `base_rect(&vt,...)` |
| D4-02 | 持续 | P2 | `src/render/gpu.rs:159` — `/data/local/tmp/jq_wgpu_surface` 文件开关决定生产渲染路径（↔ROUND_01-12）。 |
| D4-03 | 持续 | P2 | `src/render/gpu.rs:519` — `tex_sizes.get(&q.tex)?` 任一纹理缺预热整帧丢弃（↔ROUND_03-12）。 |
| D4-04 | 持续 | P2 | `src/render/gpu.rs:269-274` — surface 模式存 `win` 无 `impl Drop` 释放（↔ROUND_02-12）。 |
| D4-05 | 持续 | P2 | `src/wgpu_thread.rs:195,208-210` — `cached_size` 首帧后永不刷新，旋屏仍用旧值（↔ROUND_02-12）。 |
| D4-06 | 持续 | P2 | `src/render/quad.rs:72-84` — GPU piece quad 丢弃 `_base` 兜底色，CPU/GPU 视觉分叉（↔ROUND_02-12）。 |
| D4-07 | 持续 | P3 | `src/render/geom.rs:110` vs `gpu.rs:426` — 清屏色蓝灰 vs 黑不一致（↔ROUND_01-12）。 |
| D4-08 | 持续 | P3 | `src/jni.rs:90-91` — `G_RENDER_W/H` 默认 900×1600 作兜底（↔ROUND_01-12）。 |
| D4-09 | 持续 | P3 | `src/render/coord.rs:58-61` — `ICON_DRAW_W/H=51/48` 与 `ICON_R=35` 两套尺寸无断言约束（↔ROUND_06-12）。 |
| D4-10 | D4←D1 | 重复 | ×1.25/×0.8 no-op 归 D1-01，本域不另计。 |

### D5 事件规则正确性（14 条：1 NEW + 11 持续 + 1 跨域重复 + 1 表内已知分叉）

> 本轮核心域之一：对照 SPEC §4.1「终局源优先级 / 双守卫」逐函数核对 on_draw / on_stalemate / on_flag_capture / 炸弹撞旗内联分支的 winner/stage 守卫对称性。

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D5-N1 | NEW | P2（待人工核定） | `src/rules.rs:579-585` — **终局守卫三函数不对称**：`on_draw`(:568-573) 与 `on_stalemate`(:593-598) 均有 `stage==Play` **且** `winner==None` 双守卫（注释 :566 自承 C B01-065/066 双守卫意图），但 `on_flag_capture` 仅判 stage、无 winner 守卫；炸弹撞旗内联分支(:327-331) 连 stage 守卫也无（靠前置 move_legal 间接保证）。`deserialize_state:511-512` 把 stage 与 winner 独立解析、无交叉校验，`check_enums:161-166` 亦不校验组合 → 脏档 `stage=Play + winner=Red` 可读；此时扛旗/炸旗会**覆盖已决 winner**（对方翻转为攻击方），违背双守卫"防脏 winner 被覆盖/重复终局副作用"意图。正常路径因终局后 move_legal 拒走不可达，属脏档潜伏面。`pub fn on_draw(){ if stage!=Play return; if !matches!(winner,None) return; }` vs `fn on_flag_capture(){ if stage!=Play return; /* 无 winner 守卫 */ }` |
| D5-01 | 持续 | P2 | `src/save.rs:21-40,105-139` — Replay 无 cfg 快照，rewind_to 还原 cells/turn/mode 但无 cfg；改开关后复盘用当前 cfg 重放（↔ROUND_04-12）。 |
| D5-02 | 持续 | P3 | `src/save.rs:506,515` — cfg[0..4] 经 pu8 接受 0..255（引擎只判 ==1）；mse/tm `p(i)?` 解析（↔ROUND_04-12；ROUND_11 已加上界钳）。 |
| D5-03 | 持续 | P2 | `src/jni.rs:196-209` — cfgtest clone probe 判据恒真：`writable=probe.cfg[4]==0`（设 0 后判 0）永 true，还原后 `probe.cfg==st.cfg` 永 true（↔ROUND_07-12，污染已消除但恒真未修）。 |
| D5-04 | 持续 | P2 | `src/jni.rs:309-317` — overtest 钩子直接置生产 `st.stage=Over/winner=Blue`（单次不可逆污染，`setprop jq.overtest 0` 去活无效——钩由文件触发）（↔ROUND_07-12）。 |
| D5-05 | 持续 | P2 | `src/jni.rs:328-339` — 「60 局完整对局」判据消费 `run_game_selftest` 自身输出（同源自证）（↔ROUND_02-12）。 |
| D5-06 | 持续 | P2 | `src/rules.rs:234,361` — `mines_cleared[me as usize]` 依赖 Side 判别值 0/1 作下标（无 `#[repr(u8)]`）（↔ROUND_01-12）。 |
| D5-07 | 持续 | P2 | `src/rules.rs:520-525` vs `:471-481` — `side_has_normal` 对 SIDE_UNKNOWN 无条件 true 不查 rank，与困毙扫描「仅排雷」结论相反（↔ROUND_02-12；SPEC §5.2 称"故意不同"）。 |
| D5-08 | 持续 | P2 | `src/rules.rs:419` vs `:471-481` — `can_flip` 要求 MODE_FLIP，side_stalemated 可翻扫描不看 mode（↔ROUND_02-12 / RRULE-003）。 |
| D5-09 | 持续 | P2 | `src/rules.rs:218-238` — 暗棋 cfg4 雷/旗门控读 `rank_of(dst)`（真实 rank），即便 `!dst.revealed` 仍按真 rank 决定攻击门槛 → 规则层透视未翻目标（↔ROUND_08-12，待人工核定 C-faithful）。 |
| D5-10 | 持续 | P3 | `src/evt.rs:14-22,260-269` — EV_MINE(5) 名级=EV_MOVE 同名；`code_for_event_name("Junqi.Move")` 恒归 EV_MOVE，按名上报的挖雷永久计入 Move（↔ROUND_01-12）。 |
| D5-11 | 持续 | P3 | `src/save.rs:16` — N_REPLAY=512 < 1000 步和棋上限，长局后半程静默截断（↔F-18，需兼容评估）。 |
| D5-12 | D5←D1 | 重复 | rank_norm vs rank_of 双实现归 D1-03 主域，本域仅登记。 |
| — | D5 | 已知分叉(表内不计) | `rules.rs:316-332` 炸弹撞旗无 SIDE_VALID / `:476` 困毙仅排雷 / `:419` can_flip MODE_FLIP 门 —— RRULE-001/003 + F1 已裁定，按纪律不重复计真问题。 |

> **本轮正面核验（表内不计）**：和棋 70/1000 步边界代数核对——通用收口 `try_move:392-395` 先 `total_moves+=1`、再 `stalemate_after(:548-563)` 判 `cfg0==1 && (mse>=70 || tm>=1000)`（`stalemate_after:553`），第 70/1000 步正确触发，无 off-by-one；ROUND_11 的 `validate_state:217-224 clamp(0,1000)/(0,10000)` 只钳上界不改阈值语义（详见 W-02）。终局拒走由 `move_legal:153` / `can_flip:421` 的 `stage!=Play→false` 保证。

### D6 交付物包管理（9 条：8 持续 + 1 跨域重复；本轮无 NEW）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D6-01 | 持续 | P2 | `rev64/tools/rebuild_rust_apk.sh:106-124` — 装机/对账硬编码 `10.0.182.152:5555`，从不 source device.env；`game_dev_pipeline.sh --device X` 只改 G5 的 DEV（↔ROUND_05-12）。`adb -s 10.0.182.152:5555 install -r` |
| D6-02 | 持续 | P2 | `rev64/tools/rust_all.sh:163` — so 对账基准取 `dist/phase_rs_rust.apk` 内 so 而非当前源码产物；APK 陈旧时匹配旧包即 PASS（↔ROUND_01-12）。 |
| D6-03 | 持续 | P2 | `src/jni.rs:264,283,484` + `src/log.rs:70,77` + `src/sfx.rs:65` — 硬编码 `/data/user/0/com.qwsaeda.junqirs/...` 路径 ×6（本轮按当前行号重定位；↔ROUND_02-12）。 |
| D6-04 | 持续 | P3 | `rev64/tools/device.env:10` vs `real_device.sh:18` — PKG_FORWARD 与硬编码 PKG 双份（↔ROUND_02-12）。 |
| D6-05 | 持续 | P3 | `rev64/forward/src_rs_rust/target/` — 构建产物落盘靠 .gitignore；审计需主动排除（↔ROUND_01-12）。 |
| D6-06 | 持续 | P3 | `Cargo.toml:16-20` — wgpu/jni 依赖仅 android target，桌面 cargo test 不链接 JNI，14 导出靠 nm 判据无测试覆盖（↔ROUND_03-12）。 |
| D6-07 | 持续 | P3 | `rev64/forward/audit/GATE_REPORT.md:2` — 生成时间固定，无「哪次 commit 生成」标记，交付台账与代码版本无法对账（↔ROUND_08-12）。 |
| D6-08 | 持续 | P3 | `dist/MANIFEST.md:2` — 生成日固定 2026-11-17，但 :22-23 哈希已由 sync 脚本回写（本轮实算现值 a0f841e8/1718ad7c），生成日期与内容版本脱节（↔ROUND_10-12）。 |
| D6-09 | D6←D2 | 重复 | build_phases STORE/spak_res 门禁缺口归 D2-N1/N2 主域，本域不再计。 |

> **本轮实算哈希核对（正面）**：`dist/phase_rs_rust.apk` 现值 md5 = `a0f841e8b609bf24eb2a0a0284fbda5e`、APK 内 so = `1718ad7cf98b12d1510f89730f4dba95`，与 MANIFEST.md:22-23 / INDEX_FORWARD.md:65 当前值一致（sync 脚本 G4 自动同步生效）。ROUND_12 D8-N1 的 git 漂移门禁（hash_baseline_consistency_check + pre-commit）本轮未作设备实测，不冒充实测。

### D7 翻译忠实度（8 条：7 持续 + 1 跨域重复；本轮无 NEW）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D7-01 | 持续 | P2 | `src/ui.rs:129-132,204-207` + `gametest.rs:151-167` — 30 字节默认布局仍 4 处硬编码（明暗两布局 + difficulty_select + restart）（↔ROUND_04-12）。`let lay:[u8;30]=[3,7,6,5,...]` |
| D7-02 | 持续 | P2 | `src/asset.rs:8-23` — MENU_TEXT_* 从 C 手抄无自动核对全量（↔ROUND_02-12）。 |
| D7-03 | 持续 | P2 | `src/render/coord.rs:6-11` — 自称对齐 C view_to_base，但 C 铺满 vs Rust letterbox（↔ROUND_03-12，待人工核定是否刻意）。 |
| D7-04 | 持续 | P2 | `gametest.rs:170` vs `jni.rs:363` — 明棋自测 cfg[4]=0 / 发货 cfg 全开；行为对齐判据与发货规则开关漂移（↔ROUND_04-12）。 |
| D7-05 | 持续 | P3 | `src/state.rs:16-18` — Rank::TOP 与 RANK_FLAG 同值别名(12)（↔ROUND_02-12）。 |
| D7-06 | 持续 | P3 | `src/evt.rs:208` — `Junqi.GameType%d` 格式串与 7 码/73 名域命名易混（↔ROUND_03-12）。 |
| D7-07 | 持续(观察) | P3 | `rev64/tools/ui_icon_pos_check.py:18-35` — F-16 已改为从 coord.rs 正则解析 ICON_CENTERS_720（本轮复核生效，↔已修，列观察不重复计真问题）。 |
| D7-08 | D7←D4 | 重复 | letterbox 背景取舍归 D4-01，本域仅登记。 |

### D8 git 卫生与规范（5 条：4 持续 + 1 跨域重复）— 持续项偏少如实标注

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D8-01 | 持续 | P3 | `git log 06101254` — 提交 message 自述「全流程 G0-G7 PASS」，但 FIX_QUEUE F-18/F-19 待修 + 本轮 NEW 7 条并存，「全 PASS」口径需并列标注待修（↔ROUND_03-12）。 |
| D8-02 | 持续 | P3 | `ROUND_01.md:249` — 父核验段 `CODE_STYLE 口径更新**` 双星号未闭合（↔ROUND_02-12 台账格式缺陷未修）。 |
| D8-03 | 持续 | P3 | `ROUND_02.md:25` vs `--status` 实跑 — 台账自称 113 候选，status 正则实计 114（↔ROUND_03-12）。 |
| D8-04 | 持续 | P3 | `rev64/forward/audit/pipeline/` — BRIEF_01~99 共 99 个同模板任务书 tracked，ROUND 仅 13 轮，生成型样板污染仓库（↔ROUND_06-12 D8-05）。 |
| D8-05 | D8←D3 | 重复 | 文档 PENDING / 追溯矩阵漂移归 D3 主域，本域仅登记。 |

### D9 正向业务对齐（13 条：1 NEW + 11 持续 + 1 跨域重复）— 本轮重点：终局后 undo 可达性

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D9-N1 | NEW | P2（待人工核定） | `src/jni.rs:957-1003` — **终局（stage=Over）下 ↩ 悔棋可达，无 stage 守卫**：Game 屏先判「再来一局」(:961，有 `over` 守卫)与复盘区(:967)后，☰ 命中(:987)与 ↩ 命中(:994-1002)对 `stage` 无判断；此时 `undo_with_rp` 恢复 undo 栈里的 Play 快照，把已判胜/和的对局"反终局"回对局中。undo 栈终局时未清空（restart :962 才清）。SPEC §10.2(:289) 终局唯一出口是「再来一局→restart」，无 undo 迁移行；与 :961 的 `over` 守卫口径不一致。属"跨终局 undo 栈残留"的具体路径。`} else if in_icon(...ICON_CENTERS_720[1]) { let ok = with_game(\|g\| g.ui.undo_with_rp(&mut g.state)...); }`（无 over 守卫） |
| D9-01 | 持续 | P2 | `src/jni.rs:952-964` — 终局 overlay 上方 y 820..990 整段可点触发 Replay，但绘制仅横幅与「再来一局」——隐形命中区（↔ROUND_01-12）。 |
| D9-02 | 持续 | P2 | `src/jni.rs:860-874` + `ui.rs:56` — Volume 控件只改 u.volume 状态并 setprop，无 AudioManager 路由（↔ROUND_02-12；KNOWN D9-02 勿重复计为新问题）。 |
| D9-03 | 持续 | P2 | `src/asset.rs:564-569` — Stats Info 框画面无内容，统计数字仅 setprop（↔ROUND_02-12）。 |
| D9-04 | 持续 | P2 | `src/asset.rs:454-479` vs `ui.rs:494-503` — ☰ row1 图标顶部 13px 画了点不到（↔ROUND_03-12）。 |
| D9-05 | 持续 | P3 | `src/jni.rs:750` — NewGame `_ => unreachable!()` 兜底，越界按钮值 panic 崩 JNI 线程（↔ROUND_02-12）。 |
| D9-06 | 持续 | P3 | `src/jni.rs:875-877` — Replay 控制条注释「view×1.25」实为 720 基准（↔ROUND_02-12）。 |
| D9-07 | 持续 | P3 | `src/jni.rs:659` — 菜单空白返回 0 无显式防穿透守卫（↔ROUND_02-12）。 |
| D9-08 | 持续 | P3 | `src/jni.rs:827` — IngameMenu `Some(i)=>setprop("btn{i}")` 通配兜底吸收任意未来索引仅记录（↔ROUND_04-12）。 |
| D9-09 | 持续 | P3 | `src/jni.rs:154-156,605` — `save_live_state()` 每次 BACK 无条件覆盖（未确认 mode/cfg 也存），cancel_popup 回滚快照后 live_state 已污染（↔ROUND_07-12 D9-N6）。 |
| D9-10 | 持续 | P3 | `src/ui.rs:294` vs `:344` — `Rect::contains` 半开 `[x,x+w)` vs `*_btn_hit` 闭区间 `<=x1`，边界 1px 语义不一致（↔ROUND_03-12）。 |
| D9-11 | 持续 | P3 | `src/ui.rs:217-221` — `open_ingame_menu()` 定义零调用死函数（grep 实证无调用，↔ROUND_05-12）。 |
| D9-12 | D9←D4 | 重复 | 背景/按钮两套几何归 D4-01，本域仅登记。 |

> **本轮正面核验（表内不计）**：悔棋双栈数据流逐出口追踪——`ui.rs:169-176 push_undo_at` 同步 push `undo_stack`+`undo_rp_cursors`（64 上限两栈同步 remove）、`:184-190 undo_with_rp` 同步 pop 并返回 rp 游标、`jni.rs:783,998` 两处悔棋出口均 `cur_set(cur)+truncate_to(cur)` 双调；`save.rs:76-82 truncate_to` clamp+截 seq/is_flip/n+复位 cur；测试 `undo_replay_cursor_sync(:616-630)` 覆盖"撤销→截 0→再走只 1 步无重复"。**悔棋后复盘截断契约成立**，未发现双栈失配。跨重开 undo 残留亦由 `difficulty_select:124` / `restart:202` / `OnCreate:374` / `loadsave:274` 四处 `clear_undo` 覆盖（本轮 D9-N1 聚焦的是终局态残留，非重开）。

### D10 真机与设备侧（10 条：9 持续 + 1 跨域重复；本轮无 NEW）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D10-01 | 持续 | P2 | `rev64/tools/rust_all.sh:146` — 可达性 `timeout 5 adb shell echo ok` 单次探测，慢启动即 PENDING 跳过全部设备判据（↔ROUND_03-12）。 |
| D10-02 | 持续 | P2 | `rev64/tools/rust_all.sh:229,373` — 场景色数 ≥6（真机 ≥8）无原版基准（↔ROUND_03-12）。 |
| D10-03 | 持续 | P2 | `rev64/tools/rust_all.sh:236,239` — 出屏非黑比 >0.85 固定阈值，纯色可过（↔ROUND_03-12）。 |
| D10-04 | 持续 | P2 | `rev64/tools/rust_all.sh:326-333` — 「无 Fatal」只 grep 三模式，ANR/tombstone 其他签名漏检；logcat 全量入变量可能截断（↔ROUND_03-12）。 |
| D10-05 | 持续 | P2 | `rev64/tools/rust_all.sh:267-296` — 触摸序列用 `input tap` 注入非 sendevent；AGENTS 已固化「注入通≠手点通」，脚本未标注（↔ROUND_03-12）。 |
| D10-06 | 持续 | P2 | `rev64/tools/rust_all.sh:297` — 「重开后棋盘可交互」只读一次 getprop，无 wait_changed（↔ROUND_04-12）。 |
| D10-07 | 持续 | P2 | `rev64/tools/real_device.sh:90-116` / `rust_all.sh:384-385` — tombstone 判据比较文件名字符串，系统轮转覆写同名时漏检新崩溃（↔ROUND_02）。 |
| D10-08 | 持续 | P3 | `rev64/tools/rust_all.sh:319-321` — 切后台回前台先 setprop jq.gpu_state NONE 再 wait render_ok；脚本 :191-192 自承 SELinux 可锁死写不进，锁死时旧值令判据假绿（↔ROUND_05-12）。 |
| D10-09 | 持续 | P3 | `rev64/tools/game_dev_pipeline.sh:19` — 默认 `DEV=10.0.182.152:5555` 写死未 source device.env（↔ROUND_06-12）。 |
| D10-10 | D10←D6 | 重复 | rebuild 硬编码 IP 归 D6-01，本域不再计。 |

---

## 三、撤回误报 / 正面观察（W-01~W-03 单列，不计入 107）

| 编号 | 原怀疑 | 撤回/降级理由（打开当前文件核验后） |
|---|---|---|
| W-01 | `save.rs:551 validate_state(&mut st)` 丢弃返回值，疑脏档 `check_enums` 失败仍返回 `Some(st)` 通过校验（P2） | **降级 P3（已列 D1-04）**：`deserialize_state` 在构造 State 前已严格解析 turn/utils/mode/cfg（:509-515，越域 `?`/`return None`），构造出的 st 必过 `check_enums`；`validate_state` 的返回值丢弃在当前调用链不会让脏枚举蒙混。属"契约不自明"而非现成假绿，不升级。 |
| W-02 | `rules.rs:553` 和棋 70/1000 步边界疑 off-by-one；ROUND_11 的 mse/tm 上界钳疑引入新边界问题（P2） | **撤回**：通用收口 `try_move:392-395` 先 `total_moves+=1` 再 `stalemate_after(:395→:553)` 判 `>=70 || >=1000`，第 70/1000 步正确触发；`validate_state:217-224` 的 `clamp(0,1000)/(0,10000)` 只钳上界（远超阈值），不改阈值语义。无 off-by-one、无新边界。 |
| W-03 | `rebuild_rust_apk.sh:78-80` zipalign 回退分支 `-p 4` 参数歧义/rc 未查，疑压缩 .so 装机失败仍报成功（P2） | **撤回**：前半 `rm -f "$STORED" "$ALIGNED"`(:70) 清陈旧、:81 `[ -f "$ALIGNED" ]` 产物守卫、`set -o pipefail`(:73) 三道防线；两路 zipalign 都失败则无产物即 exit 1，无陈旧包复用假绿（同 ROUND_10 W-03）。注：本轮 D2-N1 针对的是**另一支** `build_phases.sh` 的 verify_one「只打印不判」，与此不同。 |

---

## 四、核验结论

| 分类 | 数量 | 说明 |
|---|---|---|
| **真问题（可复现定位 file:line）** | **94** | NEW 7 + 持续↔前轮 87；每条 file:line + ≤60 字证据；P0=0（静态审计，无设备实测），P1+ 标「待人工核定」。 |
| **跨域重复（归主域）** | **9** | 已用「↔主域」标注，不在真问题中重复计数。 |
| **↔已修·已知分叉·观察（不计真问题）** | **4** | D1-11（MUTF-8 注释）/ D2-12（android rc 修复）/ D7-07（ui_icon_pos 观察）/ D5-13（RRULE 已知分叉）。 |
| **撤回误报（单列，不计入 107）** | **3** | W-01~W-03，打开当前文件/代数核验后不成立或降级。 |
| **未开域** | **0** | 10 域全开；D8 候选偏少（5 条）如实标注，未编造。 |
| 候选条目合计 | 107（= 真问题 94 + 跨域重复 9 + 表内不计 4；W-01~W-03 另单列不计） | 达到「100 候选」目标，未硬凑。 |

**分级口径**：P0 = 0（本轮静态审计、当前编译/回归 PASS，无可精确指认的运行时崩溃/错位实例，按纪律不造 P0）。P1 = 0（本轮 NEW 均为 P2/P3，需人工核定或桌面复验，不冒充实测）。**NEW 7 条：P2×3（D5-N1 终局守卫不对称 / D2-N1 build_phases STORE 只打印 / D3-N1 SPEC 追溯矩阵全失效）+ P2×1（D9-N1 终局后 undo 可达）+ P3×3（D2-N2 / D3-N2 / D1-N1）**，均待人工核定/桌面单测复验。

### 本轮聚焦项结论（对应任务书 7 大重点）

| 任务书焦点 | 本轮结论 |
|---|---|
| **悔棋/复盘深度交互** | 悔棋双栈 `push_undo_at`/`undo_with_rp`/`truncate_to` 数据流逐出口核对**成立**（正面观察，无双栈失配）；跨重开 undo 由 4 处 clear_undo 覆盖。**NEW D9-N1**：终局 stage=Over 下 ↩ 命中无 stage 守卫，可 undo 回 Play，属"跨终局 undo 栈残留"路径（SPEC §10.2 终局无 undo 出口）。 |
| **游戏结束判定** | 和棋 70/1000 边界代数核对无 off-by-one（W-02 撤回）；ROUND_11 上界钳不改阈值语义。**NEW D5-N1**：on_draw/on_stalemate 双守卫、on_flag_capture 仅 stage 守卫、炸弹撞旗零守卫三函数不对称，脏档 stage=Play+winner 已决时可覆盖 winner。 |
| **音频生命周期** | sfx::play 7 处 JNI 调用 failure 均 clear 异常（无 pending 异常带出）；`sound_xml_names_covered` 14 WAV（12 junqi+2 ui，click 缺失用 pop）实存；OnDestroy `stop→release_all→DeleteGlobalRef` 顺序正确。**NEW D1-N1**：setDataSource/prepare/setVolume/start 四条失败分支不 release MediaPlayer，仅成功路径入池 → 失败播放器滞留到 GC，与 JNI-09 显式 release 目标矛盾。 |
| **JNI 字符串/异常全量扫描** | 14 导出逐入口核对：OnCreate（三处失败清异常）、jq_show_dialog（全清）、OnUpdate/OnEvent（清）、OnKey（清）均覆盖；`read_jstring_raw` 唯一调用点 OnEvent 后置清异常。**持续缺口 D1-10**：OnTouch getAction/getX/getY 无 clear 且 :632 早退必带异常出界（ROUND_08 已知未修）；MUTF-8 解码错配（D1-11）已核验 ASCII 不可达。无新增 JNI 异常缺口。 |
| **打包脚本健壮性** | rebuild_rust_apk.sh STORE/zipalign/签名 rc + 后置校验逐段生效（W-03 撤回）。**NEW D2-N1/D2-N2**：build_phases.sh verify_one 的 STORE compress_type 与 spak_res 条目数均"只打印不判"，压缩 .so/缺资源仍报构建成功，与 rebuild 脚本门禁口径不一。设备 IP 硬编码（D6-01）持续；路径含空格本轮实查所有变量路径无空格，不作为缺陷。 |
| **文档-代码规格对齐** | **NEW D3-N1**：SPEC §13 追溯矩阵 12 个测试锚点全部不存在（grep src/ 命中 0）；**NEW D3-N2**：§0 幻影 `cell.flags` 字段（Rust Cell 无此字段）。F-19（save 明棋范式头）/ SPEC §7/§8 漂移持续。 |
| **正向纯度** | 单一真值源不达标（30 字节布局 ×4、设备 IP 多源、/data/user/0 路径 ×6、MENU_TEXT_* 手抄、规模汇总静态值）持续；自证判据持续（cfgtest 恒真 / overtest 污染 / 60 局同源 / 追溯矩阵锚点全失效 NEW）。无新「拿 C 照搬当依据」规则结论。 |

### 正向开发纯度专项结论

- **单一真值源**：coord.rs 公共常量 + F-16（正面）；30 字节布局 ×4、设备 IP 三源、路径 ×6、SPEC 幻影字段/追溯矩阵未收敛；打包 STORE 门禁两脚本口径不一（D2-N1）是新增实例。
- **自证/假绿判据**：D3-N1（追溯矩阵锚点全失效）、D2-N1/N2（verify_one 只打印不判）、D5-03（cfgtest 恒真）、D5-04（overtest 污染）、D5-05（60 局同源）、D10-08（SELinux 属性锁死假绿）——多域扩散。
- **拿 C 照搬当依据**：D3-06（SPEC §8 描述 C 存档格式）持续；本轮终局守卫/悔棋/音频对照未发现新反汇编照搬结论（D5-N1 是守卫对称性缺口而非照搬错误）。
- **修后代码的再审计**：ROUND_12 的 7 项即时修（哈希门禁 / 编译 rc / Stats begin_popup / game60 单次 / G4 解耦 / 两注释）本轮逐条复核生效（D2-12 ↔、哈希实算一致）；但同一"门禁"方法在 build_phases.sh  uncovered 一层（D2-N1/N2）——延续"修一层后落到未覆盖脚本"的追踪方法。

---

## 五、FIX_QUEUE F-01~F-19 + 前 12 轮即时修（↔不重复计数，逐项当前文件核验）

| 项 | 当前文件实证 | 本轮状态 |
|---|---|---|
| F-01 text_rows 中心语义 | `asset.rs:344-357` `base_rect(vt, cx-dw*0.5, cy-dh*0.5, ...)` | ✅ 已修（↔不重复）|
| F-02 背景 cover / F-17 | `asset.rs:366-367` 背景铺满 + 按钮 vt（裁定设计决策撤回） | ✅ 已修/撤回 |
| F-03 主菜单假按钮 | `jni.rs:664-683` 4 范围外按钮弹【诚实边界对话框】 | ✅ 已修 |
| F-04 ☰btn6 软件信息 | `jni.rs:818-825` `jq_show_dialog("软件信息",...)` | ✅ 已修 |
| F-05 事件分发接线 | `jni.rs:531-565` OnEvent 名→73 表→7 码→EventCounter→sfx | ✅ 已修 |
| F-06 真机判据分流 | `rust_all.sh` DEV_REAL 无属性路线（设备离线 PENDING） | ✅ 已修（PENDING）|
| F-07 复盘 rp.cur 复位 | `jni.rs:171,924` `rp.cur_set(rp.count())` | ✅ 已修 |
| F-08 渲染线程竞态 | `wgpu_thread.rs:44-99` STARTING CAS + spawn 回滚 + COMMIT + 自持 global ref | ✅ 已修 |
| F-09 live_state 保存点 | `jni.rs:158-159,321,605,937,970,988` save_live_state 统一 | ✅ 已修（本轮 D9-N1 聚焦终局 undo 出口，断言不同）|
| F-10 困毙统计 | `gametest.rs:28-49` is_stalemate_terminal 真实判定 + 未收敛不计 | ✅ 已修 |
| F-11 ExitConfirm begin_popup | `jni.rs:610` `Game => begin_popup` | ✅ 已修 |
| F-12 OnCreate 重置 | `jni.rs:361-377` with_game 原子清 undo/rp/live_state | ✅ 已修 |
| F-13 WAV 并发 | 主线程串行实证，观察不改行为 | ✅ 观察项 |
| F-14 音效持久化 | 队列项，本轮静态未复核到载体 | 待修（队列）|
| F-15 sfx_for_code 交叉门禁 | `evt.rs:298-301` 单测码/名全等交叉断言（工具门禁未挂 rust_all） | 部分修 |
| F-16 ui_icon_pos 第三份 TRUTH_720 | `ui_icon_pos_check.py:18-35` 从 coord.rs 正则解析（本轮复核生效） | ✅ 已修 |
| F-17 背景两套几何 | 裁定设计决策撤回 | 撤回 |
| F-18 N_REPLAY=512 < 1000 步 | `save.rs:16 N_REPLAY=512` 仍在（本轮复核） | 待修（需兼容评估）|
| F-19 save 模块头明棋范式陈旧 | `save.rs:4,95,130` 仍在（本轮复核；D3-N2 的 §0 flags 为不同文件/字段断言） | 待修（文档债务）|
| ROUND_12 即时修 7 条（哈希门禁 / 编译 rc / Stats begin_popup / game60 单次 / G4 sync 解耦 / D3N1 / D10N1 注释）| `hash_baseline_consistency_check.py` + pre-commit、`rust_all.sh:71-77`、`jni.rs:811/942`、`game60_offline_check.py:37`、`game_dev_pipeline.sh:96-99`、`state.rs:167`、`jni.rs:924` —— 本轮逐条打开当前文件复核均生效 | ✅ 已修（↔不重复；同方法在 build_phases.sh 未覆盖见 D2-N1/N2）|

---

## 六、Top P2 明细（本轮无 P0/P1，列 4 条 NEW P2 + 3 条 NEW P3 供下轮修复输入）

| 序 | 编号 | 文件:行 | 问题 | 修复建议（待人工核定） |
|---|---|---|---|---|
| 1 | D5-N1 | `rules.rs:568-585,327-331` + `save.rs:511-512` | 终局守卫三函数不对称（on_draw/on_stalemate 双守卫、on_flag_capture 仅 stage、炸弹撞旗零守卫），脏档 stage=Play+winner 已决时扛旗/炸旗覆盖已决 winner | 抽 `fn terminal_guard(st:&State)->bool { st.stage==Play && matches!(st.winner,None) }`，三处终局入口统一先过该守卫；或 `deserialize_state:511-512` 增 stage/winner 交叉校验（Over 必配非 None、Play 必配 None）。`on_flag_capture` 被守卫拒时 :338 的 `if stage==Over` 不会进，需保证返回 Ev::Flag 但棋盘不变时不误导——建议返回 `Err`/noop 并加脏档单测。 |
| 2 | D2-N1 | `build_phases.sh:188-195` | verify_one 只打印 `.so` compress_type 不判，压缩 .so/.arsc 的 phase0-3 APK 仍报构建成功（对照 rebuild_rust_apk.sh:82-85 BAD_STORE 门禁） | 把 python 片段改为收集 `bad=[n for n in sos if z.getinfo(n).compress_type!=0]`，非空即 `sys.exit(1)`；并在 shell 侧对该 python 输出查 rc，`|| return 1`。增 arsc STORE 校验（`unzip -v | grep arsc | awk '$2!="Stored"'`）。零设备依赖可复现。 |
| 3 | D3-N1 | `docs_rs/SPEC_HUMAN_PLAY.md:328-341` | §13 追溯矩阵 12 个测试锚点全部不存在（grep src/ 命中 0），"规格↔测试"自证 | 把矩阵锚点改为实际测试名（`score_table`/`pick_greedy_eat`/`sjg_domain_check`/`replay_rewind_mingqi`/`ev_name_mapping`/`flag_capture_win` 等），模块前缀同步校正（undo roundtrip 在 save.rs 非 state.rs）；或加脚本 `spec_trace_check.py` 从 SPEC §13 解析锚点并对 `src/` grep，缺失即 FAIL，挂 G1/G2 防再次漂移。 |
| 4 | D9-N1 | `src/jni.rs:987,994-1002` | 终局 stage=Over 下 ☰/↩ 命中无 stage 守卫，↩ 可 undo 回 Play 快照"反终局"（SPEC §10.2 终局无 undo 出口） | 在 Game 屏 ☰/↩ 两个命中分支加 `over` 守卫（`if over { 只能走 restart/复盘 }`），或在 `undo_with_rp` 入口拒 `stage==Over`； SPEC §10.2 明确终局态出口集合。加 flow_test 断言"Over 态点 ↩ 不改变 stage"。 |
| 5 | D2-N2 | `build_phases.sh:183-186` | spak_res 条目数只打印不判，缺资源仍报成功 | `nspak` 与 `refs_n60` 不等即 `return 1`（与 inject_spak_res:107 同判据），并 `echo` 改到断言后。 |
| 6 | D3-N2 | `docs_rs/SPEC_HUMAN_PLAY.md:17` | §0 幻影 `cell.flags` 字段（Rust Cell 无该字段，序列化亦无） | 删除 §0 表的 `cell.flags` 行或在表下注明「Rust 实现无 flags 字段（可由 rank 派生，C 兼容字段省略）」；与 F-19 save 注释族一并批处理。 |
| 7 | D1-N1 | `src/sfx.rs:70-92` | 4 条失败路径不 release MediaPlayer，滞留到 GC，违背 JNI-09 显式 release 目标 | 抽 `cleanup(je,&mp,clear)` helper，四条 `return Ok(false)` 前先 `call_method(&mp,"release","()V",&[])` + clear；或把 `mp` 立即入池（成功/失败都入池，release_all 统一清），失败分支从池中移除前 release。加「失败路径×N 后 native MediaPlayer 数不累积」诊断（非设备可观察则降级 P3 观察）。 |

> 修复优先级：先 #1/#2/#3（终局守卫 / 打包门禁 / 追溯矩阵，纯逻辑+脚本可复现，决定判据与终局可信度），再 #4（终局 undo，纯逻辑可桌面 flow_test 回归），最后 #5~#7（打印不判 / 文档幻影 / 音频失败路径，P3 可并入批处理）。#1 与 #4 同属"终局态不变量"主题，建议合并一次改完并补脏档/终局 flow_test。

---

## 七、方法论沉淀（本轮相对 ROUND_12 的改进）

1. **终局守卫的横向对称性核验**：不满足于"on_draw 有双守卫"，而是把三个终局入口（on_draw / on_stalemate / on_flag_capture）+ 炸弹内联分支逐函数比对 stage/winner 守卫，并追到 `deserialize_state` 的 stage/winner 独立解析证明脏档可达——"一个入口有守卫"≠"整族有守卫"。
2. **状态机出口的"终局态"维度**：前 12 轮穷举了 Replay/Stats/☰ 出口，本轮换"终局态下哪些输入仍可达"的视角，定位到 ↩ 命中无 over 守卫（D9-N1）——同一屏态在不同 stage 下的输入可达性不同，是前轮"屏态×触摸×绘制"三维交叉未覆盖的 stage 维度。
3. **判据脚本的"打印 vs 判定"二分**：ROUND_12 用"门禁对照法"抓 rust_all vs rebuild 的 rc 缺口，本轮把同一方法应用到 `build_phases.sh` 的 verify_one——发现 STORE compress_type / spak_res 条目数都只 `print` 不 `return 1`，"打印了问题"≠"阻断了问题"。
4. **文档追溯矩阵的存在性实证**：SPEC §13 列了 12 个测试锚点，不采信"矩阵已建立"，逐名 `grep -rn` 于 `src/`（命中 0）并对实际测试名（`score_table` vs `test_score_table`）——"矩阵有行"≠"锚点存在"，文档自证的另一种形态。
5. **音频失败路径的资源生命周期**：前轮覆盖 sfx 的异常清理（ROUND_05 D1-01）/ 并发（F-13）/ 持久化（F-14），本轮沿"失败分支"看资源释放，抓到 4 条 return false 路径不 release MediaPlayer（D1-N1）——成功路径正确不代表失败路径无泄漏。
6. **诚实撤回不凑数**：W-01（validate_state 返回值丢弃）/ W-02（70·1000 边界 off-by-one）/ W-03（rebuild zipalign 回退）三条初疑经打开当前文件/代数/脚本流程核验后降级或撤回，不把已防住/正确实现当缺陷计数——延续 ROUND_04+ 的撤回纪律。
7. **诚实 NEW 数量**：前 12 轮累计 ~87 持续项，本轮可复现的新问题仅 7 条（P2×4 / P3×3），如实标注而不编造；107 候选主要由持续项 + 跨域重复构成，符合"挖不到如实标注，绝不编造凑数"的纪律。

---

## 父会话核验结论（待填）

> 本段由父会话在逐条打开当前文件核验后填写（本子代理不预写结论）。

---

## 父会话核验结论（2026-11-24）

逐条打开当前文件核验，7 条 NEW：4 条 P2 修 + 3 条 P3 修。

| 编号 | 发现 | 核验 | 处理 |
|---|---|---|---|
| D5-N1 (P2) | 终局守卫三函数不对称：on_draw/on_stalemate 双守卫，on_flag_capture 仅 stage，炸弹撞旗零守卫→脏档 winner 被覆盖 | ✅ 坐实 | 已修：on_flag_capture 补 winner 守卫，炸弹撞旗分支补 stage+winner 双守卫（对齐三函数）|
| D9-N1 (P2) | 终局 stage=Over 下 ↩ 命中无守卫，undo_restore 恢复 Play「反终局」 | ✅ 坐实 | 已修：根因在 ui::undo_with_rp 加 stage==Over 守卫（覆盖 jni 两入口/ui::undo/fuzztest 全部调用点）；jni.rs:788 入口另加显式终局判断；flow_test 加明暗两模式「终局undo被拒」断言 |
| D2-N1 (P2) | build_phases verify_one 只打印 .so compress_type 不判，压缩 .so 仍报成功 | ✅ 坐实 | 已修：捕获 bad_store 列表，非空即 FAIL（对照 rebuild BAD_STORE 门禁）；--verify-only 实测 4 phase PASS |
| D3-N1 (P2) | SPEC §13 追溯矩阵 12 个测试锚点 grep src/ 全 0 命中（自证假绿） | ✅ 坐实 | 已修：12 个锚点全改为真实测试函数名（38 个），逐个 grep 复核全命中 |
| D2-N2 (P3) | spak_res 条目数只打印不判 + 注释过期（写60/61 实测65） | ✅ 坐实 | 已修：nspak < refs 清单数即 FAIL，注释更新为实测值 |
| D3-N2 (P3) | SPEC §0 cell.flags 幻影字段（Rust 无） | 核验 | 已修：SPEC 加注说明 C 历史冗余字段、Rust 省略为合理设计非缺失 |
| D1-N1 (P3) | sfx 失败路径 MediaPlayer 不 release（泄漏） | ✅ 坐实 | 已修：with_local_frame 内加 fail 闭包，setDataSource/prepare/setVolume/start 失败均先 release mp 再返回 |

**核验后计数修正**：真问题 94 中 7 条即时修，余 87 待修/队列（多为持续项）；撤回 3 条成立（终局 undo 双栈截断/和棋边界/哈希实算）。

**回归**：全流程 G0-G7 全 PASS；clippy 0 警 + android 0 警 + cargo test 121/6/1/8 全绿 + flow_test 含两模式「终局undo被拒」断言 PASS + build_phases --verify-only PASS。
