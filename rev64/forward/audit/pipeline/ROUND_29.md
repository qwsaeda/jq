# 对抗审计台账 ROUND 29

> 生成：2026-11-25 ｜ 任务书：`BRIEF_29.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：审计起止均有并行子代理台账产物（`?? ROUND_ANGLES.md` / `?? SUBAGENT_INSTRUCTIONS.md` / 他轮 `ROUND_XX.md`），本子代理只写本文件 ｜ 方法：静态逐行审计（未连设备、未 cargo build/test）
> 本轮主视角：**资源生命周期（纹理 / WAV / 文件句柄 / 线程 / GL context 释放）**
> 去重基准：`ROUND_01.md`~`ROUND_28.md` + `FIX_QUEUE.md`（另交叉核对当前已生成的 `ROUND_30`~`ROUND_96` 同视角项，凡已记一律标跨域重复，不冒新增）。**特别说明**：`ROUND_54` 与本轮同主视角且台账更完整，本轮绝大多数资源生命周期疑点在其已记，故真问题只保留其未覆盖的 4 条，其余如实标重复/撤回。

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | 资源池 poison / 每帧钩子开销 / 缓存所有权 | 2 | 3 | 5 |
| D2 工具链门禁 | rc / 判据鉴别力 / STORE / 验签 | 0 | 2 | 8 |
| D3 文档一致性 | 规格同步 / 规模数字 / 哈希口径 | 0 | 2 | 8 |
| D4 渲染 GL | ANativeWindow / surface config / 帧内引用 | 2 | 3 | 7 |
| D5 事件规则 | 反馈分类 / 守恒看门狗 / 音效路由 | 0 | 3 | 7 |
| D6 交付物包管理 | 哈希实测 / 注入 / STORE / 签名基准 | 0 | 2 | 8 |
| D7 翻译忠实度 | 正向规格↔实现 / 探针 / 追溯矩阵 | 0 | 2 | 6 |
| D8 git 卫生与规范 | 钩子 / 未跟踪指令文件 / 工作树 | 0 | 2 | 6 |
| D9 正向业务对齐 | 暗棋公平 / 终局音效 / 死代码 | 0 | 3 | 7 |
| D10 真机与设备侧 | 属性 / 钩子 / 截图 / 时序（只读分析） | 0 | 0 | 12 |
| **合计** | | **4** | **22** | **74** |

分级：**P0 = 0**（静态审计，无精确实测的数据丢失/崩溃证据，不臆造）／**P1 = 0**／**P2 = 0**／**P3 = 4**。
未开域：**0**（10 域全部开；D10 设备不可连，仅只读分析已记项，无新增真问题，如实记少不凑数）。四类和 = 4+22+74+0 = 100。

---

## D1 代码质量（2 真 / 3 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `sfx.rs:107` — `if let Ok(mut pool) = MP_POOL.lock()`：mutex 被 poison（他线程持锁 panic）时锁失败，已 `start()` 的 MediaPlayer 既不入池也不走 `:119` 的 release 补漏 → 静默泄漏一个 native 播放器；插入路径 `:99` 同型已用 `unwrap_or_else(into_inner)` 恢复 poison，本分支未恢复 — `if let Ok(mut pool) = MP_POOL.lock() {` | P3 | 真问题（与 ROUND_25 D1-06 `fired_set` 回滚同型，但不同资源池/文件，独立计） |
| D1-02 | `jni.rs:364-601` — `run_test_hooks` 由渲染线程每帧调用（`wgpu_thread.rs:216`），每帧固定 4 次 `getprop`（`:371/:375/:402/:405`）＋ 12 次 `hook_triggered` 的 `fired_set().lock()`（`log.rs:99`）；无编译期/运行期开关，非测试态也持续付出 syscall+锁开销 — `crate::log::getprop("jq.dumpseq")` ×4 / `hook_triggered` ×12 | P3 | 真问题（资源/性能角度；ROUND_26 D10-01 记的是配对竞态，非本项） |
| D1-03 | `sfx.rs:69-70` — 疑"固定路径 WAV 每次重写，玩家+AI 同名并发截断" — 撤回：全部 `play()` 调用点在 App 主线程 Handler 串行（`sfx.rs:64-68` 自证），同名 WAV 字节同源恒等，F-13 已判观察项不改行为 | — | 撤回误报 |
| D1-04 | `asset.rs:218-241` — 疑"24 个解码缓存 OnceLock 无界增长" — 撤回：固定 23 槽 + 一个 dead 槽，按 asset 数有界、非增长型泄漏；ROUND_54 D1-01 仅记 `MENU_TEXT_CACHE` dead，本怀疑不成立 | — | 撤回误报 |
| D1-05 | `render/gpu.rs:353-370` — 疑"`upload_texture` 末 Drop Texture 使 BindGroup 纹理悬空" — 撤回：`create_view()` 返回的 TextureView 内部持 Arc 维持纹理存活，view 已移入 BindGroup；ROUND_54 D1-08 已同理由撤回 | — | 撤回误报 |
| D1-06 | `log.rs:70` — `setprop` 每调用 `File::create` 探针文件，每帧多次私有目录 I/O — 跨域重复（ROUND_24 D1-05 主域；ROUND_54 D4-11） | — | 跨域重复 |
| D1-07 | `log.rs:65-66` — `CString::new` 失败 fallback 写 "invalid" 属性名/值污染 — 跨域重复（ROUND_24 D1-04 主域） | — | 跨域重复 |
| D1-08 | `log.rs:157-158` — 同一函数连续两行重复 `#[cfg(target_os="android")]` — 跨域重复（ROUND_24 D1-03 主域） | — | 跨域重复 |
| D1-09 | `asset.rs:221` — `MENU_TEXT_CACHE` dead OnceLock 常驻 — 跨域重复（ROUND_54 D1-01 主域） | — | 跨域重复 |
| D1-10 | `wgpu_thread.rs:121,326-331` — `attach_current_thread()` 无 `detach_current_thread()` — 跨域重复（ROUND_24 D4-02 主域；ROUND_54 D4-10） | — | 跨域重复 |

## D2 工具链门禁（0 真 / 2 撤回 / 8 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D2-01 | `rebuild_rust_apk.sh:78-80` — 疑"zipalign 管道吞码失败当成功" — 撤回：`:7`/`:73` 已 `set -o pipefail`，`!` 作用于管线整体，失败进 `:79` 回退并有 `:81` 产物守卫（ROUND_54 D2-06 同结论） | — | 撤回误报 |
| D2-02 | `rust_all.sh:344-348` — 疑"logcat 全量入变量被截断/吞 rc 致 0 Fatal 假绿" — 撤回：RTEST-008 已先取 `LC_RC`、空输出即 FAIL，非静默降级（ROUND_84 D2-04 同结论） | — | 撤回误报 |
| D2-03 | `rust_all.sh:338` — 钩子结果 `!= NONE` 即 PASS，`fail` 也被当成功 — 跨域重复（ROUND_24 D2-01 主域；ROUND_54 D2-01） | — | 跨域重复 |
| D2-04 | `rust_all.sh:59` — cargo test 门禁只要求 ≥1 行 ok，不校验总数 — 跨域重复（ROUND_24 D2-02 主域；ROUND_54 D2-02） | — | 跨域重复 |
| D2-05 | `rust_all.sh:244-253` — gametest 只验 `ok:*\|dark:*` 格式，全和棋也 PASS — 跨域重复（ROUND_24 D2-03 主域） | — | 跨域重复 |
| D2-06 | `e2e_touch_check.sh:25` — 清 `jq.mutualtest`/`jq.dumpseq` 不清 `*_done` — 跨域重复（ROUND_24 D2-04 主域） | — | 跨域重复 |
| D2-07 | `e2e_touch_check.sh:26-27,54-55` — 固定 `sleep 4`，违反 CODE_STYLE §11 — 跨域重复（ROUND_24 D2-08 主域） | — | 跨域重复 |
| D2-08 | `game_dev_pipeline.sh:74` — G1 用 `--quick`，150 测试不跑全 — 跨域重复（ROUND_24 D2-06 主域） | — | 跨域重复 |
| D2-09 | `game_dev_pipeline.sh:152-155` — G6 只验任务书生成不验台账产出 — 跨域重复（ROUND_24 D2-07 主域） | — | 跨域重复 |
| D2-10 | `rebuild_rust_apk.sh:84` — STORE 后置校验只查 `.so/.arsc`，漏 PNG/WAV/DEX — 跨域重复（ROUND_54 D2-04 主域；ROUND_58 D1-81） | — | 跨域重复 |

## D3 文档一致性（0 真 / 2 撤回 / 8 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D3-01 | `SPEC_HUMAN_PLAY.md:64,68` — 疑"cfg4 两道门补 `dst.revealed` 后规格未同步" — 撤回：当前规格已明确写"仅对已翻明目标生效、未翻暗子跳过门槛"，同步到位（缺的是 `SPEC_BUSINESS.md:39`，已由 ROUND_32 D9-03 记） | — | 撤回误报 |
| D3-02 | `INDEX_FORWARD.md:65` vs `dist/MANIFEST.md:22` — 疑"Rust APK md5 两文档不一致" — 撤回：实算 `dist/phase_rs_rust.apk` md5 = `81808a841b45fc56a9def23ac816856f`，两处一致（本轮只读 `md5sum` 实跑） | — | 撤回误报 |
| D3-03 | `INDEX_FORWARD.md:28` — "8,092 行 / 135 测试" vs 实测 8,275 行 / 152 测试 — 跨域重复（ROUND_24 D3-01 主域） | — | 跨域重复 |
| D3-04 | `EXPERIENCE_LOG.md:7857` vs `INDEX_FORWARD.md:28` — 150 vs 135 测试数互矛 — 跨域重复（ROUND_24 D3-02 主域） | — | 跨域重复 |
| D3-05 | `render/mod.rs:4-10` — 模块头"lazy 骨架/真机 PENDING"与 gpu.rs 完整 render pass 矛盾 — 跨域重复（ROUND_02 D3-02 主域） | — | 跨域重复 |
| D3-06 | `WGPU_RENDER_DESIGN.md:4,71-79,95-108` — 头部/§6/§7 PENDING+旧 IP 与 §9/§10 达成口径并存 — 跨域重复（ROUND_03 D3-02 主域） | — | 跨域重复 |
| D3-07 | `SPEC_HUMAN_PLAY.md:334` — §12"设备 PENDING"与 MANIFEST:26/39-44 实锤矛盾 — 跨域重复（ROUND_32 D4-02 / ROUND_43 D3-02 主域） | — | 跨域重复 |
| D3-08 | `SPEC_HUMAN_PLAY.md:271-276` — §9.4 未写 500ms 应着/`ai_force_due`/输入缓冲 — 跨域重复（ROUND_24 D3-03 主域） | — | 跨域重复 |
| D3-09 | `save.rs:3` 模块头 — "重建强制全 revealed=1"与 `:123-125` 删除强制相反 — 跨域重复（ROUND_24 D3-04 主域） | — | 跨域重复 |
| D3-10 | `RS_DELIVERY_CHECKLIST.md:43,55,177` — so md5/58.8% 非黑口径过期 — 跨域重复（ROUND_03 D6-07 / ROUND_32 D6-04 主域） | — | 跨域重复 |

## D4 渲染 GL（2 真 / 3 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `wgpu_thread.rs:270-279` — 每帧 `surface_to_window` 拿到 `cur_win` 强引用，`:277` `native_window_draw` 若在 `catch_unwind`（`:217`）内 panic，闭包提前 unwind，`:278` `window_release(cur_win)` 不执行 → ANativeWindow 强引用泄漏；渲染循环 catch 后 `:295` 直接 break，无补偿释放 — `let r = unsafe { native_window_draw(cur_win, ...) }; window_release(cur_win);` | P3 | 真问题（ROUND_54 未记此 panic 路径；静态可定位，条件性） |
| D4-02 | `render/gpu.rs:392-396` — surface resize 只更新 `config.width/height` 后 `surface.configure`，`format`/`alpha_mode`/`color_space`/`view_formats` 全用 init 期旧 caps（`:87-96`）；Surface 重建后 capabilities 变化时 render pass 按过期 format 提交 → validation error → 静默 CPU 降级 — `config.width = w; config.height = h; surface.configure(&device, config);` | P3 | 真问题（ROUND_54 D4-03 记的是 `acquire_fail` 吞码，非本项） |
| D4-03 | `render/gpu.rs:420` — 疑"`offscreen.as_ref().unwrap()` 在 surface_tex=None 时 panic" — 撤回：`:404-417` 在 `surface_tex.is_none()` 分支必建 `offscreen=Some(...)`，unwrap 安全 | — | 撤回误报 |
| D4-04 | `render/gpu.rs:465,469` — 疑"readback/offscreen unwrap 可为 None" — 撤回：readback 在 `:457-464` 必建、offscreen 在 `:404-417` 必建，调用路径均前置 | — | 撤回误报 |
| D4-05 | `asset.rs:292` — 疑"`Tex::White => unreachable!()` 可达致渲染线程 panic" — 撤回：`:267` 对 White 提前 `return None`，init 不进 match（ROUND_24 D4-R1 已同结论） | — | 撤回误报 |
| D4-06 | `render/gpu.rs:108,268-270` — `GpuRenderer.window` 注释"Drop 时释放"但全仓无 `impl Drop` — 跨域重复（ROUND_02 D4-06 / ROUND_54 D4-01 主域） | — | 跨域重复 |
| D4-07 | `render/gpu.rs:102-103,164` — `SURFACE_MODE` 只置 true 无复位，回落 offscreen 后跳过绘制 — 跨域重复（ROUND_41 D4-01 / ROUND_54 D4-02 主域） | — | 跨域重复 |
| D4-08 | `render/gpu.rs:494-511` — `rx.recv()`/`device.poll(Wait{timeout:None})` 无超时，驱动异常时渲染线程永久阻塞 — 跨域重复（ROUND_54 D4-07 主域） | — | 跨域重复 |
| D4-09 | `wgpu_thread.rs:209,222-229` — `cached_size` 首帧后永不重读 — 跨域重复（ROUND_02/03/24 D4-01 主域；ROUND_54 D4-12） | — | 跨域重复 |
| D4-10 | `wgpu_thread.rs:300` — 帧末固定 `sleep 400ms` — 跨域重复（ROUND_24 D4-07 主域） | — | 跨域重复 |
| D4-11 | `render/gles.rs:21-30` — `button_hit` 朴素归一化不走 ViewTransform（死代码） — 跨域重复（ROUND_24 D4-03 主域） | — | 跨域重复 |
| D4-12 | `canvas.rs:10-77` — `draw_rgba_to_surface` 每帧分配 int[]+Bitmap 且零调用 — 跨域重复（ROUND_25 D1-02 / ROUND_54 D1-11 主域） | — | 跨域重复 |

## D5 事件规则（0 真 / 3 撤回 / 7 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D5-01 | `jni.rs:222-229` — 疑"`record_move_fx` 在 `Ev::Dead` 误判同归" — 撤回：两条 Dead 分支都保留目标格，`is_empty()` 为 false，无误判（ROUND_24 D5-R1 实锤） | — | 撤回误报 |
| D5-02 | `asset.rs:78-108` — 疑"`UiFx` 新增字段有构造点漏填" — 撤回：全仓构造均 `..Default::default()` 或显式全字段（ROUND_24 D5-R2） | — | 撤回误报 |
| D5-03 | `jni.rs:255,266` — 疑"合法炸弹同归+清雷突破 `changed.len()>3`" — 撤回：逐分支复查最多改 from/to/victim 三格（ROUND_24 D5-R3） | — | 撤回误报 |
| D5-04 | `rules.rs:234-247` — 大本营第二道门漏 `dst.revealed`（rank 信息泄露） — 跨域重复（ROUND_24 D5-01 P1，已修；ROUND_54 D5-01 复核） | — | 跨域重复 |
| D5-05 | `gametest.rs:75-106` — 60 局全和棋，胜/困毙分支判据恒绿 — 跨域重复（ROUND_24 D5-03 主域） | — | 跨域重复 |
| D5-06 | `jni.rs:243-287` — `inv_check` 跨调用快照在悔棋/复盘后假 `over3` — 跨域重复（ROUND_24 D2-N1 已结构级修：改动作内局部快照） | — | 跨域重复 |
| D5-07 | `jni.rs:885-912` — AI 连点 `Option` 覆盖吞输入/pending 缓冲 — 跨域重复（ROUND_24 D5-04 主域） | — | 跨域重复 |
| D5-08 | `jni.rs:190-192,947-953` — `ai_force_due` 与 320ms 动画窗口冲突 — 跨域重复（ROUND_24 D5-05 / D3-05 主域） | — | 跨域重复 |
| D5-09 | `jni.rs:885-912` — `take_selected()` 先消费选中，失败后选中丢失 — 跨域重复（ROUND_24 D5-07 主域） | — | 跨域重复 |
| D5-10 | `rules.rs:259-261` — 行营 `!walkable` 收口冗余 — 跨域重复（ROUND_24 D5-08 主域） | — | 跨域重复 |

## D6 交付物包管理（0 真 / 2 撤回 / 8 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D6-01 | `dist/phase0.apk`~`phase3.apk`/`dist/MANIFEST.md:9-12` — 疑"四阶段 APK md5 与 MANIFEST 漂移" — 撤回：本轮只读 `md5sum` 实跑五个 APK，f47d204d/726264f1/e399b495/98f56e7f/81808a84 逐项一致 | — | 撤回误报 |
| D6-02 | `dist/phase_rs_rust.apk` vs `MANIFEST.md:23` — 疑"APK 内 so md5 漂移" — 撤回：`unzip -p ... lib/arm64-v8a/libjunqi.so | md5sum` 实算 `54c55747aa4d876fcde50886582ca2c7`，与基准一致 | — | 撤回误报 |
| D6-03 | `dist/MANIFEST.md:17` — "64 位 so"基准仍指 C 参考树 — 跨域重复（ROUND_24 D6-01 主域） | — | 跨域重复 |
| D6-04 | `rebuild_rust_apk.sh:121` — 本地对账用 target so 而非 APK 内 so，与 MANIFEST:25 口径分叉 — 跨域重复（ROUND_05 D6-04 主域） | — | 跨域重复 |
| D6-05 | `rebuild_rust_apk.sh:84` — STORE 后置校验漏 WAV/PNG/DEX — 跨域重复（ROUND_54 D2-04 主域） | — | 跨域重复 |
| D6-06 | `rebuild_rust_apk.sh:97` — 验签只要求任一 scheme true，弱于 v1+v2+v3 声明 — 跨域重复（ROUND_31 D6-02 / ROUND_54 D2-03 主域） | — | 跨域重复 |
| D6-07 | `rebuild_rust_apk.sh:107,122,124` — 设备地址硬编码 `10.0.182.152:5555` — 跨域重复（ROUND_54 D2-05 主域） | — | 跨域重复 |
| D6-08 | `build_phases.sh:89-108` — refs 清单注入 vs Rust APK 全量资源口径分叉 — 跨域重复（ROUND_24 D6-03 主域） | — | 跨域重复 |
| D6-09 | `hash_baseline_consistency_check.py:66-80` — 只核 Rust APK/phase3，phase0/1/2 md5 不实算 — 跨域重复（ROUND_24 D6-04 主域） | — | 跨域重复 |
| D6-10 | `dist/MANIFEST.md:37` — "STORE 三件套"口径落后实现六类 — 跨域重复（ROUND_33 D3-01 主域） | — | 跨域重复 |

## D7 翻译忠实度（0 真 / 2 撤回 / 6 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D7-01 | `rprobe.rs:1-...` — 疑"34 case 规则探针缺失" — 撤回：模块在位、`#[test]` 与 bridge case 齐全（ROUND_30 D7-07 同结论） | — | 撤回误报 |
| D7-02 | `ai.rs:135-141` — 疑"空移兜底分支可达且漏测" — 撤回：RRULE-007 已论证 `bf=Some⇒bs≥1⇒前序 return`，正常路径不可达（ROUND_31 D7-07 同结论） | — | 撤回误报 |
| D7-03 | `SPEC_HUMAN_PLAY.md:358-359` — §13 追溯矩阵未列新增测试 — 跨域重复（ROUND_24 D7-01 主域） | — | 跨域重复 |
| D7-04 | `SPEC_BUSINESS.md:68` — `EV_DEAD` "同归"归属与 state.rs 定义不一致 — 跨域重复（ROUND_24 D7-02 主域） | — | 跨域重复 |
| D7-05 | `SPEC_HUMAN_PLAY.md:209` — §7 复盘"强制全 revealed=1"与 save.rs 实现相反 — 跨域重复（ROUND_24 D7-03 主域） | — | 跨域重复 |
| D7-06 | `gametest.rs:11-16` — `ai_step(_me)` 形参未用 — 跨域重复（ROUND_24 D7-04 主域） | — | 跨域重复 |
| D7-07 | `render/mod.rs:4-10` — 模块头 stale 归 D3-05 主域 | — | 跨域重复 |
| D7-08 | `save.rs:3` 模块头矛盾归 D3-09 主域 | — | 跨域重复 |

## D8 git 卫生与规范（0 真 / 2 撤回 / 6 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D8-01 | 工作树 — 疑"审计期间生产源码被并行改动" — 撤回：`git status --porcelain` 仅台账/指令文件 `??`，`src_rs_rust/src` 无任何已跟踪改动 | — | 撤回误报 |
| D8-02 | `.git/hooks/pre-commit` — 疑"钩子未安装" — 撤回：实读 `test -f .git/hooks/pre-commit` = 存在（其覆盖面窄另记 D8-03） | — | 撤回误报 |
| D8-03 | `.git/hooks/pre-commit` — 只校验三处哈希，不拦规模数字漂移 — 跨域重复（ROUND_24 D8-01 主域） | — | 跨域重复 |
| D8-04 | `install_hooks.sh` — clone 后不自动安装，钩子不入版本库 — 跨域重复（ROUND_24 D8-02 主域；F-24） | — | 跨域重复 |
| D8-05 | `ROUND_ANGLES.md`/`SUBAGENT_INSTRUCTIONS.md` 未跟踪 — 跨域重复（ROUND_27 D8-10 / ROUND_28 D8-05 / ROUND_30 D8-01 已分型记录） | — | 跨域重复 |
| D8-06 | `INDEX_FORWARD.md:28` 规模数字无门禁绑定 — 跨域重复（ROUND_24 D8-01 主域） | — | 跨域重复 |
| D8-07 | `dist/*.apk` 二进制入库策略 — 跨域重复（AGENTS/.gitignore 红线，往轮已记） | — | 跨域重复 |
| D8-08 | 并行子代理写他轮台账造成的行号/工作树漂移 — 跨域重复（ROUND_30/31/54 等方法论沉淀） | — | 跨域重复 |

## D9 正向业务对齐（0 真 / 3 撤回 / 7 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D9-01 | `jni.rs:1188` — 疑"两人新局沿用旧棋盘" — 撤回：实际走 `difficulty_select` 重建布局（ROUND_24 D9-R1 同结论） | — | 撤回误报 |
| D9-02 | `ai.rs:44-95,187-189` — 疑"暗棋未翻目标恒 2 分 → AI 永不吃暗子卡死" — 撤回：ROUND_22 已删 `ai_pick` 拒吃暗子限制，暗目标照进候选（`ai.rs:68-73`），不透视由 ai_score 保证 | — | 撤回误报 |
| D9-03 | `evt.rs:251-254` — 疑"终局事件无音效映射" — 撤回：`Junqi.Win/RedWin/BlueWin→win`、`Lose/Resign→lose`、`Draw/GameOver/Over→draw` 全覆盖 | — | 撤回误报 |
| D9-04 | `ui.rs:191-198` — `newgame_confirm` 全仓零调用死代码 — 跨域重复（ROUND_24 D9-01 主域） | — | 跨域重复 |
| D9-05 | `ui.rs:272-276` — `open_ingame_menu` 零调用死代码 — 跨域重复（ROUND_24 D9-02 主域） | — | 跨域重复 |
| D9-06 | `jni.rs:1275-1282` — 软件信息硬编码"版本 1.6.8" — 跨域重复（ROUND_24 D9-03 主域） | — | 跨域重复 |
| D9-07 | `ui.rs:182-186` — `difficulty_select` 重置 `cfg=[1,1,1,1,1]` — 跨域重复（ROUND_24 D9-04 主域） | — | 跨域重复 |
| D9-08 | `rules.rs:404-416` — `can_select_for_touch` 暗棋语义双存 — 跨域重复（ROUND_24 D9-05 主域） | — | 跨域重复 |
| D9-09 | `log.rs:85-100` — `FIRED` 名集合永久常驻 — 跨域重复（ROUND_54 D1-06 主域） | — | 跨域重复 |
| D9-10 | `jni.rs:677-678` — G_ACTIVITY 注释"需要 Context.getAssets()"但 `_context` 未用 — 跨域重复（ROUND_54 D3-06 → D9-11 主域） | — | 跨域重复 |

## D10 真机与设备侧（0 真 / 0 撤回 / 12 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D10-01 | `rust_all.sh:188,302` — 重启只清 `jq.gpu_state` 不清 `jq.gpu_err`/`jq.wgpu_state3` — 跨域重复（ROUND_96 D10-01 主域） | — | 跨域重复 |
| D10-02 | `rust_all.sh:344` — `LC=$(adb logcat -d)` 全量入变量可能截断 — 跨域重复（ROUND_04 D10-03 / ROUND_55 D10-10 主域） | — | 跨域重复 |
| D10-03 | `rust_all.sh:358` — 真机路线清触发文件不清 `jq.<name>_res` — 跨域重复（ROUND_24 D10-01 主域；FIX_QUEUE） | — | 跨域重复 |
| D10-04 | `e2e_touch_check.sh:49` — 截图 `/tmp/e2e_mingqi.png` 未先删，失败时旧图残留 — 跨域重复（ROUND_25 D10-03 / ROUND_81 D10-03 主域） | — | 跨域重复 |
| D10-05 | `e2e_touch_check.sh:12` — `prop()` 无 `adb_ensure` — 跨域重复（ROUND_24 D10-03 主域） | — | 跨域重复 |
| D10-06 | `e2e_touch_check.sh:32` — 触摸坐标 98/1470 为 900×1600 特化，未核 `wm size` — 跨域重复（ROUND_24 D10-04 主域） | — | 跨域重复 |
| D10-07 | `e2e_touch_check.sh:26-27,54-55` — 固定 `sleep 4` 假 FAIL — 跨域重复（ROUND_24 D2-08 主域） | — | 跨域重复 |
| D10-08 | `rust_all.sh:173-176` — `wait_prop` 15×1s 无总超时 — 跨域重复（ROUND_24 D10-05 主域） | — | 跨域重复 |
| D10-09 | `rust_all.sh:189,303` — 固定 `sleep 2` 后 force-stop/start — 跨域重复（ROUND_54 D2-08 主域） | — | 跨域重复 |
| D10-10 | `jni.rs:371-378` — `getprop("jq.dumpseq")` 与 `_done` 两次独立读无配对快照 — 跨域重复（ROUND_26 D10-01 主域） | — | 跨域重复 |
| D10-11 | `e2e_touch_check.sh:48-50` — 明棋抓图仅打印路径无像素断言 — 跨域重复（ROUND_31 D2-03 / ROUND_84 D10-01 主域） | — | 跨域重复 |
| D10-12 | `rebuild_rust_apk.sh:107` — 设备 IP 硬编码，换实例即失效 — 跨域重复（ROUND_54 D2-05 主域） | — | 跨域重复 |

---

## 核验结论（对主视角「资源生命周期」的逐条回答）

1. **纹理**：`asset.rs:218-241` 解码缓存为固定 23 槽 OnceLock（`MENU_TEXT_CACHE` 为 dead 槽），有界、非增长型泄漏；`render/gpu.rs:276-292` 预热纹理随 `GpuRenderer` 生命周期托管，wgpu TextureView 持 Arc 维持纹理存活（D1-04/D1-05 撤回）。真正未闭环的是 `GpuRenderer.window` 无 `impl Drop`（ROUND_02 D4-06 / ROUND_54 D4-01 已记，本轮标重复）。新增 D4-02：surface resize 只改 w/h 不重读 caps。
2. **WAV**：`sfx.rs:9-22` 14 WAV `include_bytes!` 编进 so；`:83-125` 失败闭包 + 入池失败补漏 + `MP_POOL_MAX=8` 有界池 + OnDestroy `release_all` 全链路在位。新增 D1-01：池锁 poison 分支泄漏已 start 的播放器（ROUND_15/ROUND_54 修的是"入池失败"，未覆盖"锁失败"）。
3. **文件句柄**：`jni.rs:771-780` 原子写 tmp+rename、`log.rs:70/77` 用 `File::create`/`fs::write` 自动 Drop；全仓无未关闭句柄（ROUND_54 §核验3 同结论）。`log.rs:70` 每帧覆盖探针文件属 I/O 开销（ROUND_24 D1-05 已记，重复）。
4. **线程**：`wgpu_thread.rs:121` attach 无 detach（ROUND_24 D4-02 重复）；`:78-114` spawn catch_unwind + STARTING CAS + COMMIT 闸门自洽（W 类撤回）；新增 D1-02：每帧 `run_test_hooks` 的固定 getprop/锁开销。
5. **GL context / ANativeWindow**：offscreen 每帧 `surface_to_window`→draw→`window_release` 配对；新增 D4-01：panic 路径跳过 release 泄漏强引用。`SURFACE_MODE` 粘性、`rx.recv()` 无超时、`cached_size` 不刷新均为往轮已记（重复）。
6. **去重纪律**：本轮 100 候选中仅 4 条为本轮新增真问题（同视角 ROUND_54 已覆盖绝大多数），22 条经逐行复核撤回，74 条标跨域重复并指向主域轮次；未把任何误报硬标真问题。

## Top P0

本轮无 P0（静态审计，无精确实测的数据丢失/崩溃级证据）。新增 4 条均为 P3 条件性资源/状态风险：D1-01（sfx 池锁 poison 泄漏）、D1-02（每帧钩子固定开销）、D4-01（panic 路径 ANativeWindow 强引用泄漏）、D4-02（surface resize 使用过期 config）。

候选总数=100，真问题=4/撤回=22/跨域重复=74/未开域=0。
