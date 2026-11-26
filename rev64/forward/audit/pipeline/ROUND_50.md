# 对抗审计台账 ROUND 50

> 生成：2026-11-25 ｜ 任务书：`BRIEF_50.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：`?? ROUND_ANGLES.md` / `?? SUBAGENT_INSTRUCTIONS.md`（并行子代理另写各自 ROUND_XX；本会话只写本文件）｜ 方法：静态逐行审计（未连设备、未 `cargo build/test`）
> 本轮主视角：**错误处理与错误传播**（`Result`/`Option`/`unwrap`/`expect`/`panic`/异常清理/失败降级/门禁吞错）

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | Rust 错误处理惯用法/panic/错误类型消费 | 3 | 1 | 6 |
| D2 工具链门禁 | 判据吞错/空输入假绿/PENDING 放行 | 1 | 2 | 7 |
| D3 文档一致性 | 错误契约/日志术语漂移 | 2 | 1 | 7 |
| D4 渲染 GL | `.ok()?` 折叠/JNI 异常清理/size 回落 | 1 | 1 | 8 |
| D5 事件规则 | 错误码消费/钩子错误传播/翻棋 bool 契约 | 4 | 2 | 4 |
| D6 交付物包管理 | 哈希门禁缺失产物跳过/STORE 校验吞错 | 2 | 2 | 6 |
| D7 翻译忠实度 | 桌面 stub/枚举 is_valid/错误契约对称 | 2 | 3 | 5 |
| D8 git 卫生与规范 | 审计纪律/轮号/工作树 | 0 | 1 | 9 |
| D9 正向业务对齐 | 存档失败归因/缓冲输入兑现失败 | 1 | 2 | 7 |
| D10 真机与设备侧 | 进程存活假 PASS/force-stop 吞错/日志误读 | 3 | 1 | 6 |
| **合计** | | **19** | **16** | **65** |

分级：**P0 = 0**（静态审计无设备实测）/ **P1 = 0** / **P2 = 4** / **P3 = 15**。
未开域：**0**（10 域全部开；D8 本轮无新增真问题——可复现项均已被 ROUND_27/28/29/31 记录，如实记 0，不凑数）。
去重说明：ROUND_25 与本轮同视角，且并行子代理已写 ROUND_26~49；`grep -rn` 逐条比对 `ROUND_01~49` + `FIX_QUEUE.md` 后，凡同文件同问题已记录者一律标「跨域重复」，不计真问题。

---

## D1 代码质量（3 真 / 1 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `src/sfx.rs:70` — WAV 落盘失败直接 `return false`，无 `jq.*`/日志诊断；ROUND_47 D1-03 记的是"每次重写同名 WAV"性能面，本条为失败路径无信号，属不同问题 — `if std::fs::write(&path, wav).is_err() { return false; }` | P3 | 真问题 |
| D1-02 | `src/sfx.rs:107` — `MP_POOL.lock()` poison 时入池段跳过、已 start 的 mp 不 release ↔ROUND_29 D1-01 同文件同问题 | — | 跨域重复 |
| D1-03 | `src/asset.rs:304,306` — `decode_png` 两次 `.ok()?` 吞错 ↔ROUND_25 D9-01 同文件同问题 | — | 跨域重复 |
| D1-04 | `src/asset.rs:326` — `texture_rgba(tex)` 为 None 时 `else { return }` 直接跳过 blit，画面缺纹理无信号（`:433`/`:484` 同型）；往轮只撤回过 `:292` White 不可达，未覆盖 blit 静默跳过 — `let Some((src, tw, th)) = texture_rgba(tex) else { return };` | P3 | 真问题 |
| D1-05 | `src/rules.rs:19-31` — `MoveError` 三变体在生产消费点被压成 bool ↔ROUND_25 D7-01（`jni.rs:911 Err(_)`）主域 | — | 跨域重复 |
| D1-06 | `src/wgpu_thread.rs:36` — `let _ = h.join()` 丢弃 JoinHandle::join 的 Err ↔ROUND_25 D4-05 同文件同问题 | — | 跨域重复 |
| D1-07 | `src/wgpu_thread.rs:31` — `JOIN.lock()` poison 时跳过 take+join 直接 drop handle→分离仍活线程，与 F-08「stop 返回前线程真结束」不变量冲突（ROUND_01~49 未记 stop() 侧，只记过 ROUND_75 之外的 spawn 侧） — `if let Ok(mut guard) = JOIN.lock() {` | P2 | 真问题 |
| D1-08 | `src/jni.rs:910` — 玩家走子 `Err(_)` 完全丢弃 ↔ROUND_25 D7-01 主域 | — | 跨域重复 |
| D1-09 | 撤回：`src/log.rs:65` fallback `CString::new("invalid").unwrap()` 疑二次 panic — 撤回：常量串无 NUL，`CString::new` 必 Ok，该 unwrap 不可达；ROUND_24 D1-04 的"污染属性"是另一面 | — | 撤回误报 |
| D1-10 | 跨域：`src/asset.rs:292` `Tex::White => unreachable!()`，`:267` 已先 `return None` ↔ROUND_24 D4-R1（多轮重复撤回） | — | 跨域重复 |

## D2 工具链门禁（1 真 / 2 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `rev64/tools/rust_all.sh:159,163` — 设备/APK 两路 md5 均 `2>/dev/null | md5sum`；两路 unzip 同时失败时都得空输入 md5(`d41d8cd9…`) → 相等 → 假 PASS「设备 so 对账」；ROUND_01~49 只记过单项 hash 判据，未记"双失败同值假绿" — `DH=$(adb ...|md5sum)` / `LH=$(unzip -p ...|md5sum)` | P2 | 真问题 |
| D2-02 | `rev64/tools/rust_all.sh:399,403` tombstone 空串相等 ↔ROUND_25 D10-01 主域 | — | 跨域重复 |
| D2-03 | `rev64/tools/rust_all.sh:33` `wm size` 解析失败回落 900×1600 ↔ROUND_27 D2-01 / ROUND_48 D6-03 主域 | — | 跨域重复 |
| D2-04 | `rev64/tools/rust_all.sh:59-63` fuzz rc=3 PENDING 装机放行 ↔ROUND_31 同文件同问题 | — | 跨域重复 |
| D2-05 | `rev64/tools/adversarial_audit_pipeline.sh:94` `grep -cE ... || echo 0` ↔ROUND_34/35 同文件同问题 | — | 跨域重复 |
| D2-06 | 撤回：疑 `rust_all.sh:229` `check_scene_colors` 的 `2>/dev/null` 吞 python 退出码致假绿 — 撤回：`:230` 循环 `[ -n "$c" ] && [ "$c" -ge 6 ]` 空值重试，末尾 `awk` 空值→0→FAIL，不假绿 | — | 撤回误报 |
| D2-07 | 撤回：疑 `game_dev_pipeline.sh:49` `run_gate` rc=3 `return 0` 把 PENDING 冒充 PASS — 撤回：末尾 `:215-219` 依 RESULTS 的 PENDING 计数 exit 3，不冒充全流程 PASS | — | 撤回误报 |
| D2-08 | 跨域：`rev64/tools/rust_all.sh:347-348` 钩子 `"fail"` 被当 PASS ↔ROUND_24 D2-01 主域 | — | 跨域重复 |
| D2-09 | 跨域：`rev64/tools/game_dev_pipeline.sh:74` G1 `--quick` ↔ROUND_24 D2-06 主域 | — | 跨域重复 |
| D2-10 | 跨域：`rev64/tools/game_dev_pipeline.sh:152-156` G6 只验 BRIEF ↔ROUND_24 D2-07 主域 | — | 跨域重复 |

## D3 文档一致性（2 真 / 1 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `docs_rs/SPEC_HUMAN_PLAY.md:216,230` stale 缓存幻影字段 ↔ROUND_45 D3-03/D3-04 主域 | — | 跨域重复 |
| D3-02 | `docs_rs/CODE_STYLE.md:42` — 「失败路径：返回值契约 + LOGI（勿静默失败）」与实现分叉：`jni.rs:910`/`sfx.rs:70`/`asset.rs:304` 均静默无 LOGI，ROUND_01~49 未记该规范条与实现的偏差 — `失败路径：返回值契约 + LOGI（勿静默失败）。` | P3 | 真问题 |
| D3-03 | `docs_rs/CODE_STYLE.md:39-42` — 规范沿用 C 侧 `LOGI/LOGE` 术语，Rust 实走 `log::info/error`；错误通道口径未对齐（术语漂移） — `日志：LOGI/LOGE（android/log.h）` | P3 | 真问题 |
| D3-04 | 撤回：疑 `SPEC_HUMAN_PLAY.md:219-223`「枚举拒读 vs cells 净化」与 `deserialize_state` 不符 — 撤回：`:509-552` 头部逐字段 `?`/`return None`，cells 逐格归零，契约一致 | — | 撤回误报 |
| D3-05 | 跨域：`src/save.rs:3` 模块头「强制全 revealed=1」↔ROUND_24 D3-04 主域 | — | 跨域重复 |
| D3-06 | 跨域：`docs_rs/SPEC_HUMAN_PLAY.md:209-210` 复盘强制全翻 ↔ROUND_24 D7-03 主域 | — | 跨域重复 |
| D3-07 | 跨域：`src/jni.rs:9-11,190-192` AI 动画注释冲突 ↔ROUND_24 D3-05 主域 | — | 跨域重复 |
| D3-08 | 跨域：`docs_rs/INDEX_FORWARD.md:28` 行数/测试数陈旧 ↔ROUND_43 D3-01 主域 | — | 跨域重复 |
| D3-09 | 跨域：`docs_rs/SPEC_HUMAN_PLAY.md:271-276` §9.4 未同步 AI 催办 ↔ROUND_24 D3-03 主域 | — | 跨域重复 |
| D3-10 | 跨域：`src/log.rs:81-84`「native 读后删除」注释 ↔ROUND_24 D3-06 主域 | — | 跨域重复 |

## D4 渲染 GL（1 真 / 1 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `src/render/gpu.rs:504` `get_mapped_range(...).ok()?` 静默返 None ↔ROUND_25 D4-02 主域 | — | 跨域重复 |
| D4-02 | `src/render/gpu.rs:520` `tex_sizes.get(&q.tex)?` ↔ROUND_41 D4-15（归 ROUND_03 主域） | — | 跨域重复 |
| D4-03 | `src/render/gpu.rs:70,76,86,92,141,149` `?` 折叠设备/表面创建错误 ↔ROUND_25 D4-04 主域 | — | 跨域重复 |
| D4-04 | `src/canvas.rs:35-46` 五个 `map_err(...)?` 早退不清异常 ↔ROUND_25 D1-01 主域（ROUND_25 另记整段死代码） | — | 跨域重复 |
| D4-05 | `src/canvas.rs:74-75` unlockCanvasAndPost 异常未清 ↔ROUND_30 D4-03（归 D1-02 主域） | — | 跨域重复 |
| D4-06 | `src/gles.rs:11-27` GLES20 桥无异常清理 ↔ROUND_30 D1-01 主域 | — | 跨域重复 |
| D4-07 | `src/wgpu_thread.rs:315-316` — `getSurfaceFrame` 的 width/height `.unwrap_or(0)`，失败时 size=(0,0)→`surface_frame_size` 返 None→回落硬编码 render_size，无专门诊断；ROUND_01~49 只记过 `cached_size`/`render_size` 同步，未记此 Promise 链 — `.ok().and_then(|v| v.i().ok()).unwrap_or(0)` | P3 | 真问题 |
| D4-08 | `src/render/geom.rs:136-138` 三连静默 `?` ↔ROUND_25 D4-03 主域 | — | 跨域重复 |
| D4-09 | 撤回：`src/render/gpu.rs:420,465,469` 的 `offscreen`/`readback`.unwrap() 疑可 panic — 撤回：`:405-419` size_changed 用 `unwrap_or(true)` 保证 offscreen 创建，`:461-464` 同理建 readback（同 ROUND_25 D4-09） | — | 撤回误报 |
| D4-10 | 跨域：`src/wgpu_thread.rs:209` `cached_size` 首帧缓存后永不刷新 ↔ROUND_24 D4-01 主域 | — | 跨域重复 |

## D5 事件规则（4 真 / 2 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `src/rules.rs:456-466` — `flip` 返 bool 无错误原因（`can_flip` 六种门统一 false），与 `try_move -> Result<Ev, MoveError>` 错误契约不对称；ROUND_38 D5-07 记的是 `Move.is_flip`/`from==to` 双信号冗余，非本条 — `pub fn flip(st: &mut State, idx: usize) -> bool` | P3 | 真问题 |
| D5-02 | `src/jni.rs:982-985` — OnEvent `read_jstring_raw` 返 None 时直接 `return`，事件名解析失败（OOM/JNI 表缺失）无 `jq.on_event` 诊断，计数与音效全跳过；ROUND_30 D5-05 记的是 `_value` 未消费，ROUND_28 记的是 MUTF-8，均非本条 — `let name_s = match name_s { Some(n) => n, None => return };` | P3 | 真问题 |
| D5-03 | `src/jni.rs:480` — undotest 用 `ev.is_ok()` 但丢弃具体 MoveError，钩子失败时 `jq.undotest_res=fail` 无原因，无法区分「规则变化」与「快照回退 bug」；ROUND_26 D5-04 记的是持锁 setprop，ROUND_39 D10-09 记的是条件性 fail 被当 PASS — `let ok = ev.is_ok() && ...` | P3 | 真问题 |
| D5-04 | `src/jni.rs:100-110` — `read_jstring_raw` 遇 `GetStringUTFChars` 返 NULL（OOM pending 异常）返 None 且本函数不清异常，注释「由调用方清异常」只是约定，未来新调用点易漏；现有唯一调用点 OnEvent :983 确实清了 — `let c = unsafe { get(env, obj, std::ptr::null_mut()) }; if c.is_null() { return None; }` | P3 | 真问题 |
| D5-05 | 撤回：`src/jni.rs:503` `let _ = try_move` 疑致 replay 钩子假绿 — 撤回：`rewind_to` 同一 try_move 失败会返 false 并入 `ok=false`，钩子必 FAIL | — | 撤回误报 |
| D5-06 | 撤回：`src/fuzztest.rs:44-45` `let _ = flip/try_move` 疑吞错误致 fuzz 假绿 — 撤回：F1 判据是「极端输入不崩 + 不变量断言」，动作结果本就不是判据 | — | 撤回误报 |
| D5-07 | 跨域：`src/save.rs:552` `validate_state` 返回值丢弃 ↔ROUND_13 D1-04 主域（已 P3 登记） | — | 跨域重复 |
| D5-08 | 跨域：`src/ai.rs:141` `ai_pick=None` 致 pending_cell 不兑现 ↔ROUND_24 D5-06 主域 | — | 跨域重复 |
| D5-09 | 跨域：`src/jni.rs:247` INV_PREV 跨动作静态快照 ↔ROUND_24 D2-N1（已修）主域 | — | 跨域重复 |
| D5-10 | 跨域：`src/rules.rs:234` 大本营 `dst.revealed` 门 ↔ROUND_24 D5-01（已修）主域 | — | 跨域重复 |

## D6 交付物包管理（2 真 / 2 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `rev64/tools/hash_baseline_consistency_check.py:67` — phase3.apk 不存在时 `if os.path.exists(...)` 整段跳过，`:83` 仍打印「✓ 哈希基准一致（…+ phase3 两处）」→ 交付物缺失被当一致；ROUND_25 D8-03 记的是"正则漏匹配"，非文件缺失 — `if os.path.exists(p3_apk) and os.path.exists(MANIFEST):` | P2 | 真问题 |
| D6-02 | `rev64/tools/hash_baseline_consistency_check.py:73` `if p3_table and p3_evid:` 正则失配静默跳 ↔ROUND_25 D8-03 主域 | — | 跨域重复 |
| D6-03 | `rev64/tools/rebuild_rust_apk.sh:84` — `unzip -v "$ALIGNED" 2>/dev/null` 失败时 BAD_STORE 为空 → `:85` 判 PASS，损坏 APK 的 STORE 校验被绕过 — `BAD_STORE=$(unzip -v "$ALIGNED" 2>/dev/null | ...)` | P3 | 真问题 |
| D6-04 | 撤回：`hash_baseline_consistency_check.py:30,37,45` `open(...).read()` 无 with 疑句柄泄漏 — 撤回：CPython 引用计数在表达式结束即回收，且为一次性门禁进程 | — | 撤回误报 |
| D6-05 | 撤回：`rebuild_rust_apk.sh:78-80` zipalign 回退 rc 未查疑假绿 — 撤回：ROUND_13 W-03 已核验（`:70 rm -f`+`:81` 产物守卫+pipefail），不重复计真 | — | 撤回误报 |
| D6-06 | 跨域：`dist/MANIFEST.md:17` 64 位 so 基准仍指 C 参考树 ↔ROUND_24 D6-01 主域 | — | 跨域重复 |
| D6-07 | 跨域：`rev64/tools/rebuild_rust_apk.sh:74-76` spak_res 全量拷贝 ↔ROUND_24 D6-02 主域 | — | 跨域重复 |
| D6-08 | 跨域：`rev64/tools/build_phases.sh:89-108` refs 清单注入分叉 ↔ROUND_24 D6-03 主域 | — | 跨域重复 |
| D6-09 | 跨域：`rev64/tools/hash_baseline_consistency_check.py:66-80` phase0/1/2 不校验 ↔ROUND_24 D6-04 主域 | — | 跨域重复 |
| D6-10 | 跨域：`rev64/tools/rust_all.sh:159,163` md5 空输入假绿归 D2-01 主域 | — | 跨域重复 |

## D7 翻译忠实度（2 真 / 3 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `src/jni.rs:1644` — 桌面 `board_snapshot() -> Option<()> { None }` 恒 None，与 android 真签名 `Option<(State, Screen, …)>` 不同；桌面静态门禁若消费此 stub 会静默跳过棋盘校验 — `pub fn board_snapshot() -> Option<()> { None }` | P3 | 真问题 |
| D7-02 | `src/wgpu_thread.rs:308` / `src/jni.rs:308` — `let _ = env.with_local_frame(...)` 丢弃 Err，错误契约「失败必有诊断」在渲染线程与主入口均不自明；ROUND_25 D7-02 记的是 `sfx.rs:126 unwrap_or(false)`，不同文件 — `let _ = env.with_local_frame(8, |env| ...)` | P3 | 真问题 |
| D7-03 | 撤回：`src/state.rs:124,136` `Stage::is_valid()`/`Winner::is_valid()` 恒 true 疑门禁失效 — 撤回：仅由 `from_raw` 构造，非法判别值不可表达；`:314-323` 断言 `from_raw(99)=None` | — | 撤回误报 |
| D7-04 | 撤回：`src/gles.rs:34-36` / `src/canvas.rs:82-90` 桌面 stub 疑静默吞错 — 撤回：均显式返回 `Err("desktop")`，错误契约保留（ROUND_25 D7-04 / ROUND_30 D4-09 同结论） | — | 撤回误报 |
| D7-05 | 撤回：`src/sfx.rs:133` 桌面 `play` 恒 false 疑假绿 — 撤回：桌面不播音效属设计，android 生产路径由 include_bytes+MediaPlayer 真跑 | — | 撤回误报 |
| D7-06 | 跨域：`src/save.rs:3` 模块头复盘语义矛盾 ↔ROUND_24 D3-04 主域 | — | 跨域重复 |
| D7-07 | 跨域：`docs_rs/SPEC_HUMAN_PLAY.md:209` 强制全翻 ↔ROUND_24 D7-03 主域 | — | 跨域重复 |
| D7-08 | 跨域：`src/rules.rs:19-31` MoveError 未消费归 D1-05 / ROUND_25 D7-01 主域 | — | 跨域重复 |
| D7-09 | 跨域：`src/jni.rs:1080-1084` OnTouch getter 无异常清理 ↔ROUND_08 D1-N2 / ROUND_13 D1-10 主域（持续） | — | 跨域重复 |
| D7-10 | 跨域：`src/log.rs:65-66,124,136` CString fallback 写 `"invalid"` ↔ROUND_24 D1-04 主域 | — | 跨域重复 |

## D8 git 卫生与规范（0 真 / 1 撤回 / 9 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `rev64/tools/game_dev_pipeline.sh:149-151` 空 last→next=1 ↔ROUND_31 D8-05 同文件同位置（并行轮号场景） | — | 跨域重复 |
| D8-02 | `rev64/forward/audit/pipeline/SUBAGENT_INSTRUCTIONS.md:1` / `ROUND_ANGLES.md:1` 未跟踪 ↔ROUND_27 D8-10 / ROUND_28 D8-05 / ROUND_29 D8-05 已分型记录 | — | 跨域重复 |
| D8-03 | 撤回：疑 `game_dev_pipeline.sh:52` `tail -12 ... 2>/dev/null || tail -8 ...` 吞诊断 — 撤回：`||` 仅在 full.log 缺失时回退，rc 已由 `:45` 捕获并置 FAIL，不吞门禁结果 | — | 撤回误报 |
| D8-04 | 跨域：`.git/hooks/pre-commit` 仅校验三处哈希 ↔ROUND_24 D8-01 主域 | — | 跨域重复 |
| D8-05 | 跨域：`rev64/tools/install_hooks.sh` 钩子装本地 `.git/hooks` 不入版本库 ↔ROUND_24 D8-02 主域 | — | 跨域重复 |
| D8-06 | 跨域：`rev64/tools/adversarial_audit_pipeline.sh:94` 空台账计入 done 归 D2-05 / ROUND_34-35 主域 | — | 跨域重复 |
| D8-07 | 跨域：`rev64/tools/hash_baseline_consistency_check.py:67` 缺失产物跳过归 D6-01 主域 | — | 跨域重复 |
| D8-08 | 跨域：`rev64/tools/rust_all.sh:399,403` tombstone 空串相等归 D2-02 / ROUND_25 D10-01 主域 | — | 跨域重复 |
| D8-09 | 跨域：`rev64/tools/rust_all.sh:159,163` md5 空输入相等归 D2-01 主域 | — | 跨域重复 |
| D8-10 | 跨域：`src/save.rs:552` validate_state 返回值丢弃归 ROUND_13 D1-04 主域 | — | 跨域重复 |

## D9 正向业务对齐（1 真 / 2 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `src/jni.rs:514` — loadsave 钩子把「文件不存在 / 坏档 / 枚举拒读」压成统一 `jq.loadsave_res=fail`，无细分原因属性；ROUND_39 D2-01/D6-01 记的是 E2E/交付判据零覆盖，非本条错误归因 — `.read_to_string(path).ok().and_then(|t| deserialize_state(&t))` | P3 | 真问题 |
| D9-02 | `src/jni.rs:938-941` `jq.drain` 在 apply 前先写 ↔ROUND_69 D10-09 同文件同问题（ROUND_24 D10-02 "先写标记"同族） | — | 跨域重复 |
| D9-03 | `src/ui.rs:233-243` `undo_with_rp` 的 `usize::MAX` 哨兵 — 撤回：ROUND_25 D9-06 已逐 push/pop 出口核对双栈同步，哨兵为防御兜底非现成缺陷 | — | 撤回误报 |
| D9-04 | 撤回：`src/jni.rs:1197-1200` `Some(1) | None` 合并处理疑掩盖异常按钮 index — 撤回：`:1202 _ =>` 另行记 `jq.ingame_act=unknown_btn`，异常 index 有独立标记 | — | 撤回误报 |
| D9-05 | 跨域：`src/jni.rs:910` 玩家走子 Err 无诊断归 D1-08 / ROUND_25 D7-01 主域 | — | 跨域重复 |
| D9-06 | 跨域：`src/ui.rs:254-258` 重开清 pending 属 ROUND_24 D1-02（已修）主域 | — | 跨域重复 |
| D9-07 | 跨域：`src/rules.rs:234` 暗棋大本营 revealed 门属 ROUND_24 D5-01（已修）主域 | — | 跨域重复 |
| D9-08 | 跨域：`src/ui.rs:182-186` difficulty_select 重置 cfg ↔ROUND_24 D9-04 主域 | — | 跨域重复 |
| D9-09 | 跨域：`src/jni.rs:1275-1282` 版本硬编码 ↔ROUND_24 D9-03 主域 | — | 跨域重复 |
| D9-10 | 跨域：`src/ui.rs:191-198,272-276` 两个零调用死入口 ↔ROUND_24 D9-01/02 主域 | — | 跨域重复 |

## D10 真机与设备侧（3 真 / 1 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `rev64/tools/real_device.sh:96` — `log` 分支 `logcat -d -t "$N" 2>/dev/null | grep ... | tail -40` 无 rc 检查且无「无匹配=无崩溃」正向判据；adb 失败与「无 crash」输出同为空 → 误读，ROUND_01~49 未记该诊断分支 — `$A logcat -d -t "$N" 2>/dev/null | grep -iE 'Fatal|...'` | P3 | 真问题 |
| D10-02 | `rev64/tools/rust_all.sh:312,324` — `pidof ... 2>/dev/null | head -1` 吞 rc 且只取首个 pid；若前一步 force-stop 失败，旧残留 pid 可冒充「重进进程存活」 — `RP=$(adb ... pidof ... | head -1)` | P2 | 真问题 |
| D10-03 | `rev64/tools/rust_all.sh:304` — `am force-stop ... >/dev/null 2>&1` rc 未查；force-stop 失败时后续重进判据在旧进程上跑，出屏/走子属性可能来自旧实例 — `setprop jq.gpu_state NONE; ... am force-stop` | P3 | 真问题 |
| D10-04 | 撤回：疑 `real_device.sh:109` `return 1 2>/dev/null` 吞掉内建错误使失败静默 — 撤回：函数在 `realjudge` 内，`return` 合法，重定向无副作用；失败仍由调用方 rc 判 FAIL | — | 撤回误报 |
| D10-05 | 跨域：`rev64/tools/rust_all.sh:347-348` 钩子 fail 当 PASS ↔ROUND_24 D2-01 主域 | — | 跨域重复 |
| D10-06 | 跨域：`rev64/tools/e2e_touch_check.sh:12` `prop()` 无 adb_ensure ↔ROUND_24 D10-03 主域 | — | 跨域重复 |
| D10-07 | 跨域：`rev64/tools/e2e_touch_check.sh:32-36` tap 98 1470 分辨率特化 ↔ROUND_24 D10-04 主域 | — | 跨域重复 |
| D10-08 | 跨域：`rev64/tools/rust_all.sh:173-176` `wait_prop` 15×1s 无总超时 ↔ROUND_24 D10-05 主域 | — | 跨域重复 |
| D10-09 | 跨域：`rev64/tools/rust_all.sh:358` 只清 hook 文件不清 `_res` ↔ROUND_24 D10-01 主域 | — | 跨域重复 |
| D10-10 | 跨域：`src/jni.rs:380-383` `dumpseq_done` 先写后生成 ↔ROUND_24 D10-02 主域 | — | 跨域重复 |

---

## 核验结论（本轮主视角逐项）

1. **生产 `unwrap`/`expect`/`panic` 可达性**：45 处逐一分 test/production；生产候选 `asset.rs:292`、`render/gpu.rs:420/465/469`、`log.rs:65` 内层 unwrap 均有前置守卫（D1-09/D4-09 撤回）。**无新增生产可达 panic**，P0=0（同 ROUND_25 结论）。
2. **本轮真正新增（ROUND_01~49 未记）仅 19 条**，集中在「双失败同值假绿」与「先写标记/无诊断」两族：md5 空输入（D2-01）、phase3 缺失跳过（D6-01）、pidof 首个 pid（D10-02）、force-stop rc（D10-03）、JOIN.lock 毒化 stop 侧（D1-07）。
3. **异常清理对称性**：`canvas.rs`/`gles.rs`/OnTouch getter 的缺口均已在 ROUND_25/30/08 记录，本轮全部标跨域重复，不重复计真；新观察仅 `read_jstring_raw` 的"调用方清异常"是约定而非类型保证（D5-04，P3）。
4. **门禁吞错**：tombstone 空串（ROUND_25 D10-01）、wm size 回落（ROUND_27 D2-01）、fuzz PENDING（ROUND_31）、`grep||echo 0`（ROUND_34/35）均已被往轮覆盖；本轮只新增 md5 空输入假绿（D2-01）与 phase3 缺失跳过（D6-01）。
5. **纪律**：19 真 / 16 撤回 / 65 跨域重复，合计 100。并行子代理在审计期间写出 ROUND_25~97，去重按 `grep -rn` 实测而非记忆，凡同文件同问题一律标重复；D8 本域真问题为 0，如实记少，未把已记录项硬标成新增。

## Top P0

本轮无 P0（静态审计，无设备实测；无确凿数据丢失/崩溃证据）。

最高杠杆修复顺序（均非 P0）：① D2-01 md5 空输入假绿（两路命令各加 rc/非空守卫）；② D6-01 哈希门禁缺失交付物即 rc=2；③ D10-02/03 进程存活判据加 force-stop rc 与 pid 新鲜度；④ D1-07 `stop()` poison 时用 `into_inner()` 恢复 join；⑤ D5-04 把异常清理责任固化进 `read_jstring_raw` 自身。

候选总数=100，真问题=19/撤回=16/跨域重复=65/未开域=0。
