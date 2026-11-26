# 对抗审计台账 ROUND 85

> 生成：2026-11-25 ｜ 任务书：`BRIEF_85.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：审计开始时仅 2 个未跟踪指令文件（`ROUND_ANGLES.md` / `SUBAGENT_INSTRUCTIONS.md`），写入期间并行子代理另产出多个未跟踪 `ROUND_*.md`；全程无源码改动 ｜ 方法：静态逐行审计（未连设备 / 未 cargo build/test）
> 本轮主视角：**UI 几何与触摸**（ViewTransform / 坐标换算 / 命中区 / 图集 / 文字图集）

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | 死代码/测试尺寸/工具健壮性 | 4 | 2 | 4 |
| D2 工具链门禁 | 判据消费/退出码/覆盖率 | 6 | 2 | 2 |
| D3 文档一致性 | 注释单位/坐标口径/设计文档 | 2 | 1 | 7 |
| D4 渲染 GL | 像素判据/画点一致性 | 2 | 2 | 6 |
| D5 事件规则 | 往轮已记项复核 | 0 | 3 | 7 |
| D6 交付物包管理 | 路径哈希/资源清单 | 1 | 1 | 8 |
| D7 翻译忠实度 | 正向规格 vs 实现 | 1 | 2 | 7 |
| D8 git 卫生与规范 | 工作树/钩子 | 1 | 2 | 7 |
| D9 正向业务对齐 | 假按钮/魔数双份/文案 | 2 | 2 | 6 |
| D10 真机与设备侧 | 只读分析（不连设备） | 1 | 1 | 8 |
| **合计** | | **20** | **18** | **62** |

分级：**P0 = 0**（静态审计无精确实测）/ **P1 = 0** / **P2 = 4** / **P3 = 16**。
未开域：**0**（10 域全开；D5 实际无新发现，3 条撤回 + 7 条跨域如实记少，不凑真问题）。

---

## D1 代码质量（4 真 / 2 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `rev64/tools/layout_align_check.py:486-495` — `check_geometry` 首层 `for dname in DIALOGS` 循环体只有两个 `continue`，零副作用、零失败收集，是纯空转死循环（真正的比对在第二层 :500-525） — `if dname not in src.keys() ... continue` | P3 | 真问题（NEW） |
| D1-02 | `src/render/quad.rs:102,114,125,159` — 4 个 quad 几何测试全部以 `scene_quads(450,800,...)` 调用，生产链是 900×1600 / 1236×2664（coord.rs:142）；尺寸相关几何缺陷（letterbox/分数按钮）永远测不到 — `scene_quads(450, 800, ...)` | P3 | 真问题（NEW） |
| D1-03 | `rev64/tools/ui_pixel_diff.py:27-28` — 原版/渲染截图尺寸不一致时只 `print` 后 `return`，不计入失败、不影响退出码；分辨率错配被静默跳过 — `if a.size != b.size: print(...); return` | P3 | 真问题（NEW） |
| D1-04 | `rev64/tools/ui_pixel_diff.py:59-67` — `title_bbox` 硬编码"军棋"标题的黄绿谓词（`100<g<200 and 80<r<180`），app 已改名"新军棋/逆军棋"且走自主设计，锚点检测必然漂移或漏检 — `if 100 < g < 200 and 80 < r < 180` | P3 | 真问题（NEW） |
| D1-05 | `src/render/coord.rs:109-110` — `PIECE_ELLIPSE_INV_A/B` 已标注"废弃（不再用于裁形）"但仍 `pub` 暴露 — `pub const PIECE_ELLIPSE_INV_A: f32 = 0.22; // 废弃` | — | 跨域重复（归 D7 矩形棋子清理主域） |
| D1-06 | `src/asset.rs:22-23` — `MENU_BASE_W/H` 全仓零引用，而 coord.rs:22-26 另写裸 `720.0/1280.0` — `pub const MENU_BASE_W: f32 = 720.0;` | — | 跨域重复（ROUND_01 D7-02 主域） |
| D1-07 | `src/render/geom.rs:14,150` — `draw_rects_rgba`/`menu_rects` 标 `#[deprecated]` 且零调用点，仍编入 so — `#[deprecated(note="UI-09: 未引用...")]` | — | 跨域重复（ROUND_24 D1-08 同类） |
| D1-08 | `src/jni.rs:1091-1101` — 疑 720→900→720 双缩放导致命中错位 — 撤回：`VIRTUAL_900*VIRTUAL_720=1.0`，`VIRTUAL_900` 未定义（`x` 实为 bx720×1.25，`:1101` 再 ×0.8 还原 bx720），ROUND_41 D9-02 已代数证伪 | — | 撤回误报 |
| D1-09 | `src/render/gpu.rs:308` — 函数注释仍称"正面椭圆"，但 :327-330 已按矩形原样绘制 — `/// 正面椭圆 + 去分隔线` | — | 跨域重复（ROUND_41 D7-02 主域） |
| D1-10 | `src/canvas.rs:25` — 疑 `w*h` 为 i32 乘法可溢出致 `resize` 巨量分配 — 撤回：真实 surface 上限 1236×2664（约 330 万像素）远低于 i32 上限，路径不可达 | — | 撤回误报 |

## D2 工具链门禁（6 真 / 2 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `rev64/tools/ui_pixel_diff.py:2,90-98` — 文件自称"UI 对齐权威判据"，但 `rust_all.sh` / `game_dev_pipeline.sh` G3 全仓 grep 零调用点；判据存在却从不守护生产代码 — `"""...逐像素差异分析（UI 对齐权威判据）"""` | P2 | 真问题（NEW） |
| D2-02 | `rev64/tools/ui_pixel_diff.py:70-87` — `check_title_anchor` 在偏差 >3px 时内嵌固定结论"已定位：orig 截图被纵向二次缩放 / 截图失真不可作真值"，只打印不置失败、无退出码 → 任何真实标题漂移都被一句注释豁免 — `print("⚠ 标题 y 偏差 —— 【已定位...】")` | P2 | 真问题（NEW） |
| D2-03 | `rev64/tools/ui_pixel_diff.py:42` — 差异率 >25% 仅标 `⚠`、>8% 标 `~`，从不产生 FAIL/非零退出；`main` 恒返 0 — `flag = "⚠" if pct > 25 else ...` | P3 | 真问题（NEW） |
| D2-04 | `rev64/tools/geometry_const_check.py:26-30` — `panel_offset` 正则失配返回 None，`main:78` 直接 `ox,oy,_,_ = panel_offset(t)` 解包 → TypeError traceback 崩溃，而非干净 FAIL（XML 语法微变即触发） — `m = re.search(r'<Window[^>]*rect="0,0,...` | P2 | 真问题（NEW） |
| D2-05 | `rev64/tools/geometry_const_check.py:20-22` — `glob.glob(f"{SPAK}/{name}_*.bin")` 多匹配时 `fs[0]` 任取其一；同名多版本 XML 会静默取错版本算真值 — `fs = glob.glob(...); return fs[0] ...` | P3 | 真问题（NEW） |
| D2-06 | `rev64/tools/ui_offline_check.py:18-34` — `render_ui` 生成 10 屏 PNG（render_ui.rs:23-34），像素判据只覆盖 6 项；Game/Settings/NewGame/ExitConfirm/Replay/Stats 6 屏零内容校验 — `CHECKS = [ ("menu",...), ... ]` 共 6 项 | P3 | 真问题（NEW） |
| D2-07 | `rev64/tools/ui_icon_pos_check.py:35` — F-16 已从 coord.rs 解析 TRUTH_720，但 720→900 换算仍硬编码 `×1.25`（VIRTUAL_900 副本） — `TRUTH = [(x * 1.25, y * 1.25) ...]` | — | 跨域重复（ROUND_48 D2-02 主域） |
| D2-08 | `rev64/tools/ui_truth_verify.py:32-33` — 同一 `re.match(r'c(-?\d+),...')` 赋值连续两行，第一行被覆盖为死语句 — `m=re.match(...); m=re.match(...)` | — | 跨域重复（ROUND_35 D2-05 / ROUND_60 D1-03 主域） |
| D2-09 | `rev64/tools/ui_truth_verify.py:83-84` — 自称"离线权威判据"却读 C 参考树 `src_rs/ui_menu.h/.c`，不核出货的 Rust `ui.rs` — `open(WS+'/rev64/forward/src_rs/ui_menu.h'...)` | — | 跨域重复（ROUND_35 D2-02 / ROUND_60 D2-06 主域） |
| D2-10 | `rev64/tools/geometry_const_check.py:75-106` — 疑"整个 UI 几何都被该门禁守护" — 撤回：本工具仅 5 组按钮，面板/菜单/控制条盲区 ROUND_35 D2-01 已记，非本轮新增 | — | 撤回误报 |

## D3 文档一致性（2 真 / 1 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `src/ui.rs:373-375` — `MENU_BTN_NET/LOCAL/FOUR` 是 720 基准 Rect，但行尾注释写 900 系坐标 `(215,1371)-(429,1479)`，同一值两套单位并置易误导调用方按注释尺寸传参 — `Rect{x:172,y:1097,...} // (215,1371)` | P3 | 真问题（NEW） |
| D3-02 | `src/jni.rs:1100` — 注释"MotionEvent 坐标是 view 实际尺寸（900×1600）→ 归一化到 720×1280"误导：`x/y` 在 :1090-1092 已过 ViewTransform 逆变换为 720 基准再 ×1.25，并非直接来自 MotionEvent — `// MotionEvent 坐标是 view 实际尺寸（900×1600）` | P3 | 真问题（NEW） |
| D3-03 | `docs_rs/WGPU_RENDER_DESIGN.md:23,26` — 称 wgpu"按真实 view 铺满全屏"，但 coord.rs:22-27 是 letterbox（`s=min(vw/720,vh/1280)`+yoff），20:9 屏上下留边 — `wgpu 直接按真实 view 铺满全屏` | — | 跨域重复（ROUND_03 D3-05 主域） |
| D3-04 | `docs_rs/WGPU_RENDER_DESIGN.md:4,71-108` vs `:113-129` — 头部/§6-8 仍"设备 146 / PENDING"，§9-10 已写 152 达成 — `当前 No route to host = PENDING` | — | 跨域重复（ROUND_03 D3-02 主域） |
| D3-05 | `docs_rs/WGPU_RENDER_DESIGN.md:12` — 记"gles 首选 + vulkan 兜底"，但 gpu.rs 硬编码 GL 后端无兜底分支 — `| 后端 | **gles 首选 + vulkan 兜底** |` | — | 跨域重复（ROUND_41 D3-01 主域） |
| D3-06 | `docs_rs/WGPU_RENDER_DESIGN.md:31` — 记 `OnGraphCreate → wgpu::instance → adapter/Device`，实际 jni.rs 对应入口 no-op — `OnGraphCreate → wgpu::instance → adapter/Device` | — | 跨域重复（ROUND_41 D3-02 主域） |
| D3-07 | `docs_rs/WGPU_RENDER_DESIGN.md:103-105` — 待办清单仍指向已拆分的 `src/render.rs`（现为 render/ 目录） — `src/render.rs build_pipeline/render` | — | 跨域重复（ROUND_03 D3-04 主域） |
| D3-08 | `src/asset.rs:176,604` — "当前 450×800"注释与真 surface 900×1600/1236×2664 脱节 — `坐标口径：画布 w×h（当前 450×800）` | — | 跨域重复（ROUND_01-24 持续项主域） |
| D3-09 | `src/render/gpu.rs:334-337` — 注释称"原版 tint (+8,+4,-8)"，但 coord.rs:94-96 `piece_tint` 已恒等 — `原版棋子 tint (+8,+4,-8)` | — | 跨域重复（ROUND_41 D7-01 主域） |
| D3-10 | `src/ui.rs:322-331` — 疑 `SETTINGS_BTNS_ORIG` 注释局部坐标 `(30,305)-(210,365)` 与值 `(165,750)-(345,810)` 矛盾 — 撤回：注释明确偏移 +135,+445，加后完全相等，无漂移 | — | 撤回误报 |

## D4 渲染 GL（2 真 / 2 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `rev64/tools/ui_pixel_diff.py:13-16` — `PAIRS` 仅 3 屏（主菜单/对局/☰），而 render_ui 产出 10 屏；7 个屏态（难度/新局/设置/退出/复盘/统计/游戏设置）从不与原版截图逐像素对账 — `PAIRS = [...3 项]` | P3 | 真问题（NEW） |
| D4-02 | `rev64/tools/ui_pixel_diff.py:34-36,48-49` — 逐像素统计与热图都 `range(0,w,2)` / `range(y0,y1,2)` 隔点采样，半格像素稀疏漂移（≤1px 文字位移）不可检出 — `for y in range(y0, min(y1,h), 2)` | P3 | 真问题（NEW） |
| D4-03 | `src/render/gles.rs:21-30` — `button_hit` 用朴素 `vx/view_w` 归一化，不走 ViewTransform letterbox，与唯一真值源矛盾（死代码） — `let nx = vx as f32 / view_w as f32;` | — | 跨域重复（ROUND_24 D4-03 主域） |
| D4-04 | `src/asset.rs:699-700` — 选中/缓冲框只在 `!c.is_empty()` 时画，点在空格（合法落点）无反馈 — `if !c.is_empty() && (ui_sel()==.. || ui_pending()==..)` | — | 跨域重复（ROUND_24 D4-04 主域） |
| D4-05 | `src/asset.rs:903,955,1002` — 三处"哑行" `cx=-9999` 被 base_rect 的 `max(0.0)` clamp 到画布 (0,0)，靠图集 x=0 透明才不可见 — `(idx, -9999.0, -9999.0, 1.0, 1.0)` | — | 跨域重复（ROUND_17 D1-N7 主域） |
| D4-06 | `src/jni.rs:1417` vs `src/asset.rs:935-936` — 终局"再来一局"命中用 900 系常量 (315..585/992..1152)，绘制用画布分数；1236×2664 屏 y 命中区约 [1596,1815] vs 绘制 [1652,1918] 仅部分重叠 — `if over && x>=315 && x<=585 && y>=992 && y<=1152` | — | 跨域重复（ROUND_01 D4-03 主域） |
| D4-07 | `src/jni.rs:1423` — 终局 overlay 上方 y820..990 整段可点触发 Replay，但 asset.rs 仅绘横幅+绿色按钮，无可见复盘按钮 = 隐形命中区 — `if over && y >= 820.0 && y <= 990.0` | — | 跨域重复（ROUND_01 D9-06 主域） |
| D4-08 | `src/wgpu_thread.rs:209,222-228` — `cached_size` 首帧后永不重读，surface 旋转/重建后仍按旧尺寸渲染 — `let (rw,rh) = if let Some(s) = cached_size { s }` | — | 跨域重复（ROUND_24 D4-01 / ROUND_26 D3-05 主域） |
| D4-09 | `src/wgpu_thread.rs:192` — 注释仍称出屏走 `asset::compose_board_rgba + canvas::draw_rgba_to_surface`，实际 :277 走 `log::native_window_draw` — `实际出屏走 asset::compose_board_rgba(CPU) + canvas...` | — | 跨域重复（ROUND_41 D3-04 主域） |
| D4-10 | `src/render/gpu.rs:521-524` — 疑 `u0=(sx+0.5)/tw` / `u1=(sx+sw-0.5)/tw` 半像素内缩丢边缘 — 撤回：标准纹理采样实践（防相邻格 bleeding），非几何缺陷 | — | 撤回误报 |

## D5 事件规则（0 真 / 3 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `src/rules.rs:234-247` — 暗棋大本营第二道门无 `dst.revealed`，Round 24 已坐实 rank 信息泄露 — `let d_rank = rank_of(dst);` | — | 跨域重复（ROUND_24 D5-01，父会话已修） |
| D5-02 | `src/jni.rs:247-291` — `inv_check` 跨调用快照在悔棋/复盘后假 `over3`，Round 24 已结构级重构 — `let over = changed.len() > 3;` | — | 跨域重复（ROUND_24 D5-02，父会话已修） |
| D5-03 | `src/gametest.rs:75-106` — 60 局固定 level=3 全收束和棋，胜/困毙分支零覆盖、门禁恒绿 — `total==60` 判据恒真 | — | 跨域重复（ROUND_24 D5-03，转队列） |
| D5-04 | `src/jni.rs:1479` — AI 回合连点只保留最后 cell（Option 覆盖），旧"输入永不丢弃"注释与实现冲突 — `u.set_pending(Some(cell))` | — | 跨域重复（ROUND_24 D5-04，2026-11-25 已修） |
| D5-05 | `src/jni.rs:947-953` — `ai_force_due` 把 due 设 now，最短下一 tick 落子 < 320ms 动画窗口 — `G_AI_DUE_MS.store(fx_now_ms(), Release)` | — | 跨域重复（ROUND_24 D5-05，转队列） |
| D5-06 | `src/jni.rs:885-912` — 走子第二步 `take_selected()` 先消费选中态，`can_move` 失败则玩家须重选起点 — `take_selected()` | — | 跨域重复（ROUND_24 D5-07 主域） |
| D5-07 | `src/rules.rs:259-261` — `is_camp && !walkable` 收口在 rail_path 已拒行营后冗余 — `if is_camp(tr,tc) { return false; }` | — | 跨域重复（ROUND_24 D5-08 主域） |
| D5-08 | `src/evt.rs:131-207` — 73 事件名表仅自测/静态判据消费 — `pub const EVENT_NAMES_73` | — | 跨域重复（FIX_QUEUE F-05，已接最小分发） |
| D5-09 | `src/ai.rs:229-234` — 疑 ai_score 同级互杀 900 与炸弹 800 分值倒挂 — 撤回：ROUND_24 及 tests/ai_score_orig_bridge 154 case 已核，非缺陷 | — | 撤回误报 |
| D5-10 | `src/jni.rs:1472-1482` — 疑 AI 回合玩家点击被丢弃 — 撤回：当前实现已改 `set_pending` + `ai_force_due`，不兑现也不丢，注释与代码一致 | — | 撤回误报 |

## D6 交付物包管理（1 真 / 1 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `rev64/tools/geometry_const_check.py:14-16` — `ROOT = "/disk/workspaces/jq"` 绝对路径硬编码于工具，clone 到其它路径后几何门禁读不到 spak_res/ui.rs 直接失准 — `ROOT = "/disk/workspaces/jq"` | P3 | 真问题（NEW） |
| D6-02 | `src/render/quad.rs:130-151` — `gpu_prewarm_covers_all_tex_variants` 靠 `include_str!` + `split("pub(crate) enum Tex {")` 文本解析枚举，格式微调即 panic，非类型级保障 — `.split("pub(crate) enum Tex {")` | — | 撤回误报（现有 Tex 枚举格式稳定，测试确实在跑；属脆弱性非当前缺陷） |
| D6-03 | `dist/MANIFEST.md:17` — "64 位 so"基准仍指 C 参考树，Rust 交付 so 实为 target/aarch64... — `libjunqi_rs.so` 基准 C 路径 | — | 跨域重复（ROUND_24 D6-01 主域） |
| D6-04 | `rev64/tools/rebuild_rust_apk.sh:74-76` — 全量拷贝 spak_res 与 refs 清单 63 张口径分叉 — `cp -f $WS/rev64/dist/spak_res/*` | — | 跨域重复（ROUND_24 D6-02 主域） |
| D6-05 | `rev64/tools/build_phases.sh:89-108` — `inject_spak_res` 按 refs 注入，与 Rust APK 全量口径分叉 — `inject_spak_res` | — | 跨域重复（ROUND_24 D6-03 主域） |
| D6-06 | `rev64/tools/hash_baseline_consistency_check.py:66-80` — 只核 Rust APK 三处 + phase3 两处，phase0/1/2 哈希不实算 — `p3_apk`/`APK` 两路径 | — | 跨域重复（ROUND_24 D6-04 主域） |
| D6-07 | `docs_rs/INDEX_FORWARD.md:28` — 仍记 8092 行/135 测试，与实测不符 — `Rust 源码合计 8,092 行，#[test] 135 个` | — | 跨域重复（ROUND_24 D3-01 主域） |
| D6-08 | `rev64/tools/ui_offline_check.py:15` — `OUT = "/tmp/opencode/ui_offline"` 与多脚本共享固定路径，存在竞争 — `OUT = "/tmp/opencode/ui_offline"` | — | 跨域重复（ROUND_60 D6-02 主域） |
| D6-09 | `rev64/tools/ui_pixel_diff.py:54` — 热图输出硬编码 `/tmp/opencode/ui_diff_{name}.png` — `hm.save(out)` | — | 跨域重复（同类固定 tmp 路径主域） |
| D6-10 | `dist/MANIFEST.md` APK 哈希 — 疑三处哈希漂移 — 撤回：ROUND_24 已实算=MANIFEST=INDEX 一致，无当前漂移 | — | 撤回误报 |

## D7 翻译忠实度（1 真 / 2 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `src/render/gpu.rs:317` — 预处理循环硬编码 `0..28`（4×7 图集格数），而 cell_w/cell_h 由实际纹理尺寸算出；图集改版（非 4×7）时预处理越界/漏格静默发生 — `for cell in 0..28usize` | P3 | 真问题（NEW） |
| D7-02 | `src/render/gpu.rs:334-337` — 注释称 `piece_tint` 为 (+8,+4,-8) 真机色变换，实际 coord.rs:94-96 恒等 — `原版棋子 tint (+8,+4,-8)` | — | 跨域重复（ROUND_41 D7-01 主域） |
| D7-03 | `src/asset.rs:194-195` — `DrawTarget::piece` 文档仍写"椭圆正面/方块背面"，coord.rs:112 已恒 true（矩形） — `/// 棋子：椭圆正面 / 方块背面` | — | 跨域重复（ROUND_41 D7-02 主域） |
| D7-04 | `src/gametest.rs:11-16` — `ai_step` 的 `_me` 参数完全不用（只用 st.turn），与 C `ai_step(me)` 语义漂移 — `fn ai_step(_me: ...)` | — | 跨域重复（ROUND_24 D7-04 主域） |
| D7-05 | `docs_rs/SPEC_HUMAN_PLAY.md:209` — §7 仍写"复盘强制全 revealed=1"，save.rs:123 已删该强制 — `重建时强制全 revealed=1` | — | 跨域重复（ROUND_24 D7-03 主域） |
| D7-06 | `docs_rs/SPEC_BUSINESS.md:68` — EV_DEAD 名级"子被吃/同归"与 state.rs:158 "撞雷/送死"归属不一致 — `EV_DEAD 名级...` | — | 跨域重复（ROUND_24 D7-02 主域） |
| D7-07 | `src/save.rs:3` — 模块头"复盘=明棋范式"与 :123 已删强制相反 — `强制全 revealed=1` | — | 跨域重复（ROUND_24 D3-04 / F-19 主域） |
| D7-08 | `src/asset.rs:8-13` — `MENU_TEXT_*` 手抄自 C，C 侧另有一份无自动核对 — `pub const MENU_TEXT_W: [u32;5] = [...]` | — | 跨域重复（ROUND_01 D7-02 主域） |
| D7-09 | `src/render/coord.rs:94-96` — 疑 `piece_tint` 恒等丢失原版染色 — 撤回：2026-11-24 用户定案"直接用验证过的原版图集原色，不再 tint"，恒等是正确设计 | — | 撤回误报 |
| D7-10 | `src/render/coord.rs:112-114` — 疑 `in_piece_ellipse` 恒 true 未裁椭圆 — 撤回：原版棋子图集四角全不透明（实测 2120/2120），矩形是真值 | — | 撤回误报 |

## D8 git 卫生与规范（1 真 / 2 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `rev64/forward/audit/pipeline/ROUND_ANGLES.md` + `SUBAGENT_INSTRUCTIONS.md`（本轮 `git status` 显示 `??`） — 两份审计纪律/视角文件未纳入版本库，clone 后子代理拿不到指令 — `?? ROUND_ANGLES.md` / `?? SUBAGENT_INSTRUCTIONS.md` | P3 | 真问题（NEW，工作树实测） |
| D8-02 | `.git/hooks/pre-commit` — 仅校验三处哈希，不校验 INDEX_FORWARD 测试数/行数 — `hash_baseline_consistency_check.py` 只比 md5 | — | 跨域重复（ROUND_24 D8-01 主域） |
| D8-03 | `rev64/tools/install_hooks.sh:3` — pre-commit 装在本地 `.git/hooks` 不入版本库，新 clone 不手动跑则门禁缺席 — 脚本头自承 clone 后需 install | — | 跨域重复（ROUND_24 D8-02 主域） |
| D8-04 | `rev64/tools/hash_baseline_consistency_check.py` — 疑 phase0/1/2 哈希不核致静默漂移 — 撤回：本轮静态无产物变更，无实证漂移，归 D6-06 主域 | — | 撤回误报 |
| D8-05 | `rev64/tools/game_dev_pipeline.sh:96-102` — 疑 `ui_control_audit.py` 失败被吞 — 撤回：实读 :97-102，`uictrl_rc` 显式判非零并 `return 1`，未静默 | — | 撤回误报 |
| D8-06 | `rev64/forward/src_rs_rust/examples/render_ui.rs:20` — 输出目录 `/tmp/opencode/ui_offline` 硬编码，与多工具共享 — `let out = "/tmp/opencode/ui_offline";` | — | 跨域重复（D6-08 主域） |
| D8-07 | `rev64/tools/ui_pixel_diff.py:12` — `ROOT = "/disk/workspaces/jq"` 绝对路径硬编码（同 D6-01） — `ROOT = "/disk/workspaces/jq"` | — | 跨域重复（D6-01 主域） |
| D8-08 | `docs_rs/INDEX_FORWARD.md:52` — 称 pipeline 99 轮，实际 ROUND 文件仅部分落地 — `99 轮 × 100 候选` | — | 跨域重复（INDEX 漂移主域） |
| D8-09 | `dist/MANIFEST.md` 三签口径 — 撤回：aapt/nm 实锤 v1+v2+v3 全 true，无非实锤差异 | — | 撤回误报 |
| D8-10 | `rev64/forward/docs_rs/EXPERIENCE_LOG.md` — 经验库规模与 INDEX 数字不一致 — `7483 行` | — | 跨域重复（ROUND_24 D3-02 主域） |

## D9 正向业务对齐（2 真 / 2 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `src/asset.rs:836-837` — ☰ 面板宽 `840.0/1.25` 内联手算，而 VIRTUAL_720 公共常量（coord.rs:57）已存在未用；同一换算两处维护 — `base_rect(&vt, 24.0, 424.0, 840.0/1.25, 530.0/1.25)` | P3 | 真问题（NEW） |
| D9-02 | `src/jni.rs:1346-1348` — 复盘控制条 5 按钮 x 数组 `[10,104,198,292,386]` 与 asset.rs:921 各写一份；ROUND_39 D4-02 已证几何一致，但仍是双份魔数，改一处即画点错位 — `[10.0f32, 104.0, 198.0, 292.0, 386.0]` | P3 | 真问题（NEW，维护面） |
| D9-03 | `src/asset.rs:546` vs `:16-17` — 同文件注释一面称"5 个按钮全画回"、一面称"只画 2 个有效按钮"，口径相反 — `5 个按钮全画回` / `只画 2 个有效按钮` | — | 跨域重复（ROUND_01 D9-02 / F-03 主域） |
| D9-04 | `src/jni.rs:1109-1116` — 联网/联机/四国/房子命中仅 setprop 记录 — `Some("net") ... Some("house")` | — | 跨域重复（ROUND_06 D9-01，已补边界对话框） |
| D9-05 | `src/ui.rs:182-186` — `difficulty_select` 无条件 `st.cfg=[1,1,1,1,1]` 重置用户规则开关 — `st.cfg = [1, 1, 1, 1, 1];` | — | 跨域重复（ROUND_24 D9-04 主域） |
| D9-06 | `src/ui.rs:191-198` / `:272-276` — `newgame_confirm`/`open_ingame_menu` 零调用死代码 — `pub fn newgame_confirm` 无调用点 | — | 跨域重复（ROUND_24 D9-01/02 主域） |
| D9-07 | `src/jni.rs:1275-1282` — 软件信息硬编码"版本 1.6.8" — `"版本 1.6.8 · 64 位正向重写版"` | — | 跨域重复（ROUND_24 D9-03 主域） |
| D9-08 | `src/rules.rs:404-416` — `can_select_for_touch` 暗棋未翻子返 true 与 `apply_player_cell` 无状态翻棋并存 — `if st.mode==MODE_FLIP && !c.revealed` | — | 跨域重复（ROUND_24 D9-05 主域） |
| D9-09 | `src/jni.rs:1417` — 疑终局"再来一局"按钮点不到 — 撤回：9:16 基准屏（900×1600）实测命中区=[315,585]×[992,1152] 与绘制完全相同；错位只在 20:9，归 D4-06 | — | 撤回误报 |
| D9-10 | `src/asset.rs:546` — 疑 3 小按钮+房子是画了点不动的假按钮 — 撤回：ROUND_06 已补诚实边界对话框（jq_show_dialog），非假按钮 | — | 撤回误报 |

## D10 真机与设备侧（1 真 / 1 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `rev64/tools/ui_icon_pos_check.py:43,45-53` — 检测坐标按 `sx=900/w, sy=1600/h` 线性归一化到 900 基准；对 letterbox 的 20:9 真机截图（1236×2664，yoff≈233）图标 y 会被错误换算 → 合法渲染也判 FAIL — `sx, sy = 900.0/w, 1600.0/h` | P2 | 真问题（NEW，静态几何实证） |
| D10-02 | `rev64/tools/ui_pixel_diff.py:4` — 原版截图标注 `com.cnvcs.junqi v152`，而设备端出货包名已是 `com.qwsaeda.junqirs`；对照基准来源口径过时 — `com.cnvcs.junqi v152 真机实拍` | — | 撤回误报（包名演进史，原版 v152 截图仍是合法业务事实源） |
| D10-03 | `rev64/tools/rust_all.sh:358` — 真机路线 rm 钩子文件却不清 `jq.<name>_res` — `rm -f /data/local/tmp/jq_hook_*` | — | 跨域重复（ROUND_24 D10-01 主域） |
| D10-04 | `src/jni.rs:380-383` — `jq.dumpseq_done` 在转储内容生成前先写，setprop 失败则空 → 重放 — `setprop("jq.dumpseq_done", ...)` | — | 跨域重复（ROUND_24 D10-02 主域） |
| D10-05 | `rev64/tools/e2e_touch_check.sh:12` — `prop()` 无 adb_ensure 自愈，离线字符串当属性值 — `prop(){ $A shell getprop "$1"; }` | — | 跨域重复（ROUND_24 D10-03 主域） |
| D10-06 | `rev64/tools/e2e_touch_check.sh:32-36` — tap 98 1470 为 900×1600 特化，未核 wm size — `tap 98 1470` | — | 跨域重复（ROUND_24 D10-04 主域） |
| D10-07 | `rev64/tools/rust_all.sh:173-176` — wait_prop 15×1s 无总超时，半离线堆积 — `while [ $n -lt 15 ]; do ... sleep 1` | — | 跨域重复（ROUND_24 D10-05 主域） |
| D10-08 | `src/jni.rs:137` — `G_RENDER_WH` 默认 (900<<32)|1600，真机 OnGraphChange 断裂时靠 surfaceFrame 回填 — `AtomicU64::new((900u64<<32)|1600)` | — | 跨域重复（ROUND_26 D3-04 / FIX_QUEUE F-26 主域） |
| D10-09 | `src/wgpu_thread.rs:300` — 帧末固定 sleep 400ms（≈2.5fps） — `sleep(Duration::from_millis(400))` | — | 跨域重复（ROUND_24 D4-07 主域） |
| D10-10 | `src/jni.rs:1461-1462` — 疑 view_to_cell 用硬编码 900×1600 — 撤回：实读 :1088-1089 取 `render_size()`（G_RENDER_WH 原子真实 surface），非硬编码 | — | 撤回误报 |

---

## 核验结论（本轮主视角逐条回答）

1. **ViewTransform 是否单一真值源？** —— 主体是（coord.rs:21-40 正逆对称、cell_from_base 共享）；但 `asset.rs:836-837` 仍有 `840.0/1.25` 内联换算、`ui.rs:22-23` 的 `MENU_BASE_*` 反成死常量（D9-01 / D1-06）。
2. **触摸命中与绘制几何是否一致？** —— 9:16 一致；`jni.rs:1417` 终局按钮在 20:9 仍存在画点部分错位（D4-06，往轮已记持续项）、`jni.rs:1423` 隐形复盘区（D4-07，往轮已记）。本轮无新增同类分歧。
3. **坐标单位口径是否清晰？** —— `ui.rs:373-375` 出现 720 基准 Rect 配 900 系注释（D3-01）；`jni.rs:1100` 注释把已变换的 x/y 误述为原始 MotionEvent（D3-02）。
4. **文字图集几何稳健吗？** —— 哑行 clamp 到 (0,0)（D4-05，ROUND_17 已记）、`title_bbox` 硬编码旧标题色（D1-04）、`text_rows` 行高靠"哑行撑 max_row"（D4-05 同族）。
5. **UI 门禁真的守护出货代码吗？** —— 部分否：`ui_pixel_diff.py` 自称权威判据却零调用点（D2-01）且内嵌失败豁免（D2-02），`ui_truth_verify.py` 核 C 不核 Rust（D2-09）、`ui_offline_check` 只覆盖 6/10 屏（D2-06）。
6. **工具健壮性？** —— `geometry_const_check.py` 正则失配即 TypeError 崩溃（D2-04）、glob 多匹配任取（D2-05）、绝对路径硬编码（D6-01）。
7. **P0 是否存在？** —— 无。全部为静态可定位项，无设备实测数据支撑 P0；P2 仅 D2-01/D2-02/D10-01/D2-04 四条（判据恒真/几何误判级）。

## Top P0

本轮无 P0（静态审计，无设备实测）。

最高杠杆（非 P0，供父会话决定）：
1. **D2-01 / D2-02**：`ui_pixel_diff.py` 名为准入判据、实为孤儿脚本 + 内嵌失败豁免——按 CODE_STYLE §9 属"判据恒真/静默降级"，修好后 UI 对齐结论才可信。
2. **D10-01**：`ui_icon_pos_check.py` 的 9:16 线性归一化与 coord.rs letterbox 不符，20:9 真机图标自洽判据会假 FAIL。
3. **D2-04 / D2-05**：几何常量门禁遇到 XML 语法微变即崩溃/取错版本，属于门禁自身不可信。

候选总数=100，真问题=20 / 撤回误报=18 / 跨域重复=62 / 未开域=0。
