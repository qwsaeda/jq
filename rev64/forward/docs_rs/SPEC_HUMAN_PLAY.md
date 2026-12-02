# 军棋人机对战 · 业务规格说明书（Rust 正向开发基准）

> 本规格是 Rust 版 `junqi_rs` 的**功能对齐基准**。只描述"输入 → 输出"业务行为，
> 不引用任何逆向地址/汇编证据。每条规则可被一组测试用例锚定（见 §追溯矩阵）。
> 范围 = 人机对战（含两人热座/暗棋翻棋/明棋布局/悔棋/复盘/存档）。
> **砍掉**：蓝牙联机、四国军棋、联网对战、账号系统。

---

## 0. 数据模型与编码契约（可序列化/可测试基准，对齐 C junqi.h）

| 字段 | 类型 | 取值域 | 语义 |
|---|---|---|---|
| `cell.rank` | u8 | 0-24 | 0=空；1-9 普通（1 最强…9 最弱）；10 炸弹；11 地雷；12 军旗；**明棋红方存 rank+0xc（13-24）** |
| `cell.side` | u8 | {0,1,0xFF} | 0=蓝 1=红 0xFF=未定色（暗棋未翻） |
| `cell.revealed` | u8 | {0,1} | 0=背面（暗棋未翻）1=正面 |
| `cell.flags` | u8 | 0 | 冗余位（可由 rank 派生，规则引擎不读）；★ ROUND_13 D3-N2：C 数据模型历史字段，Rust `State::Cell` 省略（rank/side/revealed 已足够），非实现缺失 |
| `turn` | u8 | {0,1} | 当前行棋方（蓝 0/红 1） |
| `stage` | enum | {PLAY, OVER} | 阶段（SETUP 死枚举省略） |
| `winner` | enum | {NONE(-1), BLUE(0), RED(1), DRAW(2)} | 胜负 |
| `mode` | u8 | {0,1} | 0=明棋 LAY 1=暗棋 FLIP |
| `moves_since_eat` | i32 | ≥0 | 连续无吃子步数（和棋 70 阈值） |
| `total_moves` | i32 | ≥0 | 总步数（和棋 1000 阈值） |
| `mines_cleared[2]` | i32 | ≥0 | 暗棋工兵挖雷计数 [蓝,红] |
| `pieces_left[2]` | i32 | ≥0 | 各方剩余子数（开局 [25,25]；**Rust 当前不增量维护**，仅初值 + 终局判定参考；旧稿所称 `refresh_movable_counts` 全量重算函数在正向 crate 中【不存在】，系文档漂移，ROUND_82 D3-01 已更正） |

**rank 编码还原**（`rank_of(cell)`）：
- `rank ≤ 12`：原值
- `rank > 12 且 side==RED`：`rank - 0xc`（明棋红方编码还原）
- `rank > 12 且 side∈{BLUE,0xFF}`：脏值哨兵 → 钳 12（军旗）

**格索引**：`idx = row*5 + col`（row 0-11，col 0-4）；`row = idx/5`, `col = idx%5`。

**30 字节布局 → 60 格映射**：蓝方 15 字节镜像到蓝半区（row0-5），红方 15 字节镜像到红半区（row6-11）；明棋红方 rank+0xc 编码，暗棋统一 raw 值 + side=0xFF。

| 项 | 值 | 说明 |
|---|---|---|
| 棋盘 | 12 行 × 5 列 = 60 格 | 索引 `row*5+col`；row0=蓝底线，row11=红底线 |
| 阵营 | 蓝 row0-5，红 row6-11 | 各 30 格 |
| 铁路 | ★ 2026-11-25 原版棋盘底图实测修正：纵 col0/2/4 三条贯穿线；横 row1/5/6/10 四条整行（行营/大本营除外）<br>真值源 = `board.rs::is_rail`（像素扫描 `board_bg.png` 黑白虚线，row0/11 无虚线=细线大本营行非铁路） | 非工兵直线滑行；工兵可拐弯。旧口径"col2 纵 + row0/5/6/11 横"错误（漏 col0/4、row1/10；错含 row0/11），已废 |
| 公路线/行营斜线 | ★ 正交相邻一步 + 每个行营与 4 个对角邻格由细斜线相连（`board.rs::is_road_step`，原版底图 X 纹实测） | 任何棋子沿公路线/行营斜线走一步；工兵铁路可拐弯绕行（E2/E3 真值由 CM=0 修正为 CM=1） |
| 行营 | 全盘 10 格（每方 5）：蓝 (2,1)(2,3)(3,2)(4,1)(4,3)，红 (7,1)(7,3)(8,2)(9,1)(9,3) | 安全岛：敌方不能**吃**行营中子；空行营可一步进入（含对角斜线）；行营非铁路不可被滑行穿行。旧"任意行营互达"补丁已删，改逐对角斜线直连 |
| 大本营 | 蓝 (0,1)/(0,3)，红 (11,1)/(11,3) | 军旗落点；进后不可再动（受 cfg1 开关）；空大本营不可入 |
| 每方棋子 | 25 子（5 空位，镜像分布） | rank 编码：1-9 普通（1 最强…9 最弱），10 炸弹，11 地雷，12 军旗 |

### 1.1 棋子等级（rank，小数字 = 强）
```
1 司令 > 2 军长 > 3 师长 > 4 旅长 > 5 团长 > 6 营长 > 7 连长 > 8 排长 > 9 工兵
10 炸弹（碰任何子双方消失，含军旗）
11 地雷（不可动，仅工兵可挖；地雷 > 除工兵外所有子）
12 军旗（不可动，被扛判负）
```

---

## 2. 规则开关（cfg，游戏设置弹窗可配）

| 开关 | 语义 | 默认 |
|---|---|---|
| cfg0 和棋 | 70 步无吃子 / 总 1000 步 判和棋 | 开 |
| cfg1 大本营 | 进入大本营的棋子是否冻结不可再动 | 开 |
| cfg2 吃雷 | 工兵撞雷：开=成功挖雷（雷消失工兵存活），关=送死 | 开 |
| cfg3 吃旗 | 普通扛旗是否判胜：开=扛旗即胜，关=扛旗入位不终局 | 开 |
| cfg4 暗棋门槛 | 暗棋下雷/旗仅工兵可攻击（雷无门槛，旗需已挖满 3 雷）；**仅对已翻明目标生效**；★ ROUND_41 未翻暗子零业务不可攻（目标恒拒，仅可翻）；★ ROUND_46 大本营翻出子可撞未翻出营（例外） | 开 |

规则引擎读开关为**实时全局值**（非开局快照），改开关即时影响后续判定：
- **cfg1 大本营**：按**源格当前位置**实时判冻结（子进大本营后 cfg1 关→该子可再动；关→开→立即冻结），无历史"曾进入"锁定
- **cfg4 作用域**（暗棋 mode=FLIP 时）：① 雷仅工兵可攻 ② 旗仅工兵且已挖满 3 雷可扛 ③ 大本营普通子安全岛（敌方不可吃）——cfg4=0 时三条全退明棋语义。**三条均只对【已翻明目标】生效**；★ ROUND_41 未翻暗子零业务不可攻（目标恒拒、仅可翻），
   防玩家凭"能否点动"反推暗子兵种（未翻目标一律拒，无从反推）；★ ROUND_46 大本营翻出子可撞未翻出营（例外，W-12）
- **cfg3 关的不可逆影响**：扛旗入位后旗被移除，无法再触发扛旗胜（见 §4.1 cfg3 关终局闭包）；再开 cfg3 不恢复已占旗位

---

## 3. 走子合法性（`can_move(from, to) -> bool`）

前置拒收（任一命中即 false）：
- 阶段非 PLAY
- from == to；from/to 越界
- 源格为空
- 回合不符：`src.side != turn`（暗棋 0xFF 未定子翻棋定色前不可走）
- 源为军旗/地雷（不可动）
- cfg1 开 且 源格在大本营 → 不可动
- 源未翻明（暗棋 `!revealed` 或 `side==0xFF`）

目标约束：
- 目标为己方子 → 拒
- 行营安全岛：目标在行营 且 被敌方占 → 拒（行营中子不可被吃）
- 暗棋 cfg4：目标大本营内**已翻明**普通子（非雷非旗）→ 拒（大本营安全岛）；★ ROUND_41 未翻暗子零业务一律拒
- 暗棋 cfg4：目标为**已翻明**雷 → 仅工兵可攻；目标为**已翻明**旗 → 仅工兵且已挖满 3 雷；★ ROUND_41 未翻暗雷/暗旗零业务不可攻（仅可翻）
- 空大本营不可入（布局期仅军旗/地雷可入，对局期空大本营无落点）
- ★ ROUND_41：暗棋**未翻暗子零业务不可攻**（side=UNKNOWN 未翻目标恒拒，仅可翻）——旧"可吃 side=0xFF 未翻子/碰撞翻开比大小"已废；★ ROUND_46 例外：**大本营翻出子可撞未翻暗子出营**（翻开按 rank 结算，非大本营源仍恒拒）

路径判定（可判条款闭合，对齐 C move_legal:353-431）：
- 一步相邻（4 邻接：同行±1 列 或 同列±1 行）→ 允许
- **行营格约束**（闭合）：
  - 空行营：仅一步相邻可入（`is_camp(to) && !adjacent → 拒`，非铁路不可滑行进入）
  - **行营→行营可直接移动**（★ 用户 2026-11-24 指正"行营也不能移动到行营中"：10 个行营格彼此都不相邻，
    旧版 `is_camp(to) && !adjacent → 拒` 拦死行营间移动；rulelay 原文只禁"敌方吃行营中子"未禁行营间移动 →
    放行：源格也在行营时允许跨行营，其余行营目标仍须一步相邻，非行营源不可滑行进远行营）
  - 行营内子（若存在）：**能走出到相邻格，源侧自由**（行营是安全岛非陷阱——
    **行营里的己方子能出来、能吃相邻的敌子**；用户 2026-11-24 指正项，须有桌面+真机回归覆盖）
  - 行营内**敌子不可被吃**（`is_camp(to) && dst 非空 && dst.side!=me → 拒`）
  - 行营内**己方不可叠占**（目标己方子 → 拒，§3 目标约束）
  - 行营格**永不可作铁路滑行落点/中途通行**（`walkable` 视行营为不可通行；工兵 BFS 到达目标须 walkable，故滑行不落行营）
  - **★ 规格空缺（BUSINESS_RISK_LEDGER P2-5 / R-028）**：敌方棋子能否进入对方行营——
    rulelay 原文只禁「敌方**吃**行营中子」未禁「进」→ 本实现按业务原文（允许进入、但营中敌子吃不掉）；
    是否禁止敌方进入待业务确认（见 FIX_QUEUE F-20）
- 非相邻走铁路（★ 2026-11-25 拓扑真值统一走 `board.rs::is_rail`：纵 col0/2/4 + 横 row1/5/6/10）：
  - **工兵**：BFS 铁路网（可拐弯），中间格须可通行（空、非行营、非大本营）；**滑行终点可为空格 或 已翻敌子（可吃）**（★ ROUND_42 用户"只能一步一步吃子"实锤：旧"滑行终点须为空、吃子走相邻一步"违背 rulelay「工兵可在铁路线上任意行走」→ 工兵核心价值=沿铁路飞挖雷/扛旗；未翻暗子零业务 ROUND_41 不可攻）。BFS 走真实铁路网，可绕行营（E2/E3 由 CM=0 修正为 CM=1）
  - **非工兵**：直线滑行（不拐弯），整行须为横铁路行(row1/5/6/10) 或 整列须为纵铁路列(col0/2/4)；中间格须为铁路且可通行（目标格可被占用=吃子，但目标为行营时已被上方行营条款拒）

---

## 4. 走子执行 + 结算（`try_move(from, to) -> 事件码`）

合法走子执行：源→目标交换 rank，按目标内容结算。

| 目标内容 | 结算 | 事件 |
|---|---|---|
| 空格 | 移动 | EV_MOVE |
| 敌方子（大吃小） | 吃子，源方留目标格 | EV_EAT |
| 敌方子（小碰大） | 被吃，目标方留源格 | EV_DEAD |
| 同级 | 互毁（双格清空） | EV_EAT（同级互杀用 EV_EAT，非 EV_BOMB） |
| 含炸弹（源或目标 rank=10） | 双格清空（同归） | EV_BOMB（**含炸弹撞旗：事件=EV_BOMB 非 EV_FLAG，恒判攻方胜，忽略 cfg3**） |
| 工兵挖雷（cfg2 开，目标 rank=11） | 雷消失工兵留位，mines_cleared[me]++ | EV_MINE |
| 工兵撞雷（cfg2 关） | 送死，工兵消失 | EV_DEAD |
| 扛军旗（目标 rank=12） | cfg3 开：攻方胜终局；cfg3 关：入位不终局继续 | EV_FLAG |

### 4.1 终局源优先级
吃旗/炸弹撞旗（即时终局）> 和棋 > 困毙（收口判定）。
- 吃旗成功（cfg3 开）：置 winner=攻方，stage=OVER
- 炸弹撞旗：**不受 cfg3 约束**，恒判攻方胜（炸弹分支在旗分支前命中）；**事件码=EV_BOMB（非 EV_FLAG），事件名级=Junqi.Bomb**（与扛旗 EV_FLAG 区分）
- 和棋（cfg0）：`moves_since_eat>=70` 或 `total_moves>=1000` → 判和
- **cfg3 关终局闭包**：扛旗入位（攻子落旗位、旗被移除不保留）后，**无二次扛旗胜**（旗位已被攻子占据）；该模式下终局仅余**和棋/困毙**两条路径（吃旗/炸旗即时终局均被 cfg3 关/炸弹恒判胜排除后的闭包）
- 困毙：**行动成功（走子/翻棋）且未即时终局时，先切 turn 至对手，再对当前行棋方（对手）做困毙判定**；困毙者负、对方胜。
  时序（对齐 C：行动 → 切 turn → stalemate_after 对 st->turn 判和棋/困毙）：
  ① 行动成功且非即时终局 ② turn=1-me ③ 先判和棋（cfg0 阈值）④ 未和棋则对**当前 turn 方**判困毙（无子可动/可翻 → 该方负）。
  **不可实现为"判刚行动方"。**

### 4.2 计步语义（逐分支真值表，对齐 C jq_try_move）
| 结算分支 | moves_since_eat | total_moves | 切 turn | stalemate_after |
|---|---|---|---|---|
| 空移 EV_MOVE | ++ | ++（尾部） | 是（PLAY 态） | 是 |
| 普通吃子 EV_EAT（大吃小） | =0 | ++ | 是 | 是 |
| 同级互毁 EV_EAT | =0 | ++ | 是 | 是 |
| 送死 EV_DEAD（src 弱被吃 sr>dr） | =0 | ++ | 是 | 是 |
| 炸弹同归 EV_BOMB（非撞旗） | =0 | ++（非终局尾部） | 是 | 是 |
| 炸弹撞旗（终局） | =0 | ++（分支内） | **否**（stage=OVER） | 否 |
| 扛旗 cfg3 开（终局） | =0 | ++（分支内） | **否**（stage=OVER） | 否 |
| 扛旗 cfg3 关（入位不终局） | =0 | ++ | 是 | 是 |
| 工兵挖雷 EV_MINE（cfg2 开） | =0 | ++（尾部） | 是 | 是 |
| 撞雷送死 EV_DEAD（非工兵 / cfg2 关） | **不变** | ++（尾部） | 是 | 是 |
| 翻棋 EV_FLIP | **不变** | **不变** | 是 | 是（翻棋收口） |

要点：
- **送死（src 弱被吃）`moves_since_eat=0`**（普通吃子比较块末尾统一清零，非 ++）；
  **撞雷送死 `moves_since_eat` 不变**（地雷未消失无子被吃，非"吃子活动"）。
- **翻棋不计步**（`moves_since_eat`/`total_moves` 均不动），和棋阈值只对走子累加。
- **终局步**（吃旗 cfg3 开 / 炸弹撞旗）：分支内置 `total_moves++` + `moves_since_eat=0`，**不切 turn、不走后续 stalemate_after**（stage=OVER 双守卫放行）。

### 4.3 回合流转
走子成功后 `turn = 1 - turn`（终局态不切）。翻棋成功后 `turn = 1 - turn`。

---

## 5. 翻棋（暗棋 FLIP 模式）

- 翻子对象（★ ROUND_40 贴 ruleflip 原文）：**任意**未翻暗子（`!revealed`，首手不限颜色）；翻出时按该子**暗藏色**（半区固定）定 side
- ★ 暗棋所有背面子（含军旗/地雷）均可翻（ruleflip「轮流翻棋定色」，ROUND_20/21 修正；明棋无翻子）
- 翻后 `revealed=1`，暗子 `side` 从 UNKNOWN 定为暗藏色；**首翻**时先手方=`暗藏色`、`ai_side`=反色（人机 AI 持反色，动态）
- 翻棋后**切 turn**（`turn = 1 - turn`）+ 调终局收口（和棋/困毙判定），**不计步**（`moves_since_eat`/`total_moves` 不变，见 §4.2）；收口对象=切换后的当前行棋方（见 §4.1/S7）

### 5.1 暗棋 vs 明棋 关键差异
| 维度 | 明棋 LAY | 暗棋 FLIP |
|---|---|---|
| 初始 revealed | 全 1 | 全 0（0xFF 未定色） |
| 未翻暗子目标 | 不适用 | ★ ROUND_41：零业务不可攻（仅可翻） |
| 雷/旗攻击 | 明棋任意子可扛旗 | cfg4 下仅工兵（雷无门槛，旗需挖满 3 雷） |
| 大本营安全岛 | 不适用 | 敌方不可吃大本营内普通子（雷/旗例外） |

### 5.3 开局初始化（30 字节布局 → 初始 state）
输入 30 字节布局（蓝方 15 字节 × 镜像红方 15 字节），产出：
- **明棋 LAY**：全 60 格按布局镜像落子；蓝方 rank 原值（1-12），红方 rank+0xc（编码域 13-24）；非空格 `revealed=1`；`side` 蓝=0/红=1；`turn=BLUE(0), stage=PLAY, winner=NONE, mode=LAY`；`moves_since_eat=total_moves=0, mines_cleared=[0,0], pieces_left=[0,0]`
- **暗棋 FLIP**（★ ROUND_45e 用户裁决「暗棋不是随机的 → 全盘随机洗牌 + 翻出定色」，替代 ROUND_40 半区固定）：
  - **随机布局**：50 子（每色 25：1司令/1军长/2师长/2旅长/2团长/2营长/3连长/3排长/3工兵/2炸弹/3雷/1旗）
    洗牌放**非行营 50 格**（46 兵站 + 4 大本营），行营 10 格空（安全岛开局空）；布局**随机**
    （不固定 JQ_DEFAULT_LAY），种子可控（生产 = 时间纳秒，测试 = 固定种子可复现）
  - **颜色预分配**：每色 25 子含各兵种，未翻子 `side=预分配色（蓝/红）`、`revealed=0`、rank raw；
    蓝子可到红半区（**不按半区**——区别于旧 ROUND_40 半区固定）；每色恰 1 司令（预分配保证）
  - **翻出定色**：翻出 reveal 预分配色（不靠半区）；首翻定色 = 第一个翻出的子颜色 → 先手方，
    `ai_side`=反色；`can_flip` 任意未翻子（ROUND_40 语义保持）
  - **零业务靠 `revealed`**（未翻不可动/不透视），不靠 side==0xFF（未翻 side 已有预分配色）
  - 旧 ROUND_40"半区固定色"已废（用户裁决：原文「翻出才确定颜色」→ 颜色未知 → 布局随机；
    "半区固定色"使颜色已知，违背「翻出定色」逻辑）。

### 5.4 布局限制（rulelay「棋子布局限制」三条）
- **炸弹不能放在第一行** —— "第一行" = 己方大本营所在行（蓝 row0 / 红 row11）。
- **地雷只能放在最后两行** —— "最后两行" = 己方大本营行及其相邻行（蓝 row0-1 / 红 row10-11）。
- **军旗只能放在大本营** —— 大本营 = `board::is_base`（蓝(0,1)(0,3) / 红(11,1)(11,3)）。
- 实现入口：`rules::validate_layout(st) -> Option<&'static str>`（返回首个违规的原版文案，
  合法返回 `None`）；文案常量取自 `strings.rs`（`LEI_ERROR` / `QI_ERROR`，原版布阵校验用）。
- 说明：原版有布阵编辑 + 校验流程（`strings.rs` 存有 `LEI_ERROR`/`QI_ERROR`/`LAY_ERROR`），
  Rust 侧暂无 SETUP 编辑 API，故该函数当前用于**钉死固定布局合法**（回归判据）
  并为将来补布阵编辑预留唯一真值校验入口。

### 5.2 困毙 vs 可翻 集合分层（原版设计）
- ★ ROUND_20 P2 修正（消除 softlock）：暗棋 MODE_FLIP 下**所有背面子（含军旗/地雷）均可翻**
  ——依据 ruleflip 原文「两个玩家轮流翻棋…」，暗棋开局全背面不知哪个是军旗，
  必须都能翻。旧版"军旗不可翻"从明棋误继承，与困毙扫描（军旗算可翻）矛盾 → 仅剩暗军旗时
  `can_flip=false` + 不判困毙 + AI 无着 = softlock（子代理 Probe C 实证），已删除该限制。
- ★ ROUND_34 追加：可翻集合额外受**归属门**约束——只翻**己方**暗子（`c.side == st.turn`），
  对方暗子不可触碰（翻它 = 信息泄露）。困毙扫描的"可翻集合"用同一口径（§5.2 集合 = can_flip 集合）。
- `can_flip`：暗棋下军旗/地雷**均可翻**（只排已翻开/空格）
- 困毙"可翻"扫描 = can_flip 集合（所有未翻己方/0xFF 子）——ROUND_21 P1：删旧 `cn != RANK_MINE`，
  使仅剩暗地雷时不再误判困毙（曾 can_flip=true 却判困毙→提前终局，Probe B2/B3 实证）。
  翻开后成明雷需工兵挖（ruleflip「地雷只有工兵能吃」），但"翻"动作本身始终允许。

---

## 6. 悔棋（undo）

- 悔棋粒度 = 整盘快照（走子/翻棋前整体拷贝 `jq_state`）
- 悔棋恢复：`*st = *snap` 全字段覆盖 + 清困毙缓存强制重算
- 悔棋**不重算**延迟到下次判定（`stalemate_after` 时刷新）
- 无走子级部分回滚（对齐原版 undo 栈设计）

---

## 7. 复盘（replay）

- 复盘 = 明棋范式：重建时强制全 `revealed=1`，从开局快照逐步重放走子
- 翻棋步重放：明棋范式重放前全翻开（revealed=1），翻棋步 `jq_flip` 因**目标已翻**而失败 → 回放重建**失败/中止**（`jq_replay_rewind_to` 返回 -1，快照回滚）。**暗棋翻棋序列不可忠实回放 = 设计边界**（C replay.c:72-110 实证：replay 仅对明棋走子序列有效）
- 复盘**不携带** BT 会话态（本规格已砍蓝牙）
- 复盘容量 N_REPLAY，满则静默截断

---

## 8. 存档（save）

- 全量快照：序列化整 `jq_state`（60 格 + turn + stage + winner + 计数 + mode + mines_cleared + stale 缓存）
- 读后校验（**分层语义**，对齐 C save.c:88-169）：
  - **头/枚举域校验失败 = 拒读（不覆写调用方状态）**：magic/sizeof 不符、`turn∈{0,1}`/`stage∈{0,1,2}`/`winner∈{-1,0,1,2}`/`mode∈{0,1}` 任一越域 → 直接返 0，`st` 不变
  - **cells 逐格 = 读入后就地净化**（非拒读）：`side∈{0,1,0xFF}`、`rank∈[0,24]`、`revealed∈{0,1}`，越域格强制归零（rank=0, side=0xFF, revealed=0, flags=0）
  - **计数负值 = 就地钳 0**：`pieces_left`/`mines_cleared` 负值钳 0（不拒读）
  - 即：枚举域"硬拒"，cells/计数"软净化"——二者策略不同（C 实证：域校验在 `*st=tmp_state` 前，cells/计数净化在覆写后）
- **失败/降级矩阵**（对齐 C save.c:126-168）：
  | 失败点 | 行为 | 调用方状态 |
  |---|---|---|
  | magic/sizeof 不符 | 拒读返 0 | 不变 |
  | 枚举域越界（turn/stage/winner/mode） | 拒读返 0 | 不变 |
  | cells 越域格 | 读入后就地归零 | 覆写（净化态） |
  | 计数负值 | 就地钳 0 | 覆写（钳制态） |
  | stale 缓存字段 | 原样保留（文件值） | 覆写（须调用方按需失效） |
  | undo 栈 / replay 序列 | 不持久化（仅棋盘态恢复） | 不重建（调用方负责） |
- 恢复后 undo 栈/replay 不重建（仅棋盘态恢复）

---

## 9. AI（人机对战，红方回合自动走子）

### 9.1 决策模型：单步贪心
红方回合时，遍历所有合法 `(from, to)`，对每个候选按 `ai_score` 取最高分者。
无合法着法 → 困局兜底（不推进，等待对方/判困毙）。

### 9.2 评分表（`ai_score(src_rank_raw, dst_rank_raw, dst_revealed) -> i32`）

> ★ ROUND_34 更新（2026-11-28）：旧表（+1000/+900/+800/+700/2/1/-1/-2）是 2026-11-26
>   **改材料感知前的旧实现**，且旧注释写"对齐 C rules.c ai_score:1243"——按 AGENTS.md，
>   C 树不是合法正向依据，已删除该表述。下表是**当前实现**，依据口径见文末"设计参数"说明。

入参为**裸 rank**（红方已翻开存 rank+0xc，内部 rank_norm 还原；>24 脏值拒）。
```
+5000  扛旗（dr=军旗12）—— 但军旗材料值已降为 200（见下）；扛旗=终局由 terminal() 的 MATE 表达
 +250  工兵挖雷（src=工兵9, dst=雷11）—— cfg2=1（吃雷开关）才有；暗棋挖雷是胜棋通道
  +30  炸弹撞雷（炸弹与雷同归 = 亏）
 +100+mv-(ma*4)/10  大压小吃子（mv=目标材料, ma=攻击子材料；材料感知，优先廉价吃高价值）
   +1  同级互杀（双清，亏）
  -40  炸弹打弱子（目标材料 < 炸弹材料*0.6 → 浪费）
 -300  送死（攻击方更弱 / 普通子撞雷）
    2  空移 / 暗棋未翻暗子目标（不透视，恒 2）
 None  脏输入（rank<0 / src>24 / dst>24 / 空源 / 源为旗或雷）
```
**材料表**（ai.rs::material，★ 设计参数，无原版出处；**相对序**有原文依据「司令>军长>…>排长>工兵」）：
```
司令300 军长260 师长220 旅长190 团长160 营长130 连长100 排长70 工兵60
炸弹240 地雷120 军旗200
```
- ★ ROUND_34 纠正：旧工兵 85 > 排长 70 与原文位阶倒置 → 改 60；
  判据是"材料序须与原文位阶严格同序"（不写死数值）。
- ★ ROUND_34 纠正：旧军旗 5000 单点支配全盘评估 → 改 200；终局性由 terminal() 表达。
- 落地安全 `exchange_adjust`：真实吃子被反吃时按**实际净材料损失**罚（不再用恒 -400
  的倒置判据，见 EXPERIENCE_LOG ROUND_34 §C）。

**依据口径（诚实边界）**：材料绝对值、挖雷/炸弹/送死等具体分值、位置项常量均为
**设计参数（无原版出处）**；只有**相对序**（吃子等级）与**规则后果**（扛旗=胜、挖3雷、
70/1000步和棋、行营/大本营安全岛）有原版规则文本依据。不得把设计参数伪称"原版依据"。

### 9.4 死亡明细日志（★ ROUND_42 用户"棋子无故消失，有没有日志记录每个子怎么死的"）

- **规则层 `rules::death_detail(before, st, from, to, ev)`**：吃子/同归/扛旗/挖雷返回
  死亡明细（攻方/受害 rank·side·格位 + 事件 + victim 是否真消失 GONE/SURVIVED）；
  空移/翻棋返回 None（无死亡）。纯函数、非 android 可单测。
- **设备层接线**（`jni.rs::record_death_log`，玩家步 + AI 步 `try_move` Ok 后）：
  - logcat 完整行 `DEATH attacker=... rank.. cell.. victim=... ev=.. victim=GONE/SURVIVED`
  - `setprop jq.death` 摘要（92 字节限制，只放 `from->to ev`）
- **异常守恒看门狗** `inv_check`（over3/relabel/vanish）继续兜底：任何规则引擎之外的
  棋子增删（"无故消失"）都会报 `INV ★` 到 logcat + `jq.inv_fail`，与常规 DEATH 日志互补。

## 9.3 AI 选着策略
- **候选生成**：遍历 AI 方（turn=RED）已翻子（side==me 且 revealed），跳过旗/雷源；
  对每个合法目标（`can_move`）算 ai_score；★ ROUND_41 未翻暗子零业务不作目标（can_move 恒 false），
  ai_score 对暗目标恒返 2 为不透视兜底契约（保留）。★ ROUND_40：暗棋**任意暗子可翻**（贴 ruleflip 原文）。
- **难度分流**（★ ROUND_34 更新 + ★ ROUND_45 修订）：
  - level==1（新手区）：贪心；**安全吃子优先**（真实吃子且不被反吃=exchange 未罚、
    非同级互杀/非亏，★ ROUND_45b 用户"直线不吃棋子"实锤：旧 bs>=100 阈值致师长吃排长=50
    不达→选行营=直线不吃；安全吃子不算冒险，新手区被动=不冒险非不吃子）；
    无安全吃子时空移候选优先（走远）。受保护吃子（吃会被反吃）新手区仍不冒险（不挂子）。
  - level==2（中级区）：depth 2 搜索；
  - level>=3（高级区/好友区）：depth 4 搜索。
  - ★ 登记（未改）：原版 datah_041 有 **4 档**（新手/中级/高级/好友区），本实现把高级区
    与好友区压成同档 depth4 —— 原版最难档位无独立实现，属设计参数缺口。
- **行营/大本营安全岛奖励**（★ ROUND_45 用户"有行营不占"实锤）：目标格=行营/大本营
  （原文「行营是个安全岛」「行营、大本营是个安全岛」）→ 贪心路径与 negamax 评估都加
  CAMP_BONUS（60，<最低净吃70，>前进/位置）。诊断实测：弱子被强子威胁时所有难度逃入
  行营；无威胁时高难度进攻合理。旧版贪心路径无行营奖励→level1 永不进行营（缺陷）。
- **炸弹是一次性防御武器**（★ ROUND_45g 用户"炸弹有营不进，让别人碰"实锤）：炸弹碰即同归，
  **价值=保存（安全），不是机动**——旧版炸弹拿 `advance_bonus`（推进）+ `pst_position`
  （铁路机动/近旗）像普通子 → 炸弹被鼓励走上铁路（暴露）而非进行营（安全岛），诊断实锤：
  level3 炸弹进营 root=-36 < 暴露 -28（8 分差全来自 advance+pst 机动）。修：炸弹
  advance/pst 一律 0（只算材料 + 安全岛奖励 - 暴露罚）。**平衡点**：CAMP_BONUS_BOMB=50
  （恰 < 杀司令净得，炸弹仍会离开安全岛斩首司令）+ BOMB_EXPOSE_PENALTY=200（暴露罚）。
  判据：炸弹被威胁→进行营；司令暴露→杀司令（两探针 PASS）。
- **★ 炸弹不参与接敌（ROUND_49 用户"炸弹应主要进营等敌来撞"实锤）**：`hunt_targets` 旧把炸弹
  当 pursuit 目标/目标方 → 炸弹被"接敌压力"朝敌子靠拢（该游走/追敌），与"进营待机"矛盾。
  修：炸弹（双方）**不是接敌目标**（碰即同归=一次性防御武器，不该被鼓励离开安全岛追敌）。
- **★ 军旗不进"接敌目标"（ROUND_49 实锤非工兵扛不了旗）**：`hunting_pressure` 旧把**敌方军旗**
  加进 `theirs` → 所有子（含非工兵）被拉着去旗边打转（实测 seed201：非工兵距旗 1-2 格来回 80+
  步，但非工兵**不能扛旗**——工兵专属胜法）。修：军旗**不是接敌目标**，工兵→旗驱动由
  `flag_threat_of`（工兵专属）承担；我方军旗仍作防御目标（敌子离我旗越远越好）。
- **★ 暗棋胜机（ROUND_49 用户"AI 智商还是很低、没法陪人玩"实锤）**：ruleflip 唯一胜法 =
  「工兵挖3雷 + 工兵扛旗」。旧评估：①工兵材料只 60 → AI 把唯一能赢的子当消耗品送死；
  ②挖满 3 雷后无"扛旗威胁"项 → AI 从不执行胜法（实测 6 局 0 胜、扛旗 0、工兵送死 8）。
  修（mode==FLIP && cfg4）：`WORKER_K=70` 每存活工兵 = 胜机价值（工兵≠材料60，是唯一胜法载体）；
  `flag_win_threat` 挖满 3 雷后工兵离敌旗越近胜机越高。**陡峭格位**（非旧线性摊平）：
  `FLAG_THREAT_DIST1=1500`（距旗1格≈必杀）/`DIST2=600`/`DIST3=250`，≥4 格递减到轻引——
  AI **只在工兵接近敌旗时全力投入**，不因远引牺牲防御/炸弹进营。
- **★ 工兵→旗用 BFS 路径距离（ROUND_49 取代曼哈顿）**：曼哈顿距离在"工兵被己方子卡住"时是
  局部极小（seed201 实测：工兵距旗 8 格但被己方司令/师长卡住，所有方向都增加曼哈顿距离 →
  原地打转 38 步）。`worker_bfs_dist` 从旗向外 BFS（公路一步+行营斜线），己方非工兵阻挡、
  空格/敌子可过，返回最近工兵的**真实路径格数**；被彻底堵死 → 胜机 0（AI 不再幻想扛旗）。
  判据：`worker_bfs_dist_detects_blocker`（开放场 BFS=曼哈顿；堵死绕行增大；全围死不可达）。
- **★ 修复 enemy_flag_pos 取错边（ROUND_49 真 bug）**：`enemy_flag_pos(X)` 返回 "side != X 的旗"
  （X 的敌旗）。旧 `dig_pressure`/`flag_threat_of` 以 `opp` 调用 → 返回**我方自己的旗**
  （工兵朝自家旗挖/扛），实测工兵距"旗"1 格却不扛。修：`enemy_flag_pos(me)` 返回敌旗。
- **根着占营奖（★ ROUND_45h 用户"有行营不先占还不是SB"实锤）**：多子+空行营相邻时
  搜索仍高估"推进"（攻击性）> 占营（防御性）——诊断实测 level3 排长推进 346 >
  师长占营 340（差仅 6），CAMP_BONUS 在叶层瞬态（单子被迫离营无 pass）失效。修：
  根节点（inner_search）给**非吃子/非炸弹/非决胜着**的占营/占大本营着法加
  ROOT_CAMP_BONUS（7，<最低净吃70；原文未定义，设计参数）。**全局门控**：仅当
  `position_has_safe_capture` 为假（**无**任意我子能**安全**强吃相邻敌子——大压小/同级
  且吃后不被回吃）才发奖——有安全强吃机会时搜索基础分已含该吃子收益，再发占营奖=
  重复计分（诊断实锤：军长 30→36 占营 base=190 与直接吃 30→35 相同，+奖使其反超
  吃子→有子不吃；深搜：司令 10→15 安全吃工兵被师长占营反超）。判据：多子+空营相邻
  应占营非推进（probe_occupies_camp_when_idle 4 档 PASS）。
- **暗棋翻棋优先**（★ ROUND_45 用户"暗棋全在一起"实锤）：暗棋开局未翻子>已翻子
  （信息不足）→ 优先翻棋而非乱走已翻子。★ ROUND_47 更新：翻牌**已从 negamax 树中拆出**
  （机会节点，见下条），level>=2 由根层单独评分选翻牌着法；level1 贪心路径补翻棋优先。
- **★ 翻牌 = 机会节点（ROUND_47 用户"AI 智商还是很低级"实锤修复）**：暗棋翻牌占 AI 动作
  大半，其决策质量决定 AI 观感。两条耦合根因（诊断实锤，1820 次翻牌大样本）：
  - **D1 peek**：旧实现把翻牌当**确定节点**（搜索内 `rules::flip` 揭示真 rank/归属），
    `evaluate` 按 side 记正负 → "揭示自家子 = +材料" 的**假信号**主导翻牌决策
    → AI 首翻 **97.5% 翻出自家强子**（司令/军长/师长，随机基线仅 8.0%）= **主动把最强子
    送给对手**。修：翻牌**不进搜索树**，根层用**盲翻**（`apply_flip_blind`：翻完恢复暗态，
    评估跳过该格 → 看不到真子）+ **翻牌启发式**单独评分。
  - **D2 候选被限死**：旧 `gen_moves` 翻牌段沿用旧半区布局的 `side != me → 跳过` 过滤
    → **AI 只能翻自己半边的格** → ①敌方弱子 0% ②**AI 永远找不到敌方雷/旗** →
    **暗棋唯一扛旗胜法对 AI 结构性不可达**。修：`gen_flips` 去掉 side 过滤
    （与 `rules::can_flip` / UI ① 分支一致 → 任何暗子均可为候选）。
  - **翻牌启发式 `flip_info_bonus`**（位置 + 火力覆盖差，**不看隐藏子真值**）：依据 =
    ROUND_45e 起暗棋布局**全盘随机**（旗/雷亦散落任意非行营格）→ **所有暗格先验等概率**
    → 翻某一格的**期望材料收益恒等**（翻前按先验、翻后按真值，期望不变）→ 翻牌价值
    **不可能来自"内容"**，只能来自**位置与战术上下文**：唯一有区分度者 = 邻接火力
    （邻接己方能吃子 → 翻出敌方弱子即可吃 +子；邻接敌方能吃子 → 翻出己子即被吃 −子）。
    故 `flip_info_bonus = 位置基础分 + 30 ×（己方火力覆盖 − 敌方火力覆盖）`（各封顶 2）。
  - **修后实测（1820 次 AI 翻牌）**：自家强子 **97.5% → 8.0%**（=随机基线，内容维度
    完全无偏）；敌方弱子 **0% → 42.1%**（5× 基线，战术维度有效）；AI **70% 的对局能翻出
    敌方军旗**（此前结构上不可能）。
  - **诚实边界**：①盲翻下该子在搜索内仍视为"未揭示"（对手不能立刻吃它）→ 搜索对"翻出后
    可被吃"的时序**偏乐观**；②真翻若让对手困毙（罕见胜着），搜索看不到；③递归层
    **不展开对手翻牌**（对手翻牌近似中性事件）；④根层翻牌分共享同一次盲翻 negamax
    （所有候选棋盘等价 → 只算一次，避免根层多 50 次搜索撞真机 400ms 时间阀）。
- **搜索层**：默认路径（level>=2）走 negamax（置换表/迭代加深/节点预算32768/Q_DEPTH2/
  时间阀400ms）→ `evaluate()`（材料+推进+行营/大本营安全+铁路机动+近旗+挖雷进度[仅暗棋]
  +可动子数差+破和加权）。这些常量均为**设计参数**，见 ai.rs 注释与 §9.2 依据口径。
- **★ ROUND_48（用户"AI 能力还是不行"实锤：高级输新手 / 87.5% 和棋 / 空移 / 白送子）修复**：
  - **哈希修复**：旧 `hash_state` 只混 cells+turn，漏 mode/cfg/stage/winner/ai_side/
    mines_cleared/moves_since_eat/total_moves/enter_base → **不同局面系统性同哈希** → TT 串局面
    → 深搜比浅搜更差（根节点打点实锤：TT 开"空移 910"压过"吃子 872"，TT 关"吃子 872"压过
    "空移 674"）。修：哈希补齐全部状态字段。
  - **接敌项 hunting_pressure**：ROUND_45e 全盘随机布局**废止**了旧"敌旗行距离"项前提
    （敌旗不再固定行）→ AI 子原地打转。删旧 pst 敌旗行项，加 `hunting_pressure`
    （朝最近**已知**敌子/敌旗靠拢，HUNT_K=6）。修后 60 局 lvl3 vs lvl1 = **5胜3负 → 14胜0负**。
  - **保留**：dig_pressure（工兵挖雷通路，DIG_K=6）、root_draw_bonus 调幅（3,60→5,160）、
    army-build 翻牌激励（ARMY_BUILD_K=15/TARGET=5）。
  - **已回退**（使棋力退步，全删）：FLIP_REVEAL_VALUE=14（flat 翻牌奖）、FLAG_RUSH_K=10
    （扛旗冲刺）、CONVERT_FLIP_K=85（杀光转换期翻牌）。
  - **★ 白送子根因 = quiescence fail-hard 界限 bug**：旧 `if stand>=beta { return beta; }`
    在**窄窗**下把"静态值已超窗"的局面返回成 `beta`（界限），父节点取负后**当成精确值**
    → 根节点高估"小棋子撞大棋子"（复现：排长 28->27 撞营长，窄窗返回 +1108 界限、真值 +638；
    叶层评估正确 638 < 吃营长 1098，但搜索选白送步）。修：**fail-soft**（`return stand`，
    tighter bound）+ 根节点失败高（`base > alpha`）→ **全窗口重搜取精确值**（标准 PVS）。
    实锤：白送 9.19% → **3.03%**（其中约半数 12 步内吃回强子=战术牺牲，真白送 ~1.5%）。
  - **和棋率主因 = 规则结构，非 AI 弱**：随机 playout 对照实测 **92% 和棋**（当前 AI ~77% 还更好）。
    暗棋唯一胜法 = 工兵挖3雷+扛旗（ruleflip 原文），在 70 步无吃子判和窗口内极难完成；
    "杀光"实际靠困毙实现（敌方有未翻暗子即可翻，永不困毙）→ 结构性和棋。
  - **修后实测**：lvl3 vs lvl1 60局 = **14胜0负52和**（不再输新手）；lvl3 vs lvl3 40局 =
    蓝1红4和35；和棋 87% → **77%**（随机基线 92%，AI 已优于随机找胜）。

- **无走子 → 翻棋回退**：遍历**未翻暗子**（★ ROUND_40：任意可翻；★ ROUND_47：**不再按
  side 过滤** → 敌方暗格同样是候选，见上条 D2）——翻**翻牌启发式分最高**格
  （★ ROUND_45f 用户"翻棋的意义是什么"实锤：旧翻 can_flip **第一个格**=翻 cell1=(row0,col1)
  棋盘角落=翻棋无意义感根源；全盘随机（用户裁决）翻哪格概率一样但**位置价值不同**：中心/
  进攻线高、边缘低——中心格翻出后可控制/进攻）。**所有暗子含军旗/地雷均可翻**
  （ROUND_20/21 修正，ruleflip「轮流翻棋定色」），过 `can_flip` 者取 `flip_info_bonus` 最大
  （from==to, is_flip=1）；★ ROUND_47：level>=2 由根层以**盲翻 negamax + 翻牌启发式**
  评分选着（level1 贪心路径同口径用 `flip_info_bonus`）。
- **兜底**：无候选返回 -1（困局，等待对方/判困毙）。
- **入参假设**：src_rank 为 AI 方棋子裸 rank（红方 +0xc 编码），dst_revealed 为目标揭示位。

### 9.4 AI 介入门控
- 仅 `vs_ai==1`（人机模式）且 `turn==RED` 且 `stage==PLAY` 时介入（§9.3 策略在此门控内执行）
- 两人热座 / 非 PLAY 阶段 AI 不介入
- AI 走子与玩家走子同走 `try_move` 通道（同一套规则引擎）

---

## 10. UI 状态机（人机对战相关屏态）

| 屏态 | 迁移 | 关键不变量 |
|---|---|---|
| UI_MENU | 点"人机对战"→UI_DIFFICULTY；"两人对局"→UI_NEWGAME；空白→**不消费（return false，防穿透）** | 菜单空白不得 fall-through 到尾部游戏态机 |
| UI_DIFFICULTY | 选难度(8 按钮=level×mode)→`vs_ai=1`+restart+UI_GAME | 选完即开局 |
| UI_NEWGAME | 玩法切换即时改全局 mode；**取消/面板外恢复切换前 mode**（会话快照） | 防全局 mode 残留污染后续开局 |
| UI_GAME | 触摸走子/翻棋；左上角重开须 `stage==PLAY && UI_GAME` 双守卫 | 防误重开 |
| UI_GAMESET | 4 开关切换→确定保存/取消+面板外恢复（ui_rules_load） | 面板外=取消语义对称 |
| UI_SETTINGS | 音效开关切换→确定保存/取消+面板外恢复（含 g_sound_on 双轨回滚） | 防音效态悬挂 |
| 终局 OVER | "再来一局"按钮（stage==OVER 区）→restart | 对局闭环 |

### 10.1 面板外 = 取消语义（通病根治）
所有设置类弹窗（游戏设置/音效/亮度/图像/规则）**点面板外** = 取消，须回滚未保存变更，
与"取消"按钮对称。历史缺陷：部分弹窗面板外仅切屏不回滚。

### 10.2 输入事件→屏态迁移条件表（可判，对齐 C jni_bridge OnTouch/OnEvent）
| 屏态 | 输入事件 | 命中判定 | 迁移 + 副作用 | 未命中/面板外 |
|---|---|---|---|---|
| UI_MENU | 触摸 (x,y) | 人机按钮 rect ∋ (x,y) | →UI_DIFFICULTY，vs_ai=1 | 空白**return false 不消费**（防穿透到游戏态机） |
| UI_MENU | 触摸 (x,y) | 两人按钮 rect ∋ (x,y) | →UI_NEWGAME，vs_ai=0 | 同上 |
| UI_DIFFICULTY | 触摸 (x,y) | 8 按钮（level 1-4 × mode 布局/翻棋）解析 (lv,md) | vs_ai=1 + restart(mode=md,level=lv) + →UI_GAME | 面板外 → 回 UI_MENU |
| UI_NEWGAME | 触摸 | 确定按钮 | 按当前 mode 开局 + →UI_GAME | 取消/面板外 → 恢复 mode_snap + →UI_MENU |
| UI_GAME | 触摸棋盘 | cell 命中（走子/翻棋） | 走 try_move/flip（§3-§5） | 左上角 ☰ → UI_INGAME_MENU |
| UI_GAME | 触摸 | 左上角重开按钮 | **须 stage==PLAY && screen==UI_GAME 双守卫** → restart | 守卫不满足 → no-op |
| UI_GAMESET | 触摸 | 4 开关各循环翻转 | 改 st.cfg[i]（未保存） | 确定 → 保存 + →UI_GAME；取消/面板外 → 恢复 cfg_snap + →原屏 |
| UI_SETTINGS | 触摸 | 音效开关 | 改 g_sound_on（未保存） | 确定 → 持久化 + →原屏；取消/面板外 → 回滚 sound_snap |
| UI_OVER(终局) | 触摸 | "再来一局"（stage==OVER 区） | restart + →UI_GAME | 无 |

**可判性**：每行给定（屏态, 输入事件, 坐标）→ 期望（新屏态 + 副作用 + 返回值），
可写测试用例锚定。

### 10.3 棋子渲染守恒（★ ROUND_45c 用户"棋子无故消失"根因钉死）
- **条款**：除 Menu 外**所有屏态都渲染棋子**（`show_pieces = !Menu`）。旧版只在对局/复盘屏
  画棋子，打开任何弹窗（游戏设置/声音设置/难度/新局/退出确认/统计）时棋子全部不画——
  棋盘线还在、棋子凭空消失，正是用户"棋子无故消失"观感根因。弹窗是覆盖在**实时棋盘之上**
  的对话框，背景棋子必须保留。
- **守恒**：渲染帧每格有子 ⟺ 逻辑层该格非空（非空格必有棋子像素，空格无棋子像素）。
- **判据**：`asset::ui_fx_tests::ui_fx_all_feedback` ⑥ 段（Game 屏 A有子 vs B清空格 → 该格像素
  差分；空格阴性对照无差分；弹窗屏 Settings 两帧同弹窗差分只剩棋子 = 弹窗打开时棋子仍被画；
  弹窗屏选中高亮保留）。负向实测：`show_pieces=false` → 判据 FAIL（抓得住回归）。

---

## 11. 事件契约（音效/统计）

**7 种事件码（0-6），对应 6 个不同事件名字符串**（挖雷与空移同名 `Junqi.Move`）：

| 码 | 枚举 | 事件名级（音效匹配） | 说明 |
|---|---|---|---|
| 0 | EV_MOVE | Junqi.Move | 空移 |
| 1 | EV_EAT | Junqi.Eat | 普通吃子/同级互毁 |
| 2 | EV_BOMB | Junqi.Bomb | 炸弹同归（含炸弹撞旗） |
| 3 | EV_FLAG | Junqi.Flag | 扛旗（cfg3 开终局） |
| 4 | EV_DEAD | Junqi.Dead | 被吃/送死 |
| 5 | EV_MINE | **Junqi.Move**（与码 0 同名） | 工兵挖雷 |
| 6 | EV_FLIP | Junqi.Flip | 翻棋 |

- 事件**码**分流统计（7 码独立计数，EV_MINE 与 EV_MOVE 虽同名但计数按码 0/5 分桶）
- 事件**名**分流音效（按名匹配 14 WAV；Junqi.Move 同时驱动码 0/码 5 两种音效时机）
- 分发成功 ≠ 业务实现（部分事件为分发桩，无状态变更）

---

## 12. 诚实边界（禁自欺）
- 行为级对齐，非汇编级等价
- 桌面测试 PASS ≠ 真机出屏达成（设备 PENDING）
- 暗棋翻棋复盘不可忠实回放（明棋范式边界）
- 存档恢复 ≠ 可续联机（已砍蓝牙，纯本地）

---

## 13. 追溯矩阵（规格条目 ↔ 测试用例）

> ★ ROUND_13 D3-N1 修正：旧锚点（如 `rules::test_move_legal_*`）是"期望测试名"，在源码里
> 12 个全部 0 命中（规格↔测试映射自证假绿）。现改为 `src_rs_rust/src/<mod>.rs` 的**真实测试函数名**
> （`#[cfg(test)] mod` 下，cargo test 实跑），可用 `grep -rn '<fn>' src/` 复核。

| 规格条目 | Rust 测试锚点（真实函数名） |
|---|---|
| §0 数据模型 | `state::rank_of_red_encoded` / `save::rank_domain_is_side_aware` |
| §1.1 棋子等级 | `ai::material_order_follows_original_rank_order`（材料序须与原文位阶严格同序） |
| §2 规则开关 | `rules::flip_0xff_fix_side` / `ai::pst_mine_progress_drives_evaluation`（开关+模式影响评分口径） |
| §3 走子合法性 | `rules::move_legal_adjacent` / `move_legal_turn_gate`（相邻/回合门） |
| §4 大本营冻结口径 | `rules::base_entered_freezes_initial_piece_moves`（开局摆入可动/移动进入才冻结/悔棋同步） |
| §4 结算 | `rules::settle_eat` / `settle_tie` / `settle_bomb` / `bomb_cannot_destroy_flag` / `bomb_vs_hidden_flag_keeps_flag` / `settle_mine_dead_mse_unchanged` / `settle_normal_dead_mse_zero` |
| §4.1 终局优先级 | `rules::flag_capture_win` / `draw_no_normal` / `stalemate_no_moves` / `stalemate_beats_draw_when_both_hit`（吃旗即时>双困毙和>单方困毙>70/1000步和） |
| §4.2 计步真值表 | `rules::settle_*`（各分支 mse/total/turn/收口 真值，同上 §4） |
| §4.3 回合流转 | `rules::move_legal_turn_gate`（回合门 = turn 切分派） |
| §5 翻棋（暗棋） | `rules::flip_0xff_fix_side` / `flip_flag_allowed_in_dark`（暗棋翻子语义：★ ROUND_40 任意暗子可翻、按暗藏色定归属） |
| §5.1 明暗棋差异 | `ai::pst_mine_progress_drives_evaluation`（挖雷项仅暗棋）/ `rules::flip_flag_allowed_in_dark` |
| §5.2 可翻分层 | `rules::flip_0xff_fix_side` / `flip_flag_allowed_in_dark` / `touch_select_dark_chess_first_flip` |
| §5.3 开局初始化 | `gametest::flip_layout_all_unknown` / `ui::difficulty_flip_inits_dark_board` / `state::random_flip_layout_reproducible` / `state::random_flip_layout_differs_across_seeds` / `state::random_flip_layout_legal` / `state::dark_flip_first_reveals_preassigned_color` / `state::dark_can_flip_any_unrevealed`（明棋全揭示/红+0xc；★ ROUND_45e 暗棋随机布局：同种子可复现/异种子不同/50 子构成/行营空/翻出预分配色/任意未翻可翻） |
| §5.4 布局限制 | `rules::layout_restrictions_follow_original_text`（炸弹/地雷/军旗三条） |
| §6 悔棋 | `state::undo_roundtrip` / `save::undo_replay_cursor_sync` |
| §7 复盘 | `save::replay_rewind_mingqi` / `dark_game_replay_with_flip_step` / `real_move_sequence_record_rewind` |
| §8 存档 | `save::sjg_domain_check` / `sjg_cells_domain` / `sjg_count_clamp` / `full_state_roundtrip` / `corrupt_save_rejected_or_purified` |
| §9.1 决策模型 | `ai::pick_greedy_eat`（贪心选着） |
| §9.2 AI 评分 | `ai::score_table` / `score_dirty_input`（材料感知表，见 §9.2；原文依据只覆盖相对序/规则后果） |
| §9.2 材料序判据 | `ai::material_order_follows_original_rank_order`（原文位阶严格同序，不写死数值） |
| §9.2 军旗不支配 | `ai::flag_material_does_not_dominate_total`（旗材料 < 其余兵种之和） |
| §9.2 挖雷项口径 | `ai::pst_mine_progress_drives_evaluation`（暗棋抬分/布局不抬分） |
| §9.3 AI 选着 | `ai::pick_greedy_eat` / `ai_enabled_gate`（贪心/难度/翻棋回退） |
| §9.3 AI 智力改进 | `probe_weak_piece_flees_to_camp_under_threat` / `probe_level1_eats_clear_safe_capture` / `probe_dark_level1_prefers_flip` / `probe_level1_line_capture` / `probe_level1_declines_protected_capture` / `probe_ai_flip_prefers_center_not_edge` / `probe_bomb_enters_camp_when_threatened` / `probe_bomb_kills_commander_when_exposed` / `probe_occupies_camp_when_idle`（★ ROUND_45/45b：行营安全岛/level1净吃/暗棋翻棋/直线吃子/不吃挂子；★ ROUND_45f：AI 翻棋位置价值优先——非机械翻边缘格；★ ROUND_45g：炸弹安全第一+仍斩首司令——非机动奖励；★ ROUND_45h：多子+空营相邻应占营非推进——根着占营奖+安全吃子全局门控） |
| §9.3 4 档难度 | `ai::level4_budget_exceeds_level3`（原版 4 档：好友区预算 > 高级区） |
| §9.4 AI 介入门控 | `ai::ai_enabled_gate`（仅 AI 方+PLAY+vs_ai 介入） |
| §10.1 面板外取消 | `ui::outside_panel_detect` / `newgame_outside_rollback` / `gameset_outside_rollback` |
| §10.2 输入事件迁移 | `ui::menu_to_difficulty` / `difficulty_start_game` / `newgame_outside_rollback` / `gameset_outside_rollback` |
| §10.3 棋子渲染守恒 | `asset::ui_fx_tests::ui_fx_all_feedback`（⑥ 段：非空格必渲染/空格不渲染 + 弹窗屏棋子/选中保留，负向实测 show_pieces=false → FAIL；★ ROUND_45c 弹窗屏棋子消失根因 + 举一反三同类 B：选中高亮弹窗屏保留） |
| §11 事件 | `evt::counter_by_code` / `ev_name_mapping` / `ev_code_values` / `names_73_count_and_key`（7 码 6 名） |
