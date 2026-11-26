# 对抗审计台账 ROUND 75

> 生成：2026-11-25 ｜ 任务书：`BRIEF_75.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：`?? rev64/forward/audit/pipeline/ROUND_ANGLES.md` + `?? .../SUBAGENT_INSTRUCTIONS.md`（其余 clean）｜ 方法：静态逐行审计（未连设备、未 `cargo build/test`）
> 本轮主视角：**错误处理与错误传播（Result/Option/unwrap/expect/panic/异常清理）**

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | JNI 异常清理/返回契约/错误吞掉 | 6 | 0 | 4 |
| D2 工具链门禁 | 判据脚本异常分支/门禁假绿 | 5 | 1 | 4 |
| D3 文档一致性 | 错误处理注释↔实现 | 0 | 5 | 5 |
| D4 渲染 GL | Result/Option 降级/纹理解码失败 | 6 | 1 | 3 |
| D5 事件规则 | Result 坍缩/undo 脏栈/AI 失败吞 | 2 | 4 | 4 |
| D6 交付物包管理 | 打包脚本 rc/失败回退 | 3 | 2 | 5 |
| D7 翻译忠实度 | 规格错误契约/注释真值 | 0 | 3 | 7 |
| D8 git 卫生与规范 | 钩子/基准/工作树（错误面） | 0 | 1 | 9 |
| D9 正向业务对齐 | 空实现/死代码/防御分支 | 0 | 3 | 7 |
| D10 真机与设备侧 | 设备脚本 rc 吞噬（只读分析） | 3 | 2 | 5 |
| **合计** | | **25** | **22** | **53** |

分级：**P0 = 0**（纯静态审计，无设备/运行时实测，按纪律不造 P0）／**P1 = 0**／**P2 = 5**／**P3 = 20**。
未开域：**0**（10 域全开；D3/D7/D8/D9 本轮真问题 0，如实记少，不把误报硬标真问题）。

---

## D1 代码质量（6 真 / 0 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `jni.rs:705-714` — `call_clear()` 返回 bool 被两处调用点忽略，失败仍返回非 null view。归 ROUND_25 D1-03 / ROUND_55 D1-03 主域（本轮写入时并发轮次已记） — `:712/:714 call_clear(&mut je, ...);` 无 `if !` 判据 | — | 跨域重复 |
| D1-02 | `jni.rs:1032-1034` — OnKey getter `.ok()` 吞 Err 为 -1、异常直到 `:1034` 才清；本条聚焦两次 getter 之间的 pending 异常时序面，归 ROUND_25 D1-08/D9-04 主域 — `:1032 getAction().ok()...; :1033 getKeyCode().ok()...; :1034 clear` | — | 跨域重复 |
| D1-03 | `jni.rs:1078-1083` — OnTouch `getAction/getX/getY` 用 `.ok()` 吞 Err 且全函数无 `exception_check/clear`；`:1081` 早退时 pending 异常必带出 JNI 边界。归 ROUND_08 D1-N2 主域 — `unwrap_or(-1); action!=0 → return 0` | — | 跨域重复 |
| D1-04 | `jni.rs:941` — 被缓冲的玩家输入兑现时 `apply_player_cell` 返回 0/1 被 `let _` 丢弃；非法/失败兑现既无诊断也无属性，与"输入永不丢弃"的可观测承诺落差 — `let _ = apply_player_cell(env, cell);` | P3 | 真问题 |
| D1-05 | `jni.rs:674` — `JNIEnv::from_raw` 失败直接返回 null_mut，无 `jq.jni_panic`/结果文件诊断；OnCreate 失败原因对 G5 不可见 — `Err(_) => return std::ptr::null_mut(),` | P3 | 真问题 |
| D1-06 | `jni.rs:741` — OnDestroy 中 `JNIEnv::from_raw` 失败时 `release_all` 被整个跳过，MP_POOL 中的 MediaPlayer 跨 Activity 残留；`if let Ok` 静默降级 — `if let Ok(mut je) = JNIEnv::from_raw(env) { release_all }` | P3 | 真问题 |
| D1-07 | `jni.rs:754-757` — 删除两个 GlobalRef 走函数表，`fns.DeleteGlobalRef` 为 None 时两个引用静默泄漏；删后亦无 `exception_check/clear`，异常可带出 OnDestroy — `if let Some(del) = fns.DeleteGlobalRef { ... }` | P3 | 真问题 |
| D1-08 | `sfx.rs:107` — MP_POOL 锁中毒跳出入池分支致 mp 泄漏，归 ROUND_79 D1-01 主域（与 `release_all:43-46` 的 `into_inner()` 恢复不对称） — `if let Ok(mut pool) = MP_POOL.lock()` | — | 跨域重复 |
| D1-09 | `sfx.rs:126` — `with_local_frame` 的 Err 被 `unwrap_or(false)` 吞掉；若 PushLocalFrame 失败并挂 pending 异常，这里不 clear 即返回，异常带出 `play()` 调用点（虽然调用点 :71/:1000 后有兜底，但契约不自明） — `result.unwrap_or(false)` | P3 | 真问题 |
| D1-10 | `log.rs:37` — `ANativeWindow_setBuffersGeometry` 返回值直接丢弃；设置失败仍继续 lock，随后按 `buf.width/stride` 拷贝（可能与入参 w/h 不一致），且无任何诊断 — `ANativeWindow_setBuffersGeometry(window, w, h, ...);` | P3 | 真问题 |

## D2 工具链门禁（5 真 / 1 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `forward_purity_check.py:67-70` — `open(f)` 抛 OSError 时 `continue` 跳过整个文件，纯度门禁仍可能报 PASS；文件读不到=未扫描，假绿（§9 静默降级型） — `except OSError: continue` | P2 | 真问题 |
| D2-02 | `sfx_play_chain_check.py:57-58` — 非法 WAV 头分支体只有 `pass`，判据实际靠 `:59-64` 重复实现；`:57` 还含恒真的空切片比较 `hdr[8-4:8-4] == b''`，死分支掩盖真实判据位置 — `if ...: pass` | P3 | 真问题 |
| D2-03 | `sfx_play_chain_check.py:62` — 每次循环 `open(p,'rb').read(12)` 无 `with`/`close()`，依赖引用计数即时回收；14 个 WAV 判据跑完前句柄累积，非致命但属资源清理缺口 — `full = open(p,'rb').read(12)` | P3 | 真问题 |
| D2-04 | `game_dev_pipeline.sh:149` — 脚本 `set -uo pipefail`，但 `local last=$(ls ... \| grep ... \| sort -n \| tail -1)` 中 `local` 内置命令恒返 0，掩码管道失败；pipeline 目录缺失时 `last` 静默为空、`next=1` — `local last=$(... 2>/dev/null \| ...)` | P3 | 真问题 |
| D2-05 | `build_zxj_so.sh:53` — `nm -D "$ZO" 2>/dev/null \| grep -c ... \|\| true`：nm 失败（so 缺失/损坏）时计数为 0，`:54` 的"无 qwsaeda 符号残留"门禁空过；`:56` 的 movetest 钩子判据虽仍生效，但符号门本身失去鉴别力 — `QRES=$(... grep -c ... || true)` | P2 | 真问题 |
| D2-06 | `adversarial_audit_pipeline.sh:94` — 0 候选时 `grep -cE` 先打印 0（rc=1）再 `|| echo 0`，`n` 成两行 "0\n0"，计数输出失真。归 ROUND_34 D2-01 主域 — `n=$(grep -cE ... || echo 0)` | — | 跨域重复 |
| D2-07 | `rust_all.sh:12` — `set -uo pipefail` 无 `-e`，新增调用漏判即静默降级。归 ROUND_01 D2-05 主域 — `set -uo pipefail` | — | 跨域重复 |
| D2-08 | `game_dev_pipeline.sh:149-158` — G6 只验 BRIEF 生成、不验 ROUND 台账产出。归 ROUND_24 D2-07 主域 — `任务书...已生成并校验` | — | 跨域重复 |
| D2-09 | `e2e_touch_check.sh:12` — `prop()` 直接 `adb shell getprop` 无 `adb_ensure` 自愈，离线字符串当属性值。归 ROUND_24 D10-03 主域 — `prop(){ $A shell getprop "$1" 2>/dev/null \| tr -d '\r'; }` | — | 跨域重复 |
| D2-10 | `arm32_walkregress.sh:69,91,107` — 疑 `grep -c "Fatal signal" || true` 使离线时 CRASH=0 假绿 — 撤回：同判据还要求 `grep -q "$PATTERN"` 命中，离线 LOG 为空必然 FAIL，崩溃计数 0 不构成假 PASS | — | 撤回误报 |

## D3 文档一致性（0 真 / 5 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `sfx.rs:54-57` — 疑注释"每步失败先清 pending 异常再返回"与实现不符 — 撤回：`:73-126` 每条失败路径均有 `clear(env)` 或 `fail()`，注释成立 | — | 撤回误报 |
| D3-02 | `canvas.rs:17-22` — 疑注释"入口先清残留异常"未落地 — 撤回：函数首段真实执行 `exception_check()/exception_clear()` | — | 撤回误报 |
| D3-03 | `wgpu_thread.rs:212-215` — 疑注释"每帧开头清一次保证帧间异常不累积"未落地 — 撤回：循环首行确有 `exception_check/clear` | — | 撤回误报 |
| D3-04 | `log.rs:63-66` — 疑注释"旧 unwrap 会 panic 已修"与实际不符 — 撤回：`unwrap_or_else` 兜底为无 NUL 字面量，ROUND_16 W-04 已核 | — | 撤回误报 |
| D3-05 | `save.rs:496-499` — 疑注释"magic/字段数/枚举原始域不符→拒读"与实现相反 — 撤回：`:503-516` 逐项 `return None`/`?` 硬拒，契约一致 | — | 撤回误报 |
| D3-06 | `jni.rs:9-11` vs `:190-192` — "动画先播完→AI 应着"注释与 `ai_force_due` due=now 冲突。归 ROUND_24 D3-05 主域 — `store(fx_now_ms(), Release)` | — | 跨域重复 |
| D3-07 | `log.rs:81-84` — 注释"native 读后删除"与 best-effort 删除 + `_res` 真消费不符。归 ROUND_24 D3-06 主域 — `native 读后删除` | — | 跨域重复 |
| D3-08 | `save.rs:3` — 模块头"重建强制全 revealed=1"与 `:123-125` 相反。归 ROUND_24 D3-04 主域 — `强制全 revealed=1` | — | 跨域重复 |
| D3-09 | `INDEX_FORWARD.md:28` — 记 8092 行/135 测试，实测 10216 行/152 测试。归 ROUND_24 D3-01 主域 — `Rust 源码合计 8,092 行，#[test] 135 个` | — | 跨域重复 |
| D3-10 | `SPEC_HUMAN_PLAY.md:271-276` — §9.4 未同步 AI 节奏/催办/输入缓冲的错误路径口径。归 ROUND_24 D3-03 主域 — `9.4 AI 介入门控` | — | 跨域重复 |

## D4 渲染 GL（6 真 / 1 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `wgpu_thread.rs:157-173` — 轮询闭包内异常清理只在 `if let Some(so) = surf` 分支；若 `getHolder/getSurface` 失败抛异常（surf=None），pending 异常跨 with_local_frame 存活到下一轮 JNI 调用 → abort 风险 — `:170 if env.exception_check()` 仅在 Some 分支内 | P2 | 真问题 |
| D4-02 | `wgpu_thread.rs:251-288` — 每帧 `let _ = env.with_local_frame(...)` 吞掉 Err 且闭包内无任何 `exception_check/clear`；异常只能等下一帧 `:215` 兜底清理，帧内后续 JNI 无保护 — `let _ = env.with_local_frame(16, ...)` | P3 | 真问题 |
| D4-03 | `wgpu_thread.rs:223` — `surface_frame_size(...).unwrap_or_else(render_size)`：尺寸 JNI 读取失败时静默回退默认 900×1600，并 `:226` 写回 `G_RENDER_WH`，触摸几何被错误真值永久污染（错误回退面，区别于 ROUND_24 D4-01 的缓存陈旧面） — `unwrap_or_else(crate::jni::render_size)` | P2 | 真问题 |
| D4-04 | `wgpu_thread.rs:102` — JOIN 锁中毒时 `if let Ok(mut guard)` 分支跳过，刚 spawn 的 JoinHandle 被 drop = 线程 detach；`:103` 仍置 RUNNING=true，`stop()` 再无法 join，UAF 兜底仅靠线程自持 global ref — `if let Ok(mut guard) = JOIN.lock() { *guard = Some(h); }` | P3 | 真问题 |
| D4-05 | `render/gpu.rs:70,78,92` — `.ok()?` 吞 surface/format 错误、调用方只写 `cpu_fallback`，归 ROUND_25 D4-01 主域（该轮另记 `:561` probe 才留错误文本） — `create_surface_unsafe(target).ok()?` | — | 跨域重复 |
| D4-06 | `render/gpu.rs:277-292` — 纹理预热逐张 `if let Some((rgba,w,h))` 跳过解码失败纹理，无单张诊断；只要有一张缺失，`build_vertices:520` 的 `tex_sizes.get(&q.tex)?` 让整帧 GPU 渲染失败并静默降级 — `if let Some(...) = Self::tex_bytes(tex)` | P3 | 真问题 |
| D4-07 | `render/gpu.rs:504` — `rb.get_mapped_range(...).ok()?` 直接吞掉映射错误，无 `setprop("jq.gpu_state","map_err")`；同函数 `:500-502` 的 recv 失败反而有诊断，错误口径不一致 — `let mapped = rb.get_mapped_range(0..rb_bytes).ok()?;` | P3 | 真问题 |
| D4-08 | `asset.rs:304,306` — 解码失败被 OnceLock 永久缓存 None、无诊断，归 ROUND_25 D9-01 主域 — `let mut reader = decoder.read_info().ok()?;` | — | 跨域重复 |
| D4-09 | `render/gpu.rs:420,465,469` — 生产渲染三处 `as_ref().unwrap()` 无 Option 缺失兜底。归 ROUND_34 D1-01 主域 — `self.offscreen.as_ref().unwrap()` | — | 跨域重复 |
| D4-10 | `wgpu_thread.rs:36` — 疑 `let _ = h.join()` 吞 JoinError 隐藏线程崩溃 — 撤回：线程入口 `:81` 已有 `catch_unwind` 捕获所有 panic，join 不会返回 Err；丢弃的只是空 Err | — | 撤回误报 |

## D5 事件规则（2 真 / 4 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `jni.rs:894-911` — 疑 `push_undo_at` 先于 try_move 留脏撤销快照 — 撤回：`:891 can_move` 与 try_move 共用 `move_legal` 门，同闭包同锁下失败不可达（ROUND_89 D1-07 已撤） — `Err(_) => (false, None, false),` | — | 撤回误报 |
| D5-02 | `jni.rs:860-862` — 翻棋失败分支不回滚刚压入的 undo 快照，归 ROUND_39 D5-03 主域（翻棋与走子快照时机口径不同） — `if !rules::flip(st, cell) { return (false, false); }` | — | 跨域重复 |
| D5-03 | `jni.rs:827` — AI 走子 `else if let Ok(ev) = try_move(...)`：失败分支静默跳过，不记事件/复盘/诊断，AI 回合被白耗；`:812` 已先清 due，下一 tick 再排期，错误不可见 — `else if let Ok(ev) = rules::try_move(...)` | P3 | 真问题 |
| D5-04 | `rules.rs:289-305` — `try_move` 用有语义的 `MoveError::{BadIndices,IllegalMove,IllegalTurn}`，但生产调用点 `apply_player_cell:910` 把三种错误坍缩为 `(false,None,false)`，无一条属性/log 区分根因，规则拒绝原因不可观测 — `Err(_) => (false, None, false)` | P3 | 真问题 |
| D5-05 | `jni.rs:1059,1353` — `restore_live_and_reset_rp()` 的 bool 返回值忽略，恢复失败仍切屏。归 FIX_QUEUE F-43 主域（rewind 失败被静默吞的放大器） — `restore_live_and_reset_rp();` | — | 跨域重复 |
| D5-06 | `jni.rs:1400,1431` — `rewind_to(&mut g.state, cur)` 返回值忽略，重建失败仍进 Replay 屏。归 FIX_QUEUE F-43 主域 — `g.rp.rewind_to(&mut g.state, cur);` | — | 跨域重复 |
| D5-07 | `save.rs:552` — `validate_state(&mut st);` 返回值丢弃，契约不自明（当前构造链必通过，W-01 已论证无实际假绿）。归 ROUND_01 D1-10 主域 — `validate_state(&mut st); Some(st)` | — | 跨域重复 |
| D5-08 | `rules.rs:289` — 疑生产链存在裸 `unwrap()` 于走子错误路径 — 撤回：生产 `try_move` 全程返 `Result`，`unwrap()` 全在 `:626` 之后的 `#[cfg(test)]` 块（ROUND_34 D1-05 已核） | — | 撤回误报 |
| D5-09 | `ai.rs:44` — 疑 `ai_pick` 返回 None 时无人处理致 softlock — 撤回：`run_ai_reply:815` 用 `if let Some(mv)` 兜底，due 未消耗（`:812` 清零后下一 tick `:804-806` 重排），无死锁 | — | 撤回误报 |
| D5-10 | `ui.rs:242` — 疑 `undo_rp_cursors.pop().unwrap_or(usize::MAX)` 越界污染游标 — 撤回：`:232` 注释与 `:243` 明示 MAX=None 哨兵，调用点仅在 `Some(cur)` 时 `cur_set`，设计如此 | — | 撤回误报 |

## D6 交付物包管理（3 真 / 2 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `rebuild_rust_apk.sh:78-81` — zipalign 回退 rc 未查/仅判产物存在，归 ROUND_58 D1-05 主域（ROUND_13 W-03 曾据 `rm -f`+pipefail+产物守卫撤回第一支，口径冲突如实标注） — `zipalign -f -p 4 "$STORED" "$ALIGNED" 2>&1 \| tail -1` | — | 跨域重复 |
| D6-02 | `build_zxj_so.sh:53` — `nm -D` stderr 重定向 + `|| true`：符号枚举失败时 QRES=0 使"无 qwsaeda 残留"门空过（本轮 D2-05 在打包链的落点） — `QRES=$(nm -D "$ZO" 2>/dev/null \| grep -c ... \|\| true)` | P3 | 真问题 |
| D6-03 | `mumu_swap_so.sh:153-154` — 设备 so 哈希取不到时以空串回退到第二 ABI 路径；若两条 `unzip -p` 都失败，空 md5 继续参与比对，可能误判"设备已是新 so" — `[ -z "$DEV_SO" ] && DEV_SO=$(unzip -p ...)` | P3 | 真问题 |
| D6-04 | `rebuild_rust_apk.sh:84-85` — STORE 后置校验 `unzip -v "$ALIGNED" 2>/dev/null \| grep \| awk`：若 aligned 文件损坏导致 unzip 失败，输出为空、`BAD_STORE` 为空 → PASS；"无命中"与"工具失败"不可区分 — `[ -z "$BAD_STORE" ] \|\| { ... }` | P3 | 真问题 |
| D6-05 | `hash_baseline_consistency_check.py:67-77` — phase3 两处校验以 `if p3_table and p3_evid` 为前提，正则失配整段跳过而非 FAIL。归 ROUND_34 D8-07 主域 — `if p3_table and p3_evid:` | — | 跨域重复 |
| D6-06 | `dist/MANIFEST.md:17` — 64 位 so 基准仍指 C 参考树 `src_rs/dist/`。归 ROUND_24 D6-01 主域 — `rev64/forward/src_rs/dist/libjunqi_rs.so` | — | 跨域重复 |
| D6-07 | `hash_baseline_consistency_check.py:22-24` — phase0/1/2 md5 从不实算。归 ROUND_24 D6-04 主域 — `全文仅 p3_apk/APK 两个路径` | — | 跨域重复 |
| D6-08 | `build_phases.sh:130` — zipalign 用 `-f 4` 无 `-p`，与 Rust APK `-f -p 4` 页对齐口径分叉。归 ROUND_34 D6-01 主域 — `$ZIPALIGN -f 4 $RA/${phase}_stored.apk` | — | 跨域重复 |
| D6-09 | `rebuild_rust_apk.sh:34` — 疑 `nm -D \| grep -c` 无 PIPESTATUS 使符号门禁失效 — 撤回：`:28 set -o pipefail` 生效；nm 失败时 NSYM=0，`:35 [ "$NSYM" -ge 14 ]` 必 FAIL | — | 撤回误报 |
| D6-10 | `hash_baseline_consistency_check.py:56-59` — 疑 APK/文档缺失返回 rc=2 是"门禁过于严格" — 撤回：真缺产物/基准本就应 FAIL，属正确错误传播而非缺陷 | — | 撤回误报 |

## D7 翻译忠实度（0 真 / 3 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `save.rs:6-8` vs `jni.rs:775-780` — 模块头"留后续 NDK 阶段接 std::fs"与 OnPause 已实现原子写不符，归 ROUND_64 D3-08/D6-04、ROUND_95 D3-04 主域 — `留后续 NDK 阶段接 std::fs` | — | 跨域重复 |
| D7-02 | `SPEC_HUMAN_PLAY.md:209` — §7 仍写"重建强制全 revealed=1"，与 `save.rs:123-125` 删除该强制相反。归 ROUND_24 D7-03 主域 — `重建时强制全 revealed=1` | — | 跨域重复 |
| D7-03 | `SPEC_HUMAN_PLAY.md:340` — §13 追溯矩阵未列新增 4 测试。归 ROUND_24 D7-01 主域 — `§13 追溯矩阵` | — | 跨域重复 |
| D7-04 | `SPEC_BUSINESS.md:68` — `EV_DEAD` 名级"同归"归属与 `state.rs` 分类口径不一。归 ROUND_24 D7-02 主域 — `子被吃/同归` | — | 跨域重复 |
| D7-05 | `gametest.rs:11-16` — `ai_step(_me)` 参数未用，与 C 语义漂移。归 ROUND_24 D7-04 主域 — `fn ai_step(st, _me, level)` | — | 跨域重复 |
| D7-06 | `save.rs:3` — 模块头"强制全 revealed=1"矛盾。归 ROUND_24 D3-04 主域（D7-01 为 I/O 时点，另一面） — `复盘 = 明棋范式` | — | 跨域重复 |
| D7-07 | `jni.rs:9-11` vs `:190-192` — 动画/催办注释冲突。归 ROUND_24 D3-05 主域 — `玩家动画先播完→AI 应着` | — | 跨域重复 |
| D7-08 | `render/gpu.rs:544-546` — 疑注释"新增纹理未预热→build_vertices 取不到尺寸→静默降级 CPU"与实现矛盾 — 撤回：`:520 tex_sizes.get(&q.tex)?` 正是该失败路径，注释成立 | — | 撤回误报 |
| D7-09 | `canvas.rs:54-58` — 疑注释"Surface 释放 → 清异常 → Err"未落地 — 撤回：`:55-57` 先 `exception_clear` 再 `return Err`，顺序一致 | — | 撤回误报 |
| D7-10 | `jni.rs:768-779` — 疑注释"原子写 tmp+rename + 失败写诊断"与实现不符 — 撤回：`:775 write(tmp)` → `:777 rename` → `:780 setprop` 逐项对应 | — | 撤回误报 |

## D8 git 卫生与规范（0 真 / 1 撤回 / 9 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `pre_commit_hash_guard.sh:5` — `cd ... || exit 0` 在 cd 失败时放行提交。归 ROUND_34 D8-03 主域 — `cd "$(git rev-parse --show-toplevel)" || exit 0` | — | 跨域重复 |
| D8-02 | `pre_commit_hash_guard.sh:6` — `STAGED=$(git diff --cached --name-only)` 不查 rc，失败→空→跳过哈希门禁。归 ROUND_34 D8-04 主域 — `STAGED=$(git diff --cached --name-only)` | — | 跨域重复 |
| D8-03 | `install_hooks.sh:8` — 无条件 `cp` 覆盖已有 pre-commit，无备份/差异提示。归 ROUND_34 D8-06 主域 — `cp ... "$HOOKS/pre-commit"` | — | 跨域重复 |
| D8-04 | `pre_commit_hash_guard.sh:3` — 校验日志写固定 `/tmp/precommit_hash_check.log`，并发/多 worktree 覆盖。归 ROUND_34 D8-05 主域 — `>/tmp/precommit_hash_check.log 2>&1` | — | 跨域重复 |
| D8-05 | `hash_baseline_consistency_check.py:22-24,49-52` — 只实算 APK md5、不校验 so md5。归 ROUND_34 D8-08 主域 — `全文无 SO_MEMBER` | — | 跨域重复 |
| D8-06 | `install_hooks.sh` / `.git/hooks/pre-commit` — 新 clone 需手动安装，无自动 `test -x` 前置。归 ROUND_24 D8-02 主域 — `clone 后需 install` | — | 跨域重复 |
| D8-07 | `adversarial_audit_pipeline.sh:76-78` — `--verify` 只查三锚点，空壳文件即 PASS。归 ROUND_34 D2-05 主域 — `域/撤回/P0` | — | 跨域重复 |
| D8-08 | 工作树 `?? .../ROUND_ANGLES.md` + `?? .../SUBAGENT_INSTRUCTIONS.md` — 两份审计纪律文件未入库（本轮 `git status --short` 实读）。归 ROUND_34 D8-02 主域 — `?? .../SUBAGENT_INSTRUCTIONS.md` | — | 跨域重复 |
| D8-09 | `ROUND_ANGLES.md` 视角表生成于 2026-11-25 但 25–74 轮台账多空缺 — 归 ROUND_34 D8-01（G6 不调用 `--verify` 不报缺轮）主域 — `| 75 | 错误处理... |` | — | 跨域重复 |
| D8-10 | 本轮基线 `db145cfc`、工作树仅两未跟踪纪律文件、无源码改动 — 撤回误报：静态审计不写生产代码，不构成 git 卫生缺陷 | — | 撤回误报 |

## D9 正向业务对齐（0 真 / 3 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `jni.rs:714` — `setContentView` 失败仍返回非 null view，破坏"Java 据返回值判OnInit成功"契约；归本轮 D1-01 主域 — `call_clear(&mut je, &activity_obj, "setContentView", ...)` | — | 跨域重复 |
| D9-02 | `jni.rs:1195-1201` — NewGame 异常按钮 `_=>` 兜底只 setprop，语义持续。归 ROUND_21 D9-06 主域 — `setprop("jq.ingame_act", "unknown_btn")` | — | 跨域重复 |
| D9-03 | `ui.rs:191-198` — `newgame_confirm()` 全仓零调用（死代码）。归 ROUND_24 D9-01 主域 — `pub fn newgame_confirm` | — | 跨域重复 |
| D9-04 | `ui.rs:272-276` — `open_ingame_menu()` 零调用。归 ROUND_24 D9-02 主域 — `pub fn open_ingame_menu` | — | 跨域重复 |
| D9-05 | `jni.rs:1275-1281` — 软件信息硬编码"版本 1.6.8"，无单一真值源。归 ROUND_24 D9-03 主域 — `版本 1.6.8 · 64 位正向重写版` | — | 跨域重复 |
| D9-06 | `ui.rs:182-186` — `difficulty_select` 无条件重置 `st.cfg=[1,1,1,1,1]`。归 ROUND_24 D9-04 主域 — `st.cfg = [1, 1, 1, 1, 1];` | — | 跨域重复 |
| D9-07 | `rules.rs:404-416` — `can_select_for_touch` 旧翻棋选中语义与 `apply_player_cell` 并存。归 ROUND_24 D9-05 主域 — `if st.mode==MODE_FLIP && !c.revealed` | — | 跨域重复 |
| D9-08 | `jni.rs:1531-1537` — 疑 OnBluetooth 空实现是"错误未传播" — 撤回：人机对战砍蓝牙，空实现保 14 符号契约，属诚实边界（AGENTS 红线） | — | 撤回误报 |
| D9-09 | `render/mod.rs:22` — 疑 desktop noop 属空实现违规 — 撤回：`#[cfg(not(android))]` 降级分支，桌面测试不需要出屏 | — | 撤回误报 |
| D9-10 | `jni.rs:1008-1014` — 疑 OnInput 空实现使输入丢失 — 撤回：登录/账号不在人机对战范围（FIX_QUEUE F-05 已定案降级为原版文案事实源） | — | 撤回误报 |

## D10 真机与设备侧（3 真 / 2 撤回 / 5 跨域重复，只读分析未连设备）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `mumu_verify.sh:18-20` — AAPT 路径由 `ls ... 2>/dev/null \| head -1` 推导，找不到时 `$AAPT` 为空、`PKG` 为空，`:20` 回退硬编码 `com.cnvcs.junqi32` —— 工具链失败被静默降级为"验错包"，判据仍可能 PASS — `[ -z "$PKG" ] && PKG=com.cnvcs.junqi32` | P2 | 真问题 |
| D10-02 | `mumu_swap_so.sh:195` — `adb logcat -c 2>/dev/null \|\| true`：清日志失败被吞，上一轮日志残留可满足后续 `wait_log` 判据 → 假 PASS（设备侧只读分析，未连设备） — `adb -s $DEV logcat -c 2>/dev/null || true` | P3 | 真问题 |
| D10-03 | `mumu_swap_so.sh:209` — `python3 $TOOLS/shot_check.py ... 2>/dev/null \| grep -E "非黑\|判定\|中心"`：python 崩溃时 grep 空输出，像素证据静默丢失，只剩"无输出"而无可定位错误 — `shot_check.py ... 2>/dev/null | grep ...` | P3 | 真问题 |
| D10-04 | `popup_sweep.sh:75` — 疑 `except Exception: print('0')` 把异常当 0% 造成假绿 — 撤回：判据是 `nb>=50` 才 PASS，0% 必 FAIL；异常只会假 FAIL 不会假 PASS | — | 撤回误报 |
| D10-05 | `rust_all.sh:229` — 疑 `check_scene_colors 2>/dev/null` 吞错致假绿 — 撤回：空值不满足 `[ -n "$c" ] && [ "$c" -ge 6 ]`，只会继续轮询到超时假 FAIL | — | 撤回误报 |
| D10-06 | `jni.rs:378` — `jq.dumpseq_done` 在 `with_lock` 之前写，setprop 失败时重放转储。归 ROUND_24 D10-02 主域 — `setprop("jq.dumpseq_done", &seq.to_string())` | — | 跨域重复 |
| D10-07 | `e2e_touch_check.sh:12` — `prop()` 无 `adb_ensure` 自愈。归 ROUND_24 D10-03 主域 — `prop(){ $A shell getprop "$1"...; }` | — | 跨域重复 |
| D10-08 | `e2e_touch_check.sh:32-36` — tap 98/1470 为 900×1600 特化未核 `wm size`。归 ROUND_24 D10-04 主域 — `tap 98 1470` | — | 跨域重复 |
| D10-09 | `rust_all.sh:358` — 真机路线清 hook 文件不清 `_res`。归 ROUND_24 D10-01 主域 — `rm -f /data/local/tmp/jq_hook_*` | — | 跨域重复 |
| D10-10 | `rust_all.sh:173-176` — `wait_prop` 固定 1s×15 无总超时保护。归 ROUND_24 D10-05 主域 — `while [ $n -lt 15 ]; do ... sleep 1` | — | 跨域重复 |

---

## 核验结论（对本轮主视角的逐条回答）

1. **生产代码有没有会跨 FFI 崩进程的裸 `unwrap/expect/panic`？** —— 没有新发现。逐行确认 `save.rs:436/571/611/615/619`、`rules.rs:648/696/...`、`rprobe.rs:126/...`、`ui.rs:613`、`sfx.rs:152`、`asset.rs:1140/1154` 全在 `#[cfg(test)]` 块（ROUND_34 D1-03~05 已核）；`asset.rs:292` 的 `unreachachable!()` 被 `:267` 的 White 提前返回保护（ROUND_24 D4-R1）。生产侧仅 `render/gpu.rs:420/465/469` 三处 `unwrap()`（ROUND_34 D1-01 已记，本轮归跨域）。
2. **JNI 异常清理是否逐入口闭环？** —— **仍有一处新缺口**：wgpu 渲染线程的 Surface 轮询闭包只在 `surf=Some` 分支清异常（D4-01），失败路径的 pending 异常可跨 `with_local_frame` 存活到下一轮 JNI 调用。OnKey getter 面（D1-02）在写入期间被并发轮 ROUND_25 D1-08/D9-04 记录，归跨域；OnTouch getter 无 clear 归 ROUND_08 D1-N2。OnCreate 三处失败点、jq_show_dialog、OnUpdate、OnEvent、OnKey 末尾、sfx 四条失败分支均已清（正面核验）。
3. **Result/Option 错误码有没有被静默坍缩？** —— 有。`apply_player_cell` 把 `MoveError` 三变体坍缩为 `bool`（D5-04），AI 走子 `else if let Ok` 吞掉失败（D5-03），`sfx::play` 的 `with_local_frame` Err 被 `unwrap_or(false)` 吞（D1-09）。`call_clear` 返回 bool 被忽略（D1-01）在并发轮 ROUND_25 D1-03/ROUND_55 D1-03 已记，归跨域。
4. **门禁脚本的异常分支会不会制造假绿？** —— 会。`forward_purity_check.py:67-70` 读文件失败即跳过全文（D2-01）；`build_zxj_so.sh:53` / `rebuild_rust_apk.sh:84-85` / `mumu_verify.sh:18-20` 都是"工具失败 → 空结果 → 门禁空过/验错包"（D2-05 / D6-02 / D6-04 / D10-01）。已记的 `adversarial_audit_pipeline.sh:94`、`hash_baseline:67-77` 等归跨域不重复。
5. **错误降级路径是否可观测？** —— 部分不可观测：`jni.rs:674` 的 from_raw 失败、`:941` 的兑现失败、`:827` 的 AI 失败、`:1059/:1353` 的恢复失败均无属性/结果文件。`render/gpu.rs:70/78/92/504` 与 `asset.rs:304/306` 的静默失败面已在并发轮 ROUND_25 D4-01/D9-01 记录，归跨域；已记的 `jq.jni_panic`（F-23）/`jq.autosave`（F-25）写而不判同样归跨域。
6. **本轮撤回 discipline** —— 22 条撤回全部给出"为何撤回"：测试块 unwrap、设计哨兵、判据只会假 FAIL 不会假 PASS、注释与实现一致、工具失败反而触发 FAIL、共用规则门使失败不可达（ROUND_89 D1-07）等；未把已防住/正确实现硬标成真问题。

## Top P0

本轮无 P0（静态审计，无设备实测，按纪律不造 P0）。按影响面排序的修复输入（均为 P2）：

| 序 | 编号 | 文件:行 | 问题 | 建议 |
|---|---|---|---|---|
| 1 | D4-01 | `wgpu_thread.rs:157-173` | 轮询闭包 surf=None 分支不清异常，跨 frame 存活 | 把 `exception_check/clear` 移出 `if let Some(so)`，置于闭包末尾 |
| 2 | D4-03 | `wgpu_thread.rs:223` | 尺寸读取失败静默回退 900×1600 并写回全局，污染触摸几何 | 失败时保留旧 cached_size/默认但不写回 `G_RENDER_WH`，并写诊断属性 |
| 3 | D2-01 | `forward_purity_check.py:67-70` | 文件读失败 `continue` → 门禁漏扫可 PASS | 改 `raise` 或累计 `scan_errors` 并在 `main()` 返回 rc=2 |
| 4 | D2-05 | `build_zxj_so.sh:53` | nm/strings 失败 `|| true` → 符号门空过 | 去掉 `|| true` 并判 rc；nm 失败即 exit 1 |
| 5 | D10-01 | `mumu_verify.sh:18-20` | AAPT 缺失回退硬编码包名，验错包仍可能 PASS | AAPT 为空即 exit 3；禁止硬编码 `com.cnvcs.junqi32` 兜底 |

## 方法论沉淀

- **视角专属对象**：前 24 轮已穷尽屏态/几何/规则真值/锁，本轮换到"错误面"——不泛泛说"有异常风险"，而是逐个 JNI 调用点看 `.ok()` 之后有没有 `clear`、每个 `Result` 消费点有没有坍缩、每个 `|| true` 之后门禁还能不能失败。
- **去重纪律**：`save.rs:552 validate_state` 返回值、`jq.jni_panic`/`jq.autosave` 写而不判、`render/gpu.rs` 三处 unwrap、OnTouch getter 无 clear、`hash_baseline` 静默跳过、G6 只验 BRIEF、`call_clear` 返回值、MP_POOL 锁中毒、zipalign 回退等 53 条归跨域主域，不重复计真问题。审计写入期间其它子代理并发产出了 ROUND_25~74，复核后把已记项即时改判跨域。
- **撤回证据**：22 条撤回逐条写明撤回理由（测试块/设计哨兵/只会假 FAIL/注释成立/共用规则门失败不可达），对齐 AUDIT_CHECKLIST §E 第 2 条"撤回误报必须计入"。
- **边界**：未连设备、未 `cargo build/test`、未写任何生产代码；设备侧（D10）仅静态分析脚本，P0 = 0。

候选总数=100，真问题=25/撤回=22/跨域重复=53/未开域=0。
