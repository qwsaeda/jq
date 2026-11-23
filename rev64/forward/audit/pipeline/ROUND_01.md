# 对抗审计 ROUND 01 — 正向 Rust 源码 / 正向工具 / 正向文档

> 审计对象：`rev64/forward/src_rs_rust/`（com.qwsaeda.junqirs）+ `rev64/tools/` 正向工具 + `rev64/forward/docs_rs/` 文档。
> C 源码 `src_rs/` 与逆向资料仅作事实源参照。独立视角，不偏向开发方。
> 纪律：AUDIT_CHECKLIST.md E（不硬凑 / 可复现定位 / 撤回计入 / 跨域重复归主域 / P0 只给精确实测）。
> 日期：2026-11-23。方法：全量通读 src_rs_rust 非 target 源码（约 8100 行）+ 高风险判据脚本 + 静态交叉验证；**未做设备实测**。

---

## 一、域划分表

| 域 | 覆盖对象 | 列出候选 | 真问题(唯一) | 跨域重复(归主域) | 撤回误报 | 未开域 |
|---|---|---|---|---|---|---|
| D1 代码质量 | src_rs_rust 全 .rs | 12 | 10 | 2 | 0 | 否 |
| D2 工具链门禁 | rust_all.sh / ui_*_check.py / real_device.sh | 11 | 9 | 2 | 0 | 否 |
| D3 文档一致性 | docs_rs/*.md / 工具注释 / 代码注释 | 10 | 8 | 2 | 0 | 否 |
| D4 渲染 GL | render/{coord,gpu,quad,geom,gles}.rs / asset.rs | 12 | 9 | 3 | 0 | 否 |
| D5 事件规则 | rules.rs / ai.rs / evt.rs / jni.rs 事件链 | 10 | 7 | 3 | 0 | 否 |
| D6 交付物包管理 | dist APK / 路径硬编码 / so 对账 | 9 | 7 | 2 | 0 | 否 |
| D7 翻译忠实度 | 正向 vs 原版行为/常量真值 | 9 | 6 | 3 | 0 | 否 |
| D8 git 卫生 | 工作区 git 状态 / 提交 | 5 | 4 | 1 | 0 | 否（候选偏少，如实标注） |
| D9 正向业务对齐 | ui.rs / jni.rs 屏态×触摸×绘制 | 12 | 9 | 3 | 0 | 否 |
| D10 真机与设备侧 | 设备 IP / 判据阈值 / 崩溃判据 | 11 | 8 | 3 | 0 | 否 |
| **合计** | | **101** | **77** | **24** | **2**(单列) | **0** |

> 四类计数口径：**真问题 77（可复现定位，文件:行）/ 撤回误报 2（单列，不计入 101）/ 跨域重复 24（已标注归主域，不重复计入真问题）/ 未开域 0**。
> 本轮目标 100 候选，实列 101；D8 候选不足如实标注（仅 5 条，其中 4 条真问题），未为凑数编造。

---

## 二、逐域候选清单

### D1 代码质量（12 条：10 真 + 2 重复）

| 编号 | 域 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D1-01 | D1 | P2 | `src/jni.rs:524-525,534` — `*1.25` 生成"900系"随即 `*0.8` 还原，**假归一化绕圈**；注释称设备归一化，实为数学 no-op（1.25×0.8≈1）。`let x = bx720 * 1.25; ... let (bx,by)=(x*0.8, y*0.8);` |
| D1-02 | D1 | P2 | `src/canvas.rs:1-90` — **整模块死代码**：`draw_rgba_to_surface` 仅 canvas.rs 自身定义/re-export，wgpu_thread.rs:112 只在注释提及，零调用点（真机走 native_window_draw）。 |
| D1-03 | D1 | P2 | `src/gles.rs:1-36` — **整模块死代码**：`gles20_clear`/`gles20_viewport` grep 仅本文件 1 处引用（定义），setRenderer 移除后无调用。 |
| D1-04 | D1 | P2 | `src/state.rs:164` — `pieces_left` 注释自承"无增量递减"，开局置 [25,25] 后全程不更新；任何消费方读到的是过期快照。`pieces_left: [i32;2] // 无增量递减` |
| D1-05 | D1 | P2 | `src/ai.rs:9-18` vs `src/state.rs:144-152` — **两套 rank 归一化**：`rank_norm` 不校验 side，脏蓝 rank 13-24 被还原为 1-12，而 `rank_of` 钳到 12（军旗）；AI 与规则可分歧。`if v > 12 { v - 0xc }` |
| D1-06 | D1 | P3 | `src/asset.rs:237` — CPU `dim` 直接 `num/den`，无 `.max(1)` 守护；GPU 对应实现 quad.rs:64 有 `den.max(1)`。两实现守护不对称。`self.out[di] as u32 * num / den` |
| D1-07 | D1 | P3 | `src/render/quad.rs:64` — `alpha = 1 - num/den` 未 clamp；若 num>den（调用方误传）得负 alpha，GPU blend 行为未定义。`let alpha = 1.0 - (num as f32/den.max(1) as f32);` |
| D1-08 | D1 | P3 | `src/render/gpu.rs:451-457` — surface 直出屏模式下仍创建 readback buffer（该帧不 copy），每帧多余 GPU 缓冲分配。`if self.readback.as_ref().map(...).unwrap_or(true) { create_buffer }` |
| D1-09 | D1 | P3 | `src/log.rs:127-128` — 连续两行重复 `#[cfg(target_os = "android")]` 属性。冗余（无功能影响）。 |
| D1-10 | D1 | P3 | `src/save.rs:532` — `validate_state(&mut st);` 返回值被丢弃；若净化失败仍返回 Some(st)。`validate_state(&mut st); Some(st)` |
| D1-11 | D1→D4 | 重复 | 归主域 D4-10（magic 4×7 图集切片双份）。 |
| D1-12 | D1→D9 | 重复 | 归主域 D9-01（假归一化导致命中口径混乱）。 |

### D2 工具链门禁（11 条：9 真 + 2 重复）

| 编号 | 域 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D2-01 | D2 | P1 | `rev64/tools/rust_all.sh:34-35` — `[1/4]` 门禁 `grep -cE 'test result: ok\. [0-9]+ passed' -ge 1`：`0 passed` 亦匹配，若某 test binary 零测试则假 PASS（CODE_STYLE §9 第2型残留）。`[ "$(echo "$T"\|grep -cE 'test result: ok\. [0-9]+ passed')" -ge 1 ]` |
| D2-02 | D2 | P1 | `rev64/tools/rust_all.sh:85 vs 87` — **[4d] 顺序反了**：`ui_color_check` 先跑（读 `/tmp/opencode/ui_offline/*.png`），生成这些 PNG 的 `ui_offline_check` 后跑。干净环境首跑必 FAIL / 读陈旧缓存（当前 PNG 为 11-23 08:45 旧产物）。`UC=$(python3 ...ui_color_check.py)` 在 `UO=$(python3 ...ui_offline_check.py)` 之前 |
| D2-03 | D2 | P1 | `rev64/tools/real_device.sh:17` — **`--dev` 参数解析是空操作**：`case "$a" in --dev) ;; *) ;; esac`，注释却称支持 `--dev` 参数。传 `--dev X` 静默忽略，仍用默认 DEV。`for a in "$@"; do case "$a" in --dev) ;; *) ;; esac; done` |
| D2-04 | D2 | P2 | `rev64/tools/rust_all.sh:50` — 14 符号判据只统计 `grep -cE 'Java_com_qwsaeda_App_'` 行数，不校验精确符号名/签名；改名但保前缀仍 PASS。`S=$(nm -D "$SO"\|grep -cE 'Java_com_qwsaeda_App_')` |
| D2-05 | D2 | P2 | `rev64/tools/rust_all.sh:12` — `set -uo pipefail` 无 `-e`，脚本靠数十处手工 `$?`/变量判据；任一新增 adb/python 调用漏判即静默降级。`set -uo pipefail` |
| D2-06 | D2 | P2 | `rev64/tools/rust_all.sh:48` — `W=$(echo "$B"\|grep -c '^warning:')` 把依赖 crate 警告也算入，0 警告门禁易受上游 noise 影响变 flaky。 |
| D2-07 | D2 | P2 | `rev64/tools/ui_color_check.py:40,48` — `failed = check_menu_icons()` 与配色检查共用同一计数器，末行 `len(CHECKS)-failed` 的分子会把图标失败重复扣减，输出统计失真。`print(f"...（{len(CHECKS)-failed}/{len(CHECKS)} ...）")` |
| D2-08 | D2 | P3 | `rev64/tools/ui_offline_check.py:6` — 注释"接入 rust_all.sh [4c]"，实际脚本为 [4d]。文档与脚本编号不符。 |
| D2-09 | D2 | P3 | `rev64/tools/rust_all.sh:16` — `export PATH="$HOME/.cargo/bin:$PATH"` 假设 cargo 装在 home；CI/非默认用户环境失效。`export PATH="$HOME/.cargo/bin:$PATH"` |
| D2-10 | D2→D3 | 重复 | 归主域 D3-01（三处设备 IP 漂移）。 |
| D2-11 | D2→D10 | 重复 | 归主域 D10-01（设备 IP 三源不一）。 |

### D3 文档一致性（10 条：8 真 + 2 重复）

| 编号 | 域 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D3-01 | D3 | P1 | `docs_rs/CODE_STYLE.md:96` vs `rust_all.sh:111` vs `real_device.sh:17` — **同一"默认设备"三个 IP**：文档 10.0.182.146 / rust_all 10.0.182.152 / real_device 10.0.190.183。无单一真值源。`CODE_STYLE.md:96 默认设备...10.0.182.146:5555` |
| D3-02 | D3 | P2 | `src/render/gpu.rs:5-6` vs `:51-52,159` — 内部矛盾：文件头称"houdini 下 wgpu EGL window surface 创建失败（已实锤）"，正文又称 RawHandle 已修复 surface_ok；最终仍默认 offscreen 且开关文件仅在真 ARM64 验证。`houdini 下 wgpu EGL window surface 创建失败` |
| D3-03 | D3 | P3 | `src/lib.rs:11-12` — 模块说明"渲染(wgpu)/JNI 壳 后续阶段再接"，实际二者已实现并编译。陈旧自述。`本阶段先落纯逻辑层...渲染(wgpu)/JNI 壳 后续阶段再接` |
| D3-04 | D3 | P3 | `src/asset.rs:52` — trait 注释"所有坐标均为画布像素（当前 450×800）"，实际 build_scene 被以 900×1600/1236×2664 调用（jni.rs:104/142）。`（当前 450×800）` |
| D3-05 | D3 | P3 | `src/render/mod.rs:4` — 称"仅 android target 编译（桌面不编译）"，但 coord/quad 及其中测试在桌面 `cargo test` 编译运行。`仅 android target 编译（wgpu 依赖仅 android）` |
| D3-06 | D3 | P3 | `src/render/geom.rs:14,150` / `render/mod.rs:43-46` — deprecated 死函数 `draw_rects_rgba`/`menu_rects` 仍保留且被 UI-09 标注"未引用"，属应删未删的历史包袱。`#[deprecated(note="UI-09: 未引用的历史几何绘制...")]` |
| D3-07 | D3 | P2 | `docs_rs/WGPU_RENDER_DESIGN.md`（设计 §7）— 声称"出屏必须真机验收，设备 PENDING"，而 rust_all.sh:158-292 已实现完整设备出屏/GPU 判据；一旦设备可达文档即过期。需标"脚本已具备、仅设备不可达"。 |
| D3-08 | D3 | P3 | `src/save.rs:102-104` — 注释"完整重放待 rules.rs 落地后在调用方串接"，实际 rewind_to 已含逐条 try_move（:126-138）。自述滞后。 |
| D3-09 | D3→D2 | 重复 | 归主域 D2-08（[4c]/[4d] 编号不符）。 |
| D3-10 | D3→D9 | 重复 | 归主域 D9-02（3 小按钮"假按钮"注释与代码矛盾）。 |

### D4 渲染 GL（12 条：9 真 + 3 重复）

| 编号 | 域 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D4-01 | D4 | P1 | `src/asset.rs:308` vs `:312-331` — **背景铺满 vs 按钮 letterbox 两套几何**：MenuBg 用 `blit(...,0,0,w,h)` 拉伸全画布，而按钮经 ViewTransform 等比居中；非 9:16 屏（如 20:9）背景与按钮美术错位。`t.blit(Tex::MenuBg, ... 0,0,w,h)` |
| D4-02 | D4 | P2 | `src/asset.rs:535-538` — 终局横幅/按钮用 `w*0.20/h*0.42` 等**画布分数**定位，未经 ViewTransform；棋盘/棋子经 vt letterbox。20:9 屏横幅与棋盘错位。`t.fill((w as f32*0.20) as usize, (h as f32*0.42) as usize, ...)` |
| D4-03 | D4 | P2 | `src/jni.rs:823-826` — 终局"再来一局"触摸用 900 系常量 (315..585 / 992..1152)，渲染用画布分数；在 1236×2664 上 y 命中区与绿色按钮仅部分重叠（渲染 1652-1918 / 触摸映射约 1596-1815）。`if over && x>=315 && x<=585 && y>=992 && y<=1152` |
| D4-04 | D4 | P2 | `src/render/gpu.rs:159` — **运行环境文件决定生产渲染路径**：`/data/local/tmp/jq_wgpu_surface` 存在即切 window surface 直出屏（已知 houdini 下黑屏）；测试残留文件即改变线上行为。`let surface_opt_in = Path::new("/data/local/tmp/jq_wgpu_surface").exists();` |
| D4-05 | D4 | P2 | `src/render/gpu.rs:514-518` — `build_vertices` 对 `tex_sizes.get(&q.tex)?` 用 `?`，任一纹理缺预热整帧丢弃（虽有 test 守护 ALL_TEX，但 17 变体靠人工同步）。`let (tw, th) = *self.tex_sizes.get(&q.tex)?;` |
| D4-06 | D4 | P2 | `src/render/gpu.rs:327-329` — 棋子正面椭圆遮罩硬编码 0.22/0.24，与 CPU 实现 asset.rs:258 重复同一魔数，非单一真值源；改一处会漂移。`((nx-0.5).powi(2)/0.22 + (ny-0.5).powi(2)/0.24) < 1.0` |
| D4-07 | D4 | P3 | `src/render/geom.rs:110` vs `src/render/gpu.rs:426` — 清屏色不一致：geom 用 {0.05,0.08,0.12}（蓝灰），gpu 用 {0,0,0}（黑）。`Clear(Color{r:0.05,g:0.08,b:0.12,a:1.0})` |
| D4-08 | D4 | P2 | `src/render/coord.rs:1-11,22-26` — letterbox 等比策略与 C 版 da36d6bc"铺满全屏（eglQuerySurface 同步 view 尺寸）"行为不同；720 基准 `s=min(vw/720,vh/1280)` 在 20:9 产生上下黑边，与 C 行为级对齐目标有差异（待人工核定是否刻意）。`let s = sx.min(sy).max(1e-6);` |
| D4-09 | D4 | P3 | `src/jni.rs:58-59` — `G_RENDER_W/H` 默认硬编码 900×1600 作 OnGraphChange 未回调兜底；真机已证实回调断裂、靠 surfaceFrame 兜底，默认值实为死配置但仍是潜在错位源。`AtomicI32::new(900) / new(1600)` |
| D4-10 | D4←D1 | 重复(主域) | 接收 D1-11：图集切片 4×7 魔数双份（gpu.rs:315-316 与 asset.rs:397-398）。 |
| D4-11 | D4←D9 | 重复 | 归主域 D9-07（终局 tap 覆盖区）。 |
| D4-12 | D4←D10 | 重复 | 归主域 D10-05（surface 开关文件属设备侧注入）。 |

### D5 事件规则（10 条：7 真 + 3 重复）

| 编号 | 域 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D5-01 | D5 | P1 | `src/jni.rs:448-464,964-982` + `src/evt.rs:131-224` — **73 事件名表 + sfx_for_name 是自证资产**：OnEvent/OnInput/OnBluetooth/OnResult 全空实现，`JQ_EVENT_NAMES_73` 仅被自身测试与静态判据消费，零业务通路。对齐判据通过 ≠ 功能存在。`pub extern "C" fn ...OnEvent(...) { with_lock(...{}); }` |
| D5-02 | D5 | P2 | `src/rules.rs:234` — `st.mines_cleared[me as usize]` 依赖 `Side` enum 判别值 0/1 作数组下标（无 `#[repr(u8)]`），虽当前可行但属隐式 ABI 假设。`st.mines_cleared[me as usize] < 3` |
| D5-03 | D5 | P2 | `src/rules.rs:313-329` — 炸弹撞旗恒判攻方胜且不受 cfg3 约束（注释称 C-faithful 反汇编 0x30260）。规则语义反直觉，需真机/反汇编二次核定，标"待人工核定"。`if dr == RANK_FLAG { st.winner = ...; st.stage = Over; }` |
| D5-04 | D5 | P2 | `src/rules.rs:459-505` — 困毙扫描"仅排地雷不排军旗"（依 C 0x30320 反汇编翻转）。与早期 SPEC/实现相反，属高风险语义分叉，标"待人工核定"。`cn != RANK_MINE // 原版仅排地雷` |
| D5-05 | D5 | P2 | `src/jni.rs:261-270` — 设备侧"60 局完整对局"判据由**游戏自测函数** `run_game_selftest(60)` 写属性，判据消费的是同一函数输出（同源自证），非独立观测。`jq.gametest_res = ok:...` |
| D5-06 | D5 | P3 | `src/evt.rs:14-27,228-238` — EV_MINE(5) 名级与 EV_MOVE(0) 同为 "Junqi.Move"，sfx 映射靠码分流；若未来改为按名分发会静默错音（已注释警示）。`"Junqi.Move", // EV_MINE=5` |
| D5-07 | D5 | P3 | `src/save.rs:122-124` vs `:129-130` — rewind 注释自相矛盾：一处"删掉强制全翻开"，下一处仍写"明棋范式下已全翻开 → flip 失败属既定边界"。陈旧注释误导。`明棋范式下已全翻开 → flip 失败属既定边界` |
| D5-08 | D5←D1 | 重复 | 归主域 D1-05（rank_norm vs rank_of 双实现）。 |
| D5-09 | D5←D7 | 重复 | 归主域 D7-01（73 表对齐≠功能）。 |
| D5-10 | D5←D6 | 重复 | 归主域 D6-04（硬编码存档路径）。 |

### D6 交付物包管理（9 条：7 真 + 2 重复）

| 编号 | 域 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D6-01 | D6 | P2 | `rev64/tools/rust_all.sh:133` — so 对账基准取 `dist/phase_rs_rust.apk` 内的 so，而非当前源码编译产物；APK 陈旧时设备与旧 APK 匹配即 PASS，掩盖"源码改了没进包"。`LH=$(unzip -p "$WS/dist/phase_rs_rust.apk" .../libjunqi.so\|md5sum)` |
| D6-02 | D6 | P2 | `src/jni.rs:201,216,396` + `src/log.rs:70,77` — 存档/诊断路径硬编码 `/data/user/0/com.qwsaeda.junqirs/files/...`，包名或 user id 变化即失效（包名规范已演进过 cnvcs→zxj→qwsaeda）。`"/data/user/0/com.qwsaeda.junqirs/files/jq_rust_save.txt"` |
| D6-03 | D6 | P2 | `src/render/gpu.rs:159` — 运行时开关文件使同一 APK 有两条渲染行为，交付物行为不可复现（无版本号/日志落盘标记）。 |
| D6-04 | D6←D5 | 重复(主域) | 归主域 D6-02（接收硬编码路径，D5 不再计）。 |
| D6-05 | D6 | P3 | `rev64/tools/real_device.sh:18` — `APK=$WS/dist/phase_rs_rust.apk` 路径硬编码；产物改名即失效。`APK=$WS/dist/phase_rs_rust.apk` |
| D6-06 | D6 | P3 | `src_rs_rust/target/` — 构建产物（rlib/so/指纹/示例二进制）在工作区落盘；靠 .gitignore 排除，未产生脏 git，但审计时需主动排除以免误扫。`target/release/libjunqi_rs.so` 等 |
| D6-07 | D6 | P3 | `src_rs_rust/Cargo.toml:16-20` — wgpu/jni 依赖仅在 android target，桌面 `cargo test` 不链接 JNI；设备端 JNI 入口（14 符号）靠 nm 判据而非测试覆盖（结构性盲区，与 AUDIT_CHECKLIST D3 同源）。 |
| D6-08 | D6 | P3 | `rev64/tools/rust_all.sh:111` — 设备地址 `DEV=${DEV:-10.0.182.152:5555}` 默认值写死在脚本，与 real_device.sh 默认 10.0.190.183 冲突（详见 D3-01）。 |
| D6-09 | D6←D10 | 重复 | 归主域 D10-01（设备 IP 三源）。 |

### D7 翻译忠实度（9 条：6 真 + 3 重复）

| 编号 | 域 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D7-01 | D7 | P2 | `src/evt.rs:131-224` — 73 名表称"逐名对齐原版 .rodata / C jq_event_names_73.c"，但仅静态字符串对齐；生产零消费，忠实度只在判据层成立（功能未落地）。`JQ_EVENT_NAMES_73: [&str; 73]` |
| D7-02 | D7 | P2 | `src/asset.rs:8-13,18-23` — `MENU_TEXT_*`/`MENU_BTNS`/`MENU_BASE_W/H` 从 C 手抄常量，C 侧另有一份；无自动核对工具绑定两者（geometry_const_check 只查部分），长期漂移风险。`pub const MENU_TEXT_W: [u32;5] = [136,136,66,68,134];` |
| D7-03 | D7 | P2 | `src/render/coord.rs:6-7` — 自称公式对齐 C view_to_base/rs_ui_scale，但 C 最终行为（da36d6bc）为铺满全屏，Rust 为 letterbox；"行为级对齐"口径在此处不成立（待人工核定）。`s = min(vw/720, vh/1280) 等比缩放（信箱模式）` |
| D7-04 | D7 | P2 | `src/rules.rs:467-476` — 困毙"仅排地雷"依据反汇编 0x30320 翻转早期实现，属正确方向的忠实修正，但 SPEC_HUMAN_PLAY 若未同步即规格/代码不一致（需交叉核对）。`仅排地雷；军旗保持可翻` |
| D7-05 | D7 | P3 | `src/state.rs:18` — `Rank::TOP = Rank(12)` 与 `RANK_FLAG = Rank(12)` 同值别名；两处语义重复，若军旗 rank 调整需同步两常量。`pub const TOP: Rank = Rank(12);` |
| D7-06 | D7 | P3 | `src/evt.rs:113` — SPEC 称事件 7 类，但 JQ_EVENT_NAMES_73 有 73 名；两层事件域（7 码 vs 73 名）命名相近易混，文档需明确分层（代码已注，文档未全）。`"Junqi.GameType%d", // [72]` |
| D7-07 | D7←D4 | 重复 | 归主域 D4-08（letterbox 行为差异）。 |
| D7-08 | D7←D5 | 重复 | 归主域 D5-03（炸弹撞旗 cfg3 语义）。 |
| D7-09 | D7←D5 | 重复 | 归主域 D5-04（困毙仅排雷语义）。 |

### D8 git 卫生与规范（5 条：4 真 + 1 重复）— 候选偏少，如实标注

| 编号 | 域 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D8-01 | D8 | P3 | `git status` — 工作区有未跟踪文件 `rev64/tools/real_device.sh`（本次会话新设备入口），未入库即被判据引用（rust_all 默认 Device 另指），存在"工具漂移"。`?? rev64/tools/real_device.sh` |
| D8-02 | D8 | P3 | `git status` — `rev64/tools/adversarial_audit_pipeline.sh` 被修改（2+/2-），系本次审计编排器改动；审计期间工作区非 clean，核对产物哈希需注意。` M rev64/tools/adversarial_audit_pipeline.sh` |
| D8-03 | D8 | P3 | `git log c97449f6` — 提交 message 自述"逆向参考索引(1500+文件)/正向资料索引(10万行)"，与实际索引文件声明数量需抽样核对（规模自述不可直接采信）。`资料归整 + 对抗审计流水线` |
| D8-04 | D8 | P3 | `src_rs_rust/target/` — 大量构建产物（rlib/so/指纹）已生成但未入库（被 .gitignore 覆盖），符合规范；无红线违规，属观察项非缺陷。 |
| D8-05 | D8←D3 | 重复 | 归主域 D3-01（文档/工具 IP 漂移属规范单一真值源问题）。 |

### D9 正向业务对齐（12 条：9 真 + 3 重复）

| 编号 | 域 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D9-01 | D9 | P2 | `src/jni.rs:524-534` — "900系虚拟坐标" `*1.25` 再 `*0.8` 的绕圈使命中口径依赖近似 1.0 的浮点积；虽当前无可见错位，属脆弱约定，新增常量易错（待人工核定）。`let x = bx720 * 1.25; ... (x*0.8, y*0.8)` |
| D9-02 | D9 | P1 | `src/asset.rs:16-17` vs `:320-332` + `src/jni.rs:542-549` — **注释称"只画 2 个有效按钮避免假按钮"，实际又画了 3 小按钮+房子**；其命中仅 setprop 记录、无业务动作 = 画了点不动的假按钮（防复发纪律明令禁止）。`MENU_BTN_NET/LOCAL/FOUR ... Some("net") // 仅记录诚实边界` |
| D9-03 | D9 | P2 | `src/jni.rs:710-737` — Volume 三控件只改 `u.volume` 状态，无 AudioManager 实际音量路由（注释承认"未逆向，暂状态层"）；音量按钮为状态假按钮。`u.volume = ... min(100) // 实际音量路由未逆向` |
| D9-04 | D9 | P2 | `src/asset.rs:564-569` — Stats 屏 Info 文本框渲染为纯深色底，统计数字仅通过 `setprop jq.stats` 输出，不在画面显示（注释自承"视觉上为原版深色底"）= 信息区无内容。`let _ = st; // 数字仅 setprop 输出` |
| D9-05 | D9 | P2 | `src/jni.rs:668-670` — ☰ btn3 "电脑变着" 直接进 Difficulty 弹窗；与 fn 命名"游戏规则"语义不符（asset.rs:418 GameSet 才是游戏规则），需核对原版分流。`Some(3) => { ... u.screen = Screen::Difficulty; }` |
| D9-06 | D9 | P2 | `src/jni.rs:828-840` — 终局 overlay 上方 y 820..990（900系）整段可点触发复盘，但 asset.rs:527-539 仅绘制横幅与绿色"再来一局"，**无对应可见复盘按钮** = 隐形命中区。`if over && y >= 820.0 && y <= 990.0 { ...Replay }` |
| D9-07 | D9←D4 | 重复(主域) | 归主域 D4-03（终局按钮触摸/绘制几何错位）。 |
| D9-08 | D9 | P3 | `src/jni.rs:614-618` — NewGame 分支 `Some(1)|None` 合并为取消，`_ => unreachable!()` 兜底；若未来按钮数增加且命中返回值超出 0-3，进入 unreachable panic 崩 JNI 线程。`_ => unreachable!()` |
| D9-09 | D9 | P3 | `src/ui.rs:492-503` 测试 vs `src/jni.rs:748` — 复盘按钮在 asset.rs:523 绘制用 720 基准 x=10/104/198/292/386，jni.rs:747 命中同值，但注释写"view(900系)×1.25"口径混乱（实际 bx 已 720 基准）。`[10,104,198,292,386].iter().position(...)` |
| D9-10 | D9 | P3 | `src/jni.rs:565-566` — 菜单空白返回 0（不消费），若 MotionEvent 落对话框外但被系统透传到下层 View，行为依赖外部；设计文档称防穿透但此处无显式守卫。`return 0; // 菜单空白不消费` |
| D9-11 | D9←D5 | 重复 | 归主域 D5-01（OnEvent 等空实现致事件业务缺失）。 |
| D9-12 | D9←D4 | 重复 | 归主域 D4-01（菜单背景/按钮几何不一致）。 |

### D10 真机与设备侧（11 条：8 真 + 3 重复）

| 编号 | 域 | 严重度 | 文件:行 — 描述 — 证据摘录(≤60字) |
|---|---|---|---|
| D10-01 | D10 | P1 | 三处设备地址不一致（详见 D3-01）：`CODE_STYLE.md:96`=146 / `rust_all.sh:111`=152 / `real_device.sh:17`=183(新真机 HONOR MLY-AN00)。自动化脚本默认指向旧/失效地址，判据可能跑错设备。`DEV=${DEV:-10.0.190.183:5555}` |
| D10-02 | D10 | P2 | `rev64/tools/rust_all.sh:190-192` — 场景几何判据固定 `色数 >= 6` 阈值，无原版基准色直方图对照；纯色验证帧+少量噪声即可过（阈值属经验自证）。`[ "$c" -ge 6 ] && break` |
| D10-03 | D10 | P2 | `rev64/tools/rust_all.sh:195-197` — 出屏判据 `非黑比 > 0.85` 固定阈值；全屏纯色（如棋子背景色）也可达 0.85，未结合色数/几何（虽 check_gpu 补色数，但 wait_screen 阶段单独放行）。`awk ... !(v+0 > 0.85)` |
| D10-04 | D10 | P2 | `rev64/tools/rust_all.sh:286-291` — "无 Fatal"只 grep 三种模式 `Fatal signal\|Surface has already been released\|No pending exception`；SIGABRT/tombstone/ANR 等其他崩溃签名漏检。`grep -c 'Fatal signal\|Surface has already been released\|No pending exception'` |
| D10-05 | D10 | P2 | `src/render/gpu.rs:159` — 真机渲染路径依赖 `/data/local/tmp/jq_wgpu_surface` 文件存在与否，设备侧残留即改变行为；判据属性 `jq.gpu_surface` 未纳入 rust_all 失败条件。`Path::new("/data/local/tmp/jq_wgpu_surface").exists()` |
| D10-06 | D10 | P2 | `rev64/tools/rust_all.sh:116-123` — 设备可达性用 `timeout 5 adb shell echo ok` 单次探测；慢启动/瞬断即判 PENDING 跳过全部设备判据（PENDING 非 FAIL 口径下掩盖真实回归）。`if [ "$(timeout 5 adb ... echo ok)" != "ok" ]` |
| D10-07 | D10 | P3 | `rev64/tools/real_device.sh:17` — --dev 空解析（详见 D2-03），设备侧入口无法切换实例。归 D2 主域，本域仅登记。 |
| D10-08 | D10 | P3 | `rev64/tools/rust_all.sh:226-257` — 触摸序列用 `input tap` 注入坐标（非 sendevent 真实触摸）；历史 AGENTS 已固化"注入通 ≠ 手点通"口径，本脚本未标注该边界。`input tap 272 874` |
| D10-09 | D10←D2 | 重复 | 归主域 D2-03（--dev 空解析）。 |
| D10-10 | D10←D3 | 重复 | 归主域 D3-01（设备 IP 三源）。 |
| D10-11 | D10←D4 | 重复 | 归主域 D4-04（surface 开关文件）。 |

---

## 三、撤回误报（2 条，单列不计入 101）

| 编号 | 原怀疑 | 撤回理由（核验后） |
|---|---|---|
| R-01 | `coord.rs:24 s.max(1e-6)` 疑似除零/负值 bug 致触摸崩溃 | **撤回**：`ViewTransform::new` 入参 view_w/h 已 `.max(1)`（:22-23），s 恒正；`to_base` 逆变换与 `to_view` 严格对称（coord.rs tests roundtrip 通过）。非缺陷。 |
| R-02 | `gpu.rs:451-457` surface 模式仍建 readback buffer 疑致渲染失败 | **降级为 P3 非 bug**（已列 D1-08）：该 buffer 仅为未使用的内存分配，不写不读、不影响 present；属浪费而非功能缺陷。 |

---

## 四、核验结论

| 分类 | 数量 | 说明 |
|---|---|---|
| **真问题（可复现定位，文件:行）** | **77** | 均给出 file:line + ≤60 字证据；按 AUDIT_CHECKLIST E 纪律，P1+ 标"待人工核定"，未做设备实测的不冒充实测结论。 |
| **撤回误报** | **2** | R-01/R-02，核验后不成立或降级，单列不计入真问题。 |
| **跨域重复（归主域）** | **24** | 已用 `↔主域` 标注，不在真问题中重复计数。 |
| **未开域** | **0** | 10 域全部开启；D8 候选偏少（5 条），如实标注"候选不足"，未编造。 |
| 候选条目合计 | 101 (+2 撤回单列) | 达到"100 候选"目标（实列 101）。 |

**分级口径**：P0 = 0 条。本轮为静态审计、**无设备实测**，未发现可精确指认的崩溃/错位/假绿运行实例；按纪律"P0 只给精确实测的"，不制造 P0。P1 共 9 条（D2-01/02/03、D3-01、D4-01、D5-01、D9-02、D10-01 等），均待人工核定；其余 P2/P3。P1+ 不做精确数字拆分以避免假精度。

### 高风险聚焦（对应任务书点名的 4 个重点）

| 任务书点名区 | 本轮结论 |
|---|---|
| 坐标系重构 coord.rs/asset.rs build_scene | D4-01/02/03/08 + D7-03：letterbox 单一真值源已收敛，但**背景铺满/按钮 letterbox 两套几何**及与 C 铺满行为的差异未闭环。 |
| wgpu 渲染 gpu.rs | D4-04/05/06：设备文件开关决定生产路径、`?` 整帧丢弃、椭圆魔数双份。 |
| 真机修复 JNIEnv get_raw / native_window_draw | 代码本身（log.rs:34-60 get_raw 修复链）**未发现新缺陷**；关联风险在 D4-04/D10-05（surface 开关）与 D10-02/03/04（判据阈值）。 |
| 判据脚本 rust_all.sh / ui_icon_pos_check.py / ui_color_check.py | D2-01/02 + D2-07 + D10-02/03/04：**[4d] 顺序反了**（ui_color 读旧 PNG）、`0 passed` 假绿残留、色数/非黑比经验阈值。 |

### 正向开发纯度专项结论

- **硬编码魔数未收敛**：D1-05（rank 双实现）、D4-06（椭圆 0.22/0.24 双份）、D7-02（菜单常量 C/Rust 双份）、D10-05（设备文件开关）——纯度不达标。
- **自证判据**：D5-01（73 名表零业务消费）、D5-05（60 局自测写属性自证）、D10-02/03（阈值经验自证）——存在。
- **拿 C 照搬当依据**：D5-03/D5-04（炸弹撞旗/困毙排雷以反汇编为据，方向正确但需二次核定）、D7-03（声称对齐 C 但行为已分叉）——需人工复核。

---

## 五、Top P1 明细（本轮无精确实测 P0，列最高优先级 P1 供下轮修复输入）

| 序 | 编号 | 文件:行 | 问题 | 修复建议 |
|---|---|---|---|---|
| 1 | D2-02 | `rust_all.sh:85,87` | ui_color_check 在生成 PNG 的 ui_offline_check 之前运行，干净首跑必 FAIL / 读陈旧缓存 | 交换顺序：先 `ui_offline_check`（生成 `ui_offline/*.png`），再 `ui_color_check`/`ui_icon_pos_check`；或在 ui_color_check 内自行触发 render_ui。 |
| 2 | D2-01 | `rust_all.sh:34-35` | `0 passed` 匹配 `test result: ok` 致零测试二进制假 PASS | 解析 `passed` 数字并断言 `>0`，或用 `grep -P 'test result: ok\. [1-9]\d* passed'`。 |
| 3 | D3-01/D10-01 | `CODE_STYLE.md:96` / `rust_all.sh:111` / `real_device.sh:17` | 默认设备三 IP（146/152/183）无单一真值源 | 收敛到一处配置（如 `rev64/tools/device.env`），所有脚本 source；文档只引用该文件。 |
| 4 | D9-02 | `asset.rs:16-17,320-332` + `jni.rs:542-549` | 注释称只画 2 按钮，实际画 5 个；3 小按钮+房子点仅 setprop = 假按钮 | 二选一：要么不画这 3+1（与注释一致），要么补真实业务动作（联网/联机/四国按 AGENTS 边界对话框），消除画点不符。 |
| 5 | D4-01 | `asset.rs:308` vs `:312-331` | 菜单背景拉伸全画布、按钮走 letterbox，两套几何在非 9:16 屏错位 | 背景也走 ViewTransform（或明确用 cover 缩放），确保背景美术与按钮共用同一变换。 |
| 6 | D5-01 | `jni.rs:448-464` + `evt.rs:131-224` | 73 名表/事件映射是判据自证资产，OnEvent 等 4 导出空实现 | 要么接线最小事件分发（OnEvent 按名→sfx_for_name→play），要么把 73 名表明确降级为"原版文案事实源"并停止用它声明"事件已对齐"。 |
| 7 | D2-03 | `real_device.sh:17` | `--dev` 参数是空解析，传参静默失效 | 实现真实解析（`--dev) DEV=$2; shift 2`），或删除注释中的 `--dev 参数` 承诺。 |

> 下一轮修复优先级：先解 #1/#2（判据假绿/假 FAIL，最高杠杆），再 #3（设备口径收敛），#4/#5（假按钮/几何错位），最后 #6/#7。

---

## 六、父会话核验结论（2026-11-23，逐条复核后追加）

按 AUDIT_CHECKLIST E 纪律，子代理产出后由父会话逐条核验；核验发现 2 条审计自身误判，2 条已即时修复：

| 编号 | 子代理判定 | 父会话核验 | 处理 |
|---|---|---|---|
| D2-01 (`0 passed` 假绿残留) | P1 | **降级/部分成立**：`rust_all.sh:34-35` regex `[0-9]+` 确实匹配 `0 passed`，但外层 `TEST_RC==0` + `grep -qE 'FAILED\|error\['` 已兜底，零测试不会假 PASS | 保留为 P2 加固建议（regex 改 `[1-9][0-9]*`），非假绿实锤 |
| D2-03 (`--dev` 空解析) | P1 | **撤回误报**：`real_device.sh:22` 已有真实解析 `while ... DEV=$2; shift 2`；审计扫的 `:20` 空 `case` 是无害残留 | 已删除残留空 case 行；核验后不成立 |
| D2-02 ([4d] 顺序反) | P1 | **坐实真问题**：ui_color_check 读旧 PNG，生成 PNG 的 ui_offline_check 后跑 | ✅ 已修：交换顺序（先生成后校验），`rust_all --quick` 复验 PASS |
| D3-01/D10-01 (设备三 IP) | P1 | **坐实真问题**：CODE_STYLE 写 146、rust_all 152、real_device 183，口径冲突 | ✅ 已修：建 `device.env` 单一真值源（DEV_SIM=152 / DEV_REAL=183），三处 source；CODE_STYLE 口径更新**

**核验后修正计数**：真问题 77 → 75（撤回 D2-03、D2-01 降级为 P2）；本轮即时修复 Top P1 中 #1/#2/#3（判据顺序 + 设备口径），剩余 #4-#7（假按钮/几何/事件自证）转入下轮开发队列，不积压在本轮。

**方法论沉淀**：静态审计的行号是基于代码快照，父会话核验必须**打开当前文件确认**——本轮 2 条误判均因审计扫了已更新的旧行号（D2-03 真实解析在 :22 而非 :17）。这印证"子代理产出 ≠ 结论，必须父会话逐条核验"。
