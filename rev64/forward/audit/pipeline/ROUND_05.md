# 对抗审计 ROUND 05 — 正向 Rust 源码 / 正向工具 / 正向文档

> 审计对象：`rev64/forward/src_rs_rust/`（com.qwsaeda.junqirs）+ `rev64/tools/` 正向工具 + `rev64/forward/docs_rs/` 文档。C 源码 `src_rs/` 与逆向资料仅作事实源参照。独立视角，不偏向开发方。
> 纪律：AUDIT_CHECKLIST.md E（不硬凑 / 可复现定位 / 撤回计入 / 跨域重复归主域 / P0 只给精确实测 / FIX_QUEUE 与已修项不重复计真问题）。
> 日期：2026-11-23。方法：**打开当前文件核实行号** + 全量通读本轮重点域（evt.rs/sfx.rs/ui.rs/jni.rs 事件音效与 UI 状态机、rebuild_rust_apk.sh/patch_rust_app_guards.sh/rust_all.sh 构建判据）+ C 事实源逐项对照（evt55_sfx.c / audio.c / jni_bridge.c）+ grep 消费点实证；**未做设备实测**。
> 并发声明：审计起止 `git status` 均干净（HEAD `bf6c0320`），无并行修改，**无 W 类中间态条目**。
> 本轮重点（任务书）：事件/音效链正确性（evt 7 码→名→sfx、sfx 14 WAV、jni play_sfx_with_env 调用点）、UI 状态机完整性（Screen 迁移、begin_popup/cancel_popup 回滚、vs_ai/mode/cfg 一致性）、构建/打包链（rebuild_rust_apk.sh / patch_rust_app_guards.sh 幂等性、STORE/签名/对账）、测试判据自身（rust_all.sh 剩余弱判据）。

---

## 一、域划分表

| 域 | 覆盖对象 | 列出候选 | 真问题(NEW) | 真问题(持续↔前轮) | 跨域重复 | ↔FIX_QUEUE/已修(不计) | 撤回·观察(不计) | 正面核验(不计) | 未开域 |
|---|---|---|---|---|---|---|---|---|---|
| D1 代码质量 | evt.rs/sfx.rs/ui.rs/jni.rs 全 .rs / 死代码 | 13 | 4 | 6 | 1 | 2 | 0 | 0 | 否 |
| D2 工具链门禁 | rebuild_rust_apk.sh / patch_rust_app_guards.sh / rust_all.sh | 14 | 6 | 6 | 1 | 1 | 0 | 0 | 否 |
| D3 文档一致性 | 代码自述 / 注释 / docs_rs | 10 | 2 | 7 | 1 | 0 | 0 | 0 | 否 |
| D4 渲染 GL | asset.rs / gpu.rs / coord.rs / wgpu_thread.rs | 11 | 0 | 8 | 1 | 2 | 0 | 0 | 否 |
| D5 事件规则/音效 | evt.rs / sfx.rs / jni.rs 事件音效链 | 12 | 3 | 5 | 2 | 1 | 1 | 0 | 否 |
| D6 交付物包管理 | 打包脚本 / so 对账 / 路径 / 产物 | 10 | 2 | 5 | 2 | 0 | 1 | 0 | 否 |
| D7 翻译忠实度 | 正向 vs C evt55_sfx/audio/rules 语义 | 8 | 0 | 5 | 2 | 0 | 0 | 1 | 否 |
| D8 git 卫生 | 状态 / 提交 / 台账 | 4 | 0 | 3 | 1 | 0 | 0 | 0 | 否（候选偏少如实标注）|
| D9 正向业务对齐 | ui.rs/jni.rs 屏态×触摸×绘制交叉 | 15 | 3 | 8 | 1 | 3 | 0 | 0 | 否 |
| D10 真机与设备侧 | 属性判据 / 设备 IP / 崩溃签名 | 10 | 1 | 6 | 1 | 2 | 0 | 0 | 否 |
| **合计** | | **107** | **21** | **59** | **13** | **11** | **2** | **1** | **0** |

> **四类计数口径**：**真问题 80**（NEW 21 + 持续↔前轮 59，每条 file:line + ≤60 字证据；P1+ 标"待人工核定"，静态审计无设备实测不造 P0）/ **跨域重复 13**（归主域标注，不重复计入真问题）/ **↔FIX_QUEUE 与已修 11**（F-01~F-10 + 前 4 轮即时修，不重复计真问题）/ **撤回·观察 7**（表内 2 条 + 单列 5 条，不计入真问题）/ **正面核验 1**（D7-08，不计）/ **未开域 0**。
> 目标 100 候选，实列 107；D8 偏少如实标注；2 条表内撤回 + 1 条正面核验均如实标注未凑数。

---

## 二、逐域候选清单

### D1 代码质量（13 条：4 NEW + 6 持续 + 1 重复 + 2 ↔FIX_QUEUE/已修）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D1-01 | NEW | P2 | `src/sfx.rs:80-81` — `setVolume` JNI 调用返回值全丢弃且**无 exception_clear**；若抛异常，pending 异常带入 :82 `start()` → JNI abort 风险（任务书点名"异常清理"）。`let _ = env.call_method(&mp,"setVolume","(FF)V",...)` |
| D1-02 | NEW | P2 | `src/sfx.rs:59` + `jni.rs:926-927` — WAV 落地**固定路径**按名复用；玩家+AI 连续两次 `play_sfx_with_env`（同名 "move"）第二次 `std::fs::write` 截断文件，首个 MediaPlayer 可能仍在读。`.../cache/jq_sfx_{name}.wav` |
| D1-03 | NEW | P2 | `src/jni.rs:397-401` + `src/ui.rs:79-81` — 音效开关/音量**无持久化**：OnPause 只存 State，Ui::new 复位 sound_on=true/volume=70；进程重启后用户静音/音量丢失（C 版有 sfx_sound_load/save）。`serialize_state(st)` 无 Ui 字段 |
| D1-04 | NEW | P3 | `src/ui.rs:217-221` — `open_ingame_menu()` 定义但**零调用**；jni.rs:848 直接写 `u.screen=IngameMenu`。死函数。 |
| D1-05 | 持续 | P2 | `src/jni.rs:524-528,537` — ×1.25 造 900 系再 ×0.8 还原的数学 no-op（↔ROUND_01-04 D1-01）。`let x=bx720*1.25; ... (x*0.8,y*0.8)` |
| D1-06 | 持续 | P2 | `src/state.rs:164` — `pieces_left` 自承"无增量递减"，开局 [25,25] 后不更新（↔ROUND_01-04 D1-04）。`无增量递减——对齐 C 已删 refresh 口径` |
| D1-07 | 持续 | P2 | `src/ai.rs:10-18` vs `state.rs:144` — 两套 rank 归一化（rank_norm vs rank_of），脏蓝 rank 处理不同（↔ROUND_01-04 D1-05）。`v - 0x0c` |
| D1-08 | 持续 | P3 | `src/log.rs:70` — setprop 每次 `File::create` 覆盖写，渲染线程每帧磁盘 I/O（↔ROUND_03 D1-16）。 |
| D1-09 | 持续 | P3 | `src/log.rs:127-128` — 连续两行重复 `#[cfg(target_os="android")]`（↔ROUND_01-04 D1-09）。 |
| D1-10 | 持续 | P3 | `src/log.rs:121-123` — `window_release` 定义/re-export 零调用，ANativeWindow 强引用跨 Activity 泄漏（↔ROUND_02 D1-12）。 |
| D1-11 | D1→D5 | 重复 | 归主域 D5-01（setVolume 异常清理，本域不再计）。 |
| D1-12 | ↔F-05 | — | `src/evt.rs:241-254` + `sfx.rs:38-43` — win/lose/draw/start/select/over WAV 内嵌但生产链仅 `sfx_for_code` 7 码 → 终局音永不播（F-05 事件表自证的下游后果，不重复计）。 |
| D1-13 | ↔已修 | — | `src/log.rs` — get_raw/native_window_draw 修复链本轮无新缺陷（↔ROUND_01 验收），不重复计。 |

### D2 工具链门禁（14 条：6 NEW + 6 持续 + 1 重复 + 1 ↔已修）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D2-01 | NEW | **P1** | `tools/rebuild_rust_apk.sh:48` + `patch_rust_app_guards.sh:14,45,120` — Java 防御补丁脚本用 `set -u`（无 -e），Python `assert`/`SystemExit` 失败时 shell 继续、rebuild 不查 rc → **补丁静默失效仍报成功**（surfaceDestroyed P0 守卫丢失）。`bash ...patch_rust_app_guards.sh "$DECRS"` 无 `\|\| exit 1` |
| D2-02 | NEW | P2 | `tools/rebuild_rust_apk.sh:66` — `store_compressed.py` 管道 rc 未捕获、`$STORED` 未先删；转换失败仍用陈旧 APK，且打包后无 STORE 校验（.so 被压缩必装机失败）。`python3 store_compressed.py ... \| tail -2` |
| D2-03 | NEW | P2 | `tools/rebuild_rust_apk.sh:67-70` — `$ALIGNED` 未先 `rm -f`；两次 zipalign 均失败时 `[ -f "$ALIGNED" ]` 命中旧文件 → 用陈旧对齐包。`zipalign ... \|\| zipalign ...` |
| D2-04 | NEW | P2 | `tools/rust_all.sh:99` — `gen_ai_score_bridge_test.py >/dev/null 2>&1` **无 rc 检查**；生成器失败时 :100 仍 cargo test 陈旧 `tests/ai_score_orig_bridge.rs` → 假绿。生成器确实写该文件。 |
| D2-05 | NEW | P2 | `tools/rebuild_rust_apk.sh:91-92,106,108` — 硬编码 `10.0.182.152:5555`，**从不 source device.env**（已存在单一真值源）；设备漂移即装错机/对账错机。 |
| D2-06 | NEW | P2 | `tools/rebuild_rust_apk.sh:34-35` — 14 符号门禁 `grep -cE 'Java_com_qwsaeda_App_'` 只数前缀行数，改名保前缀仍 PASS（与 rust_all 同源弱判据，新位置）。 |
| D2-07 | 持续 | P2 | `tools/rust_all.sh:12` — `set -uo pipefail` 无 -e，靠数十处手工 `$?`，新增调用漏判即静默降级（↔ROUND_01 D2-05）。 |
| D2-08 | 持续 | P2 | `tools/rust_all.sh:67-68` — clippy 输出全丢弃，FAIL 时零诊断（↔ROUND_03 D2-09）。 |
| D2-09 | 持续 | P2 | `tools/real_device.sh:22` — `--dev` 后无值校验，`DEV=$2` 可置空 → `adb -s ""`（↔ROUND_02 D2-13）。 |
| D2-10 | 持续 | P2 | `tools/real_device.sh:94` — FAIL 分支顶层 `return 1 2>/dev/null`（非函数内），吞错不终止（↔ROUND_02 D2-14）。 |
| D2-11 | 持续 | P2 | `tools/ui_color_check.py:40,48` — `failed=check_menu_icons()` 与配色失败共用计数器，统计失真（↔ROUND_01 D2-07）。 |
| D2-12 | 持续 | P3 | `tools/rust_all.sh:111-114` — ui_offline_check 失败仍继续跑读同批 PNG 的 ui_color_check（↔ROUND_04 D2-01）。 |
| D2-13 | D2→D6 | 重复 | 归主域 D6-04（device.env 未在 rebuild 脚本生效，本域仅登记）。 |
| D2-14 | ↔已修 | — | `tools/rust_all.sh:108-114` [4d] 顺序、:44-51 test_ok、:139 device.env —— 前轮修复复核 PASS，无回归，不重复计。 |

### D3 文档一致性（10 条：2 NEW + 7 持续 + 1 重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D3-01 | NEW | P3 | `src/evt.rs:4-8` — 头注称"音效按名匹配 14 WAV"，但生产链 `jni.rs:26` 实际按 `sfx_for_code` **码**匹配，名级表零消费；自述与实现口径不符。`事件码 0-6 → 事件名级（音效按名匹配 14 WAV）` |
| D3-02 | NEW | P3 | `src/jni.rs:21-22,32` — 注释"锁外播放（严禁在 GAME 锁内调 JNI）"，但 `play_sfx_with_env` 内 :32 `with_lock(...)` 实为取锁读音量（短暂），措辞误导。`let volume = with_lock(\|...\| u.volume);` |
| D3-03 | 持续 | P2 | `src/render/mod.rs:4-10` — 自述"仅 android 编译/真机 PENDING/lazy 骨架不执行 wgpu"与 gpu.rs 完整 render pass 每帧执行相反（↔ROUND_02-04 D3）。`此处用惰性 Option 骨架保编译，不实际执行 wgpu` |
| D3-04 | 持续 | P2 | `docs_rs/WGPU_RENDER_DESIGN.md:4,71-108` vs `:113-129` — 头部 PENDING/146 与 §9/§10 达成/新 IP 并存（↔ROUND_03 D3-02）。 |
| D3-05 | 持续 | P2 | `docs_rs/RS_DELIVERY_CHECKLIST.md:6,42` — "13 模块/2914 行/82 测试"过期（实测 26 .rs/8100+ 行）（↔ROUND_02-04 D3）。 |
| D3-06 | 持续 | P3 | `src/lib.rs:11-12` — "本阶段先落纯逻辑层…渲染/JNI 壳后续阶段再接"，实已实现编译（↔ROUND_01-04 D3）。 |
| D3-07 | 持续 | P3 | `src/asset.rs:52,363` — "当前 450×800"注释与真 surface 脱节（↔ROUND_03 D3-07）。 |
| D3-08 | 持续 | P3 | `src/ui.rs:4` + `src/jni.rs:940` — 8/9 屏态计数与 `Screen` 10 变体不符（↔ROUND_03 D3-08）。`// 9 屏态全覆盖` |
| D3-09 | 持续 | P3 | `src/wgpu_thread.rs:201-204` — 注释称"补 startup 标记"，紧接仅 sleep(400ms) 无补写（↔ROUND_03 D3-09）。 |
| D3-10 | D3→D9 | 重复 | 归主域 D9-01（exit_confirm 状态泄漏属 UI 域，本域仅登记）。 |

### D4 渲染 GL（11 条：8 持续 + 2 ↔FIX_QUEUE + 1 重复）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D4-01 | 持续 | P1 | `src/asset.rs:308` vs `:312-331` — 菜单背景铺满 vs 按钮 letterbox 两套几何（↔ROUND_01-04 D4-01；本域主记）。`t.blit(Tex::MenuBg,0,0,bw,bh,0,0,w,h,...)` |
| D4-02 | 持续 | P2 | `src/asset.rs:290-302,580-587` — text_rows 左上角语义 vs C 中心语义，Stats 标题 +110px/标签 +50px（↔FIX_QUEUE F-01 主域）。 |
| D4-03 | 持续 | P2 | `src/render/gpu.rs:159` — `/data/local/tmp/jq_wgpu_surface` 文件开关决定生产路径（↔ROUND_01-04 D4-04）。 |
| D4-04 | 持续 | P2 | `src/render/gpu.rs:514` — `tex_sizes.get(&q.tex)?` 任一纹理缺预热整帧丢弃（↔ROUND_03 D4-05）。 |
| D4-05 | 持续 | P2 | `src/render/gpu.rs:269-274` — surface 模式存 win 无 `impl Drop` 释放（↔ROUND_02-04 D4-06）。 |
| D4-06 | 持续 | P2 | `src/wgpu_thread.rs:128-143` — `cached_size` 首帧后永不刷新（↔ROUND_02-03 D4-07）。 |
| D4-07 | 持续 | P2 | `src/render/quad.rs:71-84` — GPU piece quad 丢弃 `_base` 兜底色，CPU/GPU 视觉分叉（↔ROUND_02-03 D4-08）。 |
| D4-08 | 持续 | P3 | `src/render/geom.rs:110` vs `gpu.rs:426` — 清屏色蓝灰 vs 黑不一致（↔ROUND_01-03 D4）。 |
| D4-09 | ↔F-02 | — | 菜单背景铺满/按钮 letterbox 已在 FIX_QUEUE，归 D4-01 主域，不重复计。 |
| D4-10 | ↔已修 | — | `src/render/coord.rs:54 in_piece_ellipse` 椭圆魔数公共常量复核 PASS（↔ROUND_02 be76179a），不重复计。 |
| D4-11 | D4←D9 | 重复 | 归主域 D9-04（终局隐形复盘命中区，本域仅登记）。 |

### D5 事件规则/音效（12 条：3 NEW + 5 持续 + 2 重复 + 1 ↔FIX_QUEUE + 1 撤回）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D5-01 | NEW | P2 | `evt.rs:228-238` — `sfx_for_code` 是 Rust 独有映射，**无 C 对应**（C 走 name→sfx），且无门禁把它与 C `sfx_for_name` 交叉核对；生产按码播放绕过名级链，C 改映射即静默分叉。`Ev::Mine => "move"` |
| D5-02 | NEW | P2 | `sfx.rs:56` + `jni.rs:24-33` — `play_sfx_with_env` 仅有一个 `sound_on` 入口，**无按事件类型增益/路由**；C `jq_evt55_sfx_for_name` 的 win/lose/draw 分类在 Rust 生产链永远走不到（↔F-05 下游，但作为路由缺口单列）。`ev.map(sfx_for_code)` |
| D5-03 | NEW | P3 | `sfx.rs:79` — 音量 `volume.min(100)/100` 线性映射，与 C `AudioManager.getMaxVolume` 缩放语义不同；注释已诚实标注但无原版增益真值对照判据。`vol=(volume.min(100) as f32)/100.0` |
| D5-04 | 撤回·观察 | — | `evt.rs:74-83` — 曾疑 `EventCounter::record` 无上限/无异常防护；核验为 u64 单调计数属设计语义，非缺陷（见 W-06）。`self.by_code[i]+=1; self.total+=1` |
| D5-05 | 持续 | P2 | `src/rules.rs:234,358` — `mines_cleared[me as usize]` 依赖 Side 判别值 0/1 作下标（无 repr）（↔ROUND_01-04 D5）。 |
| D5-06 | 持续 | P2 | `src/rules.rs:476` — 困毙可翻扫描"仅排地雷、军旗不排"，依 0x30320 反汇编（已裁定，待人工复核文档同步）。`cn != RANK_MINE` |
| D5-07 | 持续 | P2 | `src/rules.rs:517-525` vs `:476` — side_has_normal 对 0xFF 无条件 true 不查 rank，与困毙排雷扫描结论相反（↔ROUND_02 D5-05）。 |
| D5-08 | 持续 | P2 | `src/rules.rs:424` vs `:476` — can_flip 要求 MODE_FLIP，side_stalemated 可翻扫描不看 mode（↔ROUND_02 D5-06 / RRULE-003 已知分叉）。 |
| D5-09 | 持续 | P3 | `src/evt.rs:14-22,228-236` — EV_MINE(5) 名级=EV_MOVE 同名不同码，sfx 靠码分流（↔ROUND_01-04 D5-08）。 |
| D5-10 | D5←D1 | 重复 | 归主域 D1-01（setVolume 异常清理，本域仅登记）。 |
| D5-11 | D5←D7 | 重复 | 归主域 D7-01（sfx_for_code vs C 映射无交叉判据，本域仅登记）。 |
| D5-12 | ↔F-05 | — | `src/evt.rs:131-224` 73 名表 + sfx_for_name 仅自测消费（FIX_QUEUE F-05 事件表自证，任务书明示不重复）。 |

### D6 交付物包管理（10 条：2 NEW + 5 持续 + 2 重复 + 1 撤回）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D6-01 | NEW | P2 | `tools/rebuild_rust_apk.sh:66,80` — 签名前不校验 `.so/.arsc` 确为 STORE，仅靠未查 rc 的转换器；压缩 .so 装机必失败却报打包成功。`mv -f "$ALIGNED" "$OUTAPK"` 前无 STORE 检查 |
| D6-02 | D6→D2 | 重复 | 归主域 D2-05（rebuild 脚本硬编码设备 IP / 不 source device.env，本域不再计）。`adb -s 10.0.182.152:5555 install -r` |
| D6-03 | 撤回·观察 | — | `tools/rebuild_rust_apk.sh:27,31-32` — 曾疑 rm -f 失败后注入旧 so；核验 :31 捕获 cargo rc、:32 文件存在守卫，旧产物不可用（见 W-07）。 |
| D6-04 | NEW | P3 | `tools/rebuild_rust_apk.sh:103-118` — 对账只比设备 so 与**本地 target so**（:105），而 rust_all.sh:161 比 APK 内 so；两脚本对账基准不一致，源码/包漂移时结论相反。`LOCAL_MD5=$(md5sum "$RSO")` |
| D6-05 | 持续 | P2 | `tools/rust_all.sh:161` — so 对账基准取 APK 内 so 而非当前源码产物（↔ROUND_01-04 D6）。 |
| D6-06 | 持续 | P2 | `src/jni.rs:201,216,399` + `src/log.rs:70,77` + `src/sfx.rs:59` — 硬编码 `/data/user/0/com.qwsaeda.junqirs/...` ×6（↔ROUND_02 D6-02）。 |
| D6-07 | 持续 | P3 | `src_rs_rust/target/` — 构建产物落盘靠 .gitignore；审计需主动排除（↔ROUND_01-04 D6）。 |
| D6-08 | 持续 | P3 | `Cargo.toml:16-20` — wgpu/jni 仅 android target，桌面 test 不链接 JNI（↔ROUND_03 D6-06）。 |
| D6-09 | 持续 | P3 | `tools/device.env:10` vs `real_device.sh:18` — PKG_FORWARD 与硬编码 PKG 双份（↔ROUND_02 D6-06）。 |
| D6-10 | D6←D2 | 重复 | 归主域 D2-02（STORE 转换 rc 未查，本域仅登记）。 |

### D7 翻译忠实度（8 条：5 持续 + 2 重复 + 1 正面核验，本轮无 NEW）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D7-01 | 持续 | P2 | 30 字节默认布局现 **4 处硬编码**：`ui.rs:129-132,204-207` + `gametest.rs` 明暗两处（ROUND_04 D7-01 新增第 4 处）。`let layout=[3u8,7,6,5,8,...]` |
| D7-02 | 持续 | P2 | `src/asset.rs:8-23` — MENU_TEXT_* 从 C 手抄，无自动核对全量（↔ROUND_02 D7-02）。 |
| D7-03 | 持续 | P2 | `src/render/coord.rs:6-24` — 自称对齐 C view_to_base，但 C 铺满 vs Rust letterbox（↔ROUND_03 D7-03，待人工核定是否刻意）。 |
| D7-04 | 持续 | P3 | `src/state.rs:18` — Rank::TOP 与 RANK_FLAG 同值别名(12)（↔ROUND_02 D7-05）。 |
| D7-05 | 持续 | P3 | `src/evt.rs:206` — "Junqi.GameType%d" 格式串与 7 码/73 名域命名易混（↔ROUND_03 D7-06）。 |
| D7-06 | D7←D5 | 重复 | 归主域 D5-01（sfx_for_code 无 C 对应，本域仅登记）。 |
| D7-07 | D7←D4 | 重复 | 归主域 D4-01（letterbox vs C 铺满，本域仅登记）。 |
| D7-08 | 正面核验 | — | `evt.rs:241-254` vs `../src_rs/evt55_sfx.c:13-31` — 逐名对照 `sfx_for_name` 与 C `jq_evt55_sfx_for_name` 全等（正面核验，非问题；sfx_for_code 缺口归 D5-01）。 |

### D8 git 卫生与规范（4 条：3 持续 + 1 重复）— 候选偏少如实标注

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D8-01 | 持续 | P3 | `rev64/forward/audit/pipeline/ROUND_01.md:249` — 父核验段 `CODE_STYLE 口径更新**` 双星号未闭合（↔ROUND_02-04 D8）。 |
| D8-02 | 持续 | P3 | `git log bf6c0320` — ROUND_04 提交自述"里程碑/全链达成"，但 FIX_QUEUE F-07~F-10 仍待修，口径需并列标注待修（↔ROUND_04 D8-01）。 |
| D8-03 | 持续 | P3 | `ROUND_02.md:25` vs `--status` 实跑 — 台账自称 113 候选，status 正则实计 114（↔ROUND_03 D8-03）。 |
| D8-04 | D8←D3 | 重复 | 归主域 D3-04（文档规模口径漂移，本域仅登记）。 |

### D9 正向业务对齐（15 条：3 NEW + 8 持续 + 1 重复 + 3 ↔FIX_QUEUE）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D9-01 | NEW | P2 | `jni.rs:495` + `ui.rs:226-232` — `exit_confirm(false)` 依赖 `screen_snap`，但 OnKey BACK 从 Game 进 ExitConfirm **未调 begin_popup**；若此前 IngameMenu→ExitConfirm 已把 screen_snap 置 IngameMenu，则 Game _BACK_「继续」错落 IngameMenu（ui.rs 无 exit_confirm 测试）。`Game => u.screen=ExitConfirm`（无快照） |
| D9-02 | NEW | P2 | `jni.rs:287-298` — OnCreate 重置 State 但**不 clear_undo / reset_replay / 清 live_state**；进程内存活时 Activity 重建（旋屏/回前台）留上一局悔棋快照，↩ 闪回旧局（对比 ui.rs:122 换难度已清）。`with_lock(...\|st,u,...\| *st=make_flip_layout()...)` |
| D9-03 | NEW | P3 | `ui.rs:4` + `:22-33` — 模块头列 8 屏态 vs `Screen` 10 变体；`jni.rs:940` 又写"9 屏态"，与 §一 D3-08 同根，UI 域主记。 |
| D9-04 | 持续 | P1 | `src/asset.rs:304-332` + `jni.rs:545-552` — 主菜单假按钮 4 个（↔FIX_QUEUE F-03；本域主记）。 |
| D9-05 | 持续 | P1 | `src/jni.rs:687` — ☰ btn6 通配 `Some(i)=>setprop("btn{i}")` 无业务动作（↔FIX_QUEUE F-04）。 |
| D9-06 | 持续 | P2 | `src/jni.rs:832-840` — 终局隐形复盘命中区无可见按钮（↔ROUND_01-04 D9-03）。 |
| D9-07 | 持续 | P2 | `src/jni.rs:728-736` + `ui.rs:56` — Volume 状态假按钮，无 AudioManager 路由（↔ROUND_02-04 D9-04）。 |
| D9-08 | 持续 | P2 | `src/asset.rs:564-569` — Stats Info 框画面无内容（↔ROUND_02-04 D9-05）。 |
| D9-09 | 持续 | P2 | `src/asset.rs:454-479` vs `ui.rs:494-503` — ☰ row1 图标顶部 13px 画了点不到（↔ROUND_03 D9-05）。 |
| D9-10 | 持续 | P3 | `src/jni.rs:621` — NewGame `_ => unreachable!()` 兜底越界 panic（↔ROUND_02-04 D9）。 |
| D9-11 | 持续 | P3 | `src/jni.rs:748-751` — Replay 控制条注释"×1.25"实为 720 基准（↔ROUND_02-04 D9）。 |
| D9-12 | D9←D4 | 重复 | 归主域 D4-01（两套几何，本域仅登记）。 |
| D9-13 | ↔F-07 | — | `jni.rs:785-793` 复盘返回不重置 rp.cur（ROUND_04 D9-01 / FIX_QUEUE F-07，任务书不重复）。 |
| D9-14 | ↔F-09 | — | `jni.rs:807,836` live_state 保存点不全（ROUND_04 D9-03 / FIX_QUEUE F-09，不重复）。 |
| D9-15 | ↔F-08 | — | `wgpu_thread.rs:36` RUNNING 先置后 spawn（FIX_QUEUE F-08，不重复）。 |

### D10 真机与设备侧（10 条：1 NEW + 6 持续 + 1 重复 + 2 ↔FIX_QUEUE）

| 编号 | 状态 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D10-01 | NEW | P2 | `tools/rust_all.sh:307-309` — 「切后台→回前台」判据先 `setprop jq.gpu_state NONE` 再 `wait_prop render_ok`；脚本自身 :183-184 承认 SELinux 可锁死属性写不进，锁死时旧 render_ok 使判据**立即假绿**。`setprop jq.gpu_state NONE; am start; wait_prop ... render_ok` |
| D10-02 | 持续 | P2 | `tools/rust_all.sh:217` — 场景色数 ≥6 无原版基准（↔ROUND_03 D10-02）。 |
| D10-03 | 持续 | P2 | `tools/rust_all.sh:224` — 出屏非黑比 >0.85 固定阈值，纯色可过（↔ROUND_03 D10-03）。 |
| D10-04 | 持续 | P2 | `tools/rust_all.sh:144` — 可达性单次探测，慢启动即 PENDING 跳过全部设备判据（↔ROUND_03 D10-05）。 |
| D10-05 | 持续 | P2 | `tools/rust_all.sh:254-268` — `input tap` 注入非 sendevent 真实触摸（↔ROUND_03 D10-06）。 |
| D10-06 | 持续 | P2 | `tools/rust_all.sh:285-286` — 重开后棋盘可交互只读一次 getprop（↔ROUND_04 D10-02）。 |
| D10-07 | 持续 | P2 | `tools/rust_all.sh:319` — "无 Fatal"只 grep 三模式，其他崩溃签名漏检（↔ROUND_03 D10-04）。 |
| D10-08 | D10←D2 | 重复 | 归主域 D2-05（rebuild 脚本 IP 硬编码，本域仅登记）。 |
| D10-09 | ↔F-06 | — | `tools/real_device.sh` vs `rust_all.sh:212` 真机 183 属性判据冲突（FIX_QUEUE F-06，不重复）。 |
| D10-10 | ↔F-06 | — | `tools/rust_all.sh:307-309` 与 :212 属性锁死的根因同 F-06，D10-01 为其新视角，本行单列引用不重复计。 |

---

## 三、撤回误报 / 已知分叉（7 条：W-01~W-05 单列 + W-06/W-07 对应表内 D5-04/D6-03，均不计真问题）

| 编号 | 原怀疑 | 撤回/不计入理由（打开当前文件核验后） |
|---|---|---|
| W-01 | `sfx_for_name`(evt.rs:241) 与 C `evt55_sfx.c:13-31` 的 Resign/Lose 映射不一致 | **撤回**：Rust `"Lose"\|"Resign"\|"ResignConfirm"=>"lose"` 与 C 三处 strcmp 逐一对应，逐名一致（本轮已排除，D7-08 仅记 sfx_for_code 无 C 源）。 |
| W-02 | `wav_bytes`(sfx.rs:30-47) 14 名与 `sound_xml_names_covered` 测试所列 14 名不符，缺 WAV | **撤回**：assets/wav/ 实测 14 个文件齐全（12 junqi + 2 ui），逐一命中 wav_bytes。 |
| W-03 | `tap()`(rust_all.sh:30-43) 900 基准换算在真机必错位 | **撤回**：`720×1.25=900`，`s'=s/1.25`，变换数学恒等（ROUND_03/04 已反证），非缺陷。 |
| W-04 | `rules.rs:476` 困毙"仅排地雷"漏排军旗疑 bug | **已知分叉**（F1/RRULE 裁定，C 0x30320 反汇编），按纪律不重复计。 |
| W-05 | `rules.rs:234` mines_cleared 数组下标无 repr 疑当前崩 | **降级 P2**（持续项 D5-05）：当前 Side 判别值确为 0/1，属隐式 ABI 假设而非现成崩溃。 |
| W-06 | `evt.rs:74-83` EventCounter 无上限/异常防护（表内 D5-04） | **撤回**：u64 单调递增计数是设计语义，无溢出/回收需求，非缺陷。 |
| W-07 | `rebuild_rust_apk.sh:27` rm -f 失败注入旧 so（表内 D6-03） | **撤回**：:31 捕获 cargo rc、:32 `-f` 守卫，编译失败即 exit，旧产物不会注入。 |

---

## 四、核验结论

| 分类 | 数量 | 说明 |
|---|---|---|
| **真问题（可复现定位 file:line）** | **80** | NEW 21 + 持续↔前轮 59；P1+ 标"待人工核定"，静态审计无设备实测不造 P0。 |
| **跨域重复（归主域）** | **13** | 已用"↔主域"标注，不在真问题中重复计数。 |
| **↔FIX_QUEUE/已修（不计真问题）** | **11** | F-01~F-10 与 4 轮即时修仅列引用，任务书明示不重复。 |
| **撤回·观察（不计真问题）** | **7** | W-01~W-05 单列 + W-06/W-07 对应表内 D5-04/D6-03。 |
| **正面核验（不计）** | **1** | D7-08：sfx_for_name 与 C 逐名对照全等。 |
| **未开域** | **0** | 10 域全开；D8 候选偏少（4 条）如实标注，未编造。 |
| 候选条目合计 | 107（含表内 2 撤回 + 1 正面核验；另 5 条单列撤回） | 达到"100 候选"目标（实列 107），未硬凑。 |

**分级口径**：P0 = 0（本轮静态审计、无设备实测，无可精确指认的运行时崩溃/错位实例，按纪律不制造 P0）。P1 共 4 条（D2-01 补丁失败静默、D4-01 两套几何、D9-04/D9-05 假按钮），均待人工核定，不冒充实测。

### 本轮聚焦项结论（对应任务书 4 大重点）

| 任务书焦点 | 本轮结论 |
|---|---|
| **事件/音效链正确性** | `evt.rs` 7 码→WAV 映射与 C name→sfx **逐项一致**（W-01 排除）；但发现 **setVolume 异常未清（D1-01）**、**固定路径并发覆盖（D1-02）**、**音效设置无持久化（D1-03）**、**sfx_for_code 无 C 真值源且无交叉门禁（D5-01）** 4 个 NEW。win/lose/draw WAV 内嵌却不可达属 F-05 下游，不重复计。 |
| **UI 状态机完整性** | Screen 10 变体 vs OnTouch match 全接线（无 `_ =>`）PASS；但发现 **exit_confirm 用陈旧 screen_snap（D9-01 NEW）**、**OnCreate 不重置 undo/replay/live_state（D9-02 NEW）**、open_ingame_menu/newgame_confirm 双死函数（D1-04/D5-09 持续）。begin_popup/cancel_popup 的 mode/cfg/sound/screen 回滚本身对称，未发现新泄漏。 |
| **构建/打包链** | **本轮最高杠杆 NEW**：patch_rust_app_guards.sh 补丁失败静默 + rebuild 不查 rc（D2-01 P1）；store_compressed 与 zipalign 陈旧产物复用（D2-02/03）；rebuild 脚本不 source device.env（D2-05）；14 符号弱前缀门禁（D2-06）。STORE/签名验签本身有判据，但前置转换缺门槛。 |
| **测试判据自身** | **rust_all.sh:99 生成器 rc 未查（D2-04 NEW）**；前轮已修项（test_ok/[4d]顺序/device.env/status 正则/第 3 帧/tap 换算/椭圆魔数）复核全 PASS 无回归，未重复计。 |

### 正向开发纯度专项结论

- **硬编码魔数/多真值源**：×1.25/×0.8（D1-05）、布局 30 字节 ×4（D7-01）、/data/user/0 路径 ×6（D6-06）、rebuild 硬编码 IP（D2-05）、sfx_for_code 无 C 源（D5-01）—— **不达标**。
- **自证判据**：73 表（↔F-05）、生成器 rc 未查（D2-04）、色数/非黑比阈值（D10-02/03）、补丁脚本无 rc 门禁（D2-01）—— **多域扩散**。
- **异常清理**：D1-01（setVolume pending 异常）是本轮唯一明确 JNI 异常清理缺口，其余 JNI 调用点（OnCreate/OnDestroy/OnTouch/OnKey）复核均有 exception_clear，无新增。

---

## 五、Top P1 明细（本轮无精确实测 P0，列 4 条 P1 + 4 条高杠杆 P2 供下轮修复输入）

| 序 | 编号 | 文件:行 | 问题 | 修复建议（待人工核定） |
|---|---|---|---|---|
| 1 | D2-01 | `rebuild_rust_apk.sh:48` + `patch_rust_app_guards.sh:14,45,120` | Java 防御补丁脚本 `set -u` 无 -e，Python assert 失败不终止 shell；rebuild 不查 rc → surfaceDestroyed P0 守卫/返回键守卫静默缺失仍报打包成功 | patch 脚本改 `set -eu` 或在每个 heredoc 后 `\|\| { echo 补丁失败; exit 1; }`；rebuild :48 改 `bash ... \|\| { log 补丁失败; exit 1; }`；打包后 grep 三个 marker 确认已生效。 |
| 2 | D9-01 | `jni.rs:495` + `ui.rs:226-232` | Game _BACK_ ExitConfirm 未 begin_popup，screen_snap 陈旧 → 「继续」错落 IngameMenu；ui.rs 无 exit_confirm 测试 | jni.rs:495 改 `with_lock(\|st,u,_c\|{ u.begin_popup(st); u.screen=ExitConfirm; })`；补 `exit_confirm_restore` 单测覆盖"IngameMenu→ExitConfirm→继续→Game→BACK→继续→Game"链。 |
| 3 | D9-02 | `jni.rs:287-298` | OnCreate 重置 State 但不清 undo_stack/replay/live_state，进程内存活时 Activity 重建留旧局快照，↩ 闪回旧局 | OnCreate 的 with_lock 内加 `u.clear_undo()` + `reset_replay()` + `g.live_state=None`（用 with_game）；补"OnCreate×N 后 undo_stack 空"测试。 |
| 4 | D1-01 | `src/sfx.rs:80-83` | `setVolume` 结果丢弃且无异常清理，pending 异常带入 `start()` → JNI abort 风险 | 仿 :73-77 写法：`let ok_vol = env.call_method(...).is_ok(); if !ok_vol { clear(env); return Ok(false); }`；把 setVolume 移到 prepare 前并纳入统一 clear。 |
| 5 | D1-03 | `jni.rs:397-401` + `ui.rs:79-81` | 音效开关/音量无持久化，进程重启回默认（C 版有 sfx_sound_load/save） | OnPause serialize Ui 三控件到 jq_settings.txt；OnCreate 读回并写 u.sound_on/btn_sound_on/volume；加 round-trip 测试。 |
| 6 | D2-02/03 | `rebuild_rust_apk.sh:66,67-70` | STORE/zipalign 转换失败仍用陈旧中间 APK；打包后无 STORE 校验 | 转换/对齐前各 `rm -f`；捕获 python/zipalign rc 非零即 exit 1；打包后 `unzip -v` 校验 .so/.arsc compress=0 + 4 字节对齐。 |
| 7 | D2-04 | `rust_all.sh:99` | 生成器 rc 未查，失败时 cargo test 陈旧生成文件 → 假绿 | `python3 gen_ai_score_bridge_test.py >/dev/null 2>&1; GR=$?; [ $GR -eq 0 ] \|\| { log FAIL; fail=1; }`；生成器先删 OUT 文件再写。 |
| 8 | D5-01 | `evt.rs:228-238` vs `../src_rs/evt55_sfx.c:13-31` | sfx_for_code 无 C 真值源、无交叉门禁；生产按码播放绕过名级链 | 增"sfx_for_code(code) == sfx_for_name(ev_name(code)) 对 7 码全等"单测 + 挂进 rust_all；或把生产链改为 name→sfx_for_name 单一路径（与 F-05 合并处理）。 |

> 修复优先级：先 #1/#7（判据假绿，最高杠杆、纯脚本），再 #2/#3（UI 状态一致性，纯逻辑可桌面回归），再 #4/#5（音效异常清理+持久化），最后 #6/#8（打包门禁与语义交叉判据，需设备/人工核定）。

---

## 六、方法论沉淀（本轮相对 ROUND_04 的改进）

1. **异常清理逐调用点扫描**：对 sfx.rs 内 7 处 `call_method` 逐一核对是否有 `exception_clear`，唯 `setVolume`（:80-81）漏网（D1-01）——非泛泛说"JNI 异常风险"。
2. **状态机数据流追踪**：D9-01 沿 `screen_snap` 的写入点（begin_popup）与读取点（exit_confirm）逐调用点追踪，定位 OnKey BACK 分支漏写快照；并核 `ui.rs` 无 exit_confirm 测试佐证盲区。
3. **构建链 rc 逐段审计**：对 rebuild_rust_apk.sh 六个阶段逐段检查"失败是否置码/是否清中间产物/是否有产物校验"，抓到 patch/STORE/zipalign 三处静默降级。
4. **任务书点名区正面核验**：对"事件→音效错配"不只列缺陷，还逐一比对 Rust sfx_for_name 与 C evt55_sfx.c（W-01 撤回）与 14 WAV 实存（W-02 撤回），把真缺口收敛到 sfx_for_code（D5-01）与异常/并发/持久化三处。
5. **FIX_QUEUE 严格 respecting**：F-01~F-10 + 8 项即时修全部标"↔"不重复计真问题（§二各域），撤回 7 条（5 单列 + 2 表内）、正面核验 1 条、跨域重复 13 条归主域；21 条 NEW 均为前四轮未登记的新问题或新视角（如 OnCreate undo 残留、补丁 rc 静默、生成器 rc、setVolume 异常清理）。

---

## 父会话核验结论（2026-11-23）

逐条打开当前文件核验 + 实跑：

| 编号 | 发现 | 核验 | 处理 |
|---|---|---|---|
| D2-01 (P1) | patch 脚本 set -u 无 -e，rebuild 不查 rc → P0 守卫静默缺失仍报成功 | ✅ 坐实 | 已修：patch 改 set -eu；rebuild 查 PIPESTATUS rc，失败中止打包 |
| D2-04 (P2) | gen_ai_score_bridge_test.py rc 未查 → 陈旧文件假绿 | ✅ 坐实 | 已修：查 GEN_RC，失败即 FAIL |
| D1-01 (P2) | sfx setVolume 结果丢弃无异常清理 → pending 异常 abort | ✅ 坐实 | 已修：检查 ok_vol + clear |
| D9-01/02 (P1) | ExitConfirm 无 begin_popup / OnCreate 不重置 undo/replay | ✅ 坐实 | 转 FIX_QUEUE F-11/F-12（B组并行修）|
| D1-02/03/05 音效链 | WAV并发覆盖/持久化/按码播放 | ✅ 坐实 | 转 FIX_QUEUE F-13~F-15 |
| W-01/W-02 | sfx_for_name 与 C 逐名一致 / 14 WAV 实存 | ✅ 审计正面核验撤回 | 确认，不重复计 |

**核验后计数修正**：真问题 80 中 3 条即时修（D2-01/D2-04/D1-01），余转队列；撤回 7 条成立。

**回归**：shell 语法 OK、clippy 0 警、全量判据 PASS。

**里程碑**：ROUND_05 抓到打包链"P0 守卫静默缺失"——这是比判据假绿更底层的问题（打包产物本身可能缺关键守卫）。审计已渗透进构建链。
