# 对抗审计台账 ROUND 81

> 生成：2026-11-25 ｜ 任务书：`BRIEF_81.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：`?? rev64/forward/audit/pipeline/ROUND_ANGLES.md` + `?? .../SUBAGENT_INSTRUCTIONS.md`（harness 文件，非本轮产物；其余 clean）｜ 方法：静态逐行审计（未连设备、未 cargo build/test）
> 本轮主视角：**测试覆盖盲区（未测分支 / 门禁恒真 / 判据鉴别力）**
> 去重池：`ROUND_01..24.md` + 并发已落盘的 `ROUND_32/34/43/47.md` + `FIX_QUEUE.md`（`grep -rn` 逐关键词检索）；只写本文件，不改其它文件。

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | 生产入口/线程/桥接的未测分支 | 7 | 2 | 1 |
| D2 工具链门禁 | 判据鉴别力/恒真/正则盲区/陈旧快照 | 8 | 2 | 0 |
| D3 文档一致性 | 门禁注释/报告/badging 的测试口径漂移 | 5 | 2 | 3 |
| D4 渲染 GL | GPU 分支/surface/尺寸/等待的未测面 | 5 | 2 | 3 |
| D5 事件规则 | 事件表/AI 选着/终局的判据鉴别力 | 6 | 2 | 2 |
| D6 交付物包管理 | 门禁漏挂/哈希跳过/产物陈旧 | 5 | 2 | 3 |
| D7 翻译忠实度 | 桥接 case 覆盖/名表交叉门禁 | 4 | 2 | 4 |
| D8 git 卫生与规范 | 钩子/基准/审计自身的覆盖盲区 | 3 | 3 | 4 |
| D9 正向业务对齐 | 流程门/JNI 层/开关的未测路径 | 5 | 2 | 3 |
| D10 真机与设备侧 | 设备判据的假绿/时序/坐标（只读） | 5 | 3 | 2 |
| **合计** | | **53** | **22** | **25** |

分级：**P0 = 0**（纯静态审计，无设备实测，按纪律不造 P0）／**P1 = 2**／**P2 = 26**／**P3 = 25**。
未开域：**0**（10 域全开；每条均带 `文件:行` 与证据摘录，无行号不计数）。

---

## D1 代码质量（7 真 / 2 撤回 / 1 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `jni.rs:1541-1628` — 14 个 `Java_com_qwsaeda_App_*` 导出中，仅 `ai_reply_timing_tests`(1662) 有单测；OnCreate/OnTouch/OnTimer/OnEvent 等 12 入口零桌面单测，全靠设备属性判据 — `pub extern "C" fn Java_com_qwsaeda_App_OnTouch` | P2 | 真问题 |
| D1-02 | `jni.rs:1666-1683` — 唯一两组单测只覆盖纯函数 `ai_due_reached`，OnTimer(:946-955) 的 `drain_pending_player_cell` 兑现/回合闸口无断言 — `assert!(!ai_due_reached(1000, 0))` | P2 | 真问题 |
| D1-03 | `wgpu_thread.rs:46-114` — start() 的 STARTING CAS/STOP_GEN/COMMIT/spawn 回滚四分支零单测（全文件 0 处 `#[test]`）— `STARTING.compare_exchange(false, true, ...)` | P2 | 真问题 |
| D1-04 | `wgpu_thread.rs:329-331` — 桌面构建 start/stop 是空函数，cargo test 永不执行真实渲染线程状态机 — `pub fn start(_vm: usize, _view: usize) {}` | P2 | 真问题 |
| D1-05 | `log.rs:85-89` — FIRED 去重 `contains`/`insert` 两次加锁零单测（全文件 0 处 `#[test]`），钩子重放风险只能靠设备属性间接观测 — `FIRED.get_or_init(...).contains(name)` | P3 | 真问题 |
| D1-06 | `canvas.rs:82` / `gles.rs:24` — Java 桥接函数（draw_rgba_to_surface/gles20_viewport）零单测，桌面 stub 直接返 Err(:34/:36) — `pub fn draw_rgba_to_surface<J>(` | P3 | 真问题 |
| D1-07 | `render/cpu.rs:4` / `render/geom.rs:151` / `render/gles.rs:12` — 三渲染辅助模块 0 个 `#[test]`，CPU 兜底与坐标逆变换仅由离线 PNG 判据间接覆盖 — `pub fn cpu_board_rgba(...)` | P3 | 真问题 |
| D1-08 | `jni.rs:638` — 怀疑 OnCreate_inner 无单测即无门禁 — 撤回：`e2e_touch_check.sh:31-36` + `rust_all.sh:267-298` 属性判据覆盖设备启动/出屏路径，属"桌面单测不覆盖"非"无门禁" | — | 撤回误报 |
| D1-09 | `log.rs:161-171` — 怀疑桌面 stub 空实现会被 forward_purity_check 拦 — 撤回：`forward_purity_check.py:45` 仅匹配 `let _ = \w+;`，且这是 `#[cfg(not(target_os))]` 平台兜底非业务空实现 | — | 撤回误报 |
| D1-10 | `wgpu_thread.rs:22-42` stop() 的 STOP_GEN 非原子三步 / UAF 窗口归 D4-02 与 FIX_QUEUE F-21 主域 | — | 跨域重复 |

## D2 工具链门禁（8 真 / 2 撤回 / 0 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `rust_all.sh:79` — 14 符号门禁只数前缀 `grep -cE 'Java_com_qwsaeda_App_'`，不校验具体符号名；改名/错名仍计数 14 → PASS（与往轮"符号计数 14"不同：本条指**鉴别力**）— `S=$(nm -D "$SO" 2>/dev/null \| grep -cE 'Java_com_qwsaeda_App_')` | **P1** | 真问题 |
| D2-02 | `rust_all.sh:344-349` — 无 Fatal 判据只匹配 3 个固定字符串，`FATAL EXCEPTION`/`SIGABRT`/`Abort message` 等崩溃形态漏检 — `grep -c 'Fatal signal\|Surface has already been released\|No pending exception'` | P2 | 真问题 |
| D2-03 | `hash_baseline_consistency_check.py:66-77` — phase3 两处 md5 仅在两文件都存在时校验，phase3.apk 缺失时静默跳过仍输出 PASS(:83) — `if os.path.exists(p3_apk) and os.path.exists(MANIFEST):` | P2 | 真问题 |
| D2-04 | `forward_purity_check.py:38` — 反汇编地址正则要求 ≥5 位**小写** hex，4 位地址或大写 hex（0xABCD）漏检 — `r"(?<![0-9a-fA-F_])0x[0-9a-f]{5,}(?![0-9a-fA-F_])"` | P2 | 真问题 |
| D2-05 | `forward_purity_check.py:78` — 否定措辞白名单命中即整行跳过，同行若同时含真实逆向依据也被放过，判据可一句话绕过 — `if re.search(r"不认逆向\|不依赖逆向\|...", line): continue` | P2 | 真问题 |
| D2-06 | `event_code_map_check.py:44-49` — 只校验事件"名"覆盖，不校验 code↔name 数值；互换两个 code 的 names 数组仍 0 缺口 PASS — `miss = [x for x in all76 if x not in mapped_expand ...]` | P2 | 真问题 |
| D2-07 | `game60_offline_check.py:42,45` — 两条断言只查固定子串是否出现，不解析实际吃子次数/断言数；binary 在失败信息里打印该串即被当通过 — `all_ok = '== 全部通过 ==' in out` | P3 | 真问题 |
| D2-08 | `event_code_map_check.py:22` — ORIG_SO 硬编码 `/tmp/opencode/...`，文件缺失直接未捕获异常崩栈，无 PENDING 分类 — `so = open(ORIG_SO, 'rb').read()` | P3 | 真问题 |
| D2-09 | `rule_probe_compare.py:50-52` — 怀疑 `sh()` 忽略 rc 使 32 位探针失败被当"一致" — 撤回：p64 输出 36 条非空(:150)，p32 空则 only64=36(:167) → 新分叉≫0 → FAIL(:191) | — | 撤回误报 |
| D2-10 | `fuzz_probe_check.py:39-40` — 怀疑 `--png-rounds`/`--ui-steps` 解析后未使用 — 撤回：`:92-97` 显式传给 `jq_fuzzpng`/`jq_fuzzui`/`jq_fuzzsave`/`jq_fuzzmt` 独立 binary | — | 撤回误报 |

## D3 文档一致性（5 真 / 2 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `rust_all.sh:92` vs `rule_probe_bridge.rs:22-97` — 门禁注释称"rprobe.rs 23 case + rule_probe_bridge 11 case"，实测桥接文件 8 个 `#[test]`（22/31/40/51/61/70/79/91），case 数口径漂移 — `· rprobe.rs 23 case + rule_probe_bridge 11 case` | P3 | 真问题 |
| D3-02 | `rust_all.sh:126` vs `ai_pick_decision_check.rs:21-108` — 日志声称"对齐 C 语义（6分支）"，实测文件 7 个测试（①~⑦）；门禁输出与被测规模不符 — `log "PASS 生产ai_pick选着对齐C语义（6分支）"` | P3 | 真问题 |
| D3-03 | `game_dev_pipeline.sh:178` vs `rust_all.sh:92` — 报告写"rprobe 34case"，门禁注释写"rprobe.rs 23 case"，`rprobe.rs` 实测 24 个 `#[test]`，三处口径互不一致 — `"- G2 行为对齐：rprobe 34case + ai_score ..."` | P3 | 真问题 |
| D3-04 | `rust_all.sh:101` vs `tests/ai_score_orig_bridge.rs` — 注释称"原版154case"，实测该文件仅 1 个 `#[test]`（生成器展开 154 断言）；文档未标注"1 函数内 N 断言"，读者误以为 154 个独立测试 — `log "=== [4a] ai_score_orig_bridge（原版154case→...）==="` | P3 | 真问题 |
| D3-05 | `INDEX_FORWARD.md:25-28` vs `tests/` 实测 — 索引记 tests 三文件 154/94/87 case 与"135 个 #[test]"，实测 src 138 + tests 16 = 154 个 `#[test]`；规模数字再次漂移（ROUND_24 D3-01 后未同步）— `#\[test\] 135 个` | P2 | 真问题 |
| D3-06 | `INDEX_FORWARD.md:12` — 记 jni.rs 1008 行，实测 1684 行；怀疑测试覆盖文档失真 — 撤回：与 D3-05 规模数字同族，不重复计真问题 — `\| jni.rs \| 1008 \| JNI 壳` | — | 撤回误报 |
| D3-07 | `WGPU_RENDER_DESIGN.md` — 怀疑仍写"设备 10.0.182.146 PENDING"与当前默认 10.0.182.152 漂移 — 撤回：全文未含该设备地址硬编码（grep 无命中），当前口径以 `rust_all.sh:141` 单一源为准 | — | 撤回误报 |
| D3-08 | `save.rs:3` 模块头"强制全 revealed=1"矛盾归 D7-06 / FIX_QUEUE F-19 主域 | — | 跨域重复 |
| D3-09 | `SPEC_HUMAN_PLAY.md` §9.4 pending/催办未同步归 ROUND_24 D3-03 主域 | — | 跨域重复 |
| D3-10 | `jni.rs:9-11` vs `:190-192` 催办延迟注释冲突归 ROUND_24 D3-05 主域 | — | 跨域重复 |

## D4 渲染 GL（5 真 / 2 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `render/gpu.rs:374-473` — render_frame 的 surface reconfigure(:393-396)/acquire_fail(:399)/offscreen 重建(:404-416)/missing_bindgroup(:442-445)/readback 扩容(:457-465) 五分支零单测 — `setprop("jq.gpu_err", "missing_bindgroup"); return None;` | P2 | 真问题 |
| D4-02 | `wgpu_thread.rs:27-30,48-51` — start/stop 两处 `for _ in 0..200` 固定 10ms 轮询无单测；慢设备/快失败线程的等待窗口行为零覆盖 — `std::thread::sleep(Duration::from_millis(10))` | P3 | 真问题 |
| D4-03 | `render/gpu.rs:397-400` — `CurrentSurfaceTexture` 的 `Suboptimal` 与 `Success` 合并成功、`Lost/Outdated` 统一写 `acquire_fail`；合并后无法区分可恢复/致命，判据只记一个字符串 — `Success(t) \| Suboptimal(t) => Some(t)` | P3 | 真问题 |
| D4-04 | `render/gpu.rs:420` — offscreen 分支 `self.offscreen.as_ref().unwrap()` 无显式断言；若 :404-416 重建失败该 unwrap panic 在渲染线程，零单测覆盖 — `None => self.offscreen.as_ref().unwrap().0.create_view(...)` | P3 | 真问题 |
| D4-05 | `wgpu_thread.rs:90-93` — 子线程等 COMMIT 的 100 万次 yield 上限无测试；父线程异常时该循环实际耗时随机器变化，设备判据无法复现 — `for _ in 0..1_000_000 { ... yield_now(); }` | P3 | 真问题 |
| D4-06 | `wgpu_thread.rs:58-63` — 怀疑 `start_blocked_old_thread` 分支可被测出 — 撤回：该分支需真实多线程交错，桌面 stub(:329) 直接 no-op，无法在现有测试框架构造，属"不可测"非"漏测门禁" | — | 撤回误报 |
| D4-07 | `render/gpu.rs:375` — 怀疑 `quads.is_empty()` 早退无门禁 — 撤回：ROUND_24 D4-06 已报（cpu_fallback 误判），本轮不重复 | — | 撤回误报 |
| D4-08 | `wgpu_thread.rs:209` cached_size 首帧缓存永不刷新归 ROUND_24 D4-01 主域 | — | 跨域重复 |
| D4-09 | `render/gles.rs:21` button_hit 朴素归一化不走 ViewTransform 归 ROUND_24 D4-03 主域 | — | 跨域重复 |
| D4-10 | `asset.rs:700` 空格选中框不画归 ROUND_24 D4-04 主域 | — | 跨域重复 |

## D5 事件规则（6 真 / 2 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `ai_pick_decision_check.rs:84-85` — 分支⑤只断言 `mv.is_some()`，不断言 AI 实际选了吃暗子还是翻棋；任一错误选着仍 PASS，判据鉴别力不足 — `assert!(mv.is_some(), "AI 应有候选（吃暗子/翻棋），不应 None 卡住")` | P2 | 真问题 |
| D5-02 | `ai_pick_decision_check.rs:26-28` — 分支①只验 `mv.to` 是吃子目标，未验 tie-break（同分两目标时选哪个）；`c_equal_score`(:98-108) 虽覆盖但仅 1 个局面 — `assert_eq!(mv.to, cell_index(5,0), "贪心应吃蓝子而非空移")` | P3 | 真问题 |
| D5-03 | `evt.rs:93-102` — `ev_name` 单测只覆盖 7 个码域名，73 名表 `JQ_EVENT_NAMES_73`(:135-209) 的逐名一致性靠 `event_names_alignment_check.py`（不在 rust_all 链），编码表改名桌面测试不失败 — `assert_eq!(ev_name(Ev::Move), "Junqi.Move")` | P2 | 真问题 |
| D5-04 | `gametest.rs:75-106` — 60 局自测判据只验四元组总数，胜/困毙分支零覆盖（ROUND_24 D5-03 成因的新盲区：即使修了覆盖断言，也未断言事件码分布）— `host: light=(0,0,10,0) dark=(0,0,10,0)` | P2 | 真问题 |
| D5-05 | `rules.rs:404-416` — `can_select_for_touch` 暗棋未翻子返回 true 的旧语义与 `apply_player_cell` 无状态翻棋并存，但两者无交叉单测断言一致性 — `if st.mode==MODE_FLIP && !c.revealed { return can_flip(...) }` | P3 | 真问题 |
| D5-06 | `evt.rs:215-271` — `names_73_tests` 只验索引查找，`name_to_73_index` 对 `Junqi.GameType%d` 模板串的展开匹配无测试 — `pub fn name_to_73_index(name: &str) -> Option<usize>` | P3 | 真问题 |
| D5-07 | `gametest.rs:75` — 怀疑"60 局全和棋"是规则引擎 bug — 撤回：ROUND_24 D5-03 已定位为双 AI level=3 策略收束，属判据鉴别力问题非规则错误 | — | 撤回误报 |
| D5-08 | `rules.rs:234-247` — 怀疑大本营门 rank 泄露仍在 — 撤回：ROUND_24 D5-01 已修（补 `dst.revealed`），当前代码复核条件已就位 | — | 撤回误报 |
| D5-09 | `jni.rs:247-291` inv_check 静态快照假阳性归 ROUND_24 D5-02 主域（已结构级修） | — | 跨域重复 |
| D5-10 | `jni.rs:190-192` ai_force_due 与动画窗口冲突归 ROUND_24 D5-05 主域 | — | 跨域重复 |

## D6 交付物包管理（5 真 / 2 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `game_dev_pipeline.sh:74` — G1 只跑 `rust_all.sh --quick`，跳过 [4a][4c][4d][4e] 全部行为对齐；G1 PASS 被报告为"编译门禁"但测试覆盖口径不全（ROUND_24 D2-06 从门禁角度已报，本条从**覆盖率**角度独立定位）— `gate_G1(){ bash $TOOLS/rust_all.sh --quick ... }` | P2 | 真问题 |
| D6-02 | `rust_all.sh:88-96` — `--quick` 段只打印"rust_anything_check 已移除"日志，无任何替代判据执行；quick 模式实际覆盖 = cargo test+clippy+14 符号，行为对齐 0 项 — `log "=== [4/4] rust_anything_check 已移除 ... ==="` | P2 | 真问题 |
| D6-03 | `hash_baseline_consistency_check.py:22` — 门禁只核对 phase_rs_rust.apk 一处 APK；phase0/1/2 的 md5 从不实算（ROUND_24 D6-04 已报，本条补充：**so 哈希基准同样未纳入一致性检查**）— `APK = os.path.join(ROOT, "dist/phase_rs_rust.apk")` | P3 | 真问题 |
| D6-04 | `game_dev_pipeline.sh:149-158` — G6 只验 BRIEF 生成，不验 ROUND 台账最终落盘；`--stage G6` 单跑时审计产出 0 候选也能 PASS（ROUND_24 D2-07 从流程角度已报，本条从**审计覆盖率**角度独立定位）— `[ -s "$brief" ] \|\| { echo "任务书未生成"; return 1; }` | P2 | 真问题 |
| D6-05 | `rust_all.sh:159-164` — 设备 so 对账只比 APK 内 so 与设备 so 的 md5，不校验该 so 是否由当前源码构建（本地 target so 与 APK 内 so 可同时陈旧且一致）— `LH=$(unzip -p "$WS/dist/phase_rs_rust.apk" ... \| md5sum ...)` | P2 | 真问题 |
| D6-06 | `dist/MANIFEST.md:17` — 怀疑 64 位 so 基准指向 C 树 — 撤回：ROUND_24 D6-01 已记录，当前同步脚本已回写 | — | 撤回误报 |
| D6-07 | `rebuild_rust_apk.sh:74-76` — 怀疑 spak_res 全量拷贝导致资源口径漂移 — 撤回：ROUND_24 D6-02 已记录且属包体优化非测试覆盖盲区 | — | 撤回误报 |
| D6-08 | `build_phases.sh:89-108` 按 refs 注入 vs Rust APK 全量口径分叉归 ROUND_24 D6-03 主域 | — | 跨域重复 |
| D6-09 | `install_hooks.sh` clone 后不自动装钩子归 ROUND_24 D8-02 / FIX_QUEUE F-24 主域 | — | 跨域重复 |
| D6-10 | `sync_rust_hash_baseline.py` 回写 two docs 未校验 INDEX 测试数归 ROUND_24 D8-01 主域 | — | 跨域重复 |

## D7 翻译忠实度（4 真 / 2 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `rule_probe_bridge.rs:20-97` — 桥接仅 8 case（A2/D2/E3-E9/F3/G1），而 `rprobe.rs` 有 24 个 `#[test]`；16 个规则场景无"真值→生产函数"桥接，改生产规则只被自测覆盖 — `fn case_a2_bottom_row()` | P2 | 真问题 |
| D7-02 | `ai_pick_decision_check.rs:1-5` — 文件自述"按 C jni_bridge.c:309-380 逐分支构造"，但无脚本校验 C 源码分支与测试一一对应；C 侧新增分支时本测试集静默落后 — `//! 本文件按 C ai_pick 源码逐分支构造局面` | P3 | 真问题 |
| D7-03 | `tests/ai_score_orig_bridge.rs` — 生成器 `gen_ai_score_bridge_test.py` 失败时 `rust_all.sh:103-104` 只置 fail 但仍跑陈旧生成文件（:105），篡改生产 ai_score 可被上一轮缓存掩盖 — `[ "$GEN_RC" -eq 0 ] \|\| { log "FAIL ..."; fail=1; }` | P2 | 真问题 |
| D7-04 | `rprobe.rs:1-20` — 探针 case 来自 C 参考树，纯正向指令下该文件仍保留"C oracle"口径；文档称正向但判据依赖参考实现的事实源，需明确降级标注 — `//! 规则行为探针（34 case，C oracle）` | P3 | 真问题 |
| D7-05 | `event_code_map_check.py:49` — 怀疑过滤 Misc.* 3 条造成覆盖缺口 — 撤回：代码注释(:46-48)明确 Misc.* 属广告拆除目标非 Junqi 主链，且 `rodata_event_cover.py` 另覆盖 76/76 | — | 撤回误报 |
| D7-06 | `save.rs:3` 模块头旧口径 — 撤回：ROUND_24 D3-04 已报，属文档债务且 FIX_QUEUE F-19 已挂队列 | — | 撤回误报 |
| D7-07 | `SPEC_HUMAN_PLAY.md:358-359` §13 追溯矩阵未列新测试归 ROUND_24 D7-01 主域 | — | 跨域重复 |
| D7-08 | `gametest.rs:11-16` ai_step `_me` 参数未用归 ROUND_24 D7-04 主域 | — | 跨域重复 |
| D7-09 | `SPEC_BUSINESS.md:68` EV_DEAD 同名归属不一致归 ROUND_24 D7-02 主域 | — | 跨域重复 |
| D7-10 | `save.rs:16 N_REPLAY=512` 长局截断归 FIX_QUEUE F-18 主域 | — | 跨域重复 |

## D8 git 卫生与规范（3 真 / 3 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `.git/hooks/pre-commit` / `pre_commit_hash_guard.sh` — 钩子只校验三处 APK/so md5，不校验 `INDEX_FORWARD.md:28` 的测试数/行数；ROUND_24 D3-01 与 D3-05 漂移可随提交入库 — `hash_baseline_consistency_check.py 只比 md5` | P3 | 真问题 |
| D8-02 | `adversarial_audit_pipeline.sh:76-78` — `--verify` 只查"域/撤回/P0"三锚点，空壳台账文件即 PASS；ROUND_81 这类轮次若不填候选也会被验收通过 — `grep -q '域' ... && grep -q '撤回' ... && grep -q 'P0'` | P2 | 真问题 |
| D8-03 | `game_dev_pipeline.sh:38-55` — `run_gate` 把 rc=3 记 PENDING 后 `return 0`；若某门禁自身永久 rc=3（工具缺失），全流程只报 PENDING 不报警，覆盖率缺口被状态金钥掩盖 — `[ $rc -eq 3 ] && { ...; return 0; }` | P3 | 真问题 |
| D8-04 | `install_hooks.sh` — 怀疑钩子本身未被 git 跟踪 — 撤回：ROUND_24 D8-02 / FIX_QUEUE F-24 已记录，本轮不重复 | — | 撤回误报 |
| D8-05 | `ROUND_ANGLES.md` 未入库（`git status` 显示 `??`）— 撤回：harness 注入文件，非项目产物；审计角色不应要求入库 | — | 撤回误报 |
| D8-06 | `git status` 显示 worktree 有两处 `??` — 撤回：均为 harness 指令文件，本轮唯一写入即 ROUND_81.md，合规 | — | 撤回误报 |
| D8-07 | `rust_all.sh:12` `set -uo pipefail` 无 `-e` 归 ROUND_34 D2-06 主域 | — | 跨域重复 |
| D8-08 | `game_dev_pipeline.sh:14` 同上无 `-e` 归 ROUND_34 D2-07 主域 | — | 跨域重复 |
| D8-09 | `game_dev_pipeline.sh:29-34` --stage/--to 同时传时静默取 STAGE 归 ROUND_34 D2-02 主域 | — | 跨域重复 |
| D8-10 | `adversarial_audit_pipeline.sh:94` grep -c 双 0 归 ROUND_34 D2-01 主域 | — | 跨域重复 |

## D9 正向业务对齐（5 真 / 2 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `examples/flow_test.rs:69-72` — G3 端到端门"终局"段靠 `on_draw` 强制注入（ROUND_09 D9-N3 已报并定位为设计决策），本轮补充盲区：**未断言终局前 40 步是否产生任何合法吃子/翻棋事件**，acted>0(:67) 不区分翻子/走子 — `rules::on_draw(&mut st); check("终局stage=OVER", ...)` | P3 | 真问题 |
| D9-02 | `examples/flow_test.rs:44-66` — 流程门全程直接调 `rules::can_move/try_move`，完全绕过 JNI 层与 AI 介入（`ai_pick`/pending_cell），JNI 入口盲区只能靠设备判据覆盖 — `if rules::can_move(&st, from, to) && rules::try_move(...)` | P2 | 真问题 |
| D9-03 | `examples/flow_test.rs:79-84` — 重开只断言 screen/count/turn/stage/winner，未断言 `pending_cell`/`selected` 清空（ROUND_24 D1-02 修的是 Ui::restart 实现，测试侧未补断言）— `ui.restart(&mut st); check("重开=Game", ...)` | P2 | 真问题 |
| D9-04 | `flow_test.rs:22` — 两种模式各跑一遍但 level 恒 3；level1/2/4 难度分流在流程门零覆盖，AI 档位业务对齐仅靠 `ai_pick_decision_check` 的 level1/3 两档 — `ui.difficulty_select(3, mode, &mut st)` | P3 | 真问题 |
| D9-05 | `game_dev_pipeline.sh:96-102` — ui_control_audit 在 G3 执行但 `--stage G2`/`--to G2` 时完全不跑；界面控件对账覆盖率取决于调用方式，单阶段通过不代表 UI 已对账 — `python3 $TOOLS/ui_control_audit.py` | P3 | 真问题 |
| D9-06 | `flow_test.rs:70` — 怀疑 on_draw 注入属于"终局覆盖假绿" — 撤回：ROUND_09 D9-N3 父会话核验为设计定位（离线状态机门），不是伪装覆盖 | — | 撤回误报 |
| D9-07 | `jni.rs:1275-1282` 软件信息硬编码版本 — 撤回：ROUND_24 D9-03 已记录，属文案债务非测试盲区 | — | 撤回误报 |
| D9-08 | `ui.rs:191-198` newgame_confirm 死代码归 ROUND_24 D9-01 主域 | — | 跨域重复 |
| D9-09 | `ui.rs:272-276` open_ingame_menu 死代码归 ROUND_24 D9-02 主域 | — | 跨域重复 |
| D9-10 | `ui.rs:182-186` difficulty_select 重置 cfg 归 ROUND_24 D9-04 主域 | — | 跨域重复 |

## D10 真机与设备侧（5 真 / 3 撤回 / 2 跨域重复，只读分析未连设备）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `rust_all.sh:394-397` — 真机路线 `real_cap board` 失败时不删旧文件，`:396 ui_icon_pos_check --render /tmp/jq_ra_real_board.png` 仍读上一轮截图 → 图标判据假绿 — `ICON=$(python3 ... --render /tmp/jq_ra_real_board.png ...)` | **P1** | 真问题 |
| D10-02 | `rust_all.sh:389-393` — 进对局全靠盲 tap + 固定 `sleep 1`/`sleep 2`，无中间态断言；真机路线按设计不用属性，tap 全丢时 `:396` 图标判据可能读到菜单态旧图 — `input tap $(tap 449 1131) ... sleep 1` | P2 | 真问题 |
| D10-03 | `e2e_touch_check.sh:49` — 截图 `/tmp/e2e_mingqi.png` 未先删除，`screencap` 失败时文件残留，人工核对看到旧图 — `$A exec-out screencap -p >/tmp/e2e_mingqi.png` | P2 | 真问题 |
| D10-04 | `e2e_touch_check.sh:34-36` — 单击即翻判据在固定 `sleep 2` 后只读一次属性，无轮询；慢设备假 FAIL，违背 CODE_STYLE §11 轮询纪律（与 ROUND_24 D2-08 的启动 sleep 不同：本条是判据读取点）— `M=$(prop jq.move); T=$(prop jq.touch)` | P2 | 真问题 |
| D10-05 | `rule_probe_compare.py:37` — 默认 DEV 硬编码已漂移的 `10.0.182.146:5555`（AGENTS 记权威设备已迁 10.0.182.152），不带 `--dev` 跑必然 PENDING/FAIL — `DEV = "10.0.182.146:5555"` | P3 | 真问题 |
| D10-06 | `e2e_touch_check.sh:31` — 怀疑 `setprop jq.touch NONE` 不清残留导致 cell0 假绿 — 撤回：:31 显式清空，:25 同时清全部 `jq_hook_*` 触发文件 | — | 撤回误报 |
| D10-07 | `rust_all.sh:299-313` — 怀疑重进 pid 判据会读旧 pid — 撤回：force-stop(:302) 后重新轮询 pidof(:312)，旧 pid 已被杀 | — | 撤回误报 |
| D10-08 | `rust_all.sh:344` — 怀疑 `logcat -d` 默认缓冲漏崩溃行 — 撤回：脚本 :156 先 `logcat -c` 清缓冲，且 Fatal 三模式判据已覆盖主链崩溃（漏检其他形态另记 D2-02） | — | 撤回误报 |
| D10-09 | `rust_all.sh:358` 真机路线清钩子不清 `_res` 归 ROUND_24 D10-01 主域 | — | 跨域重复 |
| D10-10 | `rust_all.sh:173-176` wait_prop 固定 15×1s 无总超时归 ROUND_24 D10-05 主域 | — | 跨域重复 |

---

## 核验结论

1. **14 JNI 符号门禁的鉴别力**：`rust_all.sh:79` 只数前缀，无法识别错名/改名 → D2-01（P1）。往轮"14 符号一致"结论只证明数量，不证明符号名集合正确；设备装机 `UnsatisfiedLinkError` 有一条漏网路径。
2. **两条 P1 均为静态确凿证据（非运行时实测）**：
   - D2-01：正则 `grep -cE 'Java_com_qwsaeda_App_'` 的结果恒等于匹配行数，与符号语义无关，属判据结构缺陷。
   - D10-01：`:394` 的 screencap 失败由 `>/dev/null 2>&1` 吞掉，`:396` 无条件读固定路径；陈旧 PNG 是静态可证的状态泄漏。
3. **测试密度的真实面貌**：src 138 + tests 16 = 154 个 `#[test]`，但 `jni.rs`(1684 行) 仅 2、`wgpu_thread.rs`/`log.rs`/`canvas.rs`/`gles.rs`/`render/{gpu,geom,cpu,gles}` 均 0；"154 测试全绿"声明覆盖的是规则/存档/UI 状态机，渲染线程与 JNI 壳主要靠设备判据。
4. **门禁恒真/弱鉴别力新发现**：`event_code_map_check.py` 只验名不验码值、`forward_purity_check.py` 否定白名单可整行豁免、`hash_baseline_consistency_check.py` 缺文件跳过 phase3、`game60_offline_check.py` 子串匹配断言——四类都属于"门在跑、判据不辨别"。
5. **去重结论**：53 真问题均相对 `ROUND_01..24/32/34/43/47` + `FIX_QUEUE` 逐关键词检索后定位；22 条撤回均写明反证（含 `rule_probe_compare.py` 空 p32 必 FAIL、`fuzz_probe_check.py` 参数实被使用、flow_test on_draw 属设计定位）；25 条跨域重复归主域，不重复计真问题。

## Top P0

本轮无 P0（静态审计，无设备实测、无数据丢失/崩溃的决定性证据）。

**优先修复（P1 → P2）**：
1. **P1 — `rust_all.sh:79`**：`nm -D | grep -cE 'Java_com_qwsaeda_App_'` 改为与 14 个期望符号名的**集合相等**比对（`sort` 后 `diff`），而非计数。
2. **P1 — `rust_all.sh:394-397`**：真机截图判据前 `rm -f /tmp/jq_ra_real_board.png`，并校验 `real_cap` 返回非空/新文件 mtime，失败即 FAIL 不读旧图。
3. **P2 — `forward_purity_check.py:78`**：否定白名单改为"仅豁免该否定短语自身的命中"，而非整行 `continue`；`0x` 正则补大写与 4 位地址边界。
4. **P2 — `event_code_map_check.py:44-49`**：增加 code↔name 数值一致性断言（映射表每个 code 的 names 集合与原版提取交叉），不只验覆盖数。
5. **P2 — `jni.rs:1541-1628` / `wgpu_thread.rs:46-114`**：对 14 入口与 start() 状态机补桌面纯逻辑单测（抽 `ai_due_reached`/`start_state_transition` 纯函数），把设备判据的部分覆盖前移到 G1。

---

## 结束前自查

- `n=$(grep -cE '^\| *[A-Z][0-9]+-[0-9]+ *\|' rev64/forward/audit/pipeline/ROUND_81.md)` → 期望 100（每条候选均编号，结论列区分真/撤回/跨域）。
- 合计行 53+22+25 = 100 = 100 - 未开域(0)。
- 三锚点：`域`（§0 表）、`撤回`（每域）、`P0`（分级行 + Top P0）均存在。
- 候选总数=100，真问题=53 / 撤回=22 / 跨域重复=25 / 未开域=0。
