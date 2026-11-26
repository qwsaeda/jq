# 对抗审计台账 ROUND 35

> 生成：2026-11-25 ｜ 任务书：`BRIEF_35.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：`?? rev64/forward/audit/pipeline/ROUND_ANGLES.md` + `?? .../SUBAGENT_INSTRUCTIONS.md`（harness 文件，其余 clean）｜ 方法：静态逐行审计（未连设备、未 cargo build/test）
> 本轮主视角：**UI 几何与触摸（ViewTransform / 坐标 / 命中区 / 图集 / 文字图集）**

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | 死元数据/锁/生命周期 | 2 | 3 | 5 |
| D2 工具链门禁 | 几何判据盲区/C 参照树/分辨率假设 | 6 | 2 | 2 |
| D3 文档一致性 | UI_COMPARE/INDEX/注释行号 | 6 | 1 | 3 |
| D4 渲染 GL | cell 阈值/文字图集行高/UV/图集裁剪 | 8 | 0 | 2 |
| D5 事件规则 | 规则门/反馈/AI 节奏（非本轮主视角） | 0 | 4 | 6 |
| D6 交付物包管理 | 纹理编译入 so/哈希/STORE | 1 | 1 | 8 |
| D7 翻译忠实度 | 文字对齐语义/规格追溯 | 1 | 1 | 8 |
| D8 git 卫生与规范 | 钩子/基准/工作树 | 0 | 2 | 8 |
| D9 正向业务对齐 | 命中区判据/双虚拟系/边界语义 | 4 | 2 | 4 |
| D10 真机与设备侧 | 属性/钩子/脚本时序（只读分析） | 0 | 2 | 8 |
| **合计** | | **28** | **18** | **54** |

分级：**P0 = 0**（纯静态审计，无设备/运行时实测，按纪律不造 P0）／**P1 = 0**／**P2 = 11**／**P3 = 17**。
未开域：**0**（10 域全开；D5/D8/D10 真问题为 0，如实记少，不把往轮重复硬标成新真问题）。

---

## D1 代码质量（2 真 / 3 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `asset.rs:8-13,1051-1060,1080-1086` — `MENU_TEXT_W/X/Y` + `menu_text_atlas.png` 在生产 `build_scene` 零消费，只剩测试自证；死图集元数据与测试维持成本 — `pub const MENU_TEXT_W...` 仅 test 引用 | P3 | 真问题 |
| D1-02 | `geometry_const_check.py:47-58` — `rs_const()` 用正则匹配 `pub const NAME = [...]`，注释里出现同类括号会被误吞；真值源解析脆弱（静态可见，未构造负向输入实测） — `re.findall(r'\(\s*([\d\s,]+)\s*\)', m.group(1))` | P3 | 真问题 |
| D1-03 | `asset.rs:292` — 疑 `Tex::White => unreachable!()` 可达致渲染线程 panic — 撤回：`:267 texture_rgba` 对 White 先返 None，该臂不可达（ROUND_24 D4-R1 / ROUND_34 D1-02） | — | 撤回误报 |
| D1-04 | `sfx.rs:152` — 疑 `unwrap_or_else(|| panic!(...))` 生产可崩 — 撤回：ROUND_34 D1-03 已逐臂确认 14 WAV match 齐全，panic 仅防御断言 | — | 撤回误报 |
| D1-05 | `save.rs:436,571,611,615,619` — 疑 5 处 `.expect()` 在生产读档路径 — 撤回：ROUND_34 D1-04 实读全在 `#[cfg(test)]` 块 | — | 撤回误报 |
| D1-06 | `jni.rs:610-639` — `board_snapshot` 三次独立 `with_lock` 取 sel/pending/棋盘，渲染可能得撕裂快照 — ROUND_24 D1-01 | — | 跨域重复 |
| D1-07 | `ui.rs:256-269` — `restart()` 同屏 `set_screen(Game)` 为 no-op，pending_cell 残留 — ROUND_24 D1-02（已修，↔不重复） | — | 跨域重复 |
| D1-08 | `log.rs:157-158` — 同函数重复 `#[cfg(target_os="android")]` — ROUND_24 D1-03 | — | 跨域重复 |
| D1-09 | `log.rs:65-66` — `CString::new` 失败 fallback 写属性名 "invalid" 静默污染 — ROUND_24 D1-04 | — | 跨域重复 |
| D1-10 | `log.rs:68-72` — `setprop()` 每次 `File::create` 探针文件，渲染循环持续私有目录 I/O — ROUND_24 D1-05 | — | 跨域重复 |

## D2 工具链门禁（6 真 / 2 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `geometry_const_check.py:75-107` — 门禁只核 5 组 `*_BTNS_ORIG`，完全不覆盖 `MENU_BTN_*` / `DIFFICULTY_PANEL` / `SETTINGS_PANEL*` / 弹窗面板 / 复盘控制条；这些几何漂移不被任何判据发现 — 全文仅 `DIFF/GAMESET/EXIT/SETTINGS/NEWGAME` 5 组 | P2 | 真问题 |
| D2-02 | `ui_truth_verify.py:83-84` — 判据读 `rev64/forward/src_rs/ui_menu.h/.c`（C 参考树）而非出货的 `src_rs_rust/src/ui.rs`；"UI 对齐"绿灯证明的不是 Rust 产品 — `h=open(WS+'/rev64/forward/src_rs/ui_menu.h'...)` | P2 | 真问题 |
| D2-03 | `ui_static_cmp.py:14-16` — 同上，`UI_MENU_C/RENDER_C` 指向 C 参考树；`layout_align_check.py` 按钮表亦为 C 表，Rust 几何无独立逐按钮真值核 — `UI_MENU_C = "rev64/forward/src_rs/ui_menu.c"` | P2 | 真问题 |
| D2-04 | `ui_icon_pos_check.py:43` — 归一化用 `sx=900/w, sy=1600/h` 各向异性缩放，无 letterbox；20:9（1236×2664）截图上图标经 ViewTransform 居中后 y 偏移，Δ 判据必假 FAIL — `sx, sy = 900.0 / w, 1600.0 / h` | P2 | 真问题 |
| D2-05 | `ui_truth_verify.py:32-33` — 同一 `re.match(r'c(-?\d+)...')` 连续写两遍，第一行结果被覆盖，死语句 — 两行完全相同 | P3 | 真问题 |
| D2-06 | `ui_icon_pos_check.py:35` — `TRUTH = [(x*1.25, y*1.25)]` 硬编码换算倍数，与 `coord.rs::VIRTUAL_900` 无绑定；F-16 只解了中心值副本，倍数仍是第三份魔数 — `for x, y in TRUTH_720)` | P3 | 真问题 |
| D2-07 | `ui_icon_pos_check.py:18-35` — 疑私存第三份 `TRUTH_720` 未跟随 coord.rs — 撤回：F-16 已改为正则解析 `ICON_CENTERS_720`，ROUND_07 D7-07 复核生效（↔已修） | — | 撤回误报 |
| D2-08 | `ui_icon_pos_check.py:48` — 疑"青色像素阈值"判据恒假 — 撤回：ROUND_06 W-03 实核当前图标确为青色，降级 P3 脆弱性非假绿 | — | 撤回误报 |
| D2-09 | `rust_all.sh` — `ui_color_check` 在生成 PNG 的 `ui_offline_check` 之前运行会读陈旧图 — ROUND_01 D2-02（已换序，↔已修） | — | 跨域重复 |
| D2-10 | `e2e_touch_check.sh:27,55` — 固定 `sleep 4` 违反 CODE_STYLE §11 轮询纪律 — ROUND_24 D2-08 | — | 跨域重复 |

## D3 文档一致性（6 真 / 1 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `UI_COMPARE.md:486-531` — 仍写"当前只在 16:9（900×1600）正确，全面屏会失真"，与现行 `coord.rs:21-28` 等比 letterbox + `:142,158` 20:9 roundtrip 单测相反 — `正向 app 当前**只在 16:9 下正确**，全面屏会失真` | P2 | 真问题 |
| D3-02 | `UI_COMPARE.md:402-416` — 仍以 `orig_*.png` 为参照断言 12 项"✅ 对齐"，而 `:598-606` 自身声明 `orig_*.png` 来源存疑不可作真值；同一文档前后互斥 — `:602 确切来源无法验证` vs `:402 ✅ 对齐` | P2 | 真问题 |
| D3-03 | `coord.rs:53-55` — 注释称"jni.rs 里散落 8 处的裸 `0.8` 魔数"，现 jni.rs 已全部走 `VIRTUAL_720` 常量（grep 0 处裸 0.8），注释过时 — `消除 jni.rs 里散落 8 处的裸 0.8 魔数` | P3 | 真问题 |
| D3-04 | `asset.rs:624` — 注释写"Menu 已在 :571 早退"，实际 Menu 早退在 `:609`；源码行号随重构漂移，注释指向错误位置 — `Menu 已在 :571 早退，故此处...` | P3 | 真问题 |
| D3-05 | `INDEX_FORWARD.md:59` — 列 `render_pixel_check.py` 为活跃 UI 判据，磁盘无此文件（死链） — 工具清单含 `render_pixel_check.py`，`ls` 不存在 | P3 | 真问题 |
| D3-06 | `FIX_QUEUE.md:12` — F-03 状态写"3小+房子绘制删除"，现 `asset.rs:560-573` 仍在画；真实处置是 ROUND_06 D9-01 的边界对话框，队列记录未更新 — `✅ 已修（只画2有效大按钮，3小+房子绘制删除）` | P3 | 真问题 |
| D3-07 | `dist/MANIFEST.md:36` — 疑验签口径仍写 v1+v2 — 撤回：ROUND_34 D3-01 实读已为 v1+v2+v3 | — | 撤回误报 |
| D3-08 | `INDEX_FORWARD.md:28` — 记 8092 行/135 测试，实测规模已超 — ROUND_24 D3-01 | — | 跨域重复 |
| D3-09 | `SPEC_HUMAN_PLAY.md:271-276` — §9.4 未同步 AI 500ms/催办/输入缓冲 — ROUND_24 D3-03 | — | 跨域重复 |
| D3-10 | `save.rs:3` vs `:123-125` — 模块头"强制全 revealed=1"与实现"删掉强制"矛盾 — ROUND_24 D3-04 | — | 跨域重复 |

## D4 渲染 GL（8 真 / 0 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `coord.rs:73-77` — `cell_from_base` 用 `by < BG_ROW6_CY(822)` 作上下半场分界，而渲染 `asset.rs:617-620` 的 image_row5/6 中心为 577/822、正确中点在 699.5；y∈[699.5,822) 的触摸被第一分支算成 row_f 6.7~8.4 → 命中绘制于 y=893/964 的 row7/8，落差 143~193px — `let row_f = if by < BG_ROW6_CY { (by - 222.0)/71.0 }` | P2 | 真问题 |
| D4-02 | `asset.rs:740-746` — `text_rows(Tex::GameSetText, th=414)` 从最大行号 5 推 `rh=414/6=69`，但该图集实为 9 行×46（`make_gameset_atlas.py:20 row_h=46`；同文件 `:816` 亦按 9 行 46 取字）→ 标题+4 标签+开/关按 69px 错位采样串字 — `let rh = tex_h / (max_row+1)`，GameSet 无哑行 | P2 | 真问题 |
| D4-03 | `asset.rs:875-878` — `text_rows(Tex::NewGameText, th=322)` 最大行号 4 推 `rh=322/5=64`，而 `make_newgame_atlas.py:14 row_h=46` 为 7 行×46 → 新局标题/玩法:/明暗棋: 按 64px 错位采样，与 D4-02 同型且未补哑行 — `let rows = [(0,360,508,...),(4,455,655,...)]` | P2 | 真问题 |
| D4-04 | `quad.rs:71-84` — GPU 路径 `piece()` 忽略 `_uv_h` 直接用整格 `cell_h` 作源高，而 CPU 路径 `asset.rs:721-722` 对暗子 `uv_h=cell_h-3` 去掉图集底部分隔线 → 同一暗棋子在 GPU/CPU 两条路呈现不同图集切片 — `fn piece(..., _uv_h: usize, ...)` / `sh: cell_h as u32` | P2 | 真问题 |
| D4-05 | `asset.rs:585` — `dim(0,0,w,h,255*65/100,255)` 注释写"65%=压暗到35%"，但 `quad.rs:64` 的等价 alpha=1-165/255≈0.35 只是黑覆盖；文案把"保留 65% 亮度"说成"压暗到 35%"自相矛盾 — `// dim(num,den) → RGB×num/den，65%=压暗到35%` | P3 | 真问题 |
| D4-06 | `asset.rs:837,843` — 内联 `/1.25` 换算（840/1.25、530/1.25、900系580/800÷1.25）未走 `coord.rs::VIRTUAL_720` 单一真值源，与 jni.rs 全面常量化口径分叉 — `base_rect(&vt, 24.0, 424.0, 840.0/1.25, 530.0/1.25)` | P3 | 真问题 |
| D4-07 | `asset.rs:836` — `const INM_COLS_720` 在渲染侧另立一份 4 列中心，与 `ui.rs:638-647 INGAME_BTNS` 命中列中心（125/289/447/606）数值近似但非同一常量；任一侧改动即"画点≠触点" — `const INM_COLS_720: [f32;4] = [124.8,288.8,447.2,606.4]` | P3 | 真问题 |
| D4-08 | `gpu.rs:521-524` — GPU 采样做 ±0.5 texel 内缩，CPU `asset.rs:334-335` 用 `dx*sw/dw` 最近邻无内缩；图集边界像素在两路结果不同，无测试钉死等价性（静态语义差，未实测像素） — `u0=(sx0+0.5)/tw` vs `sxp=sx0+dx*sw/dw` | P3 | 真问题 |
| D4-09 | `render/gles.rs:21-30` — `button_hit` 朴素 `vx/view_w` 归一化不走 ViewTransform letterbox（死代码） — ROUND_24 D4-03 / ROUND_34 D4-06 | — | 跨域重复 |
| D4-10 | `asset.rs:699-700` — 选中框只在 `!c.is_empty()` 时画，点空格合法落点无反馈 — ROUND_24 D4-04 | — | 跨域重复 |

## D5 事件规则（0 真 / 4 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `jni.rs:248` — 疑 `inv_check` 在 `Ev::Dead` 误判同归 — 撤回：ROUND_24 父会话已改动作内局部快照，Dead 分支保留目标格（ROUND_34 D5-01） | — | 撤回误报 |
| D5-02 | `UiFx` 新字段构造点漏填 — 撤回：ROUND_34 D5-02 实核 8 处构造全 `..Default::default()` 或显式全字段 | — | 撤回误报 |
| D5-03 | `inv_check` 的 `>3` 上限被合法同归突破 — 撤回：ROUND_34 D5-03 逐分支确认最多改 from/to 两格 | — | 撤回误报 |
| D5-04 | `rules.rs:419,438` — 疑暗棋 `can_select_for_touch` 与 `apply_player_cell` 翻棋语义并存致点不到 — 撤回：ROUND_34 D5-04 确认两函数各有屏态/回合门 | — | 撤回误报 |
| D5-05 | `rules.rs:234-248` — 大本营第二道门 rank 透视（现 `:248` 已补 `dst.revealed`） — ROUND_24 D5-01（已修，↔不重复） | — | 跨域重复 |
| D5-06 | `gametest.rs:75-106` — 60 局全和棋、胜/困毙分支零覆盖但门禁恒绿 — ROUND_24 D5-03 | — | 跨域重复 |
| D5-07 | `jni.rs:1476-1480` — AI 回合连点 `Option` 覆盖，先前输入静默丢失 — ROUND_24 D5-04 | — | 跨域重复 |
| D5-08 | `jni.rs:190-191` — `ai_force_due()` due=now 与"动画先播完"冲突 — ROUND_24 D5-05 | — | 跨域重复 |
| D5-09 | `jni.rs:884` — `take_selected()` 先消费，can_move 失败则选中丢失 — ROUND_24 D5-07 | — | 跨域重复 |
| D5-10 | `rules.rs:259-261` — `is_camp && !walkable` 收口在 `rail_path_straight` 已拒绝后冗余 — ROUND_24 D5-08 | — | 跨域重复 |

## D6 交付物包管理（1 真 / 1 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `asset.rs:253,263,265,278,288,290` + `gpu.rs:547-557` — `Tex::ImenText/BtnPressed/PopupPanel` 三张 PNG 全量 include_bytes 编进 so、解码缓存并进 `ALL_TEX` GPU 预热，但 `build_scene:605-1032` 零引用（grep 各 0 次）→ 无效纹理占 so 体积与每帧预热 — `Tex::PopupPanel => &POPUP_PANEL_CACHE` | P3 | 真问题 |
| D6-02 | `dist/phase_rs_rust.apk` md5 — 疑与 MANIFEST/INDEX 漂移 — 撤回：ROUND_12 D? 实算三处一致（`5debbb58…`），本轮未重算不另记真问题 | — | 撤回误报 |
| D6-03 | `dist/MANIFEST.md:17` — 64 位 so 基准指向 C 参考树产物而非 Rust 交付 so — ROUND_24 D6-01 | — | 跨域重复 |
| D6-04 | `rebuild_rust_apk.sh:74-76` — 全量 `cp spak_res/*` 入 assets 与 63 张 refs 清单口径分叉 — ROUND_24 D6-02 | — | 跨域重复 |
| D6-05 | `build_phases.sh:89-108` — `inject_spak_res` 按 refs 清单注入，与 Rust APK 全量口径分叉 — ROUND_24 D6-03 | — | 跨域重复 |
| D6-06 | `hash_baseline_consistency_check.py:66-80` — 哈希门禁只核 Rust APK 三处 + phase3 两处，phase0/1/2 不实算 — ROUND_24 D6-04 | — | 跨域重复 |
| D6-07 | `INDEX_FORWARD.md:57` — `rust_geom_check.py` 已删除仍列为门禁 — ROUND_32 D2-02 | — | 跨域重复 |
| D6-08 | `INDEX_FORWARD.md:65` — APK/so 哈希串与当前交付物口径 — ROUND_24 D6-01 同族 | — | 跨域重复 |
| D6-09 | `rebuild_rust_apk.sh:74-76` — STORE/zipalign 后置校验链 — ROUND_34 D3-02（实核 rc 生效，↔已修） | — | 跨域重复 |
| D6-10 | `dist/MANIFEST.md:36` — 验签 v1+v2+v3 口径 — ROUND_34 D3-01（↔已修） | — | 跨域重复 |

## D7 翻译忠实度（1 真 / 1 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `asset.rs:527-538,743` — `text_rows` 以整张 220px 图集宽 `tw` 作源宽缩放，而 `dlg_label_tex:490-493` 按真实字形宽 `wpx` 取子区；右对齐标签（如 GameSet 和棋:，`make_gameset_atlas.py:17-19` 字形贴右缘）因此右缘落在 box 边 305 而非注释声明的 290，偏差约 15px — `t.blit(tex, 0, sy0, tw, rh, dx, dy, dw2, dh2, ...)` | P3 | 真问题 |
| D7-02 | `uicmp/` 原版截图对照 12 项 — 疑可作当前 Rust 产品真值 — 撤回：ROUND_34 D7-09 已标跨域重复，且 `UI_COMPARE.md:598-606` 自承来源存疑 | — | 撤回误报 |
| D7-03 | `SPEC_HUMAN_PLAY.md:358-359` — §13 追溯矩阵未列新增回归测试 — ROUND_24 D7-01 | — | 跨域重复 |
| D7-04 | `SPEC_BUSINESS.md:68` — `EV_DEAD` "同归"归属与 `state.rs:158` 定义不一致 — ROUND_24 D7-02 | — | 跨域重复 |
| D7-05 | `SPEC_HUMAN_PLAY.md:209` — §7 "重建强制全 revealed=1"与 `save.rs:123-125` 相反 — ROUND_24 D7-03 | — | 跨域重复 |
| D7-06 | `gametest.rs:11-16` — `ai_step(_me)` 忽略指定方参数 — ROUND_24 D7-04 | — | 跨域重复 |
| D7-07 | `save.rs:3` 模块头复盘口径 — ROUND_24 D3-04 主域 | — | 跨域重复 |
| D7-08 | `ui_icon_pos_check.py:18-35` 第三份真值 — ROUND_06 D7-01（F-16 已修，↔不重复） | — | 跨域重复 |
| D7-09 | `ui_icon_pos_check.py:48` 绑死青色美术阈值 — ROUND_06 D7-02（W-03 降级 P3） | — | 跨域重复 |
| D7-10 | `coord.rs` C 行为分叉（900 系虚拟坐标） — ROUND_02 D7-03 | — | 跨域重复 |

## D8 git 卫生与规范（0 真 / 2 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D8-01 | 工作树 `?? ROUND_ANGLES.md` / `?? SUBAGENT_INSTRUCTIONS.md` — 疑为审计过程遗留脏文件 — 撤回：两者是 harness 下发的审计指令文件，非项目产物，本子代理不得改动 | — | 撤回误报 |
| D8-02 | 审计期间 HEAD 是否漂移 — 撤回：进入与退出均 `db145cfc`，本子代理未执行任何 git add/commit，行号以该提交为准 | — | 撤回误报 |
| D8-03 | `.git/hooks/pre-commit` 仅校验三处哈希，不校验 INDEX 测试数/行数 — ROUND_24 D8-01 | — | 跨域重复 |
| D8-04 | `install_hooks.sh` 装本地钩子不入版本库，新 clone 需手动装 — ROUND_24 D8-02 | — | 跨域重复 |
| D8-05 | `adversarial_audit_pipeline.sh:94` `grep -cE \|\| echo 0` 计数双行 — ROUND_34 D2-01 | — | 跨域重复 |
| D8-06 | `game_dev_pipeline.sh:29-34` `--stage` + `--to` 同时传时 REPORT 名分叉 — ROUND_34 D2-02 | — | 跨域重复 |
| D8-07 | `adversarial_audit_pipeline.sh:76-78` `--verify` 三锚点空壳即 PASS — ROUND_34 D2-05 | — | 跨域重复 |
| D8-08 | `rust_all.sh:12` / `game_dev_pipeline.sh:14` `set -uo pipefail` 无 `-e` — ROUND_01/06 D2-05 | — | 跨域重复 |
| D8-09 | `game_dev_pipeline.sh:74` G1 `--quick` / `:152-155` G6 只验 BRIEF — ROUND_24 D2-06/07 | — | 跨域重复 |
| D8-10 | `FIX_QUEUE.md:12` F-03 队列状态与实际代码处置分叉（D3-06 主域） — ROUND_06 D9-01 | — | 跨域重复 |

## D9 正向业务对齐（4 真 / 2 撤 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `asset.rs:1105-1112` — `undo_icon_hit_matches_device_probe` 用 (620,750)、半径 60 构造"真机悔棋坐标"判据，但真值 `ICON_CENTERS_720[1]=(500,698.4)`×1.25=(625,873)；y 差 123px → 测试钉的是幻影位置，(625,873) 反而可能不命中，属判据假绿 — `let in_undo = \|x,y\| (x-620).abs()<=60 && (y-750).abs()<=60` | P2 | 真问题 |
| D9-02 | `asset.rs:1070-1078` — `menu_btns_match_touch_hit` 对按钮 1（两人）只核 x/y，不核 w/h；`MENU_BTN_TWOPLAYER` 宽度或高度漂移不被发现 — `assert_eq!(MENU_BTNS[1].0...); assert_eq!(MENU_BTNS[1].1...);` 后无 `[1].2/.3` | P3 | 真问题 |
| D9-03 | `jni.rs:1091-1101` — 每个屏态分支都做 `bx720*VIRTUAL_900` 再 `*VIRTUAL_720` 回到 720 基准（净恒等），双虚拟系共存是冗余且易在新增分支漏一步 — `let x = bx720 * VIRTUAL_900; ... let (bx,by) = (x * VIRTUAL_720, ...)` | P3 | 真问题 |
| D9-04 | `ui.rs:362-364,414-445,650-656` — `Rect::contains` 用 `< x+w` 排他上界，而 `settings_btn_hit`/`newgame_btn_hit`/`ingame_hit` 用 `<= x1` 包含上界；同一坐标在两套语义下结论不同（边界像素） — `px < self.x+self.w` vs `x <= x1` | P3 | 真问题 |
| D9-05 | `ui.rs:373-377` / `asset.rs:560-573` — 疑 3 小按钮+房子是"画了点不动假按钮" — 撤回：`jni.rs:1109-1126` 对 net/local/four/house 弹边界对话框，ROUND_06 D9-01 已修；真正问题是队列状态未同步（D3-06），非假按钮 | — | 撤回误报 |
| D9-06 | `coord.rs:100-103` — 疑 `ICON_R=35` 声称"半径"却是方形命中（非圆） — 撤回：`asset.rs:1023-1029` 图标本身近矩形，方形命中区大于绘制区是有意设计（`:1021` 注释），非缺陷 | — | 撤回误报 |
| D9-07 | `ui.rs:191-198` — `newgame_confirm()` 全仓零调用死代码 — ROUND_24 D9-01 | — | 跨域重复 |
| D9-08 | `ui.rs:272-276` — `open_ingame_menu()` 零调用死代码 — ROUND_24 D9-02 | — | 跨域重复 |
| D9-09 | `jni.rs:1275-1282` — 软件信息文案硬编码"版本 1.6.8"无单一真值源 — ROUND_24 D9-03 | — | 跨域重复 |
| D9-10 | `ui.rs:182-186` — `difficulty_select` 无条件 `st.cfg=[1,1,1,1,1]` 重置用户设置 — ROUND_24 D9-04 | — | 跨域重复 |

## D10 真机与设备侧（0 真 / 2 撤 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D10-01 | 设备 10.0.182.152:5555 可达性 — 疑本轮可实拍验证 D4-01/D4-02 — 撤回：任务书禁止连设备，静态审计不声明设备结论，D4 各项为静态候选 | — | 撤回误报 |
| D10-02 | `jq.touch_screen` (jni.rs:1096) — 疑真机拒写 jq.* 导致诊断属性缺失 — 撤回：本轮未连设备、无实测，仅记 ROUND_24 D10-02 条件性风险，不另计新真问题 | — | 撤回误报 |
| D10-03 | `rust_all.sh:358` — 真机路线清钩子文件却不清 `jq.<name>_res` — ROUND_24 D10-01 | — | 跨域重复 |
| D10-04 | `jni.rs:380-383` — `jq.dumpseq_done` 在内容生成前先写，setprop 失败会每进程重放 — ROUND_24 D10-02 | — | 跨域重复 |
| D10-05 | `e2e_touch_check.sh:12` — `prop()` 无 `adb_ensure` 自愈，半离线时错误串当属性值 — ROUND_24 D10-03 | — | 跨域重复 |
| D10-06 | `e2e_touch_check.sh:32-36` — `tap 98 1470` 900×1600 特化未核 `wm size` — ROUND_24 D10-04 | — | 跨域重复 |
| D10-07 | `rust_all.sh:173-176` — `wait_prop` 15×1s 无总超时保护 — ROUND_24 D10-05 | — | 跨域重复 |
| D10-08 | `real_device.sh:83-84,131` — 真机 183 拒写 native jq.* 与 rust_all wait_prop 冲突 — FIX_QUEUE F-06（已修，DEV_REAL 分流） | — | 跨域重复 |
| D10-09 | `ui_icon_pos_check.py:43` 分辨率归一化假设 — D2-04 主域 | — | 跨域重复 |
| D10-10 | `UI_COMPARE.md:486-531` 全面屏失真旧口径 — D3-01 主域 | — | 跨域重复 |

---

## 核验结论（对本轮主视角重点怀疑的逐条回答）

1. **`cell_from_base` 的行分界是否错位？** —— 是。`coord.rs:73` 用 `by < 822` 分上下半场，但上下半场末/首行中心是 577/822（中点在 699.5，AGENTS.md 亦有"铁路中线 y=699.5"口径）；`asset.rs:617-620` 渲染把 image_row7/8 画在 y=893/964，而 `cell_from_base` 会把 y∈[699.5,822) 的触摸算成 row_f 6.7~8.4 并命中这两行 → 点空白河界会选中下方 143~193px 的棋子。静态确定性证据充分；因未连设备，按纪律定 P2，建议设备实测后升 P1（D4-01）。
2. **文字图集行高是否自洽？** —— 否。`text_rows` 用 `max_row+1` 反推行高是脆弱设计；Diff/Exit/GameInfo 三处靠"哑行"凑对（asset.rs:903/955/1002 已被 ROUND_17 D1-N7 记录其 clamp 副作用），而 GameSet（414px=9×46，传 max=5 → rh=69）与 NewGame（322px=7×46，传 max=4 → rh=64）两处**没补哑行**，必然串字。属本轮新发现（D4-02/03）。
3. **GPU/CPU 图集切片是否一致？** —— 否。`quad.rs:71-84` 的 `_uv_h` 被忽略，CPU `asset.rs:721` 给暗子去掉 3px 分隔线；GPU 暗棋子保留整格 → 两路切片分叉（D4-04）。
4. **悔棋图标命中判据是否钉对位置？** —— 否。`asset.rs:1107-1112` 的 (620,750) 与真中心 (625,873) y 差 123px，测试通过并不证明真实图标可点（D9-01）。
5. **"UI 对齐"判据是否真的核了出货代码？** —— 部分否。`ui_truth_verify.py` / `ui_static_cmp.py` / `layout_align_check.py` 核的是 C 参考树 `src_rs/` 而非 Rust 产品；Rust 几何门禁 `geometry_const_check.py` 只覆盖 5 组按钮，面板/菜单按钮/控制条全盲（D2-01/02/03）。
6. **假按钮是否仍存在？** —— 否（已修）。3 小按钮+房子仍绘制，但 `jni.rs:1109-1126` 已接边界对话框；真实残留是 FIX_QUEUE F-03 状态文案未同步（D3-06/D9-05 撤回）。
7. **是否存在 P0？** —— 否。全部发现为静态可见，按纪律 P0 = 0；数据丢失/崩溃级证据本轮未取得。

## Top 优先修复（按 P 级 + 影响面，均为静态候选待父会话核定）

1. **P2 — `coord.rs:73-77`（D4-01）**：行分界改用 row5/row6 中心的中点 699.5（或按最近行中心统一判定），并加"河界触摸不得命中 row7/8"的纯几何回归；真机确认后按 P1 处理。
2. **P2 — `asset.rs:740-746,875-878`（D4-02/03）**：`text_rows` 的行高应由图集声明的行数决定（或所有调用点补齐哑行使 max_row=rows_total-1），消除 GameSet/NewGame 串字；与已记 ROUND_17 D1-N6/N7 合并做结构性收敛。
3. **P2 — `quad.rs:71-84`（D4-04）**：`piece()` 使用 `_uv_h` 裁掉暗图集底部分隔线，使 CPU/GPU 切片同源。
4. **P2 — `asset.rs:1107-1112`（D9-01）+ `geometry_const_check.py:75-107`（D2-01）**：前者把判据锚点改为 `ICON_CENTERS_720` 解析值，后者把菜单按钮/面板/控制条纳入几何门禁，堵住"判据假绿 + 门禁盲区"组合。

## 方法论沉淀

- **逐文件逐行 + 文件大小交叉核验**：用 PNG IHDR 实读 220×414/220×322 等图集尺寸，再与 `make_*_atlas.py` 的 `row_h` 对照，才锁定 `text_rows` 的 rh 推导错误——这类缺陷"看源码看不出、看测试全绿"正是本轮主视角的盲区。
- **判据自证陷阱**：`undo_icon_hit_matches_device_probe` 与 D2-02/03 的 C 参考树判据共同说明"测试通过"不等于"真值正确"；审计必须回查判据锚点本身。
- **纪律**：100 候选 = 28 真 / 18 撤回 / 54 跨域重复，逐条带 `文件:行`；D5/D8/D10 真问题为 0 如实记少；撤销的 6 类怀疑均写明为何撤回；10 域全开，未开域 0。
- **工作树**：未改任何生产代码，未执行 cargo/git/adb；唯一新增写入为本台账文件。

---

候选总数=100，真问题=28/撤回=18/跨域重复=54/未开域=0。
