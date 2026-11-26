# 对抗审计台账 ROUND 70

> 生成：2026-11-25 ｜ 任务书：`BRIEF_70.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：生产源码 clean；多个 `ROUND_XX.md` 为并行子代理 untracked 产物（本轮只读未触碰）｜ 方法：静态逐行审计（未连设备、未 cargo build/test）
> 本轮主视角：**配置与持久化（cfg / mode / sfx_sound_load_save / JQRS1）**

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | cfg/mode/JQRS1 解析结构 | 3 | 1 | 6 |
| D2 工具链门禁 | 配置钩子假绿/覆盖 | 0 | 1 | 9 |
| D3 文档一致性 | SPEC/规范↔配置持久化 | 1 | 0 | 9 |
| D4 渲染 GL | 设置态原子快照 | 0 | 1 | 9 |
| D5 事件规则 | cfg 开关语义/反馈 | 0 | 1 | 9 |
| D6 交付物包管理 | 存档路径/测试污染 | 0 | 1 | 9 |
| D7 翻译忠实度 | 正向规格 vs 实现 | 0 | 2 | 8 |
| D8 git 卫生与规范 | 纪律文件/门禁入库 | 0 | 1 | 9 |
| D9 正向业务对齐 | 配置 UX/读档可达性 | 0 | 2 | 8 |
| D10 真机与设备侧 | 属性钩子消费（只读） | 0 | 1 | 9 |
| **合计** | | **4** | **11** | **85** |

分级：**P0 = 0** / **P1 = 0** / **P2 = 0** / **P3 = 4**（静态审计，无设备实测、无 host 探针，按纪律不造 P0）。
未开域：**0**（10 域全开；本视角已在 ROUND_45 等轮被穷尽，故真问题仅 4 条，其余如实记撤回/跨域重复，不硬凑）。

---

## D1 代码质量（3 真 / 1 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `save.rs:537` — JQRS1 单格 revealed 解析不容忍尾随换行/空格：`"1\n"` 落入 `_ => false`，末格棋子由明转暗而整档仍可读；写盘侧无 trim，容错与"单格软化"契约不一致 — `_ => false` | P3 | 真问题 |
| D1-02 | `save.rs:180-187` — 存档域校验无 stage/winner 交叉约束：`match st.winner { None\|Blue\|Red\|Draw => {} }` 穷举即通过，脏档 `stage=Over,winner=None` 被接受，读档后进入无胜者的终局盘（走子全拒、无横幅） — `Winner::None \| Winner::Blue \| ... => {}` | P3 | 真问题 |
| D1-03 | `save.rs:209-216` vs `:223-224` — `pieces_left`/`mines_cleared` 只钳负值下界、无上界，与相邻 `mse`/`total_moves` 的 `clamp(0,MAX)` 不对称；脏档 i32::MAX 静默通过校验 — `if st.pieces_left[i] < 0 { st.pieces_left[i] = 0; }` | P3 | 真问题 |
| D1-04 | `save.rs:552` — 疑 `validate_state(&mut st)` 丢弃返回值致脏枚举蒙混 — 撤回：ROUND_13 W-01 已降级 P3，`deserialize_state:509-516` 先经 from_raw 硬拒，当前链不会蒙混，非新增 | — | 撤回误报 |
| D1-05 | `save.rs:516` — cfg[0..4] 仅经 `pu8(0..=255)`，未校验 {0,1}（mode 在 `:515` 有 `>1` 拒读） — `let cfg: [u8;5]=[pu8(11)?,...]` | — | 跨域重复（↔ROUND_45 D1-01） |
| D1-06 | `jni.rs:518` — `jq.loadsave` 读档后 `set_screen(Game)` 在已在 Game 屏时为 no-op，selected/pending 不清 — `g.ui.set_screen(crate::ui::Screen::Game);` | — | 跨域重复（↔ROUND_39/40/45） |
| D1-07 | `ui.rs:183,277` — difficulty_select/restart 无条件 `st.cfg=[1,1,1,1,1]`，用户 GameSet 设置换局即丢 — `st.cfg = [1, 1, 1, 1, 1];` | — | 跨域重复（↔ROUND_24 D9-04） |
| D1-08 | `save.rs:21-36,106-141` — Replay 结构无 cfg 快照，rewind_to 不还原 cfg，改开关后按当前 cfg 重放 — 公开字段止于 mode_init | — | 跨域重复（↔F-42/F-43） |
| D1-09 | `ui.rs:80-98` — `Ui::new()` 音效三态取默认值、无读盘路径，进程重启后配置不恢复 — `sound_on: true, ... volume: 70,` | — | 跨域重复（↔FIX_QUEUE F-14） |
| D1-10 | `jni.rs:605-634` — board_snapshot 5 次独立 with_lock，设置态与棋盘快照跨临界区可撕裂 — `:629 pending()` + `:634 st.clone()` | — | 跨域重复（↔ROUND_24 D1-01） |

## D2 工具链门禁（0 真 / 1 撤回 / 9 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `rust_all.sh:333-335` — 疑 savetest 写 `jq.savetest_res` 无门禁消费 — 撤回：已列入强制 ok 集合（`for h in savetest cfgtest endtest`），ROUND_45 D2-03 已证伪 | — | 撤回误报 |
| D2-02 | `rust_all.sh:333-335` — cfgtest 恒真探针被强制判 PASS，配置读写验收系统性假绿（ROUND_14 补消费反升级为强制绿） — `wait_prop "jq.${h}_res" ok && log "PASS 钩子 $h=ok"` | — | 跨域重复（↔ROUND_45 D2-01） |
| D2-03 | `rust_all.sh:330-339` — 配置持久化只有同进程 savetest（写盘+立即读回），无"重启进程→配置实际恢复"判据 — 全文无 restart-then-load | — | 跨域重复（↔ROUND_45 D2-02） |
| D2-04 | `rust_all.sh:337-339` — loadsave/undotest/replaytest 只要求结果"非 NONE"，钩子写 `fail` 也判 PASS — `[ -n "$RV" ] && [ "$RV" != "NONE" ]` | — | 跨域重复（↔ROUND_24 D2-01，父会话裁定保留） |
| D2-05 | `rust_all.sh:173` — wait_prop 固定 15×1s 无设备总超时保护 — `while [ $n -lt 15 ]; do ... sleep 1` | — | 跨域重复（↔ROUND_24 D10-05） |
| D2-06 | `e2e_touch_check.sh:25` — 清 seq 钩子用 setprop 0 但不清 `jq.mutualtest_done` — `setprop jq.mutualtest 0; setprop jq.dumpseq 0` | — | 跨域重复（↔ROUND_24 D2-04） |
| D2-07 | `game_dev_pipeline.sh:74` — G1 用 `--quick`，G1 PASS 不代表全量测试跑过 — `gate_G1(){ bash rust_all.sh --quick ... }` | — | 跨域重复（↔ROUND_24 D2-06） |
| D2-08 | `game_dev_pipeline.sh:152-155` — G6 只验任务书生成、不验 ROUND 台账产出 — 注释自承"任务书就绪" | — | 跨域重复（↔ROUND_24 D2-07） |
| D2-09 | `rust_all.sh:59` — 测试门禁"至少 1 条 ok"即过，删测试仍绿 — `grep -cE 'test result: ok\. [1-9][0-9]* passed' -ge 1` | — | 跨域重复（↔ROUND_24 D2-02） |
| D2-10 | `rust_all.sh:244-253` — gametest 只验 `ok:*\|dark:*` 格式，全和棋也 PASS — `case "$GV" in ok:*\|dark:*)` | — | 跨域重复（↔ROUND_24 D2-03） |

## D3 文档一致性（1 真 / 0 撤回 / 9 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `GAME_DEV_GUIDELINE.md:3,6` — 标称"强制准则"的规范全文 67 行无 cfg/存档/持久化/JQRS1 任何条款（§1 直接从状态机起），配置与持久化改动无规范锚点，与 SPEC_HUMAN_PLAY §2/§8 形成文档断层 — 全文 grep `cfg\|存档\|JQRS\|持久化` 零命中 | P3 | 真问题 |
| D3-02 | `SPEC_HUMAN_PLAY.md:220` — §8 头域校验列表列 magic/turn/stage/winner/mode 但未列 cfg，而 §2:56-64 定义 5 个 0/1 开关 — `magic/sizeof 不符、turn.../mode∈{0,1} 任一越域 → 返 0` | — | 跨域重复（↔ROUND_45 D3-02） |
| D3-03 | `SPEC_HUMAN_PLAY.md:209` — §7 仍写"重建强制全 revealed=1"，与 save.rs:123-125 删该强制相反 — `重建时强制全 revealed=1` | — | 跨域重复（↔ROUND_24 D7-03/F-19） |
| D3-04 | `SPEC_HUMAN_PLAY.md:218,220` — §8 描述 C 格式（stale 缓存/stage∈{0,1,2}）与 Rust JQRS1 自有格式不同源 — `序列化整 jq_state（60 格 + ... + stale 缓存）` | — | 跨域重复（↔ROUND_08 D3-N2） |
| D3-05 | `SPEC_HUMAN_PLAY.md:304` — §10 称声音设置"确定 → 持久化"，全仓无 sfx_sound_load/save 载体 — `确定 → 持久化 + →原屏` | — | 跨域重复（↔FIX_QUEUE F-14） |
| D3-06 | `save.rs:4,6-8` — 模块头明棋范式 + "文件 I/O 留后续 NDK 阶段接 std::fs"双陈旧断言，jni.rs:771-780 已实现原子写 — `留后续 NDK 阶段接 std::fs` | — | 跨域重复（↔ROUND_14/32/82 D3） |
| D3-07 | `INDEX_FORWARD.md:28` — 规模记"8,092 行 / 135 测试"，实测源码已扩容 — `Rust 源码合计 8,092 行，#[test] 135 个` | — | 跨域重复（↔ROUND_24 D3-01） |
| D3-08 | `ui.rs:56` — 注释"实际音量路由需 Java AudioManager（未逆向，暂状态层）"与 sfx.rs:99 已用 MediaPlayer.setVolume 矛盾 — `实际音量路由需 Java AudioManager` | — | 跨域重复（↔ROUND_47/72 D9-03） |
| D3-09 | `log.rs:81-84` — 注释称文件钩子"native 读后删除"，实际删除是 best-effort，真消费靠 `_res` — `native 读后删除` | — | 跨域重复（↔ROUND_24 D3-06） |
| D3-10 | `log.rs:157-158` — 同一导出上重复 `#[cfg(target_os="android")]` 属性 — 连续两行同属性 | — | 跨域重复（↔ROUND_24 D1-03） |

## D4 渲染 GL（0 真 / 1 撤回 / 9 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `asset.rs:267` — 疑 `Tex::White => unreachable!()` 可达致渲染线程 panic — 撤回：`:267` 已在 texture_rgba 对 White 返回 None（ROUND_24 D4-R1） | — | 撤回误报 |
| D4-02 | `asset.rs:124` vs `ui.rs:93` — 音量双真值源默认值分叉：FX_VOLUME 初值 100，Ui::volume 初值 70 — `AtomicU8::new(100)` / `volume: 70,` | — | 跨域重复（↔ROUND_45 D1-03） |
| D4-03 | `wgpu_thread.rs:231,233` — board_snapshot 为 None 时直接 return，FX_SOUND_ON/FX_VOLUME 原子沿用旧值，设置面板与真实 Ui 态脱节 — `Some(b)=>b, None=>return` | — | 跨域重复（↔ROUND_45 D4-01） |
| D4-04 | `wgpu_thread.rs:209-229` — cached_size 首帧后永不重读，surface 尺寸变化仍按旧 rw/rh — `if let Some(s)=cached_size {s}` | — | 跨域重复（↔ROUND_24 D4-01） |
| D4-05 | `wgpu_thread.rs:121-124` — `attach_current_thread()` 无 detach，每次 Activity 重建新增永久 attach 线程 — `vm.attach_current_thread()` | — | 跨域重复（↔ROUND_24 D4-02） |
| D4-06 | `render/gles.rs:21-30` — button_hit 用 `vx/view_w` 朴素归一化，不走 ViewTransform 唯一真值源 — `nx = vx/view_w` | — | 跨域重复（↔ROUND_24 D4-03） |
| D4-07 | `asset.rs:700` — 选中框只在 `!c.is_empty()` 时画，空格合法落点无反馈 — `if !c.is_empty() && (ui_sel()==..)` | — | 跨域重复（↔ROUND_24 D4-04） |
| D4-08 | `asset.rs:161` vs `jni.rs:159` — 动画窗口 320ms vs 注释 260ms 口径漂移 — `const WINDOW_MS: u64 = 320;` | — | 跨域重复（↔ROUND_24 D4-05） |
| D4-09 | `render/gpu.rs:374` — `quads.is_empty()` 返回 None 被记 cpu_fallback，合法空场景误判 — `if quads.is_empty() { return None; }` | — | 跨域重复（↔ROUND_24 D4-06） |
| D4-10 | `wgpu_thread.rs:300` — 帧末固定 `sleep 400ms`（≈2.5fps） — `std::thread::sleep(Duration::from_millis(400))` | — | 跨域重复（↔ROUND_24 D4-07） |

## D5 事件规则（0 真 / 1 撤回 / 9 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `jni.rs` record_move_fx — 疑 Ev::Dead 误判同归打点 — 撤回：host 实测 `from_empty=true to_empty=false`（ROUND_24 D5-R1） | — | 撤回误报 |
| D5-02 | `jni.rs:1313` — GameSet 开关写 `if cfg==1{0}else{1}`；遇 D1-05 脏档 cfg=2 时玩家点一次即"意外开启"规则开关 — `st.cfg[idx] = if st.cfg[idx] == 1 { 0 } else { 1 };` | — | 跨域重复（↔ROUND_45 D5-01） |
| D5-03 | `ui.rs:416` — SPEC §2 列 5 个 cfg 开关"游戏设置弹窗可配"，但 GameSet 仅 4 个，cfg4 无 UI 入口只能硬编码 1 — `return Some(i as u8); // 0-3=cfg开关` | — | 跨域重复（↔ROUND_45 D9-01） |
| D5-04 | `jni.rs:432-441` — cfgtest 探针 `probe.cfg[4]=0; writable=probe.cfg[4]==0` 恒真，`jq.cfgtest_res` 永 ok — `let writable = probe.cfg[4] == 0;` | — | 跨域重复（↔ROUND_07-20 D5-04） |
| D5-05 | `sfx.rs` / `evt.rs` — `sfx_for_code` 按码播放无 C 真值源交叉门禁（F-15，低优先） — 无 evt55_sfx 门禁 | — | 跨域重复（↔FIX_QUEUE F-15） |
| D5-06 | `rules.rs:234-247` — 大本营第二道门 `dst.revealed` 已补（ROUND_24 P1 修），未翻暗子不再透视 rank — `&& st.cfg[4] == 1` | — | 跨域重复（↔ROUND_24 D5-01，已修） |
| D5-07 | `jni.rs:247-291` — inv_check 已改动作内局部快照，跨入口假 over3 消除 — `let before = st.clone();` | — | 跨域重复（↔ROUND_24 D2-N1，已修） |
| D5-08 | `gametest.rs:75-106` — 60 局固定 level=3、收束全和棋，胜/困毙分支判据弱 — `host: light=(0,0,10,0)` | — | 跨域重复（↔ROUND_24 D5-03） |
| D5-09 | `jni.rs:947-953` — ai_force_due 可让 AI 在 320ms 动画未播完时落子（既定设计取舍） — `G_AI_DUE_MS.store(fx_now_ms(), Release)` | — | 跨域重复（↔ROUND_24 D5-05） |
| D5-10 | `jni.rs:885-912` — 走子第二步 take_selected 先消费，失败则选中丢失 — `let sel = with_lock(...take_selected())` | — | 跨域重复（↔ROUND_24 D5-07） |

## D6 交付物包管理（0 真 / 1 撤回 / 9 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `build_phases.sh` 注入 spak_res 不含存档文件 — 撤回：存档为运行时生成，本就不应随 APK 注入（ROUND_39 D6-04） | — | 撤回误报 |
| D6-02 | `jni.rs:533` vs `:771` — savetest 钩子与 OnPause 自动存档写同一路径，设备跑 savetest 用测试快照覆盖生产存档 — 两处同 `files/jq_rust_save.txt` | — | 跨域重复（↔ROUND_45 D6-01） |
| D6-03 | `jni.rs:513,533,771` — 存档/日志/音效路径硬编码包名，已发生 cnvcs→zxj→qwsaeda 演进 — `"/data/user/0/com.qwsaeda.junqirs/files/..."` | — | 跨域重复（↔ROUND_01-03 D6-02） |
| D6-04 | `rebuild_rust_apk.sh:74-76` — 全量拷 spak_res（含非纹理素材）与 refs 63 张清单口径分叉 — `cp -f $WS/rev64/dist/spak_res/*` | — | 跨域重复（↔ROUND_24 D6-02） |
| D6-05 | `build_phases.sh:89-108` — inject_spak_res 按 refs 清单注入，与 Rust APK 全量口径分叉 — refs 清单 | — | 跨域重复（↔ROUND_24 D6-03） |
| D6-06 | `hash_baseline_consistency_check.py:66-80` — 哈希门禁只核 Rust APK 三处 + phase3 两处，phase0/1/2 从不实算 — 全文仅两个路径 | — | 跨域重复（↔ROUND_24 D6-04） |
| D6-07 | `.git/hooks/pre-commit` — 只校验三处哈希，不校验 INDEX 测试数/行数 — 只比 md5 | — | 跨域重复（↔ROUND_24 D8-01） |
| D6-08 | `rev64/tools/install_hooks.sh` — 钩子装本地 .git/hooks 不入版本库，新 clone 需手动装 — 脚本头自承 | — | 跨域重复（↔ROUND_24 D8-02） |
| D6-09 | `save.rs:15-16` — `N_REPLAY=512` 容量满静默丢弃，和棋上限 1000 步后半程无复盘 — `pub const N_REPLAY: usize = 512;` | — | 跨域重复（↔FIX_QUEUE F-18） |
| D6-10 | `dist/MANIFEST.md:17` — "64 位 so"基准指 C 参考树 `src_rs/dist/libjunqi_rs.so`，非 Rust 交付 so — `rev64/forward/src_rs/dist/libjunqi_rs.so` | — | 跨域重复（↔ROUND_24 D6-01） |

## D7 翻译忠实度（0 真 / 2 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D7-01 | 疑 Rust 侧仍残留 `jq.mode` 属性钩子控制弹窗 mode（AGENTS 历史教训） — 撤回：全仓 grep `jq.mode` 零命中，钩子已删（ROUND_45 D7-01） | — | 撤回误报 |
| D7-02 | 疑 JQRS1 需兼容 JQRS0 历史档 — 撤回：Rust 唯一格式、无历史档，D3-06 stale/cfg 仅存于 C 规格（ROUND_16 D3-11） | — | 撤回误报 |
| D7-03 | `gametest.rs:170` vs `jni.rs:363` — 明棋自测 cfg[4]=0 / 发货 cfg 全开，行为对齐判据与发货规则开关漂移 — `st.cfg = [1,1,1,1,0];` | — | 跨域重复（↔ROUND_04-45 D7-04） |
| D7-04 | `SPEC_HUMAN_PLAY.md:358-359` — §13 追溯矩阵未列新增回归测试 — §13 表 | — | 跨域重复（↔ROUND_24 D7-01） |
| D7-05 | `SPEC_BUSINESS.md:68` — EV_DEAD 名级写"同归"，state.rs:158 定义为"撞雷送死"，归属不一致 — `Dead` 定义 | — | 跨域重复（↔ROUND_24 D7-02） |
| D7-06 | `save.rs:4,95,130` — save 模块头明棋范式陈旧（F-19 文档债务） — 旧注释 | — | 跨域重复（↔ROUND_05/13 D7-07） |
| D7-07 | `gametest.rs:11-16` — ai_step 的 `_me` 参数完全不用，与 C `ai_step(me)` 语义漂移 — `_me` 未引用 | — | 跨域重复（↔ROUND_24 D7-04） |
| D7-08 | `ui.rs:50-58` — 独立音效态（sound_on/btn_sound_on/volume）替代 cfg[0] 伪装，已对齐 datah_001 — 已对齐 | — | 跨域重复（已修，仅登记） |
| D7-09 | `sfx.rs` vs `evt.rs` — 14 WAV 名级路由与 sound.xml 覆盖已逐名对齐 — `sound_xml_names_covered` | — | 跨域重复（已对齐，仅登记） |
| D7-10 | `SPEC_HUMAN_PLAY.md:218,220` — §8 C 格式描述归 D3-04 主域，本域仅登记 — stale/stage0..2 | — | 跨域重复（归 D3 主域） |

## D8 git 卫生与规范（0 真 / 1 撤回 / 9 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D8-01 | 疑本轮工作树有生产源码改动致 git 污染 — 撤回：生产源码 clean，多个 untracked ROUND_XX.md 属并行子代理审计产物，本轮只读未触碰 | — | 撤回误报 |
| D8-02 | `ROUND_ANGLES.md` / `SUBAGENT_INSTRUCTIONS.md` 未入库（untracked）— 审计纪律真值源新 clone 不可得 — `?? ...ROUND_ANGLES.md` | — | 跨域重复（↔ROUND_45 D8-01） |
| D8-03 | `install_hooks.sh` / `.git/hooks/pre-commit:3` — 钩子装本地不入版本库 — 装本地 | — | 跨域重复（↔ROUND_24 D8-02） |
| D8-04 | `.git/hooks/pre-commit` — 仅三处哈希、不验规模，D3-07 漂移无法拦 — 只比 md5 | — | 跨域重复（↔ROUND_24 D8-01） |
| D8-05 | `hash_baseline_consistency_check.py` — 门禁自身不校验 INDEX 规模数字 — 归 D3-07 | — | 跨域重复（↔ROUND_24 D8-01） |
| D8-06 | `.gitignore` — 二进制/大文件排除策略（历史，已核有效） — `*.so/*.apk` | — | 跨域重复（历史项） |
| D8-07 | `dist/` 交付物入库口径（历史，已核 MANIFEST 基准） — MANIFEST | — | 跨域重复（历史项） |
| D8-08 | 红线：不改 App.smali native 调用签名 / 不混用 32 位 dlopen（历史，本轮未触发） — 红线 | — | 跨域重复（历史项） |
| D8-09 | 纯正向合规：src_rs_rust 无逆向依赖/无空实现（本轮仅只读） — 正向门禁 | — | 跨域重复（历史项） |
| D8-10 | `git log db145cfc` — 提交只同步 SPEC §2/§3 的 cfg4 门，未一并复核 §7/§8 陈旧断言 — commit 自述 | — | 跨域重复（↔ROUND_39 D8-01） |

## D9 正向业务对齐（0 真 / 2 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `jni.rs:1330` 疑音量 100→0 回绕违背 0..100 域 — 撤回：ROUND_27 D3-03 已裁定为循环档语义，域封闭 | — | 撤回误报 |
| D9-02 | `ui.rs:85 mode_snap=0` 疑默认值与默认 MODE_FLIP 不符致取消错归明棋 — 撤回：所有 cancel_popup 调用点前均有 begin_popup 重快照（jni.rs:1052/1258/1262/1268 等） | — | 撤回误报 |
| D9-03 | `jni.rs:765-766` — 注释自承读档仅 `jq.loadsave` 钩子触发、非 UX 自动恢复；cfg/mode 虽入 JQRS1 但用户无入口恢复 — `读档由 jq.loadsave 钩子显式触发（不自动恢复）` | — | 跨域重复（↔ROUND_45 D9-02） |
| D9-04 | FIX_QUEUE F-14 音效开关/音量无持久化，进程重启回默认 — OnPause 只存 State — `serialize_state(st)` 无 Ui 字段 | — | 跨域重复（↔ROUND_05 D1-03） |
| D9-05 | `ui.rs:191-198` — `newgame_confirm()` 全仓零调用（生产走 difficulty_select），死代码 — `pub fn newgame_confirm` | — | 跨域重复（↔ROUND_24 D9-01） |
| D9-06 | `ui.rs` `open_ingame_menu()` — 同样零调用（生产走 jni.rs 直接 set_screen） — 死代码 | — | 跨域重复（↔ROUND_24 D9-02） |
| D9-07 | `jni.rs:1281` — 软件信息硬编码"版本 1.6.8"，无单一真值源 — `"版本 1.6.8 · 64 位正向重写版"` | — | 跨域重复（↔ROUND_24 D9-03） |
| D9-08 | `ui.rs:170-188` — difficulty_select 无条件重置 cfg，用户规则设置换局即丢 — `st.cfg = [1, 1, 1, 1, 1];` | — | 跨域重复（↔ROUND_24 D9-04） |
| D9-09 | `jni.rs:1109-1132` — 联网/联机/四国/房子点击弹诚实边界对话框，reachable≠usable 已对齐 — `jq_show_dialog(边界)` | — | 跨域重复（已对齐，仅登记） |
| D9-10 | `ui.rs:207-209` — settings_confirm 确定只切屏、不写盘（F-14 下游） — `self.set_screen(self.screen_snap);` | — | 跨域重复（↔FIX_QUEUE F-14） |

## D10 真机与设备侧（0 真 / 1 撤回 / 9 跨域重复，只读分析，未连设备）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D10-01 | 疑 `jq.dumpseq_done` 残留时间戳抑制后续转储 — 撤回：新 seq（≠done）即可触发（ROUND_24 D10-R2） | — | 撤回误报 |
| D10-02 | `log.rs:102-118` — 钩子跨进程消费依赖 getprop `_res` 可读 + harness 复位；真机属性链失效回退 best-effort remove_file（SELinux 无权删）→ 每新进程重放 loadsave 覆盖配置/盘面（条件性） — `if !res.is_empty() && res != "NONE" { ... }` | — | 跨域重复（↔ROUND_45 D10-01） |
| D10-03 | `jni.rs:780` — `jq.autosave` 写而不判、全仓工具零消费，存档失败时 G4/G5 照报 PASS — `setprop("jq.autosave", ...)` | — | 跨域重复（↔ROUND_16 D3-N1 / F-25） |
| D10-04 | `rust_all.sh:358` — 真机路线清 `/data/local/tmp/jq_hook_*` 但不清 `jq.<name>_res`，混用路线时残留非 NONE 抑制钩子 — `rm -f jq_hook_*; am force-stop` | — | 跨域重复（↔ROUND_24 D10-01） |
| D10-05 | `jni.rs:378` — `jq.dumpseq_done` 在转储内容生成前先写，setprop 失败则每进程重放 — `setprop` 在 with_lock 之前 | — | 跨域重复（↔ROUND_24 D10-02） |
| D10-06 | `e2e_touch_check.sh:12` — `prop()` 直接 adb getprop 无 adb_ensure，离线字符串被当属性值 — `prop(){ $A shell getprop "$1"; }` | — | 跨域重复（↔ROUND_24 D10-03） |
| D10-07 | `e2e_touch_check.sh:32-36` — tap 98 1470 分辨率特化，未先核 `wm size` — `tap 98 1470` | — | 跨域重复（↔ROUND_24 D10-04） |
| D10-08 | `rust_all.sh:173-176` — wait_prop 15 次无总超时保护，半离线时逐判据堆积 15s — `while [ $n -lt 15 ]` | — | 跨域重复（↔ROUND_24 D10-05） |
| D10-09 | FIX_QUEUE F-06 真机 183 拒 native 写 jq.* 与 rust_all 全程 wait_prop 路线冲突 — 真机判据 | — | 跨域重复（↔F-06） |
| D10-10 | 设备 IP 漂移 / 全链 PENDING（历史，本轮未连设备、不外推） — 10.0.182.152 | — | 跨域重复（历史项） |

---

## 核验结论（对主视角"配置与持久化"的逐条回答）

1. **cfg 域校验完整吗？** —— 不完整，但主缺口（cfg 仅 pu8 0..255、{0,1} 未校验）已由 ROUND_45 D1-01 记录，本轮归跨域重复；本轮新增的是 JQRS1 领域的两条一致性缺口：末格 revealed 不容忍尾随空白（D1-01）、stage/winner 无交叉约束（D1-02）。
2. **存档计数钳制对称吗？** —— 否。`pieces_left`/`mines_cleared` 只钳下界，而 `mse`/`total_moves` 有 clamp 上界（save.rs:223-224），不对称（D1-03，新）。
3. **配置钩子判据可信吗？** —— 不可信，但 ROUND_45 D2-01（cfgtest 恒真被强制判 PASS）已记，本轮只复核不重复计真。
4. **sfx_sound_load_save 实现了吗？** —— 仍未实现（F-14 待修项），SPEC §10:304 已写"确定→持久化"而代码无载体，按纪律归跨域重复。
5. **cfg4 用户可配吗？** —— 否，ROUND_45 D9-01 已记（GameSet 仅 4 开关），本轮归跨域重复。
6. **配置持久化有规范锚点吗？** —— 无。`GAME_DEV_GUIDELINE.md` 全文 67 行无 cfg/存档/持久化/JQRS1 条款（D3-01，新）。
7. **本视角是否还有未发现的大面积缺口？** —— 否。ROUND_05/08/14/39/40/45 已把 cfg/mode/JQRS1/声音持久化穷尽；本轮 4 条真问题均为领域解析/规范层面的小口径缺口，未夸大。

## Top P0

本轮无 P0（静态审计，未连设备、未跑 host 探针，无可精确指认的崩溃/数据丢失实测，按纪律不造 P0）。

## Top 优先修复（按影响面，均 P3）

1. **D1-01 `save.rs:537`** — revealed 字段解析对 `"0"/"1"` 做 `trim()` 后再 match，或整档读后 `text.trim_end()`，消除尾随空白致末格棋子静默变背面。
2. **D1-02 `save.rs:180-187`** — `validate_state` 增 `stage==Over ⇒ winner!=None`、`stage==Play ⇒ winner==None` 交叉门（或 deserialize 归一），避免无胜者终局盘。
3. **D1-03 `save.rs:209-216`** — `pieces_left`/`mines_cleared` 比照 mse/tm 加合理上界钳（如 25），消除域校验不对称。
4. **D3-01 `GAME_DEV_GUIDELINE.md:3,6`** — 在强制准则中增"规则开关与存档配置"章节，给 cfg/持久化改动一处规范锚点。

## 方法论沉淀

- **同视角跨轮去重优先**：本轮与 ROUND_45 视角完全相同（配置与持久化），且 ROUND_39/40/45/72/95/97 已覆盖同族；先逐条 grep 全部现存 ROUND_XX.md + FIX_QUEUE，把 85 条已记项标跨域重复，仅保留 4 条新证据为真问题，未把重复项包装成新发现。
- **主动证伪 11 条高危怀疑**：savetest 写而不判（已消费）、音量 100→0 回绕（循环档）、mode_snap 默认值（调用点均有 begin_popup）、jq.mode 残留（零命中）、JQRS0 兼容（无历史档）、dumpseq_done 残留（新 seq 触发）等，按纪律计入撤回而非硬标真问题。
- **只读纪律**：全程仅 cat/sed/grep/wc/git 只读命令；未改生产代码、未 cargo build/test、未连设备、未 git add/commit；并行子代理的 untracked ROUND 文件未触碰。

---

候选总数=100，真问题=4/撤回=11/跨域重复=85/未开域=0。
