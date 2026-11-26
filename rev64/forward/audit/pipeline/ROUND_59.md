# 对抗审计台账 ROUND 59

> 生成：2026-11-25 ｜ 任务书：`BRIEF_59.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：`?? SUBAGENT_INSTRUCTIONS.md` / `?? ROUND_ANGLES.md`（审计中并行出现 `?? ROUND_34.md`，W 类）｜ 方法：静态逐行审计（未连设备、未 cargo build/test）
> 本轮主视角：**git 卫生与门禁自身（钩子 / 基准 / 假绿三型 / PIPESTATUS / 工作树）**

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | 工具代码自身（非 crate）的假绿疑点 | 0 | 5 | 5 |
| D2 工具链门禁 | 钩子/哈希/状态正则/静默降级/符号门禁 | 7 | 2 | 1 |
| D3 文档一致性 | 脚本注释↔行为/BRIEF 死链/报告口径 | 5 | 2 | 3 |
| D4 渲染 GL | 判据脚本中的渲染检查（非渲染域主域） | 0 | 5 | 5 |
| D5 事件规则 | 钩子/60 局判据（归 D2/D5 主域） | 0 | 4 | 6 |
| D6 交付物包管理 | 哈希基准的 clone/phase3 边界 | 2 | 2 | 6 |
| D7 翻译忠实度 | 空实现/逆向依据扫描（归 D2/G0 主域） | 0 | 4 | 6 |
| D8 git 卫生与规范 | 钩子实现/审计文档入库/工作树 | 4 | 3 | 3 |
| D9 正向业务对齐 | 已修项复核（归 ROUND_24 主域） | 0 | 4 | 6 |
| D10 真机与设备侧 | 截图/尺寸/钩子判据的门禁侧 | 2 | 2 | 6 |
| **合计** | | **20** | **33** | **47** |

分级：**P0 = 0**（静态审计无设备实测）／**P1 = 1**（D2-01 门禁写而不判，静态决定性）／**P2 = 4**／**P3 = 15**。
未开域：**0**（10 域全开；D1/D4/D5/D7/D9 非本轮主视角，真问题记 0，如实以撤回/跨域补足，不硬凑）。

---

## D1 代码质量（0 真 / 5 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `rev64/tools/ui_control_audit.py:200-201` — 怀疑空实现扫描写而不判 — `print(f"✗ 空实现：...")` | — | 跨域重复（归 D2-01 主域） |
| D1-02 | `rev64/tools/ui_control_audit.py:209` — 怀疑逆向依据扫描写而不判 — `print(f"✗ 逆向依据：...")` | — | 跨域重复（归 D2-01 主域） |
| D1-03 | `rev64/tools/hash_baseline_consistency_check.py:30` — `open(APK,"rb").read()` 无 `with` 疑句柄泄漏 — `hashlib.md5(open(APK,"rb").read())` | — | 撤回误报：CPython 引用计数即时回收且脚本短命，非缺陷 |
| D1-04 | `rev64/tools/pre_commit_hash_guard.sh:16` — 怀疑末尾无条件 `exit 0` 吞失败 — `exit 0` | — | 撤回误报：`:9-14` 已显式 `rc=$?` 并 `exit 1`，末尾是正常路径 |
| D1-05 | `rev64/tools/install_hooks.sh:4` — 怀疑 `set -e` 无 pipefail — `set -e` | — | 撤回误报：脚本仅 cp/chmod/echo，无管道，pipefail 无关 |
| D1-06 | `rev64/tools/rebuild_rust_apk.sh:35` — 14 符号门禁 `-ge` 弱判据 — `[ "$NSYM" -ge 14 ]` | — | 跨域重复（归 D2-02 主域） |
| D1-07 | `rev64/tools/rust_all.sh:12` — `set -uo pipefail` 无 `-e` — `set -uo pipefail` | — | 跨域重复（↔ROUND_01 D2-05 持续） |
| D1-08 | `.git/hooks/pre-commit` — 怀疑钩子不可执行致门禁缺席 — `stat` 实为 `-rwxr-xr-x (755)` | — | 撤回误报：实测 755 可执行 |
| D1-09 | `rev64/tools/adversarial_audit_pipeline.sh:94` — `--status` 正则漏撤回/跨域行 — `grep -cE '^\| *[A-Z][0-9]+-[0-9]+ *\|'` | — | 跨域重复（归 D2-06 主域） |
| D1-10 | `rev64/tools/fuzz_all.sh:42` — 怀疑 `A_RC` 捕获错位置 — `A_RC=$?` | — | 撤回误报：命令替换在分支内、`$?` 紧随赋值，捕获正确 |

## D2 工具链门禁（7 真 / 2 撤回 / 1 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `rev64/tools/ui_control_audit.py:191-215` — 「自创 UI/逆向依据扫描」只 `print("✗")`，从不增 `diff_count`，`:215` 仍 `return 0 if diff_count==0` → 空实现/逆向依据命中也报 PASS；G3 与 FORWARD_AUDIT.md:11 把它当"差异=0"证据 — `print(...); return 0 if diff_count == 0 else 2` | **P1** | 真问题（NEW，静态决定性；G0 forward_purity_check 虽重复覆盖，但本门禁声明的判据失效） |
| D2-02 | `rev64/tools/rebuild_rust_apk.sh:35` — 14 符号门禁用 `-ge 14`（≥14），而 `rust_all.sh:80` 用 `=14`；多导出 JNI 符号可过 G4 却在 G1 失败，两门禁口径分叉 — `[ "$NSYM" -ge 14 ]` | P3 | 真问题（NEW） |
| D2-03 | `rev64/tools/hash_baseline_consistency_check.py:67,73` — phase3 校验以「apk 存在且两正则命中」为前提，apk 缺失或格式变动即静默跳过（`errs` 不加）→ 静默降级型假绿，与文件头「三处一致」承诺不符 — `if os.path.exists(p3_apk)...; if p3_table and p3_evid:` | P3 | 真问题（NEW，区别于 ROUND_24 D6-04「phase0/1/2 从未校验」） |
| D2-04 | `rev64/tools/pre_commit_hash_guard.sh:5` — `cd "$(git rev-parse --show-toplevel)" || exit 0`：取根目录失败即静默放行整个哈希门禁（静默降级型） — `cd ... || exit 0` | P3 | 真问题（NEW） |
| D2-05 | `rev64/tools/pre_commit_hash_guard.sh:8,12` — 固定共享日志 `/tmp/precommit_hash_check.log`，并发提交/跨会话互相覆盖，失败诊断可被后写覆盖 — `>/tmp/precommit_hash_check.log 2>&1` | P3 | 真问题（NEW，区别于 ROUND_06 D2-09 的 gdp 日志） |
| D2-06 | `rev64/tools/adversarial_audit_pipeline.sh:94` — `--status` 正则 `^\| *[A-Z][0-9]+-[0-9]+ *\|` 只计编号真行，`撤回`/`跨域` 行不计 → 进度候选数偏低（ROUND_02 D2-08 修后残留） — `n=$(grep -cE ...)` | P3 | 真问题（NEW 侧面） |
| D2-07 | `rev64/tools/build_phases.sh:185,187` — `refs_n=$(... grep -c . \|\| true)`，refs 文件缺失时 `refs_n=""`，`[ "$refs_n" -gt 0 ]` 在 `if` 条件里失败不触发 `set -e` → spak_res 资源门禁静默跳过 — `grep -c . \|\| true` | P3 | 真问题（NEW；`inject_spak_res:94` 仅在构建路径守，verify-only 路径无） |
| D2-08 | `D2-R1`：`rebuild_rust_apk.sh:108` `install\|grep -q Success` 疑管道吞码 — 撤回：`set -uo pipefail` 下 adb 失败使管道非零，走 `:114 INSTALL_FAILED=1` 且 `:138 exit 1` | — | 撤回误报 |
| D2-09 | `D2-R2`：`fuzz_all.sh:43` `grep\|tail` 疑吞 `A_RC` — 撤回：`:42 A_RC=$?` 在命令替换后独立捕获，`:43` 仅展示 | — | 撤回误报 |
| D2-10 | `game_dev_pipeline.sh:41` `/tmp/gdp_${id}.log` 固定路径 → 归 ROUND_06 D2-09（并发覆盖属同文件新侧面，不重复计真） | — | 跨域重复 |

## D3 文档一致性（5 真 / 2 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `rev64/tools/fuzz_all.sh:8-14` — 头部仍称「三段 A/B/C」+「A/B/C 全 PASS=渗透轮达成」，而 `:46-48` 已删 B/C 段 → 门禁说明与实现相反 — `# 判据：A/B/C 全 PASS = 渗透轮达成` | P3 | 真问题（NEW） |
| D3-02 | `rev64/tools/game_dev_pipeline.sh:179` vs `:96` — G3 报告定义写「ui_icon_pos(自洽)」是独立门禁，实际 `:96` 调的是 `ui_control_audit.py`；读者按报告找判据会找错 — `ui_icon_pos(自洽) + geometry_const` | P3 | 真问题（NEW，区别于 ROUND_06 D3-01 的 G6 误读） |
| D3-03 | `rev64/forward/audit/pipeline/BRIEF_59.md:23` — 指向已删除的 `INDEX_REVERSE_REFERENCE.md`（`3dec38fc` 删除），全仓 91 个 BRIEF 含同一死链，任务书资料索引不可达 — `- 逆向参考：...INDEX_REVERSE_REFERENCE.md` | P3 | 真问题（NEW） |
| D3-04 | `rev64/tools/game_dev_pipeline.sh:183` — G7 报告写「fuzz_all --quick（正向C + 32位翻译体 + dispatch）」，但 `fuzz_all.sh:46-48` 逆向段已全删 → 报告口径陈旧 — `# - G7 渗透：fuzz_all --quick（正向C + 32位翻译体 + dispatch）` | P3 | 真问题（NEW） |
| D3-05 | `rev64/tools/pre_commit_hash_guard.sh:4` — 注释称「APK 缺失则跳过」，但 `hash_baseline_consistency_check.py:56-57` 对 APK 缺失返 rc=2 → 钩子实际阻断提交，注释与行为相反 — `# 仅当...APK 缺失或文档未改动则跳过` | P3 | 真问题（NEW） |
| D3-06 | `FORWARD_AUDIT.md:12` 声称哈希门禁「实算=MANIFEST=INDEX+phase3两处」与 D2-03 矛盾 — 撤回：本轮实算三值一致（81808a84/54c55747/98f56e7f），D2-03 是潜伏条件缺陷非现行错值 | — | 撤回误报 |
| D3-07 | `FORWARD_AUDIT.md:14` 称「逆向段已移除」与 fuzz_all 头部矛盾 — 撤回：FORWARD_AUDIT 正确，陈旧的是 fuzz_all 头部（归 D3-01），不重复计 | — | 撤回误报 |
| D3-08 | `dist/MANIFEST.md:2` 生成日固定 2026-11-17 → 归 ROUND_11/12 D6-08 | — | 跨域重复 |
| D3-09 | `rev64/forward/docs_rs/INDEX_FORWARD.md:28` 规模 8092 行/135 测试 → 归 ROUND_24 D3-01 | — | 跨域重复 |
| D3-10 | `rev64/forward/src_rs_rust/src/save.rs:4` 模块头「强制全 revealed=1」→ 归 ROUND_24 D3-04 | — | 跨域重复 |

## D4 渲染 GL（0 真 / 5 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `rev64/tools/rust_all.sh:224-232` — GPU 出屏判据（render_ok + 色数≥6）— `wait_prop jq.gpu_state render_ok` | — | 跨域重复（归 D10 主域） |
| D4-02 | `rev64/tools/rust_all.sh:235-239` — 非黑比>0.85 出屏判据 — `wait_screen boot` | — | 跨域重复（归 D10 主域） |
| D4-03 | `rev64/tools/rust_all.sh:394,396` — 真机 board 截图 rc 未查，图标判据读陈旧图 — `real_cap board >/dev/null 2>&1` | — | 跨域重复（归 D10-01 主域） |
| D4-04 | `rev64/forward/src_rs_rust/src/wgpu_thread.rs:209` — cached_size 首帧后不刷新 → 归 ROUND_24 D4-01 | — | 跨域重复 |
| D4-05 | `rev64/forward/src_rs_rust/src/render/gpu.rs:375` — `quads.is_empty()` 误判 GPU 失败 → 归 ROUND_24 D4-06 | — | 跨域重复 |
| D4-06 | `game_dev_pipeline.sh:84` 疑吞 render_ui 失败 — 撤回：`:84 || return 1` 已阻断 | — | 撤回误报 |
| D4-07 | `game_dev_pipeline.sh:88-91` 疑吞 ui_* 失败 — 撤回：每步 `|| return 1` 且日志追加 `_full.log`（ROUND_10 D2-N1 已修） | — | 撤回误报 |
| D4-08 | `fuzz_all.sh:46` 删 B/C 疑影响渲染判据 — 撤回：B/C 是 32 位内存/dispatch fuzz，非渲染 | — | 撤回误报 |
| D4-09 | `rebuild_rust_apk.sh:35` 14 符号疑与渲染相关 — 撤回：属 JNI 门禁，归 D2-02 | — | 撤回误报 |
| D4-10 | `ui_control_audit.py:130-166` 疑为渲染判据 — 撤回：是控件几何对账（文档一致域），非 GL 渲染 | — | 撤回误报 |

## D5 事件规则（0 真 / 4 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `rev64/tools/rust_all.sh:330-340` — 钩子结果属性 savetest/cfgtest/endtest 验 ok、其余验非 NONE — `for h in savetest cfgtest endtest` | — | 跨域重复（↔ROUND_24 D2-01 持续） |
| D5-02 | `rev64/tools/rust_all.sh:244-253` — 60 局判据只验 `ok:*\|dark:*` 格式 — `case "$GV" in ok:*\|dark:*)` | — | 跨域重复（↔ROUND_24 D2-03） |
| D5-03 | `rev64/tools/ui_control_audit.py:200` — `let _ =` 空实现扫描 — `re.search(r"let _ = (\w+);")` | — | 跨域重复（归 D2-01 主域） |
| D5-04 | `rev64/tools/fuzz_all.sh:36-40` — F1-F5 渗透判据 — `fuzz_probe_check.py --offline` | — | 跨域重复（归渗透域，非事件规则） |
| D5-05 | `rev64/forward/src_rs_rust/src/rules.rs:245` — 大本营第二道门 `d_rank=rank_of(dst)` → 归 ROUND_24 D5-01（已修） | — | 跨域重复 |
| D5-06 | `rev64/forward/src_rs_rust/src/ui.rs:267-269` — restart 同屏 no-op → 归 ROUND_24 D1-02（已修） | — | 跨域重复 |
| D5-07 | `rust_all.sh:348` Fatal 计数疑吞 logcat rc — 撤回：`:344-346` 先查 `LC_RC`/空输出，已修（RTEST-008） | — | 撤回误报 |
| D5-08 | `rust_all.sh:189` `jq.gpu_state NONE` 疑清不掉致假绿 — 撤回：出屏判据已改用截图非黑比（`:194-239`），不靠该属性 | — | 撤回误报 |
| D5-09 | `build_phases.sh:57` `NC` 疑被 `|| true` 吞成假绿 — 撤回：`:58 [ "$NC" = "14" ]` 仍阻断 | — | 撤回误报 |
| D5-10 | `fuzz_all.sh:44` 疑 `FAILS` 计数不增 — 撤回：`A_RC -ne 0` 时 `FAILS=$((FAILS+1))`，`:59` 据实 exit 1 | — | 撤回误报 |

## D6 交付物包管理（2 真 / 2 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `rev64/tools/hash_baseline_consistency_check.py:56-57` — `.gitignore` 忽略 `dist/phase_rs_rust.apk`，新 clone 无 APK → `real_md5()` 返 None → rc=2；pre-commit 钩子在提交 MANIFEST/INDEX 时必阻断（反向误 FAIL，静默降级另一型） — `if real is None: ... return 2` | P3 | 真问题（NEW） |
| D6-02 | `rev64/tools/sync_rust_hash_baseline.py:66` — phase3 md5 同步以 `os.path.exists(phase_apk)` 为前提，文件缺失即跳过；配合 D2-03 哈希门禁也跳过 → phase3 基准陈旧仍全绿 — `if os.path.exists(phase_apk):` | P3 | 真问题（NEW） |
| D6-03 | `dist/MANIFEST.md:22` 与实算 APK md5 不一致 — 撤回：本轮实算 `81808a841b45fc56a9def23ac816856f` = 文档值，新鲜 | — | 撤回误报 |
| D6-04 | `dist/MANIFEST.md:17` 64 位 so 基准指向 C 树 — 撤回：ROUND_24 D6-01 已记，本域不重复 | — | 撤回误报 |
| D6-05 | `rev64/tools/rebuild_rust_apk.sh:106-124` 硬编码 IP / 不 source device.env → 归 ROUND_05/06 D6-01 | — | 跨域重复 |
| D6-06 | `rev64/tools/rebuild_rust_apk.sh:121` 对账用本地 target so → 归 ROUND_05 D6-04 | — | 跨域重复 |
| D6-07 | `rev64/tools/build_phases.sh:23` zipalign 绝对路径 → 归构建环境域 | — | 跨域重复 |
| D6-08 | `rev64/tools/build_phases.sh:252` verify-only `exit 0` → 撤回史（ROUND_06 W-04），归 D2 | — | 跨域重复 |
| D6-09 | `rev64/tools/game_dev_pipeline.sh:130` G4 返 rebuild_rc → 归 ROUND_12 D6-N1 | — | 跨域重复 |
| D6-10 | `rev64/tools/game_dev_pipeline.sh:96-102` ui_control_audit 门禁 → 归 D2-01 主域 | — | 跨域重复 |

## D7 翻译忠实度（0 真 / 4 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `rev64/tools/ui_control_audit.py:202-209` — 逆向依据正则 `rev_pat` 只 print 不入 diff_count — `if rev_pat.search(line) and line.strip().startswith("//")` | — | 跨域重复（归 D2-01 主域） |
| D7-02 | `rev64/tools/forward_purity_check.py:62-65` — HISTORY_DOCS 按文件名前缀豁免（ROUND_*/BRIEF_*/AUD_/GATE_REPORT） — `re.match(r"^(ROUND_\d+|BRIEF_\d+|AUD_|GATE_REPORT)", bn)` | — | 跨域重复（归 G0 正向纯度主域） |
| D7-03 | `rev64/tools/forward_purity_check.py:27-36` — 扫描范围仅 RUST+DOCS，不含 tools/ 与 audit/ — `for base, pattern in ((RUST,...), (DOCS,...))` | — | 跨域重复（归 G0 正向纯度主域） |
| D7-04 | `rev64/forward/src_rs_rust/src/save.rs:4` — 模块头「强制全 revealed=1」与实现相反 → 归 ROUND_24 D3-04 | — | 跨域重复 |
| D7-05 | `forward_purity_check.py:63` 裸 `0x` 正则疑过严 — 撤回：ROUND_18 已收窄为 5 位+并排白名单，负向自检 rc=2 生效 | — | 撤回误报 |
| D7-06 | `ui_control_audit.py:212` 自烘焙图集 `!` 打印疑不阻断 — 撤回：属设计自主（UI_AUTONOMOUS_DESIGN），非缺陷 | — | 撤回误报 |
| D7-07 | BRIEF 死链疑属逆向依赖 — 撤回：死链归 D3-03 文档域，门禁 purity 不扫 audit/ 属 D7-03 | — | 撤回误报 |
| D7-08 | `rev64/tools/fuzz_all.sh:47` 「原 B/C 依赖逆向已移除」疑残留逆向代码 — 撤回：仅注释，无逆向执行路径 | — | 撤回误报 |
| D7-09 | `rev64/forward/audit/FORWARD_AUDIT.md:19` OnBluetooth 空实现 → 归 ROUND_24 诚实边界（保 14 符号） | — | 跨域重复 |
| D7-10 | `rev64/forward/docs_rs/INDEX_FORWARD.md:28` 规模数字漂移 → 归 ROUND_24 D3-01 | — | 跨域重复 |

## D8 git 卫生与规范（4 真 / 3 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `rev64/forward/audit/pipeline/SUBAGENT_INSTRUCTIONS.md:1` — 文件处于 `??` 未跟踪状态（本轮 `git status` 实读），审计纪律/格式/硬约束未入库 → 新 clone 无流水线执行规范 — `git status: ?? .../SUBAGENT_INSTRUCTIONS.md` | P2 | 真问题（NEW） |
| D8-02 | `rev64/forward/audit/pipeline/ROUND_ANGLES.md:1` — 同为 `??` 未跟踪，99 轮主视角轮换表未入库 → 子代理去重/视角分配无权威源 — `git status: ?? .../ROUND_ANGLES.md` | P3 | 真问题（NEW） |
| D8-03 | `rev64/tools/pre_commit_hash_guard.sh:7` — 触发正则含 `dist/phase_rs_rust.apk`，但该 APK 被 `.gitignore` 忽略（`*.apk`）永不进 staged → 死分支，误导维护者以为 APK 变更会触发校验 — `grep -qE 'dist/MANIFEST.md\|...\|dist/phase_rs_rust.apk'` | P3 | 真问题（NEW） |
| D8-04 | `rev64/tools/install_hooks.sh:8-9` — 安装后不校验 `cmp` 源与安装副本是否一致（仅 cp+chmod），钩子被本地手改后 `install_hooks` 重跑静默覆盖/被覆盖无提示 — `cp rev64/tools/pre_commit_hash_guard.sh "$HOOKS/pre-commit"` | P3 | 真问题（NEW） |
| D8-05 | `.git/hooks/pre-commit` 不在版本库 — 撤回：`install_hooks.sh` 入库且提供安装路径，属既定设计（ROUND_24 D8-02 已记），不重复 | — | 撤回误报 |
| D8-06 | `git config core.hooksPath` 疑被改致钩子失效 — 撤回：实读 unset，`.git/hooks` 生效 | — | 撤回误报 |
| D8-07 | 审计中 `?? ROUND_34.md` 出现（并行子代理）疑污染本轮 — 撤回：仅未跟踪台账文档，源码/基准零改动，本轮行号按当前文件复核（W 类） | — | 撤回误报 |
| D8-08 | `game_dev_pipeline.sh:14` `set -uo pipefail` 无 `-e` → 归 ROUND_01 D2-05 | — | 跨域重复 |
| D8-09 | `dist/MANIFEST.md:22` 哈希随 G4 回写被 git 跟踪 → 归 ROUND_12 D8-N1 | — | 跨域重复 |
| D8-10 | `BRIEF_59.md:23` 死链 → 归 D3-03 主域 | — | 跨域重复 |

## D9 正向业务对齐（0 真 / 4 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `rev64/tools/rust_all.sh:330-340` — 真机钩子链路判据（非业务本身）— `wait_prop "jq.${h}_res" ok` | — | 跨域重复（归 D5-01） |
| D9-02 | `rev64/tools/rust_all.sh:267-274` — 切明棋 tap 坐标判据 — `wait_prop jq.difficulty 1_0` | — | 跨域重复（归 D10 主域） |
| D9-03 | `rev64/tools/game_dev_pipeline.sh:181` — 报告「G5 五判据」口径 → 归 D10 | — | 跨域重复 |
| D9-04 | `rev64/forward/src_rs_rust/src/ui.rs:183` — `st.cfg=[1,1,1,1,1]` 重置用户设置 → 归 ROUND_24 D9-04 | — | 跨域重复 |
| D9-05 | `rev64/forward/src_rs_rust/src/jni.rs:1281` — 版本文案硬编码 1.6.8 → 归 ROUND_24 D9-03 | — | 跨域重复 |
| D9-06 | `FORWARD_AUDIT.md:19` OnBluetooth 空实现疑违反「无空实现」— 撤回：保 smali 14 符号契约的诚实边界，ROUND_24 已核 | — | 撤回误报 |
| D9-07 | `FORWARD_AUDIT.md:33` 60 局全和棋疑业务分叉 — 撤回：单测已覆盖胜/困毙/和棋三分支，父会话核验不成立 | — | 撤回误报 |
| D9-08 | `FORWARD_AUDIT.md:34` ai_force_due 动画冲突疑 bug — 撤回：既定设计取舍，父会话核验不改 | — | 撤回误报 |
| D9-09 | `fuzz_all.sh:48` 「正向渗透=A 段」疑覆盖不足 — 撤回：纯正向指令下逆向段已删，属范围收缩非缺陷 | — | 撤回误报 |
| D9-10 | `rev64/forward/docs_rs/SPEC_HUMAN_PLAY.md` cfg4 门同步 → 归 ROUND_24 父会话核验（db145cfc 已修） | — | 跨域重复 |

## D10 真机与设备侧（2 真 / 2 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `rev64/tools/rust_all.sh:394-397` — 真机 board 截图 `real_cap board >/dev/null 2>&1` 丢弃 rc，随后 `:396` 用固定路径 `/tmp/jq_ra_real_board.png` 喂 `ui_icon_pos_check` → 抓图失败时读上一轮陈旧图，图标判据假 PASS —— 截图失败也被当「渲染布局对齐」 — `real_cap board >/dev/null 2>&1` | P2 | 真问题（NEW，门禁侧静态决定性） |
| D10-02 | `rev64/tools/rust_all.sh:311-313` — 重进 pid 通过 `for ... 5 次 / sleep 1` 轮询无 adb 总超时，半离线每判据堆 5s（同类判据在 `:363-365` 为 10 次）— `for pn in 1 2 3 4 5` | P3 | 真问题（NEW 侧面，区别于 ROUND_24 D10-05 的 wait_prop） |
| D10-03 | `rust_all.sh:360,399` tombstone `ls -t\|grep -v pb\|head -1` 疑管道吞码 — 撤回：比较 `TOMB_BEFORE/TOMB_AFTER`，取不到均空判「无新 tombstone」正确 | — | 撤回误报 |
| D10-04 | `rust_all.sh:146` 设备离线 `timeout 5` 探测 — 撤回：及时 PENDING 非 FAIL，设计正确 | — | 撤回误报 |
| D10-05 | `rust_all.sh:173-177` wait_prop 15×1s 无总超时 → 归 ROUND_24 D10-05 | — | 跨域重复 |
| D10-06 | `rust_all.sh:188,302` 清触发文件不清 `_res` → 归 ROUND_24 D10-01 | — | 跨域重复 |
| D10-07 | `rev64/tools/e2e_touch_check.sh:12` prop() 无 adb_ensure → 归 ROUND_24 D10-03 | — | 跨域重复 |
| D10-08 | `rev64/tools/e2e_touch_check.sh:32-36` tap 98 1470 坐标特化 → 归 ROUND_24 D10-04 | — | 跨域重复 |
| D10-09 | `rev64/tools/rust_all.sh:224-232` GPU 出屏判据 → 归 D4-01 | — | 跨域重复 |
| D10-10 | `rev64/tools/rebuild_rust_apk.sh:106-124` 设备 IP 硬编码 → 归 D6 主域 | — | 跨域重复 |

---

## 核验结论（对主视角的逐条回答）

1. **pre-commit 钩子是否可信？** —— 部分不可信：固定共享日志（D2-05）、`cd||exit 0` 静默放行（D2-04）、触发正则含永不入 staged 的 APK（D8-03）；但 `git config core.hooksPath` 实为 unset、钩子 755 可执行，门禁确实生效，rc 判定链 `:9-14` 正确（撤回 D1-04）。
2. **哈希基准门禁自身是否有假绿？** —— 有潜伏面：phase3 两处在 apk 缺失/正则失配时静默跳过（D2-03），sync 脚本 phase3 同样条件同步（D6-02）；反向则有 fresh-clone APK 缺失必阻断提交的误 FAIL（D6-01）。当前实算 APK `81808a84…` / so `54c55747…` / phase3 `98f56e7f…` 三处一致，属条件缺陷非现行错值（撤回 D6 两条）。
3. **「判据写而不判」是否还在？** —— 是，本轮最高价值：`ui_control_audit.py:191-215` 的空实现/逆向依据扫描只打印不入 `diff_count`，`:215` 仍可 rc=0（D2-01，P1）；`build_phases.sh:185` refs 缺失时资源门禁静默跳过（D2-07）。这正是 CODE_STYLE §9 第 3 型（静默降级）在门禁脚本里的再现。
4. **PIPESTATUS / 假绿三型是否有新实例？** —— 未发现新的管道吞码（rebuild 的 install|grep、fuzz 的 A_RC、logcat rc 均已正确捕获，见 D2-R1/R2、D5 撤回）；新增集中在第 3 型（静默降级：D2-03/04/07、D6-02）与第 2 型判据恒真的变体（D2-01 写而不判、D2-02 弱符号门禁）。
5. **工作树 / git 卫生？** —— 审计起点 HEAD=`db145cfc`，`?? SUBAGENT_INSTRUCTIONS.md`、`?? ROUND_ANGLES.md` 未入库（D8-01/02）；审计中并行出现 `?? ROUND_34.md`（W 类，不计数）；源码与哈希基准零改动，本轮行号按当前文件复核。

## Top P0

本轮无 P0（静态审计，无设备实测，未发现可精确指认的数据丢失/崩溃级证据）。

最高优先级（非 P0，按影响面）：
1. **P1 — D2-01 `ui_control_audit.py:191-215`**：把空实现/逆向依据命中计入 `diff_count`（或在 `:215` 增独立计数器并纳入 rc），否则 G3 报告与 FORWARD_AUDIT.md:11 的「差异=0」是假绿证据。
2. **P2 — D10-01 `rust_all.sh:394-397`**：`real_cap board` 必须先判 rc，失败即 FAIL；图标判据改读本次唯一路径（如带 pid/seq 后缀），杜绝陈旧图假 PASS。
3. **P2 — D8-01/02**：把 `SUBAGENT_INSTRUCTIONS.md` / `ROUND_ANGLES.md` 纳入 git 跟踪，否则新 clone 的对抗审计流水线无纪律与视角权威源。

候选总数=100，真问题=20/撤回=33/跨域重复=47/未开域=0。
