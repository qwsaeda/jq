# 对抗审计台账 ROUND 74

> 生成：2026-11-25 ｜ 任务书：`BRIEF_74.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc`（重点审 `db145cfc` / `dcc6df6f` / `3d2c5920` 三个最近提交）｜ 工作树：仅多轮次 untracked 台账（非生产代码）｜ 方法：静态逐行审计（未连设备、未 build/test）
> 本轮主视角：**最近修复自洽性**（git log 最近提交的改动是否正确完整）——核验修复是否引入新矛盾、同型点是否全覆盖、提交文案是否与同提交产物一致。
> 去重范围：写盘时已存在全部 `ROUND_01..73.md`（含并行产出的 25-73）+ `FIX_QUEUE.md`。**关键事实**：并行轮 `ROUND_49` 与主视角完全相同，其 D1-01/02、D3-02、D5-05、D6-02、D8-01 已独立记录本轮多数 P2 候选；另 `ROUND_26` D3-03、`ROUND_46` D1-02、`ROUND_25/96` D1-06/D1-02 分别先记。按纪律全部标「跨域重复」，不计新增真问题——这是 75 轮高饱和空间的诚实结果，非漏审。

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | 修复残留注释/缩进/重复赋值/重复门 | 2 | 1 | 7 |
| D2 工具链门禁 | 门禁结论自洽/判据口径 | 1 | 2 | 7 |
| D3 文档一致性 | SPEC/FORWARD_AUDIT/INDEX 同提交口径 | 2 | 2 | 6 |
| D4 渲染 GL | 修复触及的渲染诊断/几何分支 | 0 | 3 | 7 |
| D5 事件规则 | cfg4 三道门/on_draw/钩子前置条件 | 1 | 2 | 7 |
| D6 交付物包管理 | 哈希基准/真机实证口径 | 1 | 3 | 6 |
| D7 翻译忠实度 | 单一真值源/诚实边界表述 | 0 | 3 | 7 |
| D8 git 卫生与规范 | commit message 与产物一致/作者口径 | 1 | 4 | 5 |
| D9 正向业务对齐 | 开局入口/屏态/版本文案 | 0 | 4 | 6 |
| D10 真机与设备侧 | 跨进程消费标记/seq 钩子/脚本时序 | 0 | 3 | 7 |
| **合计** | | **8** | **27** | **65** |

分级（仅真问题；跨域重复行保留原候选级不计入）：**P0 = 0**（静态审计无设备实测，无确凿数据丢失/崩溃证据）／**P1 = 0**／**P2 = 0**／**P3 = 8**。
未开域：**0**（10 域全部开；D4/D7/D9/D10 真问题为 0——同型候选已被并行轮记录，如实记少不凑数）。

---

## D1 代码质量（2 真 / 1 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `jni.rs:237` — `inv_check` 头注释仍称"用 static Mutex 存上一步快照…跨调用比较"，dcc6df6f 已删 static 改局部快照 | P3 | 跨域重复（ROUND_26 D3-03 / ROUND_49 D1-01 主域） |
| D1-02 | `jni.rs:243-248` — ROUND_24 新增 `///` 块与 `fn inv_check` 顶格，脱离 `mod android_impl` 缩进层级 | P3 | 跨域重复（ROUND_49 D1-02 主域） |
| D1-03 | `ui.rs:255` — `difficulty_select` 先调 `reset_for_new_game()`（已清 `pending_cell`），紧接又写 `self.pending_cell = None;` 重复赋值=单一真值源残留（ROUND_69 D1-09 记的是"未清 AI due"另一问题） | P3 | 真问题 |
| D1-04 | `log.rs:124` — `getprop` 里 `CString::new(name).unwrap_or_else(...CString::new("invalid").unwrap())` 与 setprop 同型：名称含 NUL 时读错误属性而非跳过；前轮只记 :65 setprop，未记此点 | P3 | 真问题 |
| D1-05 | `rules.rs:194-208` + `234-247` — 两道同构"大本营普通子安全岛"门，ROUND_23 补第一道、ROUND_24 补第二道 revealed | P2 | 跨域重复（ROUND_46 D1-02 主域） |
| D1-06 | 撤回 `D1-R1`：怀疑 `inv_check` relabel 判据把"棋子走掉留空格"误报翻回背面 — 撤回：`jni.rs:260` 已加 `&& !now[i].is_empty()` 排除空格 | — | 撤回误报 |
| D1-07 | `log.rs:143-144` — 连续两行重复 `#[cfg(target_os="android")]`，归 ROUND_24 D1-03 / ROUND_32 D1-09 主域 | — | 跨域重复 |
| D1-08 | `log.rs:65` — setprop CString 失败 fallback 写属性名 "invalid" 静默污染，归 ROUND_24 D1-04 主域 | — | 跨域重复 |
| D1-09 | `log.rs:69-72` — setprop 每次 `File::create` 写探针，渲染循环持续私有目录 I/O，归 ROUND_24 D1-05 主域 | — | 跨域重复 |
| D1-10 | `jni.rs:313-320` — `with_lock`/`with_game` 各复制一份 Game 懒初始化，归 ROUND_24 D1-09 主域 | — | 跨域重复 |

## D2 工具链门禁（1 真 / 2 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `GATE_REPORT.md:5,9` + `FORWARD_AUDIT.md:40` — 同提交 db145cfc 内 G5=SKIP(--no-device) vs "G0–G7 带设备全 PASS/0 崩溃" | P2 | 跨域重复（ROUND_49 D3-02/D6-02 主域） |
| D2-02 | `FORWARD_AUDIT.md:18` — "TODO/unimplemented!/stub 扫描：生产代码 0 处"判据口径不含 `unreachable!()`，而 `asset.rs:292` 确有 `Tex::White => unreachable!()`；"0 处"扫描面不完整（ROUND_49 D1-04 记的是 INV_REPORTS 口径，非此点） | P3 | 真问题 |
| D2-03 | 撤回 `D2-R1`：怀疑 gametest 60 局全和棋=终局分支零覆盖 — 撤回：`rules.rs:828/873/887` 三单测覆盖吃旗胜/困毙/和棋（ROUND_49 D7-01 另记"单测存在≠60局路径覆盖"口径，不在此重复） | — | 撤回误报 |
| D2-04 | 撤回 `D2-R2`：怀疑 `ai_force_due` 让 AI 在动画未播完落子是缺陷 — 撤回：系玩家连点催办既定取舍（FORWARD_AUDIT §四） | — | 撤回误报 |
| D2-05 | `rust_all.sh:59` — 测试门禁只需 ≥1 条 "test result: ok" 即通过，归 ROUND_24 D2-02 主域 | — | 跨域重复 |
| D2-06 | `rust_all.sh:338-339` — 钩子结果只要非 NONE（含 "fail"）即记 PASS，归 ROUND_24 D2-01 主域 | — | 跨域重复 |
| D2-07 | `game_dev_pipeline.sh:74` — G1 用 `--quick`，归 ROUND_24 D2-06 主域 | — | 跨域重复 |
| D2-08 | `game_dev_pipeline.sh:152-155` — G6 只验任务书生成、不验 ROUND 台账，归 ROUND_24 D2-07 主域 | — | 跨域重复 |
| D2-09 | `hash_baseline_consistency_check.py:66-80` — 只核 Rust APK 三处 + phase3 两处，归 ROUND_24 D6-04 主域 | — | 跨域重复 |
| D2-10 | `e2e_touch_check.sh:27,55` — 启动/重进固定 `sleep 4`，归 ROUND_24 D2-08 主域 | — | 跨域重复 |

## D3 文档一致性（2 真 / 2 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `SPEC_HUMAN_PLAY.md:177` — §5.2 "雷/旗攻击 cfg4 下仅工兵（雷无门槛，旗需挖满 3 雷）"未同步 db145cfc 的"仅已翻明目标生效"口径，与 §2:64/68、§3:87-88 不一致（前轮只记 SPEC_BUSINESS:39，未记本行） | P3 | 真问题 |
| D3-02 | `SPEC_HUMAN_PLAY.md:209,346-361` — db145cfc 文案称"SPEC 滞后已改 3 处/唯一真问题"，但 §7 强制 revealed、§13 追溯漏测试仍未同步 | P3 | 跨域重复（ROUND_24 D7-01/03、ROUND_32 D7-01、ROUND_49 D9-02 主域） |
| D3-03 | `FORWARD_AUDIT.md:38` — 称"状态所有权与单一真值源三层自洽"，但 jni.rs:237 陈旧注释 + 双 gates 并存 | P3 | 跨域重复（ROUND_49 D3-03/D1-04 主域） |
| D3-04 | `FORWARD_AUDIT.md:18` — "生产代码 0 处 stub"绝对化表述与 `log.rs:147-155` 非 Android 分支 6 个 no-op（getprop/hook_triggered 等）冲突；虽为测试平台占位仍应标注限定词（ROUND_49 D9-02 记的是 :38 边界清单，非本行） | P3 | 真问题 |
| D3-05 | `MANIFEST.md:26` — "10.0.182.152 全判据 PASS"未标为历史实证，与同提交 G5=SKIP 口径易误读 | P3 | 跨域重复（ROUND_49 D6-02 主域） |
| D3-06 | 撤回 `D3-R1`：怀疑 `SPEC_HUMAN_PLAY.md:64` cfg4 表格仍缺 revealed — 撤回：实读该行已含"仅对已翻明目标生效…未翻暗子跳过门槛"，db145cfc 确实同步 | — | 撤回误报 |
| D3-07 | 撤回 `D3-R2`：怀疑 SPEC 两处 cfg4 修复自相矛盾 — 撤回：§2:68 与 §3:87-88 口径一致，无冲突 | — | 撤回误报 |
| D3-08 | `INDEX_FORWARD.md:28` — 记 8,092 行/135 测试 vs 实算 9,544/152，归 ROUND_24 D3-01 / ROUND_49 D3-01 主域 | — | 跨域重复 |
| D3-09 | `SPEC_HUMAN_PLAY.md:271-276` — §9.4 缺 500ms/催办/输入缓冲，归 ROUND_24 D3-03 / ROUND_34 D3-05 主域 | — | 跨域重复 |
| D3-10 | `save.rs:4` vs `save.rs:123-125` — 模块头"强制全 revealed=1"与实现矛盾，归 ROUND_24 D3-04 主域 | — | 跨域重复 |

## D4 渲染 GL（0 真 / 3 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `wgpu_thread.rs:222-224` — `cached_size` 首帧缓存后只在 None 分支读取，尺寸变化仍按旧 rw/rh；本轮 G5 SKIP 无设备复验 | P3 | 跨域重复（ROUND_24 D4-01 主域） |
| D4-02 | `log.rs:31-32` — `ANativeWindow_setBuffersGeometry` 返回码丢弃，几何设置失败仍继续 lock | P3 | 跨域重复（ROUND_25 D1-07 / ROUND_41 D1-02 / ROUND_75 D1-10 主域） |
| D4-03 | 怀疑 `log.rs:50-51` 以 4 字节/像素硬编码 `di=y*stride*4+x*4` 在 buffer 非 RGBA_8888 时越界 — 撤回：当前 `setBuffersGeometry` 明确请求 RGBA_8888（:31），且 ROUND_27 D4-09 / ROUND_77 D4-09 已正面核验 stride 守护链闭合；属条件性假设非当前缺陷 | — | 撤回误报 |
| D4-04 | 撤回 `D4-R1`：怀疑 `asset.rs:292 Tex::White => unreachable!()` 可达 — 撤回：`texture_rgba` 对 White 返回 None（ROUND_24 D4-R1 主域） | — | 撤回误报 |
| D4-05 | 撤回 `D4-R2`：怀疑三段守卫断言恒真对象混淆 — 撤回：真正 vacuous 断言在 D5-01（已归 ROUND_49 D5-05 主域），不在此重复 | — | 撤回误报 |
| D4-06 | `wgpu_thread.rs:121-124` — `attach_current_thread()` 无配对 detach，归 ROUND_24 D4-02 主域 | — | 跨域重复 |
| D4-07 | `render/gles.rs:21-30` — `button_hit` 用朴素 `vx/view_w` 不走 ViewTransform，归 ROUND_24 D4-03 主域 | — | 跨域重复 |
| D4-08 | `asset.rs:700` — 选中框只在 `!c.is_empty()` 时画，归 ROUND_24 D4-04 主域 | — | 跨域重复 |
| D4-09 | `asset.rs:170` — `WINDOW_MS=320` 与 jni.rs 注释"260ms"漂移，归 ROUND_24 D4-05 主域 | — | 跨域重复 |
| D4-10 | `render/gpu.rs:375` — `quads.is_empty()` 返回 None 被记 gpu_fallback，归 ROUND_24 D4-06 主域 | — | 跨域重复 |

## D5 事件规则（1 真 / 2 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `rules.rs:708-728` — `on_draw_three_stage_guard` ③ 段：② 后 stage 已 Over，`decided` 继承 Over，on_draw 首行早退，`winner != None` 守卫未被测到 | P2 | 跨域重复（ROUND_49 D5-05 主域） |
| D5-02 | `rules.rs:194-208` vs `234-247` — 两道大本营门对已翻明普通子重复返 false，ROUND_24 只补第二道 revealed 未收敛 | P3 | 跨域重复（ROUND_46 D1-02 主域） |
| D5-03 | `jni.rs:380-383` — `jq.dumpseq_done` 在 with_lock 生成内容前 setprop，若生成失败则 done 已置 | P3 | 跨域重复（ROUND_24 D10-02 / ROUND_49 D5-04 主域） |
| D5-04 | `log.rs:96-99` — `fired_set` insert 永久占位，同进程即便 `_res` 复位也不二次触发 | P3 | 跨域重复（ROUND_25 D1-06 / ROUND_96 D1-02 主域） |
| D5-05 | `ui.rs:268-271` — `restart()` 硬复位 `st.cfg=[1,1,1,1,1]`，终局"再来一局"后用户在 GameSet 关闭的规则开关被静默重置；ROUND_24 D9-04 只记 difficulty_select 同型点，未记 restart | P3 | 真问题 |
| D5-06 | 撤回 `D5-R1`：怀疑 `base_gate_does_not_peek_hidden_rank` 前置 cell1 非大本营致空转 — 撤回：`board.rs:22 is_base(0,1)=true`，断言有效 | — | 撤回误报 |
| D5-07 | 撤回 `D5-R2`：怀疑 `inv_check >3` 被合法炸弹同归突破 — 撤回：逐分支最多改三格（ROUND_24 D5-R3 主域） | — | 撤回误报 |
| D5-08 | `jni.rs:1479` / `ui.rs:124-126` — AI 回合连点 `Option` 覆盖，归 ROUND_24 D5-04 主域 | — | 跨域重复 |
| D5-09 | `jni.rs:190-191` — `ai_force_due` 与动画窗口冲突（设计取舍），归 ROUND_24 D5-05 主域 | — | 跨域重复 |
| D5-10 | `rules.rs:404-416` — `can_select_for_touch` 暗棋双语义，归 ROUND_24 D9-05 主域 | — | 跨域重复 |

## D6 交付物包管理（1 真 / 3 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `dist/MANIFEST.md:19` — 标题"★ 2026-11-23 补录"未随 db145cfc 更新 APK md5（2bfc77ee→81808a84）同步时效说明；基准值改而补录日期/语境仍旧（ROUND_38 D6-01 记的是"无 AI 判据锚点"，非本点） | P3 | 真问题 |
| D6-02 | `dist/MANIFEST.md:26` — "10.0.182.152 全判据 PASS"未在 db145cfc（G5=SKIP）上下文标为历史实证 | P3 | 跨域重复（ROUND_49 D6-02 主域） |
| D6-03 | 撤回 `D6-R1`：怀疑改了 MANIFEST APK md5 但 APK 未重编致漂移 — 撤回：`md5sum dist/phase_rs_rust.apk`=81808a84… 与 MANIFEST/INDEX 一致 | — | 撤回误报 |
| D6-04 | 撤回 `D6-R2`：怀疑 APK 内 so md5 不符 — 撤回：`unzip -p … libjunqi.so 经 md5sum`=54c55747… 与 MANIFEST:21 / INDEX:66 一致 | — | 撤回误报 |
| D6-05 | 撤回 `D6-R3`：怀疑 14 JNI 符号在最近修复中丢失 — 撤回：`nm -D` 计 14 个 `Java_com_qwsaeda_App_*`，与 MANIFEST 一致 | — | 撤回误报 |
| D6-06 | `hash_baseline_consistency_check.py:66-80` — 只核三处 + phase3 两处，phase0/1/2 从不实算，归 ROUND_24 D6-04 主域 | — | 跨域重复 |
| D6-07 | `rebuild_rust_apk.sh:74-76` — 全量拷贝 spak_res 含非纹理素材，归 ROUND_24 D6-02 主域 | — | 跨域重复 |
| D6-08 | `build_phases.sh:89-108` — 按 refs 清单注入与 Rust APK 全量口径分叉，归 ROUND_24 D6-03 主域 | — | 跨域重复 |
| D6-09 | `FORWARD_AUDIT.md:8` — "hash PASS 实算=MANIFEST=INDEX"表述与 D6-06 覆盖缺口并置无边界说明，归 ROUND_24 D6-04 主域 | — | 跨域重复 |
| D6-10 | `INDEX_FORWARD.md:66` — APK md5 与 MANIFEST 一致（本轮已核），归 D6-03 撤回锚点 | — | 跨域重复 |

## D7 翻译忠实度（0 真 / 3 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `FORWARD_AUDIT.md:18,38` — "唯一真问题=SPEC 滞后（已修）"下仍留 §5.2:177 未同步，穷尽性声明与实测不符 | P3 | 跨域重复（ROUND_49 D9-02 主域） |
| D7-02 | `rules.rs:194-208`+`234-247` — "单一真值源"声明（FORWARD_AUDIT:22）与双门并存矛盾 | P3 | 跨域重复（ROUND_46 D1-02 / ROUND_49 D3-03 主域） |
| D7-03 | `jni.rs:9-11` vs `jni.rs:190-191` — 注释"动画先播完→AI 应着"与 ai_force_due 设 now 冲突 | P3 | 跨域重复（ROUND_24 D3-05 主域） |
| D7-04 | 撤回 `D7-R1`：怀疑 §2 cfg4 表格"雷无门槛"与代码"雷仅工兵"矛盾 — 撤回：表首句已写"仅工兵可攻击"，"无门槛"指无挖满 3 雷数量门槛，一致 | — | 撤回误报 |
| D7-05 | 撤回 `D7-R2`：怀疑 `FORWARD_AUDIT.md:5` "OnBluetooth 空实现"违反"0 空实现" — 撤回：报告明示为保 14 符号的诚实边界（jni.rs:1531） | — | 撤回误报 |
| D7-06 | 撤回 `D7-R3`：怀疑 `jni.rs:1125` 边界文案露出未实现功能 — 撤回：仅对话框提示无协议代码 | — | 撤回误报 |
| D7-07 | `SPEC_HUMAN_PLAY.md:346-361` — §13 漏列 `base_gate_does_not_peek_hidden_rank`，归 ROUND_32 D7-01 主域 | — | 跨域重复 |
| D7-08 | `SPEC_HUMAN_PLAY.md:209-210` — §7 复盘"强制全 revealed"与 save.rs 相反，归 ROUND_24 D7-03 主域 | — | 跨域重复 |
| D7-09 | `SPEC_BUSINESS.md:68` — EV_DEAD "同归"归属，归 ROUND_24 D7-02 主域 | — | 跨域重复 |
| D7-10 | `gametest.rs:11-16` — `ai_step` 的 `_me` 不用，归 ROUND_24 D7-04 主域 | — | 跨域重复 |

## D8 git 卫生与规范（1 真 / 4 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `db145cfc` commit message 写"G0-G7 全 PASS"，同提交 GATE_REPORT:5 G5=SKIP | P2 | 跨域重复（ROUND_49 D8-01 主域） |
| D8-02 | `git log -3 --format='%an'` — 全部提交作者仍为 `junqi-reverse@local`，与纯正向开发口径（包名 com.qwsaeda.junqirs）失配；历史身份未随方向切换收敛（前轮无此视角记录） | P3 | 真问题 |
| D8-03 | 撤回 `D8-R1`：怀疑五文件捆绑提交违反原子性 — 撤回：同属一轮审计回路，捆绑一致 | — | 撤回误报 |
| D8-04 | 撤回 `D8-R2`：怀疑 dcc6df6f 混改源码与 ROUND_24.md — 撤回：修复+台账属同一回路 | — | 撤回误报 |
| D8-05 | 撤回 `D8-R3`：怀疑工作树多 untracked 是杂物 — 撤回：均为审计规范/并行轮次台账，非生产代码 | — | 撤回误报 |
| D8-06 | 撤回 `D8-R4`：怀疑 GATE_REPORT 时间戳与提交不同步 — 撤回：15:42:49 < 15:43:00 合理 | — | 撤回误报 |
| D8-07 | `.git/hooks/pre-commit` 仅校验三处哈希，归 ROUND_24 D8-01 主域 | — | 跨域重复 |
| D8-08 | `rev64/tools/install_hooks.sh` 装本地 `.git/hooks` 不入版本库，归 ROUND_24 D8-02 主域 | — | 跨域重复 |
| D8-09 | 并行 ROUND_25..73 untracked 未即时入库，归 D8-07 钩子覆盖缺口主域 | — | 跨域重复 |
| D8-10 | `FORWARD_AUDIT.md:40` 设备文案失真的工具链面，归 D2-01 主域 | — | 跨域重复 |

## D9 正向业务对齐（0 真 / 4 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `ui.rs:191-198` — `newgame_confirm()` 不设 `set_screen(Screen::Game)` 且不重建棋盘，仅置 turn/stage/winner；零调用死代码 | P3 | 跨域重复（ROUND_24 D9-01 主域） |
| D9-02 | `jni.rs:1281` — 软件信息硬编码"版本 1.6.8"，APK md5 更替后无自动版本真值源 | P3 | 跨域重复（ROUND_24 D9-03 主域） |
| D9-03 | 撤回 `D9-R1`：怀疑 db145cfc 改 cfg4 后明棋也生效 — 撤回：三道门均有 `st.mode==MODE_FLIP` 前置 | — | 撤回误报 |
| D9-04 | 撤回 `D9-R2`：怀疑 `reset_for_new_game()` 未清 `undo_rp_cursors` — 撤回：其内部 `clear_undo()` 同步清两栈 | — | 撤回误报 |
| D9-05 | 撤回 `D9-R3`：怀疑 `new_game_clears_pending_even_on_same_screen` 对 difficulty_select 无效 — 撤回：测试在 Game 屏前置登记 pending，断言有效 | — | 撤回误报 |
| D9-06 | 撤回 `D9-R4`：怀疑两人新局沿用旧盘 — 撤回：`jni.rs:1188` 走 difficulty_select 重建（ROUND_24 D9-R1 主域） | — | 撤回误报 |
| D9-07 | `ui.rs:272-276` — `open_ingame_menu()` 零调用死代码，归 ROUND_24 D9-02 主域 | — | 跨域重复 |
| D9-08 | `ui.rs:182-186` — difficulty_select 无条件 `cfg=[1,1,1,1,1]`，归 ROUND_24 D9-04 主域 | — | 跨域重复 |
| D9-09 | `rules.rs:404-416` — 暗棋触摸选中双语义，归 ROUND_24 D9-05 主域 | — | 跨域重复 |
| D9-10 | `jni.rs:1119-1125` — 4 个范围外按钮仅边界文案，归 D7-06 撤回锚点 | — | 跨域重复 |

## D10 真机与设备侧（0 真 / 3 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `e2e_touch_check.sh:25` — 启动前清 `jq.mutualtest 0`/`jq.dumpseq 0` 但不清对应 `_done` | P3 | 跨域重复（ROUND_24 D2-04 / ROUND_49 D5-04 主域） |
| D10-02 | `FORWARD_AUDIT.md:40` — "0 崩溃/G0–G7 带设备全 PASS"在 G5=SKIP 当轮无设备证据 | P3 | 跨域重复（ROUND_49 D6-02 主域） |
| D10-03 | 撤回 `D10-R1`：怀疑 `jq.dumpseq_done` 先写致 setprop 失败重放 — 撤回：当前设备 setprop 正常（ROUND_34 D10-02），结构隐患归 D5-03 主域 | — | 撤回误报 |
| D10-04 | 撤回 `D10-R2`：怀疑 `_res` 让 10 钩子永不触发 — 撤回：ROUND_24 D10-R1 实读 10 调用点全写 `_res` | — | 撤回误报 |
| D10-05 | 撤回 `D10-R3`：怀疑 `tap 98 1470` 分辨率特化必假 FAIL — 撤回：默认设备 900×1600 已校（ROUND_24 D10-04 记换分辨率风险） | — | 撤回误报 |
| D10-06 | `rust_all.sh:358` — 真机路线清触发文件但不清 `_res`，归 ROUND_24 D10-01 主域 | — | 跨域重复 |
| D10-07 | `e2e_touch_check.sh:12` — `prop()` 无 adb_ensure，归 ROUND_24 D10-03 主域 | — | 跨域重复 |
| D10-08 | `e2e_touch_check.sh:32-36` — tap 坐标特化未核 `wm size`，归 ROUND_24 D10-04 主域 | — | 跨域重复 |
| D10-09 | `rust_all.sh:173-176` — `wait_prop` 15×1s 无总超时，归 ROUND_24 D10-05 主域 | — | 跨域重复 |
| D10-10 | `GATE_REPORT.md:5` — G5 SKIP 的设备侧根因（--no-device），归 D2-01 主域 | — | 跨域重复 |

---

## 核验结论（对主视角"最近修复自洽性"的逐条回答）

1. **`dcc6df6f` 的 `inv_check` 局部快照修复是否正确完整？** —— **代码正确**（4 处调用 `jni.rs:825/833/873/907` 全改 `inv_check(&before, st, …)`，`INV_PREV` static 已删）；周边注释/缩进滞后已被 ROUND_26 D3-03、ROUND_49 D1-01/02 记录（跨域重复）。
2. **`rules.rs` 大本营 revealed 门修复是否正确完整？** —— **行为正确**（未翻暗子跳过门，`board.rs:22` 确证 cell1 是大本营，`base_gate_does_not_peek_hidden_rank` 断言有效）；两道同构门未收敛已被 ROUND_46 D1-02 记录（跨域重复）。
3. **`ui.rs` `reset_for_new_game()` 是否正确完整？** —— **正确**（undo/selected/pending 全清、三入口都走它、`clear_undo` 同步清游标栈）。本轮新发现两点：`difficulty_select:255` 重复赋值（D1-03）、`restart:268-271` 硬复位 cfg（D5-05），均属修复周边未同步。
4. **`3d2c5920` 跨进程消费标记是否正确完整？** —— 方向正确（10 调用点全写 `_res`）；`fired_set` 永久占位、`dumpseq_done` 先写、`_done` 残留分别被 ROUND_25/96、ROUND_24 D10-02、ROUND_49 D5-04 记录（跨域重复）。
5. **`db145cfc` SPEC/FORWARD_AUDIT/GATE_REPORT 是否自洽？** —— **不自洽**，但 G5 SKIP vs "带设备全 PASS"、commit message 失真、"唯一真问题"过度声明均已被 ROUND_49 D3-02/D6-02/D8-01/D9-02 记录（跨域重复）。本轮唯一新增文档面 = `SPEC_HUMAN_PLAY.md:177` §5.2 未同步（D3-01）与 `FORWARD_AUDIT.md:18` "0 stub"绝对化（D3-04）。
6. **哈希/符号是否随最近修复漂移？** —— 否。APK md5 81808a84、so md5 54c55747、14 JNI 导出均实算一致（D6-03/04/05 撤回）。
7. **`on_draw_three_stage_guard` 三段断言是否独立？** —— 否，③ 因 stage 已 Over 早退，`winner != None` 守卫未测到；已由 ROUND_49 D5-05 记录（跨域重复）。

## Top P0

本轮无 P0（静态审计，未连设备，无数据丢失/崩溃级确凿证据）。**本轮无新增 P2/P1**：所有 P2 候选（on_draw vacuous、双 gates、G5 SKIP 文案失真、commit message 失真）均已被并行 ROUND_49/46 独立记录并按纪律标跨域重复，不重复计真问题。

唯一真问题（均 P3，按影响面排序）：
1. **D3-01** `SPEC_HUMAN_PLAY.md:177` — §5.2 cfg4 雷/旗攻击未同步"仅已翻明目标生效"，与 §2/§3 新口径分叉（db145cfc 只改 §2/§3 漏 §5.2）。
2. **D5-05** `ui.rs:268-271` — `restart()` 硬复位 `cfg=[1,1,1,1,1]`，终局重开静默重置用户 GameSet 规则开关（ROUND_24 D9-04 只记 difficulty_select 同型点）。
3. **D1-03** `ui.rs:255` — `difficulty_select` `reset_for_new_game()` 后重复 `pending_cell=None` 赋值。
4. **D1-04** `log.rs:124` — `getprop` CString 失败 fallback 读错误属性名（前轮只记 setprop:65）。
5. **D2-02** `FORWARD_AUDIT.md:18` — "0 stub"扫描口径不含 `unreachable!()`（asset.rs:292）。
6. **D3-04** `FORWARD_AUDIT.md:18` — "0 stub"绝对化 vs log.rs 非 Android 6 个 no-op。
7. **D6-01** `dist/MANIFEST.md:19` — 补录日期未随 md5 更新同步。
8. **D8-02** `git log` 作者仍 `junqi-reverse@local`，与纯正向口径失配。

## 方法论沉淀

- **同提交交叉核验**：G5 SKIP 与"带设备全 PASS"矛盾单看任一文件都自洽，对读 commit message ↔ GATE_REPORT ↔ FORWARD_AUDIT 才暴露——"最近修复自洽性"视角的最高杠杆手法（ROUND_49 同法独立坐实）。
- **修复闭环三问**：代码是否正确 / 同型点是否全覆盖 / 文案注释是否同步，三者常缺其一；但须先 grep 确认该缺口是否已被其他轮记录。
- **饱和空间去重纪律**：75 轮同码库，主视角与 ROUND_49 重合；绝大多数候选在写盘时已被并行轮记录，如实标跨域重复（65 条），只保留 8 条真正未被记录的新真问题。撤回 27 条均写明为何撤回（哈希/JNI 实算一致、测试前置合法、边界非 bug、条件性假设）。
- **只读约束**：全程 `git show`/`sed`/`grep`/`md5sum`/`unzip -p`/`nm -D`，未 build/test、未连设备、未改生产代码、未提交。

候选总数=100，真问题=8/撤回=27/跨域重复=65/未开域=0。
