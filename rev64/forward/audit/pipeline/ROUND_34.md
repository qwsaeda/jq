# 对抗审计台账 ROUND 34

> 生成：2026-11-25 ｜ 任务书：`BRIEF_34.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：`?? rev64/forward/audit/pipeline/ROUND_ANGLES.md` + `?? .../SUBAGENT_INSTRUCTIONS.md`（其余 clean）｜ 方法：静态逐行审计（未连设备、未 cargo build/test）
> 本轮主视角：**git 卫生与门禁自身（钩子/基准/假绿三型/PIPESTATUS/工作树）**

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | unwrap/锁/生命周期/死代码 | 1 | 4 | 5 |
| D2 工具链门禁 | 假绿三型/PIPESTATUS/日志/参数 | 2 | 2 | 6 |
| D3 文档一致性 | SPEC/INDEX/MANIFEST 口径 | 0 | 2 | 8 |
| D4 渲染 GL | surface/尺寸/sleep/unreachable | 0 | 3 | 7 |
| D5 事件规则 | 规则门/反馈/AI 节奏 | 0 | 4 | 6 |
| D6 交付物包管理 | STORE/对齐/签名/哈希基准 | 1 | 2 | 7 |
| D7 翻译忠实度 | 规格追溯/语义漂移 | 0 | 3 | 7 |
| D8 git 卫生与门禁 | 钩子/基准/工作树/审计流水线 | 8 | 1 | 1 |
| D9 正向业务对齐 | 死代码/文案/开关重置 | 0 | 3 | 7 |
| D10 真机与设备侧 | 属性/钩子/固定 sleep（只读） | 0 | 4 | 6 |
| **合计** | | **12** | **28** | **60** |

分级：**P0 = 0**（纯静态审计，无设备/运行时实测，按纪律不造 P0）／**P1 = 0**／**P2 = 2**／**P3 = 10**。
未开域：**0**（10 域全开；D3/D4/D5/D7/D9/D10 本轮真问题为 0，如实记少，不把误报硬标真问题）。

---

## D1 代码质量（1 真 / 4 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `render/gpu.rs:420,465,469` — 生产渲染路径三处 `as_ref().unwrap()` 无 Option 缺失兜底，readback/offscreen 未初始化即 panic（静态可见，本轮未实测触发） — `self.offscreen.as_ref().unwrap()` | P3 | 真问题 |
| D1-02 | `asset.rs:292` — 疑 `Tex::White => unreachable!()` 可达致渲染线程 panic — 撤回：`:267 texture_rgba` 对 White 先返 None，该臂不可达（ROUND_24 D4-R1） | — | 撤回误报 |
| D1-03 | `sfx.rs:152` — 疑 `unwrap_or_else(|| panic!(...))` 生产可崩 — 撤回：`wav_bytes` 14 match 臂齐全（ROUND_15 WAV 判据已核），panic 仅防御性断言 | — | 撤回误报 |
| D1-04 | `save.rs:436,571,611,615,619` — 疑 5 处 `.expect()` 在生产读档路径 — 撤回：逐行确认全在 `#[cfg(test)]` 测试块，消息为测试断言 | — | 撤回误报 |
| D1-05 | `rules.rs:648,696,777-925` — 疑 12 处 `.unwrap()` 无兜底 — 撤回：行号全落在 `#[cfg(test)]` 探针/断言块，生产 `try_move` 返 Result 不 unwrap | — | 撤回误报 |
| D1-06 | `jni.rs:629` — board_snapshot 三次独立 `with_lock` 取 sel/pending/棋盘，跨临界区撕裂快照 — ROUND_24 D1-01 | — | 跨域重复 |
| D1-07 | `ui.rs:256-269` — restart 同屏 set_screen(Game) 为 no-op，pending_cell 残留 — ROUND_24 D1-02（已修 `dcc6df6f`） | — | 跨域重复 |
| D1-08 | `log.rs:157-158` — 同一函数重复 `#[cfg(target_os="android")]` 属性 — ROUND_24 D1-03 | — | 跨域重复 |
| D1-09 | `log.rs:65-66` — CString 失败 fallback 写属性名 "invalid" 静默污染 — ROUND_24 D1-04 | — | 跨域重复 |
| D1-10 | `log.rs:68-72` — setprop 每次 `File::create` 探针文件，渲染循环持续 I/O — ROUND_24 D1-05 | — | 跨域重复 |

## D2 工具链门禁（2 真 / 2 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `adversarial_audit_pipeline.sh:94` — 0 候选时 `grep -cE` 先打印 "0"（rc=1）再走 `|| echo 0`，`n` 变两行 "0\n0"，status 计数输出失真 — `n=$(grep -cE ... \|\| echo 0)` | P3 | 真问题 |
| D2-02 | `game_dev_pipeline.sh:29-34` — 同时传 `--stage` 与 `--to` 时 REPORT 取 STAGE 静默忽略 TO_STAGE，报告文件名与实际运行范围分叉 — `REPORT=..._${STAGE:-to${TO_STAGE}}` | P3 | 真问题 |
| D2-03 | `adversarial_audit_pipeline.sh:104` — 疑 --verify 对缺轮次不报 — 撤回：`:104 [ -f "$f" ] && verify_round ... \|\| bad++`，缺 25-33 确实 bad++；缺口问题改归 D8-01（G6 不调用 --verify） | — | 撤回误报 |
| D2-04 | `rebuild_rust_apk.sh:78` — 疑 `if ! zipalign ... \| tail -1` 管道吞 rc — 撤回：脚本 `:7 set -uo pipefail` 生效，管道 rc 取 zipalign（ROUND_06 W-04 已核） | — | 撤回误报 |
| D2-05 | `adversarial_audit_pipeline.sh:76-78` — --verify 仅查"域/撤回/P0"三锚点，空壳文件即 PASS（判据恒真） — ROUND_02 D2-09 / 03 D2-03 / 04 D2-02 | — | 跨域重复 |
| D2-06 | `rust_all.sh:12` — `set -uo pipefail` 无 `-e`，新增调用漏判即静默降级（§9 第3型） — ROUND_01 D2-05 | — | 跨域重复 |
| D2-07 | `game_dev_pipeline.sh:14` — 同上无 `-e` — ROUND_06 D2-05 / 07 D2-04 | — | 跨域重复 |
| D2-08 | `game_dev_pipeline.sh:74` — G1 用 `--quick`，150 测试未全跑即 PASS — ROUND_24 D2-06 | — | 跨域重复 |
| D2-09 | `game_dev_pipeline.sh:149-158` — G6 只验 BRIEF 生成，不验 ROUND 台账产出 — ROUND_24 D2-07 | — | 跨域重复 |
| D2-10 | `e2e_touch_check.sh:27,55` — 固定 `sleep 4` 违反 §11 轮询纪律 — ROUND_24 D2-08 | — | 跨域重复 |

## D3 文档一致性（0 真 / 2 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `dist/MANIFEST.md:36` — 疑验签口径仍写 v1+v2 — 撤回：实读已为"v1+v2+v3 = true"，ROUND_15 D6-N1 更正生效 | — | 撤回误报 |
| D3-02 | `rebuild_rust_apk.sh:74-76` — 疑 STORE 段 rc 未查 — 撤回：`:75 STORE_RC=${PIPESTATUS[0]}` + `:76` 非零即 exit 1，实读生效 | — | 撤回误报 |
| D3-03 | `INDEX_FORWARD.md:28` — 记 8092 行/135 测试，实测规模已超 — ROUND_24 D3-01 | — | 跨域重复 |
| D3-04 | `EXPERIENCE_LOG.md` vs `INDEX_FORWARD.md:28` — 测试数互相矛盾 — ROUND_24 D3-02 | — | 跨域重复 |
| D3-05 | `SPEC_HUMAN_PLAY.md:271-276` — §9.4 仅三行门控，无 500ms/催办/输入缓冲（实读确认） — ROUND_24 D3-03 | — | 跨域重复 |
| D3-06 | `save.rs:3` vs `:123-125` — 模块头"强制全 revealed=1"与实现"删掉强制"矛盾 — ROUND_24 D3-04 | — | 跨域重复 |
| D3-07 | `jni.rs:190-192` vs `jni.rs:9-11` — 催办 due=now 与"动画先播完"注释冲突 — ROUND_24 D3-05 | — | 跨域重复 |
| D3-08 | `log.rs:81-84` — 注释"native 读后删除"与 best-effort 删除 + `_res` 真消费不符 — ROUND_24 D3-06 | — | 跨域重复 |
| D3-09 | `SPEC_HUMAN_PLAY.md:209` §7 仍写"重建强制全 revealed=1" — ROUND_24 D7-03 | — | 跨域重复 |
| D3-10 | `SPEC_HUMAN_PLAY.md:340` §13 追溯矩阵未列新增 4 测试 — ROUND_24 D7-01 | — | 跨域重复 |

## D4 渲染 GL（0 真 / 3 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `asset.rs:292` — 疑 White 纹理 unreachable 可达 — 撤回：`:267` 已先返 None（同 D1-02，归本域主域） | — | 撤回误报 |
| D4-02 | `wgpu_thread.rs:249` — 疑 400ms 注释处存在未清理 JNI local ref — 撤回：实读 `:249` 为降载决策注释，非缺陷代码 | — | 撤回误报 |
| D4-03 | `render/gpu.rs:8` — 疑注释"禁止静默不画还报成功"与实现矛盾 — 撤回：`:375 return None` 且调用方写 cpu_fallback，与注释一致（D4-06 是另一"合法空场景"问题） | — | 撤回误报 |
| D4-04 | `wgpu_thread.rs:209-224` — cached_size 首帧后永不重读，尺寸变化拉伸/黑边 — ROUND_24 D4-01 | — | 跨域重复 |
| D4-05 | `wgpu_thread.rs:121` — `attach_current_thread()` 无 detach，Activity 重建泄漏线程 — ROUND_24 D4-02 | — | 跨域重复 |
| D4-06 | `render/gles.rs:21-30` — button_hit 朴素归一化不走 ViewTransform（死代码） — ROUND_24 D4-03 | — | 跨域重复 |
| D4-07 | `asset.rs:700` — 选中框只在 `!c.is_empty()` 画，点空格落点无反馈 — ROUND_24 D4-04 | — | 跨域重复 |
| D4-08 | `asset.rs:170` — WINDOW_MS=320 与 jni.rs 注释 260ms 口径漂移 — ROUND_24 D4-05 | — | 跨域重复 |
| D4-09 | `render/gpu.rs:375` — `quads.is_empty()` 直接 None，合法空场景误判 GPU 失败 — ROUND_24 D4-06 | — | 跨域重复 |
| D4-10 | `wgpu_thread.rs:300` — 帧末固定 `sleep 400ms`（≈2.5fps，实读仍在） — ROUND_24 D4-07 | — | 跨域重复 |

## D5 事件规则（0 真 / 4 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `jni.rs:248` — 疑 `inv_check` 在 `Ev::Dead` 误判同归 — 撤回：动作内局部快照（ROUND_24 父会话结构级修），且 Dead 分支保留目标格 | — | 撤回误报 |
| D5-02 | `UiFx` 新增字段构造点漏填 — 撤回：8 处构造全 `..Default::default()` 或显式全字段（ROUND_24 D5-R2） | — | 撤回误报 |
| D5-03 | `inv_check` 的 `>3` 上限被合法同归突破 — 撤回：逐分支最多改 from/to 两格（ROUND_24 D5-R3） | — | 撤回误报 |
| D5-04 | `rules.rs:419,438` — 疑暗棋 `can_select_for_touch` 与 `apply_player_cell` 翻棋语义并存致点不到 — 撤回：两函数各有屏态/回合门，ROUND_24 D9-05 仅记低风险语义并存 | — | 撤回误报 |
| D5-05 | `rules.rs:234-248` — 大本营第二道门 rank 透视（现 `:248` 已补 `dst.revealed`） — ROUND_24 D5-01（已修 `dcc6df6f`） | — | 跨域重复 |
| D5-06 | `gametest.rs` — 60 局全和棋、胜/困毙分支零覆盖但门禁恒绿 — ROUND_24 D5-03 | — | 跨域重复 |
| D5-07 | `jni.rs:1476-1480` — AI 回合连点 Option 覆盖，先前输入静默丢失 — ROUND_24 D5-04 | — | 跨域重复 |
| D5-08 | `jni.rs:190-191` — `ai_force_due()` due=now，下一 tick 即落子 — ROUND_24 D5-05 | — | 跨域重复 |
| D5-09 | `jni.rs:884` — `take_selected()` 先消费选中，can_move 失败则选中丢失 — ROUND_24 D5-07 | — | 跨域重复 |
| D5-10 | `rules.rs:266` — `is_camp(tr,tc) && !walkable` 收口冗余 — ROUND_24 D5-08 | — | 跨域重复 |

## D6 交付物包管理（1 真 / 2 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `build_phases.sh:130` — zipalign 用 `-f 4` 无 `-p`，而 `rebuild_rust_apk.sh:78` 用 `-f -p 4`；phase0-3 交付物与 Rust APK 的页对齐口径分叉（静态可见，未实机验装机） — `$ZIPALIGN -f 4 $RA/${phase}_stored.apk` | P3 | 真问题 |
| D6-02 | `dist/MANIFEST.md:22,23` — 疑 Rust APK/so 哈希仍陈旧 — 撤回：G4 sync 自动回写，实读与 INDEX:65 当前一致（本轮未实算 md5，按前轮已核） | — | 撤回误报 |
| D6-03 | `build_phases.sh:193-205` — 疑 STORE 缺后置校验 — 撤回：实读 :194 捕获压缩 so 列表、非空即 FAIL，ROUND_12 D6-N1 生效 | — | 撤回误报 |
| D6-04 | `dist/MANIFEST.md:17` — 64 位 so 基准仍指向 C 参考树 `src_rs/dist/` — ROUND_24 D6-01 | — | 跨域重复 |
| D6-05 | `rebuild_rust_apk.sh:74-76` — `cp spak_res/*` 全量注入，包体/口径与 refs 清单分叉 — ROUND_24 D6-02 | — | 跨域重复 |
| D6-06 | `build_phases.sh:89-108` — inject_spak_res 按 refs 清单，与 Rust APK 全量口径分叉 — ROUND_24 D6-03 | — | 跨域重复 |
| D6-07 | `hash_baseline_consistency_check.py:22-24` — phase0/1/2 md5 从不实算 — ROUND_24 D6-04 | — | 跨域重复 |
| D6-08 | `dist/MANIFEST.md:22` — 三文档哈希非确定性漂移（历史 82a00fff） — ROUND_12 D8-N1（已修） | — | 跨域重复 |
| D6-09 | `dist/MANIFEST.md:23-26` — Rust APK/so 基准陈旧（历史 0fb9594a） — ROUND_10 D6-N1（已修 sync） | — | 跨域重复 |
| D6-10 | `MANIFEST.md:41-52` 真机五判据段 phase3/phase2 装机口径 — ROUND_15 D6 验签段复核 | — | 跨域重复 |

## D7 翻译忠实度（0 真 / 3 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `SPEC_BUSINESS.md:68` — 疑 `EV_DEAD` 与 `state.rs:158` "同归"归属不一致 — 撤回：实读 `Ev::is_capture()` 单一真值已统一分类（ROUND_23/24 后） | — | 撤回误报 |
| D7-02 | `SPEC_HUMAN_PLAY.md:4` — 疑含逆向地址违反纯正向 — 撤回：实读该行明示"不引用任何逆向地址"，forward_purity_check 未报 | — | 撤回误报 |
| D7-03 | `gametest.rs:11-16` — 疑 `ai_step(_me)` 参数未用与 C 语义漂移 — 撤回：该参数在 ROUND_24 D7-04 记为低风险命名不一致，非行为错误 | — | 撤回误报 |
| D7-04 | `SPEC_HUMAN_PLAY.md:340` §13 追溯矩阵未列 4 新测试 — ROUND_24 D7-01 | — | 跨域重复 |
| D7-05 | `SPEC_BUSINESS.md:68` EV_DEAD 名级"同归"归属 — ROUND_24 D7-02 | — | 跨域重复 |
| D7-06 | `SPEC_HUMAN_PLAY.md:209` §7 复盘重建与 save.rs 相反 — ROUND_24 D7-03 | — | 跨域重复 |
| D7-07 | `gametest.rs:11-16` ai_step 参数语义漂移 — ROUND_24 D7-04 | — | 跨域重复 |
| D7-08 | `src_rs_rust/src/rprobe.rs` 34 case 与 C 规则真值表同源性 — ROUND_24 D7 覆盖矩阵 | — | 跨域重复 |
| D7-09 | `uicmp/` 原版截图对照 12 项 — ROUND_24 UI_COMPARE 已逐项对齐 | — | 跨域重复 |
| D7-10 | `forward_purity_check.py:39-42` HISTORY_DOCS 豁免清单 — ROUND_17 P1-2（活跃文档不得含逆向依据，已修） | — | 跨域重复 |

## D8 git 卫生与门禁自身（8 真 / 1 撤回 / 1 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `game_dev_pipeline.sh:149-158` + pipeline 目录 — BRIEF_01..99 全生成但 ROUND 仅 01..24，第 25–33 共 9 轮静默空缺；G6 既不调用 `--verify` 也不校验上一轮 ROUND 存在，`--status` 只列已产出轮次不报缺 — `生成 BRIEF 后 return 0` | **P2** | 真问题 |
| D8-02 | 工作树 `?? rev64/forward/audit/pipeline/ROUND_ANGLES.md` + `?? .../SUBAGENT_INSTRUCTIONS.md`（本轮实读 `git status --short`）— 子代理"必读/纪律"两份文件未入库，新 clone 无此二文件则审计纪律无法继承，与 D8-09（hook 未入库）同型 — `?? .../SUBAGENT_INSTRUCTIONS.md` | **P2** | 真问题 |
| D8-03 | `pre_commit_hash_guard.sh:5` — `cd "$(git rev-parse --show-toplevel)" || exit 0`：cd 失败时钩子返回 0 放行提交（静默降级假绿，§9 第3型） — `cd ... || exit 0` | P3 | 真问题 |
| D8-04 | `pre_commit_hash_guard.sh:6` — `STAGED=$(git diff --cached --name-only)` 不查 rc；git diff 失败→STAGED 空→`:7` grep 无匹配→跳过哈希门禁→提交放行 — `STAGED=$(git diff --cached --name-only)` | P3 | 真问题 |
| D8-05 | `pre_commit_hash_guard.sh:8` — 校验日志写固定 `/tmp/precommit_hash_check.log`，并发提交/多 worktree 互相覆盖，且非工作区认可的 `/tmp/opencode` — `>/tmp/precommit_hash_check.log 2>&1` | P3 | 真问题 |
| D8-06 | `install_hooks.sh:8` — `cp rev64/tools/pre_commit_hash_guard.sh "$HOOKS/pre-commit"` 无条件覆盖已有钩子，无备份/无差异提示，开发者自定义 pre-commit 被静默吞掉 — `cp ... "$HOOKS/pre-commit"` | P3 | 真问题 |
| D8-07 | `hash_baseline_consistency_check.py:67-77` — phase3 两处校验以 `if p3_table and p3_evid:` 为前提，正则一失配整段跳过而非 FAIL；与 sync 脚本 `sub_required()` 强制 ≥1 命中口径相反（静默降级） — `if p3_table and p3_evid:` | P3 | 真问题 |
| D8-08 | `hash_baseline_consistency_check.py:22-24,49-52` — 只实算 APK 本体 md5，不校验 MANIFEST:23 / INDEX:66 记录的 arm64 so md5（`54c55747`）；so 基准手改/漂移门禁无感（ROUND_24 D6-04 只记 phase0/1/2，未记 so） — 全文无 SO_MEMBER 路径 | P3 | 真问题 |
| D8-09 | `install_hooks.sh:1-11` / `.git/hooks/pre-commit` — 钩子上次 clone 需手动跑 install，无自动安装/`test -x` 前置检查 — 撤回：本轮实读 `.git/hooks/pre-commit` 已安装且与 `pre_commit_hash_guard.sh` 逐字节 diff 一致，当前环境生效（新 clone 风险归 D8-02 同源记录） | — | 撤回误报 |
| D8-10 | `hash_baseline_consistency_check.py:65-77` — phase0/1/2 MANIFEST md5 从不实算比对 — ROUND_24 D6-04（归 D6-07 主域） | — | 跨域重复 |

## D9 正向业务对齐（0 真 / 3 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `jni.rs:1281` — 疑版本文案"1.6.8"硬编码与 APK versionName 漂移 — 撤回：当前 MANIFEST/INDEX 包名版本仍 1.6.8，无实测分叉（ROUND_24 D9-03 仅记未来风险） | — | 撤回误报 |
| D9-02 | `ui.rs:182-186` — 疑 difficulty_select 重置 cfg 开关 — 撤回：ROUND_24 D9-04 已记为设计取舍（电脑变着=统一难度），非缺陷 | — | 撤回误报 |
| D9-03 | `ui.rs:191-198` — 疑两人新局沿用旧棋盘 — 撤回：jni.rs:1188 走 difficulty_select 重建（ROUND_24 D9-R1） | — | 撤回误报 |
| D9-04 | `ui.rs:191-198` newgame_confirm 零调用死代码 — ROUND_24 D9-01 | — | 跨域重复 |
| D9-05 | `ui.rs:272-276` open_ingame_menu 零调用死代码 — ROUND_24 D9-02 | — | 跨域重复 |
| D9-06 | `jni.rs:1281` 软件信息文案硬编码版本 — ROUND_24 D9-03 | — | 跨域重复 |
| D9-07 | `ui.rs:182-186` difficulty_select 无条件 `cfg=[1,1,1,1,1]` — ROUND_24 D9-04 | — | 跨域重复 |
| D9-08 | `rules.rs:404-416` can_select_for_touch 与 apply_player_cell 语义并存 — ROUND_24 D9-05 | — | 跨域重复 |
| D9-09 | `ui.rs:496-517` Screen 枚举 9 变体与屏态切换全覆盖 — ROUND_24 屏态双清单已交叉 | — | 跨域重复 |
| D9-10 | `jni.rs:1476` 玩家输入缓冲/AI 催办 — ROUND_24 转队列（既定设计取舍，非缺陷） | — | 跨域重复 |

## D10 真机与设备侧（0 真 / 4 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `rust_all.sh:358` — 疑真机路线不清 `jq.<name>_res` 致混用抑制钩子 — 撤回：ROUND_24 D10-01 记为条件性（两路线混用），当前脚本单路线运行不触发 | — | 撤回误报 |
| D10-02 | `jni.rs:380-383` — 疑 `dumpseq_done` 先写致 setprop 失败重放 — 撤回：ROUND_24 D10-02 实测当前设备 setprop 正常，条件性未触发 | — | 撤回误报 |
| D10-03 | `e2e_touch_check.sh:12` — 疑 `prop()` 无 adb_ensure 自愈 — 撤回：ROUND_24 D10-03 已记，属设备半离线条件性边缘，非现行缺陷 | — | 撤回误报 |
| D10-04 | `e2e_touch_check.sh:32` — 疑 tap 98 1470 为 900×1600 特化 — 撤回：ROUND_24 D10-04 已记；`rust_all.sh:30-43` 的 tap() 已做 wm size 换算，两脚本口径不同但各自自洽 | — | 撤回误报 |
| D10-05 | `rust_all.sh:173-177` — wait_prop 15×1s 无总超时 — ROUND_24 D10-05 | — | 跨域重复 |
| D10-06 | `rust_all.sh:337-340` — 钩子 `fail` 被当 PASS（只判非 NONE） — ROUND_24 D2-01 | — | 跨域重复 |
| D10-07 | `rust_all.sh:245-253` — gametest 只验 `ok:*\|dark:*` 格式 — ROUND_24 D2-03 | — | 跨域重复 |
| D10-08 | `rust_all.sh:344-350` — logcat rc 检查（RTEST-008 修复） — ROUND_15 已修，复核生效 | — | 跨域重复 |
| D10-09 | `rust_all.sh:146-153` — 设备离线 PENDING 非 FAIL 口径 — ROUND_06 D2-03（已修） | — | 跨域重复 |
| D10-10 | `real_device.sh` / DEV_REAL 无属性路线 — ROUND_24 D10 已审 | — | 跨域重复 |

---

## 核验结论

1. **审计流水线完整性（D8-01，本轮最高价值）**：实读 pipeline 目录——`BRIEF_01..99.md` 99 份任务书全在，`ROUND_[0-9]*.md` 只到 `ROUND_24`（本轮 34 为跨轮补审）。第 25–33 共 **9 轮无台账**；`adversarial_audit_pipeline.sh --verify` 会对缺轮 `bad++`（D2-03 撤回"不报缺"的怀疑），但 `game_dev_pipeline.sh:149-158` 的 G6 从不调用 `--verify`，且只校验 BRIEF 存在即 `return 0` → 漏轮对全流程门禁不可见。属"判据存在但未接线"的门禁自身缺陷。
2. **工作树纪律文件未入库（D8-02）**：`git status --short` 实读两条 `??`——`ROUND_ANGLES.md`（本轮视角分配表）与 `SUBAGENT_INSTRUCTIONS.md`（子代理必读纪律）均未跟踪。本会话可读是因父会话刚生成；新 clone 按 `git ls-files` 取不到，`SUBAGENT_INSTRUCTIONS.md` 的"必读清单"在干净环境无法满足。与 ROUND_15/16 的 hook 未入库属同型 git 卫生缺口。
3. **pre-commit 钩子自身（D8-03/04/05/06）**：本轮实读 `.git/hooks/pre-commit` 已安装且与入库版逐字节一致（D8-09 因此撤回"当前环境缺席"的怀疑），但钩子内部三处降级仍真：cd 失败 `exit 0`、git diff rc 不查、固定 `/tmp` 日志并发覆盖；安装脚本 `cp` 无备份覆盖自定义钩子。均属 §9 第3型"静默降级"。
4. **哈希基准门禁（D8-07/08/D6-07）**：`sync_rust_hash_baseline.py` 已用 `sub_required()` 强制每处 ≥1 命中（ROUND_11 D2-N1 修复生效），但**校验侧** `hash_baseline_consistency_check.py:67` 仍用 `if p3_table and p3_evid:` 条件跳过，两侧口径不对称；且校验只覆盖 APK 本体与 phase3 两处，对 MANIFEST:23 记录的 APK 内 so md5 与 phase0/1/2 无消费点。
5. **假绿三型本轮分布**：判据恒真 → D2-05（三锚点 verify，前轮已记）；管道吞码 → 本轮未发现新增（rebuild:78 有 pipefail，D2-04 撤回）；静默降级 → D8-03/04/05/07 共 4 条，主视角命中。
6. **"修后残留"方法再验证**：ROUND_11 修了 sync 脚本的静默假绿，本轮转查其**对侧校验脚本**，发现条件跳过（D8-07）——延续"审计修复引入的工具本身"方法，不只信"已修"标签。
7. **诚实边界**：本轮纯静态，无设备/编译/运行时实测，故 P0=0；12 条真问题中 10 条为 P3（静态可定位但未实测触发），2 条 P2（审计流水线缺轮 + 纪律文件未入库，均为目录/工作树实读）。

## Top P0

本轮无 P0（纯静态审计，无精确实测证据）。最高优先为两条 **P2**（非 P0）：

1. **P2 — D8-01**：给 `game_dev_pipeline.sh` G6 加"上一轮 ROUND 存在且 --verify 通过"前置判据；补跑 ROUND_25–33 或在台账中显式标注这些轮次作废，避免 99 份 BRIEF 与 24 份 ROUND 的口径断裂。
2. **P2 — D8-02**：把 `ROUND_ANGLES.md` / `SUBAGENT_INSTRUCTIONS.md` 纳入版本库，或把其内容并入已入库的 `AUDIT_CHECKLIST.md`；当前工作树两条 `??` 是新 clone 审计纪律静默缺席的根源。

次优先 P3：D8-03/04（钩子失败路径 `exit 0`/不查 rc）、D8-06（安装覆盖无备份）、D8-07/08（基准校验条件跳过 + so 基准无消费）。

## 方法论沉淀

- **主视角深度优先**：D8 开满 10 条且 8 条为真问题，其余 9 域以"撤回 + 跨域重复"如实补足，不把前轮旧项包装成新发现。
- **实读优先于记忆**：`git status`、`git log`、BRIEF/ROUND 文件清单、`.git/hooks/pre-commit` 逐字节 diff 均为本轮现场实取；D8-09 因实读与记忆冲突而撤回。
- **去重纪律**：D1/D2/D3/D4/D5/D6/D7/D9/D10 共 60 条标"跨域重复（↔ROUND_nn）"，逐条对应往轮台账；同一问题（如 `asset.rs:292`）在 D1/D4 双域出现时归 D4 主域、D1 标撤回。

---

候选总数=100，真问题=12／撤回=28／跨域重复=60／未开域=0。
自查：`grep -cE '^\| *[A-Z][0-9]+-[0-9]+ *\|'` = 100（10 域 × 10 行）；域表 12+28+60=100；三锚点「域」「撤回」「P0」齐备。
