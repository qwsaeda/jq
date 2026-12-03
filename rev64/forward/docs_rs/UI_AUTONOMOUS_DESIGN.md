# 新军棋 UI 自主设计规范（完全正向开发，2026-11-23 用户定案）

> 用户定案："那就不做（追原版截图对齐），完全正向开发，自主设计。"
> 起因：`orig_*.png` 来源无法验证（UI_COMPARE 存疑声明），拿它当事实源算"平均差/100%还原"
> 是建立在未验证声明之上的自证。本规范改以【验证过的原版资源 + 业务文档 + 单一几何真值源 + 自洽判据】为准。

## 1. 设计基准（三层，均不依赖存疑截图）
1. **验证过的原版资源**（从原始 `军棋.apk` 现场解包字节/像素确认）：
   - `piece_atlas.png` = datah_183（字节一致）
   - `board_bg.png` = datax_177（像素一致）
   - `menu_bg.png` = datax_294（像素一致）
   - `btn_normal/pressed/gray.png` = datah_207/208/209 解码（原版按钮 9-patch）
   - `btn_color2.png` = datax_195（原版彩色按钮条）
   - 全部 `data*.bin/datah_*.bin/datax_*.bin` = SPAK 原版解包
   - 截图裁剪的资源（`menu_btn_big/small.png`、`icon_house.png`、`imen_*_atlas.png`）与 PIL 烘焙的
     `*_text_atlas.png`：视觉上照原版样子做，但**不声称是 APK 原版资源**，作为自主设计的美术素材使用。
2. **业务文档**：SPEC_HUMAN_PLAY §10（7 逻辑态/迁移守卫）、SPEC_BUSINESS §4（40+ 屏/5 按钮菜单/reachable≠usable）、
   GAME_DEV_GUIDELINE §1（状态机 + 两段触摸）。
3. **datah XML 几何真值**：ui.rs 的 `*_ORIG` 弹窗按钮常量 + layout_align_check.py 的 DIALOGS 表
   （Difficulty/GameSet/Settings/NewGame/Exit 全部 datah 真值）。

## 2. 自主设计原则
- **单一几何真值源**：720×1280 基准 + `render/coord.rs::ViewTransform` 等比+居中。渲染走 `base_rect`/`to_view`，
  触摸走 `to_base`，两者严格对称（画在哪就能点哪）。
- **公共常量共享**：图标中心/半径/绘制尺寸集中在 `coord.rs`（`ICON_CENTERS_720`/`ICON_R`/`ICON_DRAW_W/H`），
  asset.rs 渲染与 jni.rs 命中都引用——杜绝两套魔数。
- **棋子颜色用原版图集原色**（`piece_tint` 恒等），不再按存疑截图调色。
- **主菜单用验证资源自主组装**：datax_294 背景 + 按钮/房子美术 + datah 几何；5 按钮全画回。
- **弹窗皮肤**（米色渐变面板 + 蓝/灰 9-patch 按钮）：自主设计的自洽皮肤，颜色在代码里定义，不声称原版验证。

## 3. 判据口径（自洽性，不比截图）
- `ui_icon_pos_check.py`：真值 = 图标命中区中心（jni.rs/asset.rs 共用常量），验证"图标画在命中区中心"
  （渲染/触摸自洽），不再读 orig_game_real.png。
- `ui_color_check.py`/`ui_offline_check.py`：色调类别判据（蓝/灰/绿渐变），验证实际渲染 == 代码定义的皮肤。
- `layout_align_check.py`：datah XML 几何 Δ（真值源，保留）。
- 回归：`rust_all.sh` 全量 + 121 桌面测试 + 14 JNI 符号 + MuMu 出屏/走子/五判据。

## 4. 诚实边界
- 弹窗文字用 PIL + data_font_all.ttf 烘焙（字体是工作区引入，非 APK 原版）——原版文字是运行时渲染，
  APK 无打包字体可用，这是自主设计下的合理实现，不声称像素级复刻原版。
- 不再输出"vs orig_*.png 平均差/100%还原"这类指标——那些图来源存疑，指标无意义。

## 5. 回合机制与动效（ROUND_49 用户诉求③：研究棋牌类回合机制/动效，落地正向设计）

> 研究结论（2026-12-02，ROUND_49）：军棋是**回合制**游戏，动效是"看懂局面变化"的载体。
> 现有实现已具备回合**节奏**（AI 延迟）+ 翻棋/吃子动效，但**缺走子滑动动效**与**可见回合指示**。

### 5.1 回合机制（Turn）——现状与缺口
| 层 | 现状 | 缺口/落点 |
|---|---|---|
| 状态机 | `state.turn`（SIDE_BLUE/RED），`rules::try_move` 成功后切 turn；`Stage::Play/Over` | ✅ 已闭环 |
| 节奏 | 玩家走子后 `AI_REPLY_DELAY_MS=500`、翻棋后 `AI_FLIP_REPLY_DELAY_MS=1000` 才 AI 应着（OnTimer 每 100ms 驱动） | ✅ 已闭环（用户 2026-11-26"翻棋回合休息1s"） |
| 输入缓冲 | AI 回合内玩家点击 → `pending_cell`，AI 应着后 `drain_pending_player_cell` 兑现（不丢弃） | ✅ 已闭环（用户"我点的子没反应"根治） |
| **回合指示** | **无可见指示**——玩家=蓝（下）、AI=红（上），回合只由"能点谁"隐式体现 | ❌ 待加：画"你的回合/电脑思考中"标签 + 当前行动方棋子区微亮（chess: `currentTurn`/`isYourTurn` 高亮；gdp3: "界面须明确显示当前回合可做什么/轮到谁"） |
| 合法着高亮 | 选中子后无合法落点提示（需先点目标格） | ⚠ 可选：选中后画合法落点小圆点（chess: `.valid-move` 点/环；BGA: "玩家不该疑惑点哪"） |

### 5.2 动效（Animation）——现状与缺口
| 动效 | 现状 | 缺口/落点 |
|---|---|---|
| 翻棋 | 玩家白闪渐隐 320ms（`FX_FLIP`）、AI 橙脉冲（`FX_AI_FLIP`） | ✅ 已闭环 |
| 吃子 | 落点橙圈渐缩 + 同归起点圈 + 被吃子**正面渐缩揭示**（`FX_CAPTURE`/`FX_MUTUAL_FROM`/`FX_CAPTURE_PIECE`） | ✅ 已闭环（治"棋子无故消失"） |
| **走子（空移/推进）** | **✅ 已闭环（ROUND_50）**：棋子 from→to **滑行插值**（`MOVE_ANIM_MS=200ms` ease-out-quad），移动子**最后画**（置顶防 z 穿），`record_move_fx` 对**所有**走子打点（空移/推进/吃子） | 落点：`G_FX_MOVE` 原子 + `asset::move_anim()`（实时时钟判窗口）+ build_scene 插值置顶绘制；判据 `move_anim_render_pixels_diff`（动画帧 to 格消失+移动子在途，像素差显著） |
| 铁路滑行 | 无（棋子瞬移多格） | ⚠ 走子动效落地时按铁路线**沿线**插值（非工兵直行/工兵拐弯），避免"一格瞬移"观感 |
| 上一步高亮 | 无 | ⚠ 可选：from/to 格淡黄叠层（chess `lastMove`；BGA "动画解释从哪到哪"） |
| 回合切换 | AI 延迟提供节奏，但无"轮到你"脉冲 | ⚠ 可选：控制权回玩家时目标格/边框轻微脉冲 |

### 5.3 设计参数（自主设计，非原版像素）
- **走子滑行**：`MOVE_ANIM_MS=200`（BGA 建议 ≤0.5s；Pico-8 chess 实证"过快迟钝、过慢拖沓"，
  200ms 为"快而不跳"），`ease-out-quad`（起步快收尾缓，无过冲——军棋是军事棋，过冲显轻浮）。
  移动子最后画（z 序置顶），避免与静态子穿插。
- **回合指示**：不新增运行时文字渲染（原版文字是运行时渲染，APK 无打包字体——见 §4 诚实边界），
  改用**当前行动方棋子微亮**（每通道 +`TURN_HIGHLIGHT=24`，约 9% 提亮，不过曝不刺眼；蓝方=下 6 行，
  红方=上 6 行）+ 复用现有选中框色（`[80,230,255,200]`）作"可行动方"边界提示。这既满足"明确显示轮到谁"，
  又不在无字体前提下硬造运行时文字。
- **上一步高亮**：from/to 两格淡黄叠层（`[255,211,0,90]`，BGA lastMove 色系），320ms 渐隐，与吃子圈共存不冲突。
- **合法落点提示**：选中子后，其 `rules::can_move` 可达空格画半透明小圆点（占格宽 1/3），
  占敌格画圆环（chess `.valid-move` 双态）。仅在有选中态时绘制，开销 O(60) can_move/帧（已有同量级循环）。

### 5.4 实现入口（按可独立交付排序，每项带回归判据）
1. **走子滑行动效**（最大缺口）——**✅ 已实现（ROUND_50）**：`jni.rs` 加 `G_FX_MOVE`(from_cell,to_cell,ms) 原子
   （`pack_move`/`unpack_move` 布局，from/to 各 6 bit + ms 高 32 位）+ `record_move_fx` 对**所有**走子打点；
   `asset.rs` 加 `move_anim()`（实时时钟判 200ms 窗口，ease-out-quad）+ build_scene 命中时把该子画在
   `lerp(from_center,to_center,t)`（**置顶**，且 to 格本体跳过防双画；同归 to 空不画）。
   判据：`pack_move_roundtrip`（打包/哨兵/越界还原）+ `move_anim_render_pixels_diff`（动画帧 vs 基线像素差
   显著，to 格消失+移动子在途）；设备判据 `e2e` 触摸走子后 200ms 内棋子中心 from→to 连续（打点日志+截图序列）。
2. **行动方微亮**——**✅ 已实现（ROUND_52d）**：`asset.rs` 对局绘制时按 `state.turn` 给行动方棋子
   **每通道 +TURN_HIGHLIGHT(24)** 提亮（CPU 精确 `saturating_add`；GPU 显示列表用乘法 tint
   `1+lighten/255` 近似——GPU 仅方向性提示，判据在 CPU 路径）。统一归属方 `piece_side`：
   明棋/随机暗棋用 cell 真 side，固定暗棋布局（SIDE_UNKNOWN）按半区位置（蓝下 6 行/红上 6 行）。
   走子动画中的移动子**不**提亮（动画渲染时 turn 已切到对方，移动子是前行动方）。
   判据：`turn_highlight_pixel_diff`（同一布局仅 turn 不同逐像素 diff：行动方棋子 ±TURN_HIGHLIGHT；
   突变 `TURN_HIGHLIGHT=0` → FAIL，已实锤）。
3. **上一步高亮**——**✅ 已实现（ROUND_52d）**：`asset.rs` 叠加层，from/to 两格淡黄叠层
   （`[255,211,0,90]`，BGA lastMove 色系），320ms 渐隐（前 50% 满 alpha，后 50% 线性到 0），
   与吃子圈/行动方微亮共存不冲突。**单一真值 = `MOVE_ANIM` 描述符**（`last_move_highlight()`
   读 path[0]/path.last + started_ms，与走子滑行动画同源 INV-1，不另立通道）。画在棋子
   **之下**（格背景）——棋子占格 0.59×0.82，高亮在格缝隙+空格（from 格已空）可见。
   判据：`last_move_hl_returns_from_to_with_alpha` / `last_move_hl_none_after_window` /
   `last_move_hl_window_within_move_anim`（脏帧覆盖不变式）/ `last_move_hl_render_pixels_diff`
   （黄色谓词隔离高亮：高亮叠深棋盘 r≈121 g≈106 b≈32，排除移动动画移动子（蓝）与棋盘 bg，
   突变 `last_move_highlight` 恒 None → FAIL，已实锤）。
4. **合法落点提示**——**✅ 已实现（ROUND_52d）**：选中子后，其 `rules::can_move` 可达格显示
   ——**空格**：半透明小圆点（直径 ≈1/3 格宽，菱形近似，`draw_dot`）；**敌格**：红色圆环
   （`draw_ring`，chess `.valid-move` 双态）。**与规则层同源**：`legal_move_targets()` =
   `rules::can_move` 单一真值（无第二份可走性逻辑，INV-1）。选中态（fx.sel）已在场景签名
   （`UiFx` PartialEq）→ 脏帧判据天然覆盖（无时间源，不新增 `fx_anim_active` 扩展点）。
   判据：`legal_move_targets_pure`（与 can_move 逐格互证）/ `legal_move_hint_render_pixels_diff`
   （选中 vs 未选中逐像素：目标格 diff>20、远处非目标格 ==0；突变 `ui_sel` 恒 None → FAIL，已实锤）。
5. **铁路沿线插值**——**✅ 已实现（MOVE_ANIM_SDD M1，ROUND_51e）+ 专门判据（ROUND_52d）**：
   走子动效沿**规则路径**分段插值（`path_point` 弧长折线插值），非 from→to 直线 lerp。
   工兵沿铁路 BFS 拐弯（L 形），普通子沿行/列直线——路径与合法性判定**同源**
   （`rules::move_path` 单一真值，INV-1）。★ 原文判据"连续帧位置沿列/行单调"是**弱判据**
   （直线也满足单调，不具区分性）→ 补专门判据 `rail_path_animation_deviates_from_straight`：
   拐弯路径插值点**显著偏离** from→to 直线（最大垂距 >1.0，实测 2.83），直线路径恒在直线上
   （对照 <1e-3）；突变 `path_point` 改回直线 lerp → 拐弯路径垂距→0 → FAIL，已实锤。
   另 MOVE_ANIM_SDD §4 已覆 `anim_interpolated_point_stays_on_path_sampled`（21 进度采样，
   插值点恒在路径折线上）。

### 5.5 回合机制与动效的共同不变量
- **不阻断输入**：动效期间玩家点击仍登记（`pending_cell`）或走两步态机——动效是**视觉**层，不得让玩家
  "点了没反应"（2026-11-25 用户实锤的教训，见 §2 选中/缓冲架构）。
- **不假绿**：动效打点必须走 `record_move_fx`/`fx_*` 单一真值路径（玩家步/AI 步/测试钩子共用），
  判据挂 `ui_anim` 返回值而非"截图非黑%"（防"动画没播但截图凑合过"）。
- **动效时长 < AI 延迟**：走子滑行 200ms < `AI_REPLY_DELAY_MS=500`，玩家能看清自己子落位再等 AI；
  `MOVE_ANIM_MS` 加 `const{ assert!(MOVE_ANIM_MS < AI_REPLY_DELAY_MS) }` 编译期护栏（同 `AI_FLIP_REPLY_DELAY_MS` 模式）。
