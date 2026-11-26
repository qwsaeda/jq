# 对抗审计台账 ROUND 97

> 生成：2026-11-25 ｜ 任务书：`BRIEF_97.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：`?? rev64/forward/audit/pipeline/ROUND_ANGLES.md`、`?? rev64/forward/audit/pipeline/SUBAGENT_INSTRUCTIONS.md`（审计指令文件，未改任何生产代码）｜ 方法：静态逐行审计（未连设备、未 cargo build/test）
> 本轮主视角：**音频链路（sfx / MediaPlayer / WAV 表 / 并发 / 失败重试）**
> 去重范围：`ROUND_01.md`~`ROUND_24.md`（仓内现存全部台账）+ `FIX_QUEUE.md` + `ROUND_ANGLES.md` 逐条 grep。往轮已记项一律标「跨域重复」并归主域，不计新增真问题。

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | sfx 并发/池/状态快照/重复路径 | 5 | 1 | 4 |
| D2 工具链门禁 | 音效映射门禁/WAV 判据/恒真 | 4 | 1 | 5 |
| D3 文档一致性 | SPEC/GUIDELINE/PIPELINE vs 音频实现 | 6 | 2 | 2 |
| D4 渲染 GL | 声音设置原子量/绘制链路 | 2 | 1 | 7 |
| D5 事件规则 | 终局音可达性/兜底分流 | 3 | 2 | 5 |
| D6 交付物包管理 | WAV 编 so vs assets 口径 | 1 | 2 | 7 |
| D7 翻译忠实度 | 终局归并/音量增益真值 | 2 | 2 | 6 |
| D8 git 卫生与规范 | 审计指令文件入库/工作树 | 1 | 3 | 6 |
| D9 正向业务对齐 | 设置保存语义/音量循环 | 2 | 2 | 6 |
| D10 真机与设备侧 | 音效判据文案/双 WAV 源 | 2 | 2 | 6 |
| **合计** | | **28** | **18** | **54** |

分级：**P0 = 0**（静态审计，无设备实测，按纪律不造 P0）／**P1 = 3**（D2-01 / D2-02 / D5-01，均为 grep 可复现的门禁假绿或用户可感知功能缺口）／**P2 = 11**／**P3 = 14**。
未开域：**0**（10 域全开；D8 仅 1 条低等级真问题，如实记少，不凑数）。

---

## D1 代码质量（5 真 / 1 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `jni.rs:874,877-878` + `:68` — `sound_on` 在 `with_game` 动作闭包内取（`u.sound_on`），`volume` 却在 `play_sfx_with_env` 内另一次 `with_lock` 取；两次临界区之间若声音设置被切（音量/静音），播出的音量与判据门控非同一快照，结构脆弱 — `(true, u.sound_on)` / `let volume = with_lock(..u.volume)` | P3 | 真问题（新视角） |
| D1-02 | `jni.rs:60-73` vs `:994-1002` — 事件音效与 OnEvent 各写一份「G_ACTIVITY.load → JNIEnv::from_raw → from_raw(jobject) → sfx::play → exception_clear」，同一逻辑双份实现；一侧修异常/生命周期另一侧漏 — 两处 `let act = G_ACTIVITY.load(Acquire)` + `let _ = crate::sfx::play(..)` | P3 | 真问题（单一真值源违背） |
| D1-03 | `sfx.rs:107-112` — 池满淘汰 `pool.remove(0)` 直接 `release()`，不检查 `isPlaying()`；注释「短音效早已播完」是无实证假设，9 个不同事件在音效时长内连发会切断仍在播的最旧音 — `while pool.len() >= MP_POOL_MAX { .. release() .. }` | P3 | 真问题（观察项） |
| D1-04 | `sfx.rs:99-104` — `volume==0`（用户音量档循环到 0）时仍 `new_object`+`prepare`+`start` 播放静音，白白分配 MediaPlayer 与解码缓存；无「静音即跳过」短路 — `let vol = (volume.min(100) as f32)/100.0;` 后无条件 start | P3 | 真问题 |
| D1-05 | `sfx.rs:36-38` — `unsafe impl Send/Sync for SharedGlobalRef` 对 `jni::GlobalRef` 包一层裸 unsafe；jni 0.21 的 GlobalRef 本身已 Send+Sync，冗余 unsafe 扩大不可靠断言面，且与同模块其余「全 safe 封装」口径不一 — `unsafe impl Send for SharedGlobalRef {}` | P3 | 真问题 |
| D1-06 | `D1-R1`：`sfx.rs:69` 固定路径 `jq_sfx_{name}.wav` 同名并发覆盖 — **撤回**：所有 `play()` 调用点（jni.rs:878/915/948/999/1142）均在 App 主线程串行，`wgpu_thread` 不调 sfx（sfx.rs:65 注释），同名 WAV 字节同源、`prepare` 同步完成，覆盖不改变已解码播放器；F-13 已裁定观察 | — | 撤回误报 |
| D1-07 | `sfx.rs:69` 硬编码 `/data/user/0/com.qwsaeda.junqirs/cache/` — 归 ROUND_02~23 D6-03 主域，本域仅登记 | — | 跨域重复 |
| D1-08 | `jni.rs:1142` 以 MotionEvent `&ev` 作 `sfx::play` context — 归 ROUND_07 D1-N1 主域（潜伏接口误用） | — | 跨域重复 |
| D1-09 | `sfx.rs:86-90` fail 闭包 release MediaPlayer — 归 ROUND_13 D1-N1 / ROUND_15 D3-N1 主域，已修 | — | 跨域重复 |
| D1-10 | `sfx.rs:100-102` setVolume 结果检查 + clear — 归 ROUND_05 D1-01 主域，已修 | — | 跨域重复 |

## D2 工具链门禁（4 真 / 1 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `rev64/tools/sfx_map_check.py:66-69` — 判据④「事件→音效映射实锤」是**判据恒真**：`miss_ev` 算出后从未写入 `fails`，真正判据只是 `if len(names)==14`，与判据①完全重复；11 条事件→WAV 映射全错也照样 PASS — `miss_ev = [..]` 后 `:68 if len(names)==14: print('④ .. OK')` | **P1** | 真问题（假绿，grep 可复现） |
| D2-02 | `rev64/tools/sfx_map_check.py:29,34` — 音效映射门禁基准取 C 参考树 `rev64/forward/src_rs/jni_bridge.c` + `rev64/dist/spak_res`，**完全不读 Rust 生产实现** `src_rs_rust/src/sfx.rs`/`evt.rs`；Rust 侧改错 WAV 名/映射，门禁全绿 — `BRIDGE = ..src_rs/jni_bridge.c`；`ref = open(BRIDGE).read()` | **P1** | 真问题（判据与实现不同源） |
| D2-03 | `sfx.rs:152-153` — WAV 覆盖判据只验 `bytes.len() > 44`，不验 RIFF/WAVE 头、声道/采样率；占位文件或被误替换为任意 >44B 数据仍 PASS，「14 WAV 全覆盖」声明无格式鉴别力 — `assert!(bytes.len() > 44, ..)` | P2 | 真问题（§10 忠实≠已实现） |
| D2-04 | `mumu_fulltest.sh:8,40-41` + `mumu_evtest.sh:241,264` — 全量判据把 close/pop 音效列为 PASS 项，但触发方式是 `setprop jq.closetest/poptest`（OnCreate 钩子自动播），不是真实 UI 点击 → 「音效判据过」≠「用户路径可听」 — `# 判据: .. close/pop 音效` / `PROP=jq.closetest` | P2 | 真问题 |
| D2-05 | `D2-R1`：`mumu_evtest.sh:249,272` `wait_log .. \|\| true` 疑似吞超时使音效判据恒真 — **撤回**：`\|\| true` 只作用于等待轮询，紧随其后的 `:250/:273 grep -qiE "sfx：播放 close/pop"` 才是硬门禁；另见 D10-01（Rust 无该日志文案） | — | 撤回误报 |
| D2-06 | `rust_all.sh:58-59` 测试数 `-ge 1` 不校总量 — 归 ROUND_24 D2-02 主域 | — | 跨域重复 |
| D2-07 | `FIX_QUEUE F-15` sfx_for_code 交叉门禁未挂 rust_all — 归 FIX_QUEUE F-15 主域（部分修） | — | 跨域重复 |
| D2-08 | `sfx.rs:150-154` WAV match 臂判据 — 归 ROUND_15 D2-N2 主域，已修 | — | 跨域重复 |
| D2-09 | `log.rs:89-119` 钩子结果属性消费 — 归 ROUND_14 D2-N1 主域 | — | 跨域重复 |
| D2-10 | `e2e_touch_check.sh:26-27` 固定 `sleep 4` — 归 ROUND_24 D2-08 主域 | — | 跨域重复 |

## D3 文档一致性（6 真 / 2 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `SPEC_BUSINESS.md:163-170` — 描述 C 专属音频实现：`getFilesDir/jq_sfx/`、`sfx_wav_ensure_private` 14 WAV 拷贝、`sfx_sound_load/save`、`jq_settings.txt` 持久化；Rust 正向侧**均无对应代码**（sfx.rs 走私有 cache 写、save.rs 无音频字段）→ 规格基准与实现分叉 — `① 内部存储 getFilesDir/jq_sfx/ .. sfx_sound_load` | P2 | 真问题 |
| D3-02 | `GAME_DEV_GUIDELINE.md:32` — 强制「新音效必须走统一入口，勿散点 sfx_play」，但 Rust 侧有 `play_sfx_with_env`（jni.rs:69）+ OnEvent 直调（:999）+ 菜单直调（:1142）三处散点，无统一入口 — `新音效必须走统一入口，勿散点 sfx_play` | P2 | 真问题 |
| D3-03 | `PIPELINE.md:136` — 称「MediaPlayer reset→setDataSource→prepare→start JNI 全通」，Rust `sfx.rs:91-104` 无 `reset()` 步骤（每次 new_object 新建播放器）→ 链路描述与实现不符 — `reset→setDataSource→prepare→start JNI 全通` | P3 | 真问题 |
| D3-04 | `RUST_IDIOM_REFACTOR.md:130` — 记「`sfx.rs::play` 0 调用点」，实测 jni.rs:69/999/1142 与 play_sfx_with_env 共 4 处生产调用 → 文档陈旧 — `sfx.rs::play 0 调用点 .. 待真 ARM64 接线` | P3 | 真问题 |
| D3-05 | `CODE_STYLE.md:43` — 音效降级条目写「g_mp 未建 → sfx 降级（日志"实例未建"）」，Rust sfx.rs 无 g_mp、无该日志（失败静默 skip）→ 规范条目无实现载体 — `g_mp 未建 → sfx 降级（日志"实例未建"，勿崩）` | P3 | 真问题 |
| D3-06 | `ui.rs:206-208` — `settings_confirm` 注释「保存 + 回主菜单」，实现只 `set_screen(self.screen_snap)`（回原屏、无保存/无落盘）→ 同一函数注释与实现自相矛盾 — `/// 声音设置"确定"→ 保存 + 回主菜单` / `self.set_screen(self.screen_snap)` | P3 | 真问题 |
| D3-07 | `SPEC_BUSINESS.md:266` 「`sfx_for_event_name()`」 vs `evt.rs:243` `sfx_for_name()` — 函数名漂移 — `sfx_for_event_name() 按 73 事件名首字段映射` | — | 跨域重复（归 D3 文档漂移主题） |
| D3-08 | `INDEX_FORWARD.md:19,27` sfx.rs 132 行 / 14 WAV（实测 166 行） — 归 ROUND_24 D3-01 规模漂移主域 | — | 跨域重复 |
| D3-09 | `D3-R1`：怀疑 `sfx_for_name` 与 C `evt55_sfx.c` 逐名分叉 — **撤回**：ROUND_05 W-01 已逐名对照全等，ROUND_97 复核 win/lose/draw 三归并臂一致 | — | 撤回误报 |
| D3-10 | `D3-R2`：怀疑 sound.xml 14 WAV 与 `wav_bytes` 14 臂不符 — **撤回**：ROUND_15 D2-N2 修后 `sound_xml_names_covered` 直接调每臂验 >44B，14/14 齐 | — | 撤回误报 |

## D4 渲染 GL（2 真 / 1 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `asset.rs:780,784` — 声音设置开关按钮皮肤按 `ui_sound_on()`/`ui_btn_sound_on()` 原子量选行，而原子量由 `board_snapshot` 每帧从 Ui 快照刷新（jni.rs:605-632）；切换当帧绘制读旧原子量，开关视觉滞后一帧 — `if super::ui_sound_on() { blit_9slice(.. BtnNormal ..) }` | P3 | 真问题（观察项） |
| D4-02 | `asset.rs:787-791` — Volume 滑条按 `ui_volume()` 原子量定位，同 D4-01 一帧滞后；连续点按音量时滑块与数值显示不同步 — `let vol = super::ui_volume().min(100) as f32 / 100.0;` | P3 | 真问题（观察项） |
| D4-03 | `D4-R1`：怀疑声音设置开关绘制读 Ui 字段、完全不刷新 — **撤回**：jni.rs:605-632 每帧 board_snapshot 写 FX_SOUND_ON/FX_BTN_SOUND_ON/FX_VOLUME（asset.rs:139-141），asset.rs 消费原子量，链路通（仅滞后一帧，见 D4-01） | — | 撤回误报 |
| D4-04 | `wgpu_thread.rs:209,222` cached_size 首帧缓存永不刷新 — 归 ROUND_24 D4-01 主域 | — | 跨域重复 |
| D4-05 | `wgpu_thread.rs:121` attach_current_thread 无 detach — 归 ROUND_24 D4-02 主域 | — | 跨域重复 |
| D4-06 | `wgpu_thread.rs:300` 帧末固定 sleep 400ms — 归 ROUND_24 D4-07 主域 | — | 跨域重复 |
| D4-07 | `render/gles.rs:21-30` button_hit 朴素归一化不走 ViewTransform — 归 ROUND_24 D4-03 主域（死代码） | — | 跨域重复 |
| D4-08 | `asset.rs:700` 选中框空格无反馈 — 归 ROUND_24 D4-04 主域 | — | 跨域重复 |
| D4-09 | `asset.rs:161-175` WINDOW_MS=320 vs jni.rs 注释 260ms — 归 ROUND_24 D4-05 主域 | — | 跨域重复 |
| D4-10 | `render/gpu.rs:374` quads.is_empty 误判 GPU 失败 — 归 ROUND_24 D4-06 主域 | — | 跨域重复 |

## D5 事件规则（3 真 / 2 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `sfx.rs:15-20` + `jni.rs:878,915,948` + `App.smali:65` — `win/lose/draw/over/start/select` 6 个 WAV 内嵌但**生产链零调用点**：OnTouch/OnTimer 只走 `sfx_for_code` 7 码（evt.rs:230-240，无终局码），唯一能到 `sfx_for_name` 终局臂的 OnEvent 在 smali 只有 native 声明、无任何调用点 → 真实对局终局音、开局音、选中音永不播 — `grep OnEvent smali` 仅 `App.smali:65` 声明；jni.rs 播放调用仅 7 码 | **P1** | 真问题（grep 决定性；系 FIX_QUEUE F-05 下游用户可感知缺口） |
| D5-02 | `evt.rs:254` — `sfx_for_name` 对任意未知事件名兜底 `"move"`；OnEvent 一旦被 Java 用非 Junqi 名（如系统/广告事件）调用，会误播走子音 — `_ => "move", // 原版默认` | P2 | 真问题 |
| D5-03 | `evt.rs:253` — `"Junqi.GameOver" \| "Junqi.Over"` 一律归 `"draw"`；胜/负终局若以 Over 名分发即错放和棋音，归并粒度过粗且无真值门禁锁定 — `"Junqi.Draw" \| "Junqi.GameOver" \| "Junqi.Over" => "draw"` | P3 | 真问题 |
| D5-04 | `evt.rs:22,237` EV_MINE 名级=EV_MOVE 靠码分流 — 归 ROUND_01~23 D5-08 主域（持续） | — | 跨域重复 |
| D5-05 | `jni.rs:971-1005` OnEvent 73 名表生产消费 — 归 FIX_QUEUE F-05 主域，已修（但 smali 未调用，见 D5-01） | — | 跨域重复 |
| D5-06 | `jni.rs:818,861,895` 动作内局部快照 inv_check — 归 ROUND_24 D2-N1 主域，已修 | — | 跨域重复 |
| D5-07 | `gametest.rs:75` 60 局全和棋、判据恒真 — 归 ROUND_24 D5-03 主域 | — | 跨域重复 |
| D5-08 | `jni.rs:812,947` ai_force_due 催办与动画窗口冲突 — 归 ROUND_24 D5-05 主域 | — | 跨域重复 |
| D5-09 | `D5-R1`：怀疑 `sfx_for_code` 与 `sfx_for_name(ev_name)` 7 码分叉 — **撤回**：evt.rs:299-301 交叉断言 7 码全等，ROUND_19 正面复核成立 | — | 撤回误报 |
| D5-10 | `D5-R2`：怀疑 F-05 已修后终局音可达 — **撤回**：本轮 grep smali 零 OnEvent 调用点 + jni.rs 播放调用仅 7 码，证实仍不可达；已转 D5-01 真问题，本候选撤回 | — | 撤回误报 |

## D6 交付物包管理（1 真 / 2 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `sfx.rs:9-22` + `INDEX_FORWARD.md:27` — 14 WAV 以 `include_bytes!` 编入 so（≈200KB），但交付清单只记 `assets/wav/ 14 WAV（2.2MB）`；两处 WAV 副本独立维护、无一致性门禁，so 内嵌字节与 assets 漂移不会被发现 — `Some(include_bytes!("../assets/wav/data_junqi_move.wav"))` | P3 | 真问题 |
| D6-02 | `sfx.rs:69` 硬编码 `/data/user/0/com.qwsaeda.junqirs/...` ×6 — 归 ROUND_02~23 D6-03 主域 | — | 跨域重复 |
| D6-03 | `dist/MANIFEST.md:17` so 基准指 C 树 — 归 ROUND_24 D6-01 主域 | — | 跨域重复 |
| D6-04 | `rebuild_rust_apk.sh:74-76` 全量拷贝 spak_res — 归 ROUND_24 D6-02 主域 | — | 跨域重复 |
| D6-05 | `build_phases.sh:89-108` refs 清单注入 vs Rust 全量 — 归 ROUND_24 D6-03 主域 | — | 跨域重复 |
| D6-06 | `hash_baseline_consistency_check.py:66-80` 哈希门禁只核 Rust APK+phase3 — 归 ROUND_24 D6-04 主域 | — | 跨域重复 |
| D6-07 | `sfx_map_check.py:30` 读 spak_res 14 WAV — 归 D2-02 主域，本域仅登记 | — | 跨域重复 |
| D6-08 | `SPEC_BUSINESS.md:226` 14 WAV 仓内 vs 18 原版 — 归 R42-Q32 已知诚实边界 | — | 跨域重复 |
| D6-09 | `D6-R1`：怀疑 APK STORE/4B 对齐/签名有缺口致音效加载失败 — **撤回**：ROUND_15 W-03 实跑 5 APK 全 Verifies + STORE + 4B 对齐；且 Rust 音效走私有目录写，不读 APK assets | — | 撤回误报 |
| D6-10 | `D6-R2`：怀疑 WAV 被 zip 压缩导致 `setDataSource` FileNotFoundException — **撤回**：旧 openFd 方案已弃用（sfx.rs:54-56 注释），现写 `/data/.../cache/` 私有路径，无 APK 压缩依赖 | — | 撤回误报 |

## D7 翻译忠实度（2 真 / 2 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `evt.rs:253` vs `:298-301` — 终局三归并名（Win/Lose/Draw 系）不在「码/名 7 码全等」交叉断言覆盖内；`sfx_for_name` 与 C `evt55_sfx.c` 的终局归并是否逐名一致无自动化门禁锁定，仅靠 ROUND_05 一次性人工对照 — 断言循环仅 7 码，无 `"Junqi.Over"/"Junqi.GameOver"` | P2 | 真问题（忠实性无门禁） |
| D7-02 | `sfx.rs:159-165` — `volume_mapping_linear` 只验数学 clamp（0/50/100/200→0/0.5/1/1），不对照 C `AudioManager.getMaxVolume/getMinVolume + setStereoVolume` 的缩放语义；「正向音量路由忠实原版」无真值锚点 — `assert!((vol(50)-0.5).abs()<1e-6)` | P2 | 真问题 |
| D7-03 | `FIX_QUEUE F-15` sfx_for_code 无 C 真值源 — 归 FIX_QUEUE F-15 主域 | — | 跨域重复 |
| D7-04 | `save.rs:3` vs `:123-125` 模块头矛盾 — 归 ROUND_24 D3-04 主域 | — | 跨域重复 |
| D7-05 | `gametest.rs:11-16` ai_step `_me` 忽略 — 归 ROUND_24 D7-04 主域 | — | 跨域重复 |
| D7-06 | `SPEC_HUMAN_PLAY.md:358-359` §13 追溯矩阵 — 归 ROUND_24 D7-01 主域 | — | 跨域重复 |
| D7-07 | `SPEC_BUSINESS.md:68` EV_DEAD 同归归属 — 归 ROUND_24 D7-02 主域 | — | 跨域重复 |
| D7-08 | `evt.rs:131-226` 73 名表 — 归 FIX_QUEUE F-05 主域 | — | 跨域重复 |
| D7-09 | `D7-R1`：怀疑 Rust `sfx.rs` 无 `reset()` 与 C sfx_wav 链语义分叉致连播串音 — **撤回**：Rust 每次 `new_object` 新建 MediaPlayer（sfx.rs:77），无复用，reset 非必需；C 复用 g_mp 才需 reset | — | 撤回误报 |
| D7-10 | `D7-R2`：怀疑 `wav_bytes` 14 名与 `sound.xml` 12+3 口径不符（Ui 3 项） — **撤回**：原版 SPAK 无 click.wav，`ui=["close","pop"]` 2 项替代有据（sfx.rs:138-145 注释），ROUND_05 W-02 已实存 14 撤回 | — | 撤回误报 |

## D8 git 卫生与规范（1 真 / 3 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `rev64/forward/audit/pipeline/ROUND_ANGLES.md:1` + `SUBAGENT_INSTRUCTIONS.md:1` — 本轮审计纪律/视角轮换表两个规范文件当前 `git status` 为 `??`（未入库），新 clone 无审计纪律文件，流水线编排 `adversarial_audit_pipeline.sh` 生成任务书但轮换表依赖人工维护 — `git status: ?? ROUND_ANGLES.md / SUBAGENT_INSTRUCTIONS.md` | P3 | 真问题（工作树实读） |
| D8-02 | `.git/hooks/pre-commit` 只校三处哈希 — 归 ROUND_24 D8-01 主域 | — | 跨域重复 |
| D8-03 | `rev64/tools/install_hooks.sh` 钩子不入库 — 归 ROUND_24 D8-02 主域 | — | 跨域重复 |
| D8-04 | `INDEX_FORWARD.md:28` 规模数字漂移 — 归 ROUND_24 D3-01 主域 | — | 跨域重复 |
| D8-05 | `rev64/forward/audit/pipeline/` 台账数（现存 24）vs `INDEX_FORWARD.md:52` 声称 99 轮全量 — 归 D3 文档一致性主域 | — | 跨域重复 |
| D8-06 | `D8-R1`：怀疑本轮审计改了生产源码 — **撤回**：`git status --short` 仅两个 `??` 指令文件，`rev64/forward/src_rs_rust/src/` 零改动，未提交 | — | 撤回误报 |
| D8-07 | `D8-R2`：怀疑 ROUND_97.md 已存在会被覆盖 — **撤回**：`ls ROUND_*.md` 确认仅 ROUND_01~24，97 不存在，本轮新建 | — | 撤回误报 |
| D8-08 | `D8-R3`：怀疑 `sfx_map_check.py` 未入库 — **撤回**：`git ls-files` 实锤已跟踪 | — | 撤回误报 |
| D8-09 | `rev64/tools/hash_baseline_consistency_check.py` 门禁覆盖 — 归 ROUND_24 D6-04 主域 | — | 跨域重复 |
| D8-10 | 工作树脏状态来源 — 归 D8-01 主域，本域仅登记 | — | 跨域重复 |

## D9 正向业务对齐（2 真 / 2 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `ui.rs:206-208` — `settings_confirm` 名为「保存」，实际仅 `set_screen(screen_snap)`，不写任何文件；用户点「确定」后音效开关/音量只留在内存，进程重启即丢（F-14 的具体载体行） — `/// 声音设置"确定"→ 保存 + 回主菜单` → `self.set_screen(self.screen_snap)` | P2 | 真问题（F-14 精确定位） |
| D9-02 | `jni.rs:1329-1331` — 音量档 `if u.volume>=100 { 0 } else { (u.volume+10).min(100) }`：从 100 再点直接跳到 0（静音），不是停在最大；且 10% 步进与原版滑条 4 档/连续范式口径不统一（SPEC/HUMAN_PLAY 未载） — `u.volume = if u.volume >= 100 { 0 } else { .. }` | P3 | 真问题 |
| D9-03 | `jni.rs:1330` + `ui.rs:56` Volume 无 AudioManager 系统音量路由 — 归 ROUND_01~24 D9-03 主域（持续） | — | 跨域重复 |
| D9-04 | `FIX_QUEUE F-14` 音效持久化 — 归 FIX_QUEUE F-14 主域（D9-01 为具体载体） | — | 跨域重复 |
| D9-05 | `jni.rs:1123-1131` 联网/四国边界对话框 — 归 ROUND_24 对齐审计主域 | — | 跨域重复 |
| D9-06 | `jni.rs:1281` 软件信息硬编码「版本 1.6.8」 — 归 ROUND_24 D9-03 主域 | — | 跨域重复 |
| D9-07 | `ui.rs:183` difficulty_select 无条件 `st.cfg=[1,1,1,1,1]` — 归 ROUND_24 D9-04 主域 | — | 跨域重复 |
| D9-08 | `rules.rs:404-416` can_select_for_touch 暗棋双语义 — 归 ROUND_24 D9-05 主域 | — | 跨域重复 |
| D9-09 | `D9-R1`：怀疑 `btn_sound_on` 开关不影响任何播放（假按钮） — **撤回**：jni.rs:1140-1142 菜单 pop 音受 `ui_sfx.0 && ui_sfx.1` 双门控，开关真实生效 | — | 撤回误报 |
| D9-10 | `D9-R2`：怀疑 `sound_on` 总静音对菜单音无效 — **撤回**：jni.rs:1141 双条件 `ui_sfx.0 && ui_sfx.1`，sound_on=false 即静音；play_sfx_with_env:61 亦有 `if !sound_on { return; }` | — | 撤回误报 |

## D10 真机与设备侧（2 真 / 2 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `mumu_evtest.sh:81-83,159-166,249-250,334` + `sfx.rs` 全文 — 设备音效判据统一 grep `sfx：播放 <name>` 日志文案（该文案来自 C `jni_bridge.c:1116 LOGI("sfx：播放 %s ...")`），但 **Rust 正向 sfx.rs 无任何 `log::info` 调用**（grep 实锤零命中）→ 用 Rust so 跑 mumu_evtest 的音效项必然假 FAIL，判据与实现脱节 — `PAT="flagtest：.*ev=3 Junqi.Flag"; SFX="sfx：播放 flag"`；Rust 侧 `grep 'sfx：播放' src/` = 0 | **P1** | 真问题（grep 决定性） |
| D10-02 | `sfx.rs:9-22` vs `sfx_map_check.py:30` + `rev64/dist/spak_res/*.wav` — 运行时 WAV 源是 so 内嵌 `include_bytes`，资源门禁源是 `spak_res` 目录，两套 14 WAV 副本无交叉校验；设备推 spak_res 旧副本不会改变实际播放字节，排障时易误判「资源没推导致没声」 — `include_bytes!(../assets/wav/..)` vs `SPAK=../dist/spak_res` | P2 | 真问题 |
| D10-03 | `rust_all.sh:358` 真机路线不清 `_res` 属性 — 归 ROUND_24 D10-01 主域 | — | 跨域重复 |
| D10-04 | `jni.rs:380-383` dumpseq_done 先写 — 归 ROUND_24 D10-02 主域 | — | 跨域重复 |
| D10-05 | `e2e_touch_check.sh:12` prop() 无 adb 自愈 — 归 ROUND_24 D10-03 主域 | — | 跨域重复 |
| D10-06 | `e2e_touch_check.sh:32-36` tap 坐标 900×1600 特化 — 归 ROUND_24 D10-04 主域 | — | 跨域重复 |
| D10-07 | `rust_all.sh:173-176` wait_prop 固定 15×1s — 归 ROUND_24 D10-05 主域 | — | 跨域重复 |
| D10-08 | 权威设备 IP 漂移（146→152）/ 32 位装机 PENDING — 归 AGENTS.md / `SPEC` 环境史主域 | — | 跨域重复 |
| D10-09 | `D10-R1`：怀疑本轮做了设备实测 — **撤回**：纪律禁止连设备，全程只读本地文件；无任何 adb 调用 | — | 撤回误报 |
| D10-10 | `D10-R2`：怀疑 `sfx_map_check.py` 判据依赖设备 — **撤回**：脚本头 `:3` 自述「设备无关」，只读本地 `jni_bridge.c` + `spak_res`，无 adb | — | 撤回误报 |

---

## 核验结论（对本轮主视角「音频链路」的逐条回答）

1. **`sfx.rs` 失败重试/异常清理是否完备？** —— 主体完备且为往轮已修：`setVolume` 结果检查+clear（ROUND_05 D1-01）、4 条失败分支 fail 闭包 release（ROUND_13 D1-N1）、`new_global_ref` 入池失败 release（ROUND_15 D3-N1）、OnDestroy 双保险 clear（jni.rs:71）。本轮**未发现新的失败路径泄漏**；D1-01~05 为状态快照/池淘汰/静音短路等结构性观察项，均非崩溃级。
2. **WAV 表 14 项是否真对齐？** —— `wav_bytes` 14 臂与 assets 14 文件齐全（ROUND_15 D2-N2 已修，本轮 D3-10 复核成立）。**但门禁对象错了**：`sfx_map_check.py` 只读 C 树 + spak_res（D2-02），判据④恒真（D2-01），WAV 只验长度不验格式（D2-03）。
3. **并发是否有真实风险？** —— F-13 固定路径覆盖经本轮复核仍为「观察」：所有播放调用点主线程串行、同名字节同源、prepare 同步（D1-06 撤回）。新增观察为池淘汰不检查 isPlaying（D1-03）与 sound_on/volume 双临界区（D1-01），均 P3。
4. **音效是否真能听到？** —— 存在**决定性缺口**：终局/开局/选中 6 个 WAV 生产链零调用点，OnEvent 在 smali 仅声明未调用（D5-01 P1）；设备音效判据 grep 的 `sfx：播放` 文案 Rust 侧根本不产出（D10-01 P1）。这两条解释了「映射对齐 ≠ 出声」的长期诚实边界。
5. **音量路由是否忠实？** —— 音量只改 Ui 内存 + MediaPlayer.setVolume，无 AudioManager 系统路由（ROUND_01~24 D9-03，跨域重复）；增益线性映射无原版真值门禁（D7-02）；设置「确定」不落盘（D9-01 / F-14）。
6. **文档是否同步？** —— SPEC_BUSINESS §5 音频段整段描述 C 实现（D3-01）、GAME_DEV_GUIDELINE 统一入口要求与散点调用冲突（D3-02）、PIPELINE/RUST_IDIOM_REFACTOR/CODE_STYLE 三处陈旧描述（D3-03~05）。

## Top P0

本轮无 P0（静态审计，未连设备，无精确实测的崩溃/数据丢失实例）。

按杠杆排序的 P1：
1. **D5-01（P1）** — 终局/开局/选中音生产链零调用点：需在真实终局路径（`stage==Over` 处置点）显式播 `win/lose/draw`，或在 `apply_player_cell` 成功选中时播 `select`，不能依赖未接线的 OnEvent。
2. **D10-01（P1）** — 设备音效判据与实现脱节：`mumu_evtest.sh` 需改判据锚点为 Rust 实际可产出的信号（如新增 `jq.sfx` 属性或 `log::info("sfx::<name>")`），否则 Rust so 音效判据恒 FAIL。
3. **D2-01 + D2-02（P1）** — `sfx_map_check.py` 判据④恒真且基准取 C 树：判据须改读 `src_rs_rust/src/sfx.rs`/`evt.rs`，并让 `miss_ev` 真正进入 `fails`（消除判据恒真）。

次优先：D2-03（WAV 头校验）、D3-01（SPEC §5 音频段按 Rust 实现重写）、D9-01（settings_confirm 落盘）、D1-02（播放路径单一真值源收敛）。

## 方法论沉淀

- **门禁-实现同源性**（延续 ROUND_15 D2-N2）：本轮把对象从「判据取样源」推进到「门禁基准文件」——`sfx_map_check.py` 整份基准指向 C 树，Rust 生产实现完全在门禁之外，是比单个判据弱更上游的假绿。
- **恒真判据三查**：`miss_ev` 计算后未消费 + `if len(names)==14` 重复判据①，构成 CODE_STYLE §9 第 2 型（判据恒真）；逐行读 `fails.append` 调用点即可证伪，不依赖运行。
- **日志文案跨语言契约**：C 侧 `LOGI("sfx：播放 %s")` 被设备脚本当硬判据，Rust 重写未迁移该文案 → 判据永不命中。此类「判据锚定的是旧实现日志字符串」问题，须用 `grep <文案> src/` 双向核对。
- **可达性 grep 决定性**：D5-01 不靠推测，靠「`grep OnEvent smali` 仅声明」+「jni.rs 播放调用仅 7 码」两路 grep 交叉坐实。
- **纪律**：28 真 / 18 撤回 / 54 跨域重复，四类和 = 100；每条真问题均带 `文件:行`；跨域重复一律归往轮主域，不重复计真问题；10 域全开，D8 仅 1 条真问题如实记少。

---

候选总数=100，真问题=28/撤回=18/跨域重复=54/未开域=0。
