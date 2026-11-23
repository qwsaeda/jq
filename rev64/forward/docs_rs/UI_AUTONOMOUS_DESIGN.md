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
