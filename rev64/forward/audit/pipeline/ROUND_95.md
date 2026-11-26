# 对抗审计台账 ROUND 95

> 生成：2026-11-25 ｜ 任务书：`BRIEF_95.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：`?? rev64/forward/audit/pipeline/SUBAGENT_INSTRUCTIONS.md` + `?? .../ROUND_ANGLES.md`（其余 clean）｜ 方法：静态逐行审计（未连设备，未 cargo build/test）
> 本轮主视角：**配置与持久化（cfg/mode/sfx_sound_load_save/JQRS1）**
> 去重基准：实存 `ROUND_01~24` + `ROUND_32/34/47` + `FIX_QUEUE.md`（轮次 25–94 多数缺号，按实存文件逐项检索）

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 | 未开域 |
|---|---|---:|---:|---:|---:|
| D1 代码质量 | 配置代码/默认值副本/接口语义 | 4 | 3 | 3 | 0 |
| D2 工具链门禁 | 持久化判据/钩子消费/schema | 3 | 2 | 5 | 0 |
| D3 文档一致性 | SPEC/模块头/注释 vs 实现 | 4 | 3 | 3 | 0 |
| D4 渲染 GL | 配置态 UI/音量滑块/FX 快照 | 3 | 3 | 3 | 1 |
| D5 事件规则 | cfg 实时开关/和棋门/开局重置 | 4 | 3 | 3 | 0 |
| D6 交付物包管理 | 存档路径/原子写/WAV 缓存路径 | 4 | 3 | 3 | 0 |
| D7 翻译忠实度 | C 双轨持久化 vs Rust/音效名 | 4 | 3 | 3 | 0 |
| D8 git 卫生 | 纪律文件/FIX_QUEUE/轮次缺号 | 3 | 2 | 5 | 0 |
| D9 正向业务对齐 | vs_ai/level/声音三控件持久化 | 3 | 3 | 3 | 1 |
| D10 真机与设备侧 | 只读分析（本轮未连设备） | 2 | 1 | 4 | 3 |
| **合计** | | **34** | **26** | **35** | **5** |

分级：**P0 = 0**（静态审计，无精确实测）／**P1 = 0**／**P2 = 2**（D2-01、D7-01）／**P3 = 32**。
未开域：**5 行**（D4-10、D9-10、D10-08~10：需真机像素/点击/重启/多用户验证，本轮禁止连设备，如实记少不凑数）。

---

## D1 代码质量（4 真 / 3 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `save.rs:552` — 反序列化最后一步 `validate_state(&mut st)` 返回值被丢弃；若 `check_enums` 未来加约束而构造路径未同步，脏档将静默进入引擎（分层校验退化） — `validate_state(&mut st);` 无结果消费 | P3 | 真问题 |
| D1-02 | `state.rs:249` / `ui.rs:86,183,277` / `jni.rs:652` / `gametest.rs:68,121` / `fuzztest.rs:127` / `rules.rs:741,1006` — cfg 全开默认值 `[1,1,1,1,1]` 散落 13 处，无单一真值源；改默认必漏 — `cfg: [1, 1, 1, 1, 1]` / `st.cfg = [1, 1, 1, 1, 1];` | P3 | 真问题 |
| D1-03 | `sfx.rs:60` + `:54` / `jni.rs:677` — `play()` 的 `_context` 参数完全未用，注释却称"sfx::play 需要 Context.getAssets()"，接口语义与实现脱节（实际只用私有目录路径） — `fn play(env, _context, sfx_name, volume)` | P3 | 真问题 |
| D1-04 | `jni.rs:1330` — 音量步进 `(v+10).min(100)` 对非 10 倍数脏初值（如 95）直接跳 100，与 ui.rs:56 "步进 10" 注释语义不符；无 clamp 回循环 — `u.volume = if u.volume >= 100 { 0 } else { (u.volume + 10).min(100) };` | P3 | 真问题 |
| D1-05 | `save.rs:130` — 怀疑"明棋范式下已全翻开"注释导致回放逻辑按全翻开处理 — 撤回：仅为注释，实现 :123-125 已删强制翻开，`rewind_to` 按 `init_cells` 原样重放 | — | 撤回误报 |
| D1-06 | `save.rs:503` — 怀疑字段数 `16 + N_CELLS` 与 serialize 不一致 — 撤回：`serialize_state` 写 16 头字段 + 60 格 = 76，严格相等 | — | 撤回误报 |
| D1-07 | `sfx.rs:69` — 怀疑同名 WAV 进程内并发覆盖致播放错音 — 撤回：:63-68 实证全部调用点在主线程 Handler 串行且字节同源，重写内容恒等 | — | 撤回误报 |
| D1-08 | `jni.rs:767` — OnPause 只 `serialize_state(st)`，Ui 的 sound_on/btn_sound_on/volume 不入存档 | — | 跨域重复：归 FIX_QUEUE F-14 主域 |
| D1-09 | `ui.rs:207-209` — `settings_confirm()` 只 `set_screen(screen_snap)`，无写盘动作 | — | 跨域重复：归 FIX_QUEUE F-14 主域 |
| D1-10 | `save.rs:4` — 模块头"重建强制全 revealed=1"与 :123-125 实现相反 | — | 跨域重复：归 ROUND_24 D3-04 主域 |

## D2 工具链门禁（3 真 / 2 撤回 / 5 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D2-01 | `rev64/tools/rust_all.sh:330-339` + `grep -rn JQRS1 rev64/tools/` 零命中 — 配置/存档持久化无专属门禁：设备钩子集合只有 savetest/cfgtest/endtest/loadsave/undotest/replaytest，无 JQRS1 schema 一致性判据、无 sound/volume 落盘判据；F-14 至今无工具可检出 — `for h in savetest cfgtest endtest loadsave undotest replaytest;` | P2 | 真问题 |
| D2-02 | `rust_all.sh:337-339` — loadsave/undotest/replaytest 只要求结果属性"非 NONE"，钩子写 `fail` 也判 PASS — `[ -n "$RV" ] && [ "$RV" != "NONE" ] && break;` | P3 | 真问题（ROUND_24 D2-01 持续，本轮按设备段行号重定位） |
| D2-03 | `save.rs:476` — JQRS1 magic 只在单测 :591 被替换验证，`rust_all.sh` / 交付脚本从未独立校验存档 magic 与 schema 版本一致性 — `const SAVE_MAGIC: &str = "JQRS1";` | P3 | 真问题 |
| D2-04 | `rust_all.sh:330` — 怀疑 cfgtest 钩子未进设备门禁 — 撤回：:330 循环已含 cfgtest，:333-335 强制 ok | — | 撤回误报 |
| D2-05 | `sfx.rs:142-154` — 怀疑 `sound_xml_names_covered` 未挂 cargo test 门禁 — 撤回：ROUND_15 D2-N2 已确认该测试随全量 cargo test 跑 | — | 撤回误报 |
| D2-06 | `rust_all.sh:337-339` — 结果属性 fail 当 PASS | — | 跨域重复：归 ROUND_24 D2-01 主域 |
| D2-07 | `rust_all.sh:173-176` — wait_prop 固定 15×1s 无总超时 | — | 跨域重复：归 ROUND_24 D10-05 主域 |
| D2-08 | `rust_all.sh:188` — 清 hook 文件却不清 `jq.<name>_res` | — | 跨域重复：归 ROUND_24 D10-01 主域 |
| D2-09 | `jni.rs:428-439` — cfgtest clone probe 恒真判据 | — | 跨域重复：归 ROUND_14 D5-03 主域 |
| D2-10 | `game_dev_pipeline.sh:152-155` — G6 只验任务书生成不验台账产出 | — | 跨域重复：归 ROUND_24 D2-07 主域 |

## D3 文档一致性（4 真 / 3 撤回 / 3 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D3-01 | `SPEC_BUSINESS.md:168-170` — 业务规格描述 C 版 `jq_sound_on.txt`/`jq_settings.txt` 双轨持久化（OnCreate load + 确定 save），Rust 正向 app 全无此机制（F-14），且未标注"仅 C 参考树" — `getFilesDir/jq_sound_on.txt（OnCreate sfx_sound_load、☰ 确定 sfx_sound_save）` | P2 | 真问题 |
| D3-02 | `ui.rs:56` — 注释称音量"暂状态层／需 Java AudioManager（未逆向）"，但 `jni.rs:99-101` 已用 `MediaPlayer.setVolume` 完成路由，注释滞后于实现 — `实际音量路由需 Java AudioManager（未逆向，暂状态层）` | P3 | 真问题 |
| D3-03 | `ui.rs:14` — 模块头不变量写"SETTINGS 取消/面板外 → 回滚（含 g_sound_on 双轨）"，Rust 无 g_sound_on 变量，实际回滚的是 `Ui.sound_on`/`btn_sound_on`/`volume` — `SETTINGS 取消/面板外 → 回滚（含 g_sound_on 双轨）` | P3 | 真问题 |
| D3-04 | `save.rs:6-8` — 模块头称磁盘 I/O"留后续 NDK 阶段接 std::fs"，但 `jni.rs:771-780` 已用 std::fs 完成原子写盘，模块定位注释过期 — `文件 I/O ... 留后续 NDK 阶段接 std::fs` | P3 | 真问题 |
| D3-05 | `SPEC_HUMAN_PLAY.md:64` — 怀疑 §2 cfg4 未同步两道 `dst.revealed` 门 — 撤回：git `db145cfc` 已同步 3 处"仅已翻明目标生效" | — | 撤回误报 |
| D3-06 | `EXPERIENCE_LOG.md:1086` — 怀疑 `sfx_sound_load/save` 记载与 Rust 实现矛盾 — 撤回：该条属 C 树经验存档（rev64/forward/src_rs），非 Rust 正向基线 | — | 撤回误报 |
| D3-07 | `SPEC_HUMAN_PLAY.md:303` — 怀疑"改 st.cfg[i]（未保存）"与 jni.rs:1313 直接写 st.cfg 矛盾 — 撤回：此处"未保存"指未落盘，jni.rs:1302-1305 确定只切屏，描述准确 | — | 撤回误报 |
| D3-08 | `INDEX_FORWARD.md:28` — 记 8092 行/135 测试，实测 8275 行/152 测试 | — | 跨域重复：归 ROUND_24 D3-01 主域 |
| D3-09 | `save.rs:4` — 头注"强制全 revealed=1"与实现相反 | — | 跨域重复：归 ROUND_24 D3-04 主域 |
| D3-10 | `SPEC_BUSINESS.md:151-153` — 音效三入口 vs 生产无 | — | 跨域重复：归 ROUND_47 D3-06 主域 |

## D4 渲染 GL（3 真 / 3 撤回 / 3 跨域重复 / 1 未开域）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D4-01 | `asset.rs:139-141` — UiFx 的 sound 三态被写入 3 个独立 static（FX_SOUND_ON/BTN_SOUND_ON/VOLUME），与 `jni.rs:605` 锁内快照并非同一真值源；任一帧 `set_fx` 漏调即开关显示滞后 — `FX_SOUND_ON.store(...)` / `FX_VOLUME.store(fx.volume.min(100), Relaxed);` | P3 | 真问题 |
| D4-02 | `asset.rs:787-791` — Volume 滑块按 `ui_volume()/100` 定位，但 UI 步进为 10、默认 70，轨道无刻度/数值文本，用户无法确认当前音量档位 — `let vol = super::ui_volume().min(100) as f32 / 100.0;` | P3 | 真问题 |
| D4-03 | `asset.rs:780-784` — Sound/BtnSound 两开关共用同一 `Tex::BtnNormal` 底图区分开关态，视觉差异只有"是否画底图"，与 datah_001 原版开/关字标不同 — `if super::ui_btn_sound_on() { blit_9slice(... Tex::BtnNormal ...) }` | P3 | 真问题 |
| D4-04 | `jni.rs:605` — 怀疑 cfg/sound 切换后画面不刷新 — 撤回：`wgpu_thread` 每帧 `board_snapshot()` 重取 UiFx，下一帧即更新 | — | 撤回误报 |
| D4-05 | `asset.rs:791` — 怀疑音量 0 时滑块坐标越界 — 撤回：`.min(100)` 钳位且 0 为合法档位（静音） | — | 撤回误报 |
| D4-06 | `save.rs:522` — 怀疑 wgpu_init_done 未持久化导致重启黑屏 — 撤回：运行时标记按设计不入存档，OnCreate 重建 GL 上下文 | — | 撤回误报 |
| D4-07 | `jni.rs:605,629,634` — 三次独立 with_lock 取 sound/volume/sel/state | — | 跨域重复：归 ROUND_24 D1-01 主域 |
| D4-08 | `asset.rs:700` — 选中框只在 `!c.is_empty()` 时画 | — | 跨域重复：归 ROUND_24 D4-04 主域 |
| D4-09 | `asset.rs:161` — `WINDOW_MS=320` 与 jni.rs:159 注释 260ms 漂移 | — | 跨域重复：归 ROUND_24 D4-05 主域 |
| D4-10 | `asset.rs:780-791` — 未开域：声音设置开关态/滑块位置的真机像素级比对本轮未做（禁连设备） — `Settings 三控件离线绘制` | — | 未开域 |

## D5 事件规则（4 真 / 3 撤回 / 3 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D5-01 | `rules.rs:562` / `gametest.rs:43` — 和棋 cfg0 判定式在两处各写一份（阈值常量已单一真值源，但 `cfg[0]==1 && (...)` 条件表达式重复），未来改门控易单边漂移 — `if st.cfg[0] == 1 && (st.moves_since_eat >= ... || st.total_moves >= ...)` | P3 | 真问题 |
| D5-02 | `jni.rs:1313` — GameSet 开关用 `if ==1 {0} else {1}`，与 `rules.rs:562/166/342` 的 `==1` 语义硬耦合；cfg 若为非 1 非零脏值，点击直接归 0 而非翻回 1 — `st.cfg[idx] = if st.cfg[idx] == 1 { 0 } else { 1 };` | P3 | 真问题 |
| D5-03 | `ui.rs:183` / `:277` — `difficulty_select`/`restart` 无条件 `st.cfg=[1,1,1,1,1]`，用户在 GameSet 里关掉的规则开关被"电脑变着/再来一局"静默重置 — `st.cfg = [1, 1, 1, 1, 1];` | P3 | 真问题（ROUND_24 D9-04 持续，本轮补 restart 第二处） |
| D5-04 | `ui.rs:191-198` — `newgame_confirm()` 只置 turn/stage/winner，不重建 cfg/mode/棋盘，与 `difficulty_select` 的开局语义分叉；该函数全仓零调用（死代码） — `pub fn newgame_confirm ... self.set_screen(Screen::Game);` | P3 | 真问题 |
| D5-05 | `rules.rs:234-247` — 怀疑暗棋大本营第二道门仍缺 `dst.revealed` — 撤回：git `db145cfc` 已补，ROUND_23/24 已修并回归 | — | 撤回误报 |
| D5-06 | `SPEC_HUMAN_PLAY.md:133` — 怀疑 cfg3 关后旗位不可逆是 bug — 撤回：§4.1 明示为既定设计闭包 | — | 撤回误报 |
| D5-07 | `state.rs:247` — 怀疑暗棋默认 `mode=MODE_FLIP` 与 C 版 g_opt_mode=1 不一致 — 撤回：ROUND_14 已核三处一致 | — | 撤回误报 |
| D5-08 | `save.rs:21-40,106-141` — Replay 无 cfg 快照，改开关后复盘用当前 cfg 重放 | — | 跨域重复：归 ROUND_14 D5-01 主域 |
| D5-09 | `save.rs:516` — cfg 经 pu8 接受 0..255，引擎只判 ==1 | — | 跨域重复：归 ROUND_14 D5-02 主域 |
| D5-10 | `jni.rs:980` — OnEvent 无生产者，终局音/WAV 生产链不可达 | — | 跨域重复：归 ROUND_47 D5-01 主域 |

## D6 交付物包管理（4 真 / 3 撤回 / 3 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D6-01 | `jni.rs:513` / `:533` / `:771` — 存档与钩子路径硬编码 `/data/user/0/com.qwsaeda.junqirs/files/...`，user 0 + 包名写死；多用户/改名后读写失败，且与包名演进链脱钩 — `"/data/user/0/com.qwsaeda.junqirs/files/jq_rust_save.txt"` | P3 | 真问题 |
| D6-02 | `jni.rs:768-775` — OnPause 未确保 `files` 目录存在；若 getFilesDir 尚未建目录，`std::fs::write(&tmp)` 失败，`jq.autosave` 仅报 write 原因，无目录自愈 — `let wr = std::fs::write(&tmp, saved.as_bytes());` | P3 | 真问题 |
| D6-03 | `jni.rs:777` — tmp+rename 未 fsync；掉电场景可能重命名零长度 tmp（原子性只防半截，不防丢数据），与 save.rs:2 "原子语义"口径有距离 — `std::fs::rename(&tmp, path).map_err(...)` | P3 | 真问题 |
| D6-04 | `sfx.rs:69` — WAV 缓存路径同样硬编码 user 0 + 包名，与存档路径形成第二份副本；路径口径漂移需改两处 — `"/data/user/0/com.qwsaeda.junqirs/cache/jq_sfx_{}.wav"` | P3 | 真问题 |
| D6-05 | `jni.rs:772-780` — 怀疑 OnPause 仍是直接写目标文件、半截坏档 — 撤回：ROUND_14 D3-N1 已修 tmp+rename | — | 撤回误报 |
| D6-06 | `jni.rs:780` — 怀疑写失败静默无诊断 — 撤回：:780 已写 `jq.autosave=ok/write:.../rename:...` | — | 撤回误报 |
| D6-07 | `jni.rs:777` — 怀疑 tmp 与目标跨文件系统致 rename EXDEV — 撤回：两者同目录同 fs | — | 撤回误报 |
| D6-08 | `dist/MANIFEST.md:17` — 64 位 so 基准仍指 C 参考树 | — | 跨域重复：归 ROUND_24 D6-01 主域 |
| D6-09 | `rebuild_rust_apk.sh:82-84` — 无"14 WAV 字节真编入 so"交付物校验 | — | 跨域重复：归 ROUND_47 D6-01 主域 |
| D6-10 | `rebuild_rust_apk.sh:74-76` — 全量 spak_res 拷贝与 refs 清单口径分叉 | — | 跨域重复：归 ROUND_24 D6-02 主域 |

## D7 翻译忠实度（4 真 / 3 撤回 / 3 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D7-01 | `SPEC_BUSINESS.md:168-170` vs 全仓 Rust — C 版 `sfx_sound_load/save` + `jq_settings.txt`（静音/按键/音量）双轨持久化未移植到 Rust 正向 app；F-14 跨 10+ 轮悬置，业务规格与实现长期不一致 — `g_sound_on=声音总开关、ui_snd_mute=弹窗内静音切换` | P2 | 真问题 |
| D7-02 | `evt.rs:253` / `sfx.rs:18` — "Junqi.GameOver"/"Junqi.Over" 归到 "draw"，so 内已内嵌的 `data_junqi_over.wav` 无任何生产消费者；名级映射与 14 WAV 资源集不对齐 — `"Junqi.Draw" \| "Junqi.GameOver" \| "Junqi.Over" => "draw"` | P3 | 真问题 |
| D7-03 | `sfx.rs:142-154` — `sound_xml_names_covered` 只验 assets 文件存在 + `wav_bytes` match 臂非空，不验生产调用点；14 名"全覆盖"无法检出不可达 WAV（假绿） — `assert!(bytes.len() > 44, "WAV 字节过短")` | P3 | 真问题 |
| D7-04 | `jni.rs:99-101` — 原版 `AudioManager.getMinVolume/getMaxVolume` + setStereoVolume 语义，Rust 直接 `volume/100.0` 线性映射；未核验与原版音量曲线一致性（sfx.rs:58-59 仅自述对应） — `let vol = (volume.min(100) as f32) / 100.0;` | P3 | 真问题 |
| D7-05 | `sfx.rs:9-22` — 怀疑 14 WAV 未全内嵌 — 撤回：14 名 match 臂 + `sound_xml_names_covered` 双证 | — | 撤回误报 |
| D7-06 | `state.rs:247` — 怀疑 g_opt_mode 默认与 C 不一致 — 撤回：ROUND_14 三处一致 | — | 撤回误报 |
| D7-07 | `state.rs:249` — 怀疑 cfg 默认全开与 C 发货口径不一致 — 撤回：C 版同为全开（`db145cfc` 交叉核） | — | 撤回误报 |
| D7-08 | `jni.rs:980` — 7 WAV 生产链不可达、OnEvent 无生产者 | — | 跨域重复：归 ROUND_47 D5-01 主域 |
| D7-09 | `SPEC_HUMAN_PLAY.md:358-359` — 追溯矩阵未列新增测试 | — | 跨域重复：归 ROUND_24 D7-01 主域 |
| D7-10 | `save.rs:4` — 模块头强制全翻开注释矛盾 | — | 跨域重复：归 ROUND_24 D3-04 主域 |

## D8 git 卫生与规范（3 真 / 2 撤回 / 5 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D8-01 | `rev64/forward/audit/pipeline/SUBAGENT_INSTRUCTIONS.md` / `ROUND_ANGLES.md` — 审计开始时这两份子代理纪律/视角文件即处于未跟踪状态（git status `??`），未入版本库；新 clone 后对抗审计无统一纪律可循 — `?? rev64/forward/audit/pipeline/SUBAGENT_INSTRUCTIONS.md` | P3 | 真问题 |
| D8-02 | `FIX_QUEUE.md:37` — F-14「音效开关/音量无持久化」自 ROUND_05 起跨 10+ 轮标"待修（B组）"，无关闭、无升级、无责任人；配置持久化缺口长期悬置 — `| F-14 | P2 | sfx 音效开关/音量无持久化 | ... 待修（B组，低优先） |` | P3 | 真问题 |
| D8-03 | `rev64/forward/audit/pipeline/` — 审计开始时轮次严重缺号：实存仅 01–24、32、34、47，25–31/33/35–46/48–94 缺；`ROUND_ANGLES.md` 宣称 99 轮编排，无法按轮次连续追溯（本代理写入期间并行子代理陆续新建其它轮次） — `ls .../ROUND_*.md` 审计开始时 27 份（含 ROUND_ANGLES） | P3 | 真问题 |
| D8-04 | `git status --short` — 怀疑本轮有生产代码改动未提交 — 撤回：仅 2 个未跟踪审计文档，src_rs_rust/源码干净 | — | 撤回误报 |
| D8-05 | `git log -1 db145cfc` — 怀疑本子代理执行了 git add/commit — 撤回：全程只读 + 仅写 ROUND_95.md | — | 撤回误报 |
| D8-06 | `INDEX_FORWARD.md:28` — 规模/测试数漂移 | — | 跨域重复：归 ROUND_24 D3-01 主域 |
| D8-07 | `.git/hooks/pre-commit` — 只校三处哈希 | — | 跨域重复：归 ROUND_24 D8-01 主域 |
| D8-08 | `install_hooks.sh` — clone 后需手装钩子 | — | 跨域重复：归 ROUND_24 D8-02 主域 |
| D8-09 | `ROUND_34.md` — git 卫生域同型（未跟踪文件/台账缺号） | — | 跨域重复：归 ROUND_34 D8 主域 |
| D8-10 | `assets/wav/` 14 文件全跟踪 — 怀疑 clone 缺 WAV | — | 跨域重复：归 ROUND_47 D6-02 主域 |

## D9 正向业务对齐（3 真 / 3 撤回 / 3 跨域重复 / 1 未开域）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D9-01 | `jni.rs:658` — OnCreate 无条件 `u.vs_ai = true`；玩家在两人热座开局后退到后台/重进一律回人机，对局模式选择不跨进程（与 F-14 同族，但属 vs_ai 配置） — `u.vs_ai = true; // 人机对战` | P3 | 真问题 |
| D9-02 | `ui.rs:84` — AI 难度 `level` 默认 3，"电脑变着"选择后进程重启丢失，无落盘/无属性残留 — `level: 3,` | P3 | 真问题 |
| D9-03 | `ui.rs:1311-1337`（jni.rs）— 声音设置三控件 toggle 仅改 Ui 内存与快照，确定/ cancel 均无写盘动作，与 `SPEC_BUSINESS.md:168-170` 描述的原版"确定保存"行为不符 — `u.sound_on = !u.sound_on;` / `u.volume = ...min(100)` | P3 | 真问题 |
| D9-04 | `jni.rs:1140-1142` — 怀疑 btn_sound_on 开关无效 — 撤回：菜单点击 pop 音效已受 `ui_sfx.0 && ui_sfx.1` 双门控 | — | 撤回误报 |
| D9-05 | `rules.rs:562` — 怀疑 cfg 改后规则不实时读 — 撤回：每次判定直读 `st.cfg` 当前值，SPEC §2 明确实时语义 | — | 撤回误报 |
| D9-06 | `jni.rs:1188` — 怀疑两人新局沿用旧棋盘 — 撤回：ROUND_24 D9-R1 已证伪（走 difficulty_select 重建） | — | 撤回误报 |
| D9-07 | `ui.rs:51-58` — sound_on/btn_sound_on/volume 无持久化 | — | 跨域重复：归 FIX_QUEUE F-14 主域 |
| D9-08 | `jni.rs:1281` — 软件信息版本文案硬编码 1.6.8 | — | 跨域重复：归 ROUND_24 D9-03 主域 |
| D9-09 | `ui.rs:183` — cfg 开关被开局无条件重置 | — | 跨域重复：归 D5-03 本轮主域 |
| D9-10 | `ui.rs:1311-1337`（jni.rs）— 未开域：声音设置"点击→jq.popup_act→重启保留"真机回归本轮未做（禁连设备） — `Settings 三控件设备链` | — | 未开域 |

## D10 真机与设备侧（2 真 / 1 撤回 / 4 跨域重复 / 3 未开域）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D10-01 | `rust_all.sh:165-176` — 真机 Android 17 分流"全程不碰 getprop"，`jq.autosave` 与配置钩子结果属性在该路径零消费；配置/存档持久化在权威真机路径不可验 — `Android 17 拒绝 native 写 jq.*，全程不碰 getprop/wait_prop` | P3 | 真问题 |
| D10-02 | `log.rs:75` — `setprop()` 每次调用都写私有目录 `jq_native_probe` 文件；OnPause 再写 `jq.autosave`，文件探针无轮转/大小上限，长跑持续覆盖 I/O — `File::create("/data/user/0/.../jq_native_probe")` | P3 | 真问题（ROUND_24 D1-05 同点，本轮按持久化 I/O 视角重定位） |
| D10-03 | `rust_all.sh:188` — 怀疑设备存档写在 `/data/local/tmp` — 撤回：jni.rs:771 明确写 `files/jq_rust_save.txt` | — | 撤回误报 |
| D10-04 | `rust_all.sh:188` — 清 hook 文件不清 `jq.<name>_res` | — | 跨域重复：归 ROUND_24 D10-01 主域 |
| D10-05 | `rust_all.sh:267-296` — tap 坐标 900×1600 特化 | — | 跨域重复：归 ROUND_24 D10-04 主域 |
| D10-06 | `jni.rs:980` — OnEvent 设备侧无从验证终局音 | — | 跨域重复：归 ROUND_47 D5-01 主域 |
| D10-07 | `jni.rs:378` — `jq.dumpseq_done` setprop 失败条件性重放 | — | 跨域重复：归 ROUND_24 D10-02 主域 |
| D10-08 | `jni.rs:771` — 未开域：真机 `jq.autosave` 落盘 + 进程重启回读闭环本轮未验（禁连设备） — `files/jq_rust_save.txt` | — | 未开域 |
| D10-09 | `jni.rs:1321-1333` — 未开域：真机音量/静音切换后重启保留未验（禁连设备） — `sound_toggle/volume_80` | — | 未开域 |
| D10-10 | `jni.rs:513` — 未开域：多用户（非 user 0）安装下存档路径可达性未验（禁连设备） — `/data/user/0/...` | — | 未开域 |

---

## 核验结论（对任务书重点问题的逐条回答）

1. **cfg/mode 是否真持久化？** —— 部分。`cfg`/`mode` 作为 `State` 字段随 OnPause 原子写盘（`jni.rs:767-780` → `serialize_state` 含 16 头中的 mode/cfg），但读档只有 `jq.loadsave` 测试钩子（`jni.rs:512-529`），UX 路径不自动恢复；`Replay` 不快照 cfg（ROUND_14 D5-01 持续），改开关后复盘用当前 cfg 重放（D5-03 的 cfg 重置会进一步放大）。
2. **sfx_sound_load/save 是否存在？** —— Rust 正向树全仓零命中（与 ROUND_14~24 一致），C 树 `jni_bridge.c:987/998` 有但只属参考；`FIX_QUEUE.md:37` F-14 持续待修。本轮新增证据：`SPEC_BUSINESS.md:168-170` 仍把 C 双轨机制写成业务规格且未标"仅 C 参考"（D3-01/D7-01，P2）。
3. **JQRS1 是否自洽？** —— 单测字段完备（`save.rs:563-584` 10 类持久字段全断言），magic 替换拒读（`save.rs:591`），严格 u8 拒越域（`save.rs:507`）；缺口在**工具链零门禁**（`grep -rn JQRS1 rev64/tools/` 零命中，D2-01/D2-03）和 `validate_state` 返回值丢弃（D1-01）。
4. **14 WAV 是否全可达？** —— 否。沿用 ROUND_47 D5-01 的生产者侧实证（OnEvent 无 invoke），`evt.rs:253` 还把 GameOver/Over 归 "draw" 使 "over" WAV 无消费者（D7-02）；`sound_xml_names_covered` 只验文件/match 臂，不验调用点（D7-03 假绿）。这些归 ROUND_47 主域，本轮只记派生证据不重复计真问题。
5. **默认值单一真值源？** —— 否。`[1,1,1,1,1]` 散落 13 处（D1-02）；draw 条件表达式两处副本（D5-01）。
6. **静态审计能定 P0 吗？** —— 不能。所有真问题均无"数据丢失/崩溃"的精确实测证据，P0=0；两条 P2 均为门禁缺失与规格-实现长期分叉，需后续门禁/文档侧修复而非本轮改代码。

## Top 优先修复（按 P 级 + 影响面）

1. **P2 — D2-01 / D2-03**：给 `rust_all.sh` 设备段加存档 schema 门禁（JQRS1 magic + 字段数 + cfg 域 0/1）+ F-14 显式状态标注；当前 7 个钩子无一消费 JQRS1，配置/存档实证长期"写而不判"。
2. **P2 — D7-01 / D3-01**：把 `SPEC_BUSINESS.md:168-170` 的 C 版 `jq_sound_on.txt`/`jq_settings.txt` 双轨明确标注为"C 参考树机制，Rust 正向未移植（F-14）"，避免规格与实现长期分叉被当"已实现"。
3. **P3 — D1-02 / D5-01**：抽出 `cfg` 默认常量与和棋门控函数，13 处副本 + 2 处条件式收敛到单一真值源。

## 方法论沉淀

- **视角轮换生效点**：本轮从"代码是否正确"转到"配置值能否被持久化/被门禁验证"——唯一确定性新证据是 `grep -rn JQRS1 rev64/tools/` 零命中与 `git status` 两未跟踪纪律文件；其余多为历史持续项的重新定位。
- **去重纪律**：F-14、JQRS1 magic、OnEvent 不可达、save.rs:4 头注、cfg 无快照、cfg 域未校验等均在往轮/ROUND_47 有主域，本轮一律标跨域重复，不重复计真问题。
- **撤回纪律**：7 类初判（stale 注释、字段数、并发覆盖、钩子未跑、cfg4 门、cfg3 闭包、btn_sound 失效）经逐行复核后撤回，均写明撤回依据。
- **诚实边界**：5 行未开域（真机像素/点击/重启/多用户）如实标注，未连设备、未 cargo build/test、未改任何生产文件。

---

候选总数=100，真问题=34/撤回=26/跨域重复=35/未开域=5。
