# 对抗审计 ROUND 04 — 正向 Rust 源码 / 正向工具 / 正向文档

> 审计对象：`rev64/forward/src_rs_rust/`（com.qwsaeda.junqirs）+ `rev64/tools/` 正向工具 + `rev64/forward/docs_rs/` 文档。C 源码 `src_rs/` 与逆向资料仅作事实源参照。独立视角，不偏向开发方。
> 纪律：AUDIT_CHECKLIST.md E（不硬凑 / 可复现定位 / 撤回计入 / 跨域重复归主域 / P0 只给精确实测 / 不重复已知 RRULE 分叉）。
> 日期：2026-11-23。方法：全量通读 26 个 .rs（8101 行）+ C rules.c/gametest 对照 + **打开当前文件核实行号** + 消费点 grep 实证 + `cargo test`（基线全绿 41+8+1 测试）+ 工具脚本逐行。
> 本轮重点（任务书）：**规则引擎正确性边界 / 存档复盘 round-trip / JNI 生命周期 / 多线程竞态 / 屏态×触摸×绘制交叉 / 正向纯度**。
> 并发声明：审计起止 `git status` 干净（HEAD `89f02495`），无 W 类中间态。

---

## 一、域划分表

| 域 | 覆盖对象 | 列出候选 | 真问题(NEW) | 真问题(持续↔前轮) | 跨域重复 | 撤回误报/已知分叉(不计数) | 未开域 |
|---|---|---|---|---|---|---|---|
| D1 代码质量 | 全 .rs / 状态模型 / 死代码 | 12 | 4 | 7 | 1 | 1 | 否 |
| D2 工具链门禁 | rust_all.sh / audit_pipeline / *_check.py | 10 | 3 | 6 | 1 | 1 | 否 |
| D3 文档一致性 | 代码自述 / 注释 / docs_rs | 10 | 4 | 6 | 0 | 0 | 否 |
| D4 渲染 GL | wgpu_thread / gpu / asset / coord | 8 | 1 | 6 | 1 | 0 | 否 |
| D5 事件规则正确性 | rules.rs / ai.rs / gametest.rs | 14 | 5 | 6 | 2 | 4(RRULE已知) | 否 |
| D6 交付物包管理 | so 对账 / 路径 / 产物 | 7 | 1 | 5 | 1 | 0 | 否 |
| D7 翻译忠实度 | 正向 vs C rules.c 语义 | 8 | 2 | 4 | 1 | 1 | 否 |
| D8 git 卫生 | 状态 / 台账 / 索引 | 4 | 0 | 3 | 1 | 0 | 否（候选偏少如实标注）|
| D9 正向业务对齐 | ui/jni 屏态×触摸×绘制 | 14 | 3 | 9 | 2 | 0 | 否 |
| D10 真机与设备侧 | 属性判据 / tap / 崩溃签名 | 8 | 2 | 5 | 1 | 0 | 否 |
| **合计** | | **95** | **25** | **57** | **11** | **7**(单列) | **0** |

> **四类计数口径**：**真问题 82**（NEW 25 + 持续↔前轮 57，均 file:line + ≤60 字证据，按纪律 P1+ 标"待人工核定"，本轮静态审计无设备实测不造 P0）/ **跨域重复 11**（主域标注，不重复计入真问题）/ **撤回误报与已知分叉 7**（单列，不计入 95）/ **未开域 0**。
> **本轮目标 100 候选，实列 95**；D8 候选偏少（4 条）如实标注，**未编造凑数**。
> **FIX_QUEUE 6 项 + 前 3 轮 8 项即时修**（见 FIX_QUEUE.md）本轮**不重复计为真问题**，仅在 §五归档引用（↔FIX_QUEUE / ↔已修）。

---

## 二、逐域候选清单

### D1 代码质量（12 条：4 NEW + 7 持续 + 1 重复）

| 编号 | 域 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|---|
| D1-01 | D1 | NEW | P2 | `src/save.rs:21-36,43-53,111-121` — **Replay 不快照 cfg**；rewind_to 还原 cells/turn/mode/winner/mse/tm/pl/mc/stage 但无 cfg → 对局中改规则开关后复盘用当前 cfg 重放，可能失败/状态漂移。`Replay` 结构体无 cfg 字段；rewind_to 列表止于 stage |
| D1-02 | D1 | NEW | P3 | `src/save.rs:510-511` — deserialize_state 对 `moves_since_eat/total_moves` 用 `p(i)?` 无下界钳；validate_state 只钳 pieces_left/mines_cleared(208-215) → 脏档负值入引擎，70/1000 和棋永触发不了。`moves_since_eat: p(4)?, total_moves: p(5)?` |
| D1-03 | D1 | NEW | P3 | `src/save.rs:506` — cfg[0..4] 经 pu8 接受 0..255，但引擎只判 `cfg[i]==1`；值 2..255 静默当"关"，check_enums 只校验 mode>1 → 域校验不完整。`let cfg: [u8;5] = [pu8(11)?, ...]` |
| D1-04 | D1 | NEW | P3 | `src/sfx.rs:56` + `jni.rs:17-19,311-314` — `play(...,_context)` 完全忽略 context，但 OnCreate 仍为其建 G_ACTIVITY global ref（注释称 getAssets 需要），实为死引用 + 陈旧注释。`pub fn play(env, _context: &JObject, ...)` |
| D1-05 | D1 | 持续 | P2 | `src/jni.rs:524-525,534` — ×1.25 造 900 系再 ×0.8 还原的数学 no-op（↔ROUND_01/02/03 D1-01）。`let x=bx720*1.25; ... (x*0.8,y*0.8)` |
| D1-06 | D1 | 持续 | P2 | `src/state.rs:164` — `pieces_left` 自承"无增量递减"，开局 [25,25] 后不更新（↔ROUND_01 D1-04）。`无增量递减——对齐 C 已删 refresh 口径` |
| D1-07 | D1 | 持续 | P2 | `src/ai.rs:10-18` vs `state.rs:144-152` — 两套 rank 归一化（rank_norm vs rank_of），脏蓝 rank 处理不同（↔ROUND_01 D1-05）。`else if v>12 { v-0xc }` |
| D1-08 | D1 | 持续 | P3 | `src/save.rs:532` — `validate_state(&mut st);` 返回值丢弃；净化实际在前置循环做但契约不自明（↔ROUND_01 D1-10）。`validate_state(&mut st); Some(st)` |
| D1-09 | D1 | 持续 | P3 | `src/log.rs:127-128` — 连续两行重复 `#[cfg(target_os = "android")]`（↔ROUND_01/02/03 D1-09）。 |
| D1-10 | D1 | 持续 | P2 | `src/log.rs:70` — setprop 每次 `File::create` 覆盖写，渲染线程每帧/每触屏磁盘 I/O（↔ROUND_03 D1-16）。`File::create("/data/user/0/.../jq_native_probe")` |
| D1-11 | D1 | 持续 | P3 | `src/log.rs:121-123` + `wgpu_thread.rs` — `window_release` 定义/re-export 零调用，ANativeWindow 强引用跨 Activity 泄漏（↔ROUND_02 D1-12）。 |
| D1-12 | D1 | 持续 | P3 | `src/state.rs:170,172` — `wgpu_init_done/wgpu_log_done` 只写不读死字段（↔ROUND_02 D1-11）。 |
| D1-13 | D1→D4 | 重复 | — | 归主域 D4-07（cached_size 首帧不刷新，本域不再计）。 |
| — | D1 | 撤回 | — | `Cargo.toml` 桌面/安卓双份 render_size 判定为结构性盲区（↔ROUND_02 D6-05），本轮不重复，见 D6-04。 |

### D2 工具链门禁（10 条：3 NEW + 6 持续 + 1 重复）

| 编号 | 域 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|---|
| D2-01 | D2 | NEW | P2 | `rev64/tools/rust_all.sh:111-114` — ui_offline_check 失败（RC≠0）只置 fail=1 仍继续跑 ui_color_check(:113)，后者读同一批陈旧 PNG → 级联假判据（干净环境生成失败时尤甚）。`[ $UO_RC -eq 0 ] && log PASS || { ...; fail=1; }` 后紧接 `UC=$(...ui_color_check.py)` |
| D2-02 | D2 | NEW | P2 | `rev64/tools/adversarial_audit_pipeline.sh:77-79` — `--verify` 只查"域/撤回/P0"三锚点，不校验候选数/四类计数/每行 file:line；含三词的空壳文件即 PASS（↔ROUND_02 D2-09 承诺增强未落地，本轮重新定位仍成立）。`for anchor in "域" "撤回" "P0"` |
| D2-03 | D2 | NEW | P3 | `rev64/tools/rust_all.sh:67` — clippy 输出 `>/dev/null 2>&1` 全丢弃，FAIL 时零诊断（↔ROUND_03 D2-09；本轮按纪律仍列持续）。`cargo clippy ... >/dev/null 2>&1` |
| D2-04 | D2 | 持续 | P2 | `rev64/tools/rust_all.sh:12` — `set -uo pipefail` 无 `-e`，靠数十处手工 `$?`，新增调用漏判即静默降级（↔ROUND_01 D2-05）。 |
| D2-05 | D2 | 持续 | P2 | `rev64/tools/rust_all.sh:74` — 14 符号判据只 `grep -cE 'Java_com_qwsaeda_App_'` 行数，改名保前缀仍 PASS（↔ROUND_01 D2-04）。 |
| D2-06 | D2 | 持续 | P2 | `rev64/tools/real_device.sh:22` — `--dev` 后无值校验：`DEV=$2` 可置空，`adb -s ""` 静默跑错（↔ROUND_02 D2-13）。 |
| D2-07 | D2 | 持续 | P2 | `rev64/tools/real_device.sh:94` — FAIL 分支顶层 `return 1 2>/dev/null`（非函数内）吞错不终止（↔ROUND_02 D2-14）。 |
| D2-08 | D2 | 持续 | P3 | `rev64/tools/ui_color_check.py:40,48` — `failed=check_menu_icons()` 与配色失败共用计数器，统计失真（↔ROUND_01 D2-07）。 |
| D2-09 | D2 | 持续 | P3 | `rev64/tools/ui_offline_check.py:6` — 注释"[4c]"实为 [4d]（↔ROUND_01 D2-08）。 |
| D2-10 | D2→D10 | 重复 | — | 归主域 D10-01（真机属性判据路线冲突，本域仅登记）。 |
| — | D2 | 撤回 | — | `tap()`（rust_all.sh:30-43）疑"用 900×1600 基准 vs app 720×1280 必错位"：**撤回**——720×1.25=900 / 1280×1.25=1600，s'=s/1.25、900s'=720s、偏移相同，数学恒等；ROUND_03 模拟器复验 PASS。 |

### D3 文档一致性（10 条：4 NEW + 6 持续）

| 编号 | 域 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|---|
| D3-01 | D3 | NEW | P3 | `src/save.rs:24` — 注释"开局 turn（ui_first 红先手语义）"，但 `State::new` 蓝先手(state.rs:186)、所有布局 `turn=SIDE_BLUE` → 注释与事实相反（NEW）。`/// 开局 turn（ui_first 红先手语义）` |
| D3-02 | D3 | NEW | P3 | `src/evt.rs:5` — 声称"对齐 C junqi.h JQ_EVENT_NAMES[7]"但 evt.rs:131-224 另有 73 名表；7 码域/73 名域分层文档未一处讲清（NEW，↔ROUND_03 D7-06 部分）。`对齐 C evt55_dispatch.c ... JQ_EVENT_NAMES[7]` |
| D3-03 | D3 | NEW | P3 | `src/gametest.rs:59` — 注释"无 winner = 困毙未触发…统计为困毙"，但只有 stage=Over 才计数，而困毙必伴随 winner 已决 → 该分支实际只抓 guard 截断，注释误导（NEW）。`// 无 winner = 困毙未触发或 guard 截断（统计为困毙）` |
| D3-04 | D3 | NEW | P3 | `src/wgpu_thread.rs:201-204` — 修复注释称"只在从未写过状态时补一个 startup 标记"，但 :204 紧接仅 `sleep(400ms)`，无补写代码（↔ROUND_03 D3-09 本轮复核仍在）。`这里只在从未写过任何状态时补一个 startup 标记` |
| D3-05 | D3 | 持续 | P2 | `src/render/mod.rs:4-10` — 模块自述"仅 android 编译/真机 PENDING/lazy Option 骨架不执行 wgpu"与 gpu.rs 完整 render pass 每帧执行相反（↔ROUND_02/03 D3-02）。 |
| D3-06 | D3 | 持续 | P2 | `docs_rs/WGPU_RENDER_DESIGN.md:4,71-108` vs `:113-129` — 同文档头部 PENDING/146 与 §9/§10 达成/新 IP 并存（↔ROUND_03 D3-02）。 |
| D3-07 | D3 | 持续 | P2 | `docs_rs/RS_DELIVERY_CHECKLIST.md:6,42` — "13 模块/2914 行/82 测试"全面过期（实测 26 .rs/8101 行）（↔ROUND_02/03 D3-04）。 |
| D3-08 | D3 | 持续 | P3 | `src/lib.rs:11-12` — "渲染/JNI 壳后续阶段再接"，实已实现编译（↔ROUND_01/02/03 D3-06）。 |
| D3-09 | D3 | 持续 | P3 | `src/asset.rs:52,363` — "当前 450×800"注释与真 surface 脱节（↔ROUND_03 D3-07）。 |
| D3-10 | D3 | 持续 | P3 | `src/ui.rs:4` + `jni.rs:937` — 8/9 屏态计数与 `Screen` 10 变体不符（↔ROUND_03 D3-08）。 |

### D4 渲染 GL（8 条：1 NEW + 6 持续 + 1 重复）

| 编号 | 域 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|---|
| D4-01 | D4 | NEW | P2 | `src/wgpu_thread.rs:36` — `RUNNING.swap(true)` 在 :41 `spawn` **之前**；若 spawn panic/失败，RUNNING 卡 true → 后续所有 start() 在 :36 直接 return，永久无渲染线程（NEW）。`if RUNNING.swap(true,...) { return; }` 先于 `std::thread::spawn` |
| D4-02 | D4 | 持续 | P1 | `src/asset.rs:308` vs `:312-331` — 菜单背景铺满 vs 按钮 letterbox 两套几何，非 9:16 屏错位（↔FIX_QUEUE F-02 / ROUND_01-03 D4-01；本域主记，不重复计 FIX_QUEUE）。 |
| D4-03 | D4 | 持续 | P2 | `src/asset.rs:290-302,580-587` — text_rows 左上角语义 vs C 中心语义，Stats 标题 +110px/标签 +50px（↔FIX_QUEUE F-01）。 |
| D4-04 | D4 | 持续 | P2 | `src/render/gpu.rs:159` — `/data/local/tmp/jq_wgpu_surface` 文件开关决定生产路径，测试残留改变行为（↔ROUND_01-03 D4-04）。 |
| D4-05 | D4 | 持续 | P2 | `src/render/gpu.rs:514` — `tex_sizes.get(&q.tex)?` 任一纹理缺预热整帧丢弃（↔ROUND_03 D4-05）。 |
| D4-06 | D4 | 持续 | P2 | `src/render/gpu.rs:269-270` — surface 模式存 win 无 `impl Drop` 释放（↔ROUND_02/03 D4-06）。 |
| D4-07 | D4 | 持续 | P2 | `src/wgpu_thread.rs:128-148` — `cached_size` 首帧后永不刷新，旋屏/surface 重建仍用旧值（↔ROUND_02 D1-17）。`let (rw,rh)= if let Some(s)=cached_size { s } else {...}` |
| D4-08 | D4←D1 | 重复 | — | 接收 D1-13 说明，本域记 cached_size 主域项（D4-07），不再另计。 |

### D5 事件规则正确性（14 条：5 NEW + 6 持续 + 2 重复 + 4 已知分叉单列）

> **本轮核心域**。对照 C `rules.c` 逐段核对方块结算/翻棋/困毙/AI 评分。

| 编号 | 域 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|---|
| D5-01 | D5 | NEW | **P1** | `src/gametest.rs:33,128` + `jni.rs:287-288,261-269` — **"60 局完整对局"自测/设备钩子跑的是明棋**：`make_default_layout()`(cfg[4]=0)，而发货默认暗棋 `make_flip_layout()`+cfg=[1,1,1,1,1] → "设备 60 局 PASS" 不覆盖用户实际玩的暗棋翻子→AI 应着→困毙链（恰是曾致"玩不了"的路径）。`let mut st = make_default_layout();` / `st.cfg=[1,1,1,1,0]` |
| D5-02 | D5 | NEW | P2 | `src/gametest.rs:54-64` — `stalemates` 计数分支恒为 0：困毙必置 winner=对方(on_stalemate)，`Winner::None` 只在 guard=5000 截断(stage=Play)时出现却因 `stage==Over` 守卫不计 → 统计维度虚设，"困毙覆盖"是假象。`Winner::None => if stage==Over { stalemates+=1 }` |
| D5-03 | D5 | NEW | P2 | `src/gametest.rs:11-23` — `ai_step(_me, ...)` 的 `_me` 形参全函数不用，ai_pick 读 `st.turn`；60 局双 AI 自测并无"指定方走子"能力，未来按方驱动会失效。`fn ai_step(st, _me: Side, level)` |
| D5-04 | D5 | NEW | P3 | `src/ai.rs:56` — `let r = i32::from(rank_of(c))` 仅用于 :57 旗/雷源过滤，ai_score 内部又 rank_norm 一次；冗余计算且口径依赖两处 normalization 同步（接 D1-07）。`let r=i32::from(rank_of(c)); if r==FLAG...` |
| D5-05 | D5 | NEW | P3 | `src/ai.rs:121-127` — RRULE-007 自承空移兜底"正常路径不可达"的死分支保留；ai_score 恒≥1 时 bf=Some⇒bs≥1⇒L92/L97 必 return，属不可达防御码（诚实标注，非缺陷但占判据盲）。`// 此分支正常路径不可达` |
| D5-06 | D5 | 持续 | P1 | `src/evt.rs:131-224` + `jni.rs:448-464,964-982` — 73 名表 + sfx_for_name 仅 fuzztest 自测消费，OnEvent 等 4 导出空实现（↔FIX_QUEUE F-05）。 |
| D5-07 | D5 | 持续 | P2 | `src/jni.rs:261-269` — 60 局判据消费同一自测函数输出（同源自证，↔ROUND_02 D5-07；与本域 D5-01 的明棋/暗棋缺口叠加）。 |
| D5-08 | D5 | 持续 | P2 | `src/rules.rs:517-542` — side_has_normal 对 0xFF 无条件 true、不查 rank；困毙扫描显式排雷，仅剩未翻雷/旗时两函数结论相反（↔ROUND_02 D5-05）。 |
| D5-09 | D5 | 持续 | P2 | `src/rules.rs:424` vs `:471-481` — can_flip 要求 MODE_FLIP，side_stalemated 可翻扫描不看 mode；明棋残留未翻子判定不一致（↔ROUND_02 D5-06 / RRULE-003）。 |
| D5-10 | D5 | 持续 | P2 | `src/rules.rs:234,358` — `mines_cleared[me as usize]` 依赖 Side 枚举判别值 0/1 作下标（无 repr），隐式 ABI 假设（↔ROUND_01 D5-02）。 |
| D5-11 | D5 | 持续 | P3 | `src/evt.rs:14-22,228-236` — EV_MINE(5) 名级 = EV_MOVE 同名，sfx 靠码分流；按名分发会静默错音（↔ROUND_02 D5-08）。 |
| D5-12 | D5←D1 | 重复 | — | 归主域 D1-07（rank_norm vs rank_of）。 |
| D5-13 | D5←D3 | 重复 | — | 归主域 D3-03（gametest 困毙统计注释误导）。 |
| D5-14 | D5 | 持续 | P3 | `src/save.rs:122-130` — rewind 注释自相矛盾（一处删强制全翻开、一处仍写"明棋已全翻开→flip 失败既定边界"）（↔ROUND_01 D5-09）。 |
| — | D5 | 已知分叉(不计数) | — | `rules.rs:324-328` 炸弹撞旗无 SIDE_VALID(dst_side) 守卫 vs C rules.c:731 有 —— **RRULE-001 已知裁定分叉**，按纪律不重复计为真问题。 |
| — | D5 | 已知分叉(不计数) | — | `rules.rs:471-481` 困毙"仅排地雷" vs 旧文档"排旗+雷" —— **F1 裁定/ROUND_03 D3-03 已修文档**，不重复。 |
| — | D5 | 已知分叉(不计数) | — | `rules.rs:424-426` can_flip MODE_FLIP 门 vs C jq_can_flip 无 mode 门 —— **RRULE-003 已知分叉**，不重复。 |
| — | D5 | 已知分叉(不计数) | — | `rules.rs:97` BFS `queue.len()<64` 容量上限 —— 与 C `tail<64` 等价（ROUND_02 W-02 已撤回），非缺陷。 |

### D6 交付物包管理（7 条：1 NEW + 5 持续 + 1 重复）

| 编号 | 域 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|---|
| D6-01 | D6 | NEW | P3 | `rev64/forward/src_rs_rust/target/` — 构建产物落盘靠 .gitignore 排除；审计需主动排除避免误扫（本轮实证 target/ 含 rlib/so/指纹/测试二进制）。 |
| D6-02 | D6 | 持续 | P2 | `rev64/tools/rust_all.sh:161` — so 对账基准取 dist/phase_rs_rust.apk 内 so 而非源码编译产物（↔ROUND_01-03 D6-01）。`LH=$(unzip -p "$WS/dist/phase_rs_rust.apk" ...)` |
| D6-03 | D6 | 持续 | P2 | `jni.rs:201,216,396` + `log.rs:70,77` + `sfx.rs:59` — 硬编码 `/data/user/0/com.qwsaeda.junqirs/...` 路径 ×6（↔ROUND_02 D6-02）。 |
| D6-04 | D6 | 持续 | P3 | `Cargo.toml:16-20` — wgpu/jni 仅 android target，桌面 cargo test 不链接 JNI；14 导出靠 nm 判据无测试覆盖（↔ROUND_03 D6-06）。 |
| D6-05 | D6 | 持续 | P3 | `rev64/tools/device.env:10` vs `real_device.sh:18` — PKG_FORWARD 与硬编码 PKG 双份（↔ROUND_02 D6-06）。 |
| D6-06 | D6 | 持续 | P3 | `jni.rs:1003` — 桌面 render_size stub 返回 (900,1600) 安卓真值靠 surfaceFrame；静态门禁与运行值口径分离（↔ROUND_01 D6-07）。 |
| D6-07 | D6←D10 | 重复 | — | 归主域 D10-01（设备地址/属性判据冲突）。 |

### D7 翻译忠实度（8 条：2 NEW + 4 持续 + 1 重复 + 1 已知）

| 编号 | 域 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|---|
| D7-01 | D7 | NEW | P2 | `src/gametest.rs:109-125` + `src/ui.rs:204-207` — **30 字节默认布局在 3 处硬编码**（gametest 暗棋 lay / gametest 明棋 lay / ui restart layout），字节完全相同却无单一真值源；改一处布局另两处漂移（NEW，正向纯度）。`let lay:[u8;30]=[3,7,6,5,...]` ×3 |
| D7-02 | D7 | NEW | P2 | `src/gametest.rs:128` vs `jni.rs:288` — 明棋自测 cfg=[1,1,1,1,0]、发货 cfg=[1,1,1,1,1]；行为对齐判据与发货规则开关不一致（接 D5-01，翻译忠实度域记配置漂移）。`st.cfg=[1,1,1,1,0]` |
| D7-03 | D7 | 持续 | P2 | `src/asset.rs:8-23` — MENU_TEXT_* 从 C 手抄，C 侧另有一份无自动核对（↔ROUND_02 D7-02）。 |
| D7-04 | D7 | 持续 | P2 | `src/render/coord.rs:6-11` — 自称对齐 C view_to_base，但 C 最终铺满 vs Rust letterbox（↔ROUND_03 D7-03，待人工核定是否刻意）。 |
| D7-05 | D7 | 持续 | P3 | `src/state.rs:18` — Rank::TOP 与 RANK_FLAG 同值别名(12)（↔ROUND_02 D7-05）。 |
| D7-06 | D7 | 持续 | P3 | `src/evt.rs:206` — "Junqi.GameType%d" 格式串与 7 码/73 名域命名易混（↔ROUND_03 D7-06）。 |
| D7-07 | D7←D4 | 重复 | — | 归主域 D7-04（letterbox vs C 铺满，本域不再计）。 |
| — | D7 | 已知 | — | `rules.rs` 炸弹撞旗/困毙排雷等已按 32 位反汇编对齐（F1/RRULE），属忠实修正，不重复列缺陷。 |

### D8 git 卫生与规范（4 条：0 NEW + 3 持续 + 1 重复）— 候选偏少如实标注

| 编号 | 域 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|---|
| D8-01 | D8 | 持续 | P3 | `git log 89f02495` — ROUND_03 提交 message 自述"上轮5项修复零回归"，但 FIX_QUEUE 6 项仍未修（状态口径"达成"与队列并存，需明确标注待修）（↔ROUND_03 D8-01 同类）。`核验坐实2条NEW即时修...上轮5项修复零回归确认` |
| D8-02 | D8 | 持续 | P3 | `rev64/forward/audit/pipeline/ROUND_01.md:249` — 父核验段 `CODE_STYLE 口径更新**` 双星号残缺（Markdown 未闭合）（↔ROUND_02/03 D8-02）。 |
| D8-03 | D8 | 持续 | P3 | `ROUND_02.md:25` vs `--status` — 台账自称 113 候选，status 正则实计 114（↔ROUND_03 D8-03）。 |
| D8-04 | D8←D3 | 重复 | — | 归主域 D3-06（文档 PENDING 口径漂移属规范单一真值源问题）。 |

### D9 正向业务对齐（14 条：3 NEW + 9 持续 + 2 重复）— 屏态×触摸×绘制三维交叉

| 编号 | 域 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|---|
| D9-01 | D9 | NEW | **P1** | `jni.rs:779-790` — Replay "返回对局"恢复 live_state 后**不重置 rp.cur**：若用户在复盘里回退过(cur=K<n)，返回后 rp.cur 仍 K；下次走子 push_undo 记 rp_cur=K（:883），悔棋时 truncate_to(K) 截断掉仍有效的 K..n 步 → replay 与棋盘失配（NEW，存档/复盘状态不一致）。`if let Some(live)=g.live_state.take(){ g.state=live; true }` 无 cur_set |
| D9-02 | D9 | NEW | P2 | `jni.rs:684` — IngameMenu 命中 `Some(i) => setprop("btn{i}")` 通配兜底吸收任意未来按钮索引（含 6 软件信息、8/9…）仅记录无动作，假按钮模式被泛化（NEW，接 F-04）。`Some(i) => { setprop(... &format!("btn{}",i)); }` |
| D9-03 | D9 | NEW | P3 | `jni.rs:803-808` vs `:253-257` — live_state 仅在 Stats→Replay(:804)/Game→Replay(:833) 保存；replayuitest 钩子(:253) 进 Replay 不存 → "返回对局"回退重放，丢非走子终局 stage/winner（NEW）。`jq.replayuitest` 分支只切 screen 未设 live_state |
| D9-04 | D9 | 持续 | P1 | `asset.rs:16-17,304-332` + `jni.rs:542-549` — 主菜单假按钮 4 个（↔FIX_QUEUE F-03）。 |
| D9-05 | D9 | 持续 | P1 | `jni.rs:684` — ☰ btn6 软件信息无业务分支（↔FIX_QUEUE F-04；D9-02 为其泛化视角）。 |
| D9-06 | D9 | 持续 | P2 | `jni.rs:829-840` — 终局隐形复盘命中区（↔ROUND_01-03 D9-03）。 |
| D9-07 | D9 | 持续 | P2 | `jni.rs:728-734` + `ui.rs:56` — Volume 状态假按钮（↔ROUND_02/03 D9-04）。 |
| D9-08 | D9 | 持续 | P2 | `asset.rs:564-569` — Stats Info 框画面无内容（↔ROUND_02/03 D9-05）。 |
| D9-09 | D9 | 持续 | P2 | `asset.rs:454-479` vs `ui.rs:494-503` — ☰ row1 图标顶部 13px 画了点不到（↔ROUND_03 D9-05）。 |
| D9-10 | D9 | 持续 | P3 | `jni.rs:618` — NewGame `_ => unreachable!()` 兜底，越界按钮值 panic 崩 JNI 线程（↔ROUND_02 D9-06）。 |
| D9-11 | D9 | 持续 | P3 | `jni.rs:743-748` — Replay 控制条注释"view×1.25"实为 720 基准（↔ROUND_02/03 D9-09）。 |
| D9-12 | D9 | 持续 | P3 | `jni.rs:565-566` — 菜单空白返回 0 无显式防穿透守卫（↔ROUND_02/03 D9-08）。 |
| D9-13 | D9←D4 | 重复 | — | 归主域 D4-02（背景/按钮两套几何）。 |
| D9-14 | D9←D5 | 重复 | — | 归主域 D9-01（Replay 游标失配，本域主记）。 |

### D10 真机与设备侧（8 条：2 NEW + 5 持续 + 1 重复）

| 编号 | 域 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|---|
| D10-01 | D10 | 持续 | P1 | `real_device.sh:83-84,131` vs `rust_all.sh:212,214` — 真机 183 拒绝 native 写 jq.*（realjudge 自承"不能靠属性"），但 regress 调的 rust_all check_gpu 仍 `wait_prop jq.gpu_state render_ok`；:183-185 注释亦自承属性被 selinux 锁死（↔FIX_QUEUE F-06；本域主记）。`check_gpu(){ wait_prop jq.gpu_state render_ok ... }` |
| D10-02 | D10 | NEW | P2 | `rev64/tools/rust_all.sh:283-285` — "重开后棋盘可交互"只读一次 getprop（无 wait_changed/轮询），与 :266 的 wait_changed 判据不一致；慢帧 flaky FAIL（本轮新定位具体行；↔ROUND_03 D2-02 已提及但归本域主记）。`TC=$(adb ... getprop jq.touch)` 单次 |
| D10-03 | D10 | NEW | P3 | `rev64/tools/rust_all.sh:314` — "无 Fatal"只 grep 三模式，且 logcat 取全量到变量 `LC=$(adb logcat -d 2>&1)` 可能极大/被截断；ANR/tombstone 其他签名漏检（↔ROUND_03 D10-04，本轮补变量截断视角）。`grep -c 'Fatal signal\|Surface has already been released\|No pending exception'` |
| D10-04 | D10 | 持续 | P2 | `rev64/tools/rust_all.sh:217` — 场景几何判据量化色数 ≥6 无原版基准（↔ROUND_03 D10-02）。 |
| D10-05 | D10 | 持续 | P2 | `rev64/tools/rust_all.sh:224` — 出屏非黑比 >0.85 固定阈值，纯色可过（↔ROUND_03 D10-03）。 |
| D10-06 | D10 | 持续 | P2 | `rev64/tools/rust_all.sh:144` — 可达性 `timeout 5 adb shell echo ok` 单次探测，慢启动即 PENDING 跳过全部设备判据（↔ROUND_03 D10-05）。 |
| D10-07 | D10 | 持续 | P2 | `rev64/tools/rust_all.sh:254-268` — 触摸用 `input tap` 注入非 sendevent；AGENTS 已固化"注入通≠手点通"，脚本未标注（↔ROUND_03 D10-06）。 |
| D10-08 | D10←D2 | 重复 | — | 归主域 D10-01 / D2 主域（tap 换算、属性判据），本域不再计。 |

---

## 三、撤回误报与已知分叉（7 条，单列不计入 95）

| 编号 | 原怀疑 | 撤回/不计入理由（打开当前文件核验） |
|---|---|---|
| W-01 | `rust_all.sh:30-43 tap()` 用 900×1600 基准与 app 720×1280 不符，真机必错位 | **撤回**：720×1.25=900、1280×1.25=1600，`s'=min(w/900,h/1600)=s/1.25`，`900s'=720s`、居中偏移相同 → 数学恒等；ROUND_03 模拟器复验 PASS。非缺陷。 |
| W-02 | `log.rs:34-59 native_window_draw` 可能越界写像素缓冲 | **撤回**：`bh.min(h)`/`bw.min(w)` 限循环 + `if si+3>=rgba.len(){continue}` 兜底，`ANativeWindow_Buffer` 布局与 NDK 一致（5 字段+reserved[6]）。非缺陷。 |
| W-03 | `rules.rs:471-481` 困毙"仅排地雷"漏排军旗疑 bug | **已知分叉（F1 裁定）**：C 0x30320 反汇编确认仅排雷、军旗计入可翻，ROUND_03 D3-03 已同步文档。按纪律不重复计。 |
| W-04 | `rules.rs:324-328` 炸弹撞旗无 SIDE_VALID 守卫疑漏判胜 | **RRULE-001 已知裁定分叉**：代码注释有完整反汇编依据，按纪律不重复计为真问题。 |
| W-05 | `rules.rs:424-426` can_flip MODE_FLIP 门 vs C 无此门疑分叉 | **RRULE-003 已知分叉**：与 can_select_for_touch 门对齐的刻意设计，不重复计。 |
| W-06 | `rules.rs:97` BFS `queue.len()<64` 漏解 | **撤回**：与 C `tail<64` 等价，60 格棋盘 tail≤60 不触发（ROUND_02 W-02）。 |
| W-07 | `gametest.rs:54-64` 困毙统计为 0 是"困毙功能未实现" | **部分撤回**：困毙功能已实现（on_stalemate 置 winner），仅统计维度虚设（已列 D5-02 P2），非功能缺陷。 |

---

## 四、核验结论

| 分类 | 数量 | 说明 |
|---|---|---|
| **真问题（可复现定位，file:line）** | **82** | NEW 25 + 持续↔前轮 57；P1+ 标"待人工核定"，静态审计无设备实测不造 P0。 |
| **跨域重复（归主域）** | **11** | 已用"↔归主域"标注，不在真问题中重复计数。 |
| **撤回误报 / 已知分叉** | **7** | W-01~W-07 单列，不计入 95。 |
| **未开域** | **0** | 10 域全开；D8 候选偏少（4 条）如实标注，未编造。 |
| 候选条目合计 | 95 (+7 单列) | 未硬凑 100，如实列 95。 |

**分级口径**：P0 = 0（本轮静态审计、当前 `cargo test` 全绿，无可精确指认的运行时崩溃/错位实例，按纪律不造 P0）。**P1 共 4 条**（D5-01 60局自测跑错模式、D9-01 Replay 游标失配、D4-02 两套几何、D10-01 真机属性判据冲突），均待人工核定；其余 P2/P3。P1+ 不做精确数字拆分以避免假精度。

### 本轮聚焦项结论（对应任务书 6 大重点）

| 任务书重点 | 本轮结论 |
|---|---|
| **规则引擎正确性边界** | 主体结算（吃子/炸弹/地雷/军旗/困毙/AI 评分）与 C rules.c 逐段一致；**新发现 D5-01**：60 局自测/设备钩子跑明棋而非发货暗棋，验收不覆盖用户实际路径（P1）；D5-02 困毙统计维度虚设。已知 RRULE 分叉按纪律不重复计。 |
| **存档/复盘** | **新发现 D1-01**（Replay 无 cfg 快照）、**D9-01**（返回对局不重置 rp.cur → 悔棋截断错误，P1）、D9-03（live_state 保存点不全）；serialize/deserialize 主体 round-trip 正确，但 D1-02/03（mse/tm 无钳、cfg 域宽）存净化缺口。 |
| **JNI 生命周期** | OnCreate/OnDestroy 的 GlobalRef new/delete 配对、异常清理、local frame 主体正确；**新发现**：D1-04（G_ACTIVITY 死引用）、D9 外 J3（见下 Top 明细：stop() 超时 UAF 窗口）、J4（OnTouch getX/getY 异常未清）、J5（OnCreate 失败路径 G_ACTIVITY 泄漏）。 |
| **多线程** | G_RENDER_W/H 原子量 Release/Acquire 对称正确；**新发现 D4-01**（RUNNING 先置后 spawn，spawn 失败永久卡死）；wgpu_thread stop() 2s 超时 detach + OnDestroy DeleteGlobalRef 存理论 UAF 窗口（见 Top 明细）。 |
| **屏态×触摸×绘制交叉** | Screen 10 变体 vs OnTouch match 全接线（无 `_ =>` 兜底）PASS；但 D9-01（复盘游标）、D9-02（通配假按钮）为新发现；FIX_QUEUE 假按钮/两套几何仍未自发修复。 |
| **正向纯度** | **新发现 D7-01**：默认布局 30 字节在 3 处硬编码；D7-02：自测 cfg 与发货 cfg 漂移；加上持续项 ×1.25/×0.8、/data/user/0 路径 ×6 —— 单一真值源纯度不达标。 |

### 正向开发纯度专项结论

- **硬编码魔数/多份真值源**：D7-01（布局 ×3，NEW）、D7-02（cfg 漂移，NEW）、D1-05（×1.25/×0.8）、D6-03（路径 ×6）、D7-03（菜单常量 C/Rust 双份）—— **不达标**。
- **自证判据**：D5-01（60 局跑错模式，NEW）、D5-02（困毙统计虚设，NEW）、D5-06（73 表零业务消费）、D5-07（同源自测）、D2-02（verify 三锚点）、D10-04/05（色数/非黑比阈值）—— **多域扩散**。
- **并发/生命周期**：D4-01（RUNNING 竞态，NEW）、D1-04（死 global ref，NEW）、D9-01（游标失配，NEW）是本轮相对前三轮的**新维度**（前三轮焦点在判据假绿→跨设备正确性→文档一致性，本轮转向规则/存档/生命周期正确性）。

---

## 五、FIX_QUEUE 6 项 + 前 3 轮即时修（↔不重复计数）

按任务书纪律，下列已登记项本轮**不重复计为真问题**，仅列引用状态：

| 来源 | 项 | 本轮状态 |
|---|---|---|
| FIX_QUEUE F-01 text_rows 中心语义 | ↔D4-03 | 仍未修（MAIN 域记，状态待修）|
| FIX_QUEUE F-02 背景两套几何 | ↔D4-02 | 仍未修 |
| FIX_QUEUE F-03 主菜单假按钮 | ↔D9-04 | 仍未修（D9-02 为其通配泛化新视角）|
| FIX_QUEUE F-04 ☰btn6 软件信息 | ↔D9-05 | 仍未修 |
| FIX_QUEUE F-05 事件表自证 | ↔D5-06 | 仍未修 |
| FIX_QUEUE F-06 真机属性判据冲突 | ↔D10-01 | 仍未修 |
| 已修 [4d]顺序 / device.env / 椭圆魔数 / test_ok / 第3帧 / status正则 / tap换算 / 文档困毙矛盾 | ↔W-01 等 | 本轮复核均 PASS，无回归，不重复计 |

---

## 六、Top P1 明细（本轮无精确实测 P0，列 4 条 P1 供下轮修复输入）

| 序 | 编号 | 文件:行 | 问题 | 修复建议（待人工核定） |
|---|---|---|---|---|
| 1 | D5-01 | `gametest.rs:33,128` + `jni.rs:287-288,261-269` | "60 局完整对局"自测/设备钩子跑明棋(make_default_layout, cfg[4]=0)，发货默认暗棋(make_flip_layout, cfg=[1,1,1,1,1]) → 验收不覆盖用户实际暗棋翻子→AI 应着→困毙链 | 让 `run_game_selftest` 按当前 mode 选择布局与 cfg（默认暗棋），设备钩子用发货同款配置；新增"暗棋 60 局"判据与明棋分别统计，避免明棋 PASS 冒充全模式达成。 |
| 2 | D9-01 | `jni.rs:779-790` + `:883,851-852` | Replay "返回对局"恢复 live_state 后不重置 rp.cur；复盘回退过再返回，下次走子 push 记旧 cur，悔棋 truncate 错截 → replay 与棋盘失配 | "返回对局"分支恢复 live_state 后显式 `g.rp.cur_set(g.rp.count())`；或把 rp.cur 一并纳入 live_state 快照恢复；补"复盘回退→返回→走子→悔棋"端到端单测。 |
| 3 | D4-01 | `wgpu_thread.rs:36,41` + `:15-24` + `jni.rs:365,382` | ① RUNNING.swap(true) 在 spawn 前，spawn 失败永久卡死；② stop() 2s 超时 detach 线程后 OnDestroy 删 G_VIEW global ref，渲染线程 `view` 裸引用理论 UAF | ①spawn 成功后再置 RUNNING（或 spawn 失败回滚）；②stop() 超时后二次确认 RUNNING 或延长等待至线程确认退出，再删 GlobalRef；补"重建 Activity ×N"压力判据。 |
| 4 | D10-01 | `real_device.sh:83-84,131` + `rust_all.sh:212,214,183-185` | 真机 183 native 写不进 jq.*，rust_all check_gpu 却 wait_prop jq.gpu_state；脚本自承属性锁死仍作主判据（↔FIX_QUEUE F-06，本轮主域） | `rust_all --device` 检测 DEV_REAL 切 realjudge 截图+tombstone 分支，或把 jq.gpu_state 全改文件探针（log.rs:70 已有 jq_native_probe），判据读文件不读 getprop。 |

> 修复优先级：先 #1/#2（判据跑对 + 状态一致，纯逻辑可桌面回归，零设备依赖），再 #3（生命周期竞态，需压力复验），最后 #4（真机判据路线，需设备可达）。#1/#2 应在本轮父会话核验时优先坐实。

---

## 七、方法论沉淀（本轮相对 ROUND_03 的改进）

1. **事实源逐段对照**：D5-01/D7-02 不是凭"看起来没覆盖"，而是打开 C rules.c 与 Rust gametest.rs/jni.rs 逐段比对 cfg 与布局来源，坐实"明棋自测 vs 暗棋发货"的具体行。
2. **状态机回放追踪**：D9-01 沿 rp.cur 的数据流（返回对局→走子 push→悔棋 truncate）逐调用点追踪，定位"恢复 live_state 不重置游标"的具体行，而非泛泛说"复盘有问题"。
3. **生命周期时间线**：D4-01 按 RUNNING/spawn/stop/DeleteGlobalRef 的时间顺序重建竞态窗口，区分"理论 UAF"（P3 防御）与"确定性卡死"（spawn 失败）。
4. **数学等价反证**：W-01 tap() 坐标怀疑经 `720×1.25=900` 代数验证撤回，避免把恒等变换误报为缺陷——纪律"撤回计入"的正面实践。
5. **FIX_QUEUE  respecting**：F-01~F-06 与 8 项即时修全部标"↔"不重复计数（§五），避免前三轮"持续项被反复当新发现"的通胀；本轮 25 条 NEW 均为前三轮未登记的新问题或新视角。

---

## 父会话核验结论（2026-11-23）

逐条打开当前文件核验 + 实跑确认：

| 编号 | 发现 | 核验 | 处理 |
|---|---|---|---|
| D5-01 (Top#1) | 60 局自测跑明棋(make_default_layout)，发货默认暗棋(make_flip_layout)，验收漏真实路径 | ✅ 坐实（gametest.rs:33 vs jni.rs:287）| 已修：新增 `run_game_selftest_mode(games,dark)`，设备钩子同时跑明暗双模式，写 `ok:...\|dark:...`；桌面加 `game_selftest_60_dark` 测试；rust_all 判据要求双段齐全。设备实证 `ok:0:60:0:0\|dark:0:0:60:0`，全量 PASS |
| W-01 | "tap坐标错位"误报 | ✅ 审计用 `720×1.25=900` 代数反证自行撤回 | 确认撤回成立（前轮 tap 换算正确）|
| W-02~W-07 | 已知 RRULE 分叉 / 前轮已修 | ✅ 单列不计成立 | 确认 |
| D9-01 复盘cur失配、D4-01 渲染线程竞态、D5-02 困毙统计恒0 | — | 坐实但属逻辑重构/边界，风险高 | 转入 FIX_QUEUE.md 待修 |
| D7-01 布局30字节3处硬编码、D7-02 自测cfg与发货漂移 | — | D5-01 修复已顺带让暗棋自测用发货 cfg 全开；布局常量收敛仍待 | 部分修，余转队列 |

**核验后计数修正**：真问题 82 中 1 条即时修（D5-01 高价值业务 bug），81 条待修/队列；撤回 7 条成立。

**回归**：桌面 120 测试（+1 暗棋60局）全绿、clippy 0 警、设备 60 局双模式判据 PASS、全量判据 PASS。

**里程碑**：ROUND_04 是本流水线首个抓到**业务层真 bug**（非判据/文档）的轮次——验收覆盖不到发货默认模式，这类问题正是前3轮"判据假绿"修完后才能暴露的。审计焦点已从"判据可信度"推进到"业务路径覆盖"。
