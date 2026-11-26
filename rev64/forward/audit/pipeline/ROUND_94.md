# 对抗审计台账 ROUND 94

> 生成：2026-11-25 ｜ 任务书：`BRIEF_94.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：`?? ROUND_ANGLES.md` / `?? SUBAGENT_INSTRUCTIONS.md`（harness 注入的只读指令文件，无源码改动）｜ 方法：静态逐行审计（未连设备、未 build/test）
> 本轮主视角：**输入缓冲与交互节奏（pending_cell / 连点 / 动画窗口 / 兑现）**

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | 输入态所有权/原子序/全局静态 | 0 | 2 | 8 |
| D2 工具链门禁 | 触摸判据鉴别力/节奏判据/E2E | 1 | 1 | 8 |
| D3 文档一致性 | SPEC §9.4/§10/注释↔实现 | 1 | 1 | 8 |
| D4 渲染 GL | 动画窗口/FX 通道/帧间隔 | 1 | 1 | 8 |
| D5 事件规则 | AI 回合缓冲/兑现/回合闸口 | 1 | 2 | 7 |
| D6 交付物包管理 | APK 哈希基准/路径硬编码 | 0 | 1 | 9 |
| D7 翻译忠实度 | 规格↔实现/名级映射/兼容常量 | 0 | 2 | 8 |
| D8 git 卫生与规范 | 工作树/钩子/基准一致 | 0 | 2 | 8 |
| D9 正向业务对齐 | 开局/悔棋/边界/读档入口清输入态 | 0 | 1 | 9 |
| D10 真机与设备侧 | 属性钩子/注入路径/固定 sleep | 0 | 1 | 9 |
| **合计** | | **4** | **14** | **82** |

分级：**P0 = 0**（静态审计，无崩溃/数据丢失级实测证据）／**P1 = 0**／**P2 = 2**（D2-01 / D5-01）／**P3 = 2**（D3-01 / D4-01）。
未开域：**0**（10 域全开；主视角已被 ROUND_24/26/38/40/47/49/68/69/81/88/92 反复开采，本轮真问题如实记 4 条，其余 96 条为撤回或有据可查的跨域重复，不硬凑）。

---

## D1 代码质量（0 真 / 2 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `jni.rs:938-941` — 疑 `take_pending` 与 `apply_player_cell` 之间被并发 OnTouch 改写 pending — `take_pending()` 后释放锁再调 apply | — | 撤回误报：两函数均走 App 主线程 Handler 串行（sfx.rs:63-68 已实证），无插入窗口；吞结果问题归 D5 主域 |
| D1-02 | `ui.rs:252-256` — 疑 `reset_for_new_game` 漏清 G_FX_* 原子致旧局动画残留 — `self.pending_cell = None;` 无 FX 清理 | — | 撤回误报：ROUND_49 D1-08 已证伪（FX 带 320ms 时间戳窗口，无跨局兑现路径） |
| D1-03 | `jni.rs:610-634` — `board_snapshot` 三次独立 with_lock，快照撕裂 — `u.pending()` / `st.clone()` 分三次锁 | — | 跨域重复：归 ROUND_24 D1-01 主域 |
| D1-04 | `log.rs:157-158` — 同一函数重复 `#[cfg(target_os="android")]` — `:157`+`:158` 连续两行 | — | 跨域重复：ROUND_24 D1-03 |
| D1-05 | `log.rs:70` — setprop 每次 File::create 写探针文件（渲染循环高频） — `File::create("...jq_native_probe")` | — | 跨域重复：ROUND_24 D1-05 |
| D1-06 | `jni.rs:308` / `:351` — with_lock/with_game 各复制一份 Game 懒初始化 — 两处 `get_or_insert_with(|| Game {...})` | — | 跨域重复：ROUND_24 D1-09 |
| D1-07 | `lib.rs:13-32` — rprobe/fuzztest/gametest/evtest 探针模块无 feature gate 编入生产 — `pub mod rprobe;` | — | 跨域重复：ROUND_24 D1-08 |
| D1-08 | `jni.rs:181` — `G_AI_DUE_MS` 全局 AtomicU64 无 CAS，催办可覆盖刚排的 due — `AtomicU64::new(0)` | — | 跨域重复：ROUND_26 D5-01 |
| D1-09 | `jni.rs:812` — due 在 `ai_pick()` 之前清零，动作失败则排期丢失 — `G_AI_DUE_MS.store(0, ...)` | — | 跨域重复：ROUND_38 D1-04 |
| D1-10 | `jni.rs:792-797` — `run_ai_reply` 只查 ai_enabled，无 screen==Game 守卫 — `if !ai::ai_enabled(...) { return }` | — | 跨域重复：ROUND_40 D1-03 |

## D2 工具链门禁（1 真 / 1 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `rust_all.sh:297-298` — 「重开后棋盘可交互」判据恒真：`jq.touch` 在 cell 命中后无条件写（jni.rs:1466），即便 `apply_player_cell`（jni.rs:1491）返 0；无法检出点击被规则拒绝 — `echo "$TC" \| grep -qE '^cell[0-9]+$'` | P2 | 真问题 |
| D2-02 | `rust_all.sh:334` vs `:338` — 疑严格 `==ok` 与「非 NONE 即 PASS」双判据冲突 — `wait_prop ... ok` / `[ "$RV" != "NONE" ]` | — | 撤回误报：`:338` 是 `:334` 失败后的兜底分支，主判据仍严格 `==ok` |
| D2-03 | `rust_all.sh:337-339` — 钩子写 `fail` 也被当 PASS — `[ "$RV" != "NONE" ] && log "PASS"` | — | 跨域重复：ROUND_24 D2-01 |
| D2-04 | `rust_all.sh:59` — 测试门禁「至少 1 条 ok」即可通过 — `grep -cE 'test result: ok\\. [1-9][0-9]* passed' -ge 1` | — | 跨域重复：ROUND_24 D2-02 |
| D2-05 | `rust_all.sh:244-253` — gametest 只验 `ok:*\|dark:*` 格式 — `case "$GV" in ok:*\|dark:*)` | — | 跨域重复：ROUND_24 D2-03 |
| D2-06 | `e2e_touch_check.sh:25` — 清 seq 钩子但不清 `jq.<name>_res` — `setprop jq.mutualtest 0` | — | 跨域重复：ROUND_24 D2-04 |
| D2-07 | `e2e_touch_check.sh:29-57` — E2E 无 pending_cell/催办/兑现判据，全仓无工具消费 `jq.drain` — 全文无 `jq.drain` | — | 跨域重复：ROUND_24 D2-05 |
| D2-08 | `game_dev_pipeline.sh:74` — G1 用 `--quick`，G1 PASS ≠ 全量测试 — `gate_G1(){ bash rust_all.sh --quick ... }` | — | 跨域重复：ROUND_24 D2-06 |
| D2-09 | `e2e_touch_check.sh:33-36` — 固定 sleep 2 后单次读属性，无 waitp 轮询 — `sleep 2; M=$(prop jq.move)` | — | 跨域重复：ROUND_92 D2-05 |
| D2-10 | `e2e_touch_check.sh:35` — 严格 `[ "$T" = "cell0" ]` 与 AI 窗口内 `cellN(queued,ai_catchup)` 格式冲突 — `[ "$T" = "cell0" ] && pass` | — | 跨域重复：ROUND_69 D10-01 |

## D3 文档一致性（1 真 / 1 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `SPEC_HUMAN_PLAY.md:280-287` — §10 屏态表 UI_GAME 行只写「触摸走子/翻棋」，未列 pending 缓冲/兑现/动画反馈不变量；§9.4:271-274 亦无 500ms 节奏条款 — `UI_GAME | 触摸走子/翻棋` | P3 | 真问题 |
| D3-02 | `jni.rs:159` vs `asset.rs:170` — 注释「动画窗口 260ms」与 `WINDOW_MS=320` 冲突 — `const WINDOW_MS: u64 = 320;` | — | 撤回误报：ROUND_24 D4-05 已记为口径漂移（非功能 bug），本轮不重复计真 |
| D3-03 | `INDEX_FORWARD.md:28` — 记「8092 行/135 测试」，实读 src 9544 行、测试合计约 150 — `Rust 源码合计 8,092 行，#[test] 135 个` | — | 跨域重复：ROUND_24 D3-01 |
| D3-04 | `EXPERIENCE_LOG.md` vs `INDEX_FORWARD.md:28` — 前者「150 测试全绿」后者 135，互相矛盾 — `150测试全绿` | — | 跨域重复：ROUND_24 D3-02 |
| D3-05 | `SPEC_HUMAN_PLAY.md:271-274` — §9.4 未写入 500ms 应着/催办/输入缓冲 — 仅 3 行门控条款 | — | 跨域重复：ROUND_24 D3-03 |
| D3-06 | `save.rs:3` vs `:123-125` — 模块头称「强制全 revealed=1」实现称「删掉强制」 — 同文件前后矛盾 | — | 跨域重复：ROUND_24 D3-04 |
| D3-07 | `jni.rs:9-11` vs `:190-192` — 注释「动画先播完→AI 应着」与催办 due=now 冲突 — `store(fx_now_ms())` | — | 跨域重复：ROUND_24 D3-05 |
| D3-08 | `log.rs:81-84` — 注释仍称钩子「native 读后删除」，实际靠 `_res` 消费 — `native 读后删除` | — | 跨域重复：ROUND_24 D3-06 |
| D3-09 | `lib.rs:11-12` — 注释「渲染/JNI 后续阶段再接」与 `:20-26` 已声明所有模块矛盾 — `后续阶段再接` | — | 跨域重复：ROUND_01~93 持续项 |
| D3-10 | `ui.rs:59-69` — 注释绝对化「任何屏态切换都清空输入态」，但 `G_AI_DUE_MS`（jni.rs:181）不在 Ui 内 — `任何屏态切换都经 set_screen() 清空` | — | 跨域重复：ROUND_69 D9-01 |

## D4 渲染 GL（1 真 / 1 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `jni.rs:949-953` + `asset.rs:672,685` — OnTimer 同 tick AI 落子后立即兑现玩家缓冲，AI 橙脉冲与玩家白闪同起点点亮两格，复现「点A亮B」视觉混淆 — `if my_turn { drain_pending_player_cell(env); }` | P3 | 真问题（↔ROUND_47 D5-02 同 tick 双音已记；本条为视觉通道独立断言） |
| D4-02 | `jni.rs:160-171` + `asset.rs:162-165` — 疑 FX cell/ms 分离原子读出错配致错格动画 — 两次独立 load | — | 撤回误报：ROUND_26 D1-01/D1-02 已记；且 `ui_anim:164` 先校验 cell 匹配，错配只降为无动画不误画 |
| D4-03 | `asset.rs:170` vs `wgpu_thread.rs:300` — 动画窗口 320ms 小于帧间隔 400ms，多数闪光帧间过期 — `WINDOW_MS=320` / `sleep(400)` | — | 跨域重复：ROUND_69 D4-01 |
| D4-04 | `asset.rs:167-171` — 墙钟回拨时 `saturating_sub` 令动画卡满亮度/直接过期 — `now.saturating_sub(t)` | — | 跨域重复：ROUND_41 D5-01 / ROUND_88 D4-03 |
| D4-05 | `asset.rs:700` — pending/选中框只在 `!c.is_empty()` 时画，缓冲的空格落点无反馈 — `if !c.is_empty() && (...)` | — | 跨域重复：ROUND_24 D4-04 |
| D4-06 | `jni.rs:196,204` — 同归两格时间戳各自调 fx_now_ms，严格非「同时亮」 — 两次独立 `fx_now_ms()` | — | 跨域重复：ROUND_49 D4-02 |
| D4-07 | `wgpu_thread.rs:209-229` — cached_size 首帧缓存后永不重读 — `if let Some(s)=cached_size {s}` | — | 跨域重复：ROUND_24 D4-01 |
| D4-08 | `wgpu_thread.rs:121-124` — attach_current_thread 无 detach — `vm.attach_current_thread()` | — | 跨域重复：ROUND_24 D4-02 |
| D4-09 | `render/gles.rs:21-30` — button_hit 朴素归一化不走 ViewTransform（死代码） — `nx = vx/view_w` | — | 跨域重复：ROUND_24 D4-03 |
| D4-10 | `render/gpu.rs:374` — `quads.is_empty()` 返 None 被记 cpu_fallback，合法空场景误判 — `if quads.is_empty() { return None; }` | — | 跨域重复：ROUND_24 D4-06 |

## D5 事件规则（1 真 / 2 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `jni.rs:1471-1482` — AI 回合分支对命中 cell 无任何合法性过滤（空格/非法格也 `set_pending(Some(cell))` + `ai_force_due()`），一次误点即令 AI 提前落子；该 cell 随后在 `:938-941` 被 take_pending 静默消费 — `with_lock(...u.set_pending(Some(cell))); ai_force_due();` | P2 | 真问题 |
| D5-02 | `jni.rs:884` — 疑 `take_selected()` 先消费选中态，走子失败后起点丢失 — `let sel = ...take_selected()` | — | 撤回误报：ROUND_24 D5-07 已记；`:922-929` 首点会重建选中，非永久丢失，不重复计真 |
| D5-03 | `ui.rs:237-239` — 疑终局 stage=Over 下悔棋会反终局 — `if st.stage == Stage::Over { return false }` | — | 撤回误报：ROUND_13 D9-N1 已修，实读守卫在位 |
| D5-04 | `jni.rs:938-941` — 兑现的 apply_player_cell 结果被 `let _ =` 吞掉，静默丢输入 — `let _ = apply_player_cell(env, cell);` | — | 跨域重复：ROUND_68 D1-04 |
| D5-05 | `ui.rs:124-126` — AI 回合连点 Option 覆盖写，先前输入丢失 — `self.pending_cell = cell;` | — | 跨域重复：ROUND_88 D9-04 |
| D5-06 | `jni.rs:190-192` — 催办 due=now，下一 tick（≤100ms）即落子，短于 320ms 动画窗口 — `store(fx_now_ms())` | — | 跨域重复：ROUND_24 D5-05（父会话判既定设计取舍） |
| D5-07 | `jni.rs:947-953` — `my_turn=!ai_enabled` 在 stage!=Play 时亦 true，终局仍兑现并消费 pending — `if my_turn { drain... }` | — | 跨域重复：ROUND_88 D5-05 |
| D5-08 | `jni.rs:792-797,1443` — AI 回合点 ☰ 开菜单后 OnTimer 仍在弹窗背后落子 — `run_ai_reply` 无 screen 守卫 | — | 跨域重复：ROUND_40 D9-01 |
| D5-09 | `jni.rs:947-948` — AI 音与玩家音同 tick 叠播，无节流 — `play_sfx_with_env(...ai_ev)` | — | 跨域重复：ROUND_47 D5-02 / ROUND_72 D5-03 |
| D5-10 | `jni.rs:1666-1683` — 仅两组单测覆盖纯函数 ai_due_reached，兑现/闸口无断言 — `assert!(!ai_due_reached(1000, 0))` | — | 跨域重复：ROUND_81 D1-02 |

## D6 交付物包管理（0 真 / 1 撤回 / 9 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `dist/phase_rs_rust.apk` — 疑 APK md5 与 `MANIFEST.md:22` 漂移 — 基准 `81808a84…` | — | 撤回误报：本机实算 md5=`81808a841b45fc56a9def23ac816856f`，与 MANIFEST:22 一致 |
| D6-02 | `dist/MANIFEST.md:17` — 「64 位 so」基准仍指向 C 参考树 `src_rs/dist/libjunqi_rs.so` — `64 位 so: rev64/forward/src_rs/dist/...` | — | 跨域重复：ROUND_24 D6-01 |
| D6-03 | `rebuild_rust_apk.sh:74-76` — spak_res 全量拷贝（含非纹理素材）入 assets — `cp -f $WS/rev64/dist/spak_res/*` | — | 跨域重复：ROUND_24 D6-02 |
| D6-04 | `build_phases.sh:89-108` — 按 refs 清单注入与「全量」口径分叉 — `inject_spak_res` | — | 跨域重复：ROUND_24 D6-03 |
| D6-05 | `hash_baseline_consistency_check.py:66-80` — 只核 Rust APK 三处 + phase3 两处哈希 — 全文仅 `p3_apk`/`APK` | — | 跨域重复：ROUND_24 D6-04 |
| D6-06 | `dist/MANIFEST.md:9-12` — phase0-3 包名仍 cnvcs 旧口径，与正向 com.qwsaeda 分叉 — `com.cnvcs.junqirs` | — | 跨域重复：AGENTS/ROUND_34 已记 |
| D6-07 | `dist/MANIFEST.md:39-44` — 真机五判据绑定设备 152（IP 漂移史） — `10.0.182.152:5555 全判据 PASS` | — | 跨域重复：ROUND_24 D10 环境史 |
| D6-08 | `sfx.rs:69` — cache 路径硬编码 `/data/user/0` — `format!("/data/user/0/...")` | — | 跨域重复：ROUND_47 D6-03 |
| D6-09 | `jni.rs:513,533,771` — 存档路径三处硬编码 user 0 — `jq_rust_save.txt` | — | 跨域重复：ROUND_02~19 D6-03 持续 |
| D6-10 | `log.rs:70` — 探针路径硬编码 user 0 — `jq_native_probe` | — | 跨域重复：ROUND_47 D6-03 |

## D7 翻译忠实度（0 真 / 2 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `ui.rs:362-364` vs `:414-437` — 疑 Rect::contains 半开区间与命中函数闭区间 1px 抖动 — `px < x+w` vs `x <= x1` | — | 撤回误报：ROUND_03 D9-11 已记；各屏态用独立命中常量，非同一格双判据 |
| D7-02 | `rules.rs:441-446` — 疑暗棋军旗可翻与原版 ruleflip 冲突 — `删旧"军旗不可翻"限制` | — | 撤回误报：ROUND_20 P2 已按 ruleflip「所有背面子可翻」原文修正，注释与实现一致 |
| D7-03 | `SPEC_HUMAN_PLAY.md:358-359` — §13 追溯矩阵缺新回归测试 — 未列 `base_gate_does_not_peek_hidden_rank` | — | 跨域重复：ROUND_24 D7-01 |
| D7-04 | `SPEC_BUSINESS.md:68` vs `state.rs:158` — 「同归」在 EV_DEAD/EAT 间归属不一致 — `Dead 撞雷/炸弹送死` | — | 跨域重复：ROUND_24 D7-02 |
| D7-05 | `SPEC_HUMAN_PLAY.md:209` — §7 仍写复盘强制 revealed=1，与 save.rs 实现相反 — `重建时强制全 revealed=1` | — | 跨域重复：ROUND_24 D7-03 |
| D7-06 | `gametest.rs:11-16` — `ai_step` 的 `_me` 参数不用，与 C `ai_step(me)` 语义漂移 — `fn ai_step(st, _me, ...)` | — | 跨域重复：ROUND_24 D7-04 |
| D7-07 | `save.rs:3` vs `:123-125` — 模块头与实现矛盾 — 强制 vs 删强制 | — | 跨域重复：ROUND_24 D3-04 |
| D7-08 | `ai.rs:44-45` — `me = st.turn` 忽略传入方，C ai_pick(me) 参数语义漂移 — `let me = st.turn;` | — | 跨域重复：ROUND_24 D7-04 同类 |
| D7-09 | `jni.rs:1531-1537` — OnBluetooth 空实现保 14 符号契约 — 纯正向已知边界 | — | 跨域重复：AGENTS 诚实边界 |
| D7-10 | `jni.rs:1275-1281` — 软件信息硬编码「版本 1.6.8」无单一真值源 — `版本 1.6.8 · 64 位正向重写版` | — | 跨域重复：ROUND_24 D9-03 |

## D8 git 卫生与规范（0 真 / 2 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D8-01 | 工作树 `?? ROUND_ANGLES.md` / `?? SUBAGENT_INSTRUCTIONS.md` — 疑审计污染工作树 — `git status --short` 两条未跟踪 | — | 撤回误报：harness 注入的只读指令文件，非项目源码改动，不记 git 卫生问题 |
| D8-02 | 本轮写入 `ROUND_94.md` — 疑造成脏工作树/抢改生产代码 — 唯一授权写入文件 | — | 撤回误报：唯一授权文件，未 `git add`/`git commit`，未改其它文件 |
| D8-03 | `.git/hooks/pre-commit` — 只校三处哈希，不校 INDEX 规模数字 — `hash_baseline_consistency_check.py` | — | 跨域重复：ROUND_24 D8-01 |
| D8-04 | `rev64/tools/install_hooks.sh` — pre-commit 装在本地 `.git/hooks` 不入版本库 — 脚本头自承 clone 后需 install | — | 跨域重复：ROUND_24 D8-02 |
| D8-05 | `hash_baseline_consistency_check.py` — 哈希门禁 sub 失配静默假绿 — `sub_required` 修复 | — | 跨域重复：ROUND_11 D2-N1（已修） |
| D8-06 | `rev64/forward/audit/pipeline/` 未跟踪审计文件 — harness 注入的指令文件状态 — ROUND_47 首行同类 | — | 跨域重复：ROUND_47 工作树说明 |
| D8-07 | `dist/MANIFEST.md:22` — APK md5 实算=MANIFEST=INDEX 三方一致 — `81808a84…` | — | 跨域重复：ROUND_24 方法论锚点（反证锚点，非问题） |
| D8-08 | `FIX_QUEUE.md` — 待修队列台账状态未随轮次刷新 — 全文待修项 | — | 跨域重复：ROUND_34 已记 |
| D8-09 | 疑审计脚本改写 `dist/` 交付物 — 本轮全程只读 — 无 dist/ 写入 | — | 跨域重复：红线禁止且未发生（反证） |
| D8-10 | `origin/main` 推送状态 — 本轮任务书禁止提交/推送 — 未执行 | — | 跨域重复：AGENTS 已固化，非本轮可验 |

## D9 正向业务对齐（0 真 / 1 撤回 / 9 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `SPEC_HUMAN_PLAY.md:2/3` 门 — 疑两道门补 `dst.revealed` 后仍未同步 — 已改「仅已翻明目标生效」3 处 | — | 撤回误报：`db145cfc` 已同步，实读 3 处口径一致 |
| D9-02 | `ui.rs:191-198` — `newgame_confirm` 全仓零调用（死代码） — `pub fn newgame_confirm` | — | 跨域重复：ROUND_24 D9-01 |
| D9-03 | `ui.rs:285-289` — `open_ingame_menu` 零调用，生产走 jni.rs 直接 set_screen — `if self.screen == Screen::Game` | — | 跨域重复：ROUND_24 D9-02 |
| D9-04 | `jni.rs:1275-1281` — 软件信息文案硬编码版本 — 无版本真值源 | — | 跨域重复：ROUND_24 D9-03 |
| D9-05 | `ui.rs:183` — `difficulty_select` 无条件 `st.cfg=[1,1,1,1,1]` 重置用户开关 — `st.cfg = [1, 1, 1, 1, 1];` | — | 跨域重复：ROUND_24 D9-04 |
| D9-06 | `rules.rs:411-423` vs `jni.rs:849-853` — can_select_for_touch 与 apply_player_cell 两套翻棋语义并存 — `if MODE_FLIP && !revealed` | — | 跨域重复：ROUND_24 D9-05 |
| D9-07 | `jni.rs:1244,1457` — 两处悔棋出口只清 selected 不清 pending_cell — `u.set_selected(None)` | — | 跨域重复：ROUND_39 D9-01 |
| D9-08 | `jni.rs:518-524` — loadsave 同屏 no-op 不清 selected/pending — `set_screen(Game)` | — | 跨域重复：ROUND_40 D1-01 |
| D9-09 | `jni.rs:1122-1131` — 联网/联机/四国/房子按钮弹边界对话框（reachable≠usable） — `功能边界` 对话框 | — | 跨域重复：ROUND_06 D9-01 |
| D9-10 | `jni.rs:961-969` — OnUpdate 空转 + 钩子泵，setRenderer 移除后无渲染回调 — `run_test_hooks(env); return 1` | — | 跨域重复：ROUND_24 已知设计 |

## D10 真机与设备侧（0 真 / 1 撤回 / 9 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D10-01 | 疑本轮可连设备复现 pending/节奏问题 — 任务书明禁连设备 — 未执行 adb | — | 撤回误报：静态审计不升级为实测问题，P0 维持 0 |
| D10-02 | `rust_all.sh:358` — 真机路线清 `jq_hook_*` 但不清 `jq.<name>_res` — `rm -f /data/local/tmp/jq_hook_*` | — | 跨域重复：ROUND_24 D10-01 |
| D10-03 | `jni.rs:375-378` — `jq.dumpseq_done` 在转储内容生成前先写 — `setprop(...done...)` 在 with_lock 前 | — | 跨域重复：ROUND_24 D10-02 |
| D10-04 | `e2e_touch_check.sh:12` — `prop()` 无 adb_ensure 自愈，半离线返回字符串被当属性值 — `prop(){ $A shell getprop ...; }` | — | 跨域重复：ROUND_24 D10-03 |
| D10-05 | `e2e_touch_check.sh:32` — 触摸坐标 `tap 98 1470` 900×1600 特化，未核 wm size — `tap 98 1470` | — | 跨域重复：ROUND_24 D10-04 |
| D10-06 | `rust_all.sh:173-177` — wait_prop 15 次固定 1s 无 adb 总超时保护 — `while [ $n -lt 15 ]; do sleep 1` | — | 跨域重复：ROUND_24 D10-05 |
| D10-07 | `rust_all.sh:278-282` — 走子判据用 `input tap` 注入非 sendevent 真实触摸 — `input tap $(tap 274 1383)` | — | 跨域重复：ROUND_09 D10-05 持续（注入≠手点） |
| D10-08 | `rust_all.sh:297` — 「重开后棋盘可交互」单次 getprop 无 wait_changed，慢帧 flaky — `TC=$(adb ... getprop jq.touch)` | — | 跨域重复：ROUND_03 D2-02 持续 |
| D10-09 | `e2e_touch_check.sh:6` — 默认设备 IP `10.0.182.152:5555` 硬编码，IP 漂移史 — `DEV=${1:-10.0.182.152:5555}` | — | 跨域重复：ROUND_24 设备 IP 漂移已记 |
| D10-10 | `log.rs:62-72` — setprop 在真机 Android 17 可能被拒写，诊断属性失效 — 条件性（无实测） | — | 跨域重复：ROUND_24 D10-02 条件性边界 |

---

## 核验结论（输入缓冲与交互节奏重点问题逐条回答）

1. **AI 回合连点是否「永不丢弃」？** —— 不成立（已知）：`ui.rs:124-126` Option 覆盖写只留最后一格（D5-05，ROUND_88 D9-04）；`jni.rs:938-941` 兑现时 `take_pending` 无条件消费，`apply_player_cell` 返 0 也丢（D5-04，ROUND_68 D1-04）。本轮新增发现：**入队环节也不校验合法性**（D5-01）——空格/非法格点击既催办 AI 又被静默消费。
2. **兑现是否与 AI 应着错开动画？** —— 否。`jni.rs:947-953` 在 AI 落子同一 tick 即 `drain_pending_player_cell`，AI 橙脉冲与玩家白闪同起点点亮两格（D4-01），与 500ms 设计初衷及「翻A亮B」根治目标相悖。
3. **动画窗口与帧间隔是否自洽？** —— 否（已记）：320ms 窗口 < 400ms 帧间隔（ROUND_69 D4-01）；墙钟回拨可被 `saturating_sub` 钳成满亮度或过期（ROUND_41/88）。本轮不重复计真。
4. **输入态所有权是否统一？** —— 部分。`selected`/`pending_cell` 已入 Ui 且 `set_screen` 统一清（ui.rs:103-109），开局三入口走 `reset_for_new_game`（ROUND_24 已修）；但 `G_AI_DUE_MS`（jni.rs:181）/ `G_FX_*`（:160-171）仍是全局静态，不在该不变量内（ROUND_69 D9-01 已记，本轮不重复）。
5. **设备判据能否检出「点击被规则拒绝」？** —— 不能（D2-01 新发现）。`rust_all.sh:297-298` 只验 `jq.touch=cellN`，而该属性在 `jni.rs:1466` 无条件写；即使 `apply_player_cell`（:1491）返 0 也判 PASS。
6. **工具链是否覆盖节奏/兑现？** —— 否。全仓 `jq.drain` 零消费，`e2e_touch_check.sh` 无 pending/催办/动画断言（ROUND_24 D2-05 / ROUND_81 D1-02 已记）。
7. **SPEC 是否同步输入节奏？** —— 否。`SPEC_HUMAN_PLAY.md:271-274` §9.4 无 500ms/催办，`:280-287` §10 UI_GAME 行无 pending/兑现不变量（D3-01 新定位 §10 缺口）。

## Top P0

本轮无 P0（静态审计，未连设备、无崩溃/数据丢失级实测证据）。

次优先（按 P 级 + 影响面）：
1. **P2 — D5-01**：`jni.rs:1471-1482` AI 回合缓冲入口补合法性门（至少 `!st.cells[cell].is_empty()`），避免误点空格既催办 AI 又被静默消费；兑现侧同步补结果诊断。
2. **P2 — D2-01**：`rust_all.sh:297-298` 把「棋盘可交互」判据从 `jq.touch` 改为同时验 `jq.move`/`jq.flip` 或 `jq.game_icon` 变化，消除无条件写导致的恒真。
3. **P3 — D4-01**：OnTimer 兑现与 AI 落子错开一 tick（或共用单一 FX 通道 + 时间差），避免同帧双格点亮复发「点A亮B」。
4. **P3 — D3-01**：`SPEC_HUMAN_PLAY.md` §9.4/§10 补 pending 缓冲、催办、动画窗口与兑现不变量条款。

## 方法论沉淀

- **主视角已被充分开采**：本视角在 ROUND_24/26/38/40/47/49/68/69/81/88/92 已逐点定位；本轮按纪律 grep 去重后，4 条真问题均为**新定位行/新断言**（D5-01 入队合法性、D2-01 判据恒真、D4-01 视觉双通道同 tick、D3-01 §10 规格缺口），其余 96 条如实标注原轮次/已修/反证，不硬凑。
- **反证锚点**：APK md5 实算与 MANIFEST:22 一致（D6-01 撤回）；工作树两条未跟踪文件系 harness 指令（D8-01 撤回）；终局 undo 守卫/军旗可翻/SPEC 两门同步均已生效（D5-03/D7-02/D9-01 撤回）——撤回均写明读码/实算理由。
- **纪律**：每条含 `文件:行` + ≤60 字证据；真 4 / 撤回 14 / 跨域重复 82 = 100；P0=0；10 域全开但真实新发现集中 D2/D3/D4/D5，其余域不制造伪问题。
- **工作树**：审计结束未改生产代码、未 `git add`/`git commit`、未 `cargo build/test`、未连设备；唯一写入为 `rev64/forward/audit/pipeline/ROUND_94.md`。

---

候选总数=100，真问题=4/撤回=14/跨域重复=82/未开域=0。
