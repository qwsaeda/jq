# 对抗审计台账 ROUND 30

> 生成：2026-11-25 ｜ 任务书：`BRIEF_30.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：审计起始时仅 `?? SUBAGENT_INSTRUCTIONS.md` / `?? ROUND_ANGLES.md`；审计期间并行子代理陆续写入多个 `ROUND_XX.md`（并发，非本轮写入）｜ 方法：静态逐行审计（未连设备、未 cargo build/test）
> 本轮主视角：**API/ABI 契约** —— JNI 14 符号 / smali native 声明 / 签名描述符 / 导出对齐（含 APK 内 so 实测 nm -D）

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | JNI 壳异常清理/raw 指针/导出别名 | 5 | 3 | 2 |
| D2 工具链门禁 | ABI 门禁计数/符号集/命名前缀 | 4 | 3 | 3 |
| D3 文档一致性 | ABI 声明 vs 实际/JNI 壳规模 | 5 | 3 | 2 |
| D4 渲染 GL | JNI↔渲染线程 ABI 依赖/GLES 桥 | 2 | 3 | 5 |
| D5 事件规则 | 事件码/名契约/空实现导出 | 4 | 2 | 4 |
| D6 交付物包管理 | APK↔so↔smali 哈希/构建树漂移 | 3 | 4 | 3 |
| D7 翻译忠实度 | C↔Rust JNI 签名/版本口径 | 3 | 4 | 3 |
| D8 git 卫生与规范 | 台账连续性/指令文件/钩子 | 3 | 3 | 4 |
| D9 正向业务对齐 | native 契约桩/屏态接线 | 2 | 4 | 4 |
| D10 真机与设备侧 | 诊断属性/钩子残留（只读） | 2 | 2 | 6 |
| **合计** | | **33** | **31** | **36** |

分级：**P0 = 0** / **P1 = 0** / **P2 = 1** / **P3 = 32**（本轮静态审计，无设备实测，P0/P1 为 0）。
未开域：**0**（10 域全开；D8/D10 多为往轮持续项与本轮只读核验，如实记少不硬凑）。

---

## D1 代码质量（5 真 / 3 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `jni.rs:11-19` — `gles.rs` 桥的 `call_static_method("android/opengl/GLES20",...)` 三处全无 `exception_check/clear`；GLES20 抛异常时 pending 异常跨 FFI 边界 → 下次 JNI 调用 abort（与同仓 canvas.rs:20/sfx.rs:73 的清理纪律不一致） | P3 | 真问题（模块死代码，影响有限） |
| D1-02 | `jni.rs:74-75` — `canvas.rs` `unlockCanvasAndPost` 失败 `map_err` 直接返回，未清挂起异常；持异常回渲染线程 → "No pending exception" 风险（入口 :20 与 lockCanvas :56 均清，唯独此处漏） | P3 | 真问题 |
| D1-03 | `jni.rs:52,55,128` — `G_VM`/`G_ACTIVITY`/`G_VIEW` 用 `AtomicUsize` 存 raw jobject/JavaVM 指针，跨 FFI 类型擦除；靠 64 位指针宽度与 `from_raw` 还原，ABI 脆弱（功能当前正确） | P3 | 真问题 |
| D1-04 | `jni.rs:1498-1500` vs `:784-786` — `OnGraphCreate_inner`/`OnResume_inner` 函数体完全相同（`with_lock(|_s,_u,_c|{})`），交付 so 中两个导出被 ICF 合并到同一地址 `0x38565c`（nm -D 实测）→ 符号表别名，调试/逐符号判据混淆 | P3 | 真问题（行为无差，诊断混淆） |
| D1-05 | `jni.rs:1531-1537` — `OnBluetooth_inner` 空实现保 14 符号契约，但 smali 声明为 `native OnBluetooth(Intent)V`；Java 侧若调用无任何行为，属"声明有、实现空"的契约桩 | P3 | 真问题（诚实边界已注，观察项） |
| D1-06 | `jni.rs:97-110` — `read_jstring_raw` 用 MUTF-8 (`GetStringUTFChars`) 配 `to_string_lossy`（标准 UTF-8）解码：NUL/代理对失真 | — | 跨域重复（ROUND_11 D1-N1，ASCII 事件名不可达，↔已审） |
| D1-07 | `jni.rs:1080-1083` — OnTouch `getAction/getX/getY` `.ok()` 吞 Err 无 `exception_check/clear`，:1081 早退必带 pending 异常出界 | — | 跨域重复（ROUND_08 D1-N2 / ROUND_14 D1-10，持续，归主域） |
| D1-08 | `jni.rs:119-124` — 疑 `JNI_OnLoad` 裸跨 FFI panic 会 abort 进程 | — | 撤回误报：实读 :118-124 有 `#[no_mangle]` + `jni_guard!(jint, ...)` 兜底，panic 返 0(JNI_ERR) 而非 abort |
| D1-09 | `jni.rs:681-687` — 疑 OnCreate `new_global_ref(activity)` 失败仍漏 exception_clear（ROUND_10 D1-N1 旧态） | — | 撤回误报：当前 :686 Err 分支已 `exception_check/clear`，修复生效 |
| D1-10 | `jni.rs:1638-1644` — 疑桌面构建缺 JNI 导出致 `cargo test` 链接失败 | — | 撤回误报：`#[cfg(not(target_os="android"))]` 不编 android_impl，cdylib 桌面无 JNI 依赖，纯逻辑测试正常 |

## D2 工具链门禁（4 真 / 3 撤回 / 3 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D2-01 | `rev64/tools/jni_export_align_check.py:20-22` — 唯一做"JNI 符号名逐一匹配"的门禁只覆盖 32 位翻译体（`ORIG=armeabi/libjunqi.so`、`TRANS=libjunqi_arm32_aligned.so`、`arm-linux-gnueabi-nm`），完全不覆盖 Rust 64 位 `com.qwsaeda` → Rust ABI 无精确名/签名门禁 | **P2** | 真问题（本轮最高杠杆 ABI 门禁缺口） |
| D2-02 | `rev64/tools/rust_all.sh:79` / `rebuild_rust_apk.sh:79` — 14 符号门禁只 `nm -D \| grep -cE 'Java_com_qwsaeda_App_'`，不校验 JNI_OnLoad；若 JNI_OnLoad 丢失，native 渲染线程 `vm_fail`（wgpu_thread.rs:117-119）无法出屏，门禁仍绿 | P3 | 真问题（新角度：遗漏第 15 个导出） |
| D2-03 | `rev64/tools/phase_jni_prefix_check.py:16-22` — `EXPECT` 仅列 phase0-3（dex/so 前缀 cnvcs），无 `phase_rs_rust`/qwsaeda 条目 → 交付的 Rust APK 不在 dex↔so 前缀机检范围 | P3 | 真问题 |
| D2-04 | `rev64/tools/rust_all.sh:79` — `[ "$S" = 14 ]` 按行数判；ICF 把两导出合并到同地址时 nm 仍报 14 名 → 无法检出符号别名（关联 D1-04） | P3 | 真问题 |
| D2-05 | `rev64/tools/rust_all.sh:74-80` — 14 符号判据只计数不校验精确名/签名（改名保前缀仍 PASS） | — | 跨域重复（ROUND_01 D2-04 ~ ROUND_16，持续，归主域） |
| D2-06 | `rev64/tools/game_dev_pipeline.sh:144-157` — G6 只验 BRIEF 生成，不验 ROUND 台账产出 | — | 跨域重复（ROUND_24 D2-07，归主域） |
| D2-07 | `rev64/tools/rust_all.sh:66-68` — 疑 clippy 门禁不阻断 | — | 撤回误报：实读 `cargo clippy ... -D warnings` 且查 `$?`，FAIL 置 fail=1 |
| D2-08 | `rev64/tools/rust_all.sh:75` — 疑编译失败仍用陈旧 so 假 PASS | — | 撤回误报：ROUND_12 D2-N1 已修，:75 `rm -f "$SO"` + :77 BUILD_RC + :80 `-f` 判据齐备 |
| D2-09 | `rev64/tools/rebuild_rust_apk.sh:83-84` — 疑签名前不校验 STORE | — | 撤回误报：当前 :83 `BAD_STORE` 后置校验（`.so/.arsc` compress=0）在位（ROUND_05 D6-01 旧态已修） |
| D2-10 | `rev64/tools/rust_all.sh:74` — 14 符号弱判据在 `rebuild_rust_apk.sh:79` 有同源副本 | — | 跨域重复（同 D2-05，归 D2 主域，不重复计） |

## D3 文档一致性（5 真 / 3 撤回 / 2 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D3-01 | `INDEX_FORWARD.md:12` — 记 `jni.rs 1008 行`，实读当前 `jni.rs:1-1646`（1646 行）；JNI 壳规模基准漂移近 64% | P3 | 真问题 |
| D3-02 | `jni.rs:1` vs `:117` — 文件头称"14 个 `Java_com_qwsaeda_App_*` 导出"，正文又称 JNI_OnLoad 为"第 15 个 extern \"C\" 导出"；14/15 口径同文件并存易误读 | P3 | 真问题 |
| D3-03 | `jni.rs:5-6` — 注释称"OnBluetooth 空实现；其余 13 个内部调纯逻辑层"，但 `OnResult_inner`(:1520)、`OnGraphCreate_inner`(:1498)、`OnResume_inner`(:784) 同为 no-op，"13 个调逻辑层"不实 | P3 | 真问题 |
| D3-04 | `SPEC_HUMAN_PLAY.md:10-332` — 13 章业务规格无 JNI/smali/ABI 契约章节（全文 grep 无 `JNI\|smali\|导出\|ABI`），14 符号绑定口径不在 Rust 开发基准内 | P3 | 真问题（规格盲区） |
| D3-05 | `lib.rs:6-12` — 模块头仍写"渲染(wgpu)/JNI 壳 后续阶段再接"，而 `pub mod jni;`/`pub mod render;` 已在 :15/:16 声明并实装 | P3 | 真问题（陈旧注释） |
| D3-06 | `INDEX_FORWARD.md:28` — 记"8,092 行 / 135 测试" | — | 跨域重复（ROUND_24 D3-01，归主域） |
| D3-07 | `MANIFEST.md:22-23` — 疑 APK/so md5 与实测漂移 | — | 撤回误报：实算 `phase_rs_rust.apk`=81808a84、APK 内 so=54c55747，与 MANIFEST/INDEX:65 三处完全一致 |
| D3-08 | `jni.rs:1-6` — 疑导出数与 C 参考不一致 | — | 撤回误报：C `jni_bridge.c` 14 个 `Java_com_qwsaeda_App_*` 与 Rust 14 个逐名一致（本轮 grep 实核） |
| D3-09 | `CODE_STYLE.md:18,26` — 疑缺 JNI/链接安全规范 | — | 撤回误报：§3 JNI 反射 + §4 链接安全均在位 |
| D3-10 | `AGENTS.md` 包名规范（`com.qwsaeda` 正向）vs `MANIFEST.md:29-32` 四阶段 cnvcs 口径 | — | 跨域重复（MANIFEST 已自注"起点口径"，归 D7 主域） |

## D4 渲染 GL（2 真 / 3 撤回 / 5 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D4-01 | `wgpu_thread.rs:117-124` — 渲染线程 `JavaVM::from_raw(vm_addr)` 的 `vm_addr` 来自 `JNI_OnLoad` 存的 `G_VM`；这是一条隐式 ABI 依赖链（JNI_OnLoad → G_VM → start → attach），但构建门禁（D2-02）不校验 JNI_OnLoad | P3 | 真问题（ABI 依赖链无门禁） |
| D4-02 | `gles.rs:11-27` — GLES20 桥 3 个 `call_static_method` 无异常清理（同 D1-01，渲染域视角） | — | 跨域重复（归 D1-01 主域） |
| D4-03 | `canvas.rs:74-75` — unlock 异常未清（同 D1-02） | — | 跨域重复（归 D1-02 主域） |
| D4-04 | `wgpu_thread.rs:121` — `attach_current_thread()` 无配对 detach | — | 跨域重复（ROUND_24 D4-02） |
| D4-05 | `wgpu_thread.rs:209` — `cached_size` 首帧后不刷新 | — | 跨域重复（ROUND_24 D4-01） |
| D4-06 | `render/gles.rs:21-30` — `button_hit` 朴素归一化不走 ViewTransform | — | 跨域重复（ROUND_24 D4-03） |
| D4-07 | `render/gpu.rs:374` — `quads.is_empty()` 直接返回 None | — | 跨域重复（ROUND_24 D4-06） |
| D4-08 | `canvas.rs:20-22` — 疑 lockCanvas 失败留 pending 异常 | — | 撤回误报：实读 :20 入口先 clear、:56 失败再 clear，配对完整 |
| D4-09 | `gles.rs:34-36` — 疑桌面 fallback 调 JNI panic | — | 撤回误报：`#[cfg(not(target_os="android"))]` 返回 `Err("desktop")`，不触 JNI |
| D4-10 | `jni.rs:1511-1516` — 疑 OnGraphChange 尺寸真值未落地 | — | 撤回误报：:1513 `G_RENDER_WH.store(pack_wh(w,h))` + :1514 `setprop jq.graph_size`，尺寸真值入口成立 |

## D5 事件规则（4 真 / 2 撤回 / 4 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D5-01 | `evt.rs:16-24` — `EV_NAME[0]="Junqi.Move"` 与 `EV_NAME[5]="Junqi.Move"` 同名不同码；名级事件分发无法区分 Move(0)/Mine(5)，音效/统计按名映射时语义折叠 | P3 | 真问题（名级歧义，C 同源设计） |
| D5-02 | `evt.rs:27-29` — `ev_name(ev)` 直接 `EV_NAME[ev.as_u8() as usize]` 无边界断言；`from_u8`(:46) 有守卫但直接构造的 Ev 越界会 panic | P3 | 真问题（防御性缺口） |
| D5-03 | `state.rs:18` — `RANK_TOP = Rank(12)` 与 `:17 RANK_FLAG = Rank(12)` 同值；司令/军旗 rank 别名，比较逻辑无法仅凭 rank 区分 | P3 | 真问题（语义别名） |
| D5-04 | `jni.rs:1520-1528` — `OnResult_inner` 空实现（`with_lock` no-op），但 smali 声明 `native OnResult(IIIntent)V`；_activity result 通路契约存在但无行为 | P3 | 真问题（契约桩，观察项） |
| D5-05 | `jni.rs:1572-1578` — `OnEvent` 接 `name`/`value` 两个 jstring，但 `read_jstring_raw` 只读 name，`_value` 全程未消费（签名保留、值语义缺失） | P3 | 真问题 |
| D5-06 | `rules.rs:234` — `mines_cleared[me as usize]` 无 `#[repr(u8)]` 隐式 ABI 假设 | — | 跨域重复（ROUND_01-06 D5-02，归主域） |
| D5-07 | `gametest.rs:75-106` — 双 AI 60 局全和棋、胜/困毙分支零覆盖 | — | 跨域重复（ROUND_24 D5-03） |
| D5-08 | `rules.rs:404-416` — `can_select_for_touch` 暗棋语义并存 | — | 跨域重复（ROUND_24 D9-05） |
| D5-09 | `evt.rs:32-54` — 疑 Ev 码 0-6 与 C `EV_*` 漂移 | — | 撤回误报：C 侧 EV_MOVE..EV_FLIP 序 0-6 与 Rust `as_u8` 逐项一致，本轮实核 |
| D5-10 | `jni.rs:1536` — 疑 OnBluetooth 空实现属"功能未实现"应记 P1 | — | 撤回误报：SPEC 范围明确砍蓝牙，空实现为保 14 符号契约的诚实边界（ROUND_06 W-02 已定级 P3） |

## D6 交付物包管理（3 真 / 4 撤回 / 3 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D6-01 | `rebuild_rust_apk.sh:10` — `DECRS=$WORK/dec_rs`（`/tmp/opencode/jq_apk/dec_rs`）为构建树，但 `/tmp/opencode/jq_apk/rs_a64/dec_rs` 存在**另一份** `com/qwsaeda/App.smali`（md5 `b55f2a1e` vs 规范树 `6acc587e`，含 btHost/btClient 而规范树无）→ 双构建树漂移，误用旧树会打包出不同 dex | P3 | 真问题 |
| D6-02 | `rebuild_rust_apk.sh:79` — 交付 APK 的 so 只在打包脚本里用 count-only 门禁；无 dex native 声明↔so 导出逐名/逐签名的交付前校验（D2-01 的下游后果） | P3 | 真问题 |
| D6-03 | `MANIFEST.md:25` — 设备对账基准写"以 APK 内 so 为基准"，但 APK 内 so 与 `target/.../libjunqi_rs.so` 本轮实算同 md5（54c55747），基准口径依赖并发时序稳定 | P3 | 真问题（口径脆弱） |
| D6-04 | `MANIFEST.md:22` — 疑 APK md5 漂移 | — | 撤回误报：实算 81808a841b45fc56… 与清单一致 |
| D6-05 | `MANIFEST.md:23` — 疑 so md5 漂移 | — | 撤回误报：APK 内 so 与 target so 均 54c55747…，与清单一致 |
| D6-06 | `INDEX_FORWARD.md:65` — 疑 APK "27MB" 与实测 28,349,047B 矛盾 | — | 撤回误报：28.3MB≈27MiB，口径可解释，非缺陷 |
| D6-07 | `rebuild_rust_apk.sh:83-84` — 疑压缩 .so 装机失败未前置校验 | — | 撤回误报：BAD_STORE 后置校验在位 |
| D6-08 | `MANIFEST.md:17` — "64 位 so"基准指向 C 参考树 | — | 跨域重复（ROUND_24 D6-01，归主域） |
| D6-09 | `rebuild_rust_apk.sh:114-116` — 设备 IP 硬编码 `10.0.182.152:5555` | — | 跨域重复（ROUND_13 D6-01，归主域） |
| D6-10 | `phase_jni_prefix_check.py:12-18` — 交付 ABI 前缀机检缺 Rust APK（同 D2-03） | — | 跨域重复（归 D2 主域） |

## D7 翻译忠实度（3 真 / 4 撤回 / 3 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D7-01 | `Cargo.toml:3` — crate `version = "1.0.0"`，而设备侧版本文案硬编码 `jni.rs:1281 "版本 1.6.8"`、APK versionName 亦 1.6.8；三层版本号无单一真值源 | P3 | 真问题 |
| D7-02 | `jni.rs:681-687,746-748` — C `jni_bridge.c` 旧版 NewGlobalRef 从不 DeleteGlobalRef，Rust 改为 OnDestroy 删除 G_VIEW/G_ACTIVITY；生命周期语义刻意偏离 C（更正确但属行为分叉，未入分叉台账） | P3 | 真问题（未登记的分叉） |
| D7-03 | `jni.rs:97-110` — MUTF-8→to_string_lossy 与 C `GetStringUTFChars` 直接当 char* 相比，Rust 多了有损转换层；非 ASCII 场景行为与 C 不同 | P3 | 真问题（ASCII 内可达域一致） |
| D7-04 | `jni.rs:3` — 声称"对齐 C 14 个导出" | — | 撤回误报：C `jni_bridge.c:1678/2879/2898/3070/3102/3314/3864/3885/3903/4057/10646/10660/10678/10689` 与 Rust 14 个逐名一致，本轮实核 |
| D7-05 | `state.rs:226-227` — DRAW 70/1000 与 C 常量 | — | 撤回误报：数值同源，未见漂移 |
| D7-06 | `save.rs:476` — `SAVE_MAGIC="JQRS1"` 与 C 存档魔数 | — | 撤回误报：JQRS1 为 Rust 正向新契约，非翻译体，无漂移 |
| D7-07 | `rprobe.rs:1-...` — 34 case 规则探针覆盖 | — | 撤回误报：探针在位，本轮只读核验无新缺口 |
| D7-08 | `rules.rs:234` — Side 无 repr（同 D5-06） | — | 跨域重复（归 D5 主域） |
| D7-09 | `jni.rs:1281` — 版本 1.6.8 硬编码（同 D7-01） | — | 跨域重复（归 D7 主域，不重复计） |
| D7-10 | `jni.rs:116-124` — JNI_OnLoad 返回 JNI_VERSION_1_6 vs C | — | 跨域重复（与 C 一致，无分叉；归 D3 主域） |

## D8 git 卫生与规范（3 真 / 3 撤回 / 4 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D8-01 | `rev64/forward/audit/pipeline/SUBAGENT_INSTRUCTIONS.md:1` — 本轮审计指令文件与 `ROUND_ANGLES.md` 处于 `?? 未跟踪` 状态（git status 实读），未入库 → 审计纪律/视角轮换表随本地工作树漂移，他人 clone 后不可复现 | P3 | 真问题 |
| D8-02 | `rev64/forward/audit/pipeline/ROUND_24.md:1` — 审计起始时台账最新为 ROUND_24，`BRIEF_30.md:1` 已生成到 30，`ROUND_25~29.md` 全缺；审计期间并行子代理补写 25~28、29 仍缺，本轮跨号直写 ROUND_30 → 多子代理并发下轮号认领/台账链一致性无协调门禁 | P3 | 真问题（在途观察，标注时效性） |
| D8-03 | `.git/hooks/pre-commit:1` — 钩子装在本地 `.git/hooks`（不入版本库） | — | 跨域重复（ROUND_24 D8-02，归主域） |
| D8-04 | `rev64/tools/hash_baseline_consistency_check.py:66-80` — 只校验三处哈希，不校验 INDEX 行数/测试数 | — | 跨域重复（ROUND_24 D8-01） |
| D8-05 | `dist/phase_rs_rust.apk` 二进制未跟踪（.gitignore `*.apk`）但 MANIFEST:22 记 md5 | — | 撤回误报：二进制不入库 + 哈希清单为既定规范（AGENTS .gitignore），非缺陷 |
| D8-06 | `git rev-parse HEAD`=`db145cfc` vs ROUND_24 基准 `3d2c5920` | — | 撤回误报：流水线持续提交导致 HEAD 前进属预期，非漂移缺陷 |
| D8-07 | `rev64/tools/__pycache__/*.pyc` 疑入库 | — | 撤回误报：`git ls-files \| grep -c '\.pyc$'` = 0，未跟踪 |
| D8-08 | `rev64/forward/audit/pipeline/BRIEF_30.md:1` 与 `ROUND_30.md` 轮号一致 | — | 跨域重复（本轮写入自检，归 D8 主域） |
| D8-09 | `AGENTS.md` 顶层红线与脚本 | — | 跨域重复（往轮多域覆盖，归主域） |
| D8-10 | `rev64/tools/adversarial_audit_pipeline.sh` 编排 99 轮 | — | 跨域重复（ROUND_24 已审编排，归主域） |

## D9 正向业务对齐（2 真 / 4 撤回 / 4 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D9-01 | `jni.rs:1536` — `OnBluetooth_inner` 空实现但 smali 声明 native，属"可达无行为"契约桩；与人机对战"砍蓝牙"范围一致但 Java 调用点无守卫（若 smali 触发则静默 no-op） | P3 | 真问题 |
| D9-02 | `jni.rs:1097` — `match screen` 按 `ui::Screen` 分发触摸，但 `OnGraphCreate`/`OnResult`/`OnBluetooth` 三个 native 契约无对应屏态接线（纯桩）；契约完整性与业务接线不齐 | P3 | 真问题 |
| D9-03 | `jni.rs:1281` — 版本文案硬编码 1.6.8 | — | 跨域重复（ROUND_24 D9-03，归 D7-01 主域） |
| D9-04 | `ui.rs:170-186` — `difficulty_select` 无条件重置 cfg | — | 跨域重复（ROUND_24 D9-04） |
| D9-05 | `ui.rs:267-269` — `restart` 死代码 | — | 跨域重复（ROUND_24 D9-01） |
| D9-06 | `jni.rs:946-953` — `ai_force_due` 与动画窗口冲突 | — | 跨域重复（ROUND_24 D3-05/D5-05） |
| D9-07 | `jni.rs:1113-1131` — 疑联网/联机/四国/房子为"画了点不动"假按钮 | — | 撤回误报：实读 :1122-1131 弹【诚实边界】对话框，已消除假按钮（ROUND_06 D9-01 修后） |
| D9-08 | `jni.rs:688-732` — 疑 native OnCreate 不返回 GLView 致渲染线程不启动 | — | 撤回误报：实读 `new_object("com/qwsaeda/GLView",...)` + `setContentView` + `start()`，出屏链完整 |
| D9-09 | `jni.rs:86-91` — 疑 `jq_show_dialog` 的 `find_class("com/qwsaeda/App")` 找不到方法会崩 | — | 撤回误报：`showInfo(String,String)V` 在 dec_rs/App.smali:174 存在，且全路径 check/clear |
| D9-10 | `jni.rs:5-6` — 疑范围声明"砍蓝牙"但导出保留致契约矛盾 | — | 撤回误报：保留导出空实现是保 14 符号的既定折中（ROUND_06 W-02） |

## D10 真机与设备侧（2 真 / 2 撤回 / 6 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D10-01 | `jni.rs:34,38,43,47` — `jni_guard!` panic 时写 `jq.jni_panic=<类型>` 属性作诊断，但该诊断属性未写入任何 SPEC/验收 SOP（grep docs 无 `jni_panic`），设备侧出现时无判据解释其含义 | P3 | 真问题 |
| D10-02 | `jni.rs:1514` — `setprop("jq.graph_size",...)` 依赖 GLView.onSurfaceChanged→OnGraphChange 回调；文档（MANIFEST:26 / WGPU_RENDER_DESIGN）仍记 `jq.graph_size=NONE` 为"已知 smali 回调断裂"，诊断属性语义二义 | P3 | 真问题 |
| D10-03 | `rust_all.sh:358` — 真机路线清触发文件但不清 `jq.<name>_res` | — | 跨域重复（ROUND_24 D10-01） |
| D10-04 | `e2e_touch_check.sh:26` — 启动固定 `sleep 4` | — | 跨域重复（ROUND_24 D2-08） |
| D10-05 | `e2e_touch_check.sh:12` — `prop()` 无 adb_ensure | — | 跨域重复（ROUND_24 D10-03） |
| D10-06 | `e2e_touch_check.sh:32` — tap 坐标分辨率特化 | — | 跨域重复（ROUND_24 D10-04） |
| D10-07 | `rust_all.sh:173-176` — `wait_prop` 固定 15×1s | — | 跨域重复（ROUND_24 D10-05） |
| D10-08 | `rust_all.sh:326-333` — "无 Fatal"只 grep 三模式 | — | 跨域重复（ROUND_01-16 D10-04） |
| D10-09 | `log.rs:70` — `setprop` 每次写文件探针（渲染循环 I/O） | — | 跨域重复（ROUND_24 D1-05） |
| D10-10 | `MANIFEST.md:39-45` — 疑设备不可达无法验收 | — | 撤回误报：本轮按指令不连设备；MANIFEST 记 152 五判据 PASS 属既有实证，不外推当前态 |

---

## 核验结论（对本轮主视角 API/ABI 契约的逐条回答）

1. **JNI 14 导出 ↔ smali 14 native 声明是否逐名/逐签名对齐？** —— 是（正面核验，不计真问题）。Rust `jni.rs:1540-1634` 14 个 `Java_com_qwsaeda_App_*` 与 `dec_rs/.../App.smali:61-101` 14 个 `public static native` 逐一对应；交付 APK 内 so `nm -D` 实得 14 个 `Java_com_qwsaeda_App_*`（另 `JNI_OnLoad`）。签名描述符全部匹配（OnCreate→GLView、OnKey/OnTouch→Z、OnEvent→(String,String)V、OnResult→(IIIntent)V 等）。
2. **是否有精确 ABI 门禁？** —— 没有。唯一逐名匹配工具 `jni_export_align_check.py:20-22` 只覆盖 32 位翻译体；Rust 侧 `rust_all.sh:79`/`rebuild_rust_apk.sh:79` 只数前缀行数，且不含 JNI_OnLoad（D2-01 P2 / D2-02 P3）。
3. **JNI 异常清理纪律是否一致？** —— 不一致。`canvas.rs`/`sfx.rs`/OnCreate 全链路清理完整（撤回多项怀疑），但 `gles.rs:11-27`（死代码）与 `canvas.rs:74-75` 有清理缺口；OnTouch getter 缺口为往轮持续项（D1-01/02、D1-07）。
4. **交付哈希/版本是否漂移？** —— APK md5（81808a84）、so md5（54c55747）、C/Rust JNI 导出名全部实算一致（撤回 4 项怀疑）；但 crate version 1.0.0 vs APK 1.6.8 无单一真值源（D7-01）。
5. **是否有符号别名？** —— 有。`OnGraphCreate` 与 `OnResume` 因函数体相同被 ICF 合并到同一地址 `0x38565c`（D1-04）；行为均为 no-op，无功能影响，但 nm 逐符号判据与调试会混淆。
6. **构建树是否单一？** —— 否。`/tmp/opencode/jq_apk/dec_rs`（规范，含 showInfo、无 BT 实装）与 `rs_a64/dec_rs`（含 btHost/btClient）并存且 md5 不同（D6-01）；脚本用前者，误用后者会产出不同 dex。
7. **台账连续性** —— ROUND_25~29 缺失、本轮跨号写 ROUND_30，审计指令文件未入库（D8-01/02）。

## Top P0

本轮无 P0（纯静态审计，未连设备、无精确实测数据丢失/崩溃证据）。

最高杠杆（P2）：**D2-01** —— 为 Rust 64 位 `com.qwsaeda` 补一条"JNI 导出符号集合 + 签名描述符 + smali native 声明"逐名机检门禁（仿 `jni_export_align_check.py` 但面向 arm64/qwsaeda），并纳入 G4 打包前判据；同时把 `JNI_OnLoad` 列入必需导出（关联 D2-02/D4-01）。

次优先：D1-01/02（JNI 异常清理一致性）、D6-01（双构建树漂移）、D7-01（版本号单一真值源）。

## 方法论沉淀

- **ABI 实测优先**：不只读源码，直接 `unzip -p dist/phase_rs_rust.apk lib/arm64-v8a/libjunqi.so | nm -D` 实得 14 导出 + JNI_OnLoad，并发现两导出 ICF 同址（D1-04）；`llvm-objdump` 反汇编确认非误读。
- **交叉对账**：Rust 14 导出 ↔ smali 14 native（dec_rs 规范树）↔ C `jni_bridge.c` 14 导出三源逐名核对，全部一致 → 4 项"漂移"怀疑如实撤回。
- **哈希实算**：APK/so md5 三处（实算/MANIFEST/INDEX）完全一致 → 撤回 D3-07/D6-04/05/06。
- **纪律**：100 候选按"有 file:line 才计数"执行；真问题 33 / 撤回 31 / 跨域重复 36；往轮已记项（14 计数门禁、OnTouch getter、cached_size、版本硬编码等）一律标跨域重复归主域，不重复计真问题；撤回项写清"为何撤回"（多为实读发现修复已生效或本就正确）。
- **工作树**：本轮仅写 `ROUND_30.md`，未改其它文件、未 commit、未 cargo build/test、未连设备。

---

候选总数=100，真问题=33/撤回=31/跨域重复=36/未开域=0。
