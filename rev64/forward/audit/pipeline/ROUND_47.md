# 对抗审计台账 ROUND 47

> 生成：2026-11-25 ｜ 任务书：`BRIEF_47.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：`?? ROUND_ANGLES.md` / `?? SUBAGENT_INSTRUCTIONS.md`（仅审计指令文件，无源码改动）｜ 方法：静态逐行审计（未连设备、未 build/test）
> 本轮主视角：**音频链路（sfx / MediaPlayer / WAV 表 / 并发 / 失败重试）**

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | sfx.rs 所有权/锁/路径/冗余 unsafe | 3 | 2 | 5 |
| D2 工具链门禁 | 音量判据/WAV 判据/音效门禁覆盖 | 3 | 1 | 6 |
| D3 文档一致性 | 注释↔代码/SPEC↔实现/规模数字 | 3 | 1 | 6 |
| D4 渲染 GL | 音量滑块/设置面板视觉真值源 | 2 | 1 | 7 |
| D5 事件规则 | OnEvent 生产者/终局音/双音叠加 | 4 | 1 | 5 |
| D6 交付物包管理 | WAV 内嵌校验/二进制基准/STORE | 1 | 2 | 7 |
| D7 翻译忠实度 | C 三路径/结局音/名级映射 | 2 | 1 | 7 |
| D8 git 卫生与规范 | WAV 跟踪/哈希基准/待修队列 | 1 | 1 | 8 |
| D9 正向业务对齐 | BtnSound 覆盖/开关即时生效/确定落盘 | 4 | 1 | 5 |
| D10 真机与设备侧 | 写盘失败诊断/global ref 降级/音频钩子 | 3 | 1 | 6 |
| **合计** | | **26** | **12** | **62** |

分级：**P0 = 0** / **P1 = 0** / **P2 = 2**（D5-01 / D9-01）/ **P3 = 24**。
未开域：**0**（10 域全开；D8 实际只找到 1 条低等级音频项，如实记少，不凑数）。

---

## D1 代码质量（3 真 / 2 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `sfx.rs:107-123` — MP_POOL 的 std Mutex 持锁期间跨 JNI 调用（`release` / `new_global_ref`），若 JNI 回调侧重入 play() 即自锁死锁；当前主线程串行不可达，结构脆弱 | P3 | 真问题 |
| D1-02 | `sfx.rs:37-38` — 手工 `unsafe impl Send/Sync for SharedGlobalRef`；jni 0.21 的 `GlobalRef` 本身已 Send+Sync，冗余 unsafe 放松类型安全且注释未说明必要性 | P3 | 真问题 |
| D1-03 | `sfx.rs:70` — 每次播放都重写同名 WAV 到 cache，无"已落地"缓存；连点/AI 连播产生重复磁盘 I/O（14 文件合计约 178KB） | P3 | 真问题 |
| D1-04 | `sfx.rs:108-112` — 怀疑池满 release 最旧播放器会打断当前正在播的音效 | — | 撤回误报：当前 mp 在 `start()` 成功后才入池（:116），池内均为更早的播放器，release 最旧不影响当前音 |
| D1-05 | `sfx.rs:48-49` — 怀疑 release_all 的 exception_clear 会吞掉业务异常 | — | 撤回误报：仅在 `release` 调用自身失败时清异常，异常源属播放器释放而非业务逻辑 |
| D1-06 | `sfx.rs:60` — `_context` 形参未用却仍建 G_ACTIVITY global ref（↔ROUND_04 D1-04） | — | 跨域重复：归 ROUND_04 已记 |
| D1-07 | `sfx.rs:69` — 硬编码 cache 路径（↔ROUND_02~19 D6-03 持续项） | — | 跨域重复：归 D6 主域 |
| D1-08 | `sfx.rs:68` — `play_sfx_with_env` 内 `with_lock` 读音量，注释"锁外播放"口径漂移（↔ROUND_05 D3-02） | — | 跨域重复 |
| D1-09 | `sfx.rs:86-104` — 失败路径 release（↔ROUND_13 D1-N1 / ROUND_15 D3-N1 已修） | — | 跨域重复：↔已修 |
| D1-10 | `jni.rs:63-64` — G_ACTIVITY raw ref 理论 UAF（↔ROUND_10 D1-N2，父会话核验为主线程串行不可达） | — | 跨域重复 |

## D2 工具链门禁（3 真 / 1 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `sfx.rs:159-165` — `volume_mapping_linear` 自定义 `vol` 闭包复制生产公式而不调用生产映射；生产公式改动测试仍绿（判据恒真） | P3 | 真问题 |
| D2-02 | `sfx.rs:152-153` — WAV 判据只验 `bytes.len()>44`，不校验 RIFF/WAVE/fmt 头；任意 >44B 垃圾字节也 PASS | P3 | 真问题 |
| D2-03 | `rust_all.sh:1` / `game_dev_pipeline.sh:1` — 工具脚本对 `sfx|wav|sound|音效|音量` 全零命中，"音效已对齐"无工具级门禁 | P3 | 真问题 |
| D2-04 | `sfx.rs:145` — 怀疑 WAV 判据漏 click.wav | — | 撤回误报：原版 SPAK 无 click.wav，`ui` 数组注释已说明用 close/pop 替代，ROUND_05 W-02 已核 |
| D2-05 | `sfx.rs:148` — assets 目录存在性判据（ROUND_15 D2-N2 已改为 match 臂真字节） | — | 跨域重复：↔已修 |
| D2-06 | `evt.rs:299-300` — 码/名交叉断言只在单测内，未挂 rust_all（↔F-15 部分修） | — | 跨域重复 |
| D2-07 | `jni.rs:364` — `run_test_hooks` 无音频判据钩子 | — | 跨域重复：归 D10-03 主域 |
| D2-08 | `rust_all.sh:337-339` — 钩子 `fail` 被当 PASS（↔ROUND_24 D2-01） | — | 跨域重复 |
| D2-09 | `game_dev_pipeline.sh:74` — G1 用 `--quick`（↔ROUND_24 D2-06） | — | 跨域重复 |
| D2-10 | `e2e_touch_check.sh:25` — 清 seq 不清 `_res`（↔ROUND_24 D2-04） | — | 跨域重复 |

## D3 文档一致性（3 真 / 1 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `sfx.rs:139` vs `:145` — 注释称"Ui SoundSet 3 项"，代码 `ui` 数组仅 2 项（close/pop），项数口径漂移 | P3 | 真问题 |
| D3-02 | `ui.rs:56` — 注释"实际音量路由需 Java AudioManager（未逆向，暂状态层）"，但 `jni.rs:69` 已把 u.volume 路由到 MediaPlayer.setVolume | P3 | 真问题 |
| D3-03 | `SPEC_BUSINESS.md:167-171` — 规格描述 `g_sound_on` 落盘 + sfx_play 门控，Rust `settings_confirm`（ui.rs:207）无持久化 | P3 | 真问题 |
| D3-04 | `sfx.rs:2` — 怀疑"编进 so（200K）"体积口径错 | — | 撤回误报：14 WAV 实测合计约 178KB，200K 为约数，无实质漂移 |
| D3-05 | `sfx.rs:53-58` — 注释"需要 Context.getAssets()"与 `_context` 未用矛盾（↔ROUND_04 D1-04） | — | 跨域重复 |
| D3-06 | `SPEC_BUSINESS.md:151-153` — win/lose/draw/start/select 三入口 vs 生产无 | — | 跨域重复：归 D5-01 主域 |
| D3-07 | `SPEC_HUMAN_PLAY.md:304` — "确定→持久化" vs ui.rs:207 仅 set_screen（↔F-14） | — | 跨域重复 |
| D3-08 | `INDEX_FORWARD.md:19` — 记 sfx.rs 132 行，实测 166 行（↔ROUND_24 D3-01 同类规模漂移） | — | 跨域重复 |
| D3-09 | `sfx.rs:1` — 头注"对齐 C evt55_sfx"但 sfx_for_code 无 C 对应（↔F-15） | — | 跨域重复 |
| D3-10 | `jni.rs:980` — 注释自承 smali 未调用 OnEvent，与 F-05"已接线"口径矛盾 | — | 跨域重复：归 D5-01 主域 |

## D4 渲染 GL（2 真 / 1 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `asset.rs:124` vs `ui.rs:93` — FX_VOLUME 默认 100 而 Ui.volume 默认 70；首帧 `set_ui_fx`（wgpu_thread.rs:233）前音量滑块显示 100 与实际 70 不符 | P3 | 真问题 |
| D4-02 | `asset.rs:791` — 音量滑块读 FX_VOLUME（渲染线程每帧从 board_snapshot 同步），播放读 u.volume（锁内）；两个异步真值源，调音量后首帧可能显示旧值 | P3 | 真问题 |
| D4-03 | `asset.rs:779-821` — 怀疑声音设置开关蓝/灰行号错位致活 UI 错字 | — | 撤回误报：ROUND_17 W-02 逐行 alpha bbox 已核对 Sound/BtnSound/Volume/确定/取消全一致 |
| D4-04 | `asset.rs:780,784` — 开关状态走 FX_* atomic，与 D4-02 同源异步 | — | 跨域重复：归 D4-02 主域 |
| D4-05 | `asset.rs:1147` — 测试默认 volume=100 与 ui.rs:93 默认 70 分叉 | — | 跨域重复：归 D4-01 主域 |
| D4-06 | `asset.rs:755-806` — 声音设置 5 控件几何 datah_001 已对齐 | — | 跨域重复：正面核验，无 NEW |
| D4-07 | `wgpu_thread.rs:231-233` — 每帧 set_ui_fx(FX_VOLUME) 与音频线程非同步 | — | 跨域重复：归 D4-02 |
| D4-08 | `asset.rs:108` — UiFx 全局 atomic 快照多字段非原子组（↔ROUND_24 D1-01 撕裂快照同类） | — | 跨域重复 |
| D4-09 | `render/gpu.rs:550` — SoundText 纹理在 GPU 显示列表 | — | 跨域重复：正面核验 |
| D4-10 | `asset.rs:820-821` — 开关"开/关"字行选择 | — | 跨域重复：ROUND_17 已核 |

## D5 事件规则（4 真 / 1 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `jni.rs:980` — OnEvent 在出厂 `dec_rs` 仅 native 声明、无 invoke（全树 `->OnEvent` 仅命中 C 树 dec_dual/dec_full）；win/lose/draw/over/start/select/close 7 个 WAV 生产链不可达，F-05"已修"缺生产者侧 | **P2** | 真问题（本轮新增生产者侧实证，F-05 下游残留） |
| D5-02 | `jni.rs:947-953` — OnTimer 同一 tick 先播 AI 音（:948）再 `drain_pending_player_cell`（:941→:915）触发玩家音，两音叠加无串行/节流 | P3 | 真问题 |
| D5-03 | `evt.rs:251-253` — `sfx_for_name` 把 `Junqi.GameOver`/`Junqi.Over` 一并归 "draw"，over.wav 虽内嵌但永不使用 | P3 | 真问题 |
| D5-04 | `jni.rs:990-993` — OnEvent 终局名（BlueWin/Draw）`code_for_event_name` 返回 None，不计入 EventCounter；即便接线，终局统计仍缺失 | P3 | 真问题 |
| D5-05 | `evt.rs:237` — 怀疑 `Ev::Mine => "move"` 与原版挖雷音不符 | — | 撤回误报：C evt55_sfx.c 逐名 Junqi.Move→move，ROUND_05 D7-08 已核 |
| D5-06 | `evt.rs:237` — EV_MINE 名级=EV_MOVE 同名不同码（↔ROUND_02/04/05 D5-08/09/11） | — | 跨域重复 |
| D5-07 | `evt.rs:230-240` — sfx_for_code 无 C 真值源（↔F-15） | — | 跨域重复 |
| D5-08 | `sfx.rs:61` — 终局 WAV 不可达（↔ROUND_05 D1-12 记下游，本轮 D5-01 为生产者侧新证据） | — | 跨域重复：归 D5-01 |
| D5-09 | `jni.rs:68` — 音量锁外播放（↔ROUND_05 D3-02） | — | 跨域重复 |
| D5-10 | `jni.rs:878` — Flip 事件硬编码单一事件音 | — | 跨域重复：正面核验与 7 码链一致 |

## D6 交付物包管理（1 真 / 2 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `rebuild_rust_apk.sh:82-84` — STORE 后置校验只查 `.so/.arsc` 未压缩，无"14 WAV 字节真编入 so"的交付物级校验；WAV 源被替换后 APK 门禁仍绿 | P3 | 真问题 |
| D6-02 | `assets/wav/` — 怀疑 14 WAV 未入库致 clone 后构建失败 | — | 撤回误报：`git ls-files .../assets/wav/` = 14 文件全跟踪 |
| D6-03 | `.gitignore:31` — 怀疑 `.gitignore` 排除 *.wav | — | 撤回误报：无 wav 规则（仅 `course_unidbg/assets/`） |
| D6-04 | `sfx.rs:69` — 硬编码 `/data/user/0/...`（↔ROUND_02~19 D6-03 持续） | — | 跨域重复 |
| D6-05 | `SPEC_BUSINESS.md:18` — 14 vs 18 WAV 口径分叉 | — | 跨域重复：已知诚实边界 |
| D6-06 | `dist/MANIFEST.md` — 无 so 内嵌 WAV 校验 | — | 跨域重复：归 D6-01 |
| D6-07 | `asset.rs:284` — sound_text_atlas.png include_bytes | — | 跨域重复：正面核验 |
| D6-08 | `rebuild_rust_apk.sh:65-81` — STORE/zipalign | — | 跨域重复：ROUND_15 正面核验 |
| D6-09 | `assets/wav/` — 14 文件实存 | — | 跨域重复：ROUND_05 W-02 撤回 |
| D6-10 | `sfx.rs:2` — "200K" 约数 | — | 跨域重复：归 D3-04 |

## D7 翻译忠实度（2 真 / 1 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `SPEC_BUSINESS.md:163-166` vs `sfx.rs:69` — C 三路径优先级（getFilesDir / APK assets / `/data/local/tmp`）Rust 仅单一硬编码 cache 写；源选择行为分叉（Rust 方案更简，但非逐行为对齐） | P3 | 真问题 |
| D7-02 | `SPEC_BUSINESS.md:152` vs `jni.rs:947-948` — C `sfx_game_over(stage,winner)` 三分支结局音；Rust 无 winner 参数入口，终局音仅靠未接线的 OnEvent 名级链 | P3 | 真问题 |
| D7-03 | `evt.rs:243-256` — 怀疑 sfx_for_name 与 C evt55_sfx.c 逐名分叉 | — | 撤回误报：ROUND_05 D7-08 / W-01 已逐名核对全等 |
| D7-04 | `evt.rs:230-240` — sfx_for_code 无 C 源（↔F-15） | — | 跨域重复 |
| D7-05 | `sfx.rs:99` — 音量线性映射 vs C AudioManager 缩放（↔ROUND_05 D5-03） | — | 跨域重复 |
| D7-06 | `ui.rs:207` — 无 sfx_sound_save（↔F-14） | — | 跨域重复 |
| D7-07 | `evt.rs:251-253` — Over→draw | — | 跨域重复：归 D5-03 主域 |
| D7-08 | `sfx.rs:69` — 单路径 vs C 三路径 | — | 跨域重复：归 D7-01 |
| D7-09 | `SPEC_HUMAN_PLAY.md:327` — "按名匹配 14 WAV" vs 生产按码（↔ROUND_05 D3-01） | — | 跨域重复 |
| D7-10 | `jni.rs:980` — OnEvent 未接线 | — | 跨域重复：归 D5-01 |

## D8 git 卫生与规范（1 真 / 1 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `sfx.rs:7-25` — 14 个 WAV 以 include_bytes 编进 so，属二进制事实源但无哈希基准（MANIFEST 只记 APK/so md5），资源替换不触发门禁 | P3 | 真问题 |
| D8-02 | `git status --short` — 怀疑有音频相关未提交源码改动 | — | 撤回误报：仅两条未跟踪审计指令文件，无源码改动 |
| D8-03 | `assets/wav/` — 14 文件全跟踪 | — | 跨域重复：归 D6-02 |
| D8-04 | `FIX_QUEUE.md:36-38` — F-13/F-14/F-15 音频项长期待修 | — | 跨域重复 |
| D8-05 | `.git/hooks/pre-commit` — 只校验三处哈希（↔ROUND_24 D8-01） | — | 跨域重复 |
| D8-06 | `rev64/tools/install_hooks.sh` — clone 不自动装（↔ROUND_24 D8-02 / F-24） | — | 跨域重复 |
| D8-07 | `ROUND_ANGLES.md` / `SUBAGENT_INSTRUCTIONS.md` 未跟踪 | — | 跨域重复：审计指令文件，非生产，不判 |
| D8-08 | `sfx.rs:1` — 头注"对齐 C"无 git 溯源门禁 | — | 跨域重复：归 D7 |
| D8-09 | `assets/wav/` — 无 LFS | — | 跨域重复：正面（178KB 无需 LFS） |
| D8-10 | `log.rs` — setprop 写探针文件（↔ROUND_24 D1-05） | — | 跨域重复 |

## D9 正向业务对齐（4 真 / 1 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `jni.rs:1140-1143` — BtnSound 仅门控主菜单 "pop"；难度弹窗/游戏设置/声音设置/复盘/☰ 菜单等其余按钮全无按键音，datah_001 BtnSound 业务覆盖不全 | **P2** | 真问题 |
| D9-02 | `jni.rs:1321` — sound_on 切换只改状态，已 `start()` 的 MediaPlayer 不 stop/release；用户点"关"后当前音仍播完 | P3 | 真问题 |
| D9-03 | `jni.rs:1329-1333` — volume 切换只改状态，不影响在播 MediaPlayer 的 setVolume（该值仅在 play 入口读取） | P3 | 真问题 |
| D9-04 | `jni.rs:999` vs `:69` — OnEvent 自带一份音量读取 + sfx::play，与 play_sfx_with_env 重复实现；未来音量门控改动只改一处即分叉 | P3 | 真问题 |
| D9-05 | `jni.rs:61` — 怀疑 sound_on=false 后走子仍播音效 | — | 撤回误报：`if !sound_on { return; }` 门控成立 |
| D9-06 | `ui.rs:56` — 音量路由注释落后 | — | 跨域重复：归 D3-02 |
| D9-07 | `jni.rs:1142` — MotionEvent 作 context（↔ROUND_07 D1-N1） | — | 跨域重复 |
| D9-08 | `ui.rs:207-209` — 音效设置无持久化（↔F-14，归 D3-03） | — | 跨域重复 |
| D9-09 | `evt.rs:254` — 43 非核心名兜底 move 音 | — | 跨域重复：已知诚实边界 |
| D9-10 | `jni.rs:1325` — BtnSound 开关无即时试听 | — | 跨域重复：归 D9-01 |

## D10 真机与设备侧（3 真 / 1 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `sfx.rs:70` — WAV 写 cache 失败仅 `return false`，无诊断属性/日志；真机 SELinux 拒写 cache 时全链静默无声且无定位信号 | P3 | 真问题 |
| D10-02 | `jni.rs:681-687` — OnCreate 保存 G_ACTIVITY global ref 失败仅清异常继续；此后 audio play 因 `act==0` 永久静默，无降级提示 | P3 | 真问题 |
| D10-03 | `jni.rs:364` — `run_test_hooks` 无音频判据钩子（对照 dumpseq/mutualtest），真机无法只读验证某音效是否触发/音量值 | P3 | 真问题 |
| D10-04 | `sfx.rs:70` — 怀疑真机 cache 路径因 SELinux 不可写 | — | 撤回误报：静态审计无设备实测，不能坐实；只记 D10-01 缺诊断，不升级为实测问题 |
| D10-05 | `sfx.rs:69` — 硬编码 user 0（↔D6-03） | — | 跨域重复 |
| D10-06 | `jni.rs:1322,1326,1333` — jq.popup_act 真机拒写 jq.*（↔F-23） | — | 跨域重复 |
| D10-07 | `log.rs` — setprop 每次写文件（↔ROUND_24 D1-05） | — | 跨域重复 |
| D10-08 | `rust_all.sh` — 无 sfx 设备判据 | — | 跨域重复：归 D10-03 |
| D10-09 | `sfx.rs:132` — 桌面 play stub 恒 false，桌面门禁无法覆盖生产播放（↔ROUND_15 D2-N2 同类） | — | 跨域重复 |
| D10-10 | `jni.rs:980` — OnEvent 未接线，设备侧更无从验证终局音 | — | 跨域重复：归 D5-01 |

---

## 核验结论（音频链路重点问题逐条回答）

1. **OnEvent 是否真有生产者？** —— 否。全树 `->OnEvent` 仅命中 C 树（`dec_dual` / `dec_full` 的 `com/cnvcs/App$BtStart.smali`），出厂 `dec_rs`（`com.qwsaeda`）只有 `App.smali:65` 的 native 声明，无任何 invoke。F-05 "事件分发已修"只完成 native 侧，生产者侧缺失 → win/lose/draw/over/start/select/close 7 个 WAV 在正向 app 生产中不可达（D5-01）。
2. **setVolume 异常清理是否到位？** —— 是。`sfx.rs:100-102` 检查 `ok_vol` 并走 `fail` 闭包（ROUND_05 D1-01 修复生效），pending 异常不会带入 `start()`。
3. **MediaPlayer 失败路径 release 是否完整？** —— 是。`sfx.rs:86-90` fail 闭包覆盖 setDataSource/prepare/setVolume/start 四条失败，`:113-122` 覆盖入池失败（ROUND_13/15 修复生效）。
4. **WAV 判据是否同源？** —— 部分。`wav_bytes` 已提到模块级且判据真调它（ROUND_15 D2-N2 已修）；但只验 `len()>44` 不验 RIFF 头（D2-02），音量判据自复制公式（D2-01）。
5. **14 WAV 是否全覆盖？** —— 是（文件与 match 臂均齐，ROUND_05 W-02 / ROUND_15 D2-N2 已核），但生产可达仅 7 码 + pop = 8 个，其余受 D5-01/D5-03 影响不可达。
6. **音效设置是否持久化？** —— 否。`ui.rs:207-209` `settings_confirm` 仅切屏，F-14 长期待修；SPEC_BUSINESS:167-171 声称的 g_sound_on 落盘在 Rust 侧不存在。
7. **WAV 并发覆盖是否有风险？** —— 无。F-13 观察项成立：所有 `play()` 调用点（OnTouch/OnTimer/OnEvent）在主线程 Handler 串行，`sfx.rs:63-68` 注释实证；同名 WAV 字节同源，重写内容恒等。

## Top P0

本轮无 P0（静态审计，未连设备、无崩溃/数据丢失级实测证据）。

次优先（按 P 级 + 影响面）：
1. **P2 — D5-01**：为 OnEvent 接上真实生产者（或在 SPEC 中把 7 个终局/UI WAV 明确降级为"仅事实源"），消除 F-05 "已修"与生产不可达的矛盾。
2. **P2 — D9-01**：把 BtnSound 门控从主菜单单一 "pop" 扩展到所有 UI 按钮（难度/设置/复盘/☰），或在规格中明确 BtnSound 的覆盖范围边界。
3. **P3 — D2-01/D2-02**：音量判据改为调用生产映射函数；WAV 判据补 RIFF/WAVE/fmt 头校验。

## 方法论沉淀

- **生产者侧补盲**：前 24 轮音频审计集中在 native 播放/映射/异常/释放，本轮换到"Java 是否真的调用导出"——`->OnEvent` 全树 grep 是决定性证据，把 F-05 的"native 已修"与"生产不可达"两个口径分离。
- **判据同源性延续**：沿用 ROUND_15 D2-N2 的思路，本轮在音量映射（`volume_mapping_linear` 自复制公式）和 WAV 头（`len()>44`）两处发现同型弱判据。
- **去重纪律**：sfx 音频是 24 轮高频主题，本轮 62 条跨域重复全部标出原轮次/F 编号（D6-03 硬编码路径、F-13 并发、F-14 持久化、F-15 交叉门禁、ROUND_13/15 release 修复等），不重复计真问题；12 条撤回均写明读码证伪理由，5 条真问题之外不硬凑。
- **工作树**：审计结束 `git status --short` 仅两条未跟踪审计指令文件，未改生产代码、未 build/test、未连设备。

---

候选总数=100，真问题=26/撤回=12/跨域重复=62/未开域=0。
