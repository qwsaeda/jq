# 对抗审计台账 ROUND 79

> 生成：2026-11-25 ｜ 任务书：`BRIEF_79.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：并发子代理产出多个 `?? ROUND_XX.md` + `?? ROUND_ANGLES.md`/`?? SUBAGENT_INSTRUCTIONS.md`（本轮只读未改）｜ 方法：静态逐行审计（未连设备、未 cargo build/test）
> 本轮主视角：**资源生命周期（纹理 / WAV / 文件句柄 / 线程 / GL context 释放）**
> 去重基准：`ROUND_01.md`~`ROUND_24.md` 及本轮写前实存的并发轮次（25–97 中已落盘者，重点 `ROUND_54.md` 同视角）+ `FIX_QUEUE.md`；已记项一律标「跨域重复/↔已修」，不冒充新发现。

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | 所有权/锁/GlobalRef/缓存生命周期 | 2 | 3 | 5 |
| D2 工具链门禁 | 脚本文件句柄/日志/假绿 | 0 | 4 | 6 |
| D3 文档一致性 | 注释↔实现/口径/规模 | 0 | 4 | 6 |
| D4 渲染 GL | 线程恢复/surface/纹理/window | 1 | 4 | 5 |
| D5 事件规则 | 反馈/音效/规则门 | 0 | 5 | 5 |
| D6 交付物包管理 | 哈希/资源注入/STORE | 0 | 4 | 6 |
| D7 翻译忠实度 | 规格追溯/语义漂移 | 0 | 4 | 6 |
| D8 git 卫生 | 钩子/基准/工作树 | 0 | 3 | 7 |
| D9 正向业务对齐 | 死代码/文案/开关 | 0 | 4 | 6 |
| D10 真机与设备侧 | 截图文件/属性/钩子（只读） | 1 | 4 | 5 |
| **合计** | | **4** | **39** | **57** |

分级：**P0 = 0**（纯静态审计，无精确实测证据，按纪律不造 P0）／**P1 = 0**／**P2 = 2**／**P3 = 2**。
未开域：**0**（10 域全开；本轮为同视角第三轮，前 78 轮（尤其 ROUND_54）已穷举主视角高频资源点，故真问题仅 4 条，其余 96 条按撤回/跨域如实补足，不把旧项包装成新发现）。

---

## D1 代码质量（2 真 / 3 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `sfx.rs:107-123` + `:42-46` — `MP_POOL.lock()` 用 `if let Ok`，锁中毒时整段入池被跳过；此时 mp 已 `start()` 成功却既不入池也不 `release()` → native MediaPlayer 泄漏；与 `release_all` 的 `into_inner()` poison 恢复不对称 — `if let Ok(mut pool) = MP_POOL.lock()` / `Err(e) => std::mem::take(&mut *e.into_inner())` | P3 | 真问题 |
| D1-02 | `jni.rs:716-722` + `:730` — `new_global_ref(&view)` 失败早退返回 `view.into_raw()`：G_VIEW 保持 0、`:730 wgpu_thread::start` 永不执行，但 `:714 setContentView(view)` 已完成 → 有 View 无渲染线程（永久黑屏）且无诊断属性，仅清异常 — `Err(_) => { ...; return view.into_raw(); }` | **P2** | 真问题 |
| D1-03 | `D1-R1`：`sfx.rs:116-122` 入池失败 mp 既未入池也未 release — 撤回：ROUND_15 D3-N1 已修，Err 分支显式 `release()` + `clear()` | — | 撤回误报 |
| D1-04 | `D1-R2`：`asset.rs:292` `Tex::White => unreachable!()` 可达致线程 panic — 撤回：`:267 texture_rgba` 对 White 先返 None（ROUND_24 D4-R1） | — | 撤回误报 |
| D1-05 | `D1-R3`：`render/gpu.rs:353-370` `upload_texture` 末 Drop Texture 使 BindGroup 纹理悬空 — 撤回：`create_view()` 的 TextureView 持 Arc 保活（ROUND_54 D1-08） | — | 撤回误报 |
| D1-06 | `log.rs:68-72` setprop 每调用 `File::create` 探针文件 — ROUND_24 D1-05 / ROUND_54 D4-11 | — | 跨域重复 |
| D1-07 | `asset.rs:221` `MENU_TEXT_CACHE` OnceLock 死缓存 — ROUND_54 D1-01 | — | 跨域重复 |
| D1-08 | `render/gpu.rs:121,463,512` `readback_bytes` 死状态 — ROUND_54 D1-02 | — | 跨域重复 |
| D1-09 | `sfx.rs:69` WAV 固定路径每事件重写 — ROUND_54 D1-05 / ROUND_58 D1-01 | — | 跨域重复 |
| D1-10 | `log.rs:85-100` `FIRED` HashSet 只 insert 不回收 — ROUND_54 D1-06 / ROUND_96 D1-02 | — | 跨域重复 |

## D2 工具链门禁（0 真 / 4 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `D2-R1`：`rust_all.sh:228` screencap 失败读上一轮陈旧 PNG — 撤回：ROUND_84 D1-02 实证 `>` 每次先截断文件，失败留空不会复用旧图 | — | 撤回误报 |
| D2-02 | `D2-R2`：`rebuild_rust_apk.sh:78` zipalign 管道吞 rc — 撤回：脚本 `set -uo pipefail` 生效（ROUND_34 D2-04） | — | 撤回误报 |
| D2-03 | `D2-R3`：`rust_all.sh:47-57` `test_ok` 0 passed 假 PASS — 撤回：`grep -qE 'ok\. [1-9][0-9]* passed'` 已排除 0（ROUND_54 D2-07） | — | 撤回误报 |
| D2-04 | `D2-R4`：`rust_all.sh:105` 生成器失败仍跑陈旧测试文件 — 撤回：ROUND_05 D2-04 已修 `GEN_RC` 守卫，本轮未发现回退 | — | 撤回误报 |
| D2-05 | `rust_all.sh:338` 钩子写 `fail` 被当 PASS — ROUND_24 D2-01 / ROUND_54 D2-01 | — | 跨域重复 |
| D2-06 | `rust_all.sh:59` 测试数不校验（删测试仍绿） — ROUND_24 D2-02 | — | 跨域重复 |
| D2-07 | `rebuild_rust_apk.sh:84` STORE 门禁漏 PNG/WAV — ROUND_54 D2-04 | — | 跨域重复 |
| D2-08 | `rebuild_rust_apk.sh:107,122,124` 设备 IP 硬编码 — ROUND_54 D2-05 | — | 跨域重复 |
| D2-09 | `rust_all.sh:173-183` `wait_prop` 无总超时 — ROUND_24 D10-05 | — | 跨域重复 |
| D2-10 | `e2e_touch_check.sh:49` 截图固定路径陈旧图 — ROUND_81 D10-03 | — | 跨域重复 |

## D3 文档一致性（0 真 / 4 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `D3-R1`：`dist/MANIFEST.md:36` 验签口径仍写 v1+v2 — 撤回：实读已为 v1+v2+v3=true（ROUND_34 D3-01） | — | 撤回误报 |
| D3-02 | `D3-R2`：`rebuild_rust_apk.sh:75` STORE 段 rc 未查 — 撤回：`:75 PIPESTATUS[0]` + `:76` 非零退出（ROUND_34 D3-02） | — | 撤回误报 |
| D3-03 | `D3-R3`：`SPEC_BUSINESS.md:68` EV_DEAD 同归归属不一致 — 撤回：`Ev::is_capture()` 单一真值已统一（ROUND_34 D7-01） | — | 撤回误报 |
| D3-04 | `D3-R4`：`SPEC_HUMAN_PLAY.md:4` 含逆向地址 — 撤回：实读明示"不引用逆向地址"（ROUND_34 D7-02） | — | 撤回误报 |
| D3-05 | `INDEX_FORWARD.md:28` 记 8092 行/135 测试，实测已超 — ROUND_24 D3-01 | — | 跨域重复 |
| D3-06 | `EXPERIENCE_LOG.md` vs `INDEX_FORWARD.md:28` 测试数矛盾 — ROUND_24 D3-02 | — | 跨域重复 |
| D3-07 | `SPEC_HUMAN_PLAY.md:271-276` §9.4 未写催办/缓冲 — ROUND_24 D3-03 | — | 跨域重复 |
| D3-08 | `save.rs:3` vs `:123-125` "强制全 revealed"矛盾 — ROUND_24 D3-04 | — | 跨域重复 |
| D3-09 | `jni.rs:9-11` vs `:190-192` 动画先播完 vs due=now — ROUND_24 D3-05 | — | 跨域重复 |
| D3-10 | `log.rs:81-84` 注释"native 读后删除" vs `_res` 真消费 — ROUND_24 D3-06 | — | 跨域重复 |

## D4 渲染 GL（1 真 / 4 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `wgpu_thread.rs:177-180` — Surface 轮询 150×33ms 全失败后仅写 `jq.wgpu_state3=window_timeout` 即 `return`；渲染线程结束、无重试/降级路径，app 永久黑屏直到下一次 OnCreate，且该状态属性无设备侧失败判据消费 — `if window.is_null() { setprop(...); return; }` | **P2** | 真问题 |
| D4-02 | `D4-R1`：`wgpu_thread.rs:251-288` `with_local_frame(16)` 局部引用超界 abort — 撤回：帧内实际约 5 引用、16 有余量，无实测超界（ROUND_54 D4-08） | — | 撤回误报 |
| D4-03 | `D4-R2`：`wgpu_thread.rs:90-93` 100 万次 `yield_now()` 自旋致 stop() 超时 detach — 撤回：父线程 `:112` 无条件写 COMMIT，无实际触发路径（ROUND_54 D4-09） | — | 撤回误报 |
| D4-04 | `D4-R3`：`log.rs:34-59` native_window_draw 越界写像素缓冲 — 撤回：`min(bw,w)`/`stride`+`si+3>=len` 兜底，NDK 结构一致（ROUND_04 W-02） | — | 撤回误报 |
| D4-05 | `D4-R4`：`render/gpu.rs:8` 注释"禁止静默不画还报成功"与实现矛盾 — 撤回：`:375 return None` 且调用方写 cpu_fallback（ROUND_34 D4-03） | — | 撤回误报 |
| D4-06 | `render/gpu.rs:103,164` `SURFACE_MODE` 单向置 true 无复位 — ROUND_54 D4-02 / ROUND_41 D4-01 | — | 跨域重复 |
| D4-07 | `render/gpu.rs:108,269` window 字段注释称 Drop 释放但全仓无 `impl Drop` — ROUND_54 D4-01 | — | 跨域重复 |
| D4-08 | `render/gpu.rs:494-503` `device.poll(Wait{timeout:None})`/`rx.recv()` 无超时阻塞 — ROUND_54 D4-07 | — | 跨域重复 |
| D4-09 | `wgpu_thread.rs:209-229` `cached_size` 首帧后永不重读 — ROUND_24 D4-01 | — | 跨域重复 |
| D4-10 | `wgpu_thread.rs:300` 帧末固定 `sleep 400ms` — ROUND_24 D4-07 | — | 跨域重复 |

## D5 事件规则（0 真 / 5 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `D5-R1`：`jni.rs:248` `inv_check` 在 `Ev::Dead` 误判同归 — 撤回：ROUND_24 父会话改动作内局部快照，Dead 分支保留目标格 | — | 撤回误报 |
| D5-02 | `D5-R2`：`UiFx` 新字段构造点漏填 — 撤回：8 处构造全 `..Default::default()` 或显式全字段（ROUND_24 D5-R2） | — | 撤回误报 |
| D5-03 | `D5-R3`：`inv_check` `changed.len()>3` 被合法同归突破 — 撤回：逐分支最多改 from/to 两格（ROUND_24 D5-R3） | — | 撤回误报 |
| D5-04 | `D5-R4`：`rules.rs:404-416` 暗棋双语义并存致点不到 — 撤回：两函数各有屏态/回合门（ROUND_34 D5-04） | — | 撤回误报 |
| D5-05 | `D5-R5`：`sfx.rs:152` `unwrap_or_else(|| panic!())` 生产可崩 — 撤回：14 match 臂齐全，panic 仅防御断言（ROUND_34 D1-03） | — | 撤回误报 |
| D5-06 | `rules.rs:249-250` 大本营第二道门 rank 透视 — ROUND_24 D5-01（已修） | — | 跨域重复 |
| D5-07 | `gametest.rs:75-106` 60 局全和棋、胜/困毙分支零覆盖 — ROUND_24 D5-03 | — | 跨域重复 |
| D5-08 | `jni.rs:1476` AI 回合连点 Option 覆盖丢先前输入 — ROUND_24 D5-04 | — | 跨域重复 |
| D5-09 | `jni.rs:190-192` `ai_force_due` due=now 下一 tick 即落子 — ROUND_24 D5-05 | — | 跨域重复 |
| D5-10 | `jni.rs:884` `take_selected()` 先消费选中，失败则丢失 — ROUND_24 D5-07 | — | 跨域重复 |

## D6 交付物包管理（0 真 / 4 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `D6-R1`：`dist/MANIFEST.md:22-23` APK/so 哈希陈旧 — 撤回：G4 sync 自动回写，实读与 INDEX 一致（ROUND_34 D6-02） | — | 撤回误报 |
| D6-02 | `D6-R2`：`build_phases.sh:193-205` STORE 缺后置校验 — 撤回：`:194` 捕获压缩 so 列表非空即 FAIL（ROUND_34 D6-03） | — | 撤回误报 |
| D6-03 | `D6-R3`：`rebuild_rust_apk.sh:74` store_compressed 副本漂移 — 撤回：`:71-72` 已改仓库单一真源（ROUND_54 D6-05） | — | 撤回误报 |
| D6-04 | `D6-R4`：`hash_baseline_consistency_check.py:67` phase3 校验条件跳过 — 撤回：本轮只读未实跑，沿用 ROUND_34 D8-07 已记，不重复计 | — | 撤回误报 |
| D6-05 | `dist/MANIFEST.md:17` 64 位 so 基准仍指 C 参考树 — ROUND_24 D6-01 | — | 跨域重复 |
| D6-06 | `rebuild_rust_apk.sh:74-76` spak_res 全量注入与 refs 清单分叉 — ROUND_24 D6-02 | — | 跨域重复 |
| D6-07 | `build_phases.sh:89-108` inject_spak_res 口径分叉 — ROUND_24 D6-03 | — | 跨域重复 |
| D6-08 | `hash_baseline_consistency_check.py:66-80` phase0/1/2 md5 不实算 — ROUND_24 D6-04 | — | 跨域重复 |
| D6-09 | `rebuild_rust_apk.sh:42-44` 注入 so 后无本地 md5 相等门禁 — ROUND_54 D6-02 | — | 跨域重复 |
| D6-10 | `rebuild_rust_apk.sh:96` `mv` 在验签前覆盖交付物 — ROUND_54 D6-03 | — | 跨域重复 |

## D7 翻译忠实度（0 真 / 4 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `D7-R1`：`SPEC_BUSINESS.md:68` EV_DEAD 名级"同归"归属不一致 — 撤回：ROUND_34 D7-01 已核为统一分类 | — | 撤回误报 |
| D7-02 | `D7-R2`：`SPEC_HUMAN_PLAY.md:4` 逆向地址违反纯正向 — 撤回：实读明示不引用（ROUND_34 D7-02） | — | 撤回误报 |
| D7-03 | `D7-R3`：`gametest.rs:11-16` `ai_step(_me)` 未用与 C 语义漂移 — 撤回：ROUND_34 D7-03 仅记低风险命名，非行为错 | — | 撤回误报 |
| D7-04 | `D7-R4`：`rules.rs:542-548` `r>RANK_TOP` 分支恒假 — 撤回：rank_of 已 side-aware，分支属防御冗余（ROUND_54 D7-04） | — | 撤回误报 |
| D7-05 | `SPEC_HUMAN_PLAY.md:340` §13 追溯矩阵未列 4 新测试 — ROUND_24 D7-01 | — | 跨域重复 |
| D7-06 | `SPEC_BUSINESS.md:68` EV_DEAD 同归归属 — ROUND_24 D7-02 | — | 跨域重复 |
| D7-07 | `SPEC_HUMAN_PLAY.md:209` §7 复盘重建与 save.rs 相反 — ROUND_24 D7-03 | — | 跨域重复 |
| D7-08 | `gametest.rs:11-16` ai_step 参数语义漂移 — ROUND_24 D7-04 | — | 跨域重复 |
| D7-09 | `render/mod.rs:4-10` lazy 骨架 vs gpu.rs 完整管线 — ROUND_03 D3-02 | — | 跨域重复 |
| D7-10 | `log.rs:81` 注释"读后删除" vs best-effort — ROUND_24 D3-06 | — | 跨域重复 |

## D8 git 卫生与规范（0 真 / 3 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `D8-R1`：`dist/MANIFEST.md:23` 哈希漂移 — 撤回：ROUND_12 D8-N1 已修 sync 回写，本轮未实算有新漂移 | — | 撤回误报 |
| D8-02 | `D8-R2`：`jni.rs:771-780` OnPause 非原子写存档 — 撤回：ROUND_14 D3-N1 已修 tmp+rename（本轮复核在位） | — | 撤回误报 |
| D8-03 | `D8-R3`：`.git/hooks/pre-commit` 本地钩子未安装 — 撤回：ROUND_54 D8-03 实读已安装且逐字节一致 | — | 撤回误报 |
| D8-04 | `game_dev_pipeline.sh:149-158` G6 只验 BRIEF 不验 ROUND 产出 — ROUND_34 D8-01 | — | 跨域重复 |
| D8-05 | `ROUND_ANGLES.md`/`SUBAGENT_INSTRUCTIONS.md` 未入库 — ROUND_34 D8-02 / ROUND_54 D8-02 | — | 跨域重复 |
| D8-06 | `hash_baseline_consistency_check.py:22-24` phase0/1/2 不实算 — ROUND_24 D6-04 | — | 跨域重复 |
| D8-07 | `rust_all.sh:338` fail 当 PASS — ROUND_24 D2-01 | — | 跨域重复 |
| D8-08 | `rust_all.sh:59` 删测试仍绿 — ROUND_24 D2-02 | — | 跨域重复 |
| D8-09 | `rebuild_rust_apk.sh:84` STORE 漏项 — ROUND_54 D2-04 | — | 跨域重复 |
| D8-10 | `rebuild_rust_apk.sh:107` 硬编码 IP — ROUND_54 D2-05 | — | 跨域重复 |

## D9 正向业务对齐（0 真 / 4 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `D9-R1`：`ui.rs:191-198` 两人新局沿用旧棋盘 — 撤回：`jni.rs:1188` 走 `difficulty_select` 重建（ROUND_24 D9-R1） | — | 撤回误报 |
| D9-02 | `D9-R2`：`ui.rs:182-186` cfg 重置是缺陷 — 撤回：ROUND_34 D9-02 记为设计取舍（电脑变着统一难度） | — | 撤回误报 |
| D9-03 | `D9-R3`：`jni.rs:1281` 版本文案硬编码漂移 — 撤回：当前 MANIFEST/INDEX 仍 1.6.8，无实测分叉（ROUND_34 D9-01） | — | 撤回误报 |
| D9-04 | `D9-R4`：`ai.rs:145-153` 两人热座仍 AI 介入 — 撤回：ROUND_24 前已加 `vs_ai` 守卫（ROUND_54 D9-06） | — | 撤回误报 |
| D9-05 | `ui.rs:191-198` `newgame_confirm` 零调用死代码 — ROUND_24 D9-01 | — | 跨域重复 |
| D9-06 | `ui.rs:272-276` `open_ingame_menu` 零调用死代码 — ROUND_24 D9-02 | — | 跨域重复 |
| D9-07 | `jni.rs:1275-1282` 软件信息硬编码版本 — ROUND_24 D9-03 | — | 跨域重复 |
| D9-08 | `ui.rs:182-186` 无条件 `cfg=[1,1,1,1,1]` — ROUND_24 D9-04 | — | 跨域重复 |
| D9-09 | `rules.rs:404-416` 暗棋语义并存 — ROUND_24 D9-05 | — | 跨域重复 |
| D9-10 | `jni.rs:1142` MotionEvent 作 sfx context — ROUND_07 D1-N1 | — | 跨域重复 |

## D10 真机与设备侧（1 真 / 4 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `real_device.sh:79-80,111-112,134-135` — `screencap` 写 `/sdcard/jq_${NAME}.png`/`jq_rj*.png` 并 pull 到 `/tmp/jq_*.png`，全脚本 `grep rm` 零命中 → 每次 shot/realjudge 在设备 sdcard 与宿主 /tmp 永久堆积截图文件，无轮转/清理；与 ROUND_81 D10-03（e2e 陈旧图）同族但不同文件 — `screencap -p "/sdcard/jq_${NAME}.png"` / `pull ... "/tmp/jq_${NAME}.png"` | P3 | 真问题（只读静态分析，未连设备） |
| D10-02 | `D10-R1`：`rust_all.sh:385-389` 截图判据吞 PIL 错误致假 FAIL — 撤回：ROUND_54 D10-01 已记，本轮不重复计 | — | 撤回误报 |
| D10-03 | `D10-R2`：`real_device.sh:107` 固定 `sleep 10` 违反 §11 — 撤回：ROUND_52 D2-05 / ROUND_92 D10-04 已记 | — | 撤回误报 |
| D10-04 | `D10-R3`：`jni.rs:372-378` 渲染线程每帧两次 `getprop` 无配对快照 — 撤回：ROUND_26 D10-01 已记（条件性） | — | 撤回误报 |
| D10-05 | `D10-R4`：`rust_all.sh:358` 清触发文件不清 `jq.<name>_res` — 撤回：ROUND_24 D10-01 已记 | — | 撤回误报 |
| D10-06 | `rust_all.sh:188,:302,:319` 只清 `jq.gpu_state` 不清 wgpu_state3/gpu_err — ROUND_96 D10-01 | — | 跨域重复 |
| D10-07 | `rust_all.sh:394-397` `real_cap` 失败读陈旧图标图 — ROUND_59/81 D10-01 | — | 跨域重复 |
| D10-08 | `e2e_touch_check.sh:12` `prop()` 无 adb_ensure 自愈 — ROUND_24 D10-03 | — | 跨域重复 |
| D10-09 | `e2e_touch_check.sh:32-36` tap 坐标 900×1600 特化 — ROUND_24 D10-04 | — | 跨域重复 |
| D10-10 | `render/gpu.rs:159` `/data/local/tmp/jq_wgpu_surface` 文件开关决定生产渲染路径 — ROUND_01 D4-04 起持续 | — | 跨域重复 |

---

## 核验结论（对主视角"资源生命周期"的逐条回答）

1. **纹理释放**：`asset.rs:218-241` 的 21 个 `OnceLock` 解码缓存常驻（app 生命周期设计取舍），`MENU_TEXT_CACHE`（ROUND_54 D1-01）与 GPU 预热 `.clone()` 双份（ROUND_54 D3-02）均已记；本轮 `upload_texture` 末 Drop Texture 疑悬空经 TextureView Arc 证据撤回（D1-R3）。无新增真问题。
2. **WAV / MediaPlayer**：`sfx.rs` 有界池 `MP_POOL_MAX=8` + 四条失败分支 release + OnDestroy `release_all` 主体完整；本轮新增 **D1-01**——`play` 的 `if let Ok(MP_POOL.lock())` 在锁中毒时静默跳过入池，已 start 的 mp 既不入池也不 release，与 `release_all` 的 `into_inner()` 恢复不对称（P3，锁中毒边角）。
3. **文件句柄**：`jni.rs:771-780` tmp+rename 原子写正确；`log.rs:70` 每调用 File::create（往轮已记）；本轮新增 **D10-01**——`real_device.sh` 截图在 `/sdcard` 与 `/tmp` 双份堆积、全脚本无清理（P3，设备侧文件资源）。
4. **线程生命周期**：`wgpu_thread.rs` 的 start/stop 代次 + COMMIT 闸门 + AttachGuard 自 detach 主体成立；本轮新增 **D4-01**——Surface 轮询 150×33ms 超时后 `return` 且无重试/降级，`jq.wgpu_state3=window_timeout` 无消费点 → 永久黑屏（P2，静态可定位）。`yield_now` 百万次自旋经 ROUND_54 D4-09 撤回。
5. **GL context / ANativeWindow**：`render/gpu.rs:108,269` window 字段无 `impl Drop`（ROUND_54 D4-01）、`SURFACE_MODE` 无复位（ROUND_54 D4-02）、`rx.recv()` 无超时（ROUND_54 D4-07）均归跨域重复，不重复计真问题；offscreen 每帧 `surface_to_window`+`window_release` 配对正确。
6. **JNI GlobalRef 生命周期**：OnDestroy `stop→release_all→DeleteGlobalRef(G_VIEW/G_ACTIVITY)` 顺序正确；本轮新增 **D1-02**——OnCreate 的 `new_global_ref(&view)` 失败早退使 `setContentView` 已执行但 `wgpu_thread::start` 被跳过（P2，永久黑屏无诊断）。ROUND_08 D1-N1 的 G_ACTIVITY 早退泄漏属不同分支的不同后果，不混计。
7. **去重纪律**：ROUND 54 与本轮同视角，已系统穷举纹理/WAV/window/surface/池点；本轮 4 条真问题均经关键词（SURFACE_MODE / MP_POOL poison / window_timeout / real_device screencap / view.into_raw）跨 ROUND_01~97 + FIX_QUEUE grep 确认无同文件同问题记录。其余 96 条中 39 条撤回写明证伪理由、57 条跨域重复归主域。

## Top P0

本轮无 P0（纯静态审计，无精确实测证据）。最高优先级为两条 **P2**（非 P0）：

1. **P2 — D1-02**（`jni.rs:716-722,730`）：`new_global_ref(&view)` 失败时把 G_VIEW 保 0 并早退，跳过渲染线程启动；须在早退前清理已 `setContentView` 的 View 或写明确诊断属性，并覆盖"new_global_ref 失败×N"的压力验证。
2. **P2 — D4-01**（`wgpu_thread.rs:177-180`）：Surface 初始化超时后无降级/重试；须改走已验证的 offscreen→native_window_draw 兜底（或写 `jq.wgpu_state3=window_timeout` 并在设备侧判据消费，禁止黑屏静默）。

次优先 P3：D1-01（`sfx.rs:107` 锁中毒入池跳过导致 mp 泄漏）、D10-01（`real_device.sh` 截图文件双份堆积无清理）。

## 方法论沉淀

- **同视角第三轮的诚实收敛**：ROUND 29/54 已两次覆盖"资源生命周期"，本轮不再把高频点（cached_size / setprop I/O / window Drop / SURFACE_MODE / rx.recv / MENU_TEXT_CACHE）包装成新发现，一律标跨域重复归主域；只从**前轮未锚定的分支**找新点（锁中毒、OnCreate 失败回落、Surface 超时退出、工具侧截图清理）。
- **grep 优先于记忆**：先 `grep -rn "关键词" ROUND_01~97 + FIX_QUEUE` 判重，再 `sed -n` 打开当前文件确认行号；SURFACE_MODE/window_timeout/MP_POOL poison 等词实查无同文件记录后才计真问题。
- **撤回必写理由**：39 条撤回逐条给出证伪依据（已修 / 所有权链合法 / 前轮已记 / 静态无触发路径），不藏误报。
- **工作树**：本轮只写 `ROUND_79.md`，未改生产代码、未 build/test、未连设备；并发子代理产出的其它 ROUND 文件与本轮无关。

---

候选总数=100，真问题=4／撤回=39／跨域重复=57／未开域=0。
自查锚点：域表 4+39+57=100；10 域各 10 行；「域」「撤回」「P0」三锚点齐备。
