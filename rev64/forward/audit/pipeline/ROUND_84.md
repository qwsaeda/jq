# 对抗审计台账 ROUND 84

> 生成：2026-11-25 ｜ 任务书：`BRIEF_84.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：`?? ROUND_32/34/43/47.md` + `?? ROUND_ANGLES.md` + `?? .../SUBAGENT_INSTRUCTIONS.md`（并发子代理产物 + 纪律文件未入库；本文件为新增输出）｜ 方法：静态逐行审计（未连设备、未 cargo build/test）
> 本轮主视角：**git 卫生与门禁自身（钩子/基准/假绿三型/PIPESTATUS/工作树）**
> 去重基准：审计启动时现存的 `ROUND_01~24.md` + `ROUND_32/34/43/47.md` + `FIX_QUEUE.md`；写作期间并发新增 `ROUND_25/38/39/40/45/46/49/54/58/67/72.md`，已按本轮 9 条真问题关键词逐项复核，无先记同项（如 ROUND_25 D8-02 为 `open(APK)` 异常保护、ROUND_67 D6-09 为 `rust_all.sh:163` 正面核验，均与本轮不同面）。ROUND_34（同视角）与 ROUND_43（纯正向合规）已记项一律标跨域重复，不重复计真问题。

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | unwrap/锁/生命周期/死代码（脚本实现质量含） | 0 | 3 | 7 |
| D2 工具链门禁 | 管道吞码/PIPESTATUS/钩子 rc/符号判据 | 2 | 2 | 6 |
| D3 文档一致性 | SPEC/INDEX/MANIFEST 口径与同步 | 0 | 3 | 7 |
| D4 渲染 GL | surface/尺寸/注释/纹理（只读复核） | 0 | 3 | 7 |
| D5 事件规则 | 规则门/反馈/AI 节奏（只读复核） | 0 | 3 | 7 |
| D6 交付物包管理 | 哈希基准同步/STORE/对齐/签名 | 1 | 2 | 7 |
| D7 翻译忠实度 | 规格追溯/逆向依据措辞（只读复核） | 0 | 3 | 7 |
| D8 git 卫生与门禁自身 | 钩子/基准/工作树/审计流水线（主视角） | 5 | 2 | 3 |
| D9 正向业务对齐 | 死代码/文案/开关（只读复核） | 0 | 3 | 7 |
| D10 真机与设备侧 | 属性/钩子/截图判据（只读，不连设备） | 1 | 4 | 5 |
| **合计** | | **9** | **28** | **63** |

分级：**P0 = 0**（纯静态审计，无设备/运行时实测，按纪律不造 P0）／**P1 = 0**／**P2 = 1**／**P3 = 8**。
未开域：**0**（10 域全开；D1/D3/D4/D5/D7/D9 本轮真问题为 0，如实记少，不把误报硬标成真问题）。

---

## D1 代码质量（0 真 / 3 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `adversarial_audit_pipeline.sh:104` — 疑 `[ -f ] && verify \|\| bad++` 优先级在 verify 失败时漏记 — `&&`/`\|\|` 左结合 | — | 撤回误报：`verify_round` 返 1 时 `||` 右侧 `bad++` 执行；缺文件时同样执行，逐分支推演正确 |
| D1-02 | `rust_all.sh:228` — 疑 screencap 失败时 `check_scene_colors` 读到上一轮陈旧截图假绿 — `exec-out screencap -p > /tmp/...` | — | 撤回误报：`:228` 每次 `>` 先截断文件，失败留空→python 取不到 c→继续重试，无陈旧图复用 |
| D1-03 | `game_dev_pipeline.sh:41,45` — 疑 `if "$@" >log; else local rc=$?` 吞掉命令真退出码 — `if ...; else local rc=$?` | — | 撤回误报：`if` 条件内命令的非零状态可被紧随的 `$?` 取得，ROUND_06 D2-05 已同型核实 |
| D1-04 | `jni.rs:629` — board_snapshot 三次独立 `with_lock` 取 sel/pending/棋盘，跨临界区撕裂快照 — ROUND_24 D1-01 | — | 跨域重复（归 ROUND_24 D1-01 主域） |
| D1-05 | `ui.rs:256-269` — restart 同屏 set_screen(Game) 为 no-op，pending_cell 残留 — ROUND_24 D1-02（`dcc6df6f` 已修） | — | 跨域重复（已修） |
| D1-06 | `log.rs:157-158` — 同一函数重复 `#[cfg(target_os="android")]` 属性 — ROUND_24 D1-03 | — | 跨域重复 |
| D1-07 | `log.rs:65-66` — CString 失败 fallback 写属性名 "invalid" 静默污染 — ROUND_24 D1-04 | — | 跨域重复 |
| D1-08 | `log.rs:68-72` — setprop 每次 `File::create` 探针文件，渲染循环持续 I/O — ROUND_24 D1-05 | — | 跨域重复 |
| D1-09 | `jni.rs:313-320,356-363` — with_lock/with_game 各自复制一份 Game 懒初始化 — ROUND_24 D1-09 | — | 跨域重复 |
| D1-10 | `render/gpu.rs:420,465,469` — 生产渲染三处 `as_ref().unwrap()` 无兜底 — ROUND_34 D1-01 | — | 跨域重复（归 ROUND_34 D1-01 主域） |

## D2 工具链门禁（2 真 / 2 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `rust_all.sh:159,163` — 设备 so/APK so 两条 `unzip\|md5sum` 管道均不查 rc；若两侧 unzip 同失败，两变量同为 `d41d8cd98f...` → 相等 → 假 PASS「设备 so 对账」，架空三方哈希口径 — `DH=$(adb exec-out unzip -p $P ... \| md5sum)` / `LH=$(unzip -p $WS/dist/phase_rs_rust.apk ...)` | P3 | 真问题（静态结构性；管道吞码型，本轮未实测双失败） |
| D2-02 | `jni_export_align_check.py:20,25` — JNI 14 符号门禁 ORIG 硬编码 `/tmp/orig/lib/armeabi/libjunqi.so`（工作区外、不入 git），且 `subprocess.run([...nm...]).stdout` 不查 returncode；新 clone 无该路径时 nm 输出空 → orig=0 → 恒 FAIL，门禁不可复用（fail-closed 非假绿） — `ORIG='/tmp/orig/...'; out=subprocess.run(...).stdout` | P3 | 真问题（可从源码直接复现路径依赖） |
| D2-03 | `sync_rust_hash_baseline.py:49-52` — 疑 `sub_required()` 只查 ≥1 命中会放过 0 命中 — 撤回：ROUND_11 D2-N1 已修，`n==0` 即 `raise RuntimeError`，G4 出口 rc=2 阻断 | — | 撤回误报 |
| D2-04 | `rust_all.sh:344-350` — 疑 `LC=$(adb logcat -d)` 管道吞 rc 致 0 Fatal 假绿 — 撤回：RTEST-008 已修，先取 `LC_RC` 且空输出即 FAIL | — | 撤回误报 |
| D2-05 | `adversarial_audit_pipeline.sh:76-78` — `--verify` 仅查三锚点、空壳文件即 PASS（判据恒真） — ROUND_02 D2-09 / ROUND_34 D2-05 | — | 跨域重复 |
| D2-06 | `adversarial_audit_pipeline.sh:94` — `grep -cE ... \|\| echo 0` 零匹配时 n 成两行 — ROUND_34 D2-01 | — | 跨域重复 |
| D2-07 | `rust_all.sh:12` — `set -uo pipefail` 无 `-e`，漏判调用静默降级 — ROUND_01 D2-05 | — | 跨域重复 |
| D2-08 | `game_dev_pipeline.sh:74` — G1 用 `--quick`，150 测试未全跑即 PASS — ROUND_24 D2-06 | — | 跨域重复 |
| D2-09 | `game_dev_pipeline.sh:149-158` — G6 只验 BRIEF 生成，不验 ROUND 台账产出 — ROUND_24 D2-07 | — | 跨域重复 |
| D2-10 | `rebuild_rust_apk.sh:78` — 疑 `if ! zipalign ... \| tail -1` 管道吞 rc — ROUND_34 D2-04 已撤（pipefail 生效） | — | 跨域重复（已撤，归 ROUND_34 D2-04） |

## D3 文档一致性（0 真 / 3 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `dist/MANIFEST.md:36` — 疑验签口径仍写 v1+v2 — `v1+v2+v3 = true` | — | 撤回误报：实读已含 v3（ROUND_34 D3-01 更正生效） |
| D3-02 | `dist/MANIFEST.md:22,23` — 疑 Rust APK/so 哈希已漂移 — `G4 sync 自动回写` | — | 撤回误报：ROUND_34 D6-02 已按 G4 幂等同步核实，本轮未实算 md5 |
| D3-03 | `SPEC_BUSINESS.md:68` — 疑 `EV_DEAD` 同归归属与 `state.rs` 矛盾 — `Ev::is_capture()` 单一真值 | — | 撤回误报：ROUND_34 D7-01 已核统一分类 |
| D3-04 | `INDEX_FORWARD.md:28` — 记 8092 行/135 测试，实测规模已超 — ROUND_24 D3-01 | — | 跨域重复 |
| D3-05 | `EXPERIENCE_LOG.md` vs `INDEX_FORWARD.md:28` — 测试数互相矛盾 — ROUND_24 D3-02 | — | 跨域重复 |
| D3-06 | `SPEC_HUMAN_PLAY.md:271-276` — §9.4 无 500ms/催办/输入缓冲 — ROUND_24 D3-03 | — | 跨域重复 |
| D3-07 | `save.rs:3` vs `:123-125` — 模块头「强制全 revealed=1」与实现相反 — ROUND_24 D3-04 | — | 跨域重复 |
| D3-08 | `jni.rs:190-192` vs `:9-11` — 催办 due=now 与「动画先播完」注释冲突 — ROUND_24 D3-05 | — | 跨域重复 |
| D3-09 | `log.rs:81-84` — 注释「native 读后删除」与 `_res` 真消费不符 — ROUND_24 D3-06 | — | 跨域重复 |
| D3-10 | `SPEC_HUMAN_PLAY.md:209` — §7 仍写「重建强制全 revealed=1」 — ROUND_24 D7-03 | — | 跨域重复 |

## D4 渲染 GL（0 真 / 3 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `asset.rs:292` — 疑 `Tex::White => unreachable!()` 可达致渲染线程 panic — `:267 texture_rgba` 先返 None | — | 撤回误报（归 D4 主域，ROUND_24 D4-R1 / ROUND_34 D4-01） |
| D4-02 | `wgpu_thread.rs:249` — 疑 400ms 注释处有未清理 JNI local ref — 实读为降载决策注释 | — | 撤回误报（ROUND_34 D4-02） |
| D4-03 | `render/gpu.rs:8` — 疑注释「禁止静默不画还报成功」与实现矛盾 — `:375 return None` + 调用方 cpu_fallback | — | 撤回误报（ROUND_34 D4-03） |
| D4-04 | `wgpu_thread.rs:209-229` — cached_size 首帧后永不重读，尺寸变化拉伸/黑边 — ROUND_24 D4-01 | — | 跨域重复 |
| D4-05 | `wgpu_thread.rs:121-124` — `attach_current_thread()` 无 detach，Activity 重建泄漏线程 — ROUND_24 D4-02 | — | 跨域重复 |
| D4-06 | `render/gles.rs:21-30` — button_hit 朴素归一化不走 ViewTransform（死代码） — ROUND_24 D4-03 | — | 跨域重复 |
| D4-07 | `asset.rs:700` — 选中框只在 `!c.is_empty()` 画，点空格落点无反馈 — ROUND_24 D4-04 | — | 跨域重复 |
| D4-08 | `asset.rs:161-175` — WINDOW_MS=320 与 jni.rs 注释 260ms 口径漂移 — ROUND_24 D4-05 | — | 跨域重复 |
| D4-09 | `render/gpu.rs:374` — `quads.is_empty()` 直接 None，合法空场景误判 GPU 失败 — ROUND_24 D4-06 | — | 跨域重复 |
| D4-10 | `wgpu_thread.rs:300` — 帧末固定 `sleep 400ms`（≈2.5fps） — ROUND_24 D4-07 | — | 跨域重复 |

## D5 事件规则（0 真 / 3 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `jni.rs:248` — 疑 `inv_check` 在 `Ev::Dead` 误判同归 — 动作内局部快照 + Dead 保留目标格 | — | 撤回误报（ROUND_24 D5-R1 / ROUND_34 D5-01） |
| D5-02 | `UiFx` 新增字段构造点漏填 — 8 处构造全 `..Default::default()` 或全字段 | — | 撤回误报（ROUND_24 D5-R2） |
| D5-03 | `inv_check` 的 `>3` 上限被合法同归突破 — 逐分支最多改 from/to 两格 | — | 撤回误报（ROUND_24 D5-R3） |
| D5-04 | `rules.rs:234-248` — 大本营第二道门 rank 透视（现 `:248` 已补 `dst.revealed`） — ROUND_24 D5-01（`dcc6df6f` 已修） | — | 跨域重复（已修） |
| D5-05 | `jni.rs:247-291` — `inv_check` 跨调用 static 快照悔棋后假 `over3` — ROUND_24 D5-02（已改局部快照） | — | 跨域重复（已修） |
| D5-06 | `gametest.rs:75-106` — 60 局全和棋、胜/困毙分支零覆盖但门禁恒绿 — ROUND_24 D5-03 | — | 跨域重复 |
| D5-07 | `jni.rs:1479` — AI 回合连点 Option 覆盖，先前输入静默丢失 — ROUND_24 D5-04 | — | 跨域重复 |
| D5-08 | `jni.rs:190-192,947-953` — `ai_force_due` due=now，下一 tick 即落子 — ROUND_24 D5-05 | — | 跨域重复 |
| D5-09 | `jni.rs:885-912` — `take_selected()` 先消费选中，can_move 失败则选中丢失 — ROUND_24 D5-07 | — | 跨域重复 |
| D5-10 | `rules.rs:259-261` — `is_camp(tr,tc) && !walkable` 收口冗余 — ROUND_24 D5-08 | — | 跨域重复 |

## D6 交付物包管理（1 真 / 2 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `sync_rust_hash_baseline.py:65-71` — phase3 两处 md5 回写以 `if os.path.exists(phase_apk)` 为前提；`.gitignore:9,12` 排除所有 APK，干净 tree 中 phase3.md5 永不回写，而 check 侧同样条件跳过（`hash_baseline_consistency_check.py:67`）→ 两侧对称静默，phase3 基准漂移不可见（sync 侧机制，ROUND_34 D8-07 记的是 check 侧） — `if os.path.exists(phase_apk): p3 = md5_bytes(...)` | P3 | 真问题（静态可复现；sync/check 不对称修复留半边） |
| D6-02 | `dist/MANIFEST.md:22,23` — 疑 Rust APK/so 哈希仍陈旧 — G4 sync 自动回写 | — | 撤回误报（ROUND_34 D6-02） |
| D6-03 | `build_phases.sh:193-205` — 疑 STORE 缺后置校验 — `:194` 捕获压缩 so 列表、非空即 FAIL | — | 撤回误报（ROUND_34 D6-03） |
| D6-04 | `dist/MANIFEST.md:17` — 64 位 so 基准仍指向 C 参考树 `src_rs/dist/` — ROUND_24 D6-01 | — | 跨域重复 |
| D6-05 | `rebuild_rust_apk.sh:74-76` — `cp spak_res/*` 全量注入，包体/口径与 refs 清单分叉 — ROUND_24 D6-02 | — | 跨域重复 |
| D6-06 | `build_phases.sh:89-108` — inject_spak_res 按 refs 清单，与 Rust APK 全量口径分叉 — ROUND_24 D6-03 | — | 跨域重复 |
| D6-07 | `hash_baseline_consistency_check.py:22-24` — phase0/1/2 md5 从不实算 — ROUND_24 D6-04（归 D6-07 主域） | — | 跨域重复 |
| D6-08 | `build_phases.sh:130` — zipalign `-f 4` 无 `-p`，与 Rust APK `-f -p 4` 分叉 — ROUND_34 D6-01 | — | 跨域重复 |
| D6-09 | `dist/MANIFEST.md` 三文档哈希非确定性漂移（历史 82a00fff） — ROUND_12 D8-N1（已修） | — | 跨域重复（已修） |
| D6-10 | `dist/MANIFEST.md:41-52` 真机五判据段 phase3/phase2 装机口径 — ROUND_15 D6 验签段已核 | — | 跨域重复 |

## D7 翻译忠实度（0 真 / 3 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `SPEC_BUSINESS.md:68` — 疑 `EV_DEAD` 与 `state.rs:158` 同归归属不一致 — `Ev::is_capture()` 已统一 | — | 撤回误报（ROUND_34 D7-01） |
| D7-02 | `SPEC_HUMAN_PLAY.md:4` — 疑含逆向地址违反纯正向 — 明示「不引用任何逆向地址」 | — | 撤回误报（ROUND_34 D7-02） |
| D7-03 | `gametest.rs:11-16` — 疑 `ai_step(_me)` 参数未用与 C 语义漂移 — ROUND_24 D7-04 记低风险命名 | — | 撤回误报（ROUND_34 D7-03） |
| D7-04 | `SPEC_HUMAN_PLAY.md:340` §13 追溯矩阵未列 4 新测试 — ROUND_24 D7-01 | — | 跨域重复 |
| D7-05 | `SPEC_BUSINESS.md:68` EV_DEAD 名级「同归」归属 — ROUND_24 D7-02 | — | 跨域重复 |
| D7-06 | `SPEC_HUMAN_PLAY.md:209` §7 复盘重建与 save.rs 相反 — ROUND_24 D7-03 | — | 跨域重复 |
| D7-07 | `gametest.rs:11-16` ai_step 参数语义漂移 — ROUND_24 D7-04 | — | 跨域重复 |
| D7-08 | `forward_purity_check.py:38` 裸 0x 正则仅小写 hex，大写地址漏检 — ROUND_43 D2-01 | — | 跨域重复（归 ROUND_43 主域） |
| D7-09 | `forward_purity_check.py:65-66` 只扫 `**/*.rs`/`**/*.md`，其余类型漏扫 — ROUND_43 D2-03 | — | 跨域重复（归 ROUND_43 主域） |
| D7-10 | `forward_purity_check.py:45` EMPTY_IMPL 正则只认 `let _ = x;` — ROUND_43 D2-04 | — | 跨域重复（归 ROUND_43 主域） |

## D8 git 卫生与门禁自身（5 真 / 2 撤回 / 3 跨域重复）★ 主视角

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `.git/hooks/pre-commit:6-8` + `hash_baseline_consistency_check.py:27-38` — 钩子用 `git diff --cached --name-only` 只作「触发条件」，校验脚本却 `open()` 读**工作树**文件；若先 `git add` 了陈旧 MANIFEST，随后 G4 sync 更新工作树，提交时钩子读到一致的工作树→PASS，而入库的是陈旧暂存 blob。钩子自述目的「防 git add 早于 G4 同步」结构性落空（两侧数据源不一致，静态确证） — `STAGED=$(git diff --cached --name-only)` / `open(MANIFEST, encoding="utf-8").read()` | **P2** | 真问题（本轮最高价值；git 时序竞态未真正关闭） |
| D8-02 | `forward_purity_check.py:78` — 否定声明白名单是**整行 substring 短路**：同一行含「不依赖逆向」即 `continue`，即便同行还有真实逆向依据（如「不依赖逆向资料，依据 0x39e14 反汇编实证」）也整行放行；ROUND_18 为修正则漏检引入的豁免本身成为新绕过面 — `if re.search(r"不认逆向\|不依赖逆向\|...", line): continue` | P3 | 真问题（修复自身的可绕过性，静态可构造） |
| D8-03 | `apk_so_hash_check.py:37,42-44,47` — 基准比对段算出 `MATCH`/`DRIFT` 却只 `print`，`main()` 返回值仅取决于 `same`；`DRIFT` 从不阻断。该工具 STATIC 判据自称「基准比对」实为写而不判（逆向侧工具，仅作门禁自身缺陷登记，不作正向开发依据） — `return 0 if same else 2` | P3 | 真问题（写而不判型，代码可直接复现） |
| D8-04 | `hash_baseline_consistency_check.py:56-57` + `.gitignore:9,12` — `real_md5()` 在 APK 不存在时返 None，`:56-57` 直接 `return 2`；而 `*.apk` 与 `dist/` 被 gitignore（仅 MANIFEST 例外），新 clone 中任何触及 MANIFEST 的提交都会被钩子以 rc=2 阻断——门禁在干净环境 fail-closed 不可用，合法文档改动被卡 — `if real is None: print("✗ APK 缺失"); return 2` | P3 | 真问题（工作树×gitignore 交互，可从 .gitignore 与源码直接复现） |
| D8-05 | `.git/hooks/pre-commit:7` + `.gitignore:9,12` — 触发正则含 `dist/phase_rs_rust.apk`，但该路径被 gitignore 永不入暂存区，该分支恒不可达；若某次只重建 APK（两文档已同步、无暂存文档变更），钩子整段跳过，哈希门禁对产物变更无感 — `grep -qE 'dist/MANIFEST.md\|INDEX_FORWARD.md\|dist/phase_rs_rust.apk'` | P3 | 真问题（死触发项，静态可证） |
| D8-06 | `.git/hooks/pre-commit` 是否缺席 — 疑新环境钩子未安装 — `git ls-files` 无受控副本 | — | 撤回误报：本轮实读 `.git/hooks/pre-commit` 存在且与 `pre_commit_hash_guard.sh` 逐字节一致（ROUND_34 D8-09 同结论） |
| D8-07 | `hash_baseline_consistency_check.py` 是否未接流程 — 疑写而不判 — 全文无调用 | — | 撤回误报：`game_dev_pipeline.sh:124` G4 出口 sync 后已显式调用并查 rc（ROUND_09/12 已接线） |
| D8-08 | `game_dev_pipeline.sh:149-158` — BRIEF_01..99 全生成但 ROUND 仅到 47（本轮起 84），第 48–83 共 36 轮无台账；G6 只验 BRIEF 存在、不调用 `--verify` — ROUND_34 D8-01（缺口尺寸已扩大） | — | 跨域重复（归 ROUND_34 D8-01 主域） |
| D8-09 | 工作树 `?? ROUND_ANGLES.md` + `?? SUBAGENT_INSTRUCTIONS.md` — 子代理必读纪律文件未入库，新 clone 无法满足必读清单 — ROUND_34 D8-02 | — | 跨域重复（归 ROUND_34 D8-02 主域） |
| D8-10 | `pre_commit_hash_guard.sh:5,6,8` — cd 失败 `exit 0` / git diff rc 不查 / 固定 `/tmp/precommit_hash_check.log` 并发覆盖三处降级 — ROUND_34 D8-03/04/05 | — | 跨域重复（归 ROUND_34 D8-03/04/05 主域） |

## D9 正向业务对齐（0 真 / 3 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `jni.rs:1281` — 疑版本文案「1.6.8」硬编码已与 APK 漂移 — MANIFEST/INDEX 当前仍 1.6.8 | — | 撤回误报（ROUND_34 D9-01，无实测分叉） |
| D9-02 | `ui.rs:182-186` — 疑 difficulty_select 重置 cfg 开关 — 电脑变着=统一难度属设计取舍 | — | 撤回误报（ROUND_34 D9-02） |
| D9-03 | `ui.rs:191-198` — 疑两人新局沿用旧棋盘 — `jni.rs:1188` 走 difficulty_select 重建 | — | 撤回误报（ROUND_34 D9-03） |
| D9-04 | `ui.rs:191-198` newgame_confirm 零调用死代码 — ROUND_24 D9-01 | — | 跨域重复 |
| D9-05 | `ui.rs:272-276` open_ingame_menu 零调用死代码 — ROUND_24 D9-02 | — | 跨域重复 |
| D9-06 | `jni.rs:1281` 软件信息文案硬编码版本 — ROUND_24 D9-03 | — | 跨域重复 |
| D9-07 | `ui.rs:182-186` difficulty_select 无条件 `cfg=[1,1,1,1,1]` — ROUND_24 D9-04 | — | 跨域重复 |
| D9-08 | `rules.rs:404-416` can_select_for_touch 与 apply_player_cell 语义并存 — ROUND_24 D9-05 | — | 跨域重复 |
| D9-09 | `ui.rs:496-517` Screen 9 变体与屏态切换全覆盖 — ROUND_24 屏态双清单已交叉 | — | 跨域重复 |
| D9-10 | `jni.rs:1476` 玩家输入缓冲/AI 催办 — ROUND_24 转队列（既定设计取舍） | — | 跨域重复 |

## D10 真机与设备侧（1 真 / 4 撤回 / 5 跨域重复；只读，不连设备）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `e2e_touch_check.sh:49-50` — E2E 第③步「抓图（棋子显示人工核对）」只把 `screencap` 写到 `/tmp/e2e_mingqi.png` 并 echo 路径，无任何像素/色数断言，也不查 screencap rc；G5 把该脚本 rc=0 记为「设备验收五判据」PASS，但「明棋 50 枚棋子出屏」这一判据完全无机器消费点（写而不判，属假绿三型） — `exec-out screencap -p >/tmp/e2e_mingqi.png 2>/dev/null` / `echo "截图: ...（人工核对）"` | P3 | 真问题（静态可从脚本确证；未连设备） |
| D10-02 | `rust_all.sh:358` — 疑真机路线不清 `jq.<name>_res` 致混用抑制钩子 — 两路线混用条件性，当前脚本单路线运行 | — | 撤回误报（ROUND_34 D10-01） |
| D10-03 | `jni.rs:380-383` — 疑 `dumpseq_done` 先写致 setprop 失败重放 — 当前设备 setprop 正常 | — | 撤回误报（ROUND_34 D10-02） |
| D10-04 | `e2e_touch_check.sh:12` — 疑 `prop()` 无 adb_ensure 自愈 — ROUND_24 D10-03 已记边缘，非现行缺陷 | — | 撤回误报（ROUND_34 D10-03） |
| D10-05 | `e2e_touch_check.sh:32` — 疑 tap 98 1470 为 900×1600 特化 — ROUND_24 D10-04 已记；`rust_all.sh:30-43` tap() 另有换算，各自自洽 | — | 撤回误报（ROUND_34 D10-04） |
| D10-06 | `rust_all.sh:173-177` — wait_prop 15×1s 无总超时 — ROUND_24 D10-05 | — | 跨域重复 |
| D10-07 | `rust_all.sh:337-340` — 钩子 `fail` 被当 PASS（只判非 NONE） — ROUND_24 D2-01 | — | 跨域重复 |
| D10-08 | `rust_all.sh:245-253` — gametest 只验 `ok:*\|dark:*` 格式 — ROUND_24 D2-03 | — | 跨域重复 |
| D10-09 | `rust_all.sh:344-350` — logcat rc 检查（RTEST-008 修复） — ROUND_15 已修 | — | 跨域重复（已修） |
| D10-10 | `rust_all.sh:146-153` — 设备离线 PENDING 非 FAIL 口径 — ROUND_06 D2-03（已修） | — | 跨域重复（已修） |

---

## 核验结论（对主视角重点的逐条回答）

1. **pre-commit 钩子能否真正防住「git add 早于 G4 同步」？** —— **不能**（D8-01，本轮最高价值）。钩子 `:6` 用暂存名单作触发，但 `:8` 调用的校验脚本 `:30,37` 读工作树文件；`git add` 陈旧内容 + 随后工作树同步 → 提交时钩子看到一致工作树而放行，HEAD 入库的是陈旧 blob。这是 ROUND_12 立门禁时声称根治、ROUND_15/34 只查安装/rc/日志却漏掉的**数据源错位**。修法：校验脚本增加 `--staged` 模式，用 `git show :<path>` 取暂存 blob 实算，而非 `open()` 工作树。
2. **正向纯净度门禁的白名单是否可被绕过？** —— **可以**（D8-02）。`forward_purity_check.py:78` 的否定声明豁免是整行 substring 短路，同行混入真实逆向依据仍整行跳过；与 ROUND_43 D2-01~05 报的 5 类漏检并列，是第 6 类「豁免自身可绕过」。修法：先剥离否定短语再对剩余文本跑 `RE_BASIS`。
3. **哈希基准门禁在干净 clone 中可用吗？** —— **不可用**（D8-04/05）。`*.apk`/`dist/` 被 gitignore，而 `real_md5()` 无 APK 即 rc=2，钩子会阻断一切 MANIFEST 提交；同时触发正则里的 `dist/phase_rs_rust.apk` 是永不可暂存的死项。属 gitignore × 钩子设计冲突，fail-closed 而非假绿，但同样使门禁失去可用性。
4. **审计流水线完整性？** —— BRIEF_01..99 全在，ROUND 现存仅到 47（本轮 84 为跨轮补审），48–83 共 36 轮无台账且 G6 不调用 `--verify`（D8-08，↔ROUND_34 D8-01，缺口较上轮扩大）。
5. **假绿三型本轮分布**：判据恒真 → D2-05/D8-03（后者为写而不判变体，前轮已记为恒真）；管道吞码 → D2-01（rust_all 双 unzip 管道，新增）；静默降级 → D6-01（sync 侧 phase3 条件跳过）、D8-04/05（钩子 fail-closed/死触发）。主视角「门禁自身」命中 9 条真问题中的 8 条。
6. **"修后残留"方法再验证**：ROUND_18 修 purity 正则漏检时引入的否定豁免（D8-02）、ROUND_11/34 修 sync/check 哈希门禁时只修一侧（D6-01）、ROUND_12 立钩子时只统一文档未统一数据源（D8-01）——均为审计"已修"项的二次缺陷，延续"审计修复引入的工具本身"方法。
7. **诚实边界**：本轮纯静态，无设备、无编译、无运行时实测，故 P0=0；9 条真问题均无运行时崩溃/数据丢失证据，最高仅 P2（结构性静态确证）。28 条撤回均为逐行核读或引用前轮已撤结论，63 条跨域重复逐条对应往轮台账，不把旧项包装成新发现。工作树审计启动时有 6 个 `??`（4 份并发子代理台账 + 2 份纪律文件），本文件为第 7 个新增输出，未改任何生产文件、未提交。

## Top P0

本轮无 P0（纯静态审计，无精确实测证据）。最高优先为 **P2 — D8-01**：

- **D8-01（P2）**：`.git/hooks/pre-commit:6-8` × `hash_baseline_consistency_check.py:27-38` 的暂存/工作树数据源错位。给校验脚本加 `--staged` 模式，用 `git show :dist/MANIFEST.md` / `:rev64/forward/docs_rs/INDEX_FORWARD.md` 取暂存 blob 实算 md5 并三方比对；钩子传 `--staged`，G4 出口保持工作树模式。否则该门禁自 82a00fff 以来声称关闭的时序竞态从未真正关闭。

次优先 P3：D2-01（双 unzip 管道吞 rc → 同失败假 PASS）、D8-02/04/05（豁免绕过 + 干净 clone fail-closed + 死触发项）、D6-01（sync 侧 phase3 条件跳过留半边）、D10-01（E2E 截图判据写而不判）。

## 方法论沉淀

- **主视角深度优先**：D8 开满 10 条且 5 条为真问题（全部为门禁自身/工作树的新发现），D2/D6/D10 各出 1–2 条门禁真问题；其余 6 域以「撤回 + 跨域重复」如实补足，不把 ROUND_24/34/43 旧项包装成新发现。
- **"数据源一致性"是门禁审计的高杠杆切面**：本轮最有价值的 D8-01 不是看 rc/日志/锚点，而是看「判据读的文件」与「门禁要保护的变更」是否同一份（暂存 vs 工作树）。同一手法可复用：D2-01 看两条管道是否可能同失败、D6-01 看 sync/check 两侧是否对称。
- **实读优先于记忆**：`git status`、`git log`、`.git/hooks/pre-commit`、`.gitignore:9,12`、两份校验脚本均本轮现场逐行打开；D8-06 因实读钩子存在而撤回。
- **去重纪律**：ROUND_34（同视角）与 ROUND_43（纯正向合规）已记的 purity 漏检、SCREEN_DATAH 未对账、钩子降级三处等一律标跨域重复；本轮 9 条真问题均为两轮未覆盖的面。

---

候选总数=100，真问题=9／撤回=28／跨域重复=63／未开域=0。
自查：`grep -cE '^\| *[A-Z][0-9]+-[0-9]+ *\|'` = 100（10 域 × 10 行，含撤回/跨域行均按 Dn-NN 编号）；域表 9+28+63=100；三锚点「域」「撤回」「P0」齐备；P0=0（纯静态）。
