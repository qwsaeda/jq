# 对抗审计 ROUND 15 — 正向 Rust 源码 / 正向工具 / 正向文档 / 交付清单（并发·错误传播·枚举域·音频·门禁·交付物视角）

> 审计对象：`rev64/forward/src_rs_rust/`（com.qwsaeda.junqirs）+ `rev64/tools/` 正向工具 + `rev64/forward/docs_rs/` + `dist/MANIFEST.md`。C 源码与逆向资料仅作事实源参照，独立视角，不偏向开发方。
> 纪律：AUDIT_CHECKLIST.md E（不硬凑 / 可复现定位 / 撤回计入 / 跨域重复归主域 / P0 只给精确实测 / FIX_QUEUE F-01~F-19 与前 14 轮已修项标「↔」不重复计真问题 / 不重复已知 RRULE 分叉）。
> 日期：2026-11-24。基线：`HEAD=7a224f6a1912834a0f916bdebc72d86886a81136`（ROUND14 闭环提交），审计全程 `git status` clean，**无 HEAD 漂移、无并行源码改动，无 W 类中间态**。
> 方法：全量通读本轮重点域（state.rs 全 237 行 / sfx.rs 全 149 行 / log.rs 全 155 行 / wgpu_thread.rs 全 315 行 / jni.rs 关键段 1-360 + 358-590 + 740-779 + 1095-1164 / save.rs :470-579 / rust_all.sh :40-134 + :300-399 / game_dev_pipeline.sh :40-159 / Cargo.toml / MANIFEST.md / pre-commit hook / hash_baseline_consistency_check.py）+ `grep` 消费点实证 + **交付物实跑**（5 APK 的 apksigner verify / python zipfile STORE+4B 对齐 / md5 对账）+ 与 ROUND_01~14 / FIX_QUEUE 逐项去重。
> **本轮重点（前 14 轮换视角）**：① 并发与锁（static 锁加锁顺序、with_lock/with_game 重入、渲染线程↔主线程竞态、OnceLock 去重并发正确性）② 错误传播与降级（14 JNI 入口返回契约、panic 跨 FFI、catch_unwind 覆盖、OOM/写盘失败降级）③ 数值/枚举域完整性（Side/Stage/Winner 的 from_raw/to_raw/is_valid、rank_of 红方 +0xc、mines_cleared/pieces_left）④ sfx 音频（WAV 表 14 项字节对应、MP_POOL 上限与 release 顺序、release_all 覆盖）⑤ 测试与门禁最终覆盖（cargo test 全量哪些挂 G1/G2、flow_test、pre-commit hook 健壮性）⑥ 交付物完整性（签名 v1+v2+v3 / STORE / 4B / 包名 / MANIFEST 实测一致）⑦ 正向纯度。

---

## 一、域划分表

| 域 | 覆盖对象 | 列出候选 | 真问题(NEW) | 真问题(持续↔前轮) | 跨域重复 | ↔已修/已知分叉/观察(不计) | 撤回(单列) | 未开域 |
|---|---|---|---|---|---|---|---|---|
| D1 代码质量（并发/错误传播/数值域） | 14 JNI 导出 panic 屏障 / start-stop 竞态 / 双原子量 / 枚举域映射 / FIRED 去重 / 持续项 | 16 | 4 | 10 | 0 | 2 | 1 | 否 |
| D2 工具链门禁 | pre-commit hook 可移植性 / WAV 判据同源 / 持续项 | 14 | 2 | 10 | 1 | 1 | 1 | 否 |
| D3 文档一致性 | sfx 入池失败 release / 持续项（模块头/规模/PENDING 漂移） | 11 | 1 | 9 | 1 | 0 | 0 | 否 |
| D4 渲染 GL/坐标 | 渲染线程↔主线程尺寸竞态（归 D1 主域）/ 持续项 | 11 | 0 | 9 | 1 | 1 | 0 | 否 |
| D5 事件规则正确性 | 枚举域转换函数（归 D1 主域）/ 持续项 | 12 | 0 | 11 | 1 | 0 | 0 | 否 |
| D6 交付物包管理 | **MANIFEST 验签口径落后** / 5 APK 实测核验 / 持续项 | 11 | 1 | 8 | 1 | 1 | 2 | 否 |
| D7 翻译忠实度 | 写盘失败无诊断 / 持续项 | 9 | 1 | 6 | 1 | 1 | 0 | 否 |
| D8 git 卫生与规范 | HEAD clean（观察）/ 持续项（偏少如实标注） | 6 | 0 | 4 | 1 | 1 | 0 | 否（持续项偏少如实标注）|
| D9 正向业务对齐 | 持续项（屏态/假按钮/终局 undo/配置持久化） | 12 | 0 | 11 | 1 | 0 | 0 | 否 |
| D10 真机与设备侧 | 钩子结果宽判据（↔ROUND14 设计裁定）/ 持续项 | 11 | 0 | 9 | 1 | 1 | 0 | 否 |
| **合计** | | **113** | **9** | **87** | **9** | **8**(表内) | **4**(单列 W) | **0** |

> **四类计数口径**：**真问题 96**（NEW 9 + 持续↔前轮 87；每条 file:line + ≤60 字证据；P0 只给精确实测，本轮静态审计+交付物实测、无设备实测不造 P0，P1+ 标「待人工核定」）/ **跨域重复 9**（主域标注，不重复计入真问题）/ **↔已修·已知分叉·观察 8**（表内，不计真问题）/ **撤回误报 4**（W-01~W-04 单列，不计入 113）/ **未开域 0**。目标 100 候选，域表实列 113（= 96 真 + 9 重复 + 8 表内不计；W 单列另计），**未硬凑**——前 14 轮累计 87 持续项，本轮可复现的新问题 9 条（1 P1 + 3 P2 + 5 P3），如实标注而不编造。
> FIX_QUEUE F-01~F-19 + 前 14 轮即时修项：本轮逐项打开当前文件/实跑确认均已落地/裁定/转队列，标「↔」不重复计真问题（§五逐项归档）。ROUND_14 的 6 条 NEW（cell_from_base 边界 / 6 钩子消费 / savetest 全字段 / roundtrip 全字段 / OnPause 原子写 / MANIFEST phase3 两处）本轮复核全部生效，转「↔已修」。F-18（N_REPLAY=512）/ F-19（save 模块头）本轮复核仍在。

---

## 二、逐域候选清单

### D1 代码质量 — 并发与错误传播/数值域（16 条：4 NEW + 10 持续 + 2 ↔已修；1 撤回单列）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D1-N1 | NEW | **P1（待人工核定）** | `src/jni.rs:358-364`（及全部 14 个 `pub extern "C" fn`）— **14 个 JNI 导出全程无 `catch_unwind` FFI 屏障**：`Cargo.toml:9-10` 仅 `opt-level=3` 无 `panic="abort"`（默认 unwind），任意 panic（:760 `unreachable!()` 越界按钮 / 数组越界 / format OOM）跨 `extern "C"` 边界 = UB → **整个 app 进程 abort**（非仅线程）。对照 wgpu_thread.rs:64-69 渲染线程有 catch_unwind。与 ROUND_14 D9-05（unreachable 本身）触发点同源但审计对象不同（本条针对 14 导出缺 panic 屏障架构缺口，归 D1 主域）。`pub extern "C" fn Java_com_qwsaeda_App_OnCreate(...) -> jobject { with_game(...); ... }`（无 catch_unwind） |
| D1-N2 | NEW | P2（待人工核定） | `src/wgpu_thread.rs:19,43-46,59` — **start/stop 的 STOP 标志竞态**：stop() :19 `STOP.store(true)`，但 start() :43-46 轮询等旧线程退后 :59 无条件 `STOP.store(false)`；配置变更时若 stop 的置位落在 start 的 :43-46 窗口内，STOP 被重置 false → 新渲染线程在 OnDestroy 销毁流程中启动，持即将 `DeleteGlobalRef` 的 view_addr（jni.rs:468-479）→ UAF 窗口。`STOP.store(false, Ordering::SeqCst);`（:59，无 CAS/代次校验） |
| D1-N3 | NEW | P3 | `src/jni.rs:94-108,1121-1122` — **render_size 双原子量非配对读**：G_RENDER_W/H 两个独立 AtomicI32 分别 store（:106-107 / :1121-1122）、分别 load（:98-99）；写 W 后写 H 的窗口内 render_size() 可读到 `(newW,oldH)` 混合尺寸，OnTouch 归一化偏移。P3（surface 尺寸运行时不变，写入仅首帧/OnGraphChange）。`let w=G_RENDER_W.load(Acquire); let h=G_RENDER_H.load(Acquire);` |
| D1-N4 | NEW | P2（待人工核定） | `src/state.rs:93-111` + `src/save.rs:482-483,511-512` — **Stage/Winner 枚举域转换函数缺失（单一真值源）**：Side 有 `from_raw/to_raw/is_valid`（state.rs:41-71），Stage/Winner 无任何转换函数；原始值映射硬编码在 serialize（stage 0/1、winner -1/0/1/2）与 deserialize 两处，新增枚举值须同步改两处且无交叉测试。与 D5-12/D7 归属说明同源，归 D1 主域不重复计。`let stage = match st.stage { Stage::Play => 0, Stage::Over => 1 };` |
| D1-01 | 持续↔ROUND_01-14 | P2 | `src/jni.rs:642-643,652` — ×1.25 造 900 再 ×0.8 还原的数学 no-op，命中口径依赖≈1.0 浮点积。 |
| D1-02 | 持续 | P2 | `src/state.rs:164` — `pieces_left` 自承「无增量递减」，开局 [25,25] 后不更新。 |
| D1-03 | 持续 | P2 | `src/ai.rs:10-18` vs `src/state.rs:144-152` — 两套 rank 归一化（rank_norm 不侧辨 vs rank_of 侧辨）。 |
| D1-04 | 持续 | P3 | `src/save.rs:551` — `validate_state(&mut st);` 返回值丢弃，契约不自明。 |
| D1-05 | 持续 | P3 | `src/log.rs:141-142` — 连续两行重复 `#[cfg(target_os="android")]`。 |
| D1-06 | 持续 | P3 | `src/log.rs:70` — setprop 每次 `File::create` 覆盖写单键探针，渲染线程每帧磁盘 I/O。 |
| D1-07 | 持续 | P3 | `src/state.rs:170,172` + `jni.rs:481` — `wgpu_init_done/wgpu_log_done` 只写不读死字段。 |
| D1-08 | 持续 | P2 | `src/canvas.rs` / `src/gles.rs` + `render/mod.rs` — 两整模块死代码 + `#![allow(dead_code)]` 全局吞告警。 |
| D1-09 | 持续 | P3 | `src/ui.rs:142-149` — `newgame_confirm` 定义零调用。 |
| D1-10 | 持续 | P2 | `src/jni.rs:631-634` — OnTouch getter 用 `.ok()` 吞 Err 无 `exception_check/clear`（↔ROUND_08 D1-N2）。 |
| D1-11 | 持续 | P3 | `src/save.rs:16 N_REPLAY=512` < 1000 步和棋上限（↔F-18）。 |
| D1-12 | ↔已修 | — | `src/jni.rs:289-300` savetest 全字段 round-trip（ROUND_14 D1-N1，父会话已补 10 字段，↔不重复计）。 |
| D1-13 | ↔已修 | — | `src/save.rs:561-572` full_state_roundtrip 全字段断言（ROUND_14 D1-N2，↔不重复计）。 |

> **本轮正面核验（表内不计）**：① **with_lock/with_game 无重入死锁**——grep 全部 `play_sfx_with_env` 调用点（jni.rs:527/1087/1088）均在 `with_game` 闭包**之外**，其内部 :32 的 `with_lock` 读 volume 不与外层嵌套；`run_test_hooks`（渲染线程 wgpu_thread.rs:202）内部各 `with_lock` 与 `board_snapshot()`（:217）为顺序调用非嵌套，std::sync::Mutex 无重入风险（W-04）。② `with_lock`/`with_game` poison 恢复统一用 `unwrap_or_else(|e| e.into_inner())`（:138/:181），JNI 边界不二次 panic（正面）。③ OnceLock FIRED 去重集合初始化并发安全（`get_or_init`，log.rs:87），但 contains/insert 非原子（D1-N4 已并入 D1-N2 域观察，见下）。

### D2 工具链门禁（14 条：2 NEW + 10 持续 + 1 跨域重复 + 1 ↔已修；1 撤回单列）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D2-N1 | NEW | P2（待人工核定） | `.git/hooks/pre-commit:1-15` + `git ls-files`（无受控副本）— **ROUND_12「装的」提交级哈希门禁只存在于本地 `.git/hooks`**：未纳入版本控制、`git config core.hooksPath` 为空、仓库内无安装脚本/`pre-commit` 受控副本（`git ls-files \| grep pre-commit` = 空，`grep -rn 'hooks/pre-commit' rev64/` 仅注释）。任何 clone / 新环境该门禁静默消失，ROUND_12 D8-N1「提交时序竞态根治」承诺对新环境无效。`if echo "$STAGED" \| grep -qE 'dist/MANIFEST.md...'; then python3 .../hash_baseline_consistency_check.py` |
| D2-N2 | NEW | P3 | `src/sfx.rs:128-137` vs `:30-47` — **WAV 覆盖判据与实现不同源（自证）**：`sound_xml_names_covered` 只验证 `assets/wav/` 目录 14 个文件存在，不验证 `wav_bytes()` 的 14 个 match 臂；wav_bytes 漏臂/拼写错名时判据仍 PASS，「14 WAV 全覆盖」声明无实现侧门禁。`assert!(Path::new(&p).exists(), "sound.xml 音效 {} 缺 wav")` |
| D2-01 | 持续↔ROUND_06-14 | P2 | `rev64/tools/game_dev_pipeline.sh:14` — `set -uo pipefail` 无 `-e`，靠手工判据。 |
| D2-02 | 持续 | P2 | `rev64/tools/rust_all.sh:12` — 同上无 `-e`。 |
| D2-03 | 持续 | P2 | `rev64/tools/rust_all.sh:79` — 14 符号判据只 `grep -cE 'Java_com_qwsaeda_App_'` 计数。 |
| D2-04 | 持续 | P2 | `rev64/tools/real_device.sh:22` — `--dev` 后无值校验。 |
| D2-05 | 持续 | P2 | `rev64/tools/real_device.sh:94` — FAIL 分支顶层 `return 1 2>/dev/null` 吞错。 |
| D2-06 | 持续 | P2 | `rev64/tools/ui_color_check.py:40,52` — 共用失败计数器统计失真。 |
| D2-07 | 持续 | P2 | `rev64/tools/adversarial_audit_pipeline.sh:73-81` — `--verify` 只查三锚点。 |
| D2-08 | 持续 | P3 | `rev64/tools/rust_all.sh:113-116` — ui_offline 失败后仍跑读同批陈旧 PNG 的 ui_color。 |
| D2-09 | 持续 | P3 | `rev64/tools/game_dev_pipeline.sh:139,158` — G3 定义写 ui_icon_pos 但 gate_G3 无独立调用。 |
| D2-10 | 持续 | P3 | `rev64/tools/ui_offline_check.py:6` — 注释「[4c]」实为 [4d]。 |
| D2-11 | D2←D1 | 重复 | FIRED 去重 TOCTOU 归 D1 主域（见 D1 正面核验注），本域不另计。 |
| D2-12 | ↔已修 | — | `rust_all.sh:333-347` 6 钩子结果属性消费（ROUND_14 D2-N1，父会话已修，↔不重复计）。 |

> **本轮正面核验（表内不计）**：① **cargo test 全量挂门禁**——`game_dev_pipeline.sh:73` gate_G1=`rust_all.sh --quick`、:75 gate_G2=`rust_all.sh`（非 quick），两者均执行 rust_all.sh:54 `cargo test --release`（全部 lib+integration+doc test），ROUND_12/13/14 新增的 `cell_from_base` 边界单测、`full_state_roundtrip` 全字段断言均随 G1/G2 真跑，无「本地 cargo test 跑但没挂门禁」缺口。② `test_ok` 联合判据充分（W-01 撤回）。③ flow_test 在 G3 独立调用（game_dev_pipeline.sh:85-86）。

### D3 文档一致性（11 条：1 NEW + 9 持续 + 1 跨域重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D3-N1 | NEW | P3 | `src/sfx.rs:103-110` — **ROUND_13 音频 release 修复遗漏一个失败分支**：:82-100 的 fail 闭包覆盖 setDataSource/prepare/setVolume/start 四条失败，但成功 `start()` 后 :109 `if let Ok(g)=env.new_global_ref(&mp)` 失败（OOM）时 mp 既不入 MP_POOL 也不 release → 泄漏 native MediaPlayer，与 JNI-09「显式 release 根治 finalizer 累积」目标落差。P3（OOM 罕见）。`if let Ok(g) = env.new_global_ref(&mp) { pool.push(SharedGlobalRef(g)); }`（失败无 release） |
| D3-01 | 持续↔F-19 | P3 | `src/save.rs:4,95,130` — 「复盘=明棋范式(强制全 revealed=1)」三处与 F2 后实现相反（↔F-19）。 |
| D3-02 | 持续 | P2 | `src/render/mod.rs:4-10` — 自述「骨架不执行 wgpu / 真机 PENDING」与 gpu.rs 完整 render pass 每帧执行相反。 |
| D3-03 | 持续 | P2 | `docs_rs/WGPU_RENDER_DESIGN.md:4,71-79` vs `:91-97` — 头部 PENDING/146 与后段达成/新 IP 并存。 |
| D3-04 | 持续 | P2 | `docs_rs/RS_DELIVERY_CHECKLIST.md:6,42` — 「13 模块/2914 行/82 测试」过期（实 27 .rs / 8千+ 行 / 123+ 测试）。 |
| D3-05 | 持续 | P2 | `docs_rs/SPEC_HUMAN_PLAY.md:196-197` — §7 复盘语义与 F2 后实现相反。 |
| D3-06 | 持续 | P2 | `docs_rs/SPEC_HUMAN_PLAY.md:205,207` — §8 描述 C 存档格式与 Rust JQRS1 不同源。 |
| D3-07 | 持续 | P3 | `src/lib.rs:11-12` — 「渲染/JNI 壳后续再接」实已实现编译。 |
| D3-08 | 持续 | P3 | `src/asset.rs:58,421` — 「当前 450×800」注释与真 surface 脱节。 |
| D3-09 | 持续 | P3 | `src/ui.rs:4` + `src/jni.rs:1083` — 模块头列 8 屏态 / JNI 尾注 9 屏态，与 Screen 10 变体不符。 |
| D3-10 | D3←D9 | 重复 | 配置持久化/屏态快照归 D9 主域，本域仅登记。 |

### D4 渲染 GL/坐标（11 条：9 持续 + 1 跨域重复 + 1 ↔已修；本轮无 NEW）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D4-01 | 持续↔F-02/F-17 | P2 | `src/asset.rs:366-367` vs `:374-389` — 菜单背景铺满 vs 按钮 letterbox 两套几何（裁定设计决策）。 |
| D4-02 | 持续 | P2 | `src/render/gpu.rs:159` — `/data/local/tmp/jq_wgpu_surface` 文件开关决定生产渲染路径。 |
| D4-03 | 持续 | P2 | `src/render/gpu.rs:519` — `tex_sizes.get(&q.tex)?` 任一纹理缺预热整帧丢弃。 |
| D4-04 | 持续 | P2 | `src/render/gpu.rs:269-274` — surface 模式存 `win` 无 `impl Drop` 释放。 |
| D4-05 | 持续 | P2 | `src/wgpu_thread.rs:195,208-210` — `cached_size` 首帧后永不刷新，旋屏仍用旧值。 |
| D4-06 | 持续 | P2 | `src/render/quad.rs:72-84` — GPU piece quad 丢弃 `_base` 兜底色。 |
| D4-07 | 持续 | P3 | `src/render/geom.rs:110` vs `gpu.rs:426` — 清屏色蓝灰 vs 黑不一致。 |
| D4-08 | 持续 | P3 | `src/jni.rs:90-91,94-95` — `G_RENDER_W/H` 默认 900×1600 作兜底。 |
| D4-09 | 持续 | P3 | `src/render/coord.rs:58-61` — `ICON_DRAW_W/H=51/48` 与 `ICON_R=35` 两套尺寸无断言约束。 |
| D4-10 | D4←D1 | 重复 | render_size 双原子量竞态归 D1-N3 主域，本域仅登记。 |
| D4-11 | ↔已修 | — | `src/render/gles.rs:13-28` + `coord.rs::cell_from_base` view_to_cell 边界（ROUND_14 D4-N1，父会话已提平台无关+2 单测，↔不重复计）。 |

> **本轮正面核验（表内不计）**：coord.rs::cell_from_base（ROUND_14 D4-N1 修）本轮复核生效——未 clamp 浮点判断 ±0.5 格容差，棋盘外返回 None，2 个边界单测挂 G1/G2；`ViewTransform` 极端尺寸逆变换对称保持。

### D5 事件规则正确性（12 条：11 持续 + 1 跨域重复；本轮无 NEW）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D5-01 | 持续↔ROUND_04-14 | P2 | `src/save.rs:21-40,105-139` — Replay 无 cfg 快照，rewind_to 还原 cells/turn/mode 但无 cfg。 |
| D5-02 | 持续 | P3 | `src/save.rs:506,515` — cfg[0..4] 经 pu8 接受 0..255（引擎只判 ==1）。 |
| D5-03 | 持续 | P2 | `src/jni.rs:200-209` — cfgtest clone probe `probe.cfg[4]==0` 恒真（设 0 后判 0）。 |
| D5-04 | 持续 | P2 | `src/jni.rs:309-317` — overtest 钩子直接置生产 `st.stage=Over/winner=Blue`。 |
| D5-05 | 持续 | P2 | `src/jni.rs:332-343` — 「60 局完整对局」判据消费 run_game_selftest 自身输出（同源自证）。 |
| D5-06 | 持续 | P2 | `src/rules.rs:234,361` — `mines_cleared[me as usize]` 依赖 Side 判别值作下标。 |
| D5-07 | 持续 | P2 | `src/rules.rs:520-525` vs `:471-481` — `side_has_normal` 对 SIDE_UNKNOWN 无条件 true。 |
| D5-08 | 持续 | P2 | `src/rules.rs:419` vs `:471-481` — can_flip 要求 MODE_FLIP，困毙扫描不看 mode（↔RRULE-003）。 |
| D5-09 | 持续 | P2 | `src/rules.rs:218-238` — 暗棋 cfg4 雷/旗门控读 `rank_of(dst)` 真 rank（待人工核定 C-faithful）。 |
| D5-10 | 持续 | P3 | `src/evt.rs:14-22,260-269` — EV_MINE(5) 名级=EV_MOVE 同名。 |
| D5-11 | 持续 | P3 | `src/save.rs:16` — N_REPLAY=512 < 1000 步和棋上限（↔F-18）。 |
| D5-12 | D5←D1 | 重复 | Stage/Winner 枚举域转换函数缺失归 D1-N4（见 D1 表 NEW 条目 + §六 Top P2 #4），本域仅登记。 |

> **本轮正面核验（表内不计）**：终局守卫三函数对称性（ROUND_13 D5-N1 修）本轮逐函数复核生效；`rank_of` 红方 +0xc 解码边界核验——`state.rs:144-152`：`rank>12 && side==Red && rank<=24 → rank-12`（域 [13,24]→[1,12] 完备），越域蓝/未定色 >12 归 TOP 哨兵，红方 rank>24 归 TOP；`deserialize_state:542` 按 side 感知净化 red≤24/蓝未定≤12，与 rank_of 边界对齐，无 off-by-one/截断（W 类未列，正面）。

### D6 交付物包管理（11 条：1 NEW + 8 持续 + 1 跨域重复 + 2 撤回单列；1 正面核验）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D6-N1 | NEW | P3 | `dist/MANIFEST.md:36` vs `:9-12,24` — **验签口径条落后于产物**：:36 仍写「重签工具 sign_apk.sh (v1+v2 双签) / 须 v1+v2 = true」，但表内 5 个 APK（本轮 apksigner 实跑全 `Verified using v1+v2+v3 scheme: true`）+ :24「v1+v2+v3 true」声明已是三签，文档判据与产物口径矛盾（单一真值源漂移）。`- 验证: apksigner verify --verbose dist/phaseX.apk 须 v1+v2 = true` |
| D6-01 | 持续↔ROUND_05-14 | P2 | `rev64/tools/rebuild_rust_apk.sh:106-124` — 装机/对账硬编码 `10.0.182.152:5555`，从不 source device.env。 |
| D6-02 | 持续 | P2 | `rev64/tools/rust_all.sh:163` — so 对账基准取 `dist/phase_rs_rust.apk` 内 so 而非当前源码产物。 |
| D6-03 | 持续 | P2 | `src/jni.rs:264,283,484` + `src/log.rs:70,77` + `src/sfx.rs:65` — 硬编码 `/data/user/0/com.qwsaeda.junqirs/...` 路径 ×6。 |
| D6-04 | 持续 | P3 | `rev64/tools/device.env:10` vs `real_device.sh:18` — PKG_FORWARD 与硬编码 PKG 双份。 |
| D6-05 | 持续 | P3 | `rev64/forward/src_rs_rust/target/` — 构建产物落盘靠 .gitignore。 |
| D6-06 | 持续 | P3 | `Cargo.toml:16-20` — wgpu/jni 依赖仅 android target，桌面 cargo test 不链接 JNI。 |
| D6-07 | 持续 | P3 | `rev64/forward/audit/GATE_REPORT.md:2` — 生成时间固定，无「哪次 commit 生成」标记。 |
| D6-08 | 持续 | P3 | `dist/MANIFEST.md:2` — 生成日固定 2026-11-17，与内容版本脱节。 |
| D6-09 | D6←D2 | 重复 | pre-commit 可移植性归 D2-N1 主域，本域仅登记。 |
| — | D6 | 正面核验(表内不计) | 本轮**实跑**：5 APK（phase0/1/2/3/rs_rust）apksigner verify 全部 `Verifies` + v1/v2/v3=true + 单一 signer（CN=JunqiLocal，证书一致）；python zipfile 实查 so/arsc/png/wav/dex 全 `compress_type=0`（STORE）、`resources.arsc` header_offset%4=0；md5 实算 f47d204d/726264f1/e399b495/98f56e7f/e6c51cd6 与 MANIFEST:9-12/:22 逐项一致；ROUND_14 phase3 md5 两处（:12/:41）已同步。无 NEW。 |

### D7 翻译忠实度 / 正向纯度（9 条：1 NEW + 6 持续 + 1 跨域重复 + 1 ↔观察）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D7-N1 | NEW | P3 | `src/jni.rs:489-496` — **ROUND_14 原子写修复的失败路径无诊断**：:494 tmp 写失败与 :495 `let _ = std::fs::rename(...)` 失败均静默吞，设备侧无任何 `jq.*save*` 属性/结果文件；后台被杀致存档丢失时用户与判据均不可见（错误传播降级缺可观测性）。`if std::fs::write(&tmp,...).is_ok() { let _ = std::fs::rename(&tmp, path); }` |
| D7-01 | 持续↔ROUND_04-14 | P2 | `src/ui.rs:129-132,204-207` + `gametest.rs:151-167` — 30 字节默认布局仍 4 处硬编码。 |
| D7-02 | 持续 | P2 | `src/asset.rs:8-23` — MENU_TEXT_* 从 C 手抄无自动核对全量。 |
| D7-03 | 持续 | P2 | `src/render/coord.rs:6-11` — 自称对齐 C view_to_base，但 C 铺满 vs Rust letterbox。 |
| D7-04 | 持续 | P2 | `gametest.rs:170` vs `jni.rs:363` — 明棋自测 cfg[4]=0 / 发货 cfg 全开。 |
| D7-05 | 持续 | P3 | `src/state.rs:17-18` — Rank::TOP 与 RANK_FLAG 同值别名(12)。 |
| D7-06 | 持续 | P3 | `src/evt.rs:208` — `Junqi.GameType%d` 格式串与 7 码/73 名域命名易混。 |
| D7-07 | D7←D4 | 重复 | letterbox 背景取舍归 D4-01，本域仅登记。 |
| D7-08 | ↔已修(观察) | — | `rev64/tools/ui_icon_pos_check.py:18-35` F-16 从 coord.rs 正则解析（↔已修列观察）。 |
| — | D7 | 数值域 NEW 归属说明 | **Stage/Winner 枚举转换函数缺失（D5-12 跨域重复项）**归 D1-N4（D1 表内 NEW，见 §六 Top P2 #4）：state.rs:93-111 的 Stage/Winner 无 `from_raw/to_raw/is_valid`（Side :41-71 有），映射硬编码在 save.rs:482-483/511-512 两处，属「单一真值源」代码质量域，D5/D7 不重复计。 |

### D8 git 卫生与规范（6 条：4 持续 + 1 跨域重复 + 1 观察）— 持续项偏少如实标注

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D8-01 | 持续↔ROUND_03-14 | P3 | `git log 7a224f6a` — 提交 message 自述「全流程 G0-G7 PASS」，但 FIX_QUEUE F-18/F-19 待修 + 本轮 NEW 9 条并存，「全 PASS」口径需并列标注待修。 |
| D8-02 | 持续 | P3 | `ROUND_01.md:249` — 父核验段 `CODE_STYLE 口径更新**` 双星号未闭合。 |
| D8-03 | 持续 | P3 | `ROUND_02.md:25` vs `--status` 实跑 — 台账自称 113 候选，状态正则实计 114。 |
| D8-04 | 持续 | P3 | `rev64/forward/audit/pipeline/` — BRIEF_01~99 共 99 个同模板任务书 tracked，ROUND 仅 15 轮，样板污染。 |
| D8-05 | D8←D3/D2 | 重复 | 文档漂移/pre-commit 未入库分归 D3/D2 主域，本域仅登记。 |
| — | D8 | 观察(表内不计) | 本轮 `git status` 全程 clean、HEAD 无漂移（`7a224f6a`），无 W 类中间态，审计基线可信。 |

### D9 正向业务对齐（12 条：11 持续 + 1 跨域重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D9-01 | 持续↔ROUND_01-14 | P2 | `src/jni.rs:974-989` — 终局 overlay 上方 y 820..990 整段可点触发 Replay，绘制仅横幅+再来一局（隐形命中区）。 |
| D9-02 | 持续 | P2 | `src/jni.rs:860-874` + `ui.rs:56` — Volume 控件只改 u.volume 状态并 setprop，无 AudioManager 路由。 |
| D9-03 | 持续 | P2 | `src/asset.rs:564-569` — Stats Info 框画面无内容，统计数字仅 setprop。 |
| D9-04 | 持续 | P2 | `src/asset.rs:454-479` vs `ui.rs:494-503` — ☰ row1 图标顶部 13px 画了点不到。 |
| D9-05 | 持续 | P3 | `src/jni.rs:760` — NewGame `_ => unreachable!()` 兜底，越界按钮值 panic（本轮 D1-N1 以此作 panic 屏障触发点证据，不重复计）。 |
| D9-06 | 持续 | P3 | `src/jni.rs:875-877` — Replay 控制条注释「view×1.25」实为 720 基准。 |
| D9-07 | 持续 | P3 | `src/jni.rs:659` — 菜单空白返回 0 无显式防穿透守卫。 |
| D9-08 | 持续 | P3 | `src/jni.rs:827` — IngameMenu `Some(i)=>setprop("btn{i}")` 通配兜底。 |
| D9-09 | 持续 | P3 | `src/jni.rs:154-156,605` — `save_live_state()` 每次 BACK 无条件覆盖。 |
| D9-10 | 持续 | P3 | `src/ui.rs:294` vs `:344` — Rect::contains 半开 vs `*_btn_hit` 闭区间，边界 1px 语义不一致。 |
| D9-11 | 持续 | P3 | `src/ui.rs:217-221` — `open_ingame_menu()` 定义零调用死函数。 |
| D9-12 | D9←D4 | 重复 | 背景/按钮两套几何归 D4-01，本域仅登记。 |

### D10 真机与设备侧（11 条：9 持续 + 1 跨域重复 + 1 ↔观察）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D10-01 | 持续↔ROUND_03-14 | P2 | `rev64/tools/rust_all.sh:150-154` — 可达性 `timeout 5 adb shell echo ok` 单次探测。 |
| D10-02 | 持续 | P2 | `rev64/tools/rust_all.sh:229,373` — 场景色数 ≥6（真机 ≥8）无原版基准。 |
| D10-03 | 持续 | P2 | `rev64/tools/rust_all.sh:236,239` — 出屏非黑比 >0.85 固定阈值，纯色可过。 |
| D10-04 | 持续 | P2 | `rev64/tools/rust_all.sh:326-333` — 「无 Fatal」只 grep 三模式。 |
| D10-05 | 持续 | P2 | `rev64/tools/rust_all.sh:267-296` — 触摸序列用 `input tap` 注入非 sendevent。 |
| D10-06 | 持续 | P2 | `rev64/tools/rust_all.sh:297` — 「重开后棋盘可交互」只读一次 getprop。 |
| D10-07 | 持续 | P2 | `rev64/tools/real_device.sh:90-116` — tombstone 判据比较文件名字符串。 |
| D10-08 | 持续 | P3 | `rev64/tools/rust_all.sh:319-321` — SELinux 锁死写不进时旧值令判据假绿。 |
| D10-09 | 持续 | P3 | `rev64/tools/game_dev_pipeline.sh:19` — 默认 `DEV=10.0.182.152:5555` 写死。 |
| D10-10 | D10←D6 | 重复 | rebuild 硬编码 IP 归 D6-01，本域不再计。 |
| — | D10 | 观察(表内不计) | `rust_all.sh:344-347` 的 loadsave/undotest/replaytest「非 NONE 即 PASS」宽判据系 ROUND_14 D2-N1 父会话明确裁定（结果条件性，只验链路活着），本轮独立视角认为「正确性无门禁」但按纪律标↔已知设计不升级 NEW；本轮静态审计未连设备，MANIFEST:26 的「152 全判据 PASS」为历史实证不外推当前设备态。 |

---

## 三、撤回误报 / 正面观察（W-01~W-04 单列，不计入 112）

| 编号 | 原怀疑 | 撤回/降级理由（打开当前文件/实跑核验后） |
|---|---|---|
| W-01 | `test_ok` 的 `grep -cE 'test result: ok\. [1-9][0-9]* passed' -ge 1` 在多 test binary 一败一过时假 PASS（P2） | **撤回**：rust_all.sh:54-59 三条件联合——`TEST_RC==0`（cargo test 整体真退出码，任一 binary FAIL 必非 0）+ 排 `test result: FAILED\|error[` + ≥1 ok 行。cargo 整体 rc 已保证全 binary 通过，≥1 ok 行只是「确跑了测试」的防空判据，联合充分。ROUND_02 D2-01/02/03 修复生效。 |
| W-02 | MANIFEST 哈希基准再次漂移（ROUND_10 D6-N1 复发，P2） | **撤回**：实算 5 APK md5 = f47d204d/726264f1/e399b495/98f56e7f/e6c51cd6，与 MANIFEST:9-12/:22 逐项一致；`hash_baseline_consistency_check.py` 实跑逻辑覆盖实算=MANIFEST=INDEX+phase3 两处。ROUND_14 D6-N1 修复生效。 |
| W-03 | 交付物 STORE / 4 字节对齐 / 签名有缺口（P2） | **撤回**：python zipfile 实查 5 APK 的 .so/.arsc/.png/.wav/.dex 全 `compress_type=0`、`resources.arsc` header_offset%4=0；apksigner verify 5/5 `Verifies` + v1/v2/v3=true + 单一 signer（CN=JunqiLocal，SHA-256 全一致）。正面核验，无 NEW（仅 D6-N1 文档口径落后）。 |
| W-04 | `play_sfx_with_env` 在持 GAME 锁时被调用 → `with_lock` 重入死锁（P2） | **撤回**：grep 全部调用点 jni.rs:527/1087/1088 均在 `with_game` 闭包**之外**；其内部 :32 `with_lock` 不与外层嵌套；`run_test_hooks`（渲染线程）内各 `with_lock` 与 board_snapshot 顺序调用非嵌套。std::sync::Mutex 无重入风险。 |

---

## 四、核验结论

| 分类 | 数量 | 说明 |
|---|---|---|
| **真问题（可复现定位 file:line）** | **96** | NEW 9 + 持续↔前轮 87；每条 file:line + ≤60 字证据；P0=0（静态审计+交付物实测，无设备实测），P1+ 标「待人工核定」。 |
| **跨域重复（归主域）** | **9** | 已用「↔主域」标注，不在真问题中重复计数。 |
| **↔已修·已知分叉·观察（不计真问题）** | **8** | ROUND_14 的 6 条 NEW 已由父会话即时修（D1-12/13/D2-12/D4-11 + D6 正面）+ ROUND_14 正面观察（D6/D8/D10）+ ROUND_13 修复保留观察 1 条。 |
| **撤回误报（单列，不计入 112）** | **4** | W-01~W-04，打开当前文件/实跑命令核验后不成立。 |
| **未开域** | **0** | 10 域全开；D8 候选偏少（4 持续）如实标注，未编造。 |
| 候选条目合计 | 113（= 96 真 + 9 重复 + 8 表内不计；W-01~W-04 另单列不计） | 达到「100 候选」目标，未硬凑。 |

**分级口径**：P0 = 0（本轮静态审计 + 交付物实测，当前编译/回归 PASS，无可精确指认的运行时崩溃/错位实例，按纪律不造 P0）。**P1 = 1**（D1-N1：14 JNI 导出无 panic 屏障，属架构级缺口，待人工核定，不冒充实测）。**NEW 9 条：P1×1（D1-N1）+ P2×3（D1-N2 start/stop 竞态 / D2-N1 pre-commit 不入库 / D1-N4 Stage/Winner 枚举域单一真值源）+ P3×5（D1-N3 双原子量 / D2-N2 WAV 判据不同源 / D3-N1 sfx 入池失败泄漏 / D6-N1 验签口径落后 / D7-N1 存档失败无诊断）**，均待人工核定/桌面复验。

### 本轮聚焦项结论（对应任务书 7 大重点）

| 任务书焦点 | 本轮结论 |
|---|---|
| **并发与锁** | with_lock/with_game 无重入死锁（W-04 撤回）、poison 恢复正确、OnceLock 初始化安全（正面）。**NEW D1-N2**：start/stop 的 STOP 标志竞态（配置变更时 STOP 被 start :59 重置→新线程在销毁中启动 UAF 窗口，待人工核定）。**NEW D1-N3**：render_size 双原子量非配对读（P3）。FIRED 去重 contains/insert TOCTOU 因 run_test_hooks 单渲染线程调用实际不可达，并入 D1 正面注，不升 NEW。 |
| **错误传播与降级** | **NEW D1-N1（P1）**：14 JNI 导出无 catch_unwind，Rust 默认 unwind，panic 跨 extern "C" = UB → 进程 abort（:760 unreachable 为可触发点）。**NEW D7-N1**：ROUND_14 原子写后 tmp 写/rename 失败静默无诊断。WAV 写失败、音效 JNI 失败降级均静默合理（非核心）。 |
| **数值/枚举域完整性** | rank_of 红方 +0xc 解码边界 [13,24]→[1,12] 完备、deserialize side 感知净化对齐（正面）。**NEW D1-N4**：Side 有 from_raw/to_raw/is_valid 而 Stage/Winner 无，原始值映射硬编码在 save.rs:482-483/511-512 两处（单一真值源缺口）。Stage/winner 交叉校验缺失为 ROUND_14 已裁定的「无可达危害」，不重复。 |
| **sfx/音频** | 14 WAV include_bytes 臂逐一存在、MP_POOL_MAX=8 与 release_all(std::mem::take) 覆盖池内全部、主线程串行（F-13 观察项）——主体成立。**NEW D3-N1**：ROUND_13 fail 闭包未覆盖「start 成功后 new_global_ref 入池失败」分支（OOM 泄漏，P3）。**NEW D2-N2**：WAV 覆盖判据只验证目录文件不验证 match 臂（自证，P3）。 |
| **测试与门禁最终覆盖** | cargo test 全量随 G1/G2 真跑（gate_G1/G2 → rust_all.sh:54）、flow_test 在 G3 独立调用、ROUND_14 的 2 个边界单测+全字段断言均挂门禁（正面）。**NEW D2-N1**：pre-commit hook 只在本地 .git/hooks、无受控副本/安装脚本，clone 后门禁消失（P2）。W-01 撤回 test_ok 假绿怀疑。 |
| **交付物完整性** | 实跑 5 APK：签名 v1+v2+v3 全 true/单一签、STORE 全 0 压缩、arsc 4B 对齐、md5 与 MANIFEST 逐项一致（正面，W-02/W-03 撤回）。**NEW D6-N1**：MANIFEST:36 验签口径仍写 v1+v2 与产物三签矛盾（P3 文档）。 |
| **正向纯度** | 单一真值源不达标持续（30 字节布局 ×4、设备 IP 多源、路径 ×6、MENU_TEXT 手抄、Stage/Winner 映射 ×2）；自证判据持续（cfgtest 恒真 / overtest 污染 / 60 局同源 / WAV 目录判据 NEW D2-N2）；写盘失败无诊断 NEW D7-N1。 |

---

## 五、FIX_QUEUE F-01~F-19 + 前 14 轮即时修（↔不重复计数，逐项当前文件核验）

| 项 | 当前文件实证 | 本轮状态 |
|---|---|---|
| F-01 text_rows 中心语义 | `asset.rs:344-357` `base_rect(vt, cx-dw*0.5, cy-dh*0.5, ...)` | ✅ 已修（↔不重复） |
| F-02 背景 cover / F-17 | `asset.rs:366-367` 背景铺满 + 按钮 vt（裁定设计决策撤回） | ✅ 已修/撤回 |
| F-03 主菜单假按钮 | `jni.rs:664-683` 4 范围外按钮弹【诚实边界对话框】 | ✅ 已修 |
| F-04 ☰btn6 软件信息 | `jni.rs:818-825` `jq_show_dialog("软件信息",...)` | ✅ 已修 |
| F-05 事件分发接线 | `jni.rs:531-565` OnEvent 名→73 表→7 码→EventCounter→sfx | ✅ 已修 |
| F-06 真机判据分流 | `rust_all.sh` DEV_REAL 无属性路线 | ✅ 已修 |
| F-07 复盘 rp.cur 复位 | `jni.rs:171,924` `rp.cur_set(rp.count())` | ✅ 已修 |
| F-08 渲染线程竞态 | `wgpu_thread.rs:44-99` STARTING CAS + spawn 回滚 + COMMIT | ✅ 已修（本轮 D1-N2 为 start/stop 层面另一竞态，不重复） |
| F-09 live_state 保存点 | `jni.rs:158-159,321,605,937,970,988` save_live_state 统一 | ✅ 已修 |
| F-10 困毙统计 | `gametest.rs:28-49` is_stalemate_terminal 真实判定 | ✅ 已修 |
| F-11 ExitConfirm begin_popup | `jni.rs:610` `Game => begin_popup` | ✅ 已修 |
| F-12 OnCreate 重置 | `jni.rs:361-383` with_game 原子清 undo/rp/live_state | ✅ 已修 |
| F-13 WAV 并发 | 主线程串行实证，观察不改行为 | ✅ 观察项 |
| F-14 音效持久化 | 全仓无 jq_settings.txt / sfx_sound_load/save（本轮 grep 复核） | 待修（队列，↔不重复 NEW） |
| F-15 sfx_for_code 交叉门禁 | `evt.rs:298-301` 单测码/名全等交叉断言 | 部分修 |
| F-16 ui_icon_pos 第三份 TRUTH_720 | `ui_icon_pos_check.py:18-35` 从 coord.rs 正则解析（本轮复核生效） | ✅ 已修 |
| F-17 背景两套几何 | 裁定设计决策撤回 | 撤回 |
| F-18 N_REPLAY=512 < 1000 步 | `save.rs:16 N_REPLAY=512` 仍在（本轮复核） | 待修（需兼容评估） |
| F-19 save 模块头明棋范式陈旧 | `save.rs:4,95,130` 仍在（本轮复核） | 待修（文档债务） |
| ROUND_14 即时修 6 条（cell_from_base 边界+2单测 / 6 钩子属性消费 / savetest 10 字段 / full_state_roundtrip 10 字段 / OnPause tmp+rename / MANIFEST phase3 两处 md5+门禁） | `render/coord.rs::cell_from_base` + `gles::view_to_cell` / `rust_all.sh:333-347` / `jni.rs:289-300` / `save.rs:561-572` / `jni.rs:489-496` / `MANIFEST.md:41`+`sync_rust_hash_baseline.py` —— 本轮逐条打开当前文件+实跑复核均生效 | ✅ 已修（↔不重复；本轮 NEW D1-N1/N2/N3/D1-N4/D2-N1/N2/D3-N1/D6-N1/D7-N1 为未覆盖面） |

---

## 六、Top P1 / P2 明细（本轮 1 条 P1 + 3 条 P2，供下轮修复输入）

| 序 | 编号 | 文件:行 | 问题 | 修复建议（待人工核定） |
|---|---|---|---|---|
| 1 | **D1-N1 (P1)** | `src/jni.rs:358-364`（全部 14 导出）+ `Cargo.toml:9-10` | 14 个 `extern "C"` JNI 导出无 `catch_unwind`，Rust 默认 panic=unwind，任意 panic（:760 unreachable / 越界 / OOM）跨 FFI 边界 = UB → **进程级 abort**（非仅线程），真机表现为闪退且 tombstone 无 Java 栈 | 抽 `macro_rules! jni_guard { ($body:expr, $default:expr) => { std::panic::catch_unwind(AssertUnwindSafe($body)).unwrap_or_else(\|e\| { crate::log::error("jni panic"); $default }) } }`，14 个导出包一层（返回 jobject 的给 null_mut、jboolean 给 0、void 给 ()）；保留 :760 unreachable 作为不变式断言但由 guard 兜底不 abort。或在 Cargo.toml `[profile.release]` 加 `panic = "abort"` 并把 unwind 风险显式化（配合 tombstone 判据），二选一写进 CODE_STYLE。加桌面单测模拟闭包 panic 验证 guard 返回 default。 |
| 2 | D1-N2 (P2) | `src/wgpu_thread.rs:19,43-46,59` | start() 轮询旧线程退后无条件 `STOP.store(false)`，与 OnDestroy stop() 的 `STOP.store(true)` 竞态；配置变更时 STOP 被重置→新渲染线程在销毁流程中启动，持即将 DeleteGlobalRef 的 view_addr → UAF | 引入代次计数器 `static EPOCH: AtomicU64`：stop() 先 `EPOCH.fetch_add(1)` 再置 STOP；start() 捕获本地 epoch，:59 置 STOP=false 前 `if EPOCH.load()!=local { return; }`（放弃过期启动）；或把 STOP 改成 `AtomicU64`（0=run/非0=stop 代次）与 STARTING 共用一次 CAS，消除「轮询→重置」窗口。补桌面并发单测：模拟 stop 落在 start 等待窗口，断言 STOP 终值为 true、不 spawn。 |
| 3 | D2-N1 (P2) | `.git/hooks/pre-commit:1-15` + `git ls-files`（无受控副本） | ROUND_12 装的提交级哈希门禁只在本地 .git/hooks，未入库/无 core.hooksPath/无安装脚本；clone 后门禁消失，「git add 早于 G4 同步」时序竞态在新环境复发 | 把 hook 内容落为受控文件 `rev64/tools/pre-commit-hook`（chmod +x，git 跟踪），新增 `rev64/tools/install_hooks.sh`：`cp .../pre-commit-hook .git/hooks/pre-commit && chmod +x` 并 `git config core.hooksPath` 二选一；在 G1 或 build_phases 前置检查 `test -x .git/hooks/pre-commit \|\| log FAIL`；文档 ROUND_12 D8-N1 条目补「新环境需跑 install_hooks.sh」。 |
| 4 | D1-N4 (P2) | `src/state.rs:93-111` + `src/save.rs:482-483,511-512` | Side 有 from_raw/to_raw/is_valid，Stage/Winner 无；原始值映射硬编码在 serialize（stage 0/1、winner -1/0/1/2）与 deserialize 两处，新增枚举值须同步改两处且无交叉测试 | 给 Stage/Winner 加 `to_raw()/from_raw()->Option<Self>`（与 Side 对称），serialize/deserialize 统一调用；加单测遍历所有 raw 值验证 `from_raw(to_raw(x))==x` 且越域返 None。顺带在 deserialize 加 stage/winner 交叉校验（Over 必配非 None、Play 必配 None，ROUND_14 未加的守卫侧互补），配脏档单测。 |

> 修复优先级：#1（panic 屏障，进程级崩溃风险）> #2（并发 UAF 窗口）> #3（门禁可移植性）> #4（枚举域单一真值源）。P3 五项（D1-N3 / D2-N2 / D3-N1 / D6-N1 / D7-N1）可并入下一批文档+判据修补；#1/#2 涉及线程/FFI 边界，改后须全流程 G0-G7 + 真机五判据复验。

---

## 七、方法论沉淀（本轮相对 ROUND_14 的改进）

1. **FFI 边界的「panic 屏障」审计**：ROUND_14 盯单个 `unreachable!()` 调用点（D9-05），本轮退一步核对**边界本身**——14 个 `extern "C"` 导出是否有统一 catch_unwind、Cargo.toml 是否设 panic=abort。局部修一个 panic 点不等于边界安全，这是前轮「屏态×触摸×绘制」「坐标域 clamp vs None」之后的**边界维度**。
2. **生命周期原语的「置位方 vs 重置方」配对审计**：D1-N2 不满足于「F-08 已加 STARTING CAS + COMMIT 闸门」，而是把 STOP 这个双向标志的置位方（stop）与重置方（start :59）分开核对，抓到「旧线程等待窗口内重置」的新竞态——同 ROUND_14「判据写 vs 读两端分离」的方法，对象从属性判据换成并发标志。
3. **门禁的「存在位置」核对**：D2-N1 不满足于「ROUND_12 装了 pre-commit」，而是核对 hook 文件的物理位置（`.git/hooks/` = 非版本控制区）+ `git ls-files` + `core.hooksPath`，发现门禁对新环境不存在——延续 ROUND_14 D6-N1「哈希基准覆盖位置」的方法，对象从文档行号换成文件系统位置。
4. **实测优先的「反面撤回」**：交付物域本轮不靠文档声明，直接 apksigner verify 5 APK + python zipfile 查 compress_type/header_offset%4 + md5 对账，正面核实签名/STORE/对齐/基准全 PASS（W-02/W-03 撤回），只在「文档口径落后产物」这一真实落差上记 D6-N1——避免把已正确实现当缺陷计数。
5. **判据-实现的「同源性」核对**：D2-N2 发现 `sound_xml_names_covered` 验证的是 assets 目录文件而非 `wav_bytes` match 臂——「目录里有 14 个 WAV」≠「代码映射了 14 个名字」，延续「§10 忠实≠已实现」纪律，对象从功能返回值换成判据取样源。
6. **诚实 NEW 数量**：前 14 轮累计 87 持续项，本轮可复现的新问题仅 9 条（1 P1 / 3 P2 / 5 P3），如实标注而不编造；113 候选主要由持续项 + 跨域重复 + ↔已修构成，符合「挖不到如实标注，绝不编造凑数」的纪律。

---

## 父会话核验结论（待填）

> 本段由父会话在逐条打开当前文件核验后填写（本子代理不预写结论）。

---

## 父会话核验结论（2026-11-24）

逐条打开当前文件核验，9 条 NEW：1 P1 + 3 P2 + 5 P3 全部修复。

| 编号 | 发现 | 核验 | 处理 |
|---|---|---|---|
| D1-N1 (P1) | 14 个 extern "C" JNI 导出无 catch_unwind，panic 跨 FFI=进程 abort；unreachable!() 可触发 | ✅ 坐实 | 已修：14 导出改名为 _inner 普通函数（函数体不动），新增 jni_guard! 宏生成 #[no_mangle] extern "C" wrapper（catch_unwind+panic 写 jq.jni_panic+返回类型默认值）；unreachable!()→防御分支。实测 G5 设备段 14 符号+走子/终局/重进全 PASS，wrapper 未破坏真实 JNI 调用 |
| D2-N1 (P2) | ROUND_12 pre-commit hook 只在本地 .git/hooks 未入库，clone 后消失 | ✅ 坐实 | 已修：新增入库版 pre_commit_hash_guard.sh + install_hooks.sh（clone 后跑一次安装），覆盖本地 hook |
| D1-N2 (P2) | wgpu_thread start STOP.store(false) 与 OnDestroy stop 竞态→新线程持将删 view_addr | ✅ 坐实 | 已修：加 STOP_GEN 代次——stop 增代次，start 清 STOP 前记 gen0、清后比对，若 stop 抢先则撤销 STOP=false 并放弃启动 |
| D1-N3 (P3) | render_size 双 AtomicI32 非配对读→(newW,oldH) 混合尺寸 | ✅ 坐实 | 已修：两 AtomicI32 合并为 AtomicU64 打包（w<<32\|h），单次 load/store 原子配对 |
| D1-N4 (P3) | Stage/Winner 无 from_raw/to_raw/is_valid，save.rs 两处硬编码映射（多真值源） | ✅ 坐实 | 已修：state.rs 补 Stage/Winner 的 raw 转换三件套，save.rs serialize/deserialize 改用单一真值源 |
| D2-N2 (P3) | WAV 覆盖判据只验 assets 文件存在、不验 wav_bytes match 臂（自证） | ✅ 坐实 | 已修：wav_bytes 提到模块级（桌面可测），判据直接调它验每名字返回 >44B 真实 WAV 字节 |
| D3-N1 (P3) | sfx ROUND_13 修复漏 new_global_ref 入池失败分支→mp 泄漏 | ✅ 坐实 | 已修：入池 Err 分支 release mp |
| D6-N1 (P3) | MANIFEST 验签口径第35-36行写 v1+v2，与实测 v1+v2+v3 矛盾 | ✅ 坐实 | 已修：更正为 v1+v2+v3 |
| D7-N1 (P3) | ROUND_14 原子写 tmp/rename 失败静默无诊断 | ✅ 坐实 | 已修：写/重命名结果写 jq.autosave 属性（ok 或失败原因）|

**核验后计数修正**：真问题 96 中 9 条即时修，余 87 待修/队列（多为持续项）；撤回 4 条成立（test_ok 联合判据/哈希未漂移/交付物无缺口/play_sfx 无锁重入）。

**回归**：全流程 G0-G7 全 PASS（含 G5 设备段 JNI wrapper 重构后 14 符号+走子/终局/重进，证明 panic 兜底不破坏真实调用）；桌面 clippy 0 警 + android build 0 警 + cargo test 123/6/1/8 全绿 + 哈希三处一致 + pre-commit hook 入库安装脚本就位。
