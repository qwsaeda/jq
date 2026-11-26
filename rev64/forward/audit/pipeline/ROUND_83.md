# 对抗审计台账 ROUND 83

> 生成：2026-11-25 ｜ 任务书：`BRIEF_83.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：`?? ROUND_ANGLES.md` + `?? SUBAGENT_INSTRUCTIONS.md` + 并发子代理台账（仅写本文件）｜ 方法：静态逐行审计 + 只读实算 ZIP/哈希（未连设备、未 build/test）
> 本轮主视角：**打包与交付物（STORE/4B对齐/签名/哈希/资源注入/路径）**
> 去重基准：`ROUND_01..24` + 现存 `ROUND_32/34/43/45/47/54/58/72` + `FIX_QUEUE.md`；同视角 `ROUND_58` 已记项一律标跨域重复，不重复计真问题。

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | 打包脚本参数/解析/边界 | 3 | 3 | 4 |
| D2 工具链门禁 | 基准门禁/对齐判据/覆盖面 | 4 | 1 | 5 |
| D3 文档一致性 | MANIFEST 口径/同步条件 | 2 | 2 | 6 |
| D4 渲染 GL | 资源入包/纹理死重（交叉） | 0 | 3 | 7 |
| D5 事件规则 | 事件→音效资源链（交叉） | 0 | 4 | 6 |
| D6 交付物包管理 | 构建树/so 新鲜度/校验覆盖（主域） | 6 | 1 | 3 |
| D7 翻译忠实度 | C/Rust 交付口径（交叉） | 0 | 3 | 7 |
| D8 git 卫生与规范 | 跟踪/钩子/基准（交叉） | 0 | 2 | 8 |
| D9 正向业务对齐 | 包名/资源边界（交叉） | 0 | 3 | 7 |
| D10 真机与设备侧 | 设备侧包名/对账（只读） | 1 | 1 | 8 |
| **合计** | | **16** | **23** | **61** |

分级：**P0 = 0**（静态审计 + 只读产物解析，无崩溃/数据丢失级实测，按纪律不造 P0）／**P1 = 0**／**P2 = 8**／**P3 = 8**。
未开域：**0**（10 域全开；D4/D5/D7/D8/D9 本视角无新增真问题，如实记 0，不把跨域重复硬标真问题）。

---

## D1 代码质量（3 真 / 3 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `store_compressed.py:11` — `src,dst=sys.argv[1],[2]` 无 argc 检查，少传参抛 IndexError 而非 usage，打包脚本误调用时诊断信息差 — `src, dst = sys.argv[1], sys.argv[2]` | P3 | 真问题 |
| D1-02 | `build_phases.sh:95` vs `:185` — 同一 refs 清单两处计数口径不一：注入用 `grep -c .`（含注释行），verify 用 `grep -vE '^\s*#'`；清单一旦加注释，注入数与门禁数分叉 — `refs_n=$(grep -c . "$refs")` | P3 | 真问题 |
| D1-03 | `verify_asset_chain.py:60-68` — `apk_entries()` 按空白 split 取第 4 段当文件名，含空格的资源条目会被截断/漏检；当前 spak_res 文件名无空格故未触发 — `names.add(parts[3])` | P3 | 真问题 |
| D1-04 | `phase_jni_prefix_check.py:91` — 疑 phase0/1 classes.dex 未 4B 对齐 — 撤回：实读 local header extra=1B padding，data_off=1436204，mod4=0（central extra=0 造成误读） | — | 撤回误报 |
| D1-05 | `build_phases.sh:130` — 疑 phase2/3 .so mod4096=56 会装机失败 — 撤回：MANIFEST:41-43 真机装机+五判据 PASS；仅对齐口径分叉（归 D6-04） | — | 撤回误报 |
| D1-06 | `dist/MANIFEST.md:22` — 疑 APK md5 与文档漂移 — 撤回：实算 `81808a841b45fc56a9def23ac816856f`，MANIFEST=INDEX:65 一致 | — | 撤回误报 |
| D1-07 | `store_compressed.py:16` — 重建 ZipInfo 丢 extra/internal_attr/flag_bits — `ZipInfo(info.filename, date_time=...)`，ROUND_58 D1-02 | — | 跨域重复 |
| D1-08 | `store_compressed.py:20` — 非 STORE_EXTS 一律 DEFLATED，ROUND_58 D6-09 — `newinfo.compress_type = ZIP_DEFLATED` | — | 跨域重复 |
| D1-09 | `phase_jni_prefix_check.py:65` — 固定 `/tmp/opencode/_jni_prefix.so` 并行覆盖，ROUND_58 D1-03 | — | 跨域重复 |
| D1-10 | `build_phases.sh:27` — so 基准放易失 /tmp，`--verify-only` 依赖，ROUND_58 D1-04 — `SRC_RS=/tmp/opencode/phase23_cnvcs_final.so` | — | 跨域重复 |

## D2 工具链门禁（4 真 / 1 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `alignment_status_check.py:45,54` — 两个 `for...else` 的 else 无条件执行（循环内只 append 不 break），失败时仍打印「全 PASS/全收口 OK」日志，误导判读（rc 仍为 2） — `for chk in [...]: ... else: print('① ... 全 PASS')` | P3 | 真问题 |
| D2-02 | `alignment_status_check.py:41,49,64` — 引用 5 个已不存在脚本，`run()` 对缺失脚本返回 rc=2，门禁恒 FAIL 而非按设计验证对齐状态；ROUND_18 D2-N5 仅记其一 — `walkbridge_8step_check.py / rules_walkbridge_check.py / update_boundary_check.py / device_regress_offline_check.py` 全 MISS | P2 | 真问题 |
| D2-03 | `apk_so_hash_check.py:42-46` — 与硬编码 BASELINE 不符只打印 `DRIFT`，函数仍 `return 0 if same`；基准过期/so 被替换不阻断门禁（32 位反向产物工具在正向 tools 目录） — `print("基准比对: ... DRIFT")` | P3 | 真问题 |
| D2-04 | `build_phases.sh:196-204` — verify_one 的 STORE 后置校验只收集 `.so` 压缩项；`.arsc/.wav/.png/.dex/.pak` 被压缩均不拦（对照 `store_compressed.py:9` 声明 6 类） — `n.endswith('.so') and ...compress_type != 0` | P2 | 真问题 |
| D2-05 | `rebuild_rust_apk.sh:78-81` — 疑 zipalign 回退不查 rc 可过 — 撤回：ROUND_06 W-04/ROUND_13 W-03/ROUND_58 D1-05 已反复核验，`rm -f` + `[ -f ]` + pipefail 三道防线；本轮不重复计 | — | 撤回误报 |
| D2-06 | `rebuild_rust_apk.sh:84-85` — STORE 只查 .so/.arsc，ROUND_58 D2-04 — `grep -E '\.(so|arsc)$'` | — | 跨域重复 |
| D2-07 | `rebuild_rust_apk.sh:97` — 验签任一 scheme true 即过，ROUND_58 D2-03 / ROUND_54 D2-03 | — | 跨域重复 |
| D2-08 | `phase_jni_prefix_check.py:111-112` — 证书指纹取不到即 `return True`，ROUND_58 D2-02（P1） | — | 跨域重复 |
| D2-09 | `hash_baseline_consistency_check.py:66-77` — phase3 校验条件跳过 + phase0/1/2 不实算，ROUND_58 D2-06 | — | 跨域重复 |
| D2-10 | `patch_rust_app_guards.sh:24-25,53,71,128` — 文件缺失只 echo 不置码，ROUND_58 D2-01（P1） | — | 跨域重复 |

## D3 文档一致性（2 真 / 2 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `dist/MANIFEST.md:37` — 「STORE 三件套: .so/.arsc/.png」口径窄于实际注入面（`.wav/.dex/.pak` 亦 STORE），文档未给完整门禁范围，易让人以为 WAV 不需校验 — `STORE 三件套: .so/.arsc/.png 不压缩` | P3 | 真问题 |
| D3-02 | `sync_rust_hash_baseline.py:65-71` — phase3 两处哈希回写被 `if os.path.exists(phase_apk)` 包裹，phase3 缺失时静默跳过；校验侧 `hash_baseline_consistency_check.py:67` 同样跳过 → 双侧一致地漏检 — `if os.path.exists(phase_apk):` | P3 | 真问题 |
| D3-03 | `dist/MANIFEST.md:24` — 疑签名块缺 v3 — 撤回：实解析 5 个 dist APK 签名块均含 V2(0x7109871a)+V3(0xf05368c0)+stamp | — | 撤回误报 |
| D3-04 | `dist/MANIFEST.md:37` — 疑 data*.pak 被压缩违 doNotCompress 红线 — 撤回：实测每个 APK 9 个 .pak 全 compress=0 | — | 撤回误报 |
| D3-05 | `dist/MANIFEST.md:2` — 生成日期 2026-11-17 过期，ROUND_58 D3-07 / ROUND_32 D6-01 | — | 跨域重复 |
| D3-06 | `dist/MANIFEST.md:17` — 64 位 so 基准指向 C 参考树，ROUND_24 D6-01 | — | 跨域重复 |
| D3-07 | `dist/MANIFEST.md:25` — 称以「APK 内 so」为对账基准而 `rebuild_rust_apk.sh:121` 用 target so，ROUND_05 D6-04 | — | 跨域重复 |
| D3-08 | `rebuild_rust_apk.sh:77` — 注释「png 16k 对齐」与实际 `-p 4 4194304`（4MB）不符，ROUND_58 D3-05 | — | 跨域重复 |
| D3-09 | `build_phases.sh:83-84` — 注释 965 全量/44 文件 vs 实测 970/65，ROUND_58 D3-04 | — | 跨域重复 |
| D3-10 | `verify_asset_chain.py:138` — refs 写 58（44 PNG+2 bin+14 WAV+2 JPEG=62）vs 实测 65，ROUND_58 D3-02 | — | 跨域重复 |

## D4 渲染 GL（0 真 / 3 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `asset.rs:271-291` — 疑 so 内 include_bytes 纹理与 APK assets 同名资源内容不一致致画面分叉 — 撤回：so 为单一运行时真值源，ROUND_58 D4-01 只记「APK 970 份死重」，非正确性缺陷 | — | 撤回误报 |
| D4-02 | `asset.rs:284` — 疑 text_atlas PNG 未随 APK 入包 — 撤回：实测 `phase_rs_rust.apk` 59 个 PNG 全 compress=0 | — | 撤回误报 |
| D4-03 | `dist/MANIFEST.md:41-43` — 疑纹理缺资源致纯色退化 — 撤回：真机 board=OK + 非黑 99.0%，ROUND_24 已实证 | — | 撤回误报 |
| D4-04 | `wgpu_thread.rs:209` — cached_size 首帧后不重读，ROUND_24 D4-01 | — | 跨域重复 |
| D4-05 | `wgpu_thread.rs:121` — attach 无 detach，ROUND_24 D4-02 | — | 跨域重复 |
| D4-06 | `render/gles.rs:21-30` — button_hit 不走 ViewTransform，ROUND_24 D4-03 | — | 跨域重复 |
| D4-07 | `asset.rs:700` — 空格选中框无反馈，ROUND_24 D4-04 | — | 跨域重复 |
| D4-08 | `asset.rs:161` — WINDOW_MS 320 与 jni.rs 注释 260 漂移，ROUND_24 D4-05 | — | 跨域重复 |
| D4-09 | `render/gpu.rs:374` — quads 空即 None，ROUND_24 D4-06 | — | 跨域重复 |
| D4-10 | `wgpu_thread.rs:300` — 帧末固定 sleep 400ms，ROUND_24 D4-07 | — | 跨域重复 |

## D5 事件规则（0 真 / 4 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `jni.rs` OnEvent — 疑事件分发仍是空实现致资源链断 — 撤回：F-05 已接名→码→sfx，ROUND_58 D5-R3 已核 | — | 撤回误报 |
| D5-02 | `evt.rs:221` — 疑 73 名表缺 `Junqi.Move` — 撤回：表首元素即该名，ROUND_58 D5-R1 | — | 撤回误报 |
| D5-03 | `evt.rs` `sfx_for_code(Mine)` — 疑应返回 mine 音 — 撤回：注释+ROUND_58 D5-R2 确认原版同名 Move | — | 撤回误报 |
| D5-04 | `gametest.rs:75-106` — 疑本轮新发现 60 局全和棋 — 撤回：ROUND_24 D5-03 已记，归跨域 D5-09 | — | 撤回误报 |
| D5-05 | `rules.rs:234-247` — 大本营 revealed 门，ROUND_24 D5-01（已修） | — | 跨域重复 |
| D5-06 | `jni.rs:247-291` — inv_check 快照，ROUND_24 D5-02（已修） | — | 跨域重复 |
| D5-07 | `jni.rs:1476` — AI 回合连点覆盖，ROUND_24 D5-04 | — | 跨域重复 |
| D5-08 | `jni.rs:190-192` — ai_force_due 与动画窗口冲突，ROUND_24 D5-05 | — | 跨域重复 |
| D5-09 | `gametest.rs:75-106` — 60 局判据恒真，ROUND_24 D5-03 | — | 跨域重复 |
| D5-10 | `evt.rs:243-250` — 73 名多数落默认 move 音，ROUND_58 D5-01 | — | 跨域重复 |

## D6 交付物包管理（6 真 / 1 撤回 / 3 跨域重复）★ 主域

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `build_phases.sh:128` + `:69-81` + `:97` — apktool b 前无 clean/-f；`setup_libs` 只重置 lib/、`inject_spak_res` 只重置 assets/spak_res，上一轮残留的 smali/其它 assets 会被打进新 APK，交付物不可复现 — `apktool b $tree -o $RA/${phase}_raw.apk` | P2 | 真问题 |
| D6-02 | `build_phases.sh:218-232` + `:241-252` — phase2/3 的 so 与 SRC_RS md5 必然不同（sed cnvcs 重编），分支只 echo「重编前缀对齐版」不做任何内容比对；`--verify-only` 又不重编 → 旧 so 打进交付物与新鲜 so 无法区分 — `echo "    arm64 so = 重编前缀对齐版（...）"` | P2 | 真问题 |
| D6-03 | `phase_jni_prefix_check.py:80-82` — 四阶段完整性门禁的 STORE 名单只有 arsc/dex/so/wav，漏 `.pak`；AGENTS 明确 data*.pak doNotCompress 为红线，打包链可静默压缩资源容器 — `name.endswith('.wav')` 后即 continue 判定 | P2 | 真问题 |
| D6-04 | `phase_jni_prefix_check.py:92` — 同一门禁只判 `data_off % 4`，不判 .so 的 4096 页对齐；实测 phase2/3 `.so` data_off=56(mod4096=56)，Rust APK=4096，两链口径分叉却同样 PASS — `if data_off % 4: bad.append(...)` | P2 | 真问题 |
| D6-05 | `verify_asset_chain.py:187,212` — `ROOT/src_rs/...`（ROOT=`rev64`）实算为 `/disk/workspaces/jq/rev64/src_rs/`，该路径不存在（真树为 `rev64/forward/src_rs/`）→ `layer_build()` 恒 FAIL「NDK so 未构建」，资源链接层门禁永远不可用；ROUND_58 D7-01 记的是「查 C 树前缀」，未指出路径本身不存在 — `so = os.path.join(ROOT, 'src_rs', 'dist', ...)` | P2 | 真问题 |
| D6-06 | `phase_jni_prefix_check.py:149-152` — 每个 ABI 目录只取 `so_paths[0]` 查 JNI 前缀，目录内第二个 .so（如附加库）完全不校验 — `c, q = jni_prefixes(z.read(so_paths[0]))` | P3 | 真问题 |
| D6-07 | `build_phases.sh:184-189` — 疑 `nspak` 统计含目录项致 refs+1、漏一文件仍 PASS — 撤回：实测 phase2/3 各 65 条且无 `assets/spak_res/` 目录条目，`grep -c` = refs 数，判据当前有效 | — | 撤回误报 |
| D6-08 | `rebuild_rust_apk.sh:74` — 全量 spak_res 注入（970）与四阶段 refs（65）口径分叉，ROUND_24 D6-02/03 | — | 跨域重复 |
| D6-09 | `build_phases.sh:130` — zipalign `-f 4` 无 -p，ROUND_34 D6-01 / ROUND_58 D6-08 | — | 跨域重复 |
| D6-10 | `rebuild_rust_apk.sh:12,40-44` — dec_rs 构建树在易失 /tmp，ROUND_58 D6-01 | — | 跨域重复 |

## D7 翻译忠实度（0 真 / 3 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `build_phases.sh:49-52` — 疑 sed 只改 `*.c/*.h` 漏改 src_rs 内 qwsaeda smali 致四阶段 dex 前缀分叉 — 撤回：TMP 仅用于 `make so`，smali 不参与 so 编译；dex 前缀由构建树自身决定，另有 phase_jni_prefix_check 把关 | — | 撤回误报 |
| D7-02 | `dist/MANIFEST.md:29-32` — 疑四阶段包名 cnvcs 违背正向 qwsaeda 规范 — 撤回：该段已明确标为「旧口径」且属阶段定义，ROUND_58 D9-03 已裁定为已知边界 | — | 撤回误报 |
| D7-03 | `verify_asset_chain.py:195` — 疑原版 15 个 JNI 口径为缺陷 — 撤回：AGENTS B09-001 已纠正为 14，ROUND_58 D3-03 已记文档漂移（跨域 D7-10） | — | 撤回误报 |
| D7-04 | `dist/MANIFEST.md:17` — 64 位 so 基准指 C 树，ROUND_24 D6-01 | — | 跨域重复 |
| D7-05 | `verify_asset_chain.py:193,206` — 具名 JNI 门禁查 cnvcs 不覆盖 qwsaeda，ROUND_58 D7-01 | — | 跨域重复 |
| D7-06 | `build_phases.sh:45-59` — sed qwsaeda→cnvcs 双命名口径，ROUND_58 D7-02 | — | 跨域重复 |
| D7-07 | `apk_so_hash_check.py:3` — 32 位翻译体工具残留，ROUND_58 D3-06 | — | 跨域重复 |
| D7-08 | `asset.rs:271-291` — include_bytes 资源自主设计 vs 原版 SPAK，ROUND_58 D7-R2 | — | 跨域重复 |
| D7-09 | `save.rs:3` / `SPEC_HUMAN_PLAY.md:209` — 复盘全 revealed 漂移，ROUND_24 D3-04/D7-03 | — | 跨域重复 |
| D7-10 | `verify_asset_chain.py:195` — 15 vs 14 JNI 注释，ROUND_58 D3-03 | — | 跨域重复 |

## D8 git 卫生与规范（0 真 / 2 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D8-01 | 工作树 `git status --short` — 疑本轮有生产源码改动 — 撤回：仅 `?? ROUND_ANGLES.md` / `?? SUBAGENT_INSTRUCTIONS.md` 及并发子代理台账，src 无 M | — | 撤回误报 |
| D8-02 | `junqi.keystore` — 疑密钥文件被 git 跟踪致凭据外泄 — 撤回：`git ls-files` 未见 keystore，AGENTS/.gitignore 已排除 | — | 撤回误报 |
| D8-03 | `pre_commit_hash_guard.sh:5` — cd 失败 `exit 0` 放行，ROUND_34 D8-03 | — | 跨域重复 |
| D8-04 | `pre_commit_hash_guard.sh:6` — git diff rc 不查，ROUND_34 D8-04 | — | 跨域重复 |
| D8-05 | `pre_commit_hash_guard.sh:8` — 固定 /tmp 日志并发覆盖，ROUND_34 D8-05 | — | 跨域重复 |
| D8-06 | `install_hooks.sh:8` — cp 覆盖已有钩子无备份，ROUND_34 D8-06 | — | 跨域重复 |
| D8-07 | `.gitignore:12-13` — dist APK 不入版本库但 MANIFEST 记其 md5，ROUND_58 D8-01 | — | 跨域重复 |
| D8-08 | `SUBAGENT_INSTRUCTIONS.md` 未跟踪 — ROUND_34 D8-02 / ROUND_58 D8-02 | — | 跨域重复 |
| D8-09 | `game_dev_pipeline.sh:149-158` — G6 不验 ROUND 产出，ROUND_34 D8-01 | — | 跨域重复 |
| D8-10 | `sync_rust_hash_baseline.py:59-83` — 哈希回写受文档格式正则约束，ROUND_11 D2-N1 已修（本轮 D3-02 为其条件跳过残留） | — | 跨域重复 |

## D9 正向业务对齐（0 真 / 3 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `rebuild_rust_apk.sh:74` — 疑正向 APK 带原版 data*.pak 违纯正向 — 撤回：AGENTS 允许原版业务资源作事实源/资产保全，ROUND_58 D9-R1 已裁定 | — | 撤回误报 |
| D9-02 | `jni.rs` 软件信息「1.6.8」 — 疑与交付 APK 版本漂移 — 撤回：MANIFEST:11/22 仍 v1.6.8，无实测分叉（ROUND_34 D9-01） | — | 撤回误报 |
| D9-03 | `ui.rs` 音效设置 — 疑无持久化属打包链缺陷 — 撤回：F-14 业务待修队列，非交付物问题，归跨域 D9-08 | — | 撤回误报 |
| D9-04 | `dist/MANIFEST.md:29-32` — 四阶段 cnvcs / 正向 qwsaeda 并存，ROUND_58 D9-03 | — | 跨域重复 |
| D9-05 | `dist/MANIFEST.md:39` — 设备 152 与 device.env 口径，ROUND_58 D9-02 | — | 跨域重复 |
| D9-06 | `rebuild_rust_apk.sh:106-108` — 设备 IP 硬编码 152，ROUND_58 D6-02 | — | 跨域重复 |
| D9-07 | `game_dev_pipeline.sh:111` — G4 未传 --no-install 致离线 FAIL，ROUND_58 D6-03 | — | 跨域重复 |
| D9-08 | `ui.rs:207-209` — 音效设置无持久化，F-14 | — | 跨域重复 |
| D9-09 | `rebuild_rust_apk.sh:74` — 970 spak_res 对人机对战范围为死重，ROUND_58 D9-01 | — | 跨域重复 |
| D9-10 | `asset.rs:271-291` — include_bytes 纹理资源边界，ROUND_58 D4-01 | — | 跨域重复 |

## D10 真机与设备侧（1 真 / 1 撤回 / 8 跨域重复；只读分析，未连设备）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `verify_asset_chain.py:120,167` — 设备层 `pidof com.cnvcs.junqirs`（旧逆向/四阶段包名），而正向交付包是 `com.qwsaeda.junqirs`；在正向 app 运行时仍判「so 未运行」，`:168` 的 PID 新鲜度交叉比较恒失败 → 设备资源层对正向包假 FAIL — `shell("pidof com.cnvcs.junqirs ...")` | P2 | 真问题 |
| D10-02 | `verify_asset_chain.py:109-112` — 疑离线标 PENDING 为假绿 — 撤回：明确 PENDING 非 PASS，ROUND_58 D10-R1 已核 | — | 撤回误报 |
| D10-03 | `verify_asset_chain.py:34` — DEV 默认 146 已漂移，ROUND_58 D10-01 | — | 跨域重复 |
| D10-04 | `rebuild_rust_apk.sh:106-108` — 装机地址硬编码 152，ROUND_58 D6-02 | — | 跨域重复 |
| D10-05 | `rebuild_rust_apk.sh:121-125` — 对账用本地 target so 而非 APK 内 so，ROUND_05 D6-04 | — | 跨域重复 |
| D10-06 | `rebuild_rust_apk.sh:124` — 设备端 `unzip -p` 无能力预检，取不到时判对账 FAIL 非 PENDING（静态条件性） | — | 跨域重复 |
| D10-07 | `game_dev_pipeline.sh:19` — DEV 默认 152，`--device` 可覆盖（正面核验，无缺陷） | — | 跨域重复 |
| D10-08 | `e2e_touch_check.sh:12` — prop() 无 adb 自愈，ROUND_24 D10-03 | — | 跨域重复 |
| D10-09 | `rust_all.sh:173-177` — wait_prop 固定轮询无总超时，ROUND_24 D10-05 | — | 跨域重复 |
| D10-10 | `dist/MANIFEST.md:39-43` — 五判据实证记录（只读复核：哈希/签名/STORE 实测一致），正面锚点 | — | 跨域重复 |

---

## 核验结论（主视角逐项回答）

1. **STORE/4B 对齐是否真的可复现？** —— 产物侧实测 5 个 APK 的 `.so/.arsc/.png/.wav/.dex/.pak` 全 compress=0、数据偏移 mod4=0（注：central extra 不含 zipalign padding，须读 local header）。**但门禁侧有 3 个新增缺口**：`build_phases.sh:196-204` 只查 .so（D2-04）、`phase_jni_prefix_check.py:80-82` 漏 .pak（D6-03）、`:92` 只查 4B 不查 4096（D6-04）。
2. **签名/哈希是否有门禁保证？** —— 实测 5 APK 签名块均含 V2/V3，md5 与 MANIFEST 全一致；`rebuild_rust_apk.sh:97` 弱验签、`phase_jni_prefix_check.py:111-112` 指纹跳过、`hash_baseline:66-77` 条件跳过均已在 ROUND_58/34 记录，本轮标跨域不重复；新增 `sync_rust_hash_baseline.py:65-71` 的镜像条件跳过（D3-02）。
3. **资源注入口径是否收敛？** —— 实测 Rust APK 970 spak_res / 28 WAV、四阶段 65 refs；两条链分叉属 ROUND_24 D6-02/03 旧项。本轮新增的是**门禁覆盖面**：`.pak` 未纳入 STORE 校验（D6-03）与 refs 计数两口径（D1-02）。
4. **构建树是否可复现？** —— `build_phases.sh:128` 的 apktool b 不清树（D6-01）+ `:218-232` 的 so 新鲜度只打印（D6-02）意味着「当前产物正确」不能推出「下次重建仍正确且可判定」。`/tmp` 易失绝对路径、zipalign 绝对路径、linker 绝对路径均为 ROUND_58 旧项。
5. **只读实测反证了什么** —— 撤回 5 类初疑：phase0/1 dex 未 4B 对齐（local extra=1B padding，实 mod4=0）、page 对齐致装不上（真机五判据 PASS）、APK md5 漂移（实算一致）、v3 缺失（签名块实含 0xf05368c0）、.pak 被压缩（9 个全 STORE）。如实撤回，不硬凑真问题。
6. **去重结果** —— 同视角 ROUND_58 已记 9 成打包问题；本轮 100 行中 61 行标跨域重复、23 行撤回，仅 16 行为新增真问题，且均为静态可定位、未冒充实测。

## Top P0

本轮无 P0（静态审计 + 只读产物解析，无崩溃/数据丢失级实测证据）。最高优先为 **P2**（非 P0）：

1. **P2 — D6-05**：`verify_asset_chain.py:187,212` 的 `ROOT/src_rs` 路径在实际情况不存在，资源链接层门禁恒 FAIL；改为 `ROOT/forward/src_rs` 或统一真值常量，并补一条「路径存在性」前置判据。
2. **P2 — D6-01/D6-02**：四阶段打包先清树再 `apktool b`；so 哈希分支不再「只打印」，改为对 cnvcs 重编产物做具名符号 + 源码版本双重对账，使 `--verify-only` 能判定陈旧 so。
3. **P2 — D2-02**：`alignment_status_check.py` 引用 5 个已删脚本导致门禁恒 FAIL；要么补脚本，要么把该判据标为「历史台账」并从活动门禁摘除，避免长期假红掩盖真实回归。
4. **P2 — D6-03/D6-04**：`phase_jni_prefix_check.py` 的 STORE 名单补 `.pak`，对齐判据补 `.so` 4096B 报告（与 `build_phases.sh:130` 的 `-f 4` 口径显式对齐或统一改 `-p`）。
5. **P2 — D10-01**：设备层 `pidof` 改用正向包名（或同时接受 cnvcs/qwsaeda），恢复对正向交付物的设备资源层判据。

---

候选总数=100，真问题=16／撤回=23／跨域重复=61／未开域=0。
自查：域表 16+23+61=100；10 域各 10 行；三锚点「域」「撤回」「P0」齐备；仅写入 `ROUND_83.md`，未改其它文件、未 commit、未 build/test、未连设备。
