# 对抗审计 ROUND 11 — 正向 Rust 源码 / 正向工具 / 正向文档 / 交付清单

> 审计对象：`rev64/forward/src_rs_rust/`（com.qwsaeda.junqirs）+ `rev64/tools/` 正向工具 + `rev64/forward/docs_rs/` + `dist/MANIFEST.md`。C 源码 `src_rs/` 与逆向资料仅作事实源参考，独立视角，不偏向开发方。
> 纪律：AUDIT_CHECKLIST.md E（不硬凑 / 可复现定位 / 撤回计入 / 跨域重复归主域 / P0 只给精确实测 / FIX_QUEUE F-01~F-19 与已修项标「↔」不重复计真问题 / 不重复前 10 轮已记项）。
> 日期：2026-11-24。方法：**打开当前文件核实行号**（HEAD=`06d1ba102878d24343f559809223c3eb2cae7d9f`，ROUND_10 闭环提交；工作区 `git status` 全程 clean，无 HEAD 漂移、无并行源码改动，**无 W 类中间态**）+ 全量通读本轮重点域（rules.rs 全 838 行 / state.rs 全 236 行 / save.rs 全 622 行 / evt.rs 全 303 行 / game_dev_pipeline.sh 全 187 行 / rust_all.sh 全 405 行 / sync_rust_hash_baseline.py 全 73 行 / asset.rs build_scene / jni.rs read_jstring_raw + OnEvent + 钩子段）+ 对照 SPEC_HUMAN_PLAY §3-§5/§7/§8/§11 + **实算 dist/APK/so 三方哈希** + FIX_QUEUE/ROUND_01~10 逐项去重；**未做设备实测**。
> **本轮重点（前 10 轮未覆盖区，换视角）**：① 纯函数属性不变量（try_move/flip 子数守恒 / turn 轮转 / 终局拒走；deep clone/restore 完整性）② 数值边界（mse/tm 溢出 / 70·1000 和棋边界；N_REPLAY 截断=F-18 已知不重复）③ 字符串/编码（73 名↔sfx 逐名；JQRS1 分隔符转义；read_jstring_raw 编码边界）④ 资源/内存（Screen×Stage 纹理覆盖；WAV 并发=F-13 已知；GL 资源释放）⑤ 判据自身盲区（gate rc 吞码/恒真/假绿残留；sync 正则 rebuild 后失配）⑥ 文档-代码一致性（SPEC/GUIDELINE vs Rust；F-19 已知不重复）⑦ 正向纯度。

---

## 一、域划分表

| 域 | 覆盖对象 | 列出候选 | 真问题(NEW) | 真问题(持续↔前轮) | 跨域重复 | 表内不计(已知分叉/观察) | 撤回(单列) | 未开域 |
|---|---|---|---|---|---|---|---|---|
| D1 代码质量 | rules/state/save 不变量 / 编码边界 / 生命周期 | 12 | 2 | 9 | 1 | 0 | 0 | 否 |
| D2 工具链门禁 | game_dev_pipeline / rust_all / sync_hash / audit_pipeline | 12 | 1 | 10 | 1 | 0 | 0 | 否 |
| D3 文档一致性 | save 注释族 / SPEC / 规模汇总 / docs_rs | 11 | 1 | 9 | 1 | 0 | 0 | 否 |
| D4 渲染 GL | coord / asset build_scene / gpu 纹理预热 / wgpu_thread | 10 | 0 | 9 | 1 | 0 | 2(W-01/W-02) | 否 |
| D5 事件规则正确性 | rules 结算 / evt 链 / save 序列化 / gametest | 13 | 1 | 11 | 1 | 2(已知分叉) | 0 | 否 |
| D6 交付物包管理 | rebuild / MANIFEST 哈希 / so 对账 / 报告落盘 | 9 | 0 | 8 | 1 | 0 | 0 | 否 |
| D7 翻译忠实度 | 单一真值源 / C 手抄 / 命名 | 8 | 0 | 7 | 1 | 0 | 0 | 否 |
| D8 git 卫生与规范 | 状态 / 提交 / 台账 | 5 | 0 | 4 | 1 | 0 | 0 | 否（候选偏少如实标注）|
| D9 正向业务对齐 | 屏态×触摸×绘制 / 钩子 / 假按钮 | 12 | 0 | 11 | 1 | 0 | 0 | 否 |
| D10 真机与设备侧 | 属性判据 / tap / 崩溃签名 / tombstone | 10 | 0 | 9 | 1 | 0 | 0 | 否 |
| **合计** | | **102** | **5** | **87** | **10** | **2**(表内) | **2**(单列 W) | **0** |

> **四类计数口径**：**真问题 92**（NEW 5 + 持续↔前轮 87，每条 file:line + ≤60 字证据；P0 只给精确实测，本轮静态审计+实算哈希无设备实测不造 P0，P1+ 标「待人工核定」）/ **跨域重复 10**（归主域，不重复计入真问题）/ **表内不计 2**（D5 已知 RRULE 分叉，2 行 `| — |` 不计入候选数）/ **撤回误报 2**（W-01~W-02 单列，不计入 102）/ **未开域 0**。目标 100 候选，实列 102（= 真问题 92 + 跨域重复 10），**未硬凑**——前 10 轮已穷尽表层判据/状态机/钩子/存档净化/哈希基准，本轮 NEW 仅 5 条且全部落在未覆盖的「编码边界/不变量死码/数值上界/注释幻影字段/同步脚本假绿」面。
> FIX_QUEUE F-01~F-19 + 前 10 轮即时修项：本轮逐项打开当前文件确认均已落地/裁定/转队列，标「↔已修/↔队列」不重复计真问题（§五逐项归档）。其中 F-18（N_REPLAY=512）/ F-19（save 明棋范式模块头）本轮复核仍在（F-19 的 save.rs:4/95/129 三处不含本轮 NEW 的 :97 幻影字段断言）。

---

## 二、逐域候选清单

### D1 代码质量（12 条：2 NEW + 9 持续 + 1 重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D1-N1 | NEW | P3 | `src/jni.rs:66-68` — **read_jstring_raw 编码边界错配**：`GetStringUTFChars` 返回 Java **Modified UTF-8**（NUL=0xC0 0x80、补充字符=代理对 6 字节），却用 `CStr::from_ptr(c).to_string_lossy()` 按标准 UTF-8 解码 → MUTF-8 NUL/代理对解成 U+FFFD 替换符，跨 JNI 字符串边界语义失真。当前 73 事件名全 ASCII 故潜伏；若 Java 传含非 ASCII 的 name/value 即错。`let c = unsafe { get(env,obj,null_mut()) }; ...CStr::from_ptr(c).to_string_lossy()` |
| D1-N2 | NEW | P3 | `src/rules.rs:300-302` + `:163-167,191,292` — **MoveError::IllegalTurn 不可达死码**：try_move:292 先经 `move_legal(...,Some(st.turn))`，其 :164 对非法 turn 直接 `return false` → :293 已返 `IllegalMove`；且 :191 拒 src.side==UNKNOWN。故 :300 `!side_valid(me)` 恒假，Error enum 三变体有一变体永不构造，误导按错误类型分流的消费点。`if !side_valid(me) { return Err(MoveError::IllegalTurn); }` |
| D1-03 | 持续 | P2 | `src/jni.rs:633-634,643` — ×1.25 造 900 系再 ×0.8 还原的数学 no-op（↔ROUND_01-10 D1-01）。`let x = bx720*1.25; ... let (bx,by)=(x*0.8,y*0.8)` |
| D1-04 | 持续 | P2 | `src/state.rs:164` — `pieces_left` 自承「无增量递减」，开局 [25,25] 后不更新（↔ROUND_01-10；本轮 :164 复核仍在）。`无增量递减——对齐 C 已删 refresh 口径` |
| D1-05 | 持续 | P2 | `src/ai.rs:10-18` vs `src/state.rs:144-152` — 两套 rank 归一化（rank_norm 不侧辨 vs rank_of 侧辨），脏蓝 rank 13-24 处理不同（↔ROUND_01-10）。`else if v>12 { v-0xc }` |
| D1-06 | 持续 | P3 | `src/save.rs:542` — `validate_state(&mut st);` 返回值丢弃，cells 净化在前置循环已做但契约不自明（↔ROUND_01-10）。`validate_state(&mut st); Some(st)` |
| D1-07 | 持续 | P3 | `src/log.rs:141-142` — 连续两行重复 `#[cfg(target_os="android")]`（↔ROUND_01-10 D1-09）。 |
| D1-08 | 持续 | P3 | `src/log.rs:70` — setprop 每次 `File::create` 覆盖写单键探针，渲染线程每帧/每触屏磁盘 I/O（↔ROUND_03-10）。`File::create("/data/user/0/.../jq_native_probe")` |
| D1-09 | 持续 | P3 | `src/state.rs:170,172` — `wgpu_init_done`/`wgpu_log_done` 只写不读死字段（↔ROUND_02-10；本轮 :170/:172 复核仍在）。 |
| D1-10 | 持续 | P2 | `src/canvas.rs:1-90` / `src/gles.rs:1-36` + `render/mod.rs:1` — 两整模块死代码 + `#![allow(dead_code)]` 全局吞告警（↔ROUND_01-10）。 |
| D1-11 | 持续 | P3 | `src/ui.rs:142-149` — `newgame_confirm` 定义零调用死函数，且不重建布局（若接上开空/旧盘）（↔ROUND_02-10）。 |
| D1-12 | D1→D5 | 重复 | rank_norm 消费点（ai_score）归 D5 主域，本域不再计。 |

### D2 工具链门禁（12 条：1 NEW + 10 持续 + 1 重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D2-N1 | NEW | **P1** | `rev64/tools/sync_rust_hash_baseline.py:54-66` — **sync 正则失配静默当「已最新」假绿**：4 处 `re.sub` 无一命中时 `changed=[]`，仍 `print("已最新（幂等无改动）"); return 0`，无「每处必须命中」断言。触发条件真实：INDEX 正则前缀硬编码字面量 `（27MB，md5 \``（:61），APK 体积增长/文档改数字即失配；MANIFEST 正则绑定 `md5 = **<32hex>**`，若哈希改写成全值无星号/省略号字符变更即失配。失配时基准陈旧但 G4 `gate_G4:99` 收 rc=0 → 报 PASS，**ROUND_10 D6-N1 根治被架空**（本轮实算基准当前新鲜 23a8e943/31476cbb，故属潜伏假绿而非现行错值）。`s = re.sub(...); if s != orig: ...; print("已最新（幂等无改动）"); return 0` |
| D2-02 | 持续 | P2 | `rev64/tools/game_dev_pipeline.sh:14` — `set -uo pipefail` 无 `-e`，靠手工判据，新增调用漏判即静默降级（↔ROUND_06-10）。 |
| D2-03 | 持续 | P2 | `rev64/tools/rust_all.sh:12` — 同上无 `-e`（↔ROUND_01-10）。 |
| D2-04 | 持续 | P2 | `rev64/tools/rust_all.sh:74` — 14 符号判据只 `grep -cE 'Java_com_qwsaeda_App_'` 计数，改名保前缀仍 PASS（↔ROUND_01-10）。 |
| D2-05 | 持续 | P2 | `rev64/tools/real_device.sh:22` — `--dev` 后无值校验，`DEV=$2` 可置空→`adb -s ""`（↔ROUND_02-10）。 |
| D2-06 | 持续 | P2 | `rev64/tools/real_device.sh:94` — FAIL 分支顶层 `return 1 2>/dev/null`（非函数内），吞错不终止（↔ROUND_02-10）。 |
| D2-07 | 持续 | P2 | `rev64/tools/ui_color_check.py:40,52` — `failed=check_menu_icons()` 与配色失败共用计数器，统计失真（↔ROUND_01-10）。 |
| D2-08 | 持续 | P2 | `rev64/tools/adversarial_audit_pipeline.sh:73-81` — `--verify` 只查「域/撤回/P0」三锚点，不校验候选数/四类计数/file:line；含三词的空壳文件即 PASS（本轮打开当前文件复核仍在，↔ROUND_02-10）。`for anchor in "域" "撤回" "P0"` |
| D2-09 | 持续 | P3 | `rev64/tools/rust_all.sh:113-116` — ui_offline_check 失败（RC≠0）置 fail=1 后仍继续跑读同批陈旧 PNG 的 ui_color_check，级联假判据（↔ROUND_04-10）。 |
| D2-10 | 持续 | P3 | `rev64/tools/game_dev_pipeline.sh:139` — GATE_REPORT 阶段定义写 G3 含「ui_icon_pos(自洽)」，但 `gate_G3`（:77-93）无独立 ui_icon_pos 调用（仅 ui_color_check 间接消费），改配色判据即名不副实（↔ROUND_06 D2-07）。`ui_icon_pos(自洽) + geometry_const` |
| D2-11 | 持续 | P3 | `rev64/tools/ui_offline_check.py:6` — 注释「[4c]」实为 [4d]（↔ROUND_01-10）。 |
| D2-12 | D2→D6 | 重复 | rebuild 硬编码 IP / 不 source device.env 归 D6-01，本域仅登记。 |

### D3 文档一致性（11 条：1 NEW + 9 持续 + 1 重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D3-N1 | NEW | P3 | `src/save.rs:97` vs `src/state.rs:156-173` — **rewind 契约注释含幻影字段 `stale`**：注释「④ pieces_left/mines_cleared/stale 归零」，但 Rust `State` 无 `stale` 字段（仅 cells/turn/stage/winner/mse/tm/mines_cleared/pieces_left/mode/cfg/wgpu_*），rewind_to:119-120 实际也只归零 pieces_left/mines_cleared。读者据注释会去找不存在的字段/归零逻辑。注：与 F-19（:4/95/129 明棋范式）同文件但**断言对象不同**（幻影字段 vs 范式口径），独立计。`/// ④ pieces_left/mines_cleared/stale 归零（重放链自计数…）` |
| D3-02 | 持续(↔F-19) | P3 | `src/save.rs:4,95,129` — 模块头「复盘=明棋范式(强制全 revealed=1)」/rewind 契约②「重放前全翻开」/flip 步注释「明棋范式下已全翻开→flip 失败属既定边界」，三处均与 :122-124 已删强制翻开的 F2 实现相反（ROUND_09 D3-N1 → FIX_QUEUE F-19，本轮复核仍在）。`//! 规格 §7：复盘 = 明棋范式（重建强制全 revealed=1）` |
| D3-03 | 持续 | P2 | `src/render/mod.rs:4-10` — 自述「lazy Option 骨架不执行 wgpu / 真机 PENDING」与 gpu.rs 完整 render pass 每帧执行相反（↔ROUND_02-10）。 |
| D3-04 | 持续 | P2 | `docs_rs/WGPU_RENDER_DESIGN.md:4,71-108` vs `:113-129` — 头部 PENDING/146 与 §9/§10 达成/新 IP 并存（↔ROUND_03-10）。 |
| D3-05 | 持续 | P2 | `docs_rs/RS_DELIVERY_CHECKLIST.md:6,42` — 「13 模块/2914 行/82 测试」过期（本轮实算源码 27 .rs / 8025 行；INDEX_FORWARD:71 自记 27/7562 亦与此漂移）（↔ROUND_02-10）。 |
| D3-06 | 持续 | P2 | `docs_rs/SPEC_HUMAN_PLAY.md:196-197` — SPEC 复盘语义（明棋范式/暗棋不可回放）与 F2 后实现相反（↔ROUND_08-10 D3-N1）。 |
| D3-07 | 持续 | P2 | `docs_rs/SPEC_HUMAN_PLAY.md:205,207` — SPEC §8 描述 C 存档格式（stale 缓存/stage 0..2）与 Rust `JQRS1` 自有格式不同源（↔ROUND_08-10 D3-N2）。注：本轮 D3-N1 的 `stale` 是 rewind 注释幻影字段，与此条「SPEC 描述 C 格式」断言层面不同。 |
| D3-08 | 持续 | P3 | `src/lib.rs:11-12` — 「渲染/JNI 壳后续再接」，实已实现编译（↔ROUND_01-10）。 |
| D3-09 | 持续 | P3 | `src/asset.rs:52,363` — 「当前 450×800」注释与真 surface 脱节（↔ROUND_03-10）。 |
| D3-10 | 持续 | P3 | `src/ui.rs:4` + `src/jni.rs:1066` — 模块头列 8 屏态 / JNI 尾注 9 屏态，与 `Screen` 10 变体不符（↔ROUND_03-10）。 |
| D3-11 | D3→D9 | 重复 | 状态机钩子/复盘出口归 D9 主域，本域仅登记。 |

### D4 渲染 GL（10 条：9 持续 + 1 重复；本轮无 NEW，2 条初疑撤回见 §三）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D4-01 | 持续 | P2 | `src/asset.rs:366-367` vs `:374-389` — 菜单背景铺满 vs 按钮 letterbox 两套几何（↔FIX_QUEUE F-02/F-17 裁定设计决策，仅记视觉风险）。`blit(...,0,0,w,h)` vs `base_rect(&vt,...)` |
| D4-02 | 持续 | P2 | `src/render/gpu.rs:159` — `/data/local/tmp/jq_wgpu_surface` 存在即切 window surface 直出屏（↔ROUND_01-10）。 |
| D4-03 | 持续 | P2 | `src/render/gpu.rs:519` — `tex_sizes.get(&q.tex)?` 任一纹理缺预热整帧丢弃（↔ROUND_03-10）。 |
| D4-04 | 持续 | P2 | `src/render/gpu.rs:269-274` — surface 模式存 `win` 无 `impl Drop` 释放（↔ROUND_02-10）。 |
| D4-05 | 持续 | P2 | `src/wgpu_thread.rs:195,208-212` — `cached_size` 首帧后永不刷新，旋屏/surface 重建仍用旧值（↔ROUND_02-10）。 |
| D4-06 | 持续 | P2 | `src/render/quad.rs:71-84` — GPU piece quad 丢弃 `_base` 兜底色，CPU/GPU 视觉分叉（↔ROUND_02-10）。 |
| D4-07 | 持续 | P3 | `src/render/geom.rs:110` vs `gpu.rs:426` — 清屏色蓝灰 vs 黑不一致（↔ROUND_01-10）。 |
| D4-08 | 持续 | P3 | `src/jni.rs:90-91` — `G_RENDER_W/H` 默认 900×1600 作兜底（↔ROUND_01-10）。 |
| D4-09 | 持续 | P3 | `src/render/coord.rs:58-61` — `ICON_DRAW_W/H=51/48` 与 `ICON_R=35` 两套尺寸无断言约束（↔ROUND_06-10）。 |
| D4-10 | D4←D1 | 重复 | ×1.25/×0.8 no-op 归 D1 主域，本域不另计。 |

> **本轮正面核验（表内不计）**：`gpu.rs:277-292` 预热 `ALL_TEX` 全变体，`quad.rs:131-150` 有「asset::Tex 每加变体必须同步 ALL_TEX」的编译期/文本门禁测试——任务书点名的「Screen×Stage 纹理缺覆盖」已有自洽判据，无 NEW（见 W-02 撤回）。

### D5 事件规则正确性（13 条：1 NEW + 11 持续 + 1 重复；另 2 条表内已知分叉不计）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D5-N1 | NEW | P3 | `src/save.rs:510-511` + `src/state.rs:161-162` + `src/rules.rs:391` — **mse/total_moves 无上界钳 + 溢出**：deserialize 用 `p(4)?/p(5)?` 仅解析 i32、无上界，validate_state:208-215 只钳 pieces_left/mines_cleared 负值；脏档置 total_moves≈i32::MAX → rules.rs:391 `total_moves += 1` 在 release 回绕为负，且 stalemate_after:550 `>=1000` 立即触发假和棋。与 D5-03「无下界钳」是不同面（上界/溢出）。`moves_since_eat: p(4)?, total_moves: p(5)?` |
| D5-02 | 持续 | P2 | `src/save.rs:21-40,105-139` — Replay 无 cfg 快照，rewind_to 还原 cells/turn/mode 但无 cfg；改开关后复盘用当前 cfg 重放（↔ROUND_04-10；本轮 :43-52 Replay 结构体复核无 cfg 字段）。`Replay 结构体无 cfg 字段` |
| D5-03 | 持续 | P3 | `src/save.rs:506,510-511` — cfg[0..4] 经 pu8 接受 0..255（引擎只判 ==1）；mse/tm `p(i)?` 无下界钳（↔ROUND_04-10；本轮 D5-N1 补上界/溢出面）。`moves_since_eat: p(4)?, total_moves: p(5)?` |
| D5-04 | 持续 | P2 | `src/jni.rs:196-205` — cfgtest clone probe 判据仍恒真：`writable=probe.cfg[4]==0`（设 0 后判 0）永 true，还原后 `probe.cfg==st.cfg` 永 true（ROUND_07 标注、ROUND_08/09/10 复核，污染已消除但恒真未修；本轮 :200-203 复核仍在）（↔ROUND_08/09/10 D5-04）。`let writable = probe.cfg[4] == 0; ... writable && probe.cfg == st.cfg` |
| D5-05 | 持续 | P2 | `src/jni.rs:306-313` — overtest 钩子直接置生产 `st.stage=Over/winner=Blue`（本轮复核 :306-313；单次不可逆污染仍在，`setprop jq.overtest 0`(:313) 去活属性无效——钩由文件触发）（↔ROUND_07/08/09/10）。 |
| D5-06 | 持续 | P2 | `src/jni.rs:328-339` — 「60 局完整对局」判据消费 `run_game_selftest` 自身输出（同源自证）（↔ROUND_02-10）。 |
| D5-07 | 持续 | P2 | `src/rules.rs:234,358` — `mines_cleared[me as usize]` 依赖 Side 判别值 0/1 作下标（无 `#[repr(u8)]`）（↔ROUND_01-10）。 |
| D5-08 | 持续 | P2 | `src/rules.rs:517-525` vs `:471-481` — `side_has_normal` 对 SIDE_UNKNOWN 无条件 true 不查 rank，与困毙扫描「仅排雷」结论相反（↔ROUND_02-10；SPEC §5.2 称"故意不同"）。 |
| D5-09 | 持续 | P2 | `src/rules.rs:424` vs `:471-481` — `can_flip` 要求 MODE_FLIP，side_stalemated 可翻扫描不看 mode（↔ROUND_02-10 / RRULE-003）。 |
| D5-10 | 持续 | P2 | `src/rules.rs:218-238` — 暗棋 cfg4 雷/旗门控读 `rank_of(dst)`（真实 rank），即便 `!dst.revealed` 仍按真 rank 决定攻击门槛 → 规则层透视未翻目标（本轮复核 :218-238 仍在，↔ROUND_08 D5-N1，待人工核定 C-faithful）。`let dr = rank_of(dst); if st.mode==MODE_FLIP && ...` |
| D5-11 | 持续 | P3 | `src/evt.rs:14-22,260-269` — EV_MINE(5) 名级=EV_MOVE 同名；`code_for_event_name("Junqi.Move")` 恒归 EV_MOVE，按名上报的挖雷永久计入 Move（本轮复核 :22/:262 仍在，↔ROUND_01-10）。 |
| D5-12 | 持续 | P3 | `src/save.rs:16 N_REPLAY=512` — 和棋上限 1000 步，复盘容量 512 → 长局后半程静默截断（↔FIX_QUEUE F-18，需兼容评估；本轮复核 :16 仍在）。 |
| D5-13 | D5←D1 | 重复 | rank_norm vs rank_of 双实现归 D1 主域，本域仅登记。 |
| — | D5 | 已知分叉(表内不计) | `rules.rs:313-329` 炸弹撞旗无 SIDE_VALID / `:476` 困毙仅排雷 / `:424` can_flip MODE_FLIP 门 —— RRULE-001/003 + F1 已裁定，按纪律不重复计真问题。 |

> **本轮正面核验（表内不计）**：逐段核对 `try_move`（:307-395）子数守恒（空移不变/吃子-1/炸弹同归-2/挖雷-1/送死-1）、turn 轮转（通用收口 :389-392 一次取反；吃旗 cfg3=0 分支 :346 显式取反后 :350 早退不双计；终局分支不取反）、终局拒走（move_legal:153 `stage!=Play→false`，flip:418 同理）——**未发现功能分叉**。`Replay::rewind_to` 的 failure 快照恢复（:134-137）与 `State::undo_restore` 整字段 clone（:201-207）复核完整；JQRS1 序列化 60 格全为数值字段（rank/side/revealed），`split('|')`=76 段 / `split(',')`=3 段恒定，**无分隔符转义问题**；73 名表↔sfx 逐名（evt.rs:243-256）与码/名 7 码交叉断言（:298-301）复核成立。

### D6 交付物包管理（9 条：8 持续 + 1 重复；本轮无 NEW）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D6-01 | 持续 | P2 | `rev64/tools/rebuild_rust_apk.sh:106-124` — 装机/对账硬编码 10.0.182.152，不 source device.env；`game_dev_pipeline.sh --device X` 只改 G5 的 DEV（本轮复核仍在，↔ROUND_05-10）。`adb -s 10.0.182.152:5555 install -r` |
| D6-02 | 持续 | P2 | `rev64/tools/rust_all.sh:163` — so 对账基准取 `dist/phase_rs_rust.apk` 内 so 而非当前源码产物；APK 陈旧时匹配旧包即 PASS（↔ROUND_01-10）。 |
| D6-03 | 持续 | P2 | `src/jni.rs:241,256,468` + `log.rs:70,77` + `sfx.rs:65` — 硬编码 `/data/user/0/com.qwsaeda.junqirs/...` ×6（↔ROUND_02-10）。 |
| D6-04 | 持续 | P3 | `rev64/tools/device.env:10` vs `real_device.sh:18` — PKG_FORWARD 与硬编码 PKG 双份（↔ROUND_02-10）。 |
| D6-05 | 持续 | P3 | `rev64/forward/src_rs_rust/target/` — 构建产物落盘靠 .gitignore；审计需主动排除（↔ROUND_01-10）。 |
| D6-06 | 持续 | P3 | `Cargo.toml:16-20` — wgpu/jni 仅 android target，桌面 cargo test 不链接 JNI，14 导出靠 nm 判据（↔ROUND_03-10）。 |
| D6-07 | 持续 | P3 | `rev64/forward/audit/GATE_REPORT.md:2` — 报告生成时间固定、无「哪次 commit 生成」标记，交付台账与代码版本无法对账（↔ROUND_08-10）。 |
| D6-08 | 持续 | P3 | `dist/MANIFEST.md:2` — 清单生成日固定 2026-11-17，但 :22-23 哈希已由 sync 脚本 2026-11-24 回写为 23a8e943/31476cbb（本轮实算一致），生成日期与内容版本脱节（↔ROUND_10 D6-N1 修后残留观察）。`# 生成: 2026-11-17` |
| D6-09 | D6←D2 | 重复 | rebuild IP 主域归 D6-01，本域不再计。 |

> **本轮实算哈希核对（正面）**：`dist/phase_rs_rust.apk` = `23a8e94316e51e436415ea14c84793b0`、APK 内 so = `31476cbb064d8d8575338dfc39a27509`、本地 target so = `31476cbb…`；与 MANIFEST.md:22-23 / INDEX_FORWARD.md:65-66 现值三处一致。ROUND_10 D6-N1 修复当前生效；本轮 D2-N1 针对的是「修复脚本自身失配时静默假绿」的潜伏面，非现行错值。

### D7 翻译忠实度（8 条：7 持续 + 1 重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D7-01 | 持续 | P2 | `src/ui.rs:129-132,204-207` + `gametest.rs:156-160,168-172` — 30 字节默认布局仍 4 处硬编码（明暗两布局 + difficulty_select + restart）（↔ROUND_04-10）。`let lay:[u8;30]=[3,7,6,5,...]` |
| D7-02 | 持续 | P2 | `src/asset.rs:8-23` — MENU_TEXT_* 从 C 手抄无自动核对全量（↔ROUND_02-10）。 |
| D7-03 | 持续 | P2 | `src/render/coord.rs:6-11` — 自称对齐 C view_to_base，但 C 铺满 vs Rust letterbox（↔ROUND_03-10，待人工核定是否刻意）。 |
| D7-04 | 持续 | P2 | `gametest.rs:175` vs `jni.rs:363` — 明棋自测 cfg[4]=0 / 发货 cfg 全开；行为对齐判据与发货规则开关漂移（↔ROUND_04-10）。 |
| D7-05 | 持续 | P3 | `src/state.rs:18` — Rank::TOP 与 RANK_FLAG 同值别名(12)（↔ROUND_02-10）。 |
| D7-06 | 持续 | P3 | `src/evt.rs:208` — `Junqi.GameType%d` 格式串与 7 码/73 名域命名易混（↔ROUND_03-10）。 |
| D7-07 | 持续(观察) | P3 | `rev64/tools/ui_icon_pos_check.py:18-35` — F-16 已改为从 coord.rs 正则解析 ICON_CENTERS_720（本轮复核生效，↔已修，列观察不重复计真问题）。 |
| D7-08 | D7←D4 | 重复 | letterbox 背景取舍归 D4-01，本域仅登记。 |

### D8 git 卫生与规范（5 条：4 持续 + 1 重复）— 候选偏少如实标注

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D8-01 | 持续 | P3 | `git log 06d1ba10` — 提交 message 自述「全流程 G0-G7 PASS」，但 FIX_QUEUE F-18/F-19 待修 + 本轮 NEW 5 条并存，「全 PASS」口径需并列标注待修（↔ROUND_03-10）。 |
| D8-02 | 持续 | P3 | `ROUND_01.md:249` — 父核验段 `CODE_STYLE 口径更新**` 双星号未闭合（↔ROUND_02-10 台账格式缺陷未修）。 |
| D8-03 | 持续 | P3 | `ROUND_02.md:25` vs `--status` 实跑 — 台账自称 113 候选，status 正则实计 114（↔ROUND_03-10）。 |
| D8-04 | 持续 | P3 | `rev64/forward/audit/pipeline/` 目录 — BRIEF_01~99 共 99 个同模板任务书 tracked，ROUND 仅 10 轮，生成型样板污染仓库（↔ROUND_06 D8-05）。 |
| D8-05 | D8←D3 | 重复 | 文档 PENDING 口径漂移归 D3-04，本域仅登记。 |

### D9 正向业务对齐（12 条：11 持续 + 1 重复；本轮无 NEW）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D9-02 | 持续 | P2 | `src/jni.rs:949-964` — 终局 overlay 上方 y 820..990 整段可点触发 Replay，但绘制仅横幅与「再来一局」——隐形命中区（↔ROUND_01-10）。 |
| D9-03 | 持续 | P2 | `src/jni.rs:860-866` + `ui.rs:56` — Volume 控件只改状态并 setprop，无 AudioManager 路由（↔ROUND_02-10）。 |
| D9-04 | 持续 | P2 | `src/asset.rs:564-569` — Stats Info 框画面无内容，数字仅 setprop（↔ROUND_02-10）。 |
| D9-05 | 持续 | P2 | `src/asset.rs:454-479` vs `ui.rs:494-503` — ☰ row1 图标顶部 13px 画了点不到（↔ROUND_03-10）。 |
| D9-06 | 持续 | P3 | `src/jni.rs:741` — NewGame `_ => unreachable!()` 兜底，越界按钮值 panic 崩 JNI 线程（↔ROUND_02-10）。 |
| D9-07 | 持续 | P3 | `src/jni.rs:875-877` — Replay 控制条注释「view×1.25」实为 720 基准（↔ROUND_02-10）。 |
| D9-08 | 持续 | P3 | `src/jni.rs:659` — 菜单空白返回 0 无显式防穿透守卫（↔ROUND_02-10）。 |
| D9-09 | 持续 | P3 | `src/jni.rs:816` — IngameMenu `Some(i)=>setprop("btn{i}")` 通配兜底吸收任意未来索引仅记录（↔ROUND_04-10）。 |
| D9-10 | 持续 | P3 | `src/jni.rs:154-156,596` — `save_live_state()` 每次 BACK 无条件覆盖（未确认 mode/cfg 也存），cancel_popup 回滚快照后 live_state 已污染（↔ROUND_07-10 D9-N6）。 |
| D9-11 | 持续 | P3 | `src/ui.rs:294` vs `:344` — `Rect::contains` 半开 `[x,x+w)` vs `*_btn_hit` 闭区间 `<=x1`，边界 1px 语义不一致（↔ROUND_03-10）。 |
| D9-12 | 持续 | P3 | `src/ui.rs:217-221` — `open_ingame_menu()` 定义但零调用死函数（↔ROUND_05-10）。 |
| D9-13 | D9←D4 | 重复 | 背景/按钮两套几何归 D4-01，本域仅登记。 |

> **本轮正面核验（表内不计）**：`jni.rs` 10 屏态 vs OnTouch match（:639-1065）全接线、无 `_ =>` 兜底（编译期强制）；ROUND_07 快照整族 + ROUND_09 钩子/读档出口修复（begin_popup×N / restore_live_and_reset_rp / 读档清 live_state+undo）本轮 :317-321/:601-606/:890/:914/:929/:958-979 逐条复核生效，不重复计。

### D10 真机与设备侧（10 条：9 持续 + 1 重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D10-01 | 持续 | P2 | `rev64/tools/rust_all.sh:146` — 可达性 `timeout 5 adb shell echo ok` 单次探测，慢启动即 PENDING 跳过全部设备判据（↔ROUND_03-10）。 |
| D10-02 | 持续 | P2 | `rev64/tools/rust_all.sh:229,373` — 场景色数 ≥6（真机 ≥8）无原版基准（↔ROUND_03-10）。 |
| D10-03 | 持续 | P2 | `rev64/tools/rust_all.sh:236,239` — 出屏非黑比 >0.85 固定阈值，纯色可过（↔ROUND_03-10）。 |
| D10-04 | 持续 | P2 | `rev64/tools/rust_all.sh:333` — 「无 Fatal」只 grep 三模式，ANR/tombstone 其他签名漏检；logcat 全量入变量可能截断（↔ROUND_03-10）。 |
| D10-05 | 持续 | P2 | `rev64/tools/rust_all.sh:267-296` — 触摸序列用 `input tap` 注入非 sendevent；AGENTS 已固化「注入通≠手点通」，脚本未标注（↔ROUND_03-10）。 |
| D10-06 | 持续 | P2 | `rev64/tools/rust_all.sh:297` — 「重开后棋盘可交互」只读一次 getprop，无 wait_changed（↔ROUND_04-10）。 |
| D10-07 | 持续 | P2 | `rev64/tools/real_device.sh:90-116` / `rust_all.sh:384-385` — tombstone 判据比较文件名字符串，系统轮转覆写同名时漏检新崩溃（↔ROUND_02）。 |
| D10-08 | 持续 | P3 | `rev64/tools/rust_all.sh:319-321` — 切后台回前台先 setprop jq.gpu_state NONE 再 wait render_ok；脚本 :191-192 自承 SELinux 可锁死写不进，锁死时旧值令判据假绿（↔ROUND_05-10）。 |
| D10-09 | 持续 | P3 | `rev64/tools/game_dev_pipeline.sh:19` — 默认 `DEV=10.0.182.152:5555` 写死未 source device.env（本轮复核 :19 仍在，↔ROUND_06-10）。 |
| D10-10 | D10←D6 | 重复 | rebuild 硬编码 IP 归 D6-01，本域不再计。 |

---

## 三、撤回误报 / 正面观察（W-01~W-02 单列，不计入 102）

| 编号 | 原怀疑 | 撤回/降级理由（打开当前文件核验后） |
|---|---|---|
| W-01 | `rules.rs:307-395 try_move` 吃子后子数不守恒（炸旗/挖雷分支疑 +/-2 错位，P2） | **撤回**：逐分支代数核对——空移 from→to 子数不变；炸弹同归双格清空 -2；吃旗 cfg3=1 攻子入位 -1；挖雷 -1；普通送死源清空 -1；同级互杀 -2。turn 收口仅通用段 :389-392 一次取反，吃旗 cfg3=0 分支 :346 取反后 :350 早退不双计，终局分支不取反。终局拒走由 move_legal:153 / can_flip:418 的 `stage!=Play→false` 保证。**守恒/轮转不变量成立**，无 NEW。 |
| W-02 | `asset.rs build_scene` 有 Screen×Stage 组合缺纹理/缺背景（某屏态静默降级，P2） | **撤回**：`gpu.rs:277-292` 对 `ALL_TEX` 全变体预热，`quad.rs:131-150` 有「Tex 每加变体必须同步 ALL_TEX」门禁测试（缺则 FAIL）；`build_scene:426-702` 对 10 个 Screen 变体逐一绘制（Menu 早退、Game/IngameMenu/Replay 显示棋子、其余弹窗叠加 BoardBg）。任务书点名的纹理覆盖已有自洽判据，**无 NEW**。 |

---

## 四、核验结论

| 分类 | 数量 | 说明 |
|---|---|---|
| **真问题（可复现定位 file:line）** | **92** | NEW 5 + 持续↔前轮 87；每条 file:line + ≤60 字证据；P0=0（静态审计+实算哈希，无设备实测），P1+ 标「待人工核定」。 |
| **跨域重复（归主域）** | **10** | 已用「↔主域」标注，不在真问题中重复计数。 |
| **表内不计（已知分叉/正面观察）** | **2** | D5 已知 RRULE 分叉一行（+ D5/D9 正面观察合并入表末注，共按 2 行计）。 |
| **撤回误报（单列，不计入 102）** | **2** | W-01~W-02，打开当前文件/代数/调用链核验后不成立。 |
| **未开域** | **0** | 10 域全开；D8 候选偏少（5 条）如实标注，未编造。 |
| 候选条目合计 | 102（= 真问题 92 + 跨域重复 10；表内 2 条与 W-01~W-02 另单列不计） | 达到「100 候选」目标，未硬凑。 |

**分级口径**：P0 = 0（无设备实测，无可精确指认的运行时崩溃/错位实例，按纪律不制造 P0）。P1 = 1（D2-N1 sync 假绿，判据可信度类，纯脚本可复现，待人工核定）。**NEW 5 条：P1×1（D2-N1）+ P3×4（D1-N1/N2、D3-N1、D5-N1）**，均待人工核定/桌面复验，不冒充实测。

### 本轮聚焦项结论（对应任务书 7 大重点）

| 任务书焦点 | 本轮结论 |
|---|---|
| **纯函数属性不变量** | 逐分支核对 `try_move`（子数守恒/turn 单次轮转/终局拒走）、`flip`（子数不变/定色+切 turn）、`Replay::rewind_to` 失败快照恢复、`State::undo_restore` 整字段 clone——**主体不变量成立**（W-01 撤回）。NEW 仅 D1-N2（`IllegalTurn` 不可达死码，P3 错误分类自洽面）。deep clone/restore 无字段遗漏（State 全字段在 clone 路径内）。 |
| **数值/边界** | mse/tm 上界缺失+溢出（D5-N1 NEW P3，与已知下界 D5-03 不同面）；70/1000 和棋边界（stalemate_after:550 `>=70 || >=1000`，通用收口先 +1 再判，无 off-by-one）。N_REPLAY=512 截断为 F-18 已知，不重复。 |
| **字符串/编码** | JQRS1 全数值字段，`split('|')`/`split(',')` 恒定分段，**无分隔符转义问题**（正面核验）；73 名↔sfx 逐名 + 7 码交叉断言成立；`read_jstring_raw` MUTF-8 解码错配（D1-N1 NEW P3，ASCII 事件名下潜伏）。 |
| **资源/内存** | ALL_TEX 预热+门禁测试覆盖全部 Tex，Screen 10 变体 build_scene 全覆盖（W-02 撤回）；WAV 并发为 F-13 主线程串行观察项不重复；gpu surface `win` 无 Drop（D4-04 持续）。 |
| **判据自身盲区** | **本轮最高价值 NEW D2-N1**：sync_rust_hash_baseline.py 正则失配静默当「已最新」→ ROUND_10 D6-N1 根治可被架空（P1）。G1-G7 逐 gate rc/诊断链复核，ROUND_05~10 修项仍生效；残留恒真（cfgtest D5-04）/污染（overtest D5-05）为前轮已记。 |
| **文档-代码一致性** | save.rs 注释族再现幻影字段 `stale`（D3-N1 NEW P3，与 F-19 明棋范式断言不同）；F-19/GATE_REPORT 阶段定义漂移等持续。SPEC §8 描述 C 格式（D3-07）持续。 |
| **正向纯度** | 单一真值源不达标（30 字节布局 ×4、设备 IP 多源、/data/user/0 路径 ×6、MENU_TEXT_* 手抄、规模汇总静态值）；自证判据持续（cfgtest 恒真、overtest 污染、60 局同源）；新证据 D2-N1（同步脚本假绿）、D1-N2（不可达错误变体）、D3-N1（注释幻影字段）。无新「拿 C 照搬当依据」规则结论。 |

### 正向开发纯度专项结论

- **单一真值源**：coord.rs 公共常量 + F-16（正面）；30 字节布局 ×4、设备 IP 三源、路径 ×6、规模汇总表静态值（D3-05）未收敛；sync 脚本正则内嵌「27MB」字面量（D2-N1）是新增的「文档格式↔脚本强耦合」实例。
- **自证/假绿判据**：D2-N1（sync 静默假绿）、D5-04（cfgtest 恒真）、D5-05（overtest 污染）、D5-06（60 局同源）、D10-08（SELinux 属性锁死假绿）——多域扩散。
- **拿 C 照搬当依据**：D3-07（SPEC §8 描述 C 存档格式）持续；本轮不变量/编码对照未发现新反汇编照搬结论。
- **修后代码的再审计**：ROUND_10 D6-N1（sync 脚本）本轮发现其自身失配静默假绿（D2-N1）；ROUND_09 净化/钩子出口修复本轮逐条复核生效；F-18/F-19 仍在队列。

---

## 五、FIX_QUEUE F-01~F-19 + 前 10 轮即时修（↔不重复计数，逐项当前文件核验）

| 项 | 当前文件实证 | 本轮状态 |
|---|---|---|
| F-01 text_rows 中心语义 | `asset.rs:344-357` `base_rect(vt, cx-dw*0.5, cy-dh*0.5, ...)` | ✅ 已修（↔不重复）|
| F-02 背景 cover / F-17 | `asset.rs:366-367` 背景铺满 + 按钮 vt（裁定设计决策） | ✅ 已修/撤回 |
| F-03 主菜单假按钮 | `jni.rs:664-674` 4 范围外按钮弹【诚实边界对话框】 | ✅ 已修 |
| F-04 ☰btn6 软件信息 | `jni.rs:807-815` `jq_show_dialog("软件信息",...)` | ✅ 已修 |
| F-05 事件分发接线 | `jni.rs:531-565` OnEvent 名→73 表→7 码→EventCounter→sfx | ✅ 已修 |
| F-06 真机判据分流 | `rust_all.sh:169-392` DEV_REAL 无属性路线（设备离线 PENDING） | ✅ 已修（PENDING）|
| F-07 复盘 rp.cur 复位 | `jni.rs:167,899` `rp.cur_set(rp.count())` | ✅ 已修 |
| F-08 渲染线程竞态 | `wgpu_thread.rs:44-99` STARTING CAS + spawn 回滚 + COMMIT + 自持 global ref | ✅ 已修 |
| F-09 live_state 保存点 | `jni.rs:154-156,317,596,924,953,971` save_live_state 统一 | ✅ 已修 |
| F-10 困毙统计 | `gametest.rs:28-47` is_stalemate_terminal 真实判定 + :98-103 未收敛不计 | ✅ 已修 |
| F-11 ExitConfirm begin_popup | `jni.rs:604-606` `Game => begin_popup` | ✅ 已修 |
| F-12 OnCreate 重置 | `jni.rs:357-374` with_game 原子清 undo/rp/live_state | ✅ 已修 |
| F-13 WAV 并发 | 主线程串行实证，观察不改行为 | ✅ 观察项 |
| F-14 音效持久化 | 队列项，本轮静态未复核到载体 | 待修（队列）|
| F-15 sfx_for_code 交叉门禁 | `evt.rs:298-301` 单测码/名全等交叉断言（工具门禁未挂 rust_all） | 部分修 |
| F-16 ui_icon_pos 第三份 TRUTH_720 | `ui_icon_pos_check.py:18-35` 从 coord.rs 正则解析（本轮复核生效） | ✅ 已修 |
| F-17 背景两套几何 | 裁定设计决策撤回 | 撤回 |
| F-18 N_REPLAY=512 < 1000 步 | `save.rs:16 N_REPLAY=512` 仍在（本轮复核） | 待修（需兼容评估）|
| F-19 save 模块头明棋范式陈旧 | `save.rs:4,95,129` 仍在（本轮复核；本轮 NEW D3-N1 的 :97 幻影字段为不同断言） | 待修（文档债务）|
| ROUND_10 即时修（sync 脚本 / G3 诊断 / new_global_ref 异常清理 / rewind_to 注释 / Winner::None 死码）| `sync_rust_hash_baseline.py` 全 73 行、`game_dev_pipeline.sh:80-92`、`jni.rs:390`、`save.rs:102-104`、`gametest.rs:45` —— 本轮逐条复核均生效（但 sync 脚本自身有 D2-N1 潜伏假绿） | ✅ 已修（D2-N1 为修后残留）|

---

## 六、Top P1 明细（本轮 1 条 P1 + 4 条高价值 P3 供下轮修复输入）

| 序 | 编号 | 文件:行 | 问题 | 修复建议（待人工核定） |
|---|---|---|---|---|
| 1 | D2-N1 | `rev64/tools/sync_rust_hash_baseline.py:50-66` | 正则失配时 4 处 re.sub 全不命中仍 print「已最新」return 0 → 基准陈旧但 G4 报 PASS，架空 ROUND_10 D6-N1 | 每处 `re.subn` 取替换计数，凡「文档存在但计数=0」即 `print("✗ 哈希正则失配"); return 2`（G4 收非 0 → FAIL）；去掉 INDEX 正则内嵌的「27MB」字面量（改 `（[0-9]+MB，md5 \``），并加一条「同步后实算 md5 == 文档值」的回读断言。 |
| 2 | D1-N1 | `src/jni.rs:61-71` | `GetStringUTFChars`（MUTF-8）用 `to_string_lossy`（标准 UTF-8）解码，非 ASCII/代理对/NUL 语义失真 | 改用 `jni` crate 安全 `JString` + `get_str`?（注意 jni crate `get_str` 同样基于 GetStringUTFChars，需自行处理 MUTF-8）；或至少对 `c` 做 MUTF-8→UTF-8 转换（`0xC0 0x80`→NUL、代理对合并）后再 `String::from_utf8_lossy`。当前事件名全 ASCII 可暂观察。 |
| 3 | D5-N1 | `src/save.rs:510-511` + `src/state.rs:161-162` | mse/total_moves 无上界钳，脏档置 i32::MAX → `+=1` 回绕 + 假 1000 步和棋 | deserialize 解析后对 mse/tm 显式钳到 `[0, 1000]`（tm 上界=和棋阈值，mse 上界=70），与 validate_state 的 pieces_left/mines_cleared 负值钳合并成统一计数域净化；加脏档 fuzz case（tm=i32::MAX）回归。 |
| 4 | D1-N2 | `src/rules.rs:300-302` | `MoveError::IllegalTurn` 因前置 move_legal 已拒非法 turn/side 而不可达，错误分类死变体 | 删除该变体与 :300-302 判断（move_legal 已覆盖），或保留但加 `#[allow(dead_code)]` + 注释说明「防御性不可达，对齐 C 返回码分类」避免误导消费点。 |
| 5 | D3-N1 | `src/save.rs:97` | rewind 契约注释含 State 不存在的 `stale` 字段，误导读者 | 将「④ pieces_left/mines_cleared/stale 归零」改为「④ pieces_left/mines_cleared 归零（Rust State 无 stale 字段）」；与 F-19 的明棋范式注释族一次性合并清理（:4/:95/:97/:129）。 |

> 修复优先级：#1（sync 假绿，直接决定 G4 哈希基准可信度、纯脚本可复现）最高；#3（数值上界，防脏档假和棋/回绕，纯逻辑可桌面回归）次之；#2/#4/#5 为编码边界/死码/文档债务，可观察或并入 F-19 注释族批处理。

---

## 七、方法论沉淀（本轮相对 ROUND_10 的改进）

1. **「修复脚本自身」的再审计**：ROUND_10 新增 sync_rust_hash_baseline.py 根治哈希陈旧，本轮不把「基准已同步」当终点，而是打开脚本逐行核对其失配行为——发现「0 命中 = 已最新」把正则失配静默当成功（D2-N1）。延续「修后残留是新审计对象」方法，但首次把对象指向「审计修复引入的工具」本身。
2. **纯函数不变量的分支代数证明**：对 try_move 五类结算分支逐一做子数守恒（+0/-1/-2）与 turn 轮转（单次取反/早退不双计/终局不取反）的代数核对，并据调用链（move_legal 前置门）证明 IllegalTurn 不可达（D1-N2），而非只跑现有单测——单测覆盖的是「典型路径」，不变量要证「全分支」。
3. **编码边界的主动核验**：任务书点名 read_jstring_raw 编码边界，不满足于「ASCII 事件名跑得通」，而是追到 `GetStringUTFChars` 返回 MUTF-8 与 `to_string_lossy` 标准 UTF-8 的语义差（D1-N1）——「当前数据碰巧安全」≠「边界正确」。
4. **分隔符转义的证伪式核验**：任务书怀疑 JQRS1 cell 字段含逗号破坏 split，通过逐一检查序列化字段类型（rank/side/revealed 全数值）证明 `split('|')`=76 / `split(',')`=3 恒定，**主动排除一个看似合理的缺陷**（与 W-01/W-02 同属「撤回计入」纪律）。
5. **正面核验的显式登记**：纹理覆盖（ALL_TEX 门禁）/Screen 全覆盖（build_scene 10 变体）/事件名逐名/哈希实算一致——这些「未发现问题」逐条写入 W 表与表末注，避免「只报问题不报已验证」造成下一轮重复开挖。
6. **诚实 NEW 数量**：前 10 轮累计 ~87 持续项，本轮可复现的新问题仅 5 条（1 P1 + 4 P3），如实标注而不编造；102 候选主要由持续项+跨域重复构成，符合「挖不到如实标注，绝不编造凑数」的纪律。

---

## 父会话核验结论（待填）

> 本段由父会话在逐条打开当前文件核验后填写（本子代理不预写结论）。

---

## 父会话核验结论（2026-11-24）

逐条打开当前文件核验，5 条 NEW：1 条 P1 根治 + 1 条 P3 真危害修 + 3 条 P3 边界/注释。

| 编号 | 发现 | 核验 | 处理 |
|---|---|---|---|
| D2-N1 (P1) | 哈希同步脚本 4 处 re.sub 全失配仍打印"已最新" rc=0（静默假绿），INDEX 正则内嵌"27MB"字面量脆弱，架空 D6-N1 根治 | ✅ 坐实 | 已修：新增 sub_required() 用 re.subn 强制 ≥1 命中，失配抛 RuntimeError→rc=2 阻断 G4；INDEX 正则去"27MB"硬编码改 [^）]* 容忍体积变化。实测：格式破坏(改md5关键词)→rc=2 明确报错、体积变化(27→99MB)→正确容忍、正常幂等→rc=0 |
| D5-N1 (P3) | mse/total_moves 无上界钳，脏档 i32::MAX 经 rules.rs `+=1` 回绕致假和棋 | ✅ 坐实 | 已修：validate_state 加 clamp(0,1000)/(0,10000)，防回绕 |
| D1-N1 (P3) | GetStringUTFChars(MUTF-8) 用 to_string_lossy(UTF-8) 解码失真 | 核验 | 已知边界注释：唯一调用点 OnEvent 事件名 73 名全 ASCII（登录走 Java EditText 不经 native）→ 失真不可达；记非 ASCII 须改 GetStringChars+from_utf16，不引入过度工程 |
| D1-N2 (P3) | MoveError::IllegalTurn 死码（前置 move_legal 已拒） | ✅ 坐实 | 已修：加注说明不可达、保留作外部绕过时的防御（不当活代码计）|
| D3-N1 (P3) | rewind 契约注释含幻影字段 stale（Rust State 无此字段） | ✅ 坐实 | 已修：注释删除 stale |

**核验后计数修正**：真问题 92 中 5 条即时修（1 P1 根治），余 87 待修/队列；撤回 2 条成立（W-01 try_move 不变量/W-02 纹理覆盖代数核验成立）。

**回归**：全流程 G0-G7 全 PASS；clippy 0 警 + android 0 警 + cargo test 121/6/1/8 全绿。D2-N1 根治二次实证：G4 rebuild 产出新哈希（5debbb58/d5b821e3）后两文档自动同步、四 counsel 一致。
