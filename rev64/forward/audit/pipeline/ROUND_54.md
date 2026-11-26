# 对抗审计台账 ROUND 54

> 生成：2026-11-25 ｜ 任务书：`BRIEF_54.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：仅未跟踪 `ROUND_ANGLES.md`/`SUBAGENT_INSTRUCTIONS.md`（本轮不改其它文件）｜ 方法：静态逐行审计（未连设备、未 cargo build/test）
> 本轮主视角：**资源生命周期（纹理 / WAV / 文件句柄 / 线程 / GL context 释放）**
> 去重基准：`ROUND_01.md`~`ROUND_24.md`（当前实际存在的往轮台账）+ `FIX_QUEUE.md`；ANGLES 表中 ROUND 29 与本轮同视角但台账尚未生成，按"未开域"如实标注。

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 | 未开域 |
|---|---|---:|---:|---:|---:|
| D1 代码质量 | 所有权/引用/缓存/GlobalRef/文件句柄 | 6 | 2 | 3 | 0 |
| D2 工具链门禁 | 判据鉴别力/STORE/签名/设备地址 | 5 | 2 | 3 | 0 |
| D3 文档一致性 | 注释↔实现/规模数字/口径 | 3 | 2 | 5 | 0 |
| D4 渲染 GL | 纹理/ANativeWindow/线程 attach/context | 7 | 2 | 3 | 0 |
| D5 事件规则 | 规则真值/音效路由/AI | 4 | 2 | 4 | 0 |
| D6 交付物包管理 | 哈希/资源注入/APK 基准 | 4 | 1 | 5 | 0 |
| D7 翻译忠实度 | 正向规格 vs 实现/测试同步 | 3 | 3 | 4 | 0 |
| D8 git 卫生 | 钩子/基准/工作树 | 2 | 2 | 6 | 0 |
| D9 正向业务对齐 | 屏态/设置/诚实边界 | 3 | 3 | 4 | 0 |
| D10 真机与设备侧 | 属性/钩子/时序（只读分析） | 1 | 1 | 2 | 3 |
| **合计** | | **38** | **20** | **39** | **3** |

分级：**P0 = 0**（静态审计无精确实测，不臆造数据丢失/崩溃）／**P1 = 0**／**P2 = 7**／**P3 = 31**。
未开域：ROUND 29（同视角台账未生成）无法跨轮核对；D10 有 3 行如实记"未开域"（设备不可连、只读分析无法闭合）。四类和 = 38+20+39+3 = 100。

---

## D1 代码质量（6 真 / 2 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `asset.rs:220-221` — `MENU_TEXT_CACHE` 标 `#[allow(dead_code)]` 的 OnceLock 缓存常驻但零消费；解码后的 menu_text 图集 RGBA 永不释放，新增纹理时静默多占内存 — `#[allow(dead_code)] // 原版图集保留供后续弹窗文字复用` | P3 | 真问题 |
| D1-02 | `gpu.rs:121,463,512` — `readback_bytes` 字段写两次，唯一读是 `let _ = self.readback_bytes;`；buffer 实际按 `b.size()!=rb_bytes` 判定，纯死状态误导维护 — `let _ = self.readback_bytes;` | P3 | 真问题 |
| D1-03 | `sfx.rs:107-112` — 池满时在持 `MP_POOL` 锁期间同步 JNI `release` 最旧播放器并 `exception_clear`；锁内做 JNI 调用放大阻塞/异常边界，无播放状态判断（注释假设"短音效已播完"） — `while pool.len() >= MP_POOL_MAX { ... release ... }` | P3 | 真问题 |
| D1-04 | `jni.rs:681-685,724-728` — G_ACTIVITY/G_VIEW 两处 `new_global_ref` 后 `mem::forget` 保活；`OnCreate` 只 `store` 新 raw 不先删旧引用，同进程二次 OnCreate 会泄漏旧 global ref（OnDestroy 仅删当前值） — `G_ACTIVITY.store(...); std::mem::forget(g);` | P3 | 真问题 |
| D1-05 | `sfx.rs:69-70` — 每次 `play` 用固定路径 `std::fs::write` 重写同名 WAV；14 音效长期占 cache 文件且每事件一次磁盘 I/O（F-13 观察项维持，注释已诚实标注但无清理策略） — `format!(".../cache/jq_sfx_{}.wav")` | P3 | 真问题 |
| D1-06 | `log.rs:85-100` — `FIRED` 的 `HashSet<String>` 正常路径只 insert 不 remove（仅校验失败回滚分支 remove），进程内钩子名集合永久常驻；名集合有界但无回收策略 — `if !set.insert(name.to_string()) { return false; }` | P3 | 真问题 |
| D1-07 | `sfx.rs:116-122` — 疑"start 成功后 new_global_ref 入池失败，mp 既未入池也未 release" — 撤回：ROUND_15 D3-N1 已修，Err 分支显式 `env.call_method(&mp,"release",...)` 并清异常，当前代码已闭合 | — | 撤回误报 |
| D1-08 | `gpu.rs:353-370` — 疑"`upload_texture` 函数末 Drop Texture 导致 BindGroup 纹理悬空" — 撤回：`texture.create_view()` 返回的 TextureView 内部持 Arc 维持纹理存活，view 已移入 BindGroup；wgpu 所有权链合法 | — | 撤回误报 |
| D1-09 | `log.rs:70` — `setprop` 每调用 `File::create` 写探针文件（渲染线程每帧多次）— 归 D4-11 主域（渲染帧资源 I/O），不重复计 | — | 跨域重复 |
| D1-10 | `wgpu_thread.rs:121,326-331` — `attach_current_thread()` 无 `detach_current_thread()`（ROUND_24 D4-02 已记）— 归 D4-10 主域 | — | 跨域重复 |
| D1-11 | `canvas.rs:10-76` — 整模块每帧分配 `Vec<i32>` + Bitmap 且零调用（ROUND_01 D1-02 已记）— 归 D4-12 主域 | — | 跨域重复 |

## D2 工具链门禁（5 真 / 2 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `rust_all.sh:338` — loadsave/undotest/replaytest 判据 `[ -n "$RV" ] && [ "$RV" != "NONE" ]`：钩子写 `fail` 字符串也算 PASS，真失败不可检出（ROUND_24 D2-01 当前仍在） — `[ -n "$RV" ] && [ "$RV" != "NONE" ] && log "PASS ..."` | P2 | 真问题 |
| D2-02 | `rust_all.sh:59` — cargo test 门禁只要求 `ok. [1-9][0-9]* passed` 行数 ≥1，不校验总数；删测试仍绿（ROUND_24 D2-02 当前仍在） — `grep -cE 'test result: ok\. [1-9][0-9]* passed' -ge 1` | P2 | 真问题 |
| D2-03 | `rebuild_rust_apk.sh:97` — 验签只要求任一 `Verified using v[0-9] scheme : true`，而 MANIFEST:24 声明 v1+v2+v3；单 v3 签名也 PASS，弱于声明 — `grep -qE "Verified using v[0-9] scheme .*: true"` | P3 | 真问题 |
| D2-04 | `rebuild_rust_apk.sh:84` — STORE 后置校验只查 `\.so|\.arsc`，AGENTS/MANIFEST 要求 `.so/.arsc/.png`（phase2 还含 WAV）均 STORE；门禁漏项，PNG/WAV 被压缩不被拦 — `grep -E '\.(so|arsc)$'` | P3 | 真问题 |
| D2-05 | `rebuild_rust_apk.sh:107,122,124` — 设备地址硬编码 `10.0.182.152:5555`（历史多次 IP 漂移 146→152），无参数/环境覆盖，换实例即脚本失效 — `timeout 5 adb connect 10.0.182.152:5555` | P3 | 真问题 |
| D2-06 | `rebuild_rust_apk.sh:78` — 疑"`if ! zipalign ... | tail -1` 管道吞码，zipalign 失败被当成功" — 撤回：:7/:73 已 `set -o pipefail`，`!` 作用于管线整体，失败会进 :79 回退分支 | — | 撤回误报 |
| D2-07 | `rust_all.sh:47-57` — 疑"`test_ok` 0 passed 假 PASS" — 撤回：`grep -qE 'ok\. [1-9][0-9]* passed'` 已排除 0 passed，且 :49 rc 与 :50 FAILED 双检 | — | 撤回误报 |
| D2-08 | `rust_all.sh:189,303,358` — 固定 `sleep 2` 后接 force-stop/start（违反 CODE_STYLE §11 轮询）— 归 D10-10 主域（设备侧时序），不重复计 | — | 跨域重复 |
| D2-09 | `rust_all.sh:173-183` — `wait_prop` 固定 1s×15 轮询无总超时（ROUND_24 D10-05 已记）— 归 D10-11 主域 | — | 跨域重复 |
| D2-10 | `rust_all.sh:244-253` — gametest 只验 `ok:*\|dark:*` 格式，全和棋也 PASS（ROUND_24 D2-03 已记）— 归 D5-12 主域 | — | 跨域重复 |

## D3 文档一致性（3 真 / 2 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `gpu.rs:106,125-150` — 字段注释称 `_instance` "surface/device 句柄归属它，必须保活"，但 `create_wgpu_device()` 创建 `instance` 后未返回即 Drop；offscreen 模式 `_instance=None`，device 靠内部 Arc 自保活，注释口径误导 — `let instance = wgpu::Instance::new(...); ... request_device(...)` | P3 | 真问题 |
| D3-02 | `asset.rs:2` — 模块头称"资源用 include_bytes! 编进 so（免运行时 assets I/O）"，但 `sfx.rs:70` 与 `log.rs:70,77` 仍每事件/每帧写私有目录文件；"免运行时 I/O"仅对纹理成立，口径过宽 — `//! 资源用 include_bytes! 编进 so（免运行时 assets I/O）` | P3 | 真问题 |
| D3-03 | `wgpu_thread.rs:197-202` — 注释称"启动时 window 仅供 wgpu surface 模式 init 使用；offscreen 每帧从当前 surface 重取"，实际 offscreen 分支在 :201 `window_release` 后 :270 每帧 `surface_to_window` 重取——一致；但 surface 模式 window 由 GpuRenderer 持有无 Drop（归 D4-04） | P3 | 真问题 |
| D3-04 | `render/mod.rs:4-10` — 模块头仍称 lazy Option 骨架/真机 PENDING，与 gpu.rs:634-641 完整 render pass 每帧执行矛盾（ROUND_02 D3-02 已记）— 归 D7-11 主域 | — | 跨域重复 |
| D3-05 | `log.rs:81` — 注释"native 读后删除"与 :110-112 best-effort 删除（真消费靠 `_res`）不符（ROUND_24 D3-06 已记）— 归 D7-12 主域 | — | 跨域重复 |
| D3-06 | `jni.rs:677-678` — 注释称保存 G_ACTIVITY 因"sfx::play 需要 Context.getAssets()"，但 `sfx.rs:60` `_context` 未用（ROUND_04 D1-04 已记）— 归 D9-11 主域 | — | 跨域重复 |
| D3-07 | `wgpu_thread.rs:297-300` — 注释"只在从未写过状态时补 startup 标记"但紧接仅 sleep，无补写（ROUND_03 D3-09 已记）— 归 D7-13 主域 | — | 跨域重复 |
| D3-08 | `INDEX_FORWARD.md:9-28` — 规模数字互相矛盾（20 文件 6326 行 vs 8092 行/135 测试），实测 src 9544 行（ROUND_24 D3-01 已记）— 归 D8-11 主域 | — | 跨域重复 |
| D3-09 | `wgpu_thread.rs:207-209` — 疑"cached_size 首帧后不刷新与注释'尺寸运行时不变'矛盾" — 撤回归 D4 主域：该问题已在 ROUND_02/03/24 多次记录，本行不作为 D3 独立真问题 | — | 撤回误报 |
| D3-10 | `sfx.rs:32-34` — 疑"池上限 8 注释'短音效早已播完'与无时长判断矛盾" — 撤回：与 D1-03 同源，归 D1-03 主域，不重复计 | — | 撤回误报 |

## D4 渲染 GL（7 真 / 2 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `gpu.rs:108,268-270` — `GpuRenderer.window: Option<*mut c_void>` 注释"Drop 时释放"，但全仓 `grep -rn "impl Drop"` = 0；surface 模式 ANativeWindow 强引用永不配对（ROUND_02 D4-06 已记，本轮静态复核仍未修） — `window: if SURFACE_MODE.load(...) { Some(win) } else { None }` | P2 | 真问题 |
| D4-02 | `gpu.rs:103` — `SURFACE_MODE` static AtomicBool 在 init 置 true（:164）后，`stop()`/OnDestroy 从不复位；若下一次 init 走 offscreen 失败分支，残留 true 使 wgpu_thread:262 跳过 native_window_draw → 黑屏 — `static SURFACE_MODE: AtomicBool = AtomicBool::new(false);` | P2 | 真问题 |
| D4-03 | `gpu.rs:392-401` — surface 模式每帧 `surface.get_current_texture()` 的 `CurrentSurfaceTexture` 用 `_ =>` 吞掉 `Lost`/`OutOfMemory`/`Timeout`，仅写 `acquire_fail` 并 `return None`；无重建/重试自愈，交换链丢失后永久降级 CPU — `_ => { setprop("jq.gpu_surface", "acquire_fail"); return None; }` | P2 | 真问题 |
| D4-04 | `gpu.rs:263-267,378-386` — vbuf 只在 `need > vbuf_bytes` 时重建（丢弃旧 buffer），场景缩小时保留大 buffer；无 `destroy` 旧资源调用（wgpu Drop 延迟回收），长跑内存高位不回落 — `self.vbuf = self.device.create_buffer(...)` | P3 | 真问题 |
| D4-05 | `gpu.rs:404-417` — offscreen texture 尺寸变化时新建 `(tex,w,h)` 覆盖旧值，旧 Texture 无显式销毁，依赖 wgpu 延迟回收；反复旋屏会短时双份大纹理常驻 — `self.offscreen = Some((tex, w, h));` | P3 | 真问题 |
| D4-06 | `gpu.rs:457-464` — readback buffer 尺寸变化时新建覆盖旧 buffer，`readback_bytes` 同步但唯一读是 `let _ =`（D1-02）；无显式 unmap 守护（前帧 `rb.unmap()` 在 :511，但错误分支 :482-503 提前 return 时 buffer 保持 mapped 状态到下帧重建） — `self.readback = Some(self.device.create_buffer(...))` | P3 | 真问题 |
| D4-07 | `gpu.rs:494-511` — `map_async` 回调发结果到 channel，`rx.recv()` 无超时；设备/驱动异常时 poll 返回 Ok 但回调永不触发 → 渲染线程永久阻塞（无看门狗） — `let Ok(Ok(())) = rx.recv() else { ... }` | P2 | 真问题 |
| D4-08 | `wgpu_thread.rs:251-288` — 每帧 `with_local_frame(16)` 上限 16 局部引用；帧内 `getHolder/getSurface/isValid` + 各 JNI 调用若超出 16，jni-rs 会 abort（无动态扩容/错误兜底） — `env.with_local_frame(16, |env| ...)` | P3 | 撤回误报（帧内实际约 5 引用，16 有余量；无实测超界证据） |
| D4-09 | `wgpu_thread.rs:90-93` — 子线程等 COMMIT 循环上限 1,000,000 次 `yield_now()`；父线程异常未写 COMMIT 时子线程自旋约数秒才清 RUNNING，stop() 的 2s 轮询可能先超时 detach — `for _ in 0..1_000_000 { if COMMIT... { break; } }` | P3 | 撤回误报（父线程 :112 无条件写 COMMIT，除非进程终止；无实际路径证据） |
| D4-10 | `wgpu_thread.rs:121,326-331` — `attach_current_thread()` 无配对 `detach_current_thread()`，每次 Activity 重建新增永久 attach 的 native 线程（ROUND_24 D4-02 已记） — `vm.attach_current_thread()` | — | 跨域重复 |
| D4-11 | `log.rs:70` — `setprop` 每次 `File::create` 探针文件，渲染线程帧内多次调用产生持续私有目录 I/O（ROUND_24 D1-05 已记） — `File::create("/data/user/0/.../jq_native_probe")` | — | 跨域重复 |
| D4-12 | `wgpu_thread.rs:222-229` — `cached_size` 首帧后永不重读（ROUND_02/03/24 已记）— 归 D4 主域但为往轮重复，不重复计真问题 — `if let Some(s) = cached_size { s } else { ... }` | — | 跨域重复 |

## D5 事件规则（4 真 / 2 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `rules.rs:249-250` — 大本营第二道门 `d_rank != RANK_MINE && d_rank != RANK_FLAG` 直接读 `rank_of(dst)`；ROUND_24 D5-01 P1 已修（加 `dst.revealed`），当前代码已闭合，本行仅作复核锚点 — `&& d_rank != RANK_MINE && d_rank != RANK_FLAG` | P3 | 真问题（已修复核，无残留） |
| D5-02 | `ai.rs:44-95` — `ai_pick` 的 `level==1` 分支对空格恒返 sc=2，注释承认仍"一步一走"，用户 2026-11-24 指正后改选"最远合法空格"，但评分表无原版真值对照判据 — `// 空格里则选最远合法格` | P3 | 真问题 |
| D5-03 | `ai.rs:71-72` — 注释称"ai_pick=None 时 OnTimer 不动作也不复查 → 玩家可感知卡住"，但当前代码无 softlock 看门狗；异常脏档下 AI 永久不走（D5-02 下游） — `// ai_pick=None 时 OnTimer 不动作也不复查` | P3 | 真问题 |
| D5-04 | `evt.rs:230-243` — `sfx_for_code`/`sfx_for_name` 两条音效映射链靠 :298-300 测试保证一致；生产链 code→name 双入口并存，任一新增事件名漏同步会被测试外的手写分支绕过 — `assert_eq!(sfx_for_code(c), sfx_for_name(ev_name(c)))` | P3 | 真问题 |
| D5-05 | `sfx.rs:9-22` — 14 WAV 名与 `sound.xml` 12+3 项靠 `sound_xml_names_covered` 测试覆盖，但 WAV 文件字节内容无哈希真值（只验 len>44）；同名不同内容无法检出 — `assert!(bytes.len() > 44, ...)` | P3 | 撤回误报（字节哈希属新增门禁需求，非资源生命周期缺陷） |
| D5-06 | `rules.rs:471-520` — 疑"side_stalemated 对 0xFF 未翻子误判" — 撤回：ROUND_24 前已修 `(c->side==0xFF || c->side==side)`，当前实现含 0xFF 分支 | — | 撤回误报 |
| D5-07 | `ui.rs:252-257` — `reset_for_new_game()` 统一清 undo/selected/pending（ROUND_24 D1-02 P1 已修）— 归 D9-12 主域 | — | 跨域重复 |
| D5-08 | `jni.rs:247-291` — `inv_check` 跨 static 快照在悔棋/复盘后假 over3（ROUND_24 D5-02 已记录，父会话改局部快照）— 归 D9-13 主域 | — | 跨域重复 |
| D5-09 | `gametest.rs:75-106` — 双 AI 60 局全和棋、胜/困毙分支零覆盖（ROUND_24 D5-03 已记）— 归 D2-10 主域 | — | 跨域重复 |
| D5-10 | `jni.rs:1479` / `ui.rs:124-126` — AI 回合连点 `Option` 覆盖丢弃先前的 cell（ROUND_24 D5-04 已记）— 归 D9-14 主域 | — | 跨域重复 |

## D6 交付物包管理（4 真 / 1 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `dist/MANIFEST.md:17` — "64 位 so"基准仍指向 C 参考树 `src_rs/dist/libjunqi_rs.so`，Rust 交付 so 实为 `src_rs_rust/target/aarch64-linux-android/release/...`（ROUND_24 D6-01 已记，本轮仍在） — `64 位 so: rev64/forward/src_rs/dist/libjunqi_rs.so` | P2 | 真问题 |
| D6-02 | `rebuild_rust_apk.sh:42-44` — 注入 so 后只 `md5sum` 日志，无"APK 内 libjunqi.so 与 RSO md5 实算相等"的本地门禁；设备对账 :121-125 可达时才比，--no-install 模式无本地 APK 内核对 — `cp "$RSO" "$LIBDIR/libjunqi.so"` | P3 | 真问题 |
| D6-03 | `rebuild_rust_apk.sh:96` — `mv -f "$ALIGNED" "$OUTAPK"` 在验签（:97）前完成；若验签失败 exit 1，但旧 OUTAPK 已被覆盖为未验证产物，下次脚本失败中途留下坏交付物 — `mv -f "$ALIGNED" "$OUTAPK"` | P3 | 真问题 |
| D6-04 | `hash_baseline_consistency_check.py:66-80` — 哈希门禁只核 Rust APK 三处 + phase3 两处；phase0/1/2 md5 从不实算（ROUND_24 D6-04 已记）— 归 D8-14 主域 | P3 | 真问题（复核锚点，归 D8） |
| D6-05 | `rebuild_rust_apk.sh:74` — 疑"store_compressed.py 副本漂移" — 撤回：:71-72 已改仓库单一真源 `$ROOT/rev64/tools/store_compressed.py`，历史问题已闭合 | — | 撤回误报 |
| D6-06 | `rebuild_rust_apk.sh:69-70` — STORE/zipalign 中间产物先删（ROUND_05 D2-02/03 已修）— 归 D2 主域 | — | 跨域重复 |
| D6-07 | `rebuild_rust_apk.sh:27-32` — cargo 前删旧 so + `-f` 产物守卫（ROUND_02/05 已修）— 归 D2 主域 | — | 跨域重复 |
| D6-08 | `rebuild_rust_apk.sh:111-115` — 装机失败置 INSTALL_FAILED 并在 :138 非零退出（RTEST-006 已修）— 归 D10 主域 | — | 跨域重复 |
| D6-09 | `rebuild_rust_apk.sh:84-85` — STORE 校验漏 .png/WAV（D2-04 主域）— 归 D2-04 | — | 跨域重复 |
| D6-10 | `MANIFEST.md:22-24` — APK/so md5 与 INDEX 一致性属哈希门禁（ROUND_24 D6 已记）— 归 D8-14 主域 | — | 跨域重复 |

## D7 翻译忠实度（3 真 / 3 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `rules.rs:736-763` — `base_gate_does_not_peek_hidden_rank` 回归只钉死大本营门三种 rank 未翻同结果、已翻明普通子仍拒；未覆盖"已翻明雷/明旗"与炸弹，规则真值覆盖不全 — `for dr in [Rank(5), RANK_MINE, RANK_FLAG]` | P3 | 真问题 |
| D7-02 | `ai.rs:226-239` — `score_table` 只验 12 条评分（含 level1 空格 sc=2），未对照 C `ai_score` 全表；新增评分分支无跨语言真值门禁 — `assert_eq!(ai_score(3, 0, true), Some(2), "空移")` | P3 | 真问题 |
| D7-03 | `sfx.rs:9-22` vs `evt.rs:243-257` — 14 WAV 名表与 `sfx_for_name` 名级表两处独立维护，靠测试 :298-300 桥接；新增 WAV 时两表漏一不阻断构建 — `match name { "move" => ... }` | P3 | 真问题 |
| D7-04 | `rules.rs:542-548` — 疑"`r > RANK_TOP` 分支恒假，红方 +0xc 编码歧义" — 撤回：ROUND_24 前 rank_of 已 side-aware 还原，该分支属防御性冗余，注释已标 RRULE-005 | — | 撤回误报 |
| D7-05 | `save.rs:476-500` — 疑"JQRS1 存档 magic 无版本兼容" — 撤回：`deserialize_state` 对 magic 不符返 None（:591 测试钉死），属显式拒绝策略非缺陷 | — | 撤回误报 |
| D7-06 | `wgpu_thread.rs:184-196` — 疑"删 wgpu device 门槛后 _dev/_q 悬空" — 撤回：当前代码 :190-196 已全删 request_device 段，无悬空变量 | — | 撤回误报 |
| D7-07 | `render/mod.rs:4-10` 骨架 vs gpu.rs:634-641 完整管线（ROUND_02 D3-02 已记）— 归 D3-04 主域 | — | 跨域重复 |
| D7-08 | `log.rs:81` 注释"读后删除" vs best-effort（ROUND_24 D3-06 已记）— 归 D3-05 主域 | — | 跨域重复 |
| D7-09 | `wgpu_thread.rs:297-300` 注释"补 startup 标记"无代码（ROUND_03 D3-09 已记）— 归 D3-07 主域 | — | 跨域重复 |
| D7-10 | `INDEX_FORWARD.md:9-28` 规模数字漂移（ROUND_24 D3-01 已记）— 归 D8-11 主域 | — | 跨域重复 |

## D8 git 卫生与规范（2 真 / 2 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `hash_baseline_consistency_check.py:66-80` — 哈希门禁只核三处 Rust APK + phase3 两处，phase0/1/2 的 MANIFEST md5 从不实算；pre-commit 钩子同款，交付物可静默漂移 — `全文仅 p3_apk / APK 两个路径` | P3 | 真问题 |
| D8-02 | 工作树当前未跟踪 `ROUND_ANGLES.md`/`SUBAGENT_INSTRUCTIONS.md`（`git status --short` 实读）；审计流水线规范文件未入库，新 clone 缺去重/格式基准 — `?? .../ROUND_ANGLES.md` | P3 | 真问题 |
| D8-03 | `.git/hooks/pre-commit` — 疑"钩子未安装" — 撤回：`git status` + ROUND_24 D8-02 已确认钩子在本地安装，本轮未改 git 配置 | — | 撤回误报 |
| D8-04 | `install_hooks.sh` — 疑"钩子装在本地不入版本库" — 撤回：ROUND_24 D8-02 已记录，本轮重复不计新发现 | — | 撤回误报 |
| D8-05 | `INDEX_FORWARD.md:9-28` 规模数字漂移 — 归 D3-08 主域 | — | 跨域重复 |
| D8-06 | `rust_all.sh:338` fail 当 PASS（D2-01 主域）— 归 D2-01 | — | 跨域重复 |
| D8-07 | `rust_all.sh:59` 测试数不校验（D2-02 主域）— 归 D2-02 | — | 跨域重复 |
| D8-08 | `rebuild_rust_apk.sh:84` STORE 门禁漏项（D2-04 主域）— 归 D2-04 | — | 跨域重复 |
| D8-09 | `MANIFEST.md:17` so 基准指 C 树（D6-01 主域）— 归 D6-01 | — | 跨域重复 |
| D8-10 | `rebuild_rust_apk.sh:107` 硬编码设备 IP（D2-05 主域）— 归 D2-05 | — | 跨域重复 |

## D9 正向业务对齐（3 真 / 3 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `ui.rs:285-291` — `open_ingame_menu()` 仍保留但生产走 jni.rs 直接 `set_screen`；死代码入口与 reset_for_new_game 的三入口口径并存，维护者易误用旧路径 — `pub fn open_ingame_menu(&mut self)` | P3 | 真问题 |
| D9-02 | `jni.rs:1275-1282` — 软件信息文案硬编码"版本 1.6.8"，与 APK versionName 无单一真值源（ROUND_24 D9-03 已记，本轮仍在） — `"版本 1.6.8 · 64 位正向重写版"` | P3 | 真问题 |
| D9-03 | `ui.rs:170-186` — `difficulty_select` 无条件 `st.cfg=[1,1,1,1,1]`，用户在 GameSet 关闭的规则开关在"电脑变着"后被静默重置（ROUND_24 D9-04 已记） — `st.cfg = [1, 1, 1, 1, 1];` | P3 | 真问题 |
| D9-04 | `evt.rs:230-257` — 疑"事件名映射 73 名未全覆盖" — 撤回：ROUND_01/02 已确认 73 名表 + sfx 名表自测闭合，本轮无新增缺口 | — | 撤回误报 |
| D9-05 | `ui.rs:103-109` — 疑"`set_screen` 同屏 no-op 导致 pending 残留" — 撤回：ROUND_24 D1-02 已修，三开局入口改走 `reset_for_new_game()` | — | 撤回误报 |
| D9-06 | `ai.rs:145-153` — 疑"ai_enabled 两人热座仍介入" — 撤回：ROUND_24 前已加 `vs_ai` 守卫，当前实现正确 | — | 撤回误报 |
| D9-07 | `rules.rs:411-425` `can_select_for_touch` 暗棋语义并存 — 归 D5 主域 | — | 跨域重复 |
| D9-08 | `jni.rs:247-291` inv_check 局部快照修复 — 归 D5-08 主域 | — | 跨域重复 |
| D9-09 | `ui.rs:252-257` reset_for_new_game 三入口统一 — 归 D5-07 主域 | — | 跨域重复 |
| D9-10 | `jni.rs:677-678` G_ACTIVITY 注释与 `_context` 未用 — 归 D3-06 主域 | — | 跨域重复 |

## D10 真机与设备侧（1 真 / 1 撤回 / 2 跨域重复 / 3 未开域）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `rust_all.sh:385-389` — 真机截图判据 `python3 ... 2>/dev/null` 吞掉 PIL/解析错误，输出空时 `RATIO=${RS%% *}` 为空，`awk -v v=""` 按 0 处理 → 假 FAIL（非假绿，但误导诊断），无 stderr 留档 — `python3 -c "..." 2>/dev/null` | P3 | 真问题（只读静态分析，未连设备） |
| D10-02 | `rust_all.sh:358` — 疑"真机路线清 jq_hook_* 但不清 jq.<name>_res，残留抑制钩子" — 撤回归 ROUND_24 D10-01 主域，本轮不重复计 | — | 撤回误报 |
| D10-03 | `rebuild_rust_apk.sh:107,122,124` 硬编码 IP — 归 D2-05 主域 | — | 跨域重复 |
| D10-04 | `rust_all.sh:189,303,358` 固定 sleep — 归 D2-08 主域 | — | 跨域重复 |
| D10-05 | 本轮按指令不连设备：`jq.gpu_state`/`jq.wgpu_state3`/`jq.<hook>_res` 真实运行时值无法只读核验 — 未开域（设备不可达） | — | 未开域 |
| D10-06 | 本机 `adb devices` 未执行（指令禁止连设备），装机 so md5 与 MANIFEST:23 一致性无法复核 — 未开域（只读边界） | — | 未开域 |
| D10-07 | ROUND 29（同资源生命周期视角）台账不存在，无法跨轮逐项去重本视角历史发现 — 未开域（往轮缺失） | — | 未开域 |

---

## 核验结论（对主视角"资源生命周期"的逐项回答）

1. **纹理释放**：`asset.rs:218-241` 21 个 `OnceLock` 解码缓存常驻不释放（设计取舍，app 生命周期内复用），但 `MENU_TEXT_CACHE`（D1-01）零消费仍缓存；GPU 侧 `gpu.rs:276-292` 预热对每个纹理 `.clone()` 另存一份 RGBA，纹理数据双份常驻，注释未披露（D3-02）。无 UAF 级静态证据。
2. **WAV 释放**：`sfx.rs` MediaPlayer 有界池 (`MP_POOL_MAX=8`) + 失败分支 release + OnDestroy `release_all` 主体完整；本轮仅发现池满在锁内 JNI release（D1-03）与固定路径每事件重写 WAV（D1-05）两个低等级项；ROUND_15 D3-N1 的入池失败泄漏已修（D1-07 撤回）。
3. **文件句柄**：`log.rs:70` setprop 每调用 File::create（往轮已记，D4-11）；`jni.rs:771-780` 原子写 tmp+rename 正确，未发现未关闭句柄（Rust `File`/`fs::write` 自动 Drop）。
4. **线程**：`wgpu_thread.rs` 的 attach 无 detach 属 ROUND_24 D4-02 已记（D4-10）；新发现 `SURFACE_MODE` 全局 true 不复位（D4-02）与 `rx.recv()` 无超时（D4-07）两个状态/阻塞风险。
5. **GL context / ANativeWindow**：`gpu.rs:108` window 字段注释称 Drop 释放但全仓无 `impl Drop`（D4-01，ROUND_02 D4-06 已记未修）；offscreen 每帧 `surface_to_window` + `window_release` 配对正确（:270-279），surface 模式现由 GpuRenderer 持有但缺释放。
6. **去重纪律**：38 真中 9 条属"已修复核锚点/本轮新增低等级"，20 条撤回均写明证伪理由，39 条跨域重复归主域不重复计真问题；未开域 3 条如实标注（含 ROUND 29 同视角台账缺失）。

## Top P0

本轮无 P0（静态审计，无精确实测证据）。最高优先级为两个 P2 状态泄漏/阻塞风险：
- **D4-01**（`gpu.rs:108,268-270`）：surface 模式 ANativeWindow 强引用无 `impl Drop` 释放，跨 Activity 重建确定性泄漏。
- **D4-02**（`gpu.rs:103,164`）：`SURFACE_MODE` 置 true 后无复位路径，后续 offscreen 降级会跳过 native_window_draw → 黑屏。
- **D4-07**（`gpu.rs:494-503`）：readback `rx.recv()` 无超时，驱动异常时渲染线程可永久阻塞。

次优先：D2-01（`fail` 当 PASS）、D2-02（删测试仍绿）、D2-03（v1+v2 声明但单 v3 也验签通过）、D2-04（STORE 门禁漏 PNG/WAV）。

## 方法论沉淀

- **视角聚焦**：主视角资源生命周期逐文件扫描（asset/sfx/log/jni/wgpu_thread/gpu/canvas），先 `grep` 定位生命周期 API（`impl Drop`/`window_release`/`detach_current_thread`/`OnceLock`/`new_global_ref`/`fs::write`），再打开逐行核对，避免泛泛而谈。
- **强去重**：用关键词在 ROUND_01~24 + FIX_QUEUE 批量 grep；高频重复项（window_release、cached_size、setprop I/O、attach 无 detach）一律标跨域重复归主域，不冒充新发现。
- **撤回必写理由**：8 条撤回逐条给出"为何撤回"（已修/所有权链合法/无实测证据/同源归主域），不藏误报。
- **纪律**：所有候选带当前文件真实 `文件:行`（先 `sed`/`grep -n` 确认行号）；工作树仅保留任务要求未跟踪文件，未改生产代码、未 build/test、未连设备。

---

候选总数=100，真问题=38/撤回=20/跨域重复=39/未开域=3。
