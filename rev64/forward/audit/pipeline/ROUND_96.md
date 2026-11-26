# 对抗审计台账 ROUND 96

> 生成：2026-11-25 ｜ 任务书：`BRIEF_96.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：`?? pipeline/*.md` 多个未跟踪（并行子代理写入中），无源码 M ｜ 方法：静态逐行审计（未连设备、未 cargo build/test）
> 本轮主视角：真机与设备侧只读分析（属性/钩子/脚本时序，不连设备）

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 | 未开域 |
|---|---|---:|---:|---:|---:|
| D1 代码质量 | 锁内 FFI/锁中毒/钩子解析 | 4 | 1 | 5 | 0 |
| D2 工具链门禁 | 哈希/verify/判据 | 4 | 1 | 5 | 0 |
| D3 文档一致性 | 流程报告↔实现/工具行数 | 2 | 1 | 7 | 0 |
| D4 渲染 GL | 状态属性口径/像素 alpha | 2 | 1 | 7 | 0 |
| D5 事件规则 | 按钮兜底/探针恒真 | 2 | 1 | 7 | 0 |
| D6 交付物包管理 | STORE/签名/符号门禁 | 3 | 1 | 6 | 0 |
| D7 翻译忠实度 | 纯正向合规 | 0 | 1 | 8 | 1 |
| D8 git 卫生 | 工作树/钩子上库 | 0 | 1 | 8 | 1 |
| D9 正向业务对齐 | 按钮/诚实边界 | 0 | 1 | 9 | 0 |
| D10 真机与设备侧 | 属性残留/钩子/脚本时序 | 8 | 0 | 2 | 0 |
| **合计** | | **25** | **9** | **64** | **2** |

分级：**P0 = 0** / **P1 = 0** / **P2 = 8** / **P3 = 17**。
未开域：D7、D8 各 1 行如实记「未开域」——静态只读下未找到新增可复现项，不凑数。

---

## D1 代码质量（4 真 / 1 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `jni.rs:1270` — `with_game` 闭包内直接调用 `setprop("jq.stats",…)`，属性写 FFI 在锁内执行，慢写会阻塞渲染线程（纪律要求外部调用出锁） — `with_game(|g| crate::log::setprop("jq.stats", &format!(...)))` | P3 | 真问题 |
| D1-02 | `log.rs:99` vs `:105,:117` — 锁中毒时 :99 用 `into_inner()` 恢复，:105/:117 用 `if let Ok` 静默跳过回滚 → 占位不撤销、钩子本进程永久不触发 — `if let Ok(mut set)=fired_set().lock(){ set.remove(name); }` | P3 | 真问题 |
| D1-03 | `log.rs:111` — `std::fs::read(&path)` 读钩子触发文件无长度上限，任意大文件可使 native 端分配暴涨（测试钩子 DoS 面） — `let got = match std::fs::read(&path)` | P3 | 真问题 |
| D1-04 | `jni.rs:371,:402` — 属性 seq 用 `trim().parse::<u64>().unwrap_or(0)`，非数字值静默归 0 → 钩子永不触发且无任何诊断信号 — `getprop("jq.dumpseq").trim().parse::<u64>().unwrap_or(0)` | P3 | 真问题 |
| D1-05 | `log.rs:125` 怀疑 128B 缓冲被长属性溢出 — 撤回：Android `PROP_VALUE_MAX=92`，:126 返回长度不会超过 buf，无溢出路径 | — | 撤回误报 |
| D1-06 | `log.rs:70` 每次 setprop 都 `File::create` 探针 — 归 ROUND_24 D1-05 / ROUND_34 D1-10 主域 | — | 跨域重复 |
| D1-07 | `log.rs:157-158` 重复 `#[cfg(target_os="android")]` — 归 ROUND_24 D1-03 主域 | — | 跨域重复 |
| D1-08 | `log.rs:65-66` CString 失败回退写 "invalid" — 归 ROUND_24 D1-04 主域 | — | 跨域重复 |
| D1-09 | `log.rs:85-100` FIRED 去重无桌面并发单测 — 归 ROUND_17 D1-N5 / ROUND_18 D1-07 主域 | — | 跨域重复 |
| D1-10 | `jni.rs:938-941` `jq.drain` 属性先写后兑现 — 归 ROUND_24 D10-02 主域（本轮不重复计） | — | 跨域重复 |

## D2 工具链门禁（4 真 / 1 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `rust_all.sh:157-164` — so 对账两端都可能取到空串的 md5（d41d8cd…）：`pm path` 失败→DH 空，本地 APK 缺失→LH 空，二者相等即报 PASS — `DH=$(adb exec-out unzip -p $P ... \| md5sum ...)` | P3 | 真问题 |
| D2-02 | `adversarial_audit_pipeline.sh:76-78` — `--verify` 只查「域/撤回/P0」三个锚点，不查候选行数（95–105）；仅有标题的 ROUND 文件也判格式 OK — `for anchor in "域" "撤回" "P0"` | P2 | 真问题 |
| D2-03 | `adversarial_audit_pipeline.sh:94` — `$(grep -cE … || echo 0)`：无匹配时 grep 已打印 "0" 且 rc=1，再 echo 0 → n 变成两行 "0\n0"，进度统计串值 — `n=$(grep -cE '^\| *[A-Z][0-9]+-[0-9]+ *\|' "$f" \|\| echo 0)` | P3 | 真问题 |
| D2-04 | `rust_all.sh:159` — `$P`（pm path 结果）未加引号，路径含空格/换行时 `unzip -p` 参数错切 → 设备 so 哈希假 FAIL — `unzip -p $P lib/arm64-v8a/libjunqi.so` | P3 | 真问题 |
| D2-05 | `adversarial_audit_pipeline.sh:104` 怀疑 `[ -f ] && verify || bad++` 在 verify 成功时也加 bad — 撤回：`&&` 成功则 `||` 不执行；仅缺文件或 verify 非 0 才递增 | — | 撤回误报 |
| D2-06 | `rust_all.sh:337-339` 钩子结果写 "fail" 也算 PASS — 归 ROUND_24 D2-01 主域 | — | 跨域重复 |
| D2-07 | `rust_all.sh:58-59` 只要求 ≥1 条 ok 行、不校验测试总数 — 归 ROUND_24 D2-02 主域 | — | 跨域重复 |
| D2-08 | `rust_all.sh:250-253` gametest 全和棋仍判 PASS — 归 ROUND_24 D2-03 主域 | — | 跨域重复 |
| D2-09 | `rust_all.sh:68` clippy 输出全丢弃 — 归 ROUND_03 D2-09 / ROUND_04 D2-03 主域 | — | 跨域重复 |
| D2-10 | `rust_all.sh:78` warning 统计口径（行首锚定/依赖噪声） — 归 ROUND_01 D2-06 主域 | — | 跨域重复 |

## D3 文档一致性（2 真 / 1 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `game_dev_pipeline.sh:181` — 报告阶段定义写 G5＝「MuMu 五判据（装/出屏/走子/退出/重进）」，但 `gate_G5:135-138` 另跑 E2E 三判据、`:355-406` 有真机无属性路线 → 报告宣称窄于实现 — `- G5 设备验收：MuMu 五判据（装/出屏/走子/退出/重进）` | P3 | 真问题 |
| D3-02 | `INDEX_FORWARD.md:57` — 记 `rust_all.sh(305, 一键全量)`，实算 420 行；ROUND_43 D3-03 只修 :9/:12-19/:28 规模表，工具清单行数段未同步 — `rust_all.sh(305, 一键全量)` | P3 | 真问题 |
| D3-03 | `MANIFEST.md:22` 怀疑 APK md5 与 INDEX 漂移 — 撤回：实算 `81808a84…` = MANIFEST:22 = INDEX:65，so `54c55747…` 两处亦一致（同 ROUND_43 D6-04 结论） | — | 撤回误报 |
| D3-04 | `INDEX_FORWARD.md:9,12-19,28` 逐文件/总量行数漂移 — 归 ROUND_32 D3-01 / ROUND_43 D3-03 主域 | — | 跨域重复 |
| D3-05 | `INDEX_FORWARD.md:52` 把 99 轮写成完成态 — 归 ROUND_32 D8-03 主域 | — | 跨域重复 |
| D3-06 | `SPEC_HUMAN_PLAY.md §9.4` 未同步 AI 催办/输入缓冲 — 归 ROUND_24 D3-03 主域 | — | 跨域重复 |
| D3-07 | `save.rs:3` 模块头「强制全 revealed=1」与实现相反 — 归 ROUND_24 D3-04 / FIX F-19 主域 | — | 跨域重复 |
| D3-08 | `SPEC_BUSINESS.md:68` EV_DEAD「同归」归属不一致 — 归 ROUND_24 D7-02 主域 | — | 跨域重复 |
| D3-09 | `jni.rs:9-11` 注释「动画先播完」与催办冲突 — 归 ROUND_24 D3-05 主域 | — | 跨域重复 |
| D3-10 | `INDEX_FORWARD.md:25` case 数 vs `#[test]` 函数数 — 归 ROUND_43 D3-06 主域（已撤回） | — | 跨域重复 |

## D4 渲染 GL（2 真 / 1 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `wgpu_thread.rs:262-264` vs `rust_all.sh:224,:322` — `gpu.rs:164` 可把 SURFACE_MODE 置 true，此时每帧写 `jq.wgpu_state3=surface_presented`，而设备判据只认 `rendering` → 走 surface 模式必判「出屏失败」 — `setprop("jq.wgpu_state3", "surface_presented");` | P2 | 真问题 |
| D4-02 | `log.rs:56` — `native_window_draw` 把目标 alpha 强制为 255，源 RGBA 的 alpha 被丢弃，半透明 UI 渐隐无法呈现 — `*bits.add(di + 3) = 255;` | P3 | 真问题 |
| D4-03 | `wgpu_thread.rs:281` 怀疑第 3 帧无条件写 rendering 覆盖失败诊断 — 撤回：ROUND_02 D1-13 已修，现按 `rc>=0/nwdraw_err` 分支写，:297-298 注释确认 | — | 撤回误报 |
| D4-04 | `wgpu_thread.rs:209,222` cached_size 首帧后不刷新 — 归 ROUND_24 D4-01 主域 | — | 跨域重复 |
| D4-05 | `render/gles.rs:21` button_hit 走朴素归一化 — 归 ROUND_24 D4-03 主域 | — | 跨域重复 |
| D4-06 | `wgpu_thread.rs:295` frame_panic 后 break 无重启 — 归 ROUND_02 D1-18 / FIX F-08 主域 | — | 跨域重复 |
| D4-07 | `render/gpu.rs:374` quads 空即返回 None — 归 ROUND_24 D4-06 主域 | — | 跨域重复 |
| D4-08 | `asset.rs` 空格选中框不画 — 归 ROUND_24 D4-04 主域 | — | 跨域重复 |
| D4-09 | `wgpu_thread.rs:300` 帧末固定 sleep — 归 ROUND_24 D4-07 主域 | — | 跨域重复 |
| D4-10 | `wgpu_thread.rs:121` attach 无 detach — 归 ROUND_24 D4-02 主域 | — | 跨域重复 |

## D5 事件规则（2 真 / 1 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `jni.rs:1201` — NewGame 屏 `_ => setprop("unknown_btn")` 通配兜底只记属性、无业务动作；ROUND_15 D1-N1 去掉 `unreachable!()` 只为防 FFI panic，异常索引仍被静默吞掉 — `_ => { crate::log::setprop("jq.ingame_act", "unknown_btn"); }` | P2 | 真问题 |
| D5-02 | `jni.rs:437-439` — cfgtest 探针改 `cfg[4]=0` 后立刻 `probe.cfg=saved`，再断言 `probe.cfg==st.cfg` 恒真，判据零鉴别力（注释 :430 自承弱点） — `probe.cfg = saved; writable && probe.cfg == st.cfg` | P3 | 真问题 |
| D5-03 | `jni.rs:416-421` 怀疑 mutualtest 同归 from/to_empty 判据误判 — 撤回：ROUND_24 D5-R1 决定性探针 `from_empty=true to_empty=false`，目标格非空，无误判 | — | 撤回误报 |
| D5-04 | `rules.rs:234-247` 大本营第二道门 — 归 ROUND_24 D5-01 主域（P1 已修） | — | 跨域重复 |
| D5-05 | `jni.rs:247-291` inv_check 跨动作快照 — 归 ROUND_24 D5-02 / FIX 主域 | — | 跨域重复 |
| D5-06 | `jni.rs:190-192` ai_force_due 抢跑动画 — 归 ROUND_24 D5-05 主域 | — | 跨域重复 |
| D5-07 | `jni.rs:947-953` pending 兑现条件 — 归 ROUND_24 D5-06 主域 | — | 跨域重复 |
| D5-08 | `gametest.rs:75` 60 局全和棋 — 归 ROUND_24 D5-03 主域 | — | 跨域重复 |
| D5-09 | `evt.rs:131-207` 73 名表自证 — 归 ROUND_01~03 D5-01 / FIX F-05 主域 | — | 跨域重复 |
| D5-10 | `jni.rs:1531-1536` OnBluetooth 空实现 — 归 ROUND_06 W-02 诚实边界（不计缺陷） | — | 跨域重复 |

## D6 交付物包管理（3 真 / 1 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `rebuild_rust_apk.sh:84` — STORE 后置校验只覆盖 `.so|.arsc`，不校验 PNG/WAV/DEX；AGENTS 重打包三件套要求这些也 STORE，压缩导致的装机失败漏检 — `grep -E '\.(so\|arsc)$' \| awk '$2!="Stored"'` | P3 | 真问题 |
| D6-02 | `rebuild_rust_apk.sh:97` — 验签判据 `grep -qE "Verified using v[0-9] scheme .*: true"` 任一 scheme 为 true 即过；若只有 v1 生效而 v2/v3 缺失仍报 PASS — `... v[0-9] ... : true` | P3 | 真问题 |
| D6-03 | `rebuild_rust_apk.sh:34-35` — JNI 符号门禁用 `-ge 14` 而非 `==14`，多导出/重复符号仍过；`rust_all.sh:79` 用 `=14`，两条打包链口径分叉 — `[ "$NSYM" -ge 14 ]` | P3 | 真问题 |
| D6-04 | `rebuild_rust_apk.sh:29` 怀疑 `grep\|head -5` SIGPIPE 使编译误 FAIL — 撤回：:30 取 `PIPESTATUS[0]` 为 cargo 真码，head 关管道不影响判定 | — | 撤回误报 |
| D6-05 | `rebuild_rust_apk.sh:107-108` 装机硬编码 10.0.182.152 — 归 ROUND_05~13 D6-01 主域 | — | 跨域重复 |
| D6-06 | `dist/MANIFEST.md:17` so 基准仍指 C 参考树 — 归 ROUND_24 D6-01 主域 | — | 跨域重复 |
| D6-07 | `rebuild_rust_apk.sh:74-76` 全量 spak_res 拷贝 — 归 ROUND_24 D6-02 主域 | — | 跨域重复 |
| D6-08 | `build_phases.sh:89-108` refs 清单注入口径分叉 — 归 ROUND_24 D6-03 主域 | — | 跨域重复 |
| D6-09 | `hash_baseline_consistency_check.py:66-80` 只核三处哈希 — 归 ROUND_24 D6-04 主域 | — | 跨域重复 |
| D6-10 | `MANIFEST.md:36` 验签口径 v1+v2 落后产物 v1+v2+v3 — 归 ROUND_15 D6-N1 主域 | — | 跨域重复 |

## D7 翻译忠实度（0 真 / 1 撤回 / 8 跨域重复 / 1 未开域）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `rust_all.sh:89-95` 怀疑注释含「逆向」字样＝仍有逆向依赖 — 撤回：纯说明删除动作与正向替代判据，G0 `game_dev_pipeline.sh:70` 挂 `forward_purity_check.py` 门禁，静态无逆向路径 | — | 撤回误报 |
| D7-02 | `save.rs:3` 模块头 vs `:123-125` — 归 ROUND_24 D7-03 / D3-04 主域 | — | 跨域重复 |
| D7-03 | `SPEC_HUMAN_PLAY.md:358-359` §13 追溯矩阵缺新测 — 归 ROUND_24 D7-01 主域 | — | 跨域重复 |
| D7-04 | `SPEC_BUSINESS.md:68` EV_DEAD 名级歧义 — 归 ROUND_24 D7-02 主域 | — | 跨域重复 |
| D7-05 | `gametest.rs:11-16` ai_step `_me` 未用 — 归 ROUND_24 D7-04 主域 | — | 跨域重复 |
| D7-06 | `jni.rs:5,1531` OnBluetooth 空实现口径 — 归 ROUND_06 W-02 主域 | — | 跨域重复 |
| D7-07 | `jni.rs:362` 注释「OnUpdate 每帧检查」但钩子由渲染线程驱动 — 归 ROUND_02 D3-08 主域 | — | 跨域重复 |
| D7-08 | `wgpu_thread.rs:216` run_test_hooks 改由渲染线程驱动 — 归 ROUND_02 D3-08 同源主域 | — | 跨域重复 |
| D7-09 | `SPEC_HUMAN_PLAY.md:209` 复盘强制 revealed=1 — 归 ROUND_24 D7-03 主域 | — | 跨域重复 |
| D7-10 | 本域本轮未找到新增可复现项 — 静态只读视角下忠实度判据已被 ROUND_01~24 覆盖，如实记少 | — | 未开域 |

## D8 git 卫生与规范（0 真 / 1 撤回 / 8 跨域重复 / 1 未开域）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `git status --short` 怀疑源码被并行会话改动 — 撤回：实读仅 `?? pipeline/*.md` 与两份指令文件，无任何 `M src/*.rs`，源码树未脏 | — | 撤回误报 |
| D8-02 | `ROUND_ANGLES.md:1` / `SUBAGENT_INSTRUCTIONS.md:1` 未跟踪、未入库 — 归 ROUND_32 D8-02 / ROUND_34 D8-02 主域 | — | 跨域重复 |
| D8-03 | `game_dev_pipeline.sh:149-158` G6 只验 BRIEF 不验 ROUND 产出 — 归 ROUND_34 D8-01 主域 | — | 跨域重复 |
| D8-04 | `.git/hooks/pre-commit:3` 只核三处哈希 — 归 ROUND_24 D8-01 主域 | — | 跨域重复 |
| D8-05 | `install_hooks.sh` 装在本地 `.git/hooks` 不入版本库 — 归 ROUND_24 D8-02 / FIX F-24 主域 | — | 跨域重复 |
| D8-06 | `INDEX_FORWARD.md:52` 99 轮完成态与工作树实况差 — 归 ROUND_32 D8-03 主域 | — | 跨域重复 |
| D8-07 | `adversarial_audit_pipeline.sh --verify` 缺轮 `bad++` 未接 G6 — 归 ROUND_34 D8-01 主域 | — | 跨域重复 |
| D8-08 | 并行子代理 ROUND_32/34/43/47 同时落盘，台账写入无协调 — 归 ROUND_34 D8-01 跨域登记 | — | 跨域重复 |
| D8-09 | `hash_baseline_consistency_check.py` 只覆盖三处基准 — 归 ROUND_24 D6-04 主域 | — | 跨域重复 |
| D8-10 | 本域本轮未找到新增可复现项 — 钩子/基准类已被 ROUND_24/32/34 覆盖，如实记少 | — | 未开域 |

## D9 正向业务对齐（0 真 / 1 撤回 / 9 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `jni.rs:1276-1282` 怀疑 ☰ btn6「软件信息」仍是假按钮 — 撤回：当前已有显式 `Some(6)` 分支弹原生 AlertDialog（ROUND_24 父会话核验 F-04 已修），通配仅余未绘制索引 | — | 撤回误报 |
| D9-02 | `jni.rs:1284` IngameMenu `Some(i)=>btn{i}` 通配兜底 — 归 ROUND_02~11 D9-09 主域 | — | 跨域重复 |
| D9-03 | `asset.rs:564-569` Stats 无可见数字、仅 setprop — 归 ROUND_20~23 D9-04 主域 | — | 跨域重复 |
| D9-04 | `jni.rs:1531` OnBluetooth 空实现 — 归 ROUND_06 W-02 诚实边界 | — | 跨域重复 |
| D9-05 | `ui.rs:191` newgame_confirm 零调用死代码 — 归 ROUND_24 D9-01 主域 | — | 跨域重复 |
| D9-06 | `ui.rs:272` open_ingame_menu 零调用死代码 — 归 ROUND_24 D9-02 主域 | — | 跨域重复 |
| D9-07 | `jni.rs:1275` 软件信息硬编码版本 1.6.8 — 归 ROUND_24 D9-03 主域 | — | 跨域重复 |
| D9-08 | `ui.rs:182` difficulty_select 重置 cfg — 归 ROUND_24 D9-04 主域 | — | 跨域重复 |
| D9-09 | `rules.rs:404` 暗棋选中双语义并存 — 归 ROUND_24 D9-05 主域 | — | 跨域重复 |
| D9-10 | FIX_QUEUE F-03 假按钮（已修） — 归 FIX_QUEUE 存档项，不计新增 | — | 跨域重复 |

## D10 真机与设备侧（8 真 / 0 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `rust_all.sh:188,:302,:319` — 每次重启只清 `jq.gpu_state`，从不清 `jq.wgpu_state3`/`jq.gpu_err`；若上轮残留 `rendering`，本轮渲染未出屏时 `:224/:322` 仍判 PASS（条件性假绿） — `setprop jq.gpu_state NONE; rm -f /data/local/tmp/jq_hook_*` | P2 | 真问题 |
| D10-02 | `jni.rs:397-426` — mutualtest 钩子直接改**生产** state（`st.mode=MODE_LAY`、cells 25/30 覆盖、`turn` 重置），跨进程去重仅靠 `jq.mutualtest_done` 属性且 :408 写在改 state 之前；真机拒写 jq.* 时新进程重放钩子污染真实对局 — `st.mode = crate::state::MODE_LAY;` / `setprop("jq.mutualtest_done", &mseq.to_string())` | P2 | 真问题 |
| D10-03 | `log.rs:89-120` — 文件钩子的跨进程去重完全依赖 `jq.<name>_res` 属性（:102-107）；真机 Android 17 拒写属性（rust_all.sh:165-167 自承）时 res 恒 NONE → 每进程重放钩子，而已有 `write_result`(:76) 未用于去重 — `if !res.is_empty() && res != "NONE" { ... return false; }` | P2 | 真问题 |
| D10-04 | `rust_all.sh:399-406` — tombstone 判据只比较 `ls -t … \| head -1` 文件名；当目录不可读或被 `grep -v pb` 全部过滤时前后均为空串，相等即报「PASS 无新 tombstone」，无空值守卫 — `if [ "$TOMB_BEFORE" = "$TOMB_AFTER" ]` | P2 | 真问题 |
| D10-05 | `real_device.sh:100-142` — realjudge 全程无汇总退出码：出屏 FAIL(:126)、图标 FAIL(:137)、崩溃 FAIL(:140) 只 `log` 后继续，:109 的 `return 1` 在非函数上下文失效 → case 末 `if` 返回 0，脚本对外永远 PASS — `[ $RC -eq 0 ] && log "PASS 出屏真实几何" \|\| log "FAIL 出屏异常"` | P2 | 真问题 |
| D10-06 | `real_device.sh:60` — `install -r "$APK" 2>&1 \| tail -3` 有 pipefail 但退出码从未消费，装包失败只打印文本，后续仍打 so md5、无 FAIL 标记 — `$A install -r "$APK" 2>&1 \| tail -3` | P3 | 真问题 |
| D10-07 | `e2e_touch_check.sh:48-50` — 明棋抓图仅打印路径供「人工核对」，无像素/色数判据；截图全黑时 :59 的 E2E 判定仍 PASS — `echo "截图: /tmp/e2e_mingqi.png（明棋棋子显示人工核对）"` | P3 | 真问题 |
| D10-08 | `e2e_touch_check.sh:44-46` — 切明棋后 `D=$(prop jq.difficulty)` 固定 `sleep 1.5` 单读一次，不走 :14-18 的 `waitp` 轮询；慢帧下属性未写入即假 FAIL（违反 CODE_STYLE §11） — `sleep 1.5` / `D=$(prop jq.difficulty)` | P3 | 真问题 |
| D10-09 | `rust_all.sh:296-298` 重开后棋盘可交互只读一次 getprop — 归 ROUND_03 D2-02 / ROUND_04 D10-02 主域 | — | 跨域重复 |
| D10-10 | `rust_all.sh:344-349` Fatal grep 三模式覆盖窄 — 归 ROUND_01~04 D10-04 主域 | — | 跨域重复 |

---

## 核验结论（对本轮主视角的逐条回答）

1. **残留属性会不会制造假 PASS？** —— 会，两类：① `rust_all.sh` 重启只清 `gpu_state`，`wgpu_state3=rendering` 跨轮残留（D10-01）；② tombstone 前后同为空串即判无崩溃（D10-04）。均为条件性，需真机复现，故未给 P0。
2. **钩子跨进程消费标记在真机可靠吗？** —— 不可靠。文件钩子的去重锚 `_res` 与状态污染钩子的 `*_done` 都依赖 `setprop` 成功；真机 Android 17 拒写 jq.* 时两套机制同时失效，且 `mutualtest` 会改生产棋盘（D10-02/03）。`write_result` 已存在但未接入去重。
3. **设备脚本的退出码反映真实失败吗？** —— 部分不反映：`real_device.sh` install 不消费 rc（D10-06）、realjudge 无汇总退出码（D10-05）。E2E 则把画面核对留给人眼（D10-07）。
4. **状态属性口径上下游一致吗？** —— 不一致：`wgpu_thread.rs` surface 模式写 `surface_presented`，设备门禁只认 `rendering`（D4-01）；`rust_all.sh` 两条打包链 JNI 符号判据 `-ge 14` 与 `=14` 分叉（D6-03）。
5. **去重纪律执行情况**：64 条跨域重复逐条标注主域轮号，9 条撤回写明撤回理由；D7/D8 各 1 行如实记未开域，不把误报硬标真问题。

## Top P0

本轮无 P0（静态只读审计，未连设备，无确凿数据丢失/崩溃级静态证据）。
优先级最高的可复现项为 P2 组：D10-01（残留属性假绿）、D10-02（钩子污染生产对局）、D10-03（去重机制真机失效）、D10-05（realjudge 恒 PASS）、D4-01（状态口径分叉）、D2-02（verify 不查候选数）、D5-01（按钮兜底吞动作）。

## 方法论沉淀

- **只读纪律**：全程 `read/grep/sed/wc/md5sum/unzip -p/git status`，未 `setprop`、未 `cargo build/test`、未连 adb，未改任何生产文件。
- **反向核验优先**：先查脚本上下游（写属性端 vs 读属性端、写退出码端 vs 消费端），再查源码；本轮 8 条真问题全部落在「写/读两端不对齐」。
- **去重诚实**：并行子代理正在写 ROUND_25+，已对 ROUND_01~24/32/34/43 与 FIX_QUEUE 逐条 grep；重复项标主域轮号，不重复计真问题。
- **工作树**：本子代理只写 `rev64/forward/audit/pipeline/ROUND_96.md`，未提交。

---

候选总数=100，真问题=25/撤回=9/跨域重复=64/未开域=2。
