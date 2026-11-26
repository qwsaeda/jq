# 对抗审计台账 ROUND 52

> 生成：2026-11-25 ｜ 任务书：`BRIEF_52.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：`?? ROUND_ANGLES.md` / `?? SUBAGENT_INSTRUCTIONS.md`（仅这两份指令文档未入库）｜ 方法：静态逐行审计（未连设备、未 cargo build/test）
> 本轮主视角：**数值边界与溢出（整数 / 时间 / 容量 / 70·1000 / 位宽）**

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | 整数运算/位宽/时间基准 | 7 | 2 | 1 |
| D2 工具链门禁 | 脚本数值阈值/轮询次数 | 6 | 1 | 3 |
| D3 文档一致性 | 规模数字/阈值/公式漂移 | 7 | 1 | 2 |
| D4 渲染 GL | 像素容量/超时/魔数 | 7 | 2 | 1 |
| D5 事件规则 | 70·1000 计步/计数边界 | 7 | 1 | 2 |
| D6 交付物包管理 | 尺寸/数量/哈希精度 | 6 | 1 | 3 |
| D7 翻译忠实度 | 原版阈值/域宽语义 | 6 | 2 | 2 |
| D8 git 卫生 | 基准哈希/同步精度 | 5 | 2 | 3 |
| D9 正向业务对齐 | 音量/开关/容量魔数 | 6 | 2 | 2 |
| D10 真机与设备侧 | 固定 sleep/分辨率常量 | 6 | 2 | 2 |
| **合计** | | **63** | **16** | **21** |

分级：**P0 = 0** / **P1 = 0** / **P2 = 5** / **P3 = 58**。
说明：本轮静态审计无设备实测、无 host 探针，按纪律 P0/P1 均不给；真问题按 P2/P3 记。
未开域：**0**（10 域全开；D8 仅找到 5 条低等级真问题，如实记少不凑数）。

---

## D1 代码质量（7 真 / 2 撤回 / 1 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录 ≤60字） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `canvas.rs:25` — `n=(w*h) as usize` 用 i32 做乘法：w/h 为大值溢出、负值转 usize 巨数使 `resize` OOM panic — `let n = (w * h) as usize;` | P2 | 真问题 |
| D1-02 | `jni.rs:184` — AI 应着 due 用墙钟 `SystemTime` 毫秒；时钟回跳会推后/提前到期，回拨则 AI 永不应着 — `store(fx_now_ms() + super::AI_REPLY_DELAY_MS)` | P2 | 真问题 |
| D1-03 | `jni.rs:17-18` — `ai_due_reached` 仅判 `now>=due`，无单调时钟兜底；与 `:184` 同根的软锁面 — `due != 0 && now >= due` | P2 | 真问题 |
| D1-04 | `save.rs:221-222` — `MSE_MAX=1000/TOTAL_MAX=10000` 硬编码，未从 `state.rs:226-227` 的 DRAW_* 单一真值源派生 — `const MSE_MAX: i32 = 1000;` | P3 | 真问题 |
| D1-05 | `render/gpu.rs:347` — `((w*4+255)/256)*256` u32 乘加无 checked；w>2^30 时 debug panic / release 环绕 — `let bpr = ((w * 4 + 255) / 256) * 256;` | P3 | 真问题 |
| D1-06 | `asset.rs:518` — `ah/2 - th` 为 usize 减法，th=(h/8).max(2)；h 极小时欠流 panic（当前 h=46 不可达）— `th, ah / 2 - th, color` | P3 | 真问题 |
| D1-07 | `asset.rs:167-168` — `duration_since(UNIX_EPOCH)` 返 Err（时钟早于 1970）时 `unwrap_or(t)` → dt=0，动画永久满强度 — `.map(|d| d.as_millis() as u64).unwrap_or(t)` | P3 | 真问题 |
| D1-08 | `asset.rs:350` — 疑 `out*ia+sr*a` 越 u16：撤回——`ia=255-a` 故上界 `255*(ia+a)=65025<65535`，数学上不溢出 — `((self.out[di] as u16 * ia + sr * a) / 255)` | — | 撤回误报 |
| D1-09 | `asset.rs:339` — 疑 `src[si+3] as u16 * tint[3] as u16` 越 u16：撤回——255×255=65025<65535 — `as u16 * tint[3] as u16 / 255` | — | 撤回误报 |
| D1-10 | `wgpu_thread.rs:277` — `rw as i32,rh as i32` 的 u32→i32 窄化面归 D4-04 主域，不重复计 — `native_window_draw(cur_win, &rgba, rw as i32, rh as i32)` | — | 跨域重复 |

## D2 工具链门禁（6 真 / 1 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录 ≤60字） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `rust_all.sh:312` — 5 次 pidof 重试固定 `sleep 1`，启动慢于 5s 的真机假 FAIL（CODE_STYLE §11 要求轮询化）— `for pn in 1 2 3 4 5; do ... sleep 1` | P3 | 真问题 |
| D2-02 | `e2e_touch_check.sh:16` — 属性等待 n 次固定 `sleep 1`，无总超时上限；多判据串行堆积 — `v=$(prop "$k"); ... sleep 1; done` | P3 | 真问题 |
| D2-03 | `game_dev_pipeline.sh:152` — `--per-round 100` 硬编码候选数，只传参不校验实际 `ROUND_XX.md` 产出条数 — `bash $TOOLS/adversarial_audit_pipeline.sh --round $next --per-round 100` | P3 | 真问题 |
| D2-04 | `real_device.sh:95` — `N=${1:-200}` 默认 200 次循环硬编码，与 rust_all 的 60 局口径不一致 — `local N=${1:-200}` | P3 | 真问题 |
| D2-05 | `real_device.sh:107` — `sleep 10` 固定等待，冷启动慢/快设备均失真（违反 §11）— `sleep 10` | P3 | 真问题 |
| D2-06 | `rust_all.sh:37` — `awk sw=w/900; sh=h/1600` 浮点换算 tap 坐标，未校验 s>0；wm size 返回 0 时坐标全 0 — `print (sw<sh?sw:sh)` | P3 | 真问题 |
| D2-07 | `rust_all.sh:35` — 疑 `ow=0` 时 `s=0` 致 tap 全 0：撤回——Android `wm size` 恒正，且该行已对空串兜底为 900×1600 — `[ -z "$ow" ] && { ow=900; oh=1600; }` | — | 撤回误报 |
| D2-08 | `rust_all.sh:338` — 钩子结果属性非 NONE 即 PASS（`fail` 也算过）归 ROUND_24 D2-01 主域 — `[ "$RV" != "NONE" ] && break` | — | 跨域重复 |
| D2-09 | `e2e_touch_check.sh:27,55` — `sleep 4` 固定启动等待归 ROUND_24 D2-08 主域 — `sleep 4` | — | 跨域重复 |
| D2-10 | `rust_all.sh:177` — wait_prop 15×1s 固定轮询归 ROUND_24 D10-05 主域 — `while [ $n -lt 15 ]; do ... sleep 1` | — | 跨域重复 |

## D3 文档一致性（7 真 / 1 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录 ≤60字） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `INDEX_FORWARD.md:9` — 记 `20 文件 6,326 行`，实测 src/*.rs 为 20 文件 8,275 行；同文 `:71` 又记 `27 文件 7,562 行`，三处互斥 — `src/*.rs（20 文件 6,326 行）` | P3 | 真问题 |
| D3-02 | `INDEX_FORWARD.md:12` — `jni.rs` 记 1008 行，实测 1684 行（+67%）— `jni.rs | 1008 | JNI 壳` | P3 | 真问题 |
| D3-03 | `INDEX_FORWARD.md:13` — `rules.rs` 记 838 行，实测 1026 行 — `rules.rs | 838 |` | P3 | 真问题 |
| D3-04 | `INDEX_FORWARD.md:14` — `asset.rs` 记 687 行，实测 1185 行（+72%）— `asset.rs | 687 |` | P3 | 真问题 |
| D3-05 | `INDEX_FORWARD.md:19` — `wgpu_thread.rs 235` 行，实测 331 行；同一行内多文件规模均陈旧 — `wgpu_thread.rs 235 / state.rs 236` | P3 | 真问题 |
| D3-06 | `INDEX_FORWARD.md:22` — `render/*.rs（7 文件 1,236 行）`，实测 1,269 行（coord 159 / gpu 641 等）— `7 文件 1,236 行` | P3 | 真问题 |
| D3-07 | `WGPU_RENDER_DESIGN.md:35` — 设计文写 `aPos.y=i/1280*view_h`，现实现已改 `coord.rs` ViewTransform（base*s+letterbox 偏移），数值公式漂移 — `aPos.y=i/1280*view_h` | P3 | 真问题 |
| D3-08 | `INDEX_FORWARD.md:65` — 疑 APK md5 `81808a84…` 已漂移：撤回——本轮禁重打包/禁连设备，无实算哈希证据，不判 FAIL — `md5 `81808a84…`` | — | 撤回误报 |
| D3-09 | `INDEX_FORWARD.md:28` — `8,092 行 / #[test] 135 个` 归 ROUND_24 D3-01 主域（本轮 D3-01 只记内部三处互斥的新面）— `Rust 源码合计 8,092 行` | — | 跨域重复 |
| D3-10 | `render/mod.rs:4` — `纯逻辑层 41 测试` 与实测 154 个 `#[test]` 冲突归 ROUND_32 D1-04 — `纯逻辑层 41 测试不受影响` | — | 跨域重复 |

## D4 渲染 GL（7 真 / 2 撤回 / 1 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录 ≤60字） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `wgpu_thread.rs:27` — `for _ in 0..200` ×10ms=2s 停线程固定超时；超时即 drop handle 分离线程，留 UAF 窗口 — `for _ in 0..200 { ... sleep(10ms) }` | P2 | 真问题 |
| D4-02 | `wgpu_thread.rs:90` — `for _ in 0..1_000_000` yield_now 魔数上限无时间界；父线程异常时最坏百万次空转 — `for _ in 0..1_000_000 { ... yield_now(); }` | P3 | 真问题 |
| D4-03 | `wgpu_thread.rs:151` — `for _ in 0..150` ×33ms≈5s surface 轮询固定上限，慢启动被误判 window_timeout — `for _ in 0..150 { ... sleep(33ms) }` | P3 | 真问题 |
| D4-04 | `wgpu_thread.rs:277` — `rw as i32,rh as i32` 把 u32 surface 尺寸窄化；若尺寸 >2^31 变负传入 native_window_draw — `native_window_draw(cur_win, &rgba, rw as i32, rh as i32)` | P3 | 真问题 |
| D4-05 | `render/geom.rs:119` — `bpr=((w*4+255)/256)*256` 与 `gpu.rs:347` 重复实现且同为 u32 溢出面（魔数副本）— `let bpr = ((w * 4 + 255) / 256) * 256;` | P3 | 真问题 |
| D4-06 | `asset.rs:585` — `255*65/100` 先乘后除且 65 为裸魔数，压暗系数无单一真值源 — `t.dim(0, 0, w, h, 255 * 65 / 100, 255)` | P3 | 真问题 |
| D4-07 | `asset.rs:504` — `n>9_999_999` 数字容量上限裸魔数，与 `EventCounter` u64 计数无派生关系 — `if n > 9_999_999 { return; }` | P3 | 真问题 |
| D4-08 | `render/geom.rs:116` — 疑 `verts.len() as u32` 截断顶点数：撤回——quad 顶点数固定≤数百，远 <u32::MAX — `pass.draw(0..verts.len() as u32, 0..1)` | — | 撤回误报 |
| D4-09 | `render/gpu.rs:348` — 疑 `bpr*h` u32 溢出致 padded 分配错误：撤回——纹理 w,h ≤2048，乘积 <2^31 — `vec![0u8; (bpr * h) as usize]` | — | 撤回误报 |
| D4-10 | `wgpu_thread.rs:209` — `cached_size` 首帧后不刷新归 ROUND_24 D4-01 主域 — `let mut cached_size: Option<(u32, u32)> = None;` | — | 跨域重复 |

## D5 事件规则（7 真 / 1 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录 ≤60字） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `rules.rs:315` — 空移 `moves_since_eat += 1` 用 i32 自增加法；脏档虽钳 1000，但 debug 溢出 panic / release 环绕面仍在 — `st.moves_since_eat += 1;` | P3 | 真问题 |
| D5-02 | `save.rs:222` + `rules.rs:562` — 读档把 total_moves 钳到 10000，而和棋阈值是 1000：合法脏档（9999）走一步即判和 — `st.total_moves.clamp(0, TOTAL_MAX)` vs `>= DRAW_TOTAL_MOVES` | P2 | 真问题 |
| D5-03 | `rules.rs:336` — 炸弹撞旗分支单独 `total_moves += 1`，与 `:401` 通用收口双路径，靠 `stage==Play` 互斥；结构脆弱易双重计数 — `st.total_moves += 1;` | P3 | 真问题 |
| D5-04 | `rules.rs:368` — `mines_cleared[idx] += 1` 依赖 `:225` 的 `<3` 门；门与自增分离，绕过 move_legal 直调 try_move 可越 3 — `st.mines_cleared[me as usize] += 1;` | P3 | 真问题 |
| D5-05 | `rules.rs:225` — 挖雷上限 `3` 为裸魔数，SPEC「工兵最多挖 3 雷」无符号常量真值源 — `st.mines_cleared[me as usize] < 3` | P3 | 真问题 |
| D5-06 | `gametest.rs:72` — `guard < 5000` 单局步数上限硬编码，与和棋 1000 步上限不同源，未收敛局被静默截断 — `while st.stage == Stage::Play && guard < 5000` | P3 | 真问题 |
| D5-07 | `gametest.rs:52` — 四元统计 `(u32,u32,u32,u32)` 计数无溢出保护；多局累积与 60 局基准无容量契约 — `-> (u32, u32, u32, u32)` | P3 | 真问题 |
| D5-08 | `rules.rs:456` — 疑 `flip()` 翻棋计入 70 步：撤回——`:466` 明确不切计步，与 EXPERIENCE_LOG §9「原版翻棋不计步」一致 — `stalemate_after(st); // 不切计步` | — | 撤回误报 |
| D5-09 | `save.rs:16` — `N_REPLAY=512` vs 1000 步长局复盘截断归 FIX_QUEUE F-18 主域 — `pub const N_REPLAY: usize = 512;` | — | 跨域重复 |
| D5-10 | `gametest.rs:75` — 60 局全和棋、判据恒真归 ROUND_24 D5-03 主域 — `case "$GV" in ok:*\|dark:*)` | — | 跨域重复 |

## D6 交付物包管理（6 真 / 1 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录 ≤60字） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `dist/MANIFEST.md:9` — `1435156B` so 尺寸硬编码为纯文本；so 重编后尺寸变化不被任何门禁实算比对 — `armeabi 原版 32 位 so 1435156B STORE` | P3 | 真问题 |
| D6-02 | `dist/MANIFEST.md:11` — `28 WAV 改 STORE` 与 AGENTS「原版 SPAK 全量 18 WAV / 仓内 14 WAV」数量口径不一，文本无单一真值源 — `+ 28 WAV 改 STORE` | P3 | 真问题 |
| D6-03 | `dist/MANIFEST.md:22` — APK 尺寸 `27MB` 与 md5 并列，但只有 md5 有实算门禁，体积膨胀/缩水不可检出 — `（27MB，包名 `com.qwsaeda.junqirs`）` | P3 | 真问题 |
| D6-04 | `dist/MANIFEST.md:23` — JNI 符号数 `14` 仅文本声明，无 `nm -D` 计数门禁绑定 — `14 \`Java_com_qwsaeda_App_*\`` | P3 | 真问题 |
| D6-05 | `dist/MANIFEST.md:37` — `zipalign -p 4` 与 Rust 链 `zipalign -f -p 4` 参数集漂移，4B 对齐口径未统一 — `resources.arsc 4 字节对齐 (zipalign -p 4)` | P3 | 真问题 |
| D6-06 | `dist/MANIFEST.md:42` — `900×1600 非黑 99.0%` 百分比与分辨率双硬编码，未与当前 `wm size` 动态绑定 — `截图 900×1600 非黑 99.0%` | P3 | 真问题 |
| D6-07 | `dist/MANIFEST.md:22` — 疑 APK md5 `81808a84…` 与实产物漂移：撤回——本轮禁重打包/禁连设备，无实算证据 — `md5 = **81808a841b45fc56a9def23ac816856f**` | — | 撤回误报 |
| D6-08 | `rebuild_rust_apk.sh:74` — 全量 spak_res 拷贝口径归 ROUND_24 D6-02 主域 — `cp -f $WS/rev64/dist/spak_res/*` | — | 跨域重复 |
| D6-09 | `build_phases.sh:89` — refs 清单注入与全量口径分叉归 ROUND_24 D6-03 — `inject_spak_res` | — | 跨域重复 |
| D6-10 | `hash_baseline_consistency_check.py:66` — 只核 Rust APK 三处 + phase3 两处归 ROUND_24 D6-04 主域 — `p3_apk = os.path.join(ROOT, "dist/phase3.apk")` | — | 跨域重复 |

## D7 翻译忠实度（6 真 / 2 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录 ≤60字） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `EXPERIENCE_LOG.md:1678` — 原版阈值实锤 `cmp r3,#999 bgt`（>999 即 1000），与 `DRAW_TOTAL_MOVES=1000` 对齐，但 `save.rs:222` 钳 10000 不同源 — `cmp r3,#999 bgt winner=3` | P3 | 真问题 |
| D7-02 | `EXPERIENCE_LOG.md:2535` — 原版「翻棋不进 70 步计步」与 Rust `flip` 对齐；但 `flip` 仍调 `stalemate_after`，脏档 mse=1000 时每次翻棋即和 — `翻棋执行...不写 6B 记录` | P3 | 真问题 |
| D7-03 | `state.rs:9` — 注释称 rank newtype「数值语义 100% 保留原版（含脏 rank 域）」，实为 `rank_of` 把 >12 钳到 RANK_TOP(12)，措辞与行为冲突 — `数值语义 100% 保留原版` | P3 | 真问题 |
| D7-04 | `ai.rs:173` — 脏目标 rank>24 经 rank_norm 钳 12 被当军旗评 1000 分，与「大压小」原文在脏域分叉（注释自承）— `钳到 12 被当军旗评 1000 分` | P3 | 真问题 |
| D7-05 | `save.rs:507` — 解析层严格 u8 域 `0..=255`，但 `validate_state` 的 rank 合法域是 1..24，两层数值真值需分别维护 — `if (0..=255).contains(&v)` | P3 | 真问题 |
| D7-06 | `evt.rs:9` — EV_MINE(5) 名级映射 `Junqi.Move` 与 EV_MOVE(0) 同名不同码，码层/名层两套数值真值需同步，漂移即音效分叉 — `EV_MINE(5) 名级 = "Junqi.Move"` | P3 | 真问题 |
| D7-07 | `rprobe.rs:9` — 疑 case 数 34 与 36 漂移：撤回——`:8-9` 明示 23+11（bridge）=34 合并口径，非缺陷 — `= 34 case 全覆盖` | — | 撤回误报 |
| D7-08 | `gametest.rs:128` — 疑 `if v==0 || v>12 { continue; }` 越界截断丢子：撤回——30 字节布局 rank 合法域 1..12、0 为空位，符合规格 — `if v == 0 || v > 12 { continue; }` | — | 撤回误报 |
| D7-09 | `save.rs:4` — 模块头「复盘=明棋范式强制 revealed=1」归 ROUND_24 D3-04 主域 — `重建强制全 revealed=1` | — | 跨域重复 |
| D7-10 | `SPEC_HUMAN_PLAY.md:358` — §13 追溯矩阵缺新测试归 ROUND_24 D7-01 — `§13 追溯矩阵` | — | 跨域重复 |

## D8 git 卫生与规范（5 真 / 2 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录 ≤60字） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `hash_baseline_consistency_check.py:44` — INDEX md5 正则仅取 8 位前缀 `([0-9a-f]{8})…`，后 24 位漂移不可检出（与 :62 全 32 位比对精度不一致）— `md5 \`([0-9a-f]{8})…\`` | P3 | 真问题 |
| D8-02 | `hash_baseline_consistency_check.py:66` — `if os.path.exists(p3_apk)` 守卫：phase3.apk 缺失时静默跳过核对，交付物丢失不 FAIL — `if os.path.exists(p3_apk) and os.path.exists(MANIFEST)` | P3 | 真问题 |
| D8-03 | `hash_baseline_consistency_check.py:28` — `md5(open(APK,"rb").read())` 无 try/except；文件存在但读失败（权限/截断）时脚本异常崩而非 rc=2 — `hashlib.md5(open(APK, "rb").read()).hexdigest()` | P3 | 真问题 |
| D8-04 | `sync_rust_hash_baseline.py:70` — phase3 实证段只回写 `p3[:8]` 前缀，表格行回写全 32 位；同文档两处精度不同源 — `lambda m: m.group(1) + p3[:8] + m.group(2)` | P3 | 真问题 |
| D8-05 | `sync_rust_hash_baseline.py:56` — `if os.path.exists(MANIFEST)` 守卫：文档缺失时静默跳过同步，无失败返回 — `if os.path.exists(MANIFEST):` | P3 | 真问题 |
| D8-06 | `sync_rust_hash_baseline.py:49` — 疑 `sub_required` 的命中数 `n` 被 `_` 丢弃致失配蒙混：撤回——函数内 `n<1` 已抛 FAIL，`:49` 自述并显式检查 — `out, n = re.subn(pattern, repl, text)` | — | 撤回误报 |
| D8-07 | `.git/hooks/pre-commit:8` — 疑 APK 缺失时钩子跳过哈希检查：撤回——`hash_baseline_consistency_check.py:57` 对 APK 缺失返 rc=2，钩子会 exit 1 — `python3 rev64/tools/hash_baseline_consistency_check.py` | — | 撤回误报 |
| D8-08 | `hash_baseline_consistency_check.py:66-80` — phase0/1/2 哈希不实算归 ROUND_24 D6-04 主域 — `全文仅 p3_apk / APK 两个路径` | — | 跨域重复 |
| D8-09 | `.git/hooks/pre-commit:3` — 钩子装在本地 `.git/hooks` 不入版本库归 ROUND_24 D8-02 — `clone 后需 install` | — | 跨域重复 |
| D8-10 | `.git/hooks/pre-commit:8` — 钩子不校验 INDEX 测试数/行数归 ROUND_24 D8-01 — `只比 md5` | — | 跨域重复 |

## D9 正向业务对齐（6 真 / 2 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录 ≤60字） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `jni.rs:1330` — 音量步进 `+10`、上限 `100`、回绕 `0` 三处裸魔数，与 `sfx.rs:99` 的 `/100.0` 分散；无单一真值源 — `if u.volume >= 100 { 0 } else { (u.volume + 10).min(100) }` | P3 | 真问题 |
| D9-02 | `ui.rs:89` + `:93` — `volume_snap:70` 与 `volume:70` 两处默认音量重复字面量 — `volume_snap: 70,` / `volume: 70,` | P3 | 真问题 |
| D9-03 | `asset.rs:141` — `fx.volume.min(100)` 第三处硬编码上限 100，与 ui/jni/sfx 共四处需同步 — `FX_VOLUME.store(fx.volume.min(100), Relaxed)` | P3 | 真问题 |
| D9-04 | `state.rs:249` — 默认 `cfg:[1,1,1,1,1]` 五开关字面量在 `gametest.rs:68/121` 等 ≥4 处重复 — `cfg: [1, 1, 1, 1, 1],` | P3 | 真问题 |
| D9-05 | `rules.rs:562` — 和棋门 `st.cfg[0]==1` 用数组下标魔数 0，SPEC §2 定义 cfg0=和棋但代码无符号常量 — `if st.cfg[0] == 1` | P3 | 真问题 |
| D9-06 | `ui.rs:221` + `fuzztest.rs:105` — undo 容量 `64` 在实现与断言两处硬编码，改容量须同步改测试 — `if self.undo_stack.len() > 64` / `<= 64` | P3 | 真问题 |
| D9-07 | `jni.rs:1330` — 疑音量 100→0 回绕是 bug：撤回——10 档循环为设计，`sfx.rs:164` `vol(200)==1.0` clamp 测试佐证语义一致 — `u.volume >= 100 { 0 }` | — | 撤回误报 |
| D9-08 | `asset.rs:789` — 疑 `cw.saturating_sub(track_h)/2` 整数除零：撤回——除数为常量 2，非零 — `cw.saturating_sub(track_h) / 2` | — | 撤回误报 |
| D9-09 | `ui.rs:93` — 默认音量 70 无 SPEC 追溯归 D3 文档一致性（SPEC 未记默认值）— `volume: 70,` | — | 跨域重复 |
| D9-10 | `dist/MANIFEST.md:42` — 非黑 99.0% 阈值归 D6-06 主域 — `非黑 99.0%` | — | 跨域重复 |

## D10 真机与设备侧（6 真 / 2 撤回 / 2 跨域重复，只读分析）

| 编号 | 候选（文件:行 — 问题 — 证据摘录 ≤60字） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `rust_all.sh:189` — houdini JIT 竞态用固定 `sleep 2`，违反 CODE_STYLE §11 固定 sleep→轮询 — `sleep 2  # houdini JIT 竞态` | P3 | 真问题 |
| D10-02 | `rust_all.sh:303,318` — 重启后固定 `sleep 2` ×2，慢设备假 FAIL / 快设备拖慢判据 — `sleep 2` | P3 | 真问题 |
| D10-03 | `real_device.sh:149` — `sleep 12` 固定等待，远超必要且无轮询判据 — `sleep 12` | P3 | 真问题 |
| D10-04 | `e2e_touch_check.sh:44` — `sleep 1.5` 小数固定等待，未验中间态属性 — `sleep 1.5` | P3 | 真问题 |
| D10-05 | `real_device.sh:39` — awk `sw=w/900; sh=h/1600` 无 s>0 校验；wm size 异常时 tap 坐标退化为 0 — `print (sw<sh?sw:sh)` | P3 | 真问题 |
| D10-06 | `rust_all.sh:35` — 默认 `ow=900; oh=1600` 分辨率硬编码，非 9:16 设备靠 :37 换算，但默认值无设备实测绑定 — `[ -z "$ow" ] && { ow=900; oh=1600; }` | P3 | 真问题 |
| D10-07 | `rust_all.sh:141` — 疑默认设备 IP `10.0.182.152` 已漂移：撤回——本轮禁连设备，无法验证当前可达 IP，按只读审计不判 FAIL — `DEV=${DEV:-${DEV_DEFAULT:-10.0.182.152:5555}}` | — | 撤回误报 |
| D10-08 | `e2e_touch_check.sh:6` — 疑与 rust_all 默认 IP 分叉：撤回——两处同为 `10.0.182.152:5555`，配置一致非缺陷 — `DEV=${1:-10.0.182.152:5555}` | — | 撤回误报 |
| D10-09 | `rust_all.sh:358` — 真机路线清钩子文件却不清 `jq.<name>_res` 归 ROUND_24 D10-01 — `rm -f /data/local/tmp/jq_hook_*` | — | 跨域重复 |
| D10-10 | `rust_all.sh:173` — wait_prop 15×1s 无总超时归 ROUND_24 D10-05 主域 — `while [ $n -lt 15 ]; do ... sleep 1` | — | 跨域重复 |

---

## 核验结论（对主视角「数值边界与溢出」的逐面回答）

1. **整数溢出面**：`canvas.rs:25`(i32 `w*h`)、`render/gpu.rs:347` 与 `render/geom.rs:119`(u32 `bpr`)、`asset.rs:518`(usize 欠流)、`rules.rs:315/401`(i32 `+=1`) 五类静态可见；其中 `asset.rs:350/339` 两处一度怀疑 u16 溢出，经上界证明（`255*(ia+a)=65025`）**撤回**，不硬凑真问题。
2. **时间基准面**：`jni.rs:173-184` 用 `SystemTime` 墙钟毫秒排 AI 应着，`ai_due_reached` 仅 `now>=due`；时钟回拨可致 softlock（D1-02/03）。`asset.rs:167-168` 时钟早于 epoch 时动画永久满强度（D1-07）。
3. **70·1000 计步面**：阈值常量 `state.rs:226-227` 单一源已建立，但 `save.rs:221-222` 钳值 1000/10000 与阈值不同源，合法脏档（total_moves=9999）一步即和（D5-02）；`flip` 不计步与原版一致（D5-08 撤回）。`N_REPLAY=512` vs 1000 步截断为 FIX_QUEUE F-18 旧项（D5-09 跨域）。
4. **容量/位宽面**：undo 64、挖雷 3、音量 100/步进 10、数字上限 9,999,999、surface→i32 窄化、哈希 8 位前缀 vs 32 位全量，均发现裸魔数或多个真值源副本（D2/D4/D6/D8/D9）。
5. **去重纪律**：与 ROUND_24/32/34/43/47 及 FIX_QUEUE 交叉核对；`cached_size`、`sleep 400`、`INDEX_FORWARD.md:28`、`N_REPLAY=512`、WINDOW_MS 260/320 等旧项一律标跨域重复，不计本轮新增真问题；APK md5 漂移因禁连设备/禁重打包无证据，标撤回而非真问题。
6. **诚实边界**：本轮纯静态、未跑 host 探针、未连设备，故 **P0=0 / P1=0**；所有 P2/P3 均为「定位可复现、影响条件已注明」，不宣称真机实证。

## Top P0

本轮无 P0（静态审计，无设备实测，未发现确凿数据丢失/崩溃级静态证据）。

次优先（P2）供父会话核验：
1. **D5-02** `save.rs:222`+`rules.rs:562` — 读档钳值与和棋阈值不同源，脏档一步即和（结构级修：让钳值从 `DRAW_*` 派生）。
2. **D1-02/03** `jni.rs:17-18,184` — AI 应着用墙钟非单调时钟，回拨 softlock（结构级修：改 `Instant` 相对时钟或单调累加）。
3. **D1-01** `canvas.rs:25` — `w*h` i32 乘 + 负尺寸转 usize 巨值，改 `checked_mul`/`usize` 前置校验。

---

候选总数=100，真问题=63 / 撤回=16 / 跨域重复=21 / 未开域=0。
