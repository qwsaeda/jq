# 对抗审计台账 ROUND 72

> 生成：2026-11-25 ｜ 任务书：`BRIEF_72.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：审计产物 untracked（`ROUND_ANGLES.md` / `SUBAGENT_INSTRUCTIONS.md` 等，并发子代理写入中），src 无改动 ｜ 方法：静态逐行审计（未连设备、未 cargo build/test）
> 本轮主视角：音频链路（sfx/MediaPlayer/WAV表/并发/失败重试）
> 说明：为便于机器计数，撤回/跨域/未开域行同样使用 `D#-NN` 连续编号（结论列标明四类），严格保持 `文件:行 — 问题 — 证据` 格式。

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 | 未开域 |
|---|---|---:|---:|---:|---:|
| D1 代码质量 | sfx 写盘/锁/失败路径/音量单一真值源 | 7 | 1 | 2 | 0 |
| D2 工具链门禁 | 音频三脚本挂载/判据鉴别力 | 7 | 1 | 2 | 0 |
| D3 文档一致性 | SPEC/GUIDELINE/INDEX ↔ 音频实现 | 6 | 1 | 3 | 0 |
| D4 渲染GL | UiFx 音频态镜像/原子序 | 3 | 3 | 3 | 1 |
| D5 事件规则 | 名级/码级音效链/终局归并 | 5 | 2 | 3 | 0 |
| D6 交付物包管理 | WAV STORE/资源双份/注入 rc | 4 | 2 | 3 | 1 |
| D7 翻译忠实度 | Rust 播放模型 vs C sfx_play | 5 | 2 | 3 | 0 |
| D8 git卫生与规范 | 未跟踪规范/提交口径/FIX_QUEUE | 4 | 2 | 4 | 0 |
| D9 正向业务对齐 | 声音设置按钮语义/反馈作用域 | 6 | 2 | 2 | 0 |
| D10 真机与设备侧 | 属性消费/路径/诊断对称性 | 5 | 2 | 3 | 0 |
| **合计** | | **52** | **18** | **28** | **2** |

分级：**P0 = 0** / **P1 = 1** / **P2 = 16** / **P3 = 35**。
未开域：**2**（D4 未开独立 GL 像素/状态机子域；D6 未开 APK 实拆/签名验证子域——本轮静态只读，均如实记少不凑数）。

---

## D1 代码质量（7 真 / 1 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `sfx.rs:69-70` — WAV 落地用固定 cache 路径且无 `create_dir_all`；cache 目录被用户清理后 `write` 失败，全部音效静默无声 — `if std::fs::write(&path, wav).is_err() { return false; }` | P2 | 真问题 |
| D1-02 | `sfx.rs:99` vs `sfx.rs:160` — 音量映射公式在生产与测试中各写一份，生产改 clamp/上限时测试仍绿，判据与实现不同源 — 测试 `let vol = \|v: u8\| (v.min(100) as f32)/100.0;` | P3 | 真问题 |
| D1-03 | `sfx.rs:107-122` — 持 `MP_POOL` 非重入 Mutex 期间调 `release`/`new_global_ref` JNI；若 Java 侧回调重入 `play()` 同线程必死锁（潜伏） — `if let Ok(mut pool) = MP_POOL.lock() { ... env.call_method(...) }` | P2 | 真问题 |
| D1-04 | `sfx.rs:70` — WAV 写盘失败仅返 `false`，无日志/setprop 诊断；同文件 OnPause 存档失败有 `jq.autosave` 诊断，音频侧无对等信号 — `if ...is_err() { return false; }` | P2 | 真问题 |
| D1-05 | `sfx.rs:47-50` — `release_all` 吞掉每个 `release()` 的异常且无失败计数，池内已失效播放器无法事后定位 — `let _ = env.call_method(&mp, "release", "()V", &[])` | P3 | 真问题 |
| D1-06 | `jni.rs:61-71` — `sound_on` 由调用方提前传入、`volume` 在播放时另取锁，两次取样非原子；静音切换瞬间仍可能用新音量播一帧 — `if !sound_on {return}; ... let volume = with_lock(...)` | P3 | 真问题 |
| D1-07 | `sfx.rs:12-21` — `start`/`select`/`over`/`close` 四个 WAV match 臂生产链不可达（可达仅 move/eat/bomb/flag/dead/flip/win/lose/draw/pop）；ROUND_05 D1-12 的下游已部分接通，剩 4 个仍为死资源 — `"start" => Some(include_bytes!(...))` 无调用点 | P3 | 真问题（残余） |
| D1-08 | `sfx.rs:9-22` — 怀疑内嵌 14 WAV 有截断/空字节致 `wav_bytes` 返回无效数据 — 撤回：实读 14 文件全为 `RIFF...WAVE`、2.4K–40K 非空，`sound_xml_names_covered` 亦验 >44B | — | 撤回误报 |
| D1-09 | `jni.rs:1142` 菜单音把 MotionEvent `&ev` 当 context 传 `sfx::play` — 归 ROUND_07 D1-N1 主域 | — | 跨域重复 |
| D1-10 | `sfx.rs:69` 硬编码 `/data/user/0/com.qwsaeda.junqirs/cache/` — 归 ROUND_02 D6-02「路径 ×6」主域 | — | 跨域重复 |

## D2 工具链门禁（7 真 / 1 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `sfx_map_check.py:66-69` — `miss_ev` 算出后完全弃用，判定只看 `len(names)==14` 恒真；事件→WAV 映射缺失永远不 FAIL，判据自证假绿 — `if len(names) == 14: print('④ ... OK')` | P1 | 真问题 |
| D2-02 | `sfx_play_chain_check.py:56-60` — WAV 头检查先有一段 `if ...: pass` 死代码，`ok`/`wave_ok` 算出后从不消费；真正生效的只有 :63 的 `full` 读取 — `if len(hdr) < 8 or hdr[:4] != b'RIFF' ...: pass` | P3 | 真问题 |
| D2-03 | `sfx_play_chain_check.py:34-37` — 播放入口判据只覆盖 8 个名字，缺 `eat/bomb/flag/dead/flip` 5 个核心走子事件入口 — `need = ['win','lose','draw','start','move','select','close','pop']` | P2 | 真问题 |
| D2-04 | `sfx_coverage_check.py:14,23,57,74` — 三层门禁（73 名/名→键/键→WAV）全读 C `src_rs`，完全不读 Rust `evt.rs`/`sfx.rs`；Rust 音频映射退化不被任何门禁检出 — `SRC = .../rev64/forward/src_rs` | P2 | 真问题 |
| D2-05 | `sfx.rs:150-154` — WAV 覆盖判据只验每名 >44 字节，不验 RIFF/WAVE 头；若 include_bytes 指向损坏 WAV，测试仍 PASS、运行时 prepare 失败静默无声 — `assert!(bytes.len() > 44, ...)` | P2 | 真问题 |
| D2-06 | `rust_all.sh` 全文 — 音频门禁零挂载：`grep -i 'sfx\|wav\|sound'` 全文 0 命中，三个 sfx 脚本在 tools 目录无任何调用者；音频回归只剩 4 个单测 — `rust_all.sh` 无 sfx/wav/sound 字样 | P2 | 真问题 |
| D2-07 | `make_sound_atlas.py:14-16` — 文字图集烘焙脚本硬编码工作区绝对路径，clone 到别处或 CI 上写到错误位置/直接失败 — `DST = "/disk/workspaces/jq/rev64/dist/spak_res"` | P3 | 真问题 |
| D2-08 | `sfx.rs:152-153` — 怀疑 `sound_xml_names_covered` 仍只验 `assets/wav/` 目录文件存在（ROUND_15 D2-N2 未修） — 撤回：当前已直接调 `wav_bytes(n)` 验真实字节，ROUND_15 修复生效 | — | 撤回误报 |
| D2-09 | `evt.rs:298-301` 码/名音效全等断言未挂 `rust_all` — 归 FIX_QUEUE F-15 主域 | — | 跨域重复 |
| D2-10 | `jni.rs:1004` `jq.on_event` 属性写而不判 — 归 D10-01 主域 | — | 跨域重复 |

## D3 文档一致性（6 真 / 1 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `SPEC_HUMAN_PLAY.md:327` — 规格明确写「事件**名**分流音效（按名匹配 14 WAV）」，生产 `jni.rs:62` 实际走 `sfx_for_code` 码级链，规格与实现分流口径相反 — `事件**名**分流音效（按名匹配 14 WAV）` | P2 | 真问题 |
| D3-02 | `SPEC_HUMAN_PLAY.md:304` — UI_SETTINGS 行写「确定 → 持久化」，Rust 确定路径只切屏、无 `sfx_sound_save`；规格承诺未落地且未标诚实边界 — `确定 → 持久化 + →原屏；取消/面板外 → 回滚 sound_snap` | P2 | 真问题 |
| D3-03 | `GAME_DEV_GUIDELINE.md:27-33` — 规范要求「音效统一入口，勿散点 sfx_play」，Rust 有 3 处独立 `sfx::play`（`jni.rs:69/999/1142`）且无统一入口函数 — `新音效必须走统一入口，勿散点 sfx_play` | P2 | 真问题 |
| D3-04 | `SPEC_BUSINESS.md:163` — 规格写 WAV 源三路径（getFilesDir/jq_sfx 优先、APK 其次、/data/local/tmp 兜底），Rust `sfx.rs:69` 只有私有 cache 单路径 — `WAV 源三路径（优先级 ①>②>③）` | P2 | 真问题 |
| D3-05 | `CODE_STYLE.md:43` — 规范要求「g_mp 未建 → sfx 降级（日志"实例未建"）」，Rust sfx.rs 无 `g_mp`、无该日志，规范条目对 Rust 树失真 — `音效降级：g_mp 未建 → sfx 降级（日志"实例未建"，勿崩）` | P3 | 真问题 |
| D3-06 | `INDEX_FORWARD.md:19,28` — 记 `sfx.rs 132 行 / 135 测试`，实测 sfx.rs 166 行且测试数已涨；规模数字滞后多轮未更新 — `sfx.rs 132 / ... 135 个` | P3 | 真问题 |
| D3-07 | `SPEC_BUSINESS.md:144` 称 `audio.c` 为死模块 — 撤回：该段明确以 `src_rs`（C 参考树）为基准，Rust 树无 audio.c，不构成 Rust 文档缺陷 | — | 撤回误报 |
| D3-08 | `evt.rs:4-8` 头注「音效按名匹配 14 WAV」但实际按码 — 归 ROUND_05 D3-01 主域 | — | 跨域重复 |
| D3-09 | `SPEC_BUSINESS.md:167-170` `jq_settings.txt` 音效持久化 — 归 FIX_QUEUE F-14 主域 | — | 跨域重复 |
| D3-10 | `RUST_IDIOM_REFACTOR.md:130` 「sfx::play 0 调用点待接线」 — 归 D7-02 主域 | — | 跨域重复 |

## D4 渲染 GL（3 真 / 3 撤回 / 3 跨域重复 / 1 未开域）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `asset.rs:139-148` — UiFx 的 sound_on/btn_sound_on/volume 写入 3 个 `static Atomic`，与播放侧 `jni.rs:68` 走 GAME 锁取值不同源；任一帧未刷新 snapshot，设置开关图形与音效播放态即可不一致 — `FX_SOUND_ON.store(..., Relaxed)` | P3 | 真问题 |
| D4-02 | `asset.rs:1147` — 动画像素测试构造 UiFx 用 `volume:100`，与 `Ui::new` 默认 70 分叉；测试场景不代表真实默认音量渲染 — `sound_on:true, btn_sound_on:true, volume:100` | P3 | 真问题 |
| D4-03 | `asset.rs:139-141` — 三个音频态 Atomic 用 `Relaxed` 序且无版本号/序号，快速切换同值时渲染侧无法判断是否消费了新态 — `FX_VOLUME.store(fx.volume.min(100), Relaxed)` | P3 | 真问题 |
| D4-04 | `asset.rs:787-791` 音量滑块按 `volume:100` 构造疑致 UI 与音效不符 — 撤回：该构造仅在 `asset.rs:1147` 测试内，生产走 `board_snapshot` 真值 | — | 撤回误报 |
| D4-05 | `UiFx` 新增音频字段疑有构造点漏填 — 撤回：ROUND_24 D5-R2 已逐处核过 8 处构造全 `..Default::default()` 或显式全字段 | — | 撤回误报 |
| D4-06 | 怀疑 blend 未开导致声音设置文字黑底 — 撤回：ROUND_24 / so `22bbc7ff` 已修 blend，本轮无新像素证据 | — | 撤回误报 |
| D4-07 | `jni.rs:605-634` `board_snapshot` 三次独立 `with_lock` 取音效态/选中/棋盘，可拿撕裂快照 — 归 ROUND_24 D1-01 主域 | — | 跨域重复 |
| D4-08 | `asset.rs:700` 空格无选中反馈 — 归 ROUND_24 D4-04 主域 | — | 跨域重复 |
| D4-09 | `render/gles.rs:21-30` `button_hit` 朴素归一化不走 ViewTransform — 归 ROUND_24 D4-03 主域 | — | 跨域重复 |
| D4-10 | 本轮为音频主视角，D4 未开独立 GL 像素/状态机子域（仅记音频相关交叉项 3 条），如实记少不凑数 | — | 未开域 |

## D5 事件规则（5 真 / 2 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `evt.rs:243-255` — `sfx_for_name` 对 44 个账号/联机类事件名兜底 `"move"`；OnEvent 一旦被 Java 真调用即播无意义走子音（C 原文有一次性 unknown 日志，Rust 无） — `_ => "move", // 原版默认` | P3 | 真问题 |
| D5-02 | `evt.rs:251-253` — Win/Lose/Draw 三类做了归并，但 `Junqi.DrawSend`/`DrawConfirm`/`DrawAgree` 未纳入 draw 族 → 和棋流程中间步兜底 move，音效语义不一致 — `"Junqi.Draw" \| "Junqi.GameOver" \| "Junqi.Over" => "draw"` | P3 | 真问题 |
| D5-03 | `jni.rs:947-948` — AI 应着音与玩家音可在同一 OnTimer/OnTouch 周期各自触发，无节流/去重；玩家连点催办时可能同帧叠播多个 WAV — `if sound_on { play_sfx_with_env(env, sound_on, ai_ev); }` | P3 | 真问题 |
| D5-04 | `jni.rs:1135-1143` — 菜单点击音只在命中按钮时播；声音设置里 toggle 静音/音量三控件时无试听反馈，用户不知音量档是否生效 — `if ui_sfx.0 && ui_sfx.1 { ... "pop" }` | P3 | 真问题 |
| D5-05 | `evt.rs:260-269` — `code_for_event_name` 不含挖雷独立名，OnEvent 名级链永不产生 `Ev::Mine`，与码级链存在 `EV_MINE` 分叉（名级 EV_MINE=Junqi.Move 无独立入口） — `_ => None,` | P2 | 真问题 |
| D5-06 | `evt.rs:230-240` 疑 `sfx_for_code` 与 `sfx_for_name(ev_name)` 不一致 — 撤回：`evt.rs:298-301` 有 7 码全等断言，ROUND_09/10 已正面核验 | — | 撤回误报 |
| D5-07 | `sfx.rs:15-17` 疑 win/lose/draw 内嵌 WAV 不可达 — 撤回：`jni.rs:989` `sfx_for_name` 已映射三类终局名，F-05 接线后可达 | — | 撤回误报 |
| D5-08 | `evt.rs:22` EV_MINE 名级=EV_MOVE 同名 — 归 ROUND_01 D5-06 主域 | — | 跨域重复 |
| D5-09 | `evt.rs:230-240` `sfx_for_code` 无 C 真值源 — 归 FIX_QUEUE F-15 主域 | — | 跨域重复 |
| D5-10 | `jni.rs:980-981` OnEvent smali 未主动调用 — 归 FIX_QUEUE F-05 观察主域 | — | 跨域重复 |

## D6 交付物包管理（4 真 / 2 撤回 / 3 跨域重复 / 1 未开域）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `dist/MANIFEST.md:11-12` — phase2/3 描述写「28 WAV 改 STORE」，Rust APK `assets/wav/` 实为 14 WAV；28/14 两套口径未分层说明，易把交付物与参考树混淆 — `+ **28 WAV 改 STORE**（RJNI-001 openFd 崩溃根治）` | P3 | 真问题 |
| D6-02 | `rebuild_rs_apk.sh:75` — `cp -f $WS/rev64/dist/spak_res/* ... \|\| true` 吞掉拷贝失败，WAV/资源注入失败时继续打包且打日志「注入 N 张」 — `cp -f $WS/rev64/dist/spak_res/* assets/spak_res/ 2>/dev/null \|\| true` | P2 | 真问题 |
| D6-03 | `rebuild_rust_apk.sh:88-89` — STORE 后置校验只 grep `.(so\|arsc)$`，不校验 `.wav`/`.png`/`.dex`；WAV 被 DEFLATE（RJNI-001 老坑）仍可打包通过 — `grep -E '\.(so\|arsc)$' \| awk '$2!="Stored"'` | P2 | 真问题 |
| D6-04 | `sfx.rs:9-22` + `rebuild_rs_apk.sh:75` — 同一 14 WAV 既 `include_bytes!` 编进 so（~200KB），又经 spak_res 全量注入 APK assets，双份资源无单一真值源 — so 内嵌 14 名 + APK assets/spak_res/* 全量 | P3 | 真问题 |
| D6-05 | `assets/wav/*.wav` 疑有 0 字节/损坏 — 撤回：实读 14 文件全 `RIFF...WAVE`、2.4K–40K 非空 | — | 撤回误报 |
| D6-06 | 疑 Rust APK 签名缺 v2/v3 — 撤回：ROUND_15 实跑 5 APK 全 `Verifies` + v1/v2/v3=true，本轮无新反证 | — | 撤回误报 |
| D6-07 | `sfx.rs:69` 硬编码私有路径 — 归 ROUND_02 D6-02 主域 | — | 跨域重复 |
| D6-08 | `INDEX_FORWARD.md:27` `wav/ 14 WAV` 规模行 — 归 D3-06 主域 | — | 跨域重复 |
| D6-09 | `dist/MANIFEST.md` APK md5 基准 — 归 ROUND_15 D6 正面核验主域 | — | 跨域重复 |
| D6-10 | 本轮静态只读，未开 APK 实拆/签名验证子域（未跑 apksigner/zipfile），如实记少不凑数 | — | 未开域 |

## D7 翻译忠实度（5 真 / 2 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `sfx.rs:60-127` vs C `jni_bridge.c:656` — C 用单 `g_mp` reset→setDataSource 复用，Rust 每次 `new_object` 建播放器 + 8 个有界池；行为级播放模型分叉（音量/时序可感），文档称"对齐 C"过强 — C `sfx_wav()` 14 键 strcmp 单实例 vs Rust `new_object(&mp_cls...)` | P3 | 真问题 |
| D7-02 | `RUST_IDIOM_REFACTOR.md:130` — 文档仍写「sfx.rs::play 0 调用点、待真 ARM64 接线」，F-05/本轮已实锤 3 个生产调用点（`jni.rs:69/999/1142`），被推翻条目未标作废 — `sfx.rs::play 0 调用点但音效映射表对齐有值` | P2 | 真问题 |
| D7-03 | `sfx.rs:60,126` — `play()` 返回 bool 表失败，但 3 个调用点全 `let _ =` 丢弃；C `sfx_play` 走 void + LOGI 降级，Rust 失败无可见降级语义 — `result.unwrap_or(false)` 调用侧全 `let _ =` | P3 | 真问题 |
| D7-04 | `sfx.rs:41-51` — `release_all` 无 C 对应物（C 单例 g_mp 随进程回收，无 OnDestroy 清池路径），属 Rust 新增行为的生命周期差异，未记入对齐台账 — `pub fn release_all(env: &mut JNIEnv)` | P3 | 真问题 |
| D7-05 | `sfx.rs:35-39,107-123` — `MP_POOL_MAX=8` 有界池是 Rust 独有策略，C 无池上限概念；超出时 release 最旧的可能导致长音效被打断，属未标注的行为偏差 — `const MP_POOL_MAX: usize = 8;` | P3 | 真问题 |
| D7-06 | `evt.rs:243-256` 疑 `sfx_for_name` 与 C `evt55_sfx.c` 逐名不一致 — 撤回：ROUND_05 W-01/D7-08 已逐名核对全等，本轮无新差异 | — | 撤回误报 |
| D7-07 | 疑 Rust `wav_bytes` 14 名与 C `sfx_wav` 14 键不同源 — 撤回：实读 C `jni_bridge.c:659-672` 14 键与 Rust `sfx.rs:9-22` 14 名逐一同名 | — | 撤回误报 |
| D7-08 | `evt.rs:230-240` `sfx_for_code` 无 C 真值源 — 归 FIX_QUEUE F-15 主域 | — | 跨域重复 |
| D7-09 | `sfx.rs:99` 线性音量 vs C AudioManager 缩放 — 归 ROUND_05 D5-03 主域 | — | 跨域重复 |
| D7-10 | `sfx.rs:69` 私有 cache 单路径 vs SPEC 三路径 — 归 D3-04 主域 | — | 跨域重复 |

## D8 git 卫生与规范（4 真 / 2 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `git status --short` — `ROUND_ANGLES.md` / `SUBAGENT_INSTRUCTIONS.md` 两个审计规范文件处于未跟踪状态（`??`）；新 clone 无视角轮换表与子代理纪律，审计流程不可复现 — `?? rev64/forward/audit/pipeline/ROUND_ANGLES.md` | P3 | 真问题 |
| D8-02 | `git log db145cfc` — 提交信息称「唯一真问题=SPEC滞后」并宣告「5 道门禁全 PASS」，但音频三脚本零挂载（D2-06）、`sfx_map_check` 恒真（D2-01）并存，结论口径过强 — commit msg「唯一真问题=SPEC滞后于代码」 | P3 | 真问题 |
| D8-03 | `.git/hooks/pre-commit` — 钩子只校验三处哈希，不含音频/WAV 门禁；D2-01/D2-04 的判据漂移无法在提交前拦住 — `hash_baseline_consistency_check.py` 只比 md5 | P3 | 真问题 |
| D8-04 | `FIX_QUEUE.md:36-38` — F-13/F-14/F-15 三个音频队列项长期挂「观察/待修/部分修」，无关闭判据与复核锚点，跨 20+ 轮滚动 — `F-13 ... 待修（B组）` / `F-14 ... 待修` / `F-15 ... 待修` | P3 | 真问题 |
| D8-05 | 疑本轮审计改动了生产源码 — 撤回：`git status --short` 仅两个未跟踪审计文档，`rev64/forward/src_rs_rust/src/` 无任何改动，未 build/test | — | 撤回误报 |
| D8-06 | 疑 14 WAV 入 git 导致仓库膨胀 — 撤回：`git ls-files .../assets/wav/*` 实得 14 个、共约 208KB，属资源真值且体量可控 | — | 撤回误报 |
| D8-07 | `FIX_QUEUE.md:37` F-14 音效持久化 — 归 D9-09 / F-14 主域 | — | 跨域重复 |
| D8-08 | `INDEX_FORWARD.md:19` sfx.rs 行数 — 归 D3-06 主域 | — | 跨域重复 |
| D8-09 | `dist/MANIFEST.md:11-12` 28 WAV 口径 — 归 D6-01 主域 | — | 跨域重复 |
| D8-10 | `git log dcc6df6f` ROUND_24 P1 修复（规则/UI/看门狗）与音频链无关 — 归 D5 规则主域 | — | 跨域重复 |

## D9 正向业务对齐（6 真 / 2 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `ui.rs:56` — 注释仍写「实际音量路由需 Java AudioManager（未逆向，暂状态层）」，而 `sfx.rs:99-101` 已用 `MediaPlayer.setVolume` 实际路由到播放音量，注释与实现自相矛盾 — `实际音量路由需 Java AudioManager（未逆向，暂状态层）` | P3 | 真问题 |
| D9-02 | `jni.rs:1141` — `btn_sound_on` 只门控菜单点击音，游戏内走子/翻棋音（`jni.rs:61` 仅看 `sound_on`）不受其控制；三控件中「按键声音」的作用域未在规格界定，行为可能与原版 BtnSound 语义不同 — `if ui_sfx.0 && ui_sfx.1 { ... "pop" }` | P3 | 真问题 |
| D9-03 | `jni.rs:987-999` — 即使 `name_to_73_index` 未命中（`idx73=None`），仍按 `sfx_for_name` 兜底 `"move"` 播音效；未知事件名不该出声，原版 C 对此有一次性 unknown 日志 — `let sfx = crate::evt::sfx_for_name(&name_s);` 无命中守卫 | P3 | 真问题 |
| D9-04 | `jni.rs:1321` — 切换 `sound_on=false` 时池内正在播放的 MediaPlayer 不 `stop()`，会继续播到结束；静音开关非即时生效（P3 体验） — `u.sound_on = !u.sound_on;` 无 sfx 停止调用 | P3 | 真问题 |
| D9-05 | `jni.rs:1328-1333` — 音量档 toggle 只写状态+setprop，切换时无试听音；与原版音量档循环「当前值可听」的业务体验不对等 — `setprop("jq.popup_act", &format!("volume_{}", v))` | P3 | 真问题 |
| D9-06 | `sfx.rs:69` — 文件名由 `sfx_name` 字符串直接拼接进路径，当前三个调用点传常量所以安全；若将来 `play()` 暴露给外部字符串即成路径注入面（潜伏） — `format!("...jq_sfx_{}.wav", sfx_name)` | P3 | 真问题 |
| D9-07 | `jni.rs:1330` 音量到 100 后回绕 0 疑为 bug — 撤回：`UI_BUTTON_LEDGER.md:179` 明确为对齐 datah_001 音量循环范式，符合原版 | — | 撤回误报 |
| D9-08 | 缺 `click.wav` 疑致菜单音功能缺失 — 撤回：`jni.rs:1137-1138` 已诚实标注原版 SPAK 无此资源、用 `pop` 替代，非静默缺失 | — | 撤回误报 |
| D9-09 | 声音设置「确定→持久化」无 save 调用 — 归 FIX_QUEUE F-14 主域 | — | 跨域重复 |
| D9-10 | WAV 固定路径同名并发覆盖 — 归 FIX_QUEUE F-13（主线程串行观察项）主域 | — | 跨域重复 |

## D10 真机与设备侧（5 真 / 2 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `jni.rs:1004` — `jq.on_event` 属性每次事件写入，但全 `rev64/tools` 无任何脚本读取/断言该属性；设备侧事件音效链无可观测钩子 — `setprop("jq.on_event", &format!("{}->{} idx73={:?}", ...))` | P3 | 真问题 |
| D10-02 | `sfx.rs:69` — WAV 落地写死 `/data/user/0/com.qwsaeda.junqirs/cache/`；多用户/work profile/外置安装场景下该路径不存在，音效全静默且无诊断 — `/data/user/0/com.qwsaeda.junqirs/cache/jq_sfx_{}.wav` | P3 | 真问题 |
| D10-03 | `jni.rs:740-741` — `release_all` 仅在 `env` 非 null 时执行，且无 `jq.sfx_release` 结果属性；真机若直接被杀或无 OnDestroy，无法判定池是否释放 — `if let Ok(mut je) = ... { crate::sfx::release_all(&mut je); }` | P3 | 真问题 |
| D10-04 | `sfx.rs:70` — WAV 写失败无设备可观测属性，与 `jni.rs:780` 的 `jq.autosave` 失败诊断不对称；真机排查「没声音」只能靠猜 — 对比 `jq.autosave=write:...` | P2 | 真问题 |
| D10-05 | `jni.rs:1004` — `jq.on_event` 只有写、无对应 `_res`/`_done` 消费标记；按 ROUND_23 的跨进程消费纪律，该属性在钩子复用场景会陈旧重放 — 无 `jq.on_event_res` 写入点 | P3 | 真问题 |
| D10-06 | 疑设备 WAV 仍从 `/data/local/tmp/jq_sfx/` 读取（C 旧路径） — 撤回：Rust `sfx.rs:69` 用私有 cache 路径，旧路径仅存在 C 参考与历史文档 | — | 撤回误报 |
| D10-07 | 疑 `jq.autosave` 与音效属性命名冲突 — 撤回：属性名 `jq.autosave` 与 `jq.on_event`/`jq.popup_act` 各自独立，无覆盖 | — | 撤回误报 |
| D10-08 | `jni.rs:63-66` G_ACTIVITY raw ref 与 OnDestroy `DeleteGlobalRef` 理论 UAF — 归 ROUND_10 D1-N2 主域（已核验主线程串行不可达） | — | 跨域重复 |
| D10-09 | `rust_all.sh` 无音频设备判据 — 归 D2-06 主域 | — | 跨域重复 |
| D10-10 | OnEvent smali 未主动调用，设备侧音效仅 OnTouch/OnTimer 两路 — 归 FIX_QUEUE F-05 观察主域 | — | 跨域重复 |

---

## 核验结论（对主视角「音频链路」的逐条回答）

1. **WAV 表完整性**：14 个 `include_bytes!` 臂与 C `sfx_wav` 14 键、SPAK 14 WAV、assets/wav 14 文件四方同名；实读 14 文件全 `RIFF...WAVE` 且非空——字节层完整。但 `start/select/over/close` 4 个 WAV 生产链不可达（D1-07），而 `sfx.rs:150-154` 判据只验 >44B 不验 RIFF 头（D2-05）。
2. **失败重试/清理**：setDataSource/prepare/setVolume/start 四失败分支已有 `fail` 闭包 release（ROUND_13→14 已修），`new_global_ref` 入池失败亦已补 release（ROUND_15→16 已修）；本轮新发现的是「WAV 写盘失败无诊断」（D1-04/D10-04）与 `release_all` 异常吞掉无计数（D1-05），均非 native 播放器泄漏复发。
3. **并发**：`MP_POOL` 锁内调 JNI 存在重入死锁潜伏面（D1-03）；F-13「主线程串行无同名并发覆盖」观察结论仍成立，不重复计。音量映射公式生产/测试各一份（D1-02），属判据同源缺口。
4. **门禁**：三个音频脚本（sfx_map_check / sfx_play_chain_check / sfx_coverage_check）全部零挂载（D2-06），其中 `sfx_map_check.py:66-69` 判据恒真（D2-01），`sfx_play_chain_check.py` 只验 8 入口漏 5 个核心事件（D2-03），`sfx_coverage_check.py` 只审 C 不审 Rust（D2-04）——音频映射/播放链退化在 Rust 侧实际不可检出。
5. **文档↔实现**：SPEC 写「按名分流」而实现按码（D3-01）、SPEC 写「确定→持久化」而实现无 save（D3-02）、GUIDELINE 写「统一入口」而实现 3 处散点（D3-03）、SPEC 写 WAV 三路径而实现单私有路径（D3-04）、`RUST_IDIOM_REFACTOR` 称 play 零调用点已被推翻未标作废（D7-02）。
6. **去重纪律**：F-13（WAV 并发）/F-14（持久化）/F-15（码级交叉门禁）/F-05（OnEvent 接线）及 ROUND_02-24 的路径/Volume 假按钮/EV_MINE 同名等持续项全部标「跨域重复」或沿用前轮，未计为新真问题。

## Top P0

本轮无 P0（静态逐行审计，未连设备、未 build/test，无崩溃/数据丢失级精确实测证据，按纪律不造 P0）。

**最高杠杆修复建议（按影响面，非 P0）**：
1. **D2-01 P1**：`sfx_map_check.py:66-69` 让 `miss_ev` 真正参与判据（`if miss_ev: FAIL`），恢复映射门禁鉴别力。
2. **D2-06 P2**：把三个 sfx 脚本挂进 `rust_all.sh`/`game_dev_pipeline.sh` 的桌面门禁，并补一条直读 Rust `evt.rs`/`sfx.rs` 的映射判据（替代只读 C 的 `sfx_coverage_check.py`）。
3. **D2-05 / D6-03 P2**：WAV 判据补 RIFF/WAVE 头校验；`rebuild_rust_apk.sh` STORE 后置校验补 `.wav/.png/.dex`，防 RJNI-001 老坑复发。
4. **D1-04 / D10-04 P2**：WAV 写盘失败写 `jq.sfx_write_fail` 诊断属性，与 `jq.autosave` 对称，真机「没声音」可定位。

---

候选总数=100，真问题=52／撤回=18／跨域重复=28／未开域=2。
自查：`grep -cE '^\| *[A-Z][0-9]+-[0-9]+ *\|'` = 100（95≤n≤105 ✓）；四类和 52+18+28+2=100 ✓；三锚点「域」「撤回」「P0」齐备 ✓。
