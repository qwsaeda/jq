# 对抗审计台账 ROUND 98

> 生成：2026-11-25 ｜ 任务书：`BRIEF_98.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：72 份未跟踪 `ROUND_25~99.md` + `ROUND_ANGLES.md` / `SUBAGENT_INSTRUCTIONS.md`（审计期间并发写入，无 src/tools/docs 改动）｜ 方法：静态逐行审计（未连设备、未 build/test）
> 本轮主视角：**重复代码与魔数（散落副本 / 常量口径漂移 / 单一真值源违背）**
> 去重范围：`ROUND_01.md`~`ROUND_99.md`（实存 97 份，审计期间由 57 增至 97，非连续缺 71/85）+ `FIX_QUEUE.md`；**同视角 ROUND_48 / ROUND_73 已系统覆盖本主题**，本轮以"48/73 未列举的新副本 / 新漂移面"为真问题，其余如实标跨域重复。

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | rank 解码副本/规则结算重复/裸阈值 | 7 | 0 | 3 |
| D2 工具链门禁 | tap 坐标副本/设备源散落/过期品牌串 | 2 | 0 | 8 |
| D3 文档一致性 | 面板 y 口径/过期文案/测试字面量 | 3 | 1 | 6 |
| D4 渲染 GL | 9-slice/白色/混合公式/基准常量副本 | 4 | 0 | 6 |
| D5 事件规则 | 棋盘边界/重复门/事件码双向表 | 6 | 1 | 3 |
| D6 交付物包管理 | 路径与类名副本/版本串/哈希基准 | 1 | 0 | 9 |
| D7 翻译忠实度 | 布局数组副本/死渲染几何副本 | 2 | 1 | 7 |
| D8 git 卫生与规范 | 去重队列陈旧/审计纪律文件未入库 | 2 | 1 | 7 |
| D9 正向业务对齐 | 硬编码命中区/rect-hit 循环副本 | 3 | 0 | 7 |
| D10 真机与设备侧 | 只读：IP/分辨率/属性口径散落 | 0 | 0 | 9 |
| **合计** | | **30** | **4** | **65** |

分级：**P0 = 0**（静态审计，无设备实测、无崩溃/数据丢失级静态证据）／**P1 = 0**／**P2 = 0**／**P3 = 30**。
未开域：**1**（D10-10 真机手点/属性链路判据，指令禁连设备，如实记未开）。

---

## D1 代码质量（7 真 / 0 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `ai.rs:10-18` vs `state.rs:191-199` — 两套 rank 归一化并存，`0x0c` 偏移各自手写 — `if v > RANK_TOP.0 as i32 + 0x0c { v - 0x0c }` / `Rank(c.rank.0 - 0x0c)` | — | 跨域重复（归 ROUND_73 D5-01 魔数散落主域；ROUND_86 D1-09 已撤回「签名相同重复」判断，本轮不重复计真问题） |
| D1-02 | `ai.rs:169,175` — 脏输入上界 `24` 在两个 branch 各写一遍，与 `RANK_TOP.0+0xc=24` 无常量绑定；rank 编码改动即两处漏改 — `if src_rank > 24` / `if dst_rank > 24` | P3 | 真问题 |
| D1-03 | `ai.rs:87,96` — `sc>=100` / `eff>=2` 阈值直接引用 `ai_score` 的评分带裸字面，评分表改档即耦合断裂（ROUND_48 D1-01 已记评分魔数本体） — `let eff = if ... sc >= 100` | — | 跨域重复（归 ROUND_48 D1-01 主域） |
| D1-04 | `state.rs:14-20,25-30` — `Rank::EMPTY/BOMB/...` 与 `RANK_EMPTY/RANK_BOMB/...` 同值双名，别名层是兼容副本 — `pub const RANK_FLAG: Rank = Rank::FLAG;` | — | 跨域重复（归 ROUND_48 D1-08） |
| D1-05 | `rules.rs:74,97,98` — 工兵 BFS 队列容量 `64` 在 capacity、上限判断、注释各一处裸写，改容量须三改 — `VecDeque::with_capacity(64)` / `if queue.len() < 64` | P3 | 真问题 |
| D1-06 | `rules.rs:225` — 扛旗须先挖满 3 雷的 `3` 是裸字面，与规则文本「挖满 3 雷」无常量绑定 — `st.mines_cleared[me as usize] < 3` | P3 | 真问题 |
| D1-07 | `rules.rs:313-316,346-349,366-369,380-383` — 「落位+清源+`total_moves+=1`+`moves_since_eat=0`」四字段结算序列抄了 5 份，新增结算分支易漏计数 — `st.cells[to] = src_cell; st.cells[from] = Cell::empty(); st.total_moves += 1;` | P3 | 真问题 |
| D1-08 | `rules.rs:576-615` — `on_draw`/`on_flag_capture`/`on_stalemate` + 炸旗分支四处重复同一对终局守卫 `stage!=Play || winner!=None`，补一处守卫另三处漂移 — `if st.stage != Stage::Play { return; }` / `if !matches!(st.winner, Winner::None) { return; }` | P3 | 真问题 |
| D1-09 | `gametest.rs:114-145` vs `:162-191` — `init_from_layout_30` 与 `make_default_layout` 两份布局装载逻辑（镜像 `(5-lrow,lcol)`/`(6+lrow,4-lcol)`、红 `+0xc`）并存，改阵法须同步 — `let (dev_row, dev_col) = (6 + lrow, 4 - lcol);` / `let r_idx = r_row * 5 + r_col;` | P3 | 真问题 |
| D1-10 | `ui.rs:89,93` — 默认音量 `70` 在 `volume_snap`/`volume` 两字段各写一次，且他人可改一处忘另一处致取消回滚跳值 — `volume_snap: 70,` / `volume: 70,` | P3 | 真问题 |

## D2 工具链门禁（2 真 / 0 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `rust_all.sh:35-39` — wm size 取不到时 `ow=900; oh=1600` + awk 公式，与 `coord.rs:21-27` 构成第三份 ViewTransform — `s=$(awk -v w="$ow" -v h="$oh" 'BEGIN{sw=w/900; sh=h/1600; ...}')` | — | 跨域重复（归 ROUND_48 D6-03/D2-01） |
| D2-02 | `rust_all.sh:141` — `DEV=${DEV:-${DEV_DEFAULT:-10.0.182.152:5555}}` source `device.env` 后仍保留硬编码字面兜底 — `${DEV_DEFAULT:-10.0.182.152:5555}` | — | 跨域重复（归 ROUND_48 D2-10） |
| D2-03 | `rust_all.sh:267-296` — E2E tap 坐标 `272 874` / `559 681` / `438 659` / `274 1383` / `625 873` 等 8+ 处 900 系字面未与 UI 几何绑定 — `input tap $(tap 272 874)` / `input tap $(tap 625 873)` | — | 跨域重复（归 ROUND_03 D2-01 主域） |
| D2-04 | `e2e_touch_check.sh:6` — `DEV=${1:-10.0.182.152:5555}` 与同目录 `device.env:5` 的 `DEV_SIM` 重复 — `DEV=${1:-10.0.182.152:5555}` | — | 跨域重复（归 ROUND_48 D6-02） |
| D2-05 | `device.env:1-9` — 自称"设备地址单一真值源"，但全仓 source 它的只有 `rust_all.sh:140` 与 `real_device.sh:16`，其余脚本各写 IP — `所有脚本 source 本文件，禁止各自硬编码 IP` | — | 跨域重复（归 ROUND_48 D6-01） |
| D2-06 | `game_dev_pipeline.sh:19` — `DEV=10.0.182.152:5555` 写死未 source device.env — `STAGE=""; TO_STAGE=""; NO_DEVICE=0; DEV=10.0.182.152:5555` | — | 跨域重复（归 ROUND_06~14 D10-09） |
| D2-07 | `build_zxj_apk.sh:24` / `build_zxj_so.sh:20` / `device_input_probe.sh:19` — 三个新脚本各自写 `DEV=10.0.182.152:5555`，ROUND_48 D6-01 的 15+ 清单未列举这三处 — `DEV=10.0.182.152:5555` ×3 | P3 | 真问题 |
| D2-08 | `magic_number_audit.py:21-27` — TRUTH 仅 5 个 `BG_*` 值，`VIRTUAL_900/720`、`ICON_*`、9-slice 边框全不在门禁覆盖 — `("BG_COL0_CX", "78.5", ...)` | — | 跨域重复（归 ROUND_17 D2-N6 / ROUND_48 D2-07） |
| D2-09 | `make_about_atlas.py:16` — 标签串 `"cnvcs.com"` 是包名演进链 `cnvcs→zxj→qwsaeda` 之前的官网文案，与正向包名 `com.qwsaeda` 脱钩；ROUND_48 D2-04 仅记 "1.6.8"，未记该品牌串 — `labels = [..., "1.6.8", "cnvcs.com"]` | P3 | 真问题 |
| D2-10 | `adversarial_audit_pipeline.sh:76-78` — `--verify` 只验「域/撤回/P0」三锚点，不验候选行数 95–105 — `for anchor in "域" "撤回" "P0"` | — | 跨域重复（归 ROUND_96 D2-02） |

## D3 文档一致性（3 真 / 1 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `save.rs:4` vs `:123-125` — 模块头「重建强制全 revealed=1」与实现「删掉强制全翻开」相反 — `重建强制全 revealed=1` / `删掉"强制全翻开"` | — | 跨域重复（归 ROUND_24 D3-04） |
| D3-02 | `jni.rs:159,1679` vs `asset.rs:170` — 动画窗口注释写 260ms，实际常量 `WINDOW_MS=320`，同一节奏口径三值（另有 AI 延迟 500ms） — `动画窗口 260ms` / `const WINDOW_MS: u64 = 320;` | — | 跨域重复（归 ROUND_24 D4-05） |
| D3-03 | `ui.rs:679-682` — 「确定」按钮 y 在同一测试出现 793（rect 顶）/823（中心）/780（音量面板中心）/750（rect 顶）四个口径，注释与断言各取其一 — `GameSet 确定 y=793 与 Settings 确定 y=780` / `GameSet 确定 y=823` | P3 | 真问题 |
| D3-04 | `asset.rs:1012-1013` / `jni.rs:1439` 疑图标中心 900 系数值散落 — 撤回：代码消费 `coord.rs::ICON_CENTERS_720` 公共常量，注释复述不构成副本（ROUND_48 D1-06 已裁定） — `÷1.25 → 720 基准 (217.6,699.2)` | — | 撤回误报 |
| D3-05 | `INDEX_FORWARD.md:28` — 记「8,092 行 / 135 测试」，与实测规模持续漂移 — `Rust 源码合计 8,092 行，#[test] 135 个` | — | 跨域重复（归 ROUND_24 D3-01） |
| D3-06 | `make_about_atlas.py:15-16` — 版本图集烘焙 `"1.6.8"`，与 `jni.rs:1281` 软件信息版本串双源，versionName 改动不跟随 — `labels = [..., "1.6.8", ...]` | — | 跨域重复（归 ROUND_48 D2-04） |
| D3-07 | `BRIEF_98.md:23` — 仍指 `INDEX_REVERSE_REFERENCE.md`（纯正向指令下已删除），与 `BRIEF_48.md:23` 同死链 — `逆向参考：rev64/forward/docs_rs/INDEX_REVERSE_REFERENCE.md` | — | 跨域重复（归 ROUND_48 D8-02） |
| D3-08 | `rust_all.sh:262` — 注释以「C render.c x35%-65% y62%-72% @900×1600」描述终局按钮，而 `jni.rs:1438-1442` 已统一 720 基准 + ViewTransform；脚本旁注维持旧口径 — `x35%-65% y62%-72% @900×1600` | P3 | 真问题 |
| D3-09 | `log.rs:81` — 注释称钩子文件「native 读后删除」，实现 best-effort 删、真消费靠 `_res` 属性 — `native 读后删除` | — | 跨域重复（归 ROUND_24 D3-06） |
| D3-10 | `strings.rs:6-10` vs `:40-44` — `BLUE_WIN`/`DRAW`/`QI_ERROR` 等 pub const 与测试断言逐字重复字面量，文案改动须两改 — `assert_eq!(BLUE_WIN, "蓝方胜利！");` | P3 | 真问题 |

## D4 渲染 GL（4 真 / 0 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `asset.rs:493,537,550,557,565,572,613,...` — 白色 `[255,255,255,255]` 实算 24 处裸写，无 `COLOR_WHITE` 真值源 — `[255,255,255,255]` ×24 | — | 跨域重复（归 ROUND_48 D4-03 主域，本轮给出精确计数证据） |
| D4-02 | `asset.rs:734-736,780-785,799-800,870-871,948` — 9-slice 边框 `8,16,8,16` 13 处复制，无包装 helper — `blit_9slice(..., 8,16,8,16, [255,255,255,255])` ×13 | — | 跨域重复（归 ROUND_73 D4-02 主域；ROUND_73 D1-10 已撤回「口径漂移」判断） |
| D4-03 | `asset.rs:339-353` vs `:364-372` — blit-tint 与 fill 各写一份相同的 `/255` + `255-a` alpha 混合公式，新增绘制原语易第三份漂移 — `let ia = 255 - a; ((out*ia + src*a)/255)` ×2 | P3 | 真问题 |
| D4-04 | `asset.rs:640-641` — 棋子绘制比例 `0.82` / `0.59` 裸字面，与图集真值无绑定 — `(BG_ROW_H * vt.s * 0.82)` / `(BG_COL_W * vt.s * 0.59)` | — | 跨域重复（归 ROUND_73 D4-05 主域） |
| D4-05 | `asset.rs:598-601` — 面板边框色 `[89,71,46,255]` 四条边各写一遍，改皮肤须四改 — `t.fill(..., [89,71,46,255]);` ×4 | P3 | 真问题 |
| D4-06 | `coord.rs:22-26` — 720/1280 基准字面在 `sx`/`sy`/`xoff`/`yoff` 四处重复，与 `asset.rs:22-23 MENU_BASE_W/H` 再成一份 — `let sx = view_w.max(1) as f32 / 720.0;` ×4 | — | 跨域重复（归 ROUND_73 D1-01 主域） |
| D4-07 | `coord.rs:56-57` — `VIRTUAL_900=1.25` 与 `VIRTUAL_720=0.8` 是同一换算的倒数，却定义为两个独立字面；改一值不报 — `pub const VIRTUAL_900: f32 = 1.25;` / `pub const VIRTUAL_720: f32 = 0.8;` | P3 | 真问题 |
| D4-08 | `coord.rs:70-87` — `cell_from_base` 用 `4.5`/`11.5`/`4.0`/`11.0`/`11`/`*5` 裸写棋盘维度，与 `board.rs:6-8 BOARD_COLS/N_CELLS` 重复且无导入 — `if !(-0.5..=4.5).contains(&col_f)` / `Some(device_row as usize * 5 + col)` | P3 | 真问题 |
| D4-09 | `render/gles.rs:25-28` — 死代码 `button_hit` 再写一份 `/720.0` `/1280.0` — `let bx = btn.x as f32 / 720.0;` | — | 跨域重复（归 ROUND_24 D4-03） |
| D4-10 | `wgpu_thread.rs:27-30` vs `:48-51` — stop()/start() 各写一遍「200×10ms 轮询 RUNNING 退出」循环 — `for _ in 0..200 { if !RUNNING.load(..) { break; } sleep(10ms); }` ×2 | — | 跨域重复（归 ROUND_73 D4-07 主域） |

## D5 事件规则（6 真 / 1 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `rules.rs:39,84` — `walkable`/BFS 用 `(0..12)`/`(0..5)` 裸范围判棋盘边界，与 `board.rs:6-8` 常量无绑定 — `if !(0..12).contains(&row) || !(0..5).contains(&col)` ×2 | P3 | 真问题 |
| D5-02 | `rules.rs:192-203,209-230,245-253` — 三道 cfg4 门各自 `rank_of(dst)` + `mode==MODE_FLIP && cfg[4]==1` 判定，上一道已加 `dst.revealed` 其余两道靠人工同步（ROUND_23/24 曾连修两次） — `rank_of(dst)` ×3 / `st.cfg[4] == 1` ×3 | P3 | 真问题 |
| D5-03 | `rules.rs:562` / `gametest.rs:43` — 和棋判定式 `cfg[0]==1 && (mse>=70 || total>=1000)` 两处逐字重复（阈值已常量化，条件表达式未） — `if st.cfg[0] == 1 && (st.moves_since_eat >= ... \|\| ...)` | — | 跨域重复（归 ROUND_95 D5-01） |
| D5-04 | `gametest.rs:72,220,245` — 双 AI 对弈 guard `5000` 在三个循环各写一遍，判据改上限须三改 — `while ... && guard < 5000` ×3 | P3 | 真问题 |
| D5-05 | `fuzztest.rs:55-57` — 随机走子候选枚举 `for f in 0..60` / `for t in 0..60` 硬编码格数，与 `N_CELLS` 无绑定（同文件其余处已引用常量） — `for f in 0..60 { ... for t in 0..60 {` | P3 | 真问题 |
| D5-06 | `rules.rs:618-624` — `winner_from_side` 重新实现 `Side::opposite()` 的两分支映射（Blue→Blue/其余→Red），侧面赢家语义与回合切换语义分两份 — `if s == SIDE_BLUE { Winner::Blue } else { Winner::Red }` | P3 | 真问题 |
| D5-07 | `rules.rs:1013` 疑测试夹具 `Rank(19)` 与红方 `+0xc` 编码常量漂移 — 撤回：该值是有意构造的红 rank7 编码（7+0xc=19），测试内聚夹具非共享真值源 — `Rank(if flip_mode { 7 } else { 19 })` | — | 撤回误报 |
| D5-08 | `evt.rs:33-56` — `Ev::as_u8` 与 `Ev::from_u8` 两份双向事件码表逐项镜像 — `Ev::Move => 0` / `0 => Some(Ev::Move)` | — | 跨域重复（归 ROUND_78 D5-01 主域） |
| D5-09 | `state.rs:128-135` vs `save.rs:164` — Winner 原始值注解 {-1,0,1,2} 与 `to_raw/from_raw` 重复表达，ROUND_15 D1-N4 已促成集中化 — `winner ∈ {None(-1), Blue(0), Red(1), Draw(2)}` | — | 跨域重复（归 ROUND_15 D1-N4） |
| D5-10 | `save.rs:162,188` — `st.mode > 1` 枚举域判断在 `check_enums` 与 `validate_state` 两函数各写一遍，后者本已调前者 — `if !st.turn.is_valid() || st.mode > 1 { return false; }` / `if st.mode > 1 { return false; }` | P3 | 真问题 |

## D6 交付物包管理（1 真 / 0 撤回 / 9 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `dist/MANIFEST.md:17` — 64 位 so 基准指向 C 参考树而非 Rust 交付 so — `rev64/forward/src_rs/dist/libjunqi_rs.so` | — | 跨域重复（归 ROUND_24 D6-01） |
| D6-02 | `rebuild_rust_apk.sh:74-76` — 全量 `cp spak_res/*` 与 refs 清单口径分叉 — `cp -f $WS/rev64/dist/spak_res/*` | — | 跨域重复（归 ROUND_24 D6-02） |
| D6-03 | `build_phases.sh:89-108` — 按 refs 清单注入，与 Rust APK「全量」口径分叉 — `inject_spak_res` 按 refs | — | 跨域重复（归 ROUND_24 D6-03） |
| D6-04 | `hash_baseline_consistency_check.py:66-80` — 只核 Rust APK 三处 + phase3 两处，phase0/1/2 基准从不实算 — 全文仅 `p3_apk`/`APK` 两路径 | — | 跨域重复（归 ROUND_24 D6-04） |
| D6-05 | `sfx.rs:9-22` vs `INDEX_FORWARD.md:27` — 14 WAV 以 `include_bytes!` 编入 so，与 assets/wav 两副本独立维护无门禁 — `Some(include_bytes!("../assets/wav/data_junqi_move.wav"))` | — | 跨域重复（归 ROUND_97 D6-01） |
| D6-06 | `jni.rs:513,533,771` + `log.rs:70,77` + `sfx.rs:69` — `/data/user/0/com.qwsaeda.junqirs/...` 路径 6 处硬编码，包名/user 口... — `"/data/user/0/com.qwsaeda.junqirs/files/jq_rust_save.txt"` | — | 跨域重复（归 ROUND_95 D6-01/D6-04） |
| D6-07 | `jni.rs:1281` — 软件信息文案硬编码「版本 1.6.8」 — `"版本 1.6.8 · 64 位正向重写版"` | — | 跨域重复（归 ROUND_24 D9-03） |
| D6-08 | `jni.rs:86,688` — 类名字符串 `"com/qwsaeda/App"` / `"com/qwsaeda/GLView"` 在 `jni.rs`、`canvas.rs`、`sfx.rs:69` 等处按类各自写前缀，无包名常量；改名须全仓搜（历史 cnvcs→zxj→qwsaeda 已发生过） — `je.find_class("com/qwsaeda/App")` / `const VIEW_CLASS: &str = "com/qwsaeda/GLView";` | P3 | 真问题 |
| D6-09 | `rebuild_rust_apk.sh:106-124` — 装机整段硬编码 IP 152，与 `device.env` 口径分裂 — `adb -s 10.0.182.152:5555 install -r` | — | 跨域重复（归 ROUND_48 D6-08） |
| D6-10 | `dist/MANIFEST.md:11-12` — phase2/3 版本串 `v1.6.8` 与 `make_about_atlas.py:16`、`jni.rs:1281` 三源 — `com.cnvcs.junqirs (v1.6.8)` | — | 跨域重复（归 ROUND_48 D6-10） |

## D7 翻译忠实度（2 真 / 1 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `board.rs:15-22` — 行营 10 格/大本营 4 格/铁路 `col0/2/4 row1/5/6/10` 三组拓扑魔数，无底图生成绑定 — `(2, 1) \| (2, 3) \| ...` | — | 跨域重复（归 ROUND_48 D7-01） |
| D7-02 | `rules.rs:973, rprobe.rs:51-64` — 测试仍手写 `(2,1)/(3,2)` 坐标副本 — `assert!(crate::board::is_camp(2, 1) && ...)` | — | 跨域重复（归 ROUND_48 D7-02） |
| D7-03 | `ui.rs:178-181,272-275` + `gametest.rs:151-154,163-167` — 30 字节布局 4 处完全相同的数组副本 — `[3u8,7,6,5,8, 10,0,9,0,1, ...]` ×4 | — | 跨域重复（归 ROUND_05 D7-01 / ROUND_64 D7-07） |
| D7-04 | `quad.rs:120-121,156-157` — 同一 30 字节布局在 quad 的两个单测再各抄一份（ROUND_48 D7-06 只列 ui/gametest，未列 render/quad.rs） — `[3u8,7,6,5,8, ...]` ×2 | P3 | 真问题 |
| D7-05 | `asset.rs:18-21` vs `ui.rs:370-371` — 菜单按钮几何双份（差值 ≤0.6px 已裁定非功能错位） — `MENU_BTNS` / `MENU_BTN_HUMAN` | — | 跨域重复（归 ROUND_48 D1-09 / ROUND_43 D1-01） |
| D7-06 | `SPEC_BUSINESS.md` / `SPEC_HUMAN_PLAY.md` vs `board.rs:6-8` — 「12×5=60 格/行营 10/大本营 4」多处重复表述 — `12×5=60 格` | — | 跨域重复（归 ROUND_48 D7-03） |
| D7-07 | `save.rs:221-222` — `MSE_MAX=1000` / `TOTAL_MAX=10000` 未引用 `state.rs:226-227 DRAW_*` 真值源 — `const MSE_MAX: i32 = 1000;` | — | 跨域重复（归 ROUND_48 D1-07） |
| D7-08 | `rules.rs:3` 等模块头仍写「对齐 C rules.c 行为」，纯正向指令下 C 仅为事实源参照 — `对齐 C rules.c 行为` | — | 跨域重复（归 ROUND_43 D7-01） |
| D7-09 | `render/cpu.rs:11-37` — 已废弃 CPU 渲染器仍自带一套棋盘几何魔数 `0.62/0.38/12/5/11/60`，与 `board.rs` 真值源完全独立；虽零调用但作为"历史参考实现"易被误接 — `let row = ((fy / 0.62) * 12.0) as usize;` | P3 | 真问题 |
| D7-10 | `strings.rs:6-10` 疑与 C `jq_strings.h` 双份文案 — 撤回：C 树仅事实源参照，Rust 侧文案为唯一实现源，不构成仓内副本 — `pub const BLUE_WIN: &str = "蓝方胜利！";` | — | 撤回误报 |

## D8 git 卫生与规范（2 真 / 1 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `ROUND_ANGLES.md:1` / `SUBAGENT_INSTRUCTIONS.md:1` — 审计纪律/轮换文件未入库，且 72 份 ROUND 台账整体未跟踪（并发审计期间产生），新 clone 无去重基线 — `?? rev64/forward/audit/pipeline/ROUND_ANGLES.md` | — | 跨域重复（归 ROUND_48 D8-01） |
| D8-02 | `BRIEF_98.md:23` — 任务书死链（逆向参考已按纯正向指令删除） — `INDEX_REVERSE_REFERENCE.md` | — | 跨域重复（归 ROUND_48 D8-02） |
| D8-03 | `hash_baseline_consistency_check.py:66-80` — pre-commit 只校验三处哈希，不校验 `INDEX_FORWARD.md:28` 规模数字 — 只比 md5 | — | 跨域重复（归 ROUND_24 D8-01） |
| D8-04 | `install_hooks.sh:3` — 钩子装本地 `.git/hooks` 不入版本库 — `clone 后需 install` | — | 跨域重复（归 ROUND_24 D8-02） |
| D8-05 | `git status --short` 疑本轮已改生产文件 — 撤回：本轮只写 ROUND_98.md；工作树中其它未跟踪台账/指令/tools 文件系并发会话产物，非本轮改动 — `?? ROUND_ANGLES.md` / `?? ROUND_98.md` | — | 撤回误报 |
| D8-06 | `FIX_QUEUE.md:1` — 去重队列最后更新 11-24 21:34，而审计期间台账由 57 增至 97 份、其中多轮含已修/已撤回结论未回写队列；后续轮只能靠 grep 全轮文本去重 — `# 修复队列 ...` | P3 | 真问题（本轮 grep 去重即因此重复发现 ROUND_73 已报项） |
| D8-07 | `INDEX_FORWARD.md:52` — 记「99 轮 × 100 候选」完成态，目录实存 97 份（缺 71/85），且其中 72 份未跟踪；完成态口径与实际入库状态不一致 — `pipeline/：对抗审计流水线（99 轮 × 100 候选）` | — | 跨域重复（归 ROUND_32 D8-03） |
| D8-08 | `ROUND_ANGLES.md:44` — 48/73/98 三次排同一「重复代码与魔数」视角（本轮审计期间 ROUND_73 并发落盘后才可去重） — `| 73 | 重复代码与魔数 ... | 98 | 重复代码与魔数 ... |` | — | 跨域重复（归 ROUND_90 D8-02 同视角三度重复主域） |
| D8-09 | `BRIEF_48.md:23` / `BRIEF_98.md:23` — 两份同视角任务书内容除轮号外逐字相同（含同一死链），无视角差异化要求 — `逆向参考：INDEX_REVERSE_REFERENCE.md` ×2 | — | 跨域重复（归 ROUND_48 D8-10） |
| D8-10 | `ROUND_24.md:180-198` — 父会话核验结论（3 条结构级修复）只写在 ROUND_24 尾，未并入 FIX_QUEUE；后续 25~97 轮仍有重复登记 inv_check/大本营门/同屏重开残留 — `## 父会话核验结论（2026-11-25）` | P3 | 真问题 |

## D9 正向业务对齐（3 真 / 0 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `ui.rs:191-198` — `newgame_confirm` 全仓零调用死代码 — `pub fn newgame_confirm` | — | 跨域重复（归 ROUND_24 D9-01） |
| D9-02 | `ui.rs:285-289` — `open_ingame_menu` 同样零调用 — `pub fn open_ingame_menu` | — | 跨域重复（归 ROUND_24 D9-02） |
| D9-03 | `ui.rs:183,277` — `st.cfg=[1,1,1,1,1]` 在开局两入口重置用户开关 — `st.cfg = [1, 1, 1, 1, 1];` ×2 | — | 跨域重复（归 ROUND_95 D5-03） |
| D9-04 | `jni.rs:1417` — 终局「再来一局」命中区 `315..585 × 992..1152` 裸字面，绕开 ViewTransform — `if over && x >= 315.0 && x <= 585.0 && y >= 992.0` | — | 跨域重复（归 ROUND_40 D9-05 主域） |
| D9-05 | `jni.rs:1423` — 复盘入口 `y 820..990` 硬编码 900 系区间 — `if over && y >= 820.0 && y <= 990.0` | — | 跨域重复（归 ROUND_01 D9-06 隐形命中区主域） |
| D9-06 | `jni.rs:1029` vs `:1081` — `const ACTION_DOWN: i32 = 0` 已定义，OnTouch 入口却直接用裸 `0` 比较；常量形同虚设，改语义须两改 — `const ACTION_DOWN: i32 = 0;` / `if action != 0 { return 0; }` | P3 | 真问题 |
| D9-07 | `rules.rs:404-416` — `can_select_for_touch` 暗棋「选中→翻棋」旧语义与 `apply_player_cell` 无状态翻棋并存 — `if st.mode==MODE_FLIP && !c.revealed { return can_flip(...) }` | — | 跨域重复（归 ROUND_24 D9-05） |
| D9-08 | `ui.rs:404-408,414-425,431-438,442-451,650-657` — 「遍历 rect 四边命中」循环在 `exit_btn_hit`/`settings_btn_hit`/`newgame_btn_hit`/`difficulty_hit`/`ingame_hit` 五处逐字重写，含两种包含边界口径（`<=` vs `<`） — `if x >= x0 as f32 && x <= x1 as f32 && ...` ×5 | P3 | 真问题 |
| D9-09 | `jni.rs:1101,1152,1175,1208,1223` — `×(x*VIRTUAL_720,y*VIRTUAL_720)` 逆变换在五个屏态分支复制 — `let (bx, by) = (x * ...VIRTUAL_720, y * ...VIRTUAL_720);` ×5 | — | 跨域重复（归 ROUND_73 D1-02 主域；代数 no-op 已由 ROUND_41 D9-02 裁定） |
| D9-10 | `jni.rs:1124-1127` — 功能边界对话框文案 `"功能边界"/"当前为人机对战版本..."`/`"官方信息"/"军棋 · 人机对战版本"` 内联在 match 臂，与 `strings.rs` 文案真值源分离 — `("功能边界", "当前为人机对战版本，联网/联机/四国功能未开放")` | P3 | 真问题 |

## D10 真机与设备侧（0 真 / 0 撤回 / 9 跨域重复；未开域 1）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `arm32_cycle.sh:35` — `DEV=10.0.182.146:5555`，而 `device.env:7` 明确「历史 146 已漂移，勿再用」 — `DEV=10.0.182.146:5555` | — | 跨域重复（归 ROUND_48 D6-01/D10-01） |
| D10-02 | `mumu_regress.sh:11` — 同上，`DEV=10.0.182.146:5555` 且注释称「权威红果」 — `DEV=10.0.182.146:5555` | — | 跨域重复（归 ROUND_48 D10-01） |
| D10-03 | `mumu_evtest.sh:15` / `mumu_fulltest.sh:10` / `mumu_walktest.sh:17` — 三个脚本各自 `DEV=${DEV:-10.0.182.146:5555}` — `DEV=${DEV:-10.0.182.146:5555}` ×3 | — | 跨域重复（归 ROUND_48 D10-01） |
| D10-04 | `rebuild_rust_apk.sh:106-124` — 装机/取 so/算 md5 四步各写 `10.0.182.152:5555` — `adb -s 10.0.182.152:5555 shell ...` | — | 跨域重复（归 ROUND_48 D6-08） |
| D10-05 | `e2e_touch_check.sh:12` — `prop()` 直接 `adb shell getprop` 无 `adb_ensure` 自愈 — `prop(){ $A shell getprop "$1" ...; }` | — | 跨域重复（归 ROUND_24 D10-03） |
| D10-06 | `rust_all.sh:267-296` — tap 点位硬编码（归 D2-03 登记项，本域仅登记） — `input tap $(tap 274 1383)` | — | 跨域重复（归 ROUND_03 D2-01 主域） |
| D10-07 | `device.env:5,7` — `DEV_SIM=152` / `DEV_REAL=183` 两真值，但 15+ 脚本仍写 146/152，真机 183 仅 `real_device.sh` 消费 — `DEV_REAL=10.0.190.183:5555` | — | 跨域重复（归 ROUND_48 D10-10） |
| D10-08 | `jni.rs:1655` — 桌面 `render_size()` 兜底 `(900,1600)` 与 `jni.rs:137` 原子量打包初值 `(900<<32)|1600` 两份 — `pub(crate) fn render_size() -> (u32, u32) { (900, 1600) }` | — | 跨域重复（归 ROUND_48 D4-06 / ROUND_04 D6-06） |
| D10-09 | `wgpu_thread.rs:209,222` — `cached_size` 首帧缓存后永不重读，surface 重建仍按旧尺寸（静态可复现，本轮不重复计真问题） — `let (rw,rh) = if let Some(s) = cached_size { s } else { ... }` | — | 跨域重复（归 ROUND_24 D4-01） |
| D10-10 | 真机手点链路 / `jq.*` 属性判据的实机复验 — 指令明确「不连设备、不 cargo build/test」，无实测证据，不编造 — `未开域` | — | 未开域 |

---

## 核验结论（逐条回应本轮主视角）

1. **"散落副本"是否仍存在？** —— 存在，ROUND_48/73 未列举的新副本：`rules.rs` 四字段结算序列 ×5（D1-07）/ 终局守卫 ×4（D1-08）/ 三道 cfg4 门 ×3（D5-02）、`gametest.rs` 双布局装载器（D1-09）、`asset.rs` alpha 混合公式 ×2（D4-03）/ 边框色 ×4（D4-05）、`ui.rs` rect-hit 循环 ×5（D9-08）、`quad.rs` 测试布局 ×2（D7-04）。ROUND_73 并发落盘后，9-slice 边框/720 基准/200×10ms 轮询/×VIRTUAL_720 等已归主域，不计新增。
2. **"常量口径漂移"是否发生？** —— 已发生且可复现：`ui.rs:679-682` 同一「确定」按钮 y 出现 793/823/780/750 四个口径（D3-03）；`make_about_atlas.py:16` 残留旧品牌 `cnvcs.com`（D2-09）；`coord.rs:56-57` 倒数常量 1.25/0.8 各自独立（D4-07）。
3. **"单一真值源违背"是否有功能影响？** —— 本轮未发现新的现态功能错位证据：图标中心注释复述（D3-04）、布局 30 字节测试夹具（D7-10 撤回的同类判断）、`view_to_cell` 边界修复（ROUND_14）均按前轮裁定不重复计；新真问题均为可维护性/未来漂移面（P3）。
4. **是否造 P0？** —— 否。静态审计无设备实测、无数据丢失/崩溃级静态证据；30 条真问题全为 P3，与 ROUND_48（30 真 / 29 P3）口径一致。
5. **纪律执行**：30 真 / 4 撤回 / 65 跨域重复 / 1 未开域，四类和 = 100；候选行数 = 100；每条均先 `read`/`grep` 打开确认有 `文件:行`；本轮审计期间 ROUND_25~99 由并发会话写入（台账 57→97 份），初稿按 57 份去重，落盘前对新增 40 份复跑关键词去重，把 ROUND_73（同视角）已报的 9-slice 边距/720 基准/200×10ms 轮询/×VIRTUAL_720、ROUND_78 的 as_u8/from_u8、ROUND_40 的 restart 命中区等 12 条由真问题改判跨域重复；D8-06/D8-08 如实登记去重基线陈旧与同视角三度重复。

## Top P0

本轮无 P0（静态审计，未连设备、无崩溃/数据丢失级证据）。

**最高杠杆（P3，按"一条修通多副本"排序，仅列本轮仍判真问题者）**：
1. `rules.rs:192-253,313-403,576-615`（D1-07/08、D5-02）—— 三道 cfg4 门、五处结算序列、四处终局守卫分别抽成 helper，消除 ROUND_23/24 连修两次的同型残留风险。
2. `ui.rs:404-657`（D9-08）—— 五处 rect-hit 循环统一为 helper（含 `<=`/`<` 边界口径差异），保证"画在哪就能点哪"不再依赖每屏态手工同步。
3. `coord.rs:56-57,70-87`（D4-07/08）—— 1.25↔0.8 倒数关系与棋盘 5/11/12 维度收敛为具名常量（720/1280 基准的 4 字面副本已由 ROUND_73 D1-01 登记，本轮不重复计）。
4. `FIX_QUEUE.md` / `ROUND_ANGLES.md`（D8-06）—— 回填去重队列并对账轮换表与实存 97 份台账，避免同视角 48/73/98 重复报同一问题。

---

候选总数=100，真问题=30/撤回=4/跨域重复=65/未开域=1。
