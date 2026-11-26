# 对抗审计台账 ROUND 51

> 生成：2026-11-25 ｜ 任务书：`BRIEF_51.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：2 个未跟踪指令文件（`ROUND_ANGLES.md` / `SUBAGENT_INSTRUCTIONS.md`，harness 注入，非本轮改动；他代理并发产出其它 ROUND）｜ 方法：静态逐行审计（未连设备、未 build/test、仅只读 grep/sed）
> 本轮主视角：**并发与锁（Mutex/static/跨线程/重入/原子序）**

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | Mutex/static/原子配对/线程生命周期 | 3 | 4 | 3 |
| D2 工具链门禁 | 固定 sleep/轮询/判据吞噬 | 2 | 3 | 5 |
| D3 文档一致性 | 规格↔代码并发口径/文档自洽 | 3 | 2 | 5 |
| D4 渲染 GL | surface 静态标志/跨线程窗口/缓存 | 2 | 3 | 5 |
| D5 事件规则 | 测试钩子跨线程改生产态/去重 | 2 | 4 | 4 |
| D6 交付物包管理 | 哈希基准/并发编译口径 | 2 | 2 | 6 |
| D7 翻译忠实度 | 正向规格的并发前提 vs 实现 | 3 | 2 | 5 |
| D8 git 卫生与规范 | 钩子/工作树/流水线状态 | 0 | 3 | 7 |
| D9 正向业务对齐 | 人机/热座/动画反馈时序 | 1 | 3 | 6 |
| D10 真机与设备侧 | 钩子泵时序/属性竞态（只读分析） | 1 | 3 | 6 |
| **合计** | | **19** | **29** | **52** |

分级：**P0 = 0**（静态审计无设备实测、无数据丢失实锤）／**P1 = 0**／**P2 = 4**／**P3 = 15**。
未开域：**0**（10 域全开；D8 本轮未找到可复现的新真问题，如实记 0，不凑数）。

---

## D1 代码质量（3 真 / 4 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `jni.rs:195-216` + `:607-628` + `asset.rs:162-166` — 4 组 FX「cell + ms」拆成两个原子量：主线程 `fx_capture/fx_flip` 先写 cell 后写 ms，渲染线程 `board_snapshot` 分别 Acquire 读，可拿新 cell + 旧 ms（或反），动画打在错误格/错误时长；与 ROUND_15 已修的 `G_RENDER_WH` 同型未覆盖处 | P2 | 真问题 |
| D1-02 | `wgpu_thread.rs:68` + `:90-95` + `:103` + `:112` — `COMMIT` 是单一全局、跨 start 周期复用：上一轮被 detach 的旧线程若仍卡在 `:90-93` 等 COMMIT，本轮 start 在 `:68` 清 false、`:103` 置 RUNNING=true、`:112` 再置 true 放行旧线程，旧线程在 `:95` 写 RUNNING=false 会**覆盖新线程的 true** → stop() 误判线程已退、双 spawn 窗口 | P2 | 真问题 |
| D1-03 | `jni.rs:155,866,901` — `G_MOVES` 走子计数 AtomicU32 只 `fetch_add` 无任何读取点（全仓仅 3 处），且用 SeqCst 却无同步语义消费者 = 写而不用 + 过度排序 | P3 | 真问题 |
| D1-04 | `jni.rs:121,730` — 怀疑 `G_VM` 以 Relaxed 跨线程发布裸指针无 happens-before — 撤回：`start()` 内 `thread::spawn` 本身建立 happens-before，且指针值作参数传入线程，无数据竞争 | — | 撤回误报 |
| D1-05 | `jni.rs:376-378` — 怀疑 `DUMP_SEQ` load→store 非原子致双转储 — 撤回：`run_test_hooks` 真机唯一调用点在渲染线程（`:216`，setRenderer 移除后 OnUpdate 不再回调），单线程 check-then-set | — | 撤回误报 |
| D1-06 | `log.rs:99-101` — 怀疑 `FIRED` 去重 contains/insert 两次加锁 TOCTOU（FIX_QUEUE F-22）— 撤回：现为单次 `set.insert(name)` 持一把锁，F-22 所述旧结构已不存在 | — | 撤回误报 |
| D1-07 | `jni.rs:857-876` — 怀疑翻棋分支 `with_game` 改盘后 `with_lock` 清选中跨两个临界区产生撕裂 — 撤回：两调用同在主线程，渲染快照偶发多一帧高亮为视觉瞬态非规则错误 | — | 撤回误报 |
| D1-08 | `jni.rs:605-634` — `board_snapshot` 三次独立 `with_lock`（sel/pending/棋盘）跨临界区 — 归 ROUND_24 D1-01 主域 | — | 跨域重复 |
| D1-09 | `jni.rs:303-316` vs `:346-359` — `with_lock`/`with_game` 各复制一份 Game 懒初始化 — 归 ROUND_24 D1-09 主域 | — | 跨域重复 |
| D1-10 | `sfx.rs:107-123` — MP_POOL 持锁跨 JNI（release/new_global_ref）— 归 ROUND_47 D1-01 主域 | — | 跨域重复 |

## D2 工具链门禁（2 真 / 3 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `rust_all.sh:143-144` — `adb_ensure()` `adb connect` 后固定 `sleep 1`，无二次探活即返回；慢连接设备后续首条 `getprop` 拿到 offline 串判假 FAIL，违反 CODE_STYLE §11 | P3 | 真问题 |
| D2-02 | `real_device.sh:65-67` — `force-stop; sleep 1` + `am start -W; sleep 4` 固定等待，不轮询 pid/出屏属性；与同仓 `rust_all.sh` 已轮询化口径分叉 | P3 | 真问题 |
| D2-03 | `rust_all.sh:227-230` — 怀疑场景色数 8×1s 固定轮询 — 撤回：已有 `check_scene_colors` 轮询 + break，非固定单次 sleep | — | 撤回误报 |
| D2-04 | `rust_all.sh:265-274` — 怀疑三段触摸判据用固定 sleep 丢中间态 — 撤回：已改逐段 `wait_prop`，注释自承旧版固定 sleep 已修 | — | 撤回误报 |
| D2-05 | `rust_all.sh:312` — 怀疑重进 pid 检查无超时保护 — 撤回：5×1s 有界循环 + adb_ensure，属轮询而非无界等待 | — | 撤回误报 |
| D2-06 | `rust_all.sh:331-339` — 钩子结果属性只要非 NONE 即 PASS，`fail` 被当成功 — 归 ROUND_24 D2-01 | — | 跨域重复 |
| D2-07 | `rust_all.sh:59` — 测试门禁「≥1 条 ok」不校总数 — 归 ROUND_24 D2-02 | — | 跨域重复 |
| D2-08 | `game_dev_pipeline.sh:74` — G1 用 `--quick`，G1 绿不代表全量 — 归 ROUND_24 D2-06 | — | 跨域重复 |
| D2-09 | `game_dev_pipeline.sh:152-155` — G6 只验 BRIEF 生成，不验 ROUND 台账 — 归 ROUND_24 D2-07 | — | 跨域重复 |
| D2-10 | `rust_all.sh:189,303,358` — 固定 `sleep 2` 重启等待 — 归 ROUND_54 D10-10 主域 | — | 跨域重复 |

## D3 文档一致性（3 真 / 2 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `WGPU_RENDER_DESIGN.md:71-79` vs `:113-121` — §6 五判据仍全标 PENDING「No route to host」，§9 同文档又记「5 判据已真机执行 PASS（10.0.182.152）」；`MANIFEST.md:26`亦记 PASS — 同文档前后互斥，读者无法判定当前态 | P2 | 真问题 |
| D3-02 | `WGPU_RENDER_DESIGN.md:103-105` — §8 待办仍指向 `src/render.rs` build_pipeline / `OnGraphCreate`；实现已迁 `src/render/gpu.rs` + `jni.rs:1503 OnGraphChange`，路径与函数名均失效 | P3 | 真问题 |
| D3-03 | `GAME_DEV_GUIDELINE.md:24` — 规范称「渲染线程 OnUpdate 与 OnTouch 主线程持同一把 g_mutex」；`jni.rs:961-963` 明示 setRenderer 已移除、OnUpdate 不再回调，渲染线程改走 `board_snapshot` 三次短锁 | P3 | 真问题 |
| D3-04 | `CODE_STYLE.md:100-105` — 怀疑 §12 多线程 GL 竞态条目与 Rust 实现冲突 — 撤回：该节明示 C `F_9d43c/F_9e760` 域，属允许的事实源经验，非 Rust 实现依据 | — | 撤回误报 |
| D3-05 | `WGPU_RENDER_DESIGN.md:93-97` — 怀疑 §7 诚实边界「链接通过 ≠ 出屏达成」与 §9 冲突 — 撤回：§7 是通用边界声明，§9 为后续补录，非同一断言 | — | 撤回误报 |
| D3-06 | `INDEX_FORWARD.md:28` — 规模数字 8092 行/135 测试过期 — 归 ROUND_24 D3-01 | — | 跨域重复 |
| D3-07 | `SPEC_HUMAN_PLAY.md:271-276` — §9.4 AI 门控未同步催办/缓冲 — 归 ROUND_24 D3-03 | — | 跨域重复 |
| D3-08 | `save.rs:3` vs `:123-125` — 模块头与实现矛盾 — 归 ROUND_24 D3-04 | — | 跨域重复 |
| D3-09 | `BRIEF_51.md:23` — 死链 `INDEX_REVERSE_REFERENCE.md` — 归 ROUND_32 D8-01 主域 | — | 跨域重复 |
| D3-10 | `FIX_QUEUE.md:99` — F-22「FIRED contains/insert TOCTOU」队列项未标已修 — 归 ROUND_16 F-22 主域（本轮 D1-06 已核验代码侧消失） | — | 跨域重复 |

## D4 渲染 GL（2 真 / 3 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `render/gpu.rs:164` + `:168-177` + `:269` + `wgpu_thread.rs:262` — `SURFACE_MODE` 全局只在 opt-in 且 create_surface 成功时置 true，失败/未 opt-in 分支**从不复位**：上一 Activity 开过 surface 后删 opt-in 文件或 surface 降级，新 GpuRenderer 仍按 `window=Some(win)` 且渲染线程跳过 `native_window_draw` → 全黑 | P2 | 真问题 |
| D4-02 | `render/gpu.rs:269-270` — `window` 字段由全局 `SURFACE_MODE` 决定，而 `surface` 字段由本次 init 的局部结果决定；两者可不一致（surface=None 但 window=Some），Drop 释放一个从未由本实例取得的强引用 | P3 | 真问题 |
| D4-03 | `wgpu_thread.rs:222-228` — 怀疑 `surface_frame_size` 失败回退 `render_size()` 再 `set_render_size` 写回会覆盖 OnGraphChange 真值 — 撤回：回退读的就是刚写入的 `G_RENDER_WH`，写回同值 | — | 撤回误报 |
| D4-04 | `asset.rs:218-241` — 怀疑 24 个 `OnceLock` 缓存并发首帧初始化竞态 — 撤回：OnceLock 保证单次初始化且返回 `&'static` 共享引用 | — | 撤回误报 |
| D4-05 | `log.rs:34-59` — 怀疑 `native_window_draw` 跨线程写 buffer 与 Java Canvas 冲突 — 撤回：调用点 `wgpu_thread.rs:277` 与 surface 模式互斥（`:262` 分支守卫），单渲染线程 | — | 撤回误报 |
| D4-06 | `wgpu_thread.rs:209-229` — `cached_size` 首帧后不重读 — 归 ROUND_24 D4-01 | — | 跨域重复 |
| D4-07 | `wgpu_thread.rs:121-124` — `attach_current_thread()` 无 detach — 归 ROUND_24 D4-02 | — | 跨域重复 |
| D4-08 | `render/gpu.rs:159` — opt-in 路径硬编码单一真值源缺失 — 归 ROUND_43 D4-03 | — | 跨域重复 |
| D4-09 | `wgpu_thread.rs:300` — 帧末固定 sleep 400ms — 归 ROUND_24 D4-07 | — | 跨域重复 |
| D4-10 | `render/gpu.rs:619` — `catch_unwind` 包 create_surface_unsafe 的错误传播 — 归 ROUND_15/16 同域已记 | — | 跨域重复 |

## D5 事件规则（2 真 / 4 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `jni.rs:409-424` — `run_test_hooks` 在**渲染线程**用 `with_lock` 直接改生产 `st.cells[25]/[30]`、`st.turn` 并走 try_move；主线程的 OnTouch 只在各自 `with_lock` 内受互斥保护，两段逻辑操作间可插入玩家走子 → 测试钩子改掉真实局面（gated on `jq.mutualtest` 但无屏态/回合前置） | P3 | 真问题 |
| D5-02 | `jni.rs:566-572` — `overtest` 钩子从渲染线程写 `st.stage=Over / winner=Blue` 并 `set_screen(Game)`，与主线程终局判定无互斥顺序约定；钩子一旦残留可把在玩对局直接判结束 | P3 | 真问题 |
| D5-03 | `jni.rs:183-192` — 怀疑 `ai_schedule_reply`/`ai_force_due` 两个 Release store 与 `:812` 清零非 CAS 会丢排期 — 撤回：三处均在主线程（OnTouch/OnTimer）串行 | — | 撤回误报 |
| D5-04 | `jni.rs:268-286` — 怀疑 `INV_REPORTS` fetch_add Relaxed 与 setprop 顺序使报告计数不准 — 撤回：计数仅限速，非判据真值 | — | 撤回误报 |
| D5-05 | `log.rs:98-119` — 怀疑 `hook_triggered` 读 `_res` 与删文件在 FIRED 锁外有 TOCTOU — 撤回：FIRED 单次 insert 已保证同名只一个调用者进入；跨进程 `_res` 由 harness 触发前写 NONE | — | 撤回误报 |
| D5-06 | `jni.rs:555-563` — 怀疑 `MENU_HOOK_DONE` load→store 竞态可双触发 — 撤回：真正去重由 `hook_triggered` 的 FIRED 集合承担，MENU_HOOK_DONE 只是附加门 | — | 撤回误报 |
| D5-07 | `jni.rs:190-192` — AI 催办与 320ms 动画窗口冲突 — 归 ROUND_24 D5-05 | — | 跨域重复 |
| D5-08 | `jni.rs:937-943` — pending 缓冲在 AI `ai_pick=None` 时永不兑现 — 归 ROUND_24 D5-06 | — | 跨域重复 |
| D5-09 | `jni.rs:1479` — 连点 Option 覆盖写丢前值 — 归 ROUND_24 D5-04 | — | 跨域重复 |
| D5-10 | `jni.rs:247-291` — inv_check 跨调用快照假 over3（结构已改局部）— 归 ROUND_24 D5-02 | — | 跨域重复 |

## D6 交付物包管理（2 真 / 2 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `dist/MANIFEST.md:15` — 32 位 so 基准仍写 `d8c98fd9`（自注 R24 重编），AGENTS.md R26 交付基准已刷到 `08111239`；连续两轮重建未回写交付清单 | P3 | 真问题 |
| D6-02 | `dist/MANIFEST.md:11-12` — phase2/3 记「JNI cnvcs 前缀由 build_phases 内建产出」，而 `MANIFEST.md:28-32` 又记包名演进待正向会话承接；同一清单对 JNI 前缀/包名是否已同步口径摇摆（并发改包名场景易误判） | P3 | 真问题 |
| D6-03 | `dist/MANIFEST.md:25` — 怀疑「本地 target/so 不作基准」与 `rust_all.sh:164` 设备对账矛盾 — 撤回：实读该行即以 APK 内 so 为基准，同脚本对账口径一致（并发编译防护设计为正面证据） | — | 撤回误报 |
| D6-04 | `dist/MANIFEST.md:22` — 怀疑 APK md5 与 INDEX:65 漂移 — 撤回：实算三方一致（`81808a84…`） | — | 撤回误报 |
| D6-05 | `dist/MANIFEST.md:17` — 64 位 so 基准指向 C 参考树 — 归 ROUND_24 D6-01 | — | 跨域重复 |
| D6-06 | `dist/MANIFEST.md:2` — 生成日期过期 — 归 ROUND_32 D6-01 | — | 跨域重复 |
| D6-07 | `hash_baseline_consistency_check.py:66-80` — 只核三处哈希 — 归 ROUND_24 D6-04 | — | 跨域重复 |
| D6-08 | `rebuild_rust_apk.sh:74-76` — 全量 spak_res vs refs 清单分叉 — 归 ROUND_24 D6-02 | — | 跨域重复 |
| D6-09 | `build_phases.sh:89-108` — 按 refs 注入与 Rust 全量口径分叉 — 归 ROUND_24 D6-03 | — | 跨域重复 |
| D6-10 | `dist/MANIFEST.md:39-45` — 真机 IP 146→152 漂移口径 — 归 ROUND_32/43 设备域主域 | — | 跨域重复 |

## D7 翻译忠实度（3 真 / 2 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `sfx.rs:63-68` + `jni.rs:972-1005` — 音效「无并发覆盖」论证前提是「全部 play() 调用点都在主线程」，但 `OnEvent` 是导出 JNI 入口（`:980` 注释自承「smali 声明但未主动调用」），Java 一旦从非主线程调用即前提失效；正向规格应把条件前提写成约束而非事实 | P3 | 真问题 |
| D7-02 | `wgpu_thread.rs:39-40` + `:132-144` — 注释称 stop 超时 detach 的 UAF「由线程自持 global ref 兜底」，但 `new_global_ref` 失败时 `:133-139` 回退 `view=&view_local`（从 main 传入的 raw），此时兜底不存在；OOM 路径与声明的生命周期保证不符 | P2 | 真问题 |
| D7-03 | `GAME_DEV_GUIDELINE.md:22-23` — 规范写「sfx_play 锁外调（不读 g_state）；MediaPlayer 调用可锁内」，而 Rust `play_sfx_with_env:68` 在锁外却用 `with_lock` 读 `u.volume`，`sfx.rs:107` 又在 MP_POOL 锁内做 JNI；C→Rust 移植口径未重写 | P3 | 真问题 |
| D7-04 | `CODE_STYLE.md:35` — 怀疑「g_state 读写必须 g_mutex」与 Rust `GAME: Mutex<Option<Game>>` 不同源 — 撤回：Rust 用锁封装数据等价满足纪律 | — | 撤回误报 |
| D7-05 | `jni.rs:1652-1660` — 怀疑桌面 stub `render_size()/set_render_size()` 与 Android 版语义分叉 — 撤回：桌面不渲染，stub 为编译期占位，有 `#[cfg]` 明确切分 | — | 撤回误报 |
| D7-06 | `sfx.rs:107-123` — MP_POOL 持锁跨 JNI — 归 ROUND_47 D1-01 | — | 跨域重复 |
| D7-07 | `jni.rs:63-66` — G_ACTIVITY raw ref UAF — 归 ROUND_47 D1-10（主线程串行不可达） | — | 跨域重复 |
| D7-08 | `jni.rs:68` — 注释「锁外播放」与 with_lock 读音量 — 归 ROUND_47 D1-08 | — | 跨域重复 |
| D7-09 | `wgpu_thread.rs:121` — attach 无 detach — 归 ROUND_24 D4-02 | — | 跨域重复 |
| D7-10 | `jni.rs:133-151` — G_RENDER_WH 配对原子化已修 — 归 ROUND_15 D1-N3（正面核验） | — | 跨域重复 |

## D8 git 卫生与规范（0 真 / 3 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `.git/hooks/pre-commit`（本轮只读 `git status`）— 怀疑钩子未安装 — 撤回：`git status --short` 仅见 2 个 harness 指令文件，钩子是否安装不入 status；无只读证据故不计真问题 | — | 撤回误报 |
| D8-02 | `rev64/forward/audit/pipeline/ROUND_ANGLES.md` — 怀疑未跟踪是仓库漏入库 — 撤回：harness 本轮注入的指令文件，属审计运行期产物，非生产源码 | — | 撤回误报 |
| D8-03 | `rev64/forward/audit/pipeline/SUBAGENT_INSTRUCTIONS.md` — 同上，撤回不计 | — | 撤回误报 |
| D8-04 | `BRIEF_51.md:23` — 死链 INDEX_REVERSE_REFERENCE — 归 ROUND_32 D8-01 | — | 跨域重复 |
| D8-05 | `install_hooks.sh` — clone 后须手动安装 — 归 FIX_QUEUE F-24 / ROUND_24 D8-02 | — | 跨域重复 |
| D8-06 | `hash_baseline_consistency_check.py` — 只核三处哈希 — 归 ROUND_24 D8-01 | — | 跨域重复 |
| D8-07 | `adversarial_audit_pipeline.sh:verify` — 仅锚点校验不校候选数 — 归 ROUND_19/54 工具域主域 | — | 跨域重复 |
| D8-08 | `game_dev_pipeline.sh:152-155` — G6 只验 BRIEF — 归 ROUND_24 D2-07 | — | 跨域重复 |
| D8-09 | `adversarial_audit_pipeline.sh:1-16` — 99 轮编排 vs 当前 ROUND 产出不齐（BRIEF×99，ROUND 远少）— 归 ROUND_32 D8 流水线状态主域 | — | 跨域重复 |
| D8-10 | `dist/MANIFEST.md:15` — so 基准漂移属交付域 — 归本轮 D6-01 主域 | — | 跨域重复 |

## D9 正向业务对齐（1 真 / 3 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `jni.rs:857-876` — 翻棋动作在 `with_game` 内成功后，另起 `with_lock` 清 `set_selected(None)`；两段临界区之间渲染线程可抓到「新盘面 + 旧选中」快照，反馈上一局的选中框（玩家可见但无规则危害） | P3 | 真问题 |
| D9-02 | `jni.rs:849-853` vs `:952` — 怀疑 `vs_ai` 在两处独立锁读取导致人机/热座判定分叉 — 撤回：两处同在主线程 OnTouch/OnTimer，期间无切屏入口 | — | 撤回误报 |
| D9-03 | `jni.rs:870` — 怀疑 AI 排期在热座（vs_ai=false）下仍写 G_AI_DUE_MS — 撤回：条件 `u.vs_ai` 显式守卫，热座不排期 | — | 撤回误报 |
| D9-04 | `jni.rs:159` 注释 260ms vs `asset.rs:170` 320ms — 动画窗口口径漂移 — 撤回：归 ROUND_24 D4-05 主域，本行不重复计真 | — | 撤回误报 |
| D9-05 | `ui.rs:256-269` — restart 同屏不清 pending — 归 ROUND_24 D1-02（父会话已结构修） | — | 跨域重复 |
| D9-06 | `ui.rs:191-198` — newgame_confirm 死代码 — 归 ROUND_24 D9-01 | — | 跨域重复 |
| D9-07 | `ui.rs:272-276` — open_ingame_menu 死代码 — 归 ROUND_24 D9-02 | — | 跨域重复 |
| D9-08 | `jni.rs:1275-1282` — 软件信息版本硬编码 — 归 ROUND_24 D9-03 | — | 跨域重复 |
| D9-09 | `ui.rs:182-186` — difficulty_select 重置 cfg — 归 ROUND_24 D9-04 | — | 跨域重复 |
| D9-10 | `rules.rs:404-416` — can_select_for_touch 与 apply_player_cell 语义并存 — 归 ROUND_24 D9-05 | — | 跨域重复 |

## D10 真机与设备侧（1 真 / 3 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `wgpu_thread.rs:216` + `:290-296` — `run_test_hooks`（含 `jq.movetest`/`jq.dumpseq`/`gametest` 全部设备判据钩子）只在渲染循环内调用；任一轮 `catch_unwind` 捕获 panic 后 `:295` `break` 退出循环，此后所有钩子泵永久停摆 → 设备侧判据全 PENDING 且无自愈（stop/start 才恢复） | P3 | 真问题 |
| D10-02 | `jni.rs:402-408` — 怀疑 `jq.mutualtest` 的 mseq/mdone 两次 getprop 与写 `_done` 跨进程竞态 — 撤回：FIRED 进程内去重先于属性判断，双触发不可达 | — | 撤回误报 |
| D10-03 | `jni.rs:371-378` — 怀疑 `jq.dumpseq_done` 在快照前写导致重放丢转储 — 撤回：归 ROUND_24 D10-02 已记，本行仅核验不重复计 | — | 撤回误报 |
| D10-04 | `log.rs:70-71` — 怀疑多进程并发写 `jq_native_probe` 互相覆盖 — 撤回：探针为 latest-wins 诊断文件，非判据真值 | — | 撤回误报 |
| D10-05 | `rust_all.sh:188,358` — 清钩子文件不清 `_res` — 归 ROUND_24 D10-01 / ROUND_43 D10-01 | — | 跨域重复 |
| D10-06 | `rust_all.sh:12` 类 `prop()` 无 adb_ensure — 归 ROUND_24 D10-03 | — | 跨域重复 |
| D10-07 | `e2e_touch_check.sh:32-36` — 触摸坐标 900×1600 特化 — 归 ROUND_24 D10-04 | — | 跨域重复 |
| D10-08 | `rust_all.sh:358` — 真机路线无属性判据 — 归 FIX_QUEUE F-06 主域 | — | 跨域重复 |
| D10-09 | `rust_all.sh:173-183` — wait_prop/wait_changed 固定 15×1s — 归 ROUND_24 D10-05 | — | 跨域重复 |
| D10-10 | `real_device.sh:66-67` — 固定 sleep — 归本轮 D2-02 主域 | — | 跨域重复 |

---

## 核验结论（主视角：并发与锁）

1. **`G_RENDER_WH` 已修范式是否覆盖全部多原子配对？** —— 否。尺寸 w/h 已在 ROUND_15 打包为单个 AtomicU64，但 4 组 FX「cell+ms」仍是两个独立原子（D1-01），主线程写、渲染线程读，存在新 cell + 旧 ms 的撕裂窗口。建议按同范式打包为 AtomicU64 或单结构快照。
2. **渲染线程 start/stop 状态机是否真正闭环？** —— 存在跨周期缺口。`STARTING`/`COMMIT`/`RUNNING` 三个 AtomicBool 在单周期内自洽（F-08 已修 spawn 失败与快失败线程），但 `COMMIT` 跨周期复用且旧线程可被 detach（D1-02），旧线程清 RUNNING 可踩掉新线程的 true。建议把 (STOP bit, GEN, COMMIT) 打包为单个 AtomicU64 CAS 状态机（与 FIX_QUEUE F-21 同向，但本条指出 COMMIT 维度）。
3. **`SURFACE_MODE` 是否跨 Activity 自洽？** —— 否。只在成功分支置 true，失败/非 opt-in 分支不复位（D4-01），且 `window` 字段与 `surface` 字段判定不同源（D4-02），可致降级到 offscreen 后仍跳过 native 出屏 = 全黑。
4. **`FIRED` / `MENU_HOOK_DONE` / `DUMP_SEQ` 的去重是否真有竞态？** —— 当前均已由单次加锁或单线程调用收敛，撤回（D1-05/06、D5-05/06）；FIX_QUEUE F-22 所述 contains/insert 旧结构已不存在，属队列未回写。
5. **`hook_triggered` 钩子能否改生产态？** —— 能，且入口在渲染线程（D5-01/02）；与主线程走子仅靠 GAME 互斥串行，逻辑层无回合/屏态门控。测试装置应改在 clone probe 上验证（多数其它钩子已如此）。
6. **静态审计为何无 P0/P1？** —— 所有发现均为逻辑竞态/视觉瞬态/文档漂移，无逐字节实测的数据丢失或崩溃证据；按纪律 P0 只给精确实测，故 P0=0、P1=0，最高 P2=4。

## Top 优先修复（按 P 级 + 影响面）

1. **P2 — `render/gpu.rs:164,168-177,269` / `wgpu_thread.rs:262`（D4-01/02）**：`SURFACE_MODE` 在每次 init 入口按本次结果显式 store（成功 true / 失败 false），`window` 字段改由本实例 `surface.is_some()` 决定。影响：跨 Activity 重建/开关 opt-in 时可能整屏全黑。
2. **P2 — `jni.rs:195-216,607-628` / `asset.rs:162-166`（D1-01）**：FX cell/ms 打包为单原子快照（或统一进 GAME 锁内快照输出），消除跨线程撕裂动画。
3. **P2 — `wgpu_thread.rs:17,68,90-95,103,112`（D1-02）**：把 COMMIT 纳入按代次配对（如 `AtomicU64` 打包 gen+committed），旧线程只在 `gen` 匹配时清 RUNNING，杜绝旧线程踩新线程。
4. **P2 — `wgpu_thread.rs:39-40,132-144`（D7-02）**：`new_global_ref` 失败时禁止进入渲染循环（或改用独立强引用兜底），否则注释承诺的 detach UAF 兜底失效。
5. **P3 — `jni.rs:409-424,566-572`（D5-01/02）**：mutualtest/overtest 在 clone probe 上验证，不直接改生产 `st`。

## 方法论沉淀

- **同型修复横向扫**：ROUND_15 把 `G_RENDER_WH` 拆包合为单原子，本轮据此逐组核查其它「写两个原子、读两个原子」的配对（FX 4 组），抓到 D1-01；证明「已修一处 ≠ 同型全清」。
- **跨周期 vs 单周期**：并发状态机审计分两层——单周期内的 CAS/commit 已正确（F-08），但周期之间复用的 static（COMMIT / SURFACE_MODE）才是本轮新增缺口。
- **撤回必须写理由**：G_VM Relaxed、FIRED TOCTOU、MENU_HOOK_DONE 竞态、FX 同线程假设等 6 条均逐行读完调用链后撤回，不硬凑真问题。
- **跨域归主域**：board_snapshot 三锁归 D1-01(ROUND_24)、MP_POOL 归 ROUND_47、死链归 ROUND_32 D8-01、固定 sleep 归 ROUND_54，**均不重复计真问题**。
- **纪律与工作树**：本轮仅写 `ROUND_51.md`；未改生产代码、未 `git add`/`commit`、未 `cargo build/test`、未连设备；审计前后工作树只有 harness 注入的 2 个指令文件。

---

候选总数=100，真问题=19/撤回=29/跨域重复=52/未开域=0。
