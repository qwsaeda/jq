# 对抗审计台账 ROUND 77

> 生成：2026-11-25 ｜ 任务书：`BRIEF_77.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：`?? ROUND_ANGLES.md` / `?? SUBAGENT_INSTRUCTIONS.md`（他轮指令文件，非本轮写入），生产源码 clean ｜ 方法：静态逐行审计（未连设备、未 cargo build/test）
> 本轮主视角：**数值边界与溢出（整数/时间/容量/70·1000/位宽）**

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 | 未开域 |
|---|---|---:|---:|---:|---:|
| D1 代码质量 | 计数上界/测试鉴别力/窄化 | 1 | 3 | 5 | 1 |
| D2 工具链门禁 | 回合数硬编码/轮询上界 | 1 | 3 | 5 | 1 |
| D3 文档一致性 | SPEC 计数域/容量注释/循环档 | 1 | 4 | 5 | 0 |
| D4 渲染 GL | u32 乘加/容量/浮点下溢 | 0 | 3 | 6 | 1 |
| D5 事件规则 | 70·1000 边界/计数哨兵 | 0 | 4 | 5 | 1 |
| D6 交付物包管理 | 哈希条件跳过/md5 位数 | 0 | 3 | 6 | 1 |
| D7 翻译忠实度 | 钳位常量/rank 编码域 | 0 | 3 | 6 | 1 |
| D8 git 卫生与规范 | 指令文件入库/哈希基准 | 0 | 2 | 4 | 4 |
| D9 正向业务对齐 | volume 循环档/容量口径 | 0 | 3 | 6 | 1 |
| D10 真机与设备侧 | wm 覆盖/属性长度/坐标 | 1 | 3 | 5 | 1 |
| **合计** | | **4** | **31** | **53** | **12** |

分级：**P0 = 0**（静态审计，无崩溃/数据丢失级实测）/ **P1 = 0** / **P2 = 2** / **P3 = 2**。
未开域：**12 行**（运行时溢出探针/UBSan/真机时钟异常/APK 实算等本轮禁 build/test、禁连设备，如实记少不凑真问题）。

> 去重说明：本轮与 ROUND_27（同数值视角）高度重叠。ROUND_27 已记的 `log.rs:126-128` len 越界、`asset.rs:518` 下溢、`render/gpu.rs:347` u32 行跨距、`jni.rs:184` 时间加法、`gametest.rs:43` cfg 反推等一律标跨域归主域；已撤回的 volume 100→0「循环档」、260/320ms、N_REPLAY=512=F-18 等按纪律标撤回/重复，不重新立为 NEW。D6 phase3 哈希条件跳过另见 ROUND_31/33/59/81（已记），本轮不重复计真。

---

## D1 代码质量（1 真 / 3 撤回 / 5 跨域重复 / 1 未开域）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `save.rs:521` + `save.rs:208-216` — 反序列化 `mines_cleared` 用 `p(6)?` 解析 i32，validate_state 只钳负值、**无上界**；脏档 `mines_cleared=2147483647` 经读档钩子进生产态后，`rules.rs:225` 的 `<3` 扛旗门槛恒真 → 未挖满 3 雷即可扛旗（规则边界被数值绕过） — `let mines_cleared:[p(6)?,p(7)?]` / `if <0 {=0}` | P2 | 真问题 |
| D1-02 | `fuzztest.rs:104-111` — F4「深栈 undo」只断言 `len()<=64`，若 push_undo 退化成 no-op 三断言全绿（鉴别力面）；但 ROUND_52 D9-06 已从「64 在实现与断言两处硬编码」记同一断言，归主域不重复计 NEW — `assert!(ui.undo_stack.len() <= 64);` | — | 跨域重复（归 ROUND_52 D9-06 主域） |
| D1-03 | `rules.rs:225` — 疑 `mines_cleared[me as usize]` 以 Side 判别值 0/1/2 作数组下标会越界：撤回——`try_move:301` 的 `side_valid(me)` 已挡 Unknown(2)，↔ROUND_01 D5-02 / ROUND_27 D5-09 | — | 撤回误报（域已守，归主域） |
| D1-04 | `rules.rs:401` — 疑 `total_moves+=1` 在 i32::MAX 回绕：撤回——`save.rs:223-224` 已 clamp `total_moves` 到 `[0,10000]`（ROUND_11 D5-N1 已修），正常局 1000 步终局 | — | 撤回误报（↔ROUND_11 修复） |
| D1-05 | `jni.rs:1330` — 疑 `u.volume + 10` u8 溢出：撤回——先判 `>=100` 归 0，余下最大 99+10=109<256；ROUND_27 D9-04 同结论 | — | 撤回误报（先判界） |
| D1-06 | `save.rs:16,58` — N_REPLAY=512 < 1000 步和棋线，长局后半程复盘静默截断 — `if self.n >= N_REPLAY { return; }` | — | 跨域重复（↔F-18 / ROUND_07 D1-N2） |
| D1-07 | `log.rs:126-128` — `__system_property_get` 的 len 直接切 `buf[..len as usize]`，无上界 → 长属性值越界 panic（ROUND_27 本视角已记 P2） — `buf[..len as usize].to_vec()` | — | 跨域重复（归 ROUND_27 D1-01 主域） |
| D1-08 | `asset.rs:518-521` — `ah/2-th` 裸 usize 减法，h<4 下溢（ROUND_27 已记 P3） — `ah / 2 - th` | — | 跨域重复（归 ROUND_27 D1-02 主域） |
| D1-09 | `jni.rs:175` / `asset.rs:168` — `as_millis() as u64` u128→u64 窄化，ROUND_27 D1-10 已记面未判级 — `d.as_millis() as u64` | — | 跨域重复（归 ROUND_27 D1-10 主域） |
| D1-10 | `jni.rs:173-175` — 系统时钟超 2^64 ms（约公元 2554）时窄化回绕使 fx/due 时间戳失真的运行时探针，本轮禁 build/test 未做 | — | 未开域（位宽运行时探针未开） |

## D2 工具链门禁（1 真 / 3 撤回 / 5 跨域重复 / 1 未开域）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `game60_offline_check.py:50-57` — 回合交替判据把 `10/10/20/0` 与「单局 20 回合上限」写死为字面量，既不与 Rust 侧 `DRAW_TOTAL_MOVES=1000` / `gametest.rs:72 guard<5000` 同源，也不随规则/AI 评分调整同步；C 基准输出合法漂移即假 FAIL，反之常量与产出同错则假 PASS — `m.group(1)=='10' and ...=='20'` | P2 | 真问题 |
| D2-02 | `rust_all.sh:227-232` — 疑场景色数重试 8×1s 上界在慢设备假 FAIL：撤回——ROUND_27 D2-09 同类判为「设计上界有界重试」，与固定 sleep 非同型 | — | 撤回误报（有界重试，↔ROUND_27） |
| D2-03 | `rust_all.sh:235-237` — 疑 wait_screen 20×1s=20s 上界在冷启动慢设备假 FAIL：撤回——同上，属设计上界；真机判据另有 5×1s pid 轮询兜底 | — | 撤回误报（有界重试） |
| D2-04 | `game60_offline_check.py:31-34` — 疑基准 binary 缺失返回 3 会被当 PASS：撤回——脚本头与 rust_all 的 rc 口径明确 `3=PENDING`，不会被当 0 消费 | — | 撤回误报（PENDING 语义） |
| D2-05 | `rust_all.sh:337-339` — 钩子结果 `fail` 被当 PASS — `[ -n "$RV" ] && [ "$RV" != "NONE" ]` | — | 跨域重复（归 ROUND_24 D2-01 主域） |
| D2-06 | `rust_all.sh:59` — 测试门禁「≥1 条 ok」不校验总数 — `grep -cE 'test result: ok\. [1-9][0-9]* passed' -ge 1` | — | 跨域重复（归 ROUND_24 D2-02 主域） |
| D2-07 | `gametest.rs:204,214` — 60 局只验 `total==60`，胜/和/困毙分布不受约束（全和棋也绿） — `assert_eq!(total, 60, ...)` | — | 跨域重复（归 ROUND_24 D5-03 主域） |
| D2-08 | `rust_all.sh:33-41` — wm size 解析 0/非数值致 tap 坐标退化 — `[ -z "$ow" ] && { ow=900; oh=1600; }` | — | 跨域重复（归 ROUND_27 D2-01 主域） |
| D2-09 | `game_dev_pipeline.sh:74` — G1 `--quick` 不代表全量测试 — `gate_G1(){ bash rust_all.sh --quick ... }` | — | 跨域重复（归 ROUND_24 D2-06 主域） |
| D2-10 | `rust_all.sh:37-42` — awk 浮点→`%d` 半像素舍入误差，本轮未连设备实测 tap 落点 | — | 未开域（设备坐标实测未开） |

## D3 文档一致性（1 真 / 4 撤回 / 5 跨域重复 / 0 未开域）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `SPEC_HUMAN_PLAY.md:22-23,132` — §1 字段表只写 `moves_since_eat/total_moves: i32 ≥0`，§4.1 只写 `>=70||>=1000`；实现在 `save.rs:221-224` 另有上界钳 `[0,1000]/[0,10000]`，规格未声明持久化上界 → 读者无法据 SPEC 判断脏档钳位契约 — `| moves_since_eat | i32 | ≥0 |` | P3 | 真问题 |
| D3-02 | `ui.rs:56` / `jni.rs:1330` — 疑「0-100 步进10」与 `>=100{0}` 回绕矛盾：撤回——0..100 循环档语义封闭，ROUND_27 D3-03 同结论 | — | 撤回误报（循环档，↔ROUND_27） |
| D3-03 | `jni.rs:159` / `asset.rs:170` — 260ms 注释 vs WINDOW_MS=320：已记 ROUND_24 D4-05 | — | 撤回误报（↔ROUND_24，非本轮新） |
| D3-04 | `save.rs:15` — 512「够复盘」vs 1000 步：ROUND_27 D3-01 已按 F-18 撤回为新 | — | 撤回误报（F-18 已知） |
| D3-05 | `save.rs:219-220` — 疑「钳 1000 不影响行为」注释错误：撤回——和棋在 70 即触发，上界 1000 高于阈值，不行为改变，推理成立 | — | 撤回误报（注释自洽） |
| D3-06 | `INDEX_FORWARD.md:28` — 8092 行/135 测试与实测漂移 — `Rust 源码合计 8,092 行，#[test] 135 个` | — | 跨域重复（归 ROUND_24 D3-01 主域） |
| D3-07 | `SPEC_HUMAN_PLAY.md:271-276` — §9.4 未同步 500ms 应着/催办 — `9.4 AI 介入门控：两人热座/非PLAY不介入` | — | 跨域重复（归 ROUND_24 D3-03 主域） |
| D3-08 | `SPEC_HUMAN_PLAY.md:209` — §7「强制全 revealed=1」与 `save.rs:123` 相反 | — | 跨域重复（归 ROUND_24 D7-03 主域） |
| D3-09 | `game60_offline_check.py:53` — 「单局 20 回合上限」与 Rust 侧 guard=5000/和棋 1000 的容量口径不一致（本条为 D2-01 文档侧登记） — `单局 20 回合上限` | — | 跨域重复（归 D2-01 主域） |
| D3-10 | `SPEC_BUSINESS.md:68` — EV_DEAD「同归」归属与实现分歧 — `EV_DEAD 名级写"子被吃/同归"` | — | 跨域重复（归 ROUND_24 D7-02 主域） |

## D4 渲染 GL（0 真 / 3 撤回 / 6 跨域重复 / 1 未开域）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `geom.rs:119` — 疑 `((w*4+255)/256)*256` u32 乘加溢出：撤回——与 ROUND_27 D4-01（`render/gpu.rs:347`）同型同判据，且本函数为 `#[deprecated]` 死路径，归主域不另计 | — | 撤回误报（同型归 ROUND_27 D4-01） |
| D4-02 | `geom.rs:139` — 疑 `vec![0u8;(w*h*4) as usize]` 容量乘法溢出：撤回——同型归 ROUND_27 D4-02（`asset.rs:318`），不重复立 NEW | — | 撤回误报（同型归 ROUND_27 D4-02） |
| D4-03 | `canvas.rs:25` — 疑 `(w*h) as usize` 的 **i32** 乘法溢出（与 usize 版不同位宽）：撤回——模块零调用（ROUND_01-16 D1-02 持续死代码），且 w/h 来自正 u32 surface 尺寸，实际域封闭 | — | 撤回误报（死代码+域封闭） |
| D4-04 | `asset.rs:518-521` — draw_number 段厚下溢（ROUND_27 D1-02 已记 P3） — `ah / 2 - th` | — | 跨域重复（归 ROUND_27 D1-02 主域） |
| D4-05 | `wgpu_thread.rs:209-229` — cached_size 首帧后永不重读 — `if let Some(s)=cached_size { s }` | — | 跨域重复（归 ROUND_24 D4-01 主域） |
| D4-06 | `render/gles.rs:21-29` — button_hit 朴素归一化不走 ViewTransform（死代码） — `nx = vx as f32 / view_w as f32` | — | 跨域重复（归 ROUND_24 D4-03 主域） |
| D4-07 | `asset.rs:170` / `jni.rs:159` — 动画窗口 320/260 漂移 | — | 跨域重复（归 ROUND_24 D4-05 主域） |
| D4-08 | `quad.rs:64` — `alpha=1-num/den` 未 clamp（num>den 负 alpha） — `1.0 - (num as f32/den.max(1) as f32)` | — | 跨域重复（归 ROUND_01 D1-07 主域） |
| D4-09 | `log.rs:45-51` — native_window_draw 的 `stride.max(1)` + `si+3>=len` 守护闭合（正面核验，非缺陷） — `let stride = buf.stride.max(1) as usize;` | — | 跨域重复（正面核验，归 ROUND_27 D4-09） |
| D4-10 | `geom.rs:119` / `render/gpu.rs:347` — u32 溢出需构造极端 PNG IHDR 桌面复现，本轮禁 build/test 未做 | — | 未开域（运行时构造复现未开） |

## D5 事件规则（0 真 / 4 撤回 / 5 跨域重复 / 1 未开域）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `rules.rs:315,562` — 疑 70 步 off-by-one：撤回——先 `+=1` 再 `>=70` 与 rulelay「连续70步」一致，ROUND_11/27 已核 | — | 撤回误报（↔ROUND_11/27） |
| D5-02 | `rules.rs:401,562` — 疑 i32::MAX 时 `total_moves+=1` 回绕：撤回——`save.rs:224` 已 clamp 10000 | — | 撤回误报（↔ROUND_11 修复） |
| D5-03 | `evt.rs:76-80` — 疑 `by_code[i]+=1`/`total+=1` u64 溢出：撤回——ROUND_05 W-06/ROUND_27 D5-05 已撤，单调计数为设计语义 | — | 撤回误报（↔ROUND_05/27） |
| D5-04 | `gametest.rs:72,220,245` — 疑 `guard<5000` 小于 1000 步和棋线会截断：撤回——5000 远大于 1000，ROUND_04/08/17 已记 | — | 撤回误报（guard 足够大） |
| D5-05 | `gametest.rs:40-44` — 终局成因反推依赖实时 cfg[0] 与 mse/tm 阈值，终局后改开关会翻统计 — `!(st.cfg[0]==1 && (mse>=70 || tm>=1000))` | — | 跨域重复（归 ROUND_27 D9-01 主域） |
| D5-06 | `gametest.rs:45` — `Winner::None=>true` 死码分支 — `Winner::None => true` | — | 跨域重复（归 ROUND_10 D5-N1 主域） |
| D5-07 | `rules.rs:97-99` — BFS `queue.len()<64` 容量截断：60 格 visited 去重后 ≤60，ROUND_02 W-02 已撤 | — | 跨域重复（↔ROUND_02 W-02） |
| D5-08 | `gametest.rs:204,214` — 60 局总数恒真判据 | — | 跨域重复（归 ROUND_24 D5-03 主域） |
| D5-09 | `jni.rs:160-171` — FX cell 存 i32、合法格 0..59 与 -1 哨兵不相交（正面核验） — `AtomicI32::new(-1)` | — | 跨域重复（正面核验，归 ROUND_27 D1-04） |
| D5-10 | `jni.rs:173-175` — 时钟早于 epoch 回退 0 致 AI due 永不达（ROUND_27 D5-01/02 已记条件性 P2），真机时钟异常场景本轮禁连设备未复现 | — | 未开域（设备时钟异常未开） |

## D6 交付物包管理（0 真 / 3 撤回 / 6 跨域重复 / 1 未开域）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `rebuild_rust_apk.sh:124` — 疑 `cut -d' ' -f1` 漏 md5：撤回——`md5sum` 输出 `<32hex>  -`，-f1 即完整值 | — | 撤回误报（↔ROUND_27 D6-01） |
| D6-02 | `rebuild_rust_apk.sh:78` — 疑 zipalign 4/4194304 对齐数值错：撤回——合法 4B 对齐 + 4MiB pagesize | — | 撤回误报（↔ROUND_27 D2-08） |
| D6-03 | `dist/MANIFEST.md` — 疑 phase0-3 APK 大小数字漂移：撤回——本轮禁 stat 实算，无可复现差异 | — | 撤回误报（未实测，↔ROUND_27 D6-02） |
| D6-04 | `hash_baseline_consistency_check.py:67,73` — phase3 两处在 apk 缺失/正则失配时静默跳过仍报一致 — `if os.path.exists(p3_apk)...; if p3_table and p3_evid:` | — | 跨域重复（归 ROUND_31 D6-01 / ROUND_59 D2-03 主域） |
| D6-05 | `dist/MANIFEST.md:17` — 64 位 so 基准指向 C 树 — `rev64/forward/src_rs/dist/libjunqi_rs.so` | — | 跨域重复（归 ROUND_24 D6-01 主域） |
| D6-06 | `rebuild_rust_apk.sh:74-76` — spak_res 全量拷贝入 assets，口径与 63 张清单不一致 | — | 跨域重复（归 ROUND_24 D6-02 主域） |
| D6-07 | `build_phases.sh:89-108` — refs 清单注入 vs 全量注入分叉 | — | 跨域重复（归 ROUND_24 D6-03 主域） |
| D6-08 | `hash_baseline_consistency_check.py:66-80` — phase0/1/2 md5 从不实算比对 — 全文仅 `p3_apk`/`APK` | — | 跨域重复（归 ROUND_24 D6-04 主域） |
| D6-09 | `jni.rs:1281` — 版本 1.6.8 硬编码数字无单一真值源 — `"版本 1.6.8 · 64 位正向重写版"` | — | 跨域重复（归 ROUND_24 D9-03 主域） |
| D6-10 | `dist/` 各 APK 哈希/大小本轮未实算（禁连设备但可 stat，未做） | — | 未开域（交付物数字实算未开） |

## D7 翻译忠实度（0 真 / 3 撤回 / 6 跨域重复 / 1 未开域）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `save.rs:221-222` — `MSE_MAX=1000` / `TOTAL_MAX=10000` 未从 `state.rs:226-227` 的 `DRAW_*` 派生（钳位魔数面）；ROUND_52 D1-04 已同点记真，本轮不重复计 NEW — `const MSE_MAX: i32 = 1000;` | — | 跨域重复（归 ROUND_52 D1-04 主域） |
| D7-02 | `state.rs:191-199` — 疑 `c.rank.0-0x0c` u8 欠位：撤回——仅 >12 且 ≤24 时减，最小 13-12=1 | — | 撤回误报（↔ROUND_27 D7-01） |
| D7-03 | `ai.rs:10-18` — 疑 `rank_norm(v:i32)` 负 v 无下界：撤回——`ai_score:166-167` 先挡 src/dst<0 | — | 撤回误报（↔ROUND_27 D7-02） |
| D7-04 | `gametest.rs:134,188` — 疑 `v+0xc` u8 溢出：撤回——`:128` 先挡 v>12，12+12=24 | — | 撤回误报（↔ROUND_27 D7-03） |
| D7-05 | `state.rs:224-227` — 70/1000 与 rulelay/ruleflip 原文逐字对照归 D3/R27 主域 | — | 跨域重复（归 ROUND_27 D7-04 主域） |
| D7-06 | `state.rs:43-57` — Side raw 0/1/0xFF 位宽：raw 三件套已入库 | — | 跨域重复（归 ROUND_15/16 raw 主域） |
| D7-07 | `evt.rs:16-24,33-43` — 事件码 0-6 与 `EV_NAME[7]` 域封闭（正面核验） | — | 跨域重复（正面核验，归 ROUND_27 D7-06） |
| D7-08 | `save.rs:16` — N_REPLAY=512 与 C N_REPLAY=512 数值忠实，但低于 1000 步业务线（F-18 已知，不重计） | — | 跨域重复（↔F-18 / ROUND_27 D7-08） |
| D7-09 | `gametest.rs:11` — `_me` 未用致「指定方走子」语义漂移 | — | 跨域重复（归 ROUND_24 D7-04 主域） |
| D7-10 | `rulelay/ruleflip` 全部数值条款（70/1000/25/60/12）逐字翻译对照本轮未做（仅抽核 70·1000） | — | 未开域（原文逐条对照未开） |

## D8 git 卫生与规范（0 真 / 2 撤回 / 4 跨域重复 / 4 未开域）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `.git/hooks/pre-commit` — 疑钩子校验常量数值过期：撤回——ROUND_27 D8-02 已按 ROUND_24 D8-01/02 撤回，非新面 | — | 撤回误报（↔ROUND_24/27） |
| D8-02 | `git status` — 疑本轮工作树不 clean 意味源码被并发修改：撤回——仅两条 `??` 审计指令文件，无 .rs/.md 生产源码 M | — | 撤回误报（无源码改动） |
| D8-03 | `ROUND_ANGLES.md` / `SUBAGENT_INSTRUCTIONS.md` — 必读纪律文件未入库，新 clone 无法满足必读清单 — `?? .../SUBAGENT_INSTRUCTIONS.md` | — | 跨域重复（归 ROUND_32 D8-02 / ROUND_34 D8-02 主域） |
| D8-04 | `.git/hooks/pre-commit` — 仅校三处哈希、本地安装不入版本库 | — | 跨域重复（归 ROUND_15 D2-N1 / ROUND_24 D8-02 主域） |
| D8-05 | `dist/MANIFEST.md:22` + `INDEX_FORWARD.md:65` — 哈希基准非确定性 + git 跟踪时序竞态 | — | 跨域重复（归 ROUND_12 D8-N1 主域） |
| D8-06 | `hash_baseline_consistency_check.py:36` — 三处哈希 md5 位数一致性（正面：32hex 全长比对，本轮未实跑无差异） | — | 跨域重复（正面核验，归 ROUND_27 D8-01） |
| D8-07 | `git log` — 最近提交的数值改动自洽性（500→due / 320 窗口）属 ROUND_49/74 视角 | — | 未开域（↔ROUND_27 D8-06） |
| D8-08 | `git log` — 提交哈希前缀长度与台账引用一致性未逐条核 | — | 未开域（↔ROUND_27 D8-07） |
| D8-09 | `FIX_QUEUE.md` — 台账行号/条数漂移未逐项对账 | — | 未开域（↔ROUND_27 D8-08） |
| D8-10 | `.gitignore` — 大文件/二进制体积阈值数值未核 | — | 未开域（↔ROUND_27 D8-09） |

## D9 正向业务对齐（0 真 / 3 撤回 / 6 跨域重复 / 1 未开域）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `ui.rs:56` / `jni.rs:1330` — 疑音量 100→0 回绕违背「0-100」：撤回——0..100 步进 10 的循环档语义封闭，ROUND_27 D3-03 已撤 | — | 撤回误报（循环档） |
| D9-02 | `asset.rs:791` — 疑 `ui_volume().min(100)` 无下界钳致负音量：撤回——volume 为 u8，负值不可表达 | — | 撤回误报（↔ROUND_27 D9-03） |
| D9-03 | `rules.rs:225,368` — `mines_cleared<3` 与 SPEC §5「须挖满 3 雷」一致（正面核验；上界缺失面归 D1-01） | — | 撤回误报（阈值合规，上界另计） |
| D9-04 | `asset.rs:124` vs `ui.rs:93` — 音量双真值源默认值 100/70 分叉 — `AtomicU8::new(100)` / `volume: 70,` | — | 跨域重复（归 ROUND_45 D1-03 主域） |
| D9-05 | `jni.rs:1330` + `ui.rs:56` — Volume 只改状态、无系统音量路由 | — | 跨域重复（↔F-14 / ROUND_23 D9-03） |
| D9-06 | `gametest.rs:204,214` — 60 局判据分布不受约束 | — | 跨域重复（归 ROUND_24 D5-03 主域） |
| D9-07 | `save.rs:16,58` — 512 容量 vs 1000 步业务线口径 | — | 跨域重复（↔F-18） |
| D9-08 | `jni.rs:1281` — 硬编码版本 1.6.8 | — | 跨域重复（归 ROUND_24 D9-03 主域） |
| D9-09 | `ui.rs:183,277` — difficulty_select/restart 无条件重置 cfg | — | 跨域重复（归 ROUND_24 D9-04 主域） |
| D9-10 | `ui.rs:306-405` 全部 720 基准 rect 数值与 datah XML 逐项对账属 ROUND_35 UI 视角，本轮未开 | — | 未开域（UI 几何逐项对账未开） |

## D10 真机与设备侧（1 真 / 3 撤回 / 5 跨域重复 / 1 未开域，只读分析，未连设备）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `rust_all.sh:33-41` — `tap()` 用 `adb shell wm size` 的返回值做 ViewTransform 基准；若设备被 `wm size <override>` 改过，wm 返回覆盖值而 MotionEvent 仍是物理像素 → 同一 tap 常量映射到错误物理点，全链假 FAIL/假命中；脚本未校验 override 与 `wm size -d` 物理值一致（条件性，需设备复现） — `iw=$(adb ... wm size ...)` | P3 | 真问题（条件性，只读分析） |
| D10-02 | `log.rs:126` — 疑真机属性值恒短、len 越界不可达：撤回——shell 可 setprop 任意长值，ROUND_27 D1-01 已按边界记真，此处不重复 | — | 撤回误报（归 D1-01/ROUND_27） |
| D10-03 | `wgpu_thread.rs:277` — 疑 `rw as i32` 在 u32>i32::MAX 回绕：撤回——surface 宽远小于 2^31，ROUND_27 D10-03 已撤 | — | 撤回误报（↔ROUND_27） |
| D10-04 | 真机 Android 17 拒 native 写 `jq.*` 属性：本轮未连设备，不外推为当前缺陷 | — | 撤回误报（环境项，未实测） |
| D10-05 | `rust_all.sh:173-177` — wait_prop 15×1s 无总超时 — `while [ $n -lt 15 ]` | — | 跨域重复（归 ROUND_24 D10-05 主域） |
| D10-06 | `rust_all.sh:358` — 真机路线清钩子文件但不清 `_res` — `rm -f /data/local/tmp/jq_hook_*` | — | 跨域重复（归 ROUND_24 D10-01 主域） |
| D10-07 | `jni.rs:378` — dumpseq_done 在内容生成前先写 — `setprop("jq.dumpseq_done",...)` 在 with_lock 前 | — | 跨域重复（归 ROUND_24 D10-02 主域） |
| D10-08 | `e2e_touch_check.sh:12` — `prop()` 无 adb_ensure，离线字符串被当属性值 — `prop(){ $A shell getprop "$1"; }` | — | 跨域重复（归 ROUND_24 D10-03 主域） |
| D10-09 | `jq.gametest_res` 全和棋判据恒绿（60 局分布无约束） — `ok:0:0:60:0` | — | 跨域重复（归 ROUND_24 D5-03 主域） |
| D10-10 | 设备侧触摸/时序数值（sleep/tap/属性）本轮禁连设备，未做实测 | — | 未开域（设备实测未开） |

---

## 核验结论（对本轮主视角"数值边界与溢出"的逐条回答）

1. **整数/位宽**：新真问题只有计数上界面——`save.rs:521` 的 `mines_cleared` 缺上界钳可绕过扛旗 3 雷门槛（D1-01，P2）；ROUND_27 已记的 `log.rs` len、`render/gpu.rs` u32 行跨距、`asset.rs` 容量乘、u128 窄化等一律归主域不重计。
2. **时间**：`ai_schedule_reply` 裸加法与时钟早于 epoch 回退 0 均为 ROUND_27 D1-03/D5-01/02 已记；本轮仅登记 D1-10 位宽探针未开，不另立 NEW。
3. **容量**：`fuzztest.rs:104-111` 的 `<=64` 鉴别力面与 ROUND_52 D9-06（`64` 双处硬编码）同断言，归主域不重复计 NEW；N_REPLAY=512（F-18）、`ah/2-th`（ROUND_27 D1-02）、`vec![w*h*4]`（ROUND_27 D4-02）亦归主域。
4. **70·1000**：阈值单一真值源在 `state.rs:226-227` 成立，无 off-by-one（↔ROUND_11/27）；`save.rs:221-222` 钳位魔数未同源已由 ROUND_52 D1-04 记真（本轮归跨域），仅 SPEC 未声明持久化上界为本轮新缺口（D3-01）。
5. **判据自身**：`game60_offline_check.py:52` 把 10/10/20/0 与「20 回合上限」写死，与 Rust 侧 1000/5000 口径脱钩，是真正可复现的门禁数值漂移（D2-01）；其余轮询/重试上界按 ROUND_27 结论撤回为设计上界。
6. **工作树**：本子代理仅写 `ROUND_77.md`；未改其它文件、未 git add/commit、未 cargo build/test、未连设备。并发轮次文件出现属他代理产物，行号以打开时刻快照为准。

## Top P0

本轮无 P0（静态审计，未连设备、未跑探针，按纪律不造 P0）。

**优先修复（P2）**：
1. `save.rs:521` + `save.rs:208-216` — 为 `mines_cleared`/`pieces_left` 增上界钳（如 3 / 25 / 合理上限），与 mse/tm 的 `[0,1000]/[0,10000]` 钳位放在同一域净化段；加「脏档 mines_cleared=i32::MAX 拒扛旗」回归。一处同时关闭规则绕过与判据污染。
2. `game60_offline_check.py:50-57` — 从生产常量或基准输出解析回合数，不再把 `10/10/20/0` 与「20 回合上限」写死；或与 Rust `DRAW_TOTAL_MOVES` 建立单一真值源。

次优先（P3）：D3-01（SPEC 补持久化上界）、D10-01（tap 校验 wm override）。已由他轮记真、本轮仅归跨域的 `fuzztest.rs:104`（ROUND_52 D9-06）与 `save.rs:221-222`（ROUND_52 D1-04）不再列入本轮修复清单，避免重复排期。

## 方法论沉淀

- **同视角强制去重**：ROUND_27/ROUND_52 与本轮视角完全相同，其真问题全部按主域登记为跨域重复（含 `save.rs:221-222` 钳位魔数、`fuzztest.rs:104` 容量断言）；本轮只剩 4 条往轮/同视角未记的新数值面，不因"要 100 条"把已记/误报硬标 NEW。
- **撤回优先**：volume 100→0 循环档、260/320ms、N_REPLAY=512、BFS 64、i32::MAX 回绕、`v+0xc` 等 31 条按既有裁定撤回，证据写入结论列。
- **未开域如实**：位宽/运行时溢出、APK 实算、设备触摸与时钟异常共 12 行记未开域，不用静态猜测冒充实测。
- **纪律**：100 候选 = 4 真 + 31 撤回 + 53 跨域重复 + 12 未开域，四类和 = 100；全部带 `文件:行`；P0=0、P1=0、P2=2、P3=2。

---

候选总数=100，真问题=4/撤回误报=31/跨域重复=53/未开域=12。
