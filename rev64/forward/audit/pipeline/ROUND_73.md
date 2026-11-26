# 对抗审计台账 ROUND 73

> 生成：2026-11-25 ｜ 任务书：`BRIEF_73.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：`?? rev64/forward/audit/pipeline/ROUND_ANGLES.md` + `?? .../SUBAGENT_INSTRUCTIONS.md`（仅两份规范文件未跟踪，无生产代码改动）｜ 方法：静态逐行审计（未连设备、未 cargo build/test）
> 本轮主视角：**重复代码与魔数（散落副本 / 常量口径漂移 / 单一真值源违背）**
> 去重：逐条与 `ROUND_01.md`~`ROUND_24.md` + `FIX_QUEUE.md` 检索；已记项标「跨域重复」不计新增真问题。

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | 源码内重复块 / 散落变换 | 5 | 1 | 4 |
| D2 工具链门禁 | 脚本魔数 / IP 双源 / 轮询副本 | 7 | 1 | 2 |
| D3 文档一致性 | 规格数字 / 规模口径漂移 | 3 | 1 | 6 |
| D4 渲染 GL | 绘制魔数 / 图集切片双份 | 7 | 1 | 2 |
| D5 事件规则 | 编码魔数 / 映射三源 / cfg 裸索引 | 6 | 1 | 3 |
| D6 交付物包管理 | 哈希 / 版本 / 包名双写 | 6 | 1 | 3 |
| D7 翻译忠实度 | C 依据残留 / 探针常量副本 | 6 | 1 | 3 |
| D8 git 卫生与规范 | 任务书死链 / 台账缺口 | 5 | 2 | 3 |
| D9 正向业务对齐 | 模式裸值 / 几何双源 / 文案散落 | 6 | 1 | 3 |
| D10 真机与设备侧 | 固定等待 / 协议双源 | 3 | 3 | 4 |
| **合计** | | **54** | **13** | **33** |

分级：**P0 = 0**（本轮静态审计，无设备实测、无确凿数据丢失/崩溃证据）／**P1 = 0**／**P2 = 4**（D1-01、D2-01、D2-02、D5-01）／**P3 = 50**。
未开域：**0**（10 域全部开；D8 只找到 5 条低等级项，如实记少，不凑数）。
候选总数 = 100 = 真问题 54 + 撤回误报 13 + 跨域重复 33 + 未开域 0。

---

## D1 代码质量（5 真 / 1 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `src/render/coord.rs:22-26` — 模块自称「唯一真值源」，但基准 720/1280 以裸字面量重复 4 次，无命名常量；与 `asset.rs:22-23 MENU_BASE_W/H` 构成两套基准真值 — `let sx=.../720.0; ... (view_w as f32 - 720.0*s)*0.5` | P2 | 真问题（单一真值源违背）|
| D1-02 | `src/jni.rs:1101,1152,1175,1208,1223,1295,1345,1390` — 同一 view→base 逆变换 `(x*VIRTUAL_720, y*VIRTUAL_720)` 复制 8 处，无 helper；`vt.to_base` 已在 coord.rs:38 提供但未复用 — `let (bx,by)=(x*crate::render::coord::VIRTUAL_720, y*...)` ×8 | P3 | 真问题（重复代码）|
| D1-03 | `src/jni.rs:1091-1092,1101` — `×VIRTUAL_900` 造 900 系再 `×VIRTUAL_720` 还原 = 数学 no-op（1.25×0.8≈1）；已常量化但绕圈未消除 — `let x=bx720*VIRTUAL_900; ... (x*VIRTUAL_720)` | — | 跨域重复（↔ROUND_01-06 D1-01，持续项）|
| D1-04 | `src/jni.rs:513,533,771` — 存档路径字面量 `"/data/user/0/com.qwsaeda.junqirs/files/jq_rust_save.txt"` 3 份，无 `const SAVE_PATH` — `let path="/data/user/0/com.qwsaeda.junqirs/files/jq_rust_save.txt";` | — | 跨域重复（↔ROUND_05 D6-06 路径 ×6）|
| D1-05 | `src/asset.rs:651-654,665-668,678-681,691-694,705-708` — 4 行描边框绘制块复制 5 份（吃子/同归起点/玩家翻/AI翻/选中），仅 glow/pad/edge 不同 — `t.fill(ex0,ey0,ew,e,glow); ...` ×5 组 | P3 | 真问题（重复代码）|
| D1-06 | `src/evt.rs:16-24,33-43,46-57` — 7 码↔事件名映射三份手工同步（`EV_NAME` / `Ev::as_u8` / `Ev::from_u8`），新增事件码须改三处 — `Ev::Move=>0 ... Ev::Flip=>6` 与 `EV_NAME[7]` | P3 | 真问题（散落副本）|
| D1-07 | `src/state.rs:14-30` — `Rank::*` 关联常量与 `RANK_*` 别名常量同值双份；`TOP=FLAG=12` 同值别名 — `pub const TOP: Rank = Rank(12);` / `pub const RANK_TOP = Rank::TOP;` | — | 跨域重复（↔ROUND_01-04 D7-05）|
| D1-08 | `src/ai.rs:10-17` vs `src/state.rs:189-195` — 两套 rank 归一化（`rank_norm` 不看 side vs `rank_of` 看 side），`0x0c` 散落 — `else if v > RANK_TOP.0 as i32 { v - 0x0c }` | — | 跨域重复（↔ROUND_02/03 D1-05 语义分歧；本轮魔数口径归 D5-01）|
| D1-09 | `src/sfx.rs:8-23` vs `src/evt.rs:243-255` — 14 WAV 名单在 `wav_bytes` 14 臂与 `sfx_for_name` 归并表各写一份，无共享名单常量；新增音效须同步两处 — `"move"=>Some(include_bytes!(...))` ×14 | P3 | 真问题（散落副本）|
| D1-10 | `src/asset.rs:734,780,870,893` 疑「9-patch 边距 `8,16,8,16` 在不同弹窗口径漂移」 | — | 撤回误报：grep 13 处全部相同，非漂移；重复本身归 D4-02 |

## D2 工具链门禁（7 真 / 1 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `rev64/tools/game_dev_pipeline.sh:19` — `DEV=10.0.182.152:5555` 硬编码，从不 source `device.env:6`；`--device` 只改 G5（:134），G4 装机仍用旧机 — `STAGE=""; TO_STAGE=""; NO_DEVICE=0; DEV=10.0.182.152:5555` | P2 | 真问题（单一真值源违背）|
| D2-02 | `rev64/tools/e2e_touch_check.sh:6` — `DEV=${1:-10.0.182.152:5555}` 硬编码，未走 device.env — `DEV=${1:-10.0.182.152:5555}` | P2 | 真问题（设备 IP 散落）|
| D2-03 | `rev64/tools/rebuild_rust_apk.sh:106-108,122-124` — 装机与 so 对账硬编码 152 共 5 处（↔ROUND_06 D6-01） — `adb -s 10.0.182.152:5555 install -r "$OUTAPK"` | — | 跨域重复 |
| D2-04 | `rev64/tools/rule_probe_compare.py:37` — `DEV="10.0.182.146:5555"` 陈旧 IP，device.env:5 明示「146 已漂移勿再用」（↔ROUND_32 D10-02） — `DEV = "10.0.182.146:5555"` | — | 跨域重复 |
| D2-05 | `rev64/tools/so_link_check.py:35` — `JQ_DEV` 兜底硬编码 152，未读 device.env:6 的 `DEV_SIM` — `DEV = os.environ.get('JQ_DEV', '10.0.182.152:5555')` | P3 | 真问题（IP 双源）|
| D2-06 | `rev64/tools/verify_asset_chain.py:34` — 同样硬编码 146（陈旧），注释自承「可用 --dev 覆盖」但仍违单一真值源 — `DEV = "10.0.182.146:5555"` | P3 | 真问题（IP 漂移）|
| D2-07 | `rev64/tools/rust_all.sh:236,237,239,384,387` — 出屏判据阈值 `0.85` 字面量重复 5 处，无命名常量；改阈值须同步 5 处 — `awk -v v="$r" 'BEGIN{exit !(v+0 > 0.85)}'` ×5 | P3 | 真问题（魔数散落）|
| D2-08 | `rev64/tools/rust_all.sh:173-177,179-183` — `wait_prop` 与 `wait_changed` 两段 15×1s 轮询逻辑逐行复制，仅比较式不同，无公共 `wait_for` — `while [ $n -lt 15 ]; do ... sleep 1; n=$((n+1)); done` ×2 | P3 | 真问题（重复代码）|
| D2-09 | `rev64/tools/rust_all.sh:338,363,382` — 结果轮询上限写成 `hn<6` / `pn<10` / `rn<10` 三种魔法计数，无统一常量 — `for hn in 1 2 3 4 5 6; do` / `for pn in ... 10` | P3 | 真问题（魔数散落）|
| D2-10 | `rev64/tools/rust_all.sh:141` 疑「默认 DEV 152 与 device.env DEV_SIM 漂移」 | — | 撤回误报：`:141` 已 `${DEV:-${DEV_DEFAULT:-...}}` 且脚本 source device.env，152 == DEV_SIM，口径一致 |

## D3 文档一致性（3 真 / 1 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `rev64/forward/docs_rs/INDEX_FORWARD.md:28` — 记「8,092 行 / 135 测试」，实测 `src+render` 9,544 行 / 152 测试（↔ROUND_24 D3-01） — `Rust 源码合计 8,092 行，#[test] 135 个` | — | 跨域重复 |
| D3-02 | `src/save.rs:4` 模块头「复盘=明棋范式（重建强制全 revealed=1）」与 `save.rs:123-125`「删掉强制全翻开」相反（↔ROUND_24 D3-04/F-19） — `强制全 revealed=1` | — | 跨域重复 |
| D3-03 | `SPEC_BUSINESS.md:28` rank「0-9 普通」与 `SPEC_HUMAN_PLAY.md:14`「1-9 普通（1最强）」口径冲突（↔ROUND_32 D5-03） — `rank 编码 0-9 普通（小=强）` | — | 跨域重复 |
| D3-04 | `WGPU_RENDER_DESIGN.md:4,71,91` 仍称设备 146 / PENDING，与 `device.env:6` 152 口径漂移（↔ROUND_02 D3-01） — `设备 10.0.182.146 PENDING` | — | 跨域重复 |
| D3-05 | `RS_DELIVERY_CHECKLIST.md:43,45,177` 同一文档 so md5/size 三处不一致（↔ROUND_03 D6-07） — `d2934742/764K vs 28d28de5/27MB` | — | 跨域重复 |
| D3-06 | `src/evt.rs:4-8` 头注称「音效按名匹配 14 WAV」，生产链 `jni.rs:60-73` 实际按 `sfx_for_code` 码匹配（↔ROUND_05 D3-01） — `事件码 0-6 → 事件名级（音效按名匹配 14 WAV）` | — | 跨域重复 |
| D3-07 | `SPEC_HUMAN_PLAY.md:327` 写「事件名分流音效（按名匹配 14 WAV）」，但 Rust `EventCounter` 按 7 码计（`evt.rs:64 by_code:[u64;7]`），`SPEC_BUSINESS.md:78` 描述 C 侧 73 名域计数 — 两域（7 码 / 73 名）在 SPEC 未一处讲清，代码已注而文档未全 — `按名匹配 14 WAV` vs `pub by_code: [u64; 7]` | P3 | 真问题（口径分层缺失）|
| D3-08 | `INDEX_FORWARD.md:9,21,28` 三处规模口径（src 6,326 / render 1,236 / 合计 8,092）互相矛盾且均低于实测 9,544；无自动重算 — `### src/*.rs（20 文件 6,326 行）` / `7 文件 1,236 行` / `合计 8,092 行` | P3 | 真问题（跨行口径漂移）|
| D3-09 | `INDEX_FORWARD.md:12-19` 文件行数表（jni.rs 1008 / rules.rs 838 / asset.rs 687…）与当前实测（1684 / 1026 / 1185…）全表过期，表头仍标「数据来自 2026-11-23 实盘扫描」 — `| jni.rs | 1008 |` | P3 | 真问题（真值表过期）|
| D3-10 | `SPEC_HUMAN_PLAY.md:246-254` 疑「AI 评分表与 `ai.rs:164-216` 分值漂移」 | — | 撤回误报：逐档对照 1000/900/800/700/2/1/-2 全等，文档与代码一致 |

## D4 渲染 GL（7 真 / 1 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `src/asset.rs:837` — `840.0/1.25, 530.0/1.25` 裸 1.25，而 `coord.rs:56` 已定义 `VIRTUAL_900=1.25` 专为消除散落魔数；本行漏改 — `base_rect(&vt, 24.0, 424.0, 840.0/1.25, 530.0/1.25)` | P3 | 真问题（单一真值源违背）|
| D4-02 | `src/asset.rs:734,735,780,781,784,785,799,800,870,871,893,948,991` — 9-patch 边距 `8,16,8,16` 复制 13 处，无 `btn_9slice()` 包装；边距是美术真值却散落在每个弹窗分支 — `blit_9slice(..., 8,16,8,16, [255,255,255,255])` ×13 | P3 | 真问题（重复代码）|
| D4-03 | `src/render/gles.rs:21-29` `button_hit` 用 `vx/view_w` 朴素归一化 + 裸 720/1280，不走 `ViewTransform` letterbox（↔ROUND_24 D4-03 死代码） — `let bx = btn.x as f32 / 720.0;` | — | 跨域重复 |
| D4-04 | `src/asset.rs:711-712,717` vs `src/render/gpu.rs:315-319` — 棋子图集 4×7 切片魔数双份（↔ROUND_01 D4-10） — `let cell_w=(aw/4); let cell_h=(ah/7);` | — | 跨域重复 |
| D4-05 | `src/asset.rs:640-641` — 棋子绘制比例 `0.82`/`0.59` 裸浮点散落，与 `coord.rs:59-63` 图集真值无绑定；改图集尺寸须手工同步两处 — `let ph=(BG_ROW_H*vt.s*0.82) as usize;` | P3 | 真问题（魔数散落）|
| D4-06 | `src/asset.rs:826-830,881-882` — 确定/取消图集行号在两处分别为 3/4 与 9/10，文字中心 `255.0/465.0` 重复书写且与 `ui.rs:402-403` 退出按钮中心同值无共用常量 — `dlg_label(t,3,76,37,255.0,780.0,...)` / `dlg_label(t,9,76,37,255.0,741.0,...)` | P3 | 真问题（散落副本）|
| D4-07 | `src/wgpu_thread.rs:25-28,47-50` — `for _ in 0..200 { sleep(10ms) }` 2 秒轮询在 stop()/start() 复制两份，200/10 无命名常量 — `for _ in 0..200 { ... sleep(Duration::from_millis(10)); }` ×2 | P3 | 真问题（重复代码）|
| D4-08 | `src/render/mod.rs:37-39` + `src/render/coord.rs:142` — 720×1280 基准在测试里再写两份（含四分辨率表），与 coord.rs:3「所有几何常量都表达在此基准」自述矛盾 — `touch_base_coord(360,640,720,1280)` / `[(900,1600),(1236,2664),(720,1280),(1080,1920)]` | P3 | 真问题（散落副本）|
| D4-09 | `src/asset.rs:867` — 新局弹窗壳几何 `(135,482,450,315)` 裸字面量，而 `ui.rs:333` 注释同为「450×315→482」；按钮 rect 有 `NEWGAME_BTNS_ORIG` 常量而面板无 `NEWGAME_PANEL` 常量（画/点双源） — `popup_shell(t,w,h,135.0,482.0,450.0,315.0,&vt);` | P3 | 真问题（真值源不全）|
| D4-10 | `src/asset.rs:837` 疑「840/1.25=672 与 `ui.rs:382 DIFFICULTY_PANEL.w=450` 绘制错位」 | — | 撤回误报：672 是 900 系面板宽÷1.25，450 是 720 基准弹窗宽，两者不同层；代数一致，非错位 |

## D5 事件规则（6 真 / 1 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D5-01 | 红方 rank 偏移 `0x0c` 散落 10+ 处：`state.rs:193-194`、`ai.rs:11-14`、`rules.rs:546`、`save.rs:197,543`、`rprobe.rs:26`、`gametest.rs:134,188`、`evtest.rs:81,88,95,106` — 无 `RANK_RED_OFFSET` 常量，改编码须同步 10+ 处；`24` 上界另散落 `ai.rs:169,175`/`save.rs:251,262` — `Rank(c.rank.0 - 0x0c)` / `v - 0x0c` / `Rank(v + 0x0c)` | P2 | 真问题（魔数散落 / 单一真值源违背）|
| D5-02 | `src/rules.rs:166,193,342,364,562` — 5 类规则开关以 `cfg[0..4]` 裸索引访问，无 `CFG_DRAW`/`CFG_BASE`/`CFG_MINE`/`CFG_FLAG`/`CFG_DARK` 命名常量；`cfg[4]` 单文件出现 10 次 — `st.cfg[4] == 1` ×10 / `st.cfg[0] == 1` ×2 | P3 | 真问题（魔数散落）|
| D5-03 | `src/ai.rs:199,202,204,208,211,214,216` — AI 评分分值 `700/800/1000/900/2/1` 裸字面量散落各 match 臂，无命名常量（与 `SPEC_HUMAN_PLAY.md:246-254` 逐档一致，但口径散落） — `return Some(700);` / `Some(1000);` / `Some(900);` | P3 | 真问题（魔数散落）|
| D5-04 | `src/evt.rs:131-209` 73 名表 + `sfx_for_name` 仅自测/判据消费（↔FIX_QUEUE F-05） — `pub const JQ_EVENT_NAMES_73: [&str; 73]` | — | 跨域重复 |
| D5-05 | `src/evt.rs:230-240,243-256,260-270` — 7 码→WAV 映射在 `sfx_for_code` / `sfx_for_name` / `code_for_event_name` 三处各写一份，仅靠单测 `:299-301` 保一致；生产改一处另两处静默分叉 — `Ev::Move=>"move" ...` / `"Junqi.Move"=>Some(Ev::Move)` | P3 | 真问题（散落副本）|
| D5-06 | `src/state.rs:226-227` `DRAW=70/1000` 与 `SPEC_HUMAN_PLAY.md:22-23,60,132`、`SPEC_BUSINESS.md:54,189` 共 6 处重复书写该阈值，无文档↔代码绑定 — `pub const DRAW_MOVES_SINCE_EAT: i32 = 70;` | P3 | 真问题（口径散落）|
| D5-07 | `src/save.rs:15-16` `N_REPLAY=512` 与 C `N_REPLAY` 双源 + 长局静默截断（↔FIX_QUEUE F-18） — `pub const N_REPLAY: usize = 512;` | — | 跨域重复 |
| D5-08 | `src/gametest.rs:41-43` — 和棋判据整段复制 `rules.rs:561-562` 的 `(cfg0 && (mse>=DRAW || total>=DRAW))` 表达式，未直接复用统一判定函数 — `!(st.cfg[0]==1 && (st.moves_since_eat >= crate::state::DRAW_MOVES_SINCE_EAT || ...))` | P3 | 真问题（重复代码）|
| D5-09 | `src/ai.rs:11` 疑「`v > RANK_TOP+0x0c` 上界与 `save.rs:197` 红方 ≤24 漂移」 | — | 撤回误报：`RANK_TOP=12`，`12+0xc=24`，两侧一致；不重复计 D5-01 魔数问题 |
| D5-10 | `src/save.rs:4` 复盘语义过期归 D3-02 主域 | — | 跨域重复 |

## D6 交付物包管理（6 真 / 1 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `dist/MANIFEST.md:17` 「64 位 so」基准仍指向 C 参考树 `rev64/forward/src_rs/dist/libjunqi_rs.so`（↔ROUND_24 D6-01） — `64 位 so: rev64/forward/src_rs/dist/libjunqi_rs.so` | — | 跨域重复 |
| D6-02 | `dist/MANIFEST.md:2` — 头部标「生成 2026-11-17」，但 `:22` 有「2026-11-23 补录」章节，同文件两时间口径未刷新；基线读者难判哪段最新 — `# 生成: 2026-11-17 (AUD_ALIGN_R21 P2-1)` | P3 | 真问题（口径漂移）|
| D6-03 | `rev64/tools/rebuild_rust_apk.sh:74-76` vs `build_phases.sh:89-108` — spak_res 全量拷贝 vs refs 清单注入，两条打包链资源口径分叉（↔ROUND_24 D6-02/03） — `cp -f $WS/rev64/dist/spak_res/*` | — | 跨域重复 |
| D6-04 | `rev64/tools/hash_baseline_consistency_check.py:66-80` — 哈希门禁只核 Rust APK 三处 + phase3 两处，phase0/1/2 的 MANIFEST md5 从不实算（↔ROUND_24 D6-04） — 全文仅 `p3_apk`/`APK` 两个路径 | — | 跨域重复 |
| D6-05 | `rev64/tools/rebuild_rust_apk.sh:79` — `zipalign -f -p 4 4194304` 魔法页大小 4194304（16K）硬编码，回退分支 `:81` 无此值；页大小是目标平台真值却无命名常量 — `zipalign -f -p 4 4194304 "$STORED" "$ALIGNED"` | P3 | 真问题（魔数散落）|
| D6-06 | `dist/MANIFEST.md:10-11` 阶段包名 `com.cnvcs.*` vs `:23` Rust 交付 `com.qwsaeda.junqirs`，两口径并存；`device.env:9 PKG_FORWARD` 已定义但 MANIFEST 不引用 — `| phase2 | com.cnvcs.junqirs (v1.6.8) |` | P3 | 真问题（真值源未绑定）|
| D6-07 | `src/jni.rs:1281` — 版本串 `1.6.8` 内联在软件信息文案，与 `MANIFEST.md:10-11` phase2/3 `v1.6.8` 双份书写；APK versionName 漂移时文案静默过期 — `"新军棋（com.qwsaeda.junqirs）\n版本 1.6.8 · 64 位正向重写版..."` | P3 | 真问题（散落副本）|
| D6-08 | `rev64/forward/docs_rs/INDEX_FORWARD.md:65` — APK md5 `81808a84…` / so md5 `54c55747…` 与 `MANIFEST.md:22-23` 各写一份，无自动对账（D6-04 门禁只查三处） — `phase_rs_rust.apk（27MB，md5 81808a84…）` | P3 | 真问题（哈希双源）|
| D6-09 | `dist/MANIFEST.md:22` 疑「APK md5 81808a84 与 INDEX_FORWARD.md:65 漂移」 | — | 撤回误报：两处均为 `81808a841b45fc56a9def23ac816856f`，逐字一致；双源风险归 D6-08，非当前漂移 |
| D6-10 | `dist/MANIFEST.md:30` — 真机设备 IP `10.0.182.152:5555` 再写一遍，与 `device.env:6 DEV_SIM` 同源但不引用；IP 再漂移时清单过期 — `真机五判据实证 (2026-11-22, 设备 10.0.182.152:5555)` | P3 | 真问题（IP 散落）|

## D7 翻译忠实度（6 真 / 1 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `src/asset.rs:8-23` `MENU_TEXT_*`/`MENU_BTNS`/`MENU_BASE_W/H` 从 C 手抄，C 侧另有副本（↔ROUND_01 D7-02） — `pub const MENU_TEXT_W: [u32;5] = [136,136,66,68,134];` | — | 跨域重复 |
| D7-02 | `src/state.rs:1`、`board.rs:1`、`ai.rs:3` — 纯正向 crate 多个模块头以 C 源码为对齐依据（`对齐 junqi.h` / `对齐 C board.c` / `对齐 C rules.c`），纯正向指令禁 C 作开发依据，口径散落且易误导后来者 — `//! 对局状态数据模型 + 悔棋（对齐 junqi.h jq_state）` | P3 | 真问题（依据口径散落）|
| D7-03 | `src/rprobe.rs:17-19` — `R_BLUE_BOT=0 / R_MID=5 / R_RED_TOP=11` 探针自写 3 个行号，与 `board.rs:6 BOARD_ROWS=12` 及 `is_base` 的 row0/11 双源，无共享行号常量 — `const R_MID: usize = 5;` | P3 | 真问题（散落副本）|
| D7-04 | `src/gametest.rs:134,188` 30 字节布局镜像映射红方 `+0xc` 与 `ui.rs:265` restart 布局双份（↔ROUND_04 D7-01） — `(SIDE_RED, v + 0x0c, true)` | — | 跨域重复 |
| D7-05 | `src/evtest.rs:10,22,81,88,95,106` — 6 处测试夹具手写 `Rank(8 + 0x0c)` / `Rank(5 + 0x0c)` 等红方编码，与 `gametest.rs:134` 同一编码，散落手写 — `st.cells[30] = Cell { rank: Rank(8 + 0x0c), ... }` | P3 | 真问题（散落副本）|
| D7-06 | `src/log.rs:9-10,35` — Android 平台常量 `ANDROID_LOG_INFO=4/ERROR=6`、`WINDOW_FORMAT_RGBA_8888=1` 裸数字散落，无平台常量组；与 `jni.rs:1028-1029 KEYCODE_BACK=4/ACTION_DOWN=0` 同属未归一的 SDK 魔数 — `const ANDROID_LOG_INFO: i32 = 4;` | P3 | 真问题（魔数散落）|
| D7-07 | `src/strings.rs:6-23` vs `src/jni.rs:1281` — 文案常量集中在 strings.rs，但软件信息整段文案内联在 jni.rs，未收编进单一文案真值源 — `pub const BLUE_WIN: &str = "蓝方胜利！";` vs `"新军棋（com.qwsaeda.junqirs）\n版本 1.6.8..."` | P3 | 真问题（散落副本）|
| D7-08 | `src/jni.rs:1028-1029` 疑「`KEYCODE_BACK=4`/`ACTION_DOWN=0` 与 C `jni_bridge.c` 漂移」 | — | 撤回误报：两者是 Android SDK 标准常量，单点定义，无分叉（且与 ROUND_43 D7-06 撤回的「0x0c 反汇编残留」同型）|
| D7-09 | `SPEC_HUMAN_PLAY.md:358-359` §13 追溯矩阵未列本轮新增测试（↔ROUND_24 D7-01） — `| §9.2 AI 评分 | ai::score_table / score_dirty_input |` | — | 跨域重复 |
| D7-10 | `src/save.rs:15` 「对齐 C N_REPLAY=512」C 真值引用残留于纯正向源码注释，与纯正向指令「C 仅作事实源参照不作依据」口径不一致 — `/// 复盘容量（对齐 C N_REPLAY=512：和棋前 1000 步，512 条够复盘）` | P3 | 真问题（依据口径散落）|

## D8 git 卫生与规范（5 真 / 2 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `.git/hooks/pre-commit` 仅校验三处哈希，不校验 `INDEX_FORWARD.md:28` 测试数/行数（↔ROUND_24 D8-01） — `hash_baseline_consistency_check.py` 只比 md5 | — | 跨域重复 |
| D8-02 | `rev64/tools/install_hooks.sh` / `.git/hooks/pre-commit:3` 钩子装在本地不入版本库，新 clone 不手动装则门禁缺席（↔ROUND_24 D8-02） — `# clone 后需 install` | — | 跨域重复 |
| D8-03 | `rev64/forward/audit/pipeline/ROUND_ANGLES.md:1` + `SUBAGENT_INSTRUCTIONS.md:1` — 审计流水线的两份**纪律/视角规范文件**在基准提交 `db145cfc` 中仍为未跟踪（`git status` 实读 `??`）；父会话下发任务依赖它们但仓库无副本，换机即丢 — `?? rev64/forward/audit/pipeline/ROUND_ANGLES.md` | P3 | 真问题（应入未入）|
| D8-04 | `rev64/forward/audit/pipeline/BRIEF_73.md:23` — 任务书「资料索引」引用 `rev64/forward/docs_rs/INDEX_REVERSE_REFERENCE.md`，该文件不存在（纯正向指令已删逆向资料，`INDEX_FORWARD.md:3` 明示）— 死链 — `- 逆向参考：rev64/forward/docs_rs/INDEX_REVERSE_REFERENCE.md` | P3 | 真问题（任务书死链）|
| D8-05 | `rev64/forward/docs_rs/INDEX_FORWARD.md:52` — 声称「99 轮 × 100 候选（BRIEF_01..99 + ROUND_XX）」，实测 `git ls-files` BRIEF 99 / ROUND 仅 24；承诺与产出不符且无缺失台账清单 — `pipeline/：对抗审计流水线（99 轮 × 100 候选...）` | P3 | 真问题（路由声称 vs 实际）|
| D8-06 | `rev64/forward/audit/pipeline/BRIEF_73.md:1` — 任务书预生成到 99 轮，但审计基准提交 `db145cfc` 仅跟踪 `ROUND_01..24`；`ROUND_25..72` 台账由并行子代理在审计开始后补产，索引与产物在基准时刻不同步 — `# 对抗审计任务书 ROUND 73` | P3 | 真问题（过程口径散落）|
| D8-07 | `rev64/forward/audit/pipeline/ROUND_ANGLES.md:3` — 表头自称「ROUND 25–99 视角轮换」，但基准提交 `db145cfc` 只跟踪 24 份台账；视角分配表无任何自动对照校验（是否落盘不进门禁） — `> 每轮一个主视角 + 轮换文件子集` | P3 | 真问题（规范 vs 实际）|
| D8-08 | `rev64/forward/audit/pipeline/BRIEF_73.md:11-20` 疑「10 域清单与 `ROUND_ANGLES.md:19` 主视角冲突（重复代码视角应归 D1 而非各域）」 | — | 撤回误报：任务书明确要求 10 域均分，主视角作为跨域横向判据，两者不冲突 |
| D8-09 | `.git/hooks/pre-commit` 疑「本轮工作树两份 `??` 会让提交失败」 | — | 撤回误报：钩子只校验哈希路径，未跟踪规范文件不在校验范围，不会拦 |
| D8-10 | `dist/MANIFEST.md:11` 版本 `v1.6.8` 与 `src/jni.rs:1281` 内联版本双份（↔本轮 D6-07 主域） | — | 跨域重复 |

## D9 正向业务对齐（6 真 / 1 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `src/jni.rs:1281` 版本串 `1.6.8` 硬编码（↔ROUND_24 D9-03；本轮归 D6-07 主域） — `"版本 1.6.8 · 64 位正向重写版"` | — | 跨域重复 |
| D9-02 | `src/jni.rs:1160,1165` — 新局确认直接用裸 `st.mode = 0/1`，而 `state.rs:89-90` 有 `MODE_LAY/MODE_FLIP` 常量；模式语义散落两处 — `{ st.mode = 0; }` / `{ st.mode = 1; }` | P3 | 真问题（魔数散落）|
| D9-03 | `src/asset.rs:836 INM_COLS_720=[124.8,288.8,447.2,606.4]` 与 `src/ui.rs:638-646 INGAME_BTNS` 列中心 (49+201)/2=125 / 289 / 447 / 606 — 同一 4 列中心写成小数与整数两份，无共用常量 — `const INM_COLS_720: [f32;4] = [124.8,288.8,447.2,606.4];` | P3 | 真问题（散落副本）|
| D9-04 | `src/asset.rs:843,859` — ☰ 菜单图标行中心 `464/640` 与文字行中心 `576/752` 四个裸数与 `ui.rs:639-646` 的按钮 rect 行界各自书写，无行中心常量 — `let cy = if row==0 {464.0} else {640.0};` / `{576.0}/{752.0}` | P3 | 真问题（几何魔数散落）|
| D9-05 | `src/evt.rs:16-24` EV_NAME 映射 与 `src/evt.rs:230-240` sfx_for_code — 同一 7 码顺序在事件名与音效表各枚举一遍，新增码须同步两处（归 D1-06/D5-05 主域） — `Ev::Move=>"move" ... Ev::Flip=>"flip"` | — | 跨域重复 |
| D9-06 | `src/rules.rs:342,364` 规则开关 `cfg[3]`（吃军旗）/`cfg[2]`（吃地雷）与 `ui.rs:314-318 GAMESET_BTNS_ORIG` 四开关行序靠「注释约定」对应，无枚举/常量绑定 — `if st.cfg[3] == 1` / `st.cfg[2] == 1` | P3 | 真问题（口径散落）|
| D9-07 | `src/jni.rs:1275-1282` — 软件信息一段文案同时承载包名、版本、诚实边界范围三类业务事实，内联单字面量；与 `strings.rs` 文案真值源、`MANIFEST.md:23` 包名口径均未绑定 — `"新军棋（com.qwsaeda.junqirs）\n版本 1.6.8 · 64 位正向重写版\n范围：人机对战..."` | P3 | 真问题（散落副本）|
| D9-08 | `src/ui.rs:314-320 GAMESET_BTNS_ORIG` 6 项与 `asset.rs:824-830` 声音/游戏设置确定性标签各写一份坐标，按钮命中与绘制中心无共用真值 — `dlg_label(t,3,76,37,255.0,780.0,...)` vs `(165,793,345,853)` | P3 | 真问题（几何双源）|
| D9-09 | `src/jni.rs:1160` 疑「`st.mode=0` 与 `MODE_LAY=0` 数值漂移」 | — | 撤回误报：数值一致，属重复字面量（归 D9-02），非漂移 |
| D9-10 | `src/evt.rs:135-209` 73 名表含登录/联机/账号名（`:163-199`），与「人机对战范围、账号未实现」的诚实边界共存但无范围标注常量 — `"Junqi.LoginFail"` / `"Junqi.JoinGame"` | — | 跨域重复（↔F-05 事件表自证主域）|

## D10 真机与设备侧（3 真 / 3 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `rev64/tools/rust_all.sh:189,303,318,359,393` — houdini 竞态固定 `sleep 2` 散落 5 处，无统一 `restart_settle()` helper；慢设备假 FAIL 风险且魔法等待分散 — `sleep 2  # houdini JIT 竞态` ×5 | P3 | 真问题（重复代码 / 固定等待）|
| D10-02 | `src/log.rs:91-108` + `rev64/tools/rust_all.sh:336-338` — 钩子触发双协议：`/data/local/tmp/jq_hook_<name>` 文件 + `jq.<name>_res` 属性消费标记，两侧路径/命名各写一份无共享常量；一侧改名单侧静默失效 — `let path = format!("/data/local/tmp/jq_hook_{}", name);` / `getprop jq.${h}_res` | P3 | 真问题（协议双源）|
| D10-03 | `rev64/tools/e2e_touch_check.sh:26-27,54-55` 固定 `sleep 4`（↔ROUND_24 D2-08） — `sleep 4` | — | 跨域重复 |
| D10-04 | `rev64/tools/rust_all.sh:173-176` `wait_prop` 15×1s 无总超时（↔ROUND_24 D10-05） — `while [ $n -lt 15 ]; do ... sleep 1` | — | 跨域重复 |
| D10-05 | `rev64/tools/rust_all.sh:30-43 tap()` 疑「900×1600 基准与 app 720×1280 不符，真机必错位」 | — | 撤回误报：`720×1.25=900` 代数恒等（ROUND_03/04 已反证），非缺陷 |
| D10-06 | `rev64/tools/rust_all.sh:141` 疑「默认 DEV 152 与 device.env DEV_SIM 漂移」 | — | 撤回误报：`:141` 已 source device.env 并以 `DEV_DEFAULT` 透传，口径一致（同 D2-10）|
| D10-07 | `dist/MANIFEST.md:30` 疑「真机 IP 152 与 device.env DEV_REAL=183 漂移」 | — | 撤回误报：152 是 SIM（x86_64 houdini）权威回归机，183 是 arm64 真机，两者按用途区分非漂移；散落风险归 D6-10 |
| D10-08 | `rev64/tools/game_dev_pipeline.sh:19` DEV 硬编码（↔本轮 D2-01 主域） — `DEV=10.0.182.152:5555` | — | 跨域重复 |
| D10-09 | `rev64/tools/e2e_touch_check.sh:13,27,35-39` 触摸坐标硬编码 900×1600（↔ROUND_17 D2-N7，持续项） — `input tap 98 1470` | — | 跨域重复 |
| D10-10 | `src/jni.rs:1655` 桌面桩 `render_size() -> (900,1600)` 魔数分辨率，与 `device.env`/`rust_all.sh:30-43` 的 900 基准及 `coord.rs:142` 测试表三处各写一份，无共享虚拟分辨率常量 — `pub(crate) fn render_size() -> (u32, u32) { (900, 1600) }` | P3 | 真问题（魔数散落）|

---

## 核验结论（针对本轮主视角）

1. **重复代码最集中的三处**：`asset.rs:651-708`（4 行描边框 ×5）、`asset.rs:734-991`（9-patch 边距 `8,16,8,16` ×13）、`jni.rs:1101-1390`（view→base 逆变换 ×8）。三处均为纯机械复制，无行为分叉，但改一处漏另一处即可重现历史「画点≠触点」同型事故。
2. **魔数口径漂移最严重的一处**：`0x0c` 红方 rank 偏移散落 10+ 文件（D5-01，P2）。`state.rs::rank_of`、`ai.rs::rank_norm`、`save.rs` 域校验、`gametest/evtest` 夹具各自手写，无 `RANK_RED_OFFSET` 常量；与 ROUND_02 已记的「两套归一化语义分歧」是**不同面**（本轮只记魔数散落，语义归跨域重复 D1-08）。
3. **单一真值源违背**：`coord.rs:22-26` 自称唯一真值源却用裸 720/1280，`asset.rs:837` 漏用已定义的 `VIRTUAL_900`，`game_dev_pipeline.sh:19` 等 6 个脚本绕过 `device.env` — 均为「真值源已建但未全覆盖」的同型残留，非新设计缺陷。
4. **文档/任务书自身**：`BRIEF_73.md:23` 引用已删除的 `INDEX_REVERSE_REFERENCE.md`（死链）；`INDEX_FORWARD.md:9/21/28` 三处规模口径互不一致且全部过期；两份流水线规范文件仍未跟踪（D8-03）。
5. **去重纪律**：跨域重复 33 条全部标出往轮编号或本轮主域编号（ROUND_01~06/17/24/32、F-05/F-18/F-19 等），不计新增真问题；撤回 13 条均写明撤回理由（`tap()` 数学恒等、评分表逐档一致、平台常量无分叉等），未把误报硬标为真问题。

## Top P0

本轮无 P0（静态审计，无设备实测，无确凿崩溃/数据丢失证据）。

**优先修复（P2）**：
1. `D5-01` — 抽 `RANK_RED_OFFSET`/`RANK_DOMAIN_MAX` 常量，替换 10+ 处 `0x0c`/`24`。
2. `D1-01` — `coord.rs` 提取 `BASE_W=720.0/BASE_H=1280.0`，`ViewTransform::new` 与 `asset.rs MENU_BASE_W/H` 同源。
3. `D2-01`/`D2-02` — `game_dev_pipeline.sh`、`e2e_touch_check.sh` 统一 source `device.env`，消除 IP 第六/第七份副本。

次优先（P3）：D4-02（9-patch 边距包装）、D4-01（漏用 VIRTUAL_900）、D1-05（描边框 helper）、D2-07（0.85 阈值常量）、D6-07（版本真值源）、D8-04（任务书死链）。

候选总数=100，真问题=54/撤回=13/跨域重复=33/未开域=0。
