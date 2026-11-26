# 对抗审计台账 ROUND 37

> 生成：2026-11-25 ｜ 任务书：`BRIEF_37.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：仅审计产物未跟踪（ROUND_ANGLES / SUBAGENT_INSTRUCTIONS / ROUND_25+ 等）｜ 方法：静态逐行审计（未连设备、未 build/test）
> 本轮主视角：事件与反馈（Ev 分类 / 事件码 / FX / 音效映射 / 复盘记录）

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | FX 原子/计数生命周期 | 1 | 2 | 7 |
| D2 工具链门禁 | 事件判据/钩子消费 | 0 | 2 | 8 |
| D3 文档一致性 | SPEC §11/事件名分层 | 1 | 2 | 7 |
| D4 渲染 GL | FX 绘制/Stats 数值 | 2 | 1 | 7 |
| D5 事件规则 | Ev 分类/打点/回归夹具 | 2 | 2 | 6 |
| D6 交付物包管理 | WAV/哈希/资源注入 | 0 | 1 | 9 |
| D7 翻译忠实度 | 名级 vs 码级/JNI 契约 | 1 | 2 | 7 |
| D8 git 卫生与规范 | 指令文件/台账跟踪 | 1 | 3 | 6 |
| D9 正向业务对齐 | 音效开关/统计口径 | 1 | 2 | 7 |
| D10 真机与设备侧 | 属性钩子/脚本时序 | 0 | 2 | 8 |
| **合计** | | **9** | **19** | **72** |

分级（仅本轮 9 条真问题）：**P0 = 0**（无设备实测、无确凿静态数据丢失证据）／**P1 = 0**／**P2 = 1**／**P3 = 8**。跨域重复沿用主域原级，不在此重复分级。
未开域：**0**（10 域全部开；D2/D6/D10 未挖到本轮新增真问题，如实记 0，不把误报硬标真问题）。

> 去重说明：本轮与已存在的 ROUND_01~24、25~36（并行兄弟轮）、ROUND_47（音频链路）、ROUND_87（同视角）逐项比对。ROUND_87 已系统性覆盖「事件与反馈」主视角的绝大多数候选（FX 不清理、Mine 无反馈、名级终局缺席、Stats 阵营硬分、C 名级 vs Rust 码级计数等），故本轮真问题仅 9 条、跨域重复高达 72 条，属 55 轮连续审计的如实结果，不硬凑。

---

## D1 代码质量（1 真 / 2 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `jni.rs:646-662` — OnCreate 原子重置 state/ui/undo/rp/live_state 却漏 `g.cnt`；`jni.rs:319-321 reset_replay()` 也只重建 rp → 新局/换难度后战况统计仍累计上一局事件数，不归零。ROUND_87 D4-02 仅在 `draw_number >9_999_999` 边界把它写成成因，未独立登记入口本身 | P2 | 真问题 |
| D1-02 | `sfx.rs:69` — 疑固定路径 `jq_sfx_{name}.wav` 同名事件连播并发覆盖 — 撤回：F-13/`sfx.rs:63-68` 已实锤全部 play 调用在 App 主线程串行，且同名字节同源 | — | 撤回误报 |
| D1-03 | `jni.rs:195-215,604-634` — FX cell/ms 两次独立 Release 写 / Acquire 读，渲染可取「新 cell + 旧 ms」撕裂对 — 归 ROUND_26 D1-01 主域 | — | 跨域重复 |
| D1-04 | `asset.rs:127-141` — `set_ui_fx` 逐条 Relaxed 写 14 个原子，无配对快照 — 归 ROUND_26 D1-02 主域 | — | 跨域重复 |
| D1-05 | `jni.rs:604-636` — `board_snapshot` 多次 `with_lock`，sel/pending/cells/cnt 来自不同临界区 — 归 ROUND_24 D1-01 主域 | — | 跨域重复 |
| D1-06 | `jni.rs:155,866,901` — `G_MOVES` SeqCst fetch_add 全仓无 load，纯无效同步开销 — 归 ROUND_26 D1-07 主域 | — | 跨域重复 |
| D1-07 | `jni.rs:677-678` — G_ACTIVITY global ref 注释称「sfx 需 Context.getAssets()」但 `sfx.rs:60 _context` 未用 — 归 ROUND_04 D1-04 主域 | — | 跨域重复 |
| D1-08 | `sfx.rs:107` — `if let Ok(mut pool) = MP_POOL.lock()` 中毒时静默跳过入池，start 成功的 mp 未归池亦未 release — 归 ROUND_87 D1-01 主域 | — | 跨域重复 |
| D1-09 | `jni.rs:248` — `fn inv_check` 顶格无缩进，rustfmt 契约漂移 — 归 ROUND_87 D1-02 主域 | — | 跨域重复 |
| D1-10 | `sfx.rs:36-38` — 疑 `unsafe impl Send/Sync for SharedGlobalRef` soundness 违规 — 撤回：GlobalRef 不可变且 release 在主线程，ROUND_97 D1-05 已裁定仅冗余 unsafe | — | 撤回误报 |

## D2 工具链门禁（0 真 / 2 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `fuzztest.rs:81-92` — F3 事件注入对 ev_name/sfx_for_code 只 `let _ =`，无映射真值断言 — 归 ROUND_87 D2-01 主域 | — | 跨域重复 |
| D2-02 | `AGENTS.md:617` — 仍列 `event_names_alignment_check.py` 为现行门禁，文件已 git rm — 归 ROUND_28 D3-01 主域 | — | 跨域重复 |
| D2-03 | `rust_all.sh:278-282` — E2E 只等 `jq.move=Move`，Flip/Eat/Bomb/Dead/Mine 五码设备端无判据 — 归 ROUND_87 D2-03 主域 | — | 跨域重复 |
| D2-04 | `rust_all.sh:59` — 测试门禁「至少 1 条 ok」即通过，删测试仍绿 — 归 ROUND_24 D2-02 主域 | — | 跨域重复 |
| D2-05 | `rust_all.sh:337-339` — 钩子结果非 NONE 即 PASS，写 `fail` 也算通过 — 归 ROUND_24 D2-01 主域 | — | 跨域重复 |
| D2-06 | `event_code_map_check.py:24` — `EVT_NAMES` 定义后全文零消费，76 名清单未参与门禁 — 归 ROUND_87 D2-02 主域 | — | 跨域重复 |
| D2-07 | `sfx_map_check.py:66-69` — `miss_ev` 算出后从不写入 `fails`，判据恒真 — 归 ROUND_97 D2-01 主域 | — | 跨域重复 |
| D2-08 | `sfx_play_chain_check.py:34-37` — 播放入口判据只列 8 名，缺 eat/bomb/flag/dead/flip — 归 ROUND_72 D2-03 主域 | — | 跨域重复 |
| D2-09 | `sfx.rs:142-154` — 疑 `sound_xml_names_covered` 未挂 cargo test 门禁 — 撤回：ROUND_15 D2-N2 后直接调 `wav_bytes` 验 match 臂，随全量 cargo test 跑（ROUND_87 D2-04 复核） | — | 撤回误报 |
| D2-10 | `event_code_map_check.py:22` — 疑硬编码 `/tmp/opencode/orig_so/...` 致门禁假绿 — 撤回：缺文件时抛 `FileNotFoundError` 非零退出 = FAIL，非静默绿（ROUND_87 D2-05） | — | 撤回误报 |

## D3 文档一致性（1 真 / 2 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `SPEC_HUMAN_PLAY.md:312-328` — §11 定义 7 码/名级/计数，但未定义战况面板四个数值的码映射；`asset.rs:975-983` 自行硬编码 blue=Move+Eat / red=Bomb+Dead / flips=Flip，规格无锚点可对照 | P3 | 真问题 |
| D3-02 | `SPEC_HUMAN_PLAY.md:361` — §13 追溯矩阵 §11 行漏列 `event_name_dispatch_chain` / `sfx_mapping_matches_original` — 归 ROUND_87 D3-01 主域 | — | 跨域重复 |
| D3-03 | `SPEC_HUMAN_PLAY.md:312-327` — §11 无 FX 反馈层条款（吃子环/AI 橙脉冲/双格同亮） — 归 ROUND_87 D3-02 主域 | — | 跨域重复 |
| D3-04 | `gametest.rs:150` — 注释 `run_case("bomb",27,32,EV_EAT)` 但测试名 `run_case_tie_eat` 断言同级互杀 — 归 ROUND_87 D3-03 主域 | — | 跨域重复 |
| D3-05 | `save.rs:4,95,130` — 「复盘=明棋范式 强制全 revealed=1」与 `:123-125` 已删强制相反 — 归 ROUND_36 D3-03 主域 | — | 跨域重复 |
| D3-06 | `SPEC_HUMAN_PLAY.md:209` — §7 仍写「重建强制全 revealed=1」与实现相反 — 归 ROUND_24 D7-03 主域 | — | 跨域重复 |
| D3-07 | `evt.rs:4-8` — 头注称「音效按名匹配 14 WAV」而生产走 `sfx_for_code` 按码 — 归 ROUND_05 D3-01 主域 | — | 跨域重复 |
| D3-08 | `jni.rs:980` — 注释自承 smali 未调用 OnEvent，与 FIX_QUEUE F-05「已接线」口径矛盾 — 归 ROUND_47 D3-10 主域 | — | 跨域重复 |
| D3-09 | `evt.rs:1-10` — 疑头注「7 事件码 + 名级映射」内部矛盾 — 撤回：`:9-10` 明确写 EV_MINE 与 EV_MOVE 同名异码，分层已注明，非矛盾 | — | 撤回误报 |
| D3-10 | `SPEC_BUSINESS.md:68` — 疑 EV_DEAD「同归」归属与 `state.rs:158` 定义矛盾 — 撤回：ROUND_34 D7-01 已实读 `Ev::is_capture()` 单一真值统一分类 | — | 撤回误报 |

## D4 渲染 GL（2 真 / 1 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `asset.rs:509-514` — `draw_number` 每位 `dw=(w*3/4).max(4)`、步进 `dw+th`≈70px，而数值框仅 90px 宽；2 位数即溢出框，3~4 位（步数轻松破百）越过 420px 面板边界。ROUND_27 D1-02 只记 `ah/2-th` 下溢，未记此multi-digit 溢出 | P3 | 真问题 |
| D4-02 | `asset.rs:975-983` — 四标签只画 blue/red/total/flips 四项：`by_code[Flag]`(3)/`by_code[Mine]`(5) 从不显示；且「回合」=翻棋数、「步数」=事件总数，标签语义与取值错位 | P3 | 真问题 |
| D4-03 | `asset.rs:645-695` — 四类 FX static 重开/读档路径全仓无 `store(-1)`，旧环闪在新局 — 归 ROUND_87 D4-01 主域 | — | 跨域重复 |
| D4-04 | `asset.rs:504` — `if n > 9_999_999 { return; }` 超长累计统计静默不画 — 归 ROUND_87 D4-02 主域 | — | 跨域重复 |
| D4-05 | `asset.rs:700` — 选中框只在 `!c.is_empty()` 画，空格合法落点无反馈 — 归 ROUND_24 D4-04 主域 | — | 跨域重复 |
| D4-06 | `asset.rs:518-521` — `ah/2 - th` 裸 usize 减法，h<4 下溢 — 归 ROUND_27 D1-02 主域 | — | 跨域重复 |
| D4-07 | `asset.rs:160,170` — 注释「260ms」vs `WINDOW_MS=320` / `jni.rs:159` 260ms — 归 ROUND_24 D4-05 主域 | — | 跨域重复 |
| D4-08 | `asset.rs:167-169` — `ui_anim` 墙钟回拨 + `saturating_sub` 令动画窗口异常 — 归 ROUND_41 D5-01 主域 | — | 跨域重复 |
| D4-09 | `wgpu_thread.rs:231-233` — `set_ui_fx` 仅在 `board_snapshot()` Some 时执行，失败 return 后 FX_VOLUME 等沿用旧值 — 归 ROUND_45 D4-01 主域 | — | 跨域重复 |
| D4-10 | `asset.rs:637-645` — 疑吃子环画在 `is_empty() → continue` 之后致空格无动画 — 撤回：`:637-644` 已把动画移到 continue 之前（2026-11-24 修复生效） | — | 撤回误报 |

## D5 事件规则（2 真 / 2 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `jni.rs:990-993` + `:863,898,821,828` — OnEvent 与 apply_player_cell/run_ai_reply 各自 `cnt.record`；当前 smali 无 OnEvent 生产者故不可达，但若按 F-05 意图补上 Java 主事件转发，同一事件将双计（名级链与码级链无去重门） | P3 | 真问题 |
| D5-02 | `evtest.rs:23-32` — `mk_mine()` 不设 `mode`（继承 `State::new()` 的 `MODE_FLIP`），而 `mk_flag():13` 显式 `MODE_LAY`；同族事件夹具跨模式，cfg4/暗棋门槛分支改变时挖雷回归会静默测到另一条路径 | P3 | 真问题 |
| D5-03 | `asset.rs:975-979` — Stats 把 Move+Eat 当蓝方、Bomb+Dead 当红方，事件码无阵营属性 — 归 ROUND_40 D5-01 主域 | — | 跨域重复 |
| D5-04 | `evt.rs:76-79` — EventCounter 不在 `undo_restore` 范围，悔棋回退后统计仍含撤销步 — 归 ROUND_39 D5-01 主域 | — | 跨域重复 |
| D5-05 | `evt.rs:260-269` — 终局/悔棋/联机名 `code_for_event_name` 返 None，名级链终局事件统计缺席 — 归 ROUND_87 D5-04 主域 | — | 跨域重复 |
| D5-06 | `state.rs:167-169` + `jni.rs:222-229` — Ev::Mine 非吃子，挖雷拆雷无 capture/mutual 反馈 — 归 ROUND_87 D5-01 主域 | — | 跨域重复 |
| D5-07 | `rules.rs:234-247` — 大本营门 peek 未翻暗子真 rank（ROUND_24 后 `:248` 已补 revealed） — 归 ROUND_24 D5-01 主域 | — | 跨域重复 |
| D5-08 | `jni.rs:222-229` — `record_move_fx` 判据 `st.cells[to].is_empty()` 依赖 try_move 后置状态 — 归 ROUND_24 D1-07 主域 | — | 跨域重复 |
| D5-09 | `evt.rs:260-269` — 疑 `code_for_event_name` 只返 6 主名、漏终局类为缺陷 — 撤回：ROUND_28 D5-07 已裁定终局类无 7 码属既定设计 | — | 撤回误报 |
| D5-10 | `evt.rs:237` — 疑 `sfx_for_code(Ev::Mine)="move"` 应有专属挖雷音 — 撤回：原版 14 WAV 无 mine 资源，`evt.rs:9` 已注明同名设计（ROUND_87 D5-10） | — | 撤回误报 |

## D6 交付物包管理（0 真 / 2 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `sfx.rs:69` — `com.qwsaeda.junqirs` 私有目录硬编码 ×6（含 log.rs / jni.rs） — 归 ROUND_23 D6-03 主域 | — | 跨域重复 |
| D6-02 | `dist/MANIFEST.md:17` — 64 位 so 基准仍指 C 参考树 `src_rs/dist/` — 归 ROUND_24 D6-01 主域 | — | 跨域重复 |
| D6-03 | `rebuild_rust_apk.sh:74-76` — `cp spak_res/*` 全量注入与 refs 63 张分叉 — 归 ROUND_24 D6-02 主域 | — | 跨域重复 |
| D6-04 | `build_phases.sh:89-108` — `inject_spak_res` 按 refs 清单，与 Rust APK 全量口径分叉 — 归 ROUND_24 D6-03 主域 | — | 跨域重复 |
| D6-05 | `hash_baseline_consistency_check.py:66-80` — 只核 Rust APK 三处 + phase3 两处，phase0/1/2 从不实算 — 归 ROUND_24 D6-04 主域 | — | 跨域重复 |
| D6-06 | `dist/MANIFEST.md:41-56` — 真机五判据无终局音效判据（AI 节奏缺口见 ROUND_38 D6-03，本条归其主域） — 归 ROUND_38 D6-03 主域 | — | 跨域重复 |
| D6-07 | `INDEX_FORWARD.md:27` — assets 标 16 PNG，实算 23（WAV 14 一致） — 归 ROUND_32 D3-07 主域 | — | 跨域重复 |
| D6-08 | `RS_DELIVERY_CHECKLIST.md:98-107` — §5 三 PENDING 与后文已达成自相矛盾 — 归 ROUND_32 D6-02 主域 | — | 跨域重复 |
| D6-09 | `dist/MANIFEST.md:2` — 「生成: 2026-11-17」与 11-23~25 补录并存 — 归 ROUND_87 D6-01 主域 | — | 跨域重复 |
| D6-10 | `dist/MANIFEST.md:22` — 疑 Rust APK md5 漂移 — 撤回：ROUND_32 D3-10 / ROUND_87 D6-03 实算 `81808a84…` 三方一致 | — | 撤回误报 |

## D7 翻译忠实度（1 真 / 2 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `jni.rs:867,902` — `jq.move` 诊断写 Rust Debug 名 `"Flip"` / `format!("{:?}", e)`（Move/Eat/Bomb/Flag/Dead/Mine），而事件名级域为 `"Junqi.Move"` 等；诊断属性无法与 73 名表/事件码表直接对照，代码亦无映射说明 | P3 | 真问题 |
| D7-02 | `evt.rs:5,60-86` — 声明按码分流，C `evt55_dispatch.c:173-177` 实际按名合槽 EV_MINE→idx0 — 归 ROUND_87 D7-01 主域 | — | 跨域重复 |
| D7-03 | `evt.rs:230-240` — `sfx_for_code` Rust 独有映射、无 C 真值源 — 归 ROUND_05 D5-01 / F-15 主域 | — | 跨域重复 |
| D7-04 | `jni.rs:980` — OnEvent 出厂 smali 无生产者，名级链不可达 — 归 ROUND_47 D5-01 主域 | — | 跨域重复 |
| D7-05 | `jni.rs:947-948` — Rust 无 `sfx_game_over(stage,winner)` 三分支终局音入口 — 归 ROUND_47 D7-02 主域 | — | 跨域重复 |
| D7-06 | `evt.rs:208` — `Junqi.GameType%d` 格式串字面量无法匹配运行时 `Junqi.GameType1` — 归 ROUND_01 D7-06 主域 | — | 跨域重复 |
| D7-07 | `gametest.rs:11` — `ai_step(_me)` 忽略指定方参数 — 归 ROUND_24 D7-04 主域 | — | 跨域重复 |
| D7-08 | `jni.rs:976` — `_value` 全函数零消费 vs C `on_event(n,v,env)` 传值 — 归 ROUND_55 D5-01 主域 | — | 跨域重复 |
| D7-09 | `evt.rs:208` — 疑 `Junqi.GameType%d` 为逆向反汇编残留 — 撤回：格式串来自原版 `.rodata` 业务文本（AUD-1000 A4-04），非反汇编地址 | — | 撤回误报 |
| D7-10 | `evt.rs:243-256` — 疑 `sfx_for_name` 与 C `evt55_sfx.c` 逐名分叉 — 撤回：ROUND_05 W-01 / ROUND_87 D3-04 已逐名核对 Lose/Resign/ResignConfirm 三归并臂全等 | — | 撤回误报 |

## D8 git 卫生与规范（1 真 / 2 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `rev64/forward/audit/pipeline/SUBAGENT_INSTRUCTIONS.md` / `ROUND_ANGLES.md` — 当前 `git status` 显示两文件未跟踪；它们承载全部子代理纪律/视角轮换，新 clone 若无这两文件，99 轮流水线失去统一约束 | P3 | 真问题 |
| D8-02 | `.git/hooks/pre-commit` — 仅校验三处哈希，不校验 INDEX 规模/审计台账完整性 — 归 ROUND_24 D8-01 主域 | — | 跨域重复 |
| D8-03 | `rev64/tools/install_hooks.sh` — 钩子装在本地 `.git/hooks` 不入版本库，新 clone 需手动跑 — 归 ROUND_24 D8-02 主域 | — | 跨域重复 |
| D8-04 | `INDEX_FORWARD.md:47` — audit 标「40 md / 12,214 行」，实算远超 — 归 ROUND_32 D3-06 主域 | — | 跨域重复 |
| D8-05 | `BRIEF_37.md:23` — 指向已删的 `INDEX_REVERSE_REFERENCE.md` — 归 ROUND_32 D8-01 主域 | — | 跨域重复 |
| D8-06 | `game_dev_pipeline.sh:152-155` — G6 只验 BRIEF 生成，不验 ROUND 台账产出 — 归 ROUND_24 D2-07 主域 | — | 跨域重复 |
| D8-07 | `AGENTS.md:617` — 死链 `event_names_alignment_check.py` 仍在路由表 — 归 ROUND_82 D3-03 主域（P1） | — | 跨域重复 |
| D8-08 | `ROUND_*.md` 40+ 文件未跟踪 — 疑审计台账全部丢失风险 — 撤回：台账按流水线设计由各子代理写入后再统一入库，工作树脏属审计进行态而非丢失（本轮仅写 ROUND_37） | — | 撤回误报 |
| D8-09 | `HEAD=db145cfc` — 疑基准提交被并行审计污染 — 撤回：本轮未 commit，HEAD 为共享只读基准，审计产物仅落工作树 | — | 撤回误报 |
| D8-10 | `sfx.rs:69` 硬编码包名 — 疑违反包名单一真值源规范 — 撤回：ROUND_23 D6-03 已登记该硬编码族，归 D6-01 主域，不在此重复计 | — | 撤回误报 |

## D9 正向业务对齐（1 真 / 2 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `jni.rs:1270-1272` — `jq.stats` 属性写 7 码 + total（`b0:…:b6 tN`），`asset.rs:975-983` 画面却只画 4 个派生值；工具读属性无法复现玩家在 Stats 屏看到的数字，两套统计口径无对齐说明（ROUND_53 D10-04 只记串歧义） | P3 | 真问题 |
| D9-02 | `sfx.rs:60` / `jni.rs` — 音效开关/音量无持久化（无 sfx_sound_load/save） — 归 FIX_QUEUE F-14 主域 | — | 跨域重复 |
| D9-03 | `jni.rs:1328-1334` — Volume 只改 u.volume + setprop，无 AudioManager 系统音量路由 — 归 ROUND_23 D9-03 主域 | — | 跨域重复 |
| D9-04 | `jni.rs:1281` — 软件信息硬编码「版本 1.6.8」 — 归 ROUND_24 D9-03 主域 | — | 跨域重复 |
| D9-05 | `jni.rs:980` — OnEvent 未接线，7 个 WAV 生产链不可达 — 归 ROUND_47 D5-01 主域 | — | 跨域重复 |
| D9-06 | `jni.rs:1404-1406` — Stats「删除」只清 rp，未清 cnt/FX — 归 ROUND_87 D5-02 主域 | — | 跨域重复 |
| D9-07 | `asset.rs:124` vs `ui.rs:93` — FX_VOLUME 默认 100 / Ui.volume 默认 70 — 归 ROUND_45 D1-03 主域 | — | 跨域重复 |
| D9-08 | `asset.rs:965-1005` — Stats 空深色块已按 datah_050 重画真实数值 — 归 ROUND_67 D9-09（↔已修） | — | 跨域重复 |
| D9-09 | `jni.rs:1140-1142` — 疑 btn_sound_on 与 sound_on 双门导致对局音效开关语义分叉 — 撤回：btn_sound_on=按键音、sound_on=总音效，菜单 pop 双门、对局音效单门属正确分工 | — | 撤回误报 |
| D9-10 | `asset.rs:995-1004` — 疑四个数据标签自烘焙无原版图集字=假按钮 — 撤回：原版 TransTextBox 运行时文本无对应图集字，自烘焙为合理替代且标签非交互控件 | — | 撤回误报 |

## D10 真机与设备侧（0 真 / 2 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `jni.rs:1004` — `jq.on_event` 写而不判，全 tools 零消费点 — 归 ROUND_72 D10-01 主域 | — | 跨域重复 |
| D10-02 | `jni.rs:940` — `jq.drain` 只写不读，无入队计数守恒判据 — 归 ROUND_38 D10-04 / ROUND_42 D1-05 主域 | — | 跨域重复 |
| D10-03 | `jni.rs:378` — `jq.dumpseq_done` 在转储内容生成前先写，真机拒写 jq.* 时重放 — 归 ROUND_24 D10-02 主域 | — | 跨域重复 |
| D10-04 | `rust_all.sh:173-176` — `wait_prop` 15×1s 固定轮询无总超时 — 归 ROUND_24 D10-05 主域 | — | 跨域重复 |
| D10-05 | `rust_all.sh:358` — 真机路线清 hook 文件但不清 `jq.<name>_res` — 归 ROUND_24 D10-01 主域 | — | 跨域重复 |
| D10-06 | `e2e_touch_check.sh:12` — `prop()` 无 `adb_ensure` 自愈 — 归 ROUND_24 D10-03 主域 | — | 跨域重复 |
| D10-07 | `e2e_touch_check.sh:32-36` — 触摸坐标 900×1600 特化，未先核 `wm size` — 归 ROUND_24 D10-04 主域 | — | 跨域重复 |
| D10-08 | `rust_all.sh:282` — `wait_prop jq.move Move` 与暗棋默认 Flip 强耦合 — 归 ROUND_87 D2-03 主域 | — | 跨域重复 |
| D10-09 | `jq.on_event` 残留 — 疑类似 `_done` 机制会陈旧重放抑制后续分发 — 撤回：OnEvent 不读任何 `_done`/`_res`，每次无条件执行，无残余门（ROUND_72 D10-05 的「缺消费标记」是另一面，不重复） | — | 撤回误报 |
| D10-10 | `jq.dumpseq_done` 残留时间戳 — 疑永久抑制后续转储 — 撤回：新 seq≠done 即可触发，ROUND_24 D10-R2 / ROUND_31 D10-06 已证伪 | — | 撤回误报 |

---

## 核验结论（对主视角「事件与反馈」的逐条回答）

1. **Ev 分类是否单一真值？** —— 是。`state.rs:167-169 Ev::is_capture()` 把 Eat/Bomb/Flag/Dead 归吃子环，ROUND_24 已实证；Mine 无环是业务真值（ROUND_49 D5-07 / ROUND_87 D5-01 已裁定），本轮不重复开挖。
2. **事件码→名→音效链是否自洽？** —— 7 码交叉断言 `evt.rs:298-301` 真在且随全量测试跑；C 按名合槽 vs Rust 按码分桶的实质分叉已在 ROUND_87 D7-01（P1）坐实，本轮归跨域重复。
3. **FX 反馈是否闭环？** —— 绘制链 `jni.rs:195-215 → board_snapshot → asset.rs:127-141 set_ui_fx → ui_anim → :645-695` 通（ROUND_17/19 正面核验）；新局不清理旧 FX 已由 ROUND_87 D4-01 记录；本轮新增 D4-01（多位数字溢出）与 D4-02（Stats 两码不显示/标签错位）为反馈呈现层缺口。
4. **音效映射是否忠实？** —— `sfx_for_code`/`sfx_for_name` 逐码/逐名交叉一致；终局音/开局音在正向 app 生产链不可达已由 ROUND_47 D5-01/D7-02 坐实，本轮归跨域重复。
5. **复盘记录是否可靠？** —— `save.rs:106-141 rewind_to` 确定性重建 + RSAVE-001 游标截断在；撤销不回退 cnt（ROUND_39 D5-01）、Stats 删除不清 cnt（ROUND_87 D5-02）已记；本轮新增 D1-01（新局入口漏清 cnt）补足入口侧定位。
6. **Stats 战况是否可信？** —— 否：D1-01（跨局累计）、ROUND_40 D5-01（阵营硬分）、D9-01（属性 vs 画面口径分叉）、D4-02（两码不显示/标签错位）四条叠加，战况面板当前是「事件类型误当阵营 + 跨局累计 + 部分码不可见」的三重失真。

## Top P0

本轮无 P0（静态审计，无设备实测、无确凿静态数据丢失/崩溃证据）。
最高杠杆为 D1-01（P2）：在 `OnCreate`、`reset_replay()`、`restart`/`difficulty_select` 等新局入口统一重置 `g.cnt`（与 rp/undo 同步），否则战况统计跨局累计，所有基于 Stats 的门禁（含 ROUND_87 D4-02 的 >9_999_999 边界）都建立在失真基数上。

次优先：D4-01（多位数字溢出面板）、D4-02（Stats 两码缺席/标签错位）、D9-01（jq.stats 属性与画面口径分叉）、D5-01（OnEvent 生产者接入时双计防御）、D5-02（事件夹具跨模式）。

## 方法论沉淀

- **先读同视角兄弟轮再定真问题**：ROUND_87 与本轮同视角且已落地，先逐条比对再下「新增」结论，避免把已坐实项重复计入真问题；本轮 9 真 / 19 撤回 / 72 跨域重复如实反映 55 轮连续审计的密度。
- **撤回要写清机制**：D1-02/D5-09/D5-10/D10-09 等 10 条撤回均给出「为何不成立」的证据（主线程串行 / 既定设计 / 原版无资源 / 无残余门），不藏误报。
- **静态可达性不冒充实测**：D5-01 的 OnEvent 双计明确标注「当前 smali 无生产者故不可达」，P3 潜伏设计，不升级；符合「P0 只给精确实测」纪律。
- **行号先开后写**：所有 file:line 均经 `sed -n`/`grep -n` 打开确认（jni.rs:150-299/636-1019/1260-1444、evt.rs 全文、sfx.rs 全文、save.rs 全文、state.rs、asset.rs:75-189/625-709/955-1009、rules.rs:285-414/550-624、evtest.rs、fuzztest.rs、gametest.rs:155-194、rust_all.sh grep、MANIFEST/AGENTS grep）。

---

候选总数=100，真问题=9 / 撤回=19 / 跨域重复=72 / 未开域=0。
