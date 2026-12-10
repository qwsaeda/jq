# 布局管理 SDD（LAYOUT_MANAGE_SDD）

> 用户 2026-12-09/10：「按原版规则对齐，每个都要有 SDD 设计文档，可以有出处的」。
> 本文档登记**布局管理**（载入/保存/清除布局、布阵）的每一项 UI 元素与行为的出处，
> 并如实区分【原版资源定义】与【正向自设计（S5）】。

## 0. 原版资源（第一手）

`rev64/dist/spak_res/` 中与布局管理相关的 XML（逐字摘录）：

```xml
<!-- datah_020 保存布局 -->
<Window style="Dialog" rect="0,0,400,535" center="true" modal="true">
    <Window name="Title" style="TransLabel" rect="55,10,390,50" color="black" text="保存布局"/>
    <Window name="List" style="ListBox" rect="20,75,380,440" vScrollStyle="VertScroll2" font="Small" column=",75,center,str;,-1,left,str"/>
    <Window name="Ok" style="Button" rect="15,455,100,515" text="保存"/>
    <Window name="Rename" style="Button" rect="110,455,195,515" text="改名"/>
    <Window name="Delete" style="Button" rect="205,455,290,515" text="删除"/>
    <Window name="Cancel" style="Button" rect="300,455,385,515" text="关闭"/>
</Window>

<!-- datah_017 载入布局 -->
<Window style="Dialog" rect="0,0,400,535" center="true" modal="true">
    <Window name="Title" style="TransLabel" rect="55,10,390,50" color="black" text="载入布局"/>
    <Window name="List" style="ListBox" rect="20,75,380,440" vScrollStyle="VertScroll2" font="Small" column=",75,center,str;,-1,left,str"/>
    <Window name="Cancel" style="Button" rect="120,455,280,515" text="取消"/>
</Window>

<!-- datah_101 布局条（布阵屏底部） -->
<Window style="BackDlg" rect="10,705,w460,h60" image="">
    <Window name="Lay" style="Button" rect="0,0,w84,60" text="布局"/>
    <Window name="Ready" style="Button" rect="94,0,w84,60" text="出征"/>
    <Window name="Unready" style="Button" rect="188,0,w84,60" text="取消"/>
    <Window name="Back" style="Button" rect="376,0,w84,60" text="返回"/>
</Window>
```

## 1. 元素级出处表

| 元素 | 出处 | 状态 |
|---|---|---|
| 布局管理面板 400×535 居中 | datah_020 | ✅ 实现 |
| 标题「保存布局」黑字 | datah_020 Title | ✅ |
| 列表（名称 + 选中高亮） | datah_020 ListBox | ✅ 列表；⚠ 滚动未实现（见 §3） |
| 「保存」按钮（覆盖选中/自动新名） | datah_020 Ok | ✅ |
| 「改名」按钮 | datah_020 Rename | ❌ **未实现**（需文本输入，见 §3） |
| 「载入」按钮 | **无原版出处（S5，正向自设计）** | ✅ 占用了「改名」的位置（见 §3 决策） |
| 「删除」按钮 | datah_020 Delete | ✅ |
| 「关闭」按钮 | datah_020 Cancel | ✅ |
| 布阵屏按钮条（布局/出征/取消/返回） | datah_101 | ✅ 全部实现 |
| 布阵棋盘/棋子 | datax 棋盘图 + datax_177 棋子图集 | ✅ |
| 布局文件格式 `<名>.lay`（30 字节原版布局） | 自设计（`save::layouts`） | ✅ 文档化 |

## 2. 数据层

`save::layouts::LayoutStore`：每布局一个 `<名称>.lay`（恰 30 字节 = 原版 `JQ_DEFAULT_LAY` 同构），
原子写（tmp+rename），名称校验防路径穿越；`list/save/load/rename/delete` 全实现。
目录：`<app files>/layouts`（与存档同 files 根）。

## 3. 决策与缺口（如实登记）

### 3.1 「改名」未实现 + 「载入」自设计
- 原版「改名」需要文本输入；datah_020 无输入控件（原版输入走 Java 输入框，Rust 树无该通路）。
- 为让布局能**载入**（否则保存的布局无处可用），正向实现把该槽位画成「载入」。
- **这是 S5 自设计，不是原版**。可选项（待用户裁决）：
  - (a) 保留现状（载入占用改名槽）；
  - (b) 接通 Java 输入对话框，实现真「改名」，载入改为点列表行；
  - (c) 按 datah_017 单独做「载入布局」屏，020 只保留 保存/删除/关闭。

### 3.2 列表滚动（原版 `vScrollStyle="VertScroll2"`）
- 原版列表可滚动；当前实现最多显示 13 行（440/32），超出不可见。
- 未实现原因：触摸层只处理 `ACTION_DOWN`（无拖动事件），滚动需要手势或额外的翻页控件。
- 影响：布局数 > 13 时超出项不可选。已登记。

### 3.3 布局文件的"布局"语义
- 原版 30 字节布局同时编码**双方**半场（`init_from_layout_30` 同构）。
- 布阵屏编辑**己方**半场；`Setup::to_layout30` 把己方半场写进布局，红方由原版镜像规则生成。

## 4. 判据（可复现）

```bash
cd rev64/forward/src_rs_rust
cargo test --lib "layouts"    # LayoutStore 3 条（roundtrip/rename-delete/非法名与坏文件）
cargo test --lib "setup"      # 布阵模型 5 条 + 按钮条渲染
cargo test --lib "popup_layout"  # 布局对话框渲染（选中高亮突变→FAIL）
```

## 5. 诚实边界

- 「载入」按钮与列表选中样式（半透明蓝）是 S5 自设计；原版样式未知。
- 改名/滚动未实现（§3）。
- 无原版运行截图可对照本屏（orig_*.png 无布局管理屏）。
