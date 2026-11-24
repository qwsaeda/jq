# 对抗审计 ROUND 12 — 正向 Rust 源码 / 正向工具 / 正向文档 / 交付清单

> 审计对象：`rev64/forward/src_rs_rust/`（com.qwsaeda.junqirs）+ `rev64/tools/` 正向工具 + `rev64/forward/docs_rs/` + `dist/MANIFEST.md`。C 源码 `src_rs/` 与逆向资料仅作事实源参考，独立视角，不偏向开发方。
> 纪律：AUDIT_CHECKLIST.md E（不硬凑 / 可复现定位 / 撤回计入 / 跨域重复归主域 / P0 只给精确实测 / FIX_QUEUE F-01~F-19 与已修项标「↔」不重复计真问题 / 不重复前 11 轮已记项）。
> 日期：2026-11-24。方法：**打开当前文件核实行号**（审计起止 `HEAD=e06021b91f6b536da9c8747394b129206556cbbe`，即父会话 ROUND_11 哈希漂移补提交；工作区 `git status` 全程 clean，无 HEAD 漂移、无并行源码改动，**无 W 类中间态**）+ **git 层实证**（`git show 82a00fff/06d1ba10/e06021b9` 逐提交比对两文档基准；`md5sum` 实算当前 APK）+ 全量通读本轮重点域（state.rs 全 236 行 / save.rs 全 631 行 / evt.rs 全 303 行 / gametest.rs 全 289 行 / rules.rs :150-409 + cfg 消费点 / jni.rs :110-189、:595-684、:770-1072 / ui.rs 快照族 / sync_rust_hash_baseline.py 全 88 行 / rebuild_rust_apk.sh 全 139 行 / game_dev_pipeline.sh 全 187 行 / rust_all.sh :40-140 / game60_offline_check.py 全 69 行）+ 对照 SPEC_HUMAN_PLAY §2/§7/§8/§11 + FIX_QUEUE/ROUND_01~11 逐项去重；**未做设备实测**。
> **本轮重点（前 11 轮未覆盖区，换视角）**：① **哈希基准的 git 层漂移设计缺陷**（父会话实测线索，本轮坐实）② 状态机 SCREEN×STAGE 交叉（10 Screen × Play/Over）③ 复盘 Replay 边界（rewind_to cur=0/cur=count / undo 与游标交互，F-18 容量不重复）④ cfg[0..4] 消费点齐全性（对照 SPEC §2）⑤ EventCounter record 0..6 映射与 60 局一致性 ⑥ 工具判据自身（rust_all / rebuild / game60_offline_check 的 rc / PIPESTATUS / 超时 / 假绿）⑦ 正向纯度。

---

## 一、域划分表

| 域 | 覆盖对象 | 列出候选 | 真问题(NEW) | 真问题(持续↔前轮) | 跨域重复 | 表内不计(已知分叉/观察) | 撤回(单列) | 未开域 |
|---|---|---|---|---|---|---|---|---|
| D1 代码质量 | state/ai/log/save 数据模型 / 编码边界 / 生命周期 | 10 | 0 | 9 | 1 | 0 | 0 | 否 |
| D2 工具链门禁 | rust_all / game_dev_pipeline / sync_hash / game60_offline | 13 | 2 | 10 | 1 | 0 | 0 | 否 |
| D3 文档一致性 | state cfg 注释 / SPEC / save 注释族 / docs_rs | 11 | 1 | 9 | 1 | 0 | 0 | 否 |
| D4 渲染 GL | coord / gpu / quad / wgpu_thread / asset build_scene | 10 | 0 | 9 | 1 | 0 | 0 | 否 |
| D5 事件规则正确性 | rules 结算 / evt 链 / gametest / save | 13 | 0 | 11 | 1 | 1(已知分叉) | 0 | 否 |
| D6 交付物包管理 | rebuild / MANIFEST 哈希 / so 对账 / G4 同步时机 | 10 | 1 | 8 | 1 | 0 | 0 | 否 |
| D7 翻译忠实度 | 单一真值源 / C 手抄 / 命名 | 8 | 0 | 7 | 1 | 0 | 0 | 否 |
| D8 git 卫生与规范 | 哈希基准入库漂移 / 提交时序 / 台账 | 6 | 1 | 4 | 1 | 0 | 0 | 否（持续项偏少如实标注）|
| D9 正向业务对齐 | SCREEN×STAGE / 屏态快照 / 复盘出口 / 钩子 | 13 | 1 | 11 | 1 | 0 | 0 | 否 |
| D10 真机与设备侧 | 属性判据 / tap / 签名 / tombstone / 诊断标签 | 11 | 1 | 9 | 1 | 0 | 0 | 否 |
| **合计** | | **105** | **7** | **87** | **10** | **1**(表内) | **3**(单列 W) | **0** |

> **四类计数口径**：**真问题 94**（NEW 7 + 持续↔前轮 87，每条 file:line + ≤60 字证据；P0 只给精确实测，本轮静态审计 + git/哈希实证，无设备实测不造 P0，P1+ 标「待人工核定」）/ **跨域重复 10**（归主域，不重复计入真问题）/ **表内不计 1**（D5 已知 RRULE 分叉，计入域表候选但不计入真问题）/ **撤回误报 3**（W-01~W-03 单列，不计入 105）/ **未开域 0**。目标 100 候选，域表实列 105（= 真问题 94 + 跨域重复 10 + 表内 1），**未硬凑**——前 11 轮已穷尽表层判据/状态机/钩子/存档净化/规则不变量/编码边界/数值上界，本轮 NEW 7 条全部落在未覆盖的「git 层哈希漂移 / 编译门禁 rc / 判据双跑 / 屏态快照遗漏 / 诊断标签反转」面。
> FIX_QUEUE F-01~F-19 + 前 11 轮（含 ROUND_11 的 5 条 NEW）已修项：本轮逐项打开当前文件确认均已落地/裁定/转队列，标「↔」不重复计真问题（§五逐项归档）。

---

## 二、逐域候选清单

### D1 代码质量（10 条：9 持续 + 1 重复；本轮无 NEW）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D1-01 | 持续 | P2 | `src/jni.rs:642-643,652` — ×1.25 造 900 系再 ×0.8 还原的数学 no-op（↔ROUND_01-11 D1-03）。`let x = bx720*1.25; ... (x*0.8,y*0.8)` |
| D1-02 | 持续 | P2 | `src/state.rs:164` — `pieces_left` 自承「无增量递减」，开局 [25,25] 后不更新（↔ROUND_01-11）。`无增量递减——对齐 C 已删 refresh 口径` |
| D1-03 | 持续 | P2 | `src/ai.rs:10-18` vs `src/state.rs:144-152` — 两套 rank 归一化（rank_norm 不侧辨 vs rank_of 侧辨），脏蓝 rank 13-24 处理不同（↔ROUND_01-11）。`fn rank_norm(v: i32) -> i32` |
| D1-04 | 持续 | P3 | `src/save.rs:551` — `validate_state(&mut st);` 返回值丢弃，契约不自明（↔ROUND_01-11）。`validate_state(&mut st); Some(st)` |
| D1-05 | 持续 | P3 | `src/log.rs:141-142` — 连续两行重复 `#[cfg(target_os="android")]`（↔ROUND_01-11 D1-09）。 |
| D1-06 | 持续 | P3 | `src/log.rs:70` — setprop 每次 `File::create` 覆盖写单键探针，渲染线程每帧/每触屏磁盘 I/O（↔ROUND_03-11）。`File::create("/data/user/0/.../jq_native_probe")` |
| D1-07 | 持续 | P3 | `src/state.rs:170,172` — `wgpu_init_done`/`wgpu_log_done` 只写不读死字段（↔ROUND_02-11）。`pub wgpu_log_done: bool` |
| D1-08 | 持续 | P2 | `src/canvas.rs:1-90` / `src/gles.rs:1-36` + `render/mod.rs:1` — 两整模块死代码 + `#![allow(dead_code)]` 全局吞告警（↔ROUND_01-11）。 |
| D1-09 | 持续 | P3 | `src/ui.rs:142-149` — `newgame_confirm` 定义零调用死函数，且不重建布局（↔ROUND_02-11）。`pub fn newgame_confirm(&mut self, st: &mut State)` |
| D1-10 | D1→D5 | 重复 | `rank_norm` 消费点（ai_score）归 D5 主域，本域不再计。 |

### D2 工具链门禁（13 条：2 NEW + 10 持续 + 1 重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D2-N1 | NEW | **P1** | `rev64/tools/rust_all.sh:71-77` — **android 编译门禁不查 cargo 真 rc + 不删陈旧 so → 编译失败假 PASS**：`B=$(cargo build ...)` 后仅 `E=$(echo "$B"\|grep -c 'error:')`、`W=...`、`S=$(nm -D "$SO"\|grep -c ...)`，`if E=0 && W=0 && S=14 then PASS`；无 `B_RC=$?`、无 `rm -f "$SO"`。若 cargo 因链接错误/panic/磁盘满失败且错误文案不含字面 `error:`，旧 so 仍在 → S=14 → G1/G2 报 PASS。对照 `rebuild_rust_apk.sh:27,30-32` 同场景有 rm + PIPESTATUS（两脚本口径不一）。`B=$(cargo build --target aarch64...); E=$(...grep -c 'error:'); S=$(nm -D "$SO"...)` |
| D2-N2 | NEW | P2 | `rev64/tools/game60_offline_check.py:37-38` — **判据 binary 跑两遍，stdout 与 rc 来自不同执行**：`out = subprocess.run([GT],...).stdout` 与 `rc = subprocess.run([GT],...).returncode` 是两次独立 subprocess；第二遍 stdout 丢弃。若 binary 非确定/flaky，可 `out` 含「全部通过」但 `rc` 来自崩溃的那次 → 判据自相矛盾；崩溃时无诊断输出。`out = subprocess.run([GT], capture_output=True, text=True).stdout` |
| D2-01 | 持续 | P2 | `rev64/tools/game_dev_pipeline.sh:14` — `set -uo pipefail` 无 `-e`，靠手工判据，新增调用漏判即静默降级（↔ROUND_06-11）。 |
| D2-02 | 持续 | P2 | `rev64/tools/rust_all.sh:12` — 同上无 `-e`（↔ROUND_01-11）。 |
| D2-03 | 持续 | P2 | `rev64/tools/rust_all.sh:74,77` — 14 符号判据只计数不校验具体符号名，改名保 14 个前缀仍 PASS（↔ROUND_01-11 D2-04）。`[ "$S" = 14 ]` |
| D2-04 | 持续 | P2 | `rev64/tools/real_device.sh:22` — `--dev` 后无值校验，`DEV=$2` 可置空→`adb -s ""`（↔ROUND_02-11）。 |
| D2-05 | 持续 | P2 | `rev64/tools/real_device.sh:94` — FAIL 分支顶层 `return 1 2>/dev/null`（非函数内），吞错不终止（↔ROUND_02-11）。 |
| D2-06 | 持续 | P2 | `rev64/tools/ui_color_check.py:40,52` — `failed=check_menu_icons()` 与配色失败共用计数器，统计失真（↔ROUND_01-11）。 |
| D2-07 | 持续 | P2 | `rev64/tools/adversarial_audit_pipeline.sh:73-81` — `--verify` 只查「域/撤回/P0」三锚点，不校验候选数/四类计数/file:line；含三词的空壳文件即 PASS（↔ROUND_02-11）。`for anchor in "域" "撤回" "P0"` |
| D2-08 | 持续 | P3 | `rev64/tools/rust_all.sh:113-116` — ui_offline_check 失败置 fail=1 后仍继续跑读同批陈旧 PNG 的 ui_color_check，级联假判据（↔ROUND_04-11）。 |
| D2-09 | 持续 | P3 | `rev64/tools/game_dev_pipeline.sh:139` — GATE_REPORT 阶段定义写 G3 含「ui_icon_pos(自洽)」，但 `gate_G3`（:77-93）无独立 ui_icon_pos 调用（↔ROUND_06-11 D2-10）。`ui_icon_pos(自洽) + geometry_const` |
| D2-10 | 持续 | P3 | `rev64/tools/ui_offline_check.py:6` — 注释「[4c]」实为 [4d]（↔ROUND_01-11）。 |
| D2-11 | D2→D6 | 重复 | rebuild 硬编码 IP / 不 source device.env 归 D6-02，本域仅登记。 |

> **本轮正面核验（表内不计）**：`sync_rust_hash_baseline.py:45-52` 的 `sub_required`（ROUND_11 D2-N1 修复）本轮逐行复核生效——4 处 `re.subn` 强制 ≥1 命中，失配抛 `RuntimeError→rc=2`（:85-88），G4 `gate_G4:99` 收非 0 即 FAIL；INDEX 正则已去「27MB」硬编码改 `[^）]*`（:71）。ROUND_10 D6-N1 根治脚本当前有效，本轮不再计其失配假绿。

### D3 文档一致性（11 条：1 NEW + 9 持续 + 1 重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D3-N1 | NEW | P3 | `src/state.rs:166-168` vs `SPEC_HUMAN_PLAY.md:65` — **cfg 语义注释与规格相反（断言层面独立）**：state.rs 注「开局快照语义（UI 层改开关写此字段，规则引擎读快照，避免 C 版运行时全局竞态）」，SPEC §2 明写「规则引擎读开关为**实时全局值**（非开局快照），改开关即时影响后续判定」。实际 Rust 行为 = 实时（UI 直写 st.cfg / 规则直读 st.cfg），故**注释误导而非功能错**；与 F-19（save 模块头明棋范式）不同文件不同断言。`开局快照语义…规则引擎读快照` |
| D3-01 | 持续(↔F-19) | P3 | `src/save.rs:4,95,130` — 模块头「复盘=明棋范式(强制全 revealed=1)」/rewind 契约②「重放前全翻开」/flip 步注释「明棋范式下已全翻开→flip 失败属既定边界」，三处均与 :123-125 已删强制翻开的 F2 实现相反（ROUND_09 D3-N1 → FIX_QUEUE F-19，本轮复核仍在）。`//! 规格 §7：复盘 = 明棋范式（重建强制全 revealed=1）` |
| D3-02 | 持续 | P2 | `src/render/mod.rs:4-10` — 自述「lazy Option 骨架不执行 wgpu / 真机 PENDING」与 gpu.rs 完整 render pass 每帧执行相反（↔ROUND_02-11）。 |
| D3-03 | 持续 | P2 | `docs_rs/WGPU_RENDER_DESIGN.md:4,71-79` vs `:91-97` — 头部 PENDING/146 与后段达成/新 IP 并存（↔ROUND_03-11）。 |
| D3-04 | 持续 | P2 | `docs_rs/RS_DELIVERY_CHECKLIST.md:6,42` — 「13 模块/2914 行/82 测试」过期（本轮实算源码 27 .rs / 8025 行）（↔ROUND_02-11）。`## 1. 全栈模块（13 模块 / 2914 行 / 82 测试全绿）` |
| D3-05 | 持续 | P2 | `docs_rs/SPEC_HUMAN_PLAY.md:196-197` — SPEC 复盘语义（明棋范式/暗棋不可回放）与 F2 后实现相反（↔ROUND_08-11 D3-N1）。 |
| D3-06 | 持续 | P2 | `docs_rs/SPEC_HUMAN_PLAY.md:205,207` — SPEC §8 描述 C 存档格式（stale 缓存/stage 0..2）与 Rust `JQRS1` 自有格式不同源（↔ROUND_08-11 D3-N2）。 |
| D3-07 | 持续 | P3 | `src/lib.rs:11-12` — 「渲染/JNI 壳后续再接」，实已实现编译（↔ROUND_01-11）。 |
| D3-08 | 持续 | P3 | `src/asset.rs:58,421` — 「当前 450×800」注释与真 surface 脱节（↔ROUND_03-11）。`当前 450×800` |
| D3-09 | 持续 | P3 | `src/ui.rs:4` + `src/jni.rs:1092` — 模块头列 8 屏态 / JNI 尾注 9 屏态，与 `Screen` 10 变体不符（↔ROUND_03-11）。 |
| D3-10 | D3→D9 | 重复 | 屏态快照/复盘出口归 D9 主域，本域仅登记。 |

### D4 渲染 GL（10 条：9 持续 + 1 重复；本轮无 NEW）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D4-01 | 持续 | P2 | `src/asset.rs:366-367` vs `:374-389` — 菜单背景铺满 vs 按钮 letterbox 两套几何（↔FIX_QUEUE F-02/F-17 裁定设计决策，仅记视觉风险）。 |
| D4-02 | 持续 | P2 | `src/render/gpu.rs:159` — `/data/local/tmp/jq_wgpu_surface` 存在即切 window surface 直出屏（↔ROUND_01-11）。 |
| D4-03 | 持续 | P2 | `src/render/gpu.rs:519` — `tex_sizes.get(&q.tex)?` 任一纹理缺预热整帧丢弃（↔ROUND_03-11）。 |
| D4-04 | 持续 | P2 | `src/render/gpu.rs:269-274` — surface 模式存 `win` 无 `impl Drop` 释放（↔ROUND_02-11）。 |
| D4-05 | 持续 | P2 | `src/wgpu_thread.rs:195,208-210` — `cached_size` 首帧后永不刷新，旋屏/surface 重建仍用旧值（↔ROUND_02-11）。 |
| D4-06 | 持续 | P2 | `src/render/quad.rs:72-84` — GPU piece quad 丢弃 `_base` 兜底色，CPU/GPU 视觉分叉（↔ROUND_02-11）。 |
| D4-07 | 持续 | P3 | `src/render/geom.rs:110` vs `gpu.rs:426` — 清屏色蓝灰 vs 黑不一致（↔ROUND_01-11）。 |
| D4-08 | 持续 | P3 | `src/jni.rs:90-91` — `G_RENDER_W/H` 默认 900×1600 作兜底（↔ROUND_01-11）。 |
| D4-09 | 持续 | P3 | `src/render/coord.rs:58-61` — `ICON_DRAW_W/H=51/48` 与 `ICON_R=35` 两套尺寸无断言约束（↔ROUND_06-11）。 |
| D4-10 | D4←D1 | 重复 | ×1.25/×0.8 no-op 归 D1-01，本域不另计。 |

### D5 事件规则正确性（13 条：11 持续 + 1 重复；另 1 条表内已知分叉不计）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D5-01 | 持续 | P2 | `src/save.rs:21-40,105-139` — Replay 无 cfg 快照，rewind_to 还原 cells/turn/mode 但无 cfg；改开关后复盘用当前 cfg 重放（↔ROUND_04-11）。`Replay 结构体无 cfg 字段` |
| D5-02 | 持续 | P3 | `src/save.rs:506,515` — cfg[0..4] 经 pu8 接受 0..255（引擎只判 ==1）；mse/tm 下界由 validate 钳但 parse 失败整档拒（↔ROUND_04-11）。`cfg: [pu8(11)?, ..., pu8(15)?]` |
| D5-03 | 持续 | P2 | `src/jni.rs:196-209` — cfgtest clone probe 判据恒真：`writable=probe.cfg[4]==0`（设 0 后判 0）永 true，还原后 `probe.cfg==st.cfg` 永 true（↔ROUND_08-11）。`let writable = probe.cfg[4] == 0; ...` |
| D5-04 | 持续 | P2 | `src/jni.rs:309-317` — overtest 钩子直接置生产 `st.stage=Over/winner=Blue`（单次不可逆污染，`setprop jq.overtest 0`去活无效——钩由文件触发）（↔ROUND_07-11）。 |
| D5-05 | 持续 | P2 | `src/jni.rs:328-339` — 「60 局完整对局」判据消费 `run_game_selftest` 自身输出（同源自证）（↔ROUND_02-11）。 |
| D5-06 | 持续 | P2 | `src/rules.rs:234,361` — `mines_cleared[me as usize]` 依赖 Side 判别值 0/1 作下标（无 `#[repr(u8)]`）（↔ROUND_01-11）。 |
| D5-07 | 持续 | P2 | `src/rules.rs:520-525` vs `:471-481` — `side_has_normal` 对 SIDE_UNKNOWN 无条件 true 不查 rank，与困毙扫描「仅排雷」结论相反（↔ROUND_02-11；SPEC §5.2 称"故意不同"）。 |
| D5-08 | 持续 | P2 | `src/rules.rs:419` vs `:471-481` — `can_flip` 要求 MODE_FLIP，side_stalemated 可翻扫描不看 mode（↔ROUND_02-11 / RRULE-003）。 |
| D5-09 | 持续 | P2 | `src/rules.rs:218-238` — 暗棋 cfg4 雷/旗门控读 `rank_of(dst)`（真实 rank），即便 `!dst.revealed` 仍按真 rank 决定攻击门槛 → 规则层透视未翻目标（↔ROUND_08-11，待人工核定 C-faithful）。 |
| D5-10 | 持续 | P3 | `src/evt.rs:14-22,260-269` — EV_MINE(5) 名级=EV_MOVE 同名；`code_for_event_name("Junqi.Move")` 恒归 EV_MOVE，按名上报的挖雷永久计入 Move（↔ROUND_01-11）。 |
| D5-11 | 持续 | P3 | `src/save.rs:16 N_REPLAY=512` — 和棋上限 1000 步，复盘容量 512 → 长局后半程静默截断（↔FIX_QUEUE F-18，需兼容评估）。 |
| D5-12 | D5←D1 | 重复 | rank_norm vs rank_of 双实现归 D1-03 主域，本域仅登记。 |
| — | D5 | 已知分叉(表内不计) | `rules.rs:316-332` 炸弹撞旗无 SIDE_VALID / `:476` 困毙仅排雷 / `:419` can_flip MODE_FLIP 门 —— RRULE-001/003 + F1 已裁定，按纪律不重复计真问题。 |

> **本轮正面核验（表内不计）**：cfg[0..4] 消费点齐全性逐项核对——cfg0 和棋 `rules.rs:553`、cfg1 大本营 `rules.rs:187`、cfg2 吃雷 `rules.rs:357`、cfg3 吃旗 `rules.rs:335`、cfg4 暗棋门槛 `rules.rs:208/222/248`，每个开关开/关两分支均有实现（如 cfg3=0 :345-354 走正常收口、cfg2=0 :364-368 送死、cfg4=0 退明棋语义），**无缺口**（详见 W-01）；`EventCounter::record`（evt.rs:76-80）码+总计数同步、`from_u8` 越界 None、`code_for_event_name` 终局类返回 None——**映射正确**（详见 W-03）。

### D6 交付物包管理（10 条：1 NEW + 8 持续 + 1 重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D6-N1 | NEW | P2 | `rev64/tools/game_dev_pipeline.sh:96,99` + `rebuild_rust_apk.sh:103-115,138` — **哈希同步与装机成功错误耦合**：`gate_G4` 先 `rebuild_rust_apk.sh || return $?`，安装失败时该脚本 :138 `exit 1` → :99 `sync_rust_hash_baseline.py` **永不执行** → 两文档基准陈旧。设备 IP 漂移/离线是已固化常态（AGENTS §设备侧），此时 APK 已产出但哈希不回写，破坏 MANIFEST.md:3 自述的"设备侧三方核对"口径。`bash rebuild_rust_apk.sh ... \|\| return $?` |
| D6-01 | 持续 | P2 | `rev64/tools/rebuild_rust_apk.sh:106-124` — 装机/对账硬编码 10.0.182.152，不 source device.env；`game_dev_pipeline.sh --device X` 只改 G5 的 DEV（↔ROUND_05-11）。`adb -s 10.0.182.152:5555 install -r` |
| D6-02 | 持续 | P2 | `rev64/tools/rust_all.sh:163` — so 对账基准取 `dist/phase_rs_rust.apk` 内 so 而非当前源码产物；APK 陈旧时匹配旧包即 PASS（↔ROUND_01-11）。 |
| D6-03 | 持续 | P2 | `src/jni.rs:241,256,468` + `log.rs:70,77` + `sfx.rs:65` — 硬编码 `/data/user/0/com.qwsaeda.junqirs/...` ×6（↔ROUND_02-11）。 |
| D6-04 | 持续 | P3 | `rev64/tools/device.env:10` vs `real_device.sh:18` — PKG_FORWARD 与硬编码 PKG 双份（↔ROUND_02-11）。 |
| D6-05 | 持续 | P3 | `rev64/forward/src_rs_rust/target/` — 构建产物落盘靠 .gitignore；审计需主动排除（↔ROUND_01-11）。 |
| D6-06 | 持续 | P3 | `Cargo.toml:16-20` — wgpu/jni 仅 android target，桌面 cargo test 不链接 JNI，14 导出靠 nm 判据（↔ROUND_03-11）。 |
| D6-07 | 持续 | P3 | `rev64/forward/audit/GATE_REPORT.md:2` — 报告生成时间固定、无「哪次 commit 生成」标记，交付台账与代码版本无法对账（↔ROUND_08-11）。`> 生成: 2026-11-24 01:10:47` |
| D6-08 | 持续 | P3 | `dist/MANIFEST.md:2` — 清单生成日固定 2026-11-17，但 :22-23 哈希已由 sync 脚本回写为 5debbb58/d5b821e3（本轮实算一致），生成日期与内容版本脱节（↔ROUND_10-11）。`# 生成: 2026-11-17` |
| D6-09 | D6←D2 | 重复 | rebuild 硬编码 IP 主域归 D6-01，本域不再计。 |

> **本轮实算哈希核对（正面）**：`dist/phase_rs_rust.apk` 实算 md5 = `5debbb586e9bf8acde1565e1f0db3ca1`（mtime 2026-11-24 01:09:50，28226167B），与 MANIFEST.md:22 / INDEX_FORWARD.md:65 现值三处一致。当前 working tree 一致 ≠ 提交层一致（见 D8-N1）。

### D7 翻译忠实度（8 条：7 持续 + 1 重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D7-01 | 持续 | P2 | `src/ui.rs:129-132,204-207` + `gametest.rs:151-167` — 30 字节默认布局仍 4 处硬编码（明暗两布局 + difficulty_select + restart）（↔ROUND_04-11）。`let lay:[u8;30]=[3,7,6,5,...]` |
| D7-02 | 持续 | P2 | `src/asset.rs:8-23` — MENU_TEXT_* 从 C 手抄无自动核对全量（↔ROUND_02-11）。`pub const MENU_TEXT_W: [u32; 5] = [136,...]` |
| D7-03 | 持续 | P2 | `src/render/coord.rs:6-11` — 自称对齐 C view_to_base，但 C 铺满 vs Rust letterbox（↔ROUND_03-11，待人工核定是否刻意）。 |
| D7-04 | 持续 | P2 | `gametest.rs:170` vs `jni.rs:363` — 明棋自测 cfg[4]=0 / 发货 cfg 全开；行为对齐判据与发货规则开关漂移（↔ROUND_04-11）。`st.cfg = [1,1,1,1,0]; // 明棋` |
| D7-05 | 持续 | P3 | `src/state.rs:16-18` — Rank::TOP 与 RANK_FLAG 同值别名(12)（↔ROUND_02-11）。 |
| D7-06 | 持续 | P3 | `src/evt.rs:208` — `Junqi.GameType%d` 格式串与 7 码/73 名域命名易混（↔ROUND_03-11）。 |
| D7-07 | 持续(观察) | P3 | `rev64/tools/ui_icon_pos_check.py:18-35` — F-16 已改为从 coord.rs 正则解析 ICON_CENTERS_720（本轮复核生效，↔已修，列观察不重复计真问题）。 |
| D7-08 | D7←D4 | 重复 | letterbox 背景取舍归 D4-01，本域仅登记。 |

### D8 git 卫生与规范（6 条：1 NEW + 4 持续 + 1 重复）— 持续项偏少如实标注

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D8-N1 | NEW | **P1** | `rev64/tools/sync_rust_hash_baseline.py:19-21,56-76` + `dist/MANIFEST.md:22` + `INDEX_FORWARD.md:65` + `game_dev_pipeline.sh:96-99` — **哈希基准随每次 G4 rebuild 变化且被 git 跟踪 → HEAD 两文档必然漂移 + 提交时序竞态（git 层实证坐实）**：① 产物 md5 每次 rebuild 重算（apktool b 重编 dex/arsc + apksigner 重签，:60-96），非确定性；② sync 脚本把实测值回写两个**被 git 跟踪**的文档（MANIFEST/INDEX）；③ G4 在流程末段（:99）才回写，而开发者的 `git add` 通常早于 G4 → 提交混入新旧两值。**实锤**：`git show 82a00fff:dist/MANIFEST.md`=5debbb58 但 `git show 82a00fff:...INDEX_FORWARD.md`=23a8e943（同一提交内两文档不一致）；父会话被迫补 `e06021b9` 单独改 INDEX。无提交级门禁校验两文档一致。当前 working tree 三处一致（5debbb58）只是"最后补提交"的偶然结果，下次流程重跑必复发。`82a00fff MANIFEST=5debbb58 / INDEX=23a8e943 → e06021b9 补提交` |
| D8-01 | 持续 | P3 | `git log e06021b9` — 提交 message 自述「全流程 G0-G7 PASS」，但 FIX_QUEUE F-18/F-19 待修 + 本轮 NEW 并存，「全 PASS」口径需并列标注待修（↔ROUND_03-11）。 |
| D8-02 | 持续 | P3 | `ROUND_01.md:249` — 父核验段 `CODE_STYLE 口径更新**` 双星号未闭合（↔ROUND_02-11 台账格式缺陷未修）。 |
| D8-03 | 持续 | P3 | `ROUND_02.md:25` vs `--status` 实跑 — 台账自称 113 候选，status 正则实计 114（↔ROUND_03-11）。 |
| D8-04 | 持续 | P3 | `rev64/forward/audit/pipeline/` — BRIEF_01~99 共 99 个同模板任务书 tracked，ROUND 仅 12 轮，生成型样板污染仓库（↔ROUND_06-11 D8-05）。 |
| D8-05 | D8←D3 | 重复 | 文档 PENDING 口径漂移归 D3-03，本域仅登记。 |

### D9 正向业务对齐（13 条：1 NEW + 11 持续 + 1 重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D9-N1 | NEW | P2 | `src/jni.rs:809,932-938` — **Stats→Replay 与 IngameMenu→Stats 两入口漏 begin_popup → BACK 用陈旧快照，静默回滚规则设置**：`Some(5) => with_lock(|_s,u,_c|{ u.screen=Stats })`（:809）与 Stats 复盘按钮（:934-938 `save_live_state`+`rewind_to`+`screen=Replay`）均**无** `u.begin_popup(st)`；而 Game→Replay（:965）/钩子（:325）/`☰`（:983）均有。BACK 键（:611-615）在 Stats/Replay 调 `cancel_popup`，恢复陈旧 `cfg_snap`/`mode_snap`/`screen_snap`。实链：GameSet 改 cfg0 关→确定→☰→Stats→BACK ⇒ cfg 被还原为改前值 [1,1,1,1,1]，用户设置静默丢失；从 Stats 进 Replay 后 BACK 回落陈旧屏而非 Stats。`with_lock(|_s, u, _c| { u.screen = ui::Screen::Stats; });`（无 begin_popup） |
| D9-01 | 持续 | P2 | `src/jni.rs:952-964` — 终局 overlay 上方 y 820..990 整段可点触发 Replay，但绘制仅横幅与「再来一局」——隐形命中区（↔ROUND_01-11 D9-02）。 |
| D9-02 | 持续 | P2 | `src/jni.rs:860-874` + `ui.rs:56` — Volume 控件只改状态并 setprop，无 AudioManager 路由（↔ROUND_02-11）。 |
| D9-03 | 持续 | P2 | `src/asset.rs:564-569` — Stats Info 框画面无内容，数字仅 setprop（↔ROUND_02-11）。 |
| D9-04 | 持续 | P2 | `src/asset.rs:454-479` vs `ui.rs:494-503` — ☰ row1 图标顶部 13px 画了点不到（↔ROUND_03-11）。 |
| D9-05 | 持续 | P3 | `src/jni.rs:750` — NewGame `_ => unreachable!()` 兜底，越界按钮值 panic 崩 JNI 线程（↔ROUND_02-11）。`_ => unreachable!()` |
| D9-06 | 持续 | P3 | `src/jni.rs:875-877` — Replay 控制条注释「view×1.25」实为 720 基准（↔ROUND_02-11）。 |
| D9-07 | 持续 | P3 | `src/jni.rs:659` — 菜单空白返回 0 无显式防穿透守卫（↔ROUND_02-11）。 |
| D9-08 | 持续 | P3 | `src/jni.rs:825` — IngameMenu `Some(i)=>setprop("btn{i}")` 通配兜底吸收任意未来索引仅记录（↔ROUND_04-11）。 |
| D9-09 | 持续 | P3 | `src/jni.rs:154-156,605` — `save_live_state()` 每次 BACK 无条件覆盖（未确认 mode/cfg 也存），cancel_popup 回滚快照后 live_state 已污染（↔ROUND_07-11 D9-N6）。 |
| D9-10 | 持续 | P3 | `src/ui.rs:294` vs `:344` — `Rect::contains` 半开 `[x,x+w)` vs `*_btn_hit` 闭区间 `<=x1`，边界 1px 语义不一致（↔ROUND_03-11）。 |
| D9-11 | 持续 | P3 | `src/ui.rs:217-221` — `open_ingame_menu()` 定义但零调用死函数（↔ROUND_05-11）。 |
| D9-12 | D9←D4 | 重复 | 背景/按钮两套几何归 D4-01，本域仅登记。 |

> **本轮正面核验（表内不计）**：SCREEN×STAGE 交叉逐项核对——Replay 屏（:883-926）只消费控制条 5 按钮，棋盘区 tap 返回 0（无「复盘态再触发走子」死路）；Game 屏 stage=Over 时先判「再来一局」（:952-957）再判复盘区（:959-973）再判 ☰/↩（:979-995），☰ 在 Over 态可达；OnTouch match（:648-1072）对 10 个 Screen 全覆盖、无 `_ =>` 兜底（编译期强制）。ROUND_07 快照整族 + ROUND_09 钩子/读档出口修复本轮 :317-326/:601-606/:933/:962/:980/:983 逐条复核生效，不重复计。

### D10 真机与设备侧（11 条：1 NEW + 9 持续 + 1 重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D10-N1 | NEW | P3 | `src/jni.rs:918-920` — **replay_act 诊断标签语义反转**：`let restored = restore_live_and_reset_rp(); setprop("jq.replay_act", if restored { "back" } else { "back_restored" })`——`restored=true`（实时局面成功恢复）却标 `"back"`，`false`（走 fallback rewind）反标 `"back_restored"`。判据/日志读该属性时把"恢复失败"误认作"已恢复"，与 D5-03 cfgtest 恒真同属诊断可信度面。`if restored { "back" } else { "back_restored" }` |
| D10-01 | 持续 | P2 | `rev64/tools/rust_all.sh:146` — 可达性 `timeout 5 adb shell echo ok` 单次探测，慢启动即 PENDING 跳过全部设备判据（↔ROUND_03-11）。 |
| D10-02 | 持续 | P2 | `rev64/tools/rust_all.sh:229,373` — 场景色数 ≥6（真机 ≥8）无原版基准（↔ROUND_03-11）。 |
| D10-03 | 持续 | P2 | `rev64/tools/rust_all.sh:236,239` — 出屏非黑比 >0.85 固定阈值，纯色可过（↔ROUND_03-11）。 |
| D10-04 | 持续 | P2 | `rev64/tools/rust_all.sh:326-333` — 「无 Fatal」只 grep 三模式，ANR/tombstone 其他签名漏检；logcat 全量入变量可能截断（ROUND_10 已修 rc 检查但签名集合仍窄）（↔ROUND_03-11）。 |
| D10-05 | 持续 | P2 | `rev64/tools/rust_all.sh:267-296` — 触摸序列用 `input tap` 注入非 sendevent；AGENTS 已固化「注入通≠手点通」，脚本未标注（↔ROUND_03-11）。 |
| D10-06 | 持续 | P2 | `rev64/tools/rust_all.sh:297` — 「重开后棋盘可交互」只读一次 getprop，无 wait_changed（↔ROUND_04-11）。 |
| D10-07 | 持续 | P2 | `rev64/tools/real_device.sh:90-116` / `rust_all.sh:384-385` — tombstone 判据比较文件名字符串，系统轮转覆写同名时漏检新崩溃（↔ROUND_02）。 |
| D10-08 | 持续 | P3 | `rev64/tools/rust_all.sh:319-321` — 切后台回前台先 setprop jq.gpu_state NONE 再 wait render_ok；脚本 :191-192 自承 SELinux 可锁死写不进，锁死时旧值令判据假绿（↔ROUND_05-11）。 |
| D10-09 | 持续 | P3 | `rev64/tools/game_dev_pipeline.sh:19` — 默认 `DEV=10.0.182.152:5555` 写死未 source device.env（↔ROUND_06-11）。`DEV=10.0.182.152:5555` |
| D10-10 | D10←D6 | 重复 | rebuild 硬编码 IP 归 D6-01 / G4 同步耦合归 D6-N1，本域不再计。 |

---

## 三、撤回误报 / 正面观察（W-01~W-03 单列，不计入 105）

| 编号 | 原怀疑 | 撤回/降级理由（打开当前文件核验后） |
|---|---|---|
| W-01 | cfg[0..4] 开关在 rules.rs 消费点不全 / 关态无分支（P2） | **撤回**：逐项核对——cfg0 和棋 `rules.rs:553`（`cfg0==1 && (mse>=70 || tm>=1000)`）；cfg1 大本营 `rules.rs:187`（源格实时冻结）；cfg2 吃雷 `rules.rs:357`（工兵成功）/:364（关→送死）；cfg3 吃旗 `rules.rs:335`（开→判胜）/:345-354（关→正常收口）；cfg4 暗棋门槛 `rules.rs:208/222/248`（大本营安全岛/雷旗工兵门/大本营目标门），五开关开/关两分支齐全，与 SPEC §2 一致。**无缺口**。注：state.rs:167「开局快照」注释与 SPEC「实时」相反已单列 D3-N1（注释面非功能面）。 |
| W-02 | Replay 边界 rewind_to 在 cur=0/cur=count 越界 / undo 与游标交互错乱（P2） | **撤回**：`rewind_to`（save.rs:106-141）对 `cur>n` clamp 到 n（:108）、cur=0 还原 init_cells + turn/mode/winner/计数归零（:112-122）、失败快照恢复（:110/:136）；`truncate_to`（:76-82）随 undo 截 seq/is_flip/n/cur，测试 `undo_replay_cursor_sync`（:616-630）覆盖：「撤销→截 0→再走只 1 步无重复」；jni.rs:988-993 悔棋处 `cur_set+truncate_to` 双调。**边界自洽**。N_REPLAY=512 容量截断为 F-18 已知，不重复。 |
| W-03 | EventCounter record(code) 0..6 映射错 / 60 局自测与复盘计数不一致（P2） | **撤回**：`Ev::as_u8`（evt.rs:31-43）0..6 与 `EV_NAME`/`from_u8`/`sfx_for_code` 逐码对齐，`record`（:76-80）`by_code[code]++` + `total++`，`counter_by_code` 测试（:120-130）验证 EV_MINE 与 EV_MOVE 码分流；60 局自测（gametest.rs:52-109）按胜/和/困毙四元组统计（与 EventCounter 不同维度、无交叉不一致断言需求）。EV_MINE 按名归 Move 为已知 D5-10，不重复。**映射正确**。（game60_offline_check.py 的双跑缺陷另列 D2-N2，与此不同。） |

---

## 四、核验结论

| 分类 | 数量 | 说明 |
|---|---|---|
| **真问题（可复现定位 file:line）** | **94** | NEW 7 + 持续↔前轮 87；每条 file:line + ≤60 字证据；P0=0（静态审计 + git/哈希实证，无设备实测），P1+ 标「待人工核定」。 |
| **跨域重复（归主域）** | **10** | 已用「↔主域」标注，不在真问题中重复计数。 |
| **表内不计（已知分叉）** | **1** | D5 RRULE-001/003 已知分叉一行（`| — |`，不计入候选数）。 |
| **撤回误报（单列，不计入 105）** | **3** | W-01~W-03，打开当前文件逐项代数/调用链核验后不成立。 |
| **未开域** | **0** | 10 域全开；D8 持续项偏少（4 条）如实标注，未编造。 |
| 候选条目合计 | 105（= 真问题 94 + 跨域重复 10 + 表内已知分叉 1；W-01~W-03 另单列不计） | 达到「100 候选」目标，未硬凑。 |

**分级口径**：P0 = 0（无设备实测，无可精确指认的运行时崩溃/错位实例，按纪律不制造 P0）。P1 = 2（D8-N1 哈希基准 git 漂移、D2-N1 android 门禁 rc 缺失，均为判据可信度类，纯 git/脚本可复现，待人工核定）。**NEW 7 条：P1×2（D8-N1、D2-N1）+ P2×3（D2-N2、D6-N1、D9-N1）+ P3×2（D3-N1、D10-N1）**，均待人工核定/桌面复验，不冒充实测。

### 本轮聚焦项结论（对应任务书 7 大重点）

| 任务书焦点 | 本轮结论 |
|---|---|
| **★ 哈希基准 git 层漂移（父会话线索）** | **坐实（D8-N1 P1）**：`git show 82a00fff` 实证同一提交内 MANIFEST=5debbb58 / INDEX_FORWARD=23a8e943 不一致，父会话补 e06021b9 才对齐；根因 = 非确定性 rebuild 产物 + 两文档被 git 跟踪 + G4 末段回写 vs git add 时序竞态 + 无提交级一致门禁。附 D6-N1（G4 同步与装机成功耦合，设备离线时不回写）。根治建议见 §六。 |
| **状态机 SCREEN×STAGE 交叉** | Replay 态无走子死路、Game-Over 态 ☰ 可达（正面核验）；但发现两入口漏 begin_popup（D9-N1 P2）——Stats→Replay / ☰→Stats 的 BACK 用陈旧快照，可静默回滚 cfg 设置，是屏态快照族的新缺口。 |
| **复盘 Replay 边界** | rewind_to cur=0/cur=count clamp + 失败快照恢复 + undo 游标联动（truncate_to）逐项成立（W-02 撤回）；N_REPLAY=512 为 F-18 已知不重复。 |
| **cfg[0..4] 消费点** | 五开关全有消费点 + 开/关分支齐全，与 SPEC §2 一致（W-01 撤回）；新发现注释与规格语义相反（D3-N1 P3，注释面）。 |
| **EventCounter** | record 0..6 映射 / by_code 分流 / 60 局四元组统计正确（W-03 撤回）；新发现 60 局判据脚本自身双跑缺陷（D2-N2 P2）与 replay_act 标签反转（D10-N1 P3）。 |
| **工具判据自身** | **本轮最高价值 D2-N1**：rust_all.sh android 门禁不查 cargo rc + 不删陈旧 so → 编译失败假 PASS（G1/G2 可信度）；D2-N2 game60 双跑；D6-N1 G4 同步耦合装机。sync 脚本（ROUND_11 修）本轮复核生效。 |
| **正向纯度** | 单一真值源不达标（30 字节布局 ×4、设备 IP 多源、路径 ×6、MENU_TEXT_* 手抄、规模汇总静态值）持续；**新增多真值源实例 = 哈希基准两文档 + G4 回写时机（D8-N1）**。无新「拿 C 照搬当依据」规则结论。 |

### 正向开发纯度专项结论

- **单一真值源**：coord.rs 公共常量 + F-16（正面）；哈希基准在 MANIFEST/INDEX 双文档 + G4 末段回写（D8-N1）是"多真值源 + 时序耦合"的新增实例；30 字节布局 ×4、设备 IP 多源持续未收敛。
- **自证/假绿判据**：D2-N1（android 门禁 rc 缺失）、D2-N2（判据双跑）、D5-03（cfgtest 恒真）、D5-04（overtest 污染）、D5-05（60 局同源）、D10-08（SELinux 属性锁死假绿）——多域扩散。
- **拿 C 照搬当依据**：D3-06（SPEC §8 描述 C 存档格式）持续；本轮 cfg/EventCounter/复盘对照未发现新反汇编照搬结论；D3-N1 属"注释与规格语义分歧"而非"拿 C 当依据"。
- **修后代码的再审计**：ROUND_11 D2-N1（sync 正则失配静默假绿）本轮打开脚本复核根治生效（sub_required + rc=2）；但其"回写被 git 跟踪文档"的设计本身暴露出更高层的 D8-N1 git 漂移——延续"修一层后落到未覆盖层"的追踪方法。

---

## 五、FIX_QUEUE F-01~F-19 + 前 11 轮即时修（↔不重复计数，逐项当前文件核验）

| 项 | 当前文件实证 | 本轮状态 |
|---|---|---|
| F-01 text_rows 中心语义 | `asset.rs:344-357` `base_rect(vt, cx-dw*0.5, cy-dh*0.5, ...)` | ✅ 已修（↔不重复）|
| F-02 背景 cover / F-17 | `asset.rs:366-367` 背景铺满 + 按钮 vt（裁定设计决策撤回） | ✅ 已修/撤回 |
| F-03 主菜单假按钮 | `jni.rs:664-683` 4 范围外按钮弹【诚实边界对话框】 | ✅ 已修 |
| F-04 ☰btn6 软件信息 | `jni.rs:816-824` `jq_show_dialog("软件信息",...)` | ✅ 已修 |
| F-05 事件分发接线 | `jni.rs:531-565` OnEvent 名→73 表→7 码→EventCounter→sfx | ✅ 已修 |
| F-06 真机判据分流 | `rust_all.sh` DEV_REAL 无属性路线（设备离线 PENDING） | ✅ 已修（PENDING）|
| F-07 复盘 rp.cur 复位 | `jni.rs:167,899` `rp.cur_set(rp.count())` | ✅ 已修 |
| F-08 渲染线程竞态 | `wgpu_thread.rs:44-99` STARTING CAS + spawn 回滚 + COMMIT + 自持 global ref | ✅ 已修 |
| F-09 live_state 保存点 | `jni.rs:154-159,321,605,933,962,980` save_live_state 统一 | ✅ 已修（本轮 D9-N1 发现两处仍漏 begin_popup，断言不同）|
| F-10 困毙统计 | `gametest.rs:28-49` is_stalemate_terminal 真实判定 + :100-105 未收敛不计 | ✅ 已修 |
| F-11 ExitConfirm begin_popup | `jni.rs:608-610` `Game => begin_popup` | ✅ 已修 |
| F-12 OnCreate 重置 | `jni.rs:357-374` with_game 原子清 undo/rp/live_state | ✅ 已修 |
| F-13 WAV 并发 | 主线程串行实证，观察不改行为 | ✅ 观察项 |
| F-14 音效持久化 | 队列项，本轮静态未复核到载体 | 待修（队列）|
| F-15 sfx_for_code 交叉门禁 | `evt.rs:298-301` 单测码/名全等交叉断言（工具门禁未挂 rust_all） | 部分修 |
| F-16 ui_icon_pos 第三份 TRUTH_720 | `ui_icon_pos_check.py:18-35` 从 coord.rs 正则解析（本轮复核生效） | ✅ 已修 |
| F-17 背景两套几何 | 裁定设计决策撤回 | 撤回 |
| F-18 N_REPLAY=512 < 1000 步 | `save.rs:16 N_REPLAY=512` 仍在（本轮复核） | 待修（需兼容评估）|
| F-19 save 模块头明棋范式陈旧 | `save.rs:4,95,130` 仍在（本轮复核；与本轮 D3-N1 的 state.rs :167 注释为不同断言） | 待修（文档债务）|
| ROUND_11 即时修 5 条（sync sub_required / mse+tm 上界钳 / MUTF-8 注释 / IllegalTurn 死码注释 / save 幻影 stale 删）| `sync_rust_hash_baseline.py:45-52,85-88`、`save.rs:217-224`、`jni.rs:66-71`、`rules.rs:300-304`、`save.rs:98` —— 本轮逐条打开当前文件复核均生效 | ✅ 已修（↔不重复；sync 设计层残留见 D8-N1）|

---

## 六、Top P1 明细（2 条 P1 + 2 条高价值 P2 供下轮修复输入）

| 序 | 编号 | 文件:行 | 问题 | 修复建议（待人工核定） |
|---|---|---|---|---|
| 1 | D8-N1 | `sync_rust_hash_baseline.py:19-21,56-76` + `MANIFEST.md:22` + `INDEX_FORWARD.md:65` + `game_dev_pipeline.sh:96-99` | 哈希基准非确定性 + git 跟踪 + G4 末段回写 → HEAD 两文档必漂移（82a00fff 实证）+ 提交时序竞态 | **根治三选一**：① **基准不入库**——把 md5 从 MANIFEST/INDEX 移到 `.gitignore` 的构建产物 `dist/BUILD_HASHES.txt`，两文档只保留"实算命令"（`md5sum dist/phase_rs_rust.apk`），彻底消除漂移；② **确定性构建**——固定 apktool 时间戳（`SOURCE_DATE_EPOCH`）+ zipalign 可复现 + apksigner 无时间戳，使同源码 md5 恒定；③ **提交门禁**——加 pre-commit hook / G4 出口校验「MANIFEST APK md5 == INDEX APK md5 == 实算 md5」否则 exit 2，并把 sync 移到 G4 **最前**（rebuild 之前无意义，应在 rebuild 之后、commit 之前显式同步一次）；短期先加③防竞态。 |
| 2 | D2-N1 | `rust_all.sh:71-77` | android 编译门禁不查 cargo 真 rc + 不删陈旧 so，编译失败（非 `error:` 文案）时旧 so 保 14 符号 → G1/G2 假 PASS | 对齐 `rebuild_rust_apk.sh:27,30-32`：`rm -f "$SO"` 前置；`B=$(cargo build ... 2>&1); B_RC=$?`；判据加 `[ "$B_RC" -eq 0 ] && [ -f "$SO" ]` 与 E/W/S 并列；clippy（:66-68）同理已查 rc，唯 build 段漏。 |
| 3 | D9-N1 | `jni.rs:809,932-938`（对照 :965/:325/:983） | Stats→Replay 与 ☰→Stats 漏 begin_popup，BACK 经 cancel_popup 用陈旧 cfg_snap/screen_snap → 静默回滚用户的规则开关设置 | 两入口补 `with_lock(|st,u,_c|{ u.begin_popup(st); u.screen=... })`（与主域其它覆盖性屏态一致）；或 BACK 在 Stats/Replay 显式 `restore_live_and_reset_rp()` + 回固定上层屏而非 `cancel_popup`；加 flow_test 端到端断言：GameSet 改 cfg→确认→☰→Stats→BACK→读 `jq.cfg` 属性仍为改后值。 |
| 4 | D2-N2 | `game60_offline_check.py:37-38` | 判据 binary 跑两遍，stdout 与 rc 来自不同执行，崩溃诊断丢失 | 合并为单次 `r = subprocess.run([GT], capture_output=True, text=True); out, rc = r.stdout, r.returncode`；加 `timeout=120` 防挂死；崩溃时打印 `r.stderr`。 |

> 修复优先级：#1（哈希基准 git 漂移，直接决定交付可核对性与提交卫生，git 层纯可复现）最高；#2（android 门禁 rc，决定 G1/G2 结论可信度，纯脚本可复现）次之；#3（屏态快照漏 begin_popup，用户设置静默回滚，纯逻辑可桌面 flow_test 回归）第三；#4（判据双跑，纯脚本）。均为 P1/P2，待人工核定；本轮无 P0（未做设备实测）。

---

## 七、方法论沉淀（本轮相对 ROUND_11 的改进）

1. **审计"审计修复"的更高一层**：ROUND_11 根治了 sync 脚本"失配静默假绿"（D2-N1），本轮不把"脚本已验证生效"当终点，而是追问"它回写的东西是什么、何时被 git 看到"——用 `git show <commit>:<file>` 逐提交比对两个被跟踪文档，抓到 82a00fff 的同提交内不一致（D8-N1）。延续"修后残留是新审计对象"，首次把对象指向"修复引入的同步行为与版本控制的交互"。
2. **判据脚本的"执行次数"核验**：不只看 game60 判据的断言逻辑，还看它怎么取数——发现 stdout 与 rc 来自两次独立 subprocess（D2-N2），"断言写得对"≠"取数来自同一次运行"。
3. **门禁的"缺失守卫"对照法**：把 rust_all.sh 的 android 编译段与 rebuild_rust_apk.sh 的同场景逐行对照，发现前者无 `rm -f "$SO"` / 无 rc 捕获而后者有（D2-N1）——同一工作区的两套脚本口径不一，是假绿的温床，而非孤立疏漏。
4. **屏态入口的"全量枚举"**：任务书点名 SCREEN×STAGE 交叉，不泛泛说"状态机有风险"，而是把进入 Replay/Stats 的 4 个入口（Game 终局 / 钩子 / IngameMenu / Stats）逐一核对 begin_popup 调用，定位到 Stats 两入口的遗漏（D9-N1）及具体的 cfg 回滚实链。
5. **正面核验与撤回计入**：cfg 五开关、Replay 边界、EventCounter 映射三组初疑，逐项代数/调用链核验后撤回（W-01~W-03），并显式登记 Replay 无走子死路 / Game-Over ☰ 可达等正面观察，避免下一轮重复开挖。
6. **诚实 NEW 数量**：前 11 轮累计 ~87 持续项，本轮可复现的新问题仅 7 条（P1×2 / P2×3 / P3×2，见 §四），如实标注而不编造；105 候选主要由持续项 + 跨域重复构成，符合「挖不到如实标注，绝不编造凑数」的纪律。

---

## 父会话核验结论（待填）

> 本段由父会话在逐条打开当前文件核验后填写（本子代理不预写结论）。

---

## 父会话核验结论（2026-11-24）

逐条打开当前文件核验，7 条 NEW：2 条 P1 根治 + 3 条 P2 修 + 2 条 P3 注释修正。

| 编号 | 发现 | 核验 | 处理 |
|---|---|---|---|
| D8-N1 (P1) | 哈希基准非确定性+git 跟踪+G4 末段回写时序竞态→HEAD 两文档漂移（82a00fff 实证 MANIFEST=5debbb58/INDEX=23a8e943） | ✅ 坐实 | 已修（提交门禁方案）：新增 hash_baseline_consistency_check.py 校验三处（实算=MANIFEST=INDEX）一致，挂 G4 sync 后作流程出口 + 装 .git/hooks/pre-commit 防提交竞态（仅涉及基准文档时校验）。实测：一致 rc=0、改 INDEX 漂移 rc=2 报错→阻断 |
| D2-N1 (P1) | rust_all.sh android 门禁只 grep 'error:'，不查 cargo rc + 不删旧 so→非该文案失败凭旧 so 14 符号假 PASS | ✅ 坐实 | 已修：对齐 rebuild 脚本——rm -f 旧 so + 捕获 BUILD_RC + 判据加 rc==0 && -f so。实测：故意语法错误→`FAIL android rc=101 ... so_exists=no` 正确阻断，不再假 PASS |
| D9-N1 (P2) | Stats→Replay / ☰→Stats 两入口漏 begin_popup，BACK 用陈旧 cfg_snap 静默回滚用户规则开关 | ✅ 坐实 | 已修：两入口补 begin_popup（Stats→Replay 在 rewind 前快照，与 Game→Replay 一致）；flow_test 加 cfg 快照恢复断言（GameSet 改 cfg→覆盖屏→BACK→cfg 保持） |
| D2-N2 (P2) | game60_offline_check binary 跑两遍，stdout/rc 不同源 | ✅ 坐实 | 已修：合并单次 subprocess.run，out/rc 同源 |
| D6-N1 (P2) | gate_G4 sync 与装机成功耦合，rebuild exit 1 时 sync 不执行 | ✅ 坐实 | 已修：rebuild rc 先存，无论成败都 sync（APK 存在即同步），最后返回 rebuild 失败信号；sync/校验失败单独阻断 |
| D3-N1 (P3) | state.rs cfg「开局快照语义」注释与 SPEC §2「实时全局值」相反 | ✅ 坐实 | 已修：注释更正为实时值，快照由 Ui::cfg_snap 负责 |
| D10-N1 (P3) | replay_act 标签 restored 语义反转 | ✅ 坐实 | 已修：`if restored {"back_restored"} else {"back"}` |

**核验后计数修正**：真问题 94 中 7 条即时修，余 87 待修/队列（多为持续项）；撤回 3 条成立（cfg 五开关 / Replay 边界 / EventCounter 映射）。

**回归**：全流程 G0-G7 全 PASS；clippy 0 警 + android 0 警 + cargo test 121/6/1/8 全绿 + flow_test 含新 cfg 断言 PASS。D2-N1 假绿根治实证（故意编译错误正确 FAIL）；D8-N1 门禁实证（一致 rc0/漂移 rc2）。

**设计定案**：哈希基准采用"提交门禁校验三处一致"而非"基准不入库/确定性构建"——保留 MANIFEST 入库白名单（AGENTS.md R21 设备侧核对用途），用 G4 出口门禁 + pre-commit hook 双重防时序竞态。
