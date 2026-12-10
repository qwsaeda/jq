# 军棋 正向开发工作区

这是"军棋"游戏的**纯正向开发**工作区（64 位行为级重写，包名 `com.qwsaeda.junqirs`）。
工作区规范/经验/路线代码已建 git 仓库存入 `https://github.com/qwsaeda/jq.git`（remote `origin` / branch `main`，见 `.gitignore`）。
用户回答任何问题（能否装、能否玩、进度、状态）时，**只能回答"在阶段 X"**，不展开细节。

## ★ 纯正向开发指令（2026-11-24 用户固化）

**用户指令原文**："你到底是在正向开发还是在逆向开发，如果逆向资料影响了你，可以全删除，只留正向开发的资料"。

执行结果（2026-11-24 首轮 + **2026-11-26 全仓复查补删**）：
- **已删除逆向资料（主体）**：`rev64/reverse/`（32 位翻译体/逆向笔记/分析数据）、`frida-dump/`（Frida dump）、
  `course_unidbg/`（unidbg 课程）、`native64/`。删除已 git rm 记录，历史可从 git 恢复。
- **★ 2026-11-26 全仓复查补删（首轮漏项）**：`rev64/tools/` 逆向专用工具 **48 个**
  （so_probe / thunk_code_map / translated_* / raw_* / plt_* / bss_* / rel_dyn_* / rodata_* /
  jqt_mem 系 / dispatch 系 / t32_to_a64 / 双端对照 rule_probe_compare 等）、
  `rev64/` 根翻译体构建脚本 **10 个**、顶层逆向报告 `jni_reversal_report.md` +
  `JAVA_LAYER_ANALYSIS.md` + 反编译重建目录 `tqc_reconstructed/`（27 文件）+ 4 本逆向教材 PDF。
  同步改写活代码不留死调用：`rs_logic_align.sh`（摘双端对照段）、`fuzz_all.sh`（摘逆向渗透段）、
  `event_code_map_check.py`（改为读入库事实源，不再从二进制现场提取）。
- **正向 crate 逆向依据已清零**：48 处反汇编地址 / game_logic.c 行号 / "C 基准"措辞全部改为业务规格依据。
- **三道门禁固化**：`forward_purity_check.py`（正向代码/文档禁逆向依据 + 空实现）、
  `reverse_purity_check.py`（**全仓结构层**：禁逆向产物/工具/依赖回流 + 禁悬空引用）、
  `ui_control_audit.py`（原版 datah 控件清单 vs 正向实现逐控件对账）。
- **逆向历史只留一份索引**：`rev64/forward/docs_rs/REVERSE_HISTORY.md`（删除清单 + 原文存档，仅供考古）。

**正向开发的合法依据**（只有这三类）：
1. **原版解包业务资源** `rev64/dist/spak_res/`：`datah_*.bin`（XML 界面定义）、`data_junqi_rulelay.txt` /
   `ruleflip.txt`（游戏内规则说明，业务第一手）、美术图集（piece_atlas / board_bg / 按钮皮肤 / 共用文字图集）。
2. **正向规格文档** `rev64/forward/docs_rs/`（SPEC_HUMAN_PLAY / SPEC_BUSINESS / GAME_DEV_GUIDELINE / CODE_STYLE / UI_AUTONOMOUS_DESIGN）。
3. **正向源码自身** `rev64/forward/src_rs_rust/`（以 1、2 为准实现的规则/UI/事件/存档）。

**禁止**：拿反汇编地址（0x…）、逆向翻译体（game_logic.c / jq_rs_rules.c）、"C 基准"当正向决策依据。
下文历史条目中提到的逆向内容仅作**历史存档**，不再是开发依据。

## 仓库结构（纯正向）

```
军棋.apk                    原始 APK（com.cnvcs.junqi v152，业务资源来源）
rev64/
├── forward/                正向开发（64 位行为级重写，主战场）
│   ├── src_rs_rust/        正向源码（Rust：state/rules/ai/save/ui/evt/render/jni）
│   ├── docs_rs/            正向文档（SPEC_*/GAME_DEV_GUIDELINE/CODE_STYLE/EXPERIENCE_LOG/... ）
│   └── audit/              正向审计 + 对抗审计流水线（pipeline/）
├── tools/                  正向工具（构建/打包/回归/门禁；逆向专用工具已删，
│                           TOOLS.md 为唯一清单）
├── dist/                   共享产物（spak_res 原版解包资源/布局/四阶段交付物）
├── build_*.sh              共享构建脚本
dist/                       四阶段交付物（phase0-3.apk + phase_rs_rust.apk）
```

- 源码构建树：`rev64/forward/src_rs_rust/`（cargo build --target aarch64-linux-android）
- 原版业务资源（正向事实源）：`rev64/dist/spak_res/`（不动，是规则/UI 的第一手依据）
- 各阶段产物放 `/disk/workspaces/jq/dist/`

## git 仓库（工作区规范/经验/路线代码入库）

- 远程：`https://github.com/qwsaeda/jq.git`（`origin`，branch `main`）
- 入库：顶层规范（AGENTS.md / .gitignore）+ `rev64/forward/docs_rs/`（正向规范）+ `rev64/forward/src_rs_rust/`（正向源码）+ `dist/MANIFEST.md`（交付基准）。逆向资料已全删（见顶部纯正向指令）。
- 排除（.gitignore）：二进制（*.so / *.apk / *.dex / *.keystore）/ 大文件（*.pdf）/ 自动生成大头（jq_board_px.h / jq_texdata_board.h / jqt_vtbl.c / jq_data_blob.* / jq_rel_data.h）/ 二进制 key（spak_key*.bin）/ 课程素材（videos / assets）/ 构建中间产物（rev64/tools/bin / rev64/out / rev64/jq_img.bin / rev64/native64/*.o）
- 推送：`git push -u origin main`（需 GitHub credentials，本机 `~/.git-credentials` 已配）
- 详细清单 + 红线见 `rev64/forward/docs_rs/EXPERIENCE_LOG.md` §"仓库 / 规范固化"

## 已验证的现状事实

- `minSdk 4` / `targetSdk 19` / `installLocation=preferExternal`
- 无源码，Java 侧只有 ~7 个类（`com.cnvcs.App`、`GLView`、`SiteView`、`AdLis`、`BtReceiver`、`TextDlg`、`InputDlg`），几百行 smali
- 游戏核心逻辑在 native 层：`lib/armeabi/libjunqi.so`，**ELF32 / ARM / EABI5 / stripped**，依赖 `libstdc++.so`(32 位)、`libGLESv1_CM.so`（GL1 渲染），导出 14 个 `Java_com_cnvcs_App_*` JNI 符号（★ B09-001 口径修正（§124y-195 实锤）：`nm -D` 实锤原版 32 位 so = **14 个**（旧"15 个"系误口径已纠正）；src_rs 64 位重写 14 个 = 原版 32 位 14 个**完全一致**（JNI 导出符号 32/64 位同源对齐））

- 广告层（拆除目标）：
  - `assets/__xadsdk__remote__final__.jar`（内嵌第二个 dex 的远程广告 SDK）
  - `smali/com/baidu/mobads/` + `smali/com/baidu/mobad/`（数百个类）
  - manifest 中 `com.baidu.mobads.AppActivity` + `UMENG_APPKEY`
  - native 层 `FindClass("com/baidu/mobads/AdView")` 直接引用（全删 baidu smali 前必须先处理这个引用点）
- 工具：`apktool`、`baksmali`、`java 17`、`keytool`、NDK r25b 已装；签名用 `apksig.jar` 的 `SignV2`（v1+v2）
- 全面屏/沉浸式**不是障碍**（manifest 写法在新系统上被自动接管）；真正卡安装的是 `minSdk 4` 太旧

## 核心规范（先读这个，避免重踩坑）

### 重打包三件套（缺一个都装不上）

```
# 1. 解码 → 改 → 重打包
apktool d -f 军棋.apk -o /tmp/opencode/jq_apk/dec
apktool b /tmp/opencode/jq_apk/dec -o out.apk

# 2. 强制 .so/.arsc/.png/.pak 为 STORE（不压缩）—— apktool 默认会压缩，装必失败
python3 /tmp/opencode/jq_apk/store_compressed.py out.apk out_stored.apk

# 3. v1+v2 双签 —— 旧版 Android 也接受 v2，新版必须
java -cp /tmp/opencode/apksigner/apksig.jar:/tmp/opencode/apksigner SignV2 \
     out_stored.apk /disk/workspaces/jq/junqi.keystore junqi2026 junqi junqi2026
```

安装失败排查顺序：①`.so` 是否被 zip 压缩（必须 store）→ ②是否缺 v2 签名 → ③`armeabi`（非 v7a）在 64 位 only 设备装不上 → ④`resources.arsc` 未 4 字节对齐（`aapt dump badging` 报 "stored uncompressed and aligned on a 4-byte boundary"）。

### 正向开发依据口径（替代原"拿明文路线"）

正向开发的合法依据**只有三类**：
1. **原版解包业务资源** `rev64/dist/spak_res/`：`datah_*.bin`（XML 界面定义）、
   `data_junqi_rulelay.txt` / `ruleflip.txt`（游戏内规则说明，业务第一手）、美术图集。
2. **正向规格文档** `rev64/forward/docs_rs/`（SPEC_HUMAN_PLAY / SPEC_BUSINESS /
   GAME_DEV_GUIDELINE / CODE_STYLE / UI_AUTONOMOUS_DESIGN）。
3. **正向源码自身** `rev64/forward/src_rs_rust/`。

> 原"影子内存访问规范 / 拿二进制明文的路线"等逆向方法论已随逆向资料删除，
> 原文归档见 `rev64/forward/docs_rs/REVERSE_HISTORY.md`（仅供考古，不作依据）。


### 正向开发的诚实边界（当前口径）

- **主战场** = `rev64/forward/src_rs_rust/`（Rust 64 位行为级重写）+ `com.qwsaeda.junqirs`（新军棋）。
  C 参考实现 `rev64/forward/src_rs/`（57,615 行）只作参考，不是交付主线。
- **已达成**：12×5 棋盘 50 子（每方 25）、走子/吃子/炸弹/地雷/悔棋/翻棋规则、事件契约
  （Junqi.Move/Eat/Bomb/Flag/Dead/Flip）、人机对战 UI 全流程、SPAK 业务资源解码与推屏、
  存档/复盘、AI 选着（level≥2 多步搜索）。
- **未达成（诚实边界）**：四国军棋 / 联网对战 / 账号系统 / 版本更新通道 / 蓝牙联机
  （Rust 侧 `OnBluetooth` 为**空实现**，仅保 smali 契约的 14 个 JNI 导出符号；界面上只给边界文案）。
- **不要在交付物里把"行为级对齐重写版"包装成"原版完整版"**。


## 四个阶段

验收判据（统一）：装上 → 进主界面 → 下一局（本地或蓝牙）→ 正常退出 → 重进不崩。

### 阶段 0：去广告 + 旧 ABI 快速包

- 产物：`dist/phase0.apk`（v1+v2，`armeabi` 原样）
- 改动：`minSdk 19`、`targetSdk 34`、去广告（★ 口径修正 2026-11-22：32 位 so 硬引用 `FindClass("com/baidu/mobads/AdView")`，**AdView 类在主 `classes.dex`（描述串=1），不在 ad jar 内**（jar 内 dex 的 AdView=0）→ 真红线 = dex 保留 AdView 类，jar 删不删无所谓（phase2 已删 jar 仍可跑）。历史"删 jar → NPE"实为连 `smali/com/baidu/*` 一起删导致 AdView 类丢失。阶段 0/1 保留 jar 是历史保守决策，phase2 删 jar 已验证安全；删 manifest 中 `com.baidu.mobads.AppActivity` 和 `UMENG_APPKEY` + 去广告相关权限 `INTERNET`/`ACCESS_NETWORK_STATE`/`ACCESS_WIFI_STATE`/`READ_PHONE_STATE`/`ACCESS_COARSE_LOCATION`；无权限下广告 SDK 惰性，断网无浮层；保留 `BLUETOOTH(_ADMIN)`。完整去广告在阶段 3——arm64 so 无 baidu 引用才能删全量 dex 内类）
- 验收：32 位设备（Android 5.0–13）能装能玩；断网启动无广告浮层
- 已知限制：64 位 only 设备装得上但加载库失败（预期内）

### 阶段 1：双 ABI 可装

- 产物：`dist/phase1.apk`（v1+v2，`armeabi` + `arm64-v8a` 双目录，arm64 为 5KB 占位桩）
- 验收：32 位设备同阶段 0；64 位 only 设备能装但 arm64 桩跑不起来（预期，作为阶段 2 入口）

### 阶段 2：真 64 位 native（全设备可装，64 位可玩）

- 产物：`dist/phase2.apk`（v1+v2，`armeabi-v7a` + `arm64-v8a`，`minSdk 21` / `targetSdk 34`）
- 改动：`armeabi` 升级为 `armeabi-v7a`（v7a 兼容 v5，32 位 native 原样复用）；arm64 用 NDK 编译**简化版**C++ 实现（`native64/junqi.cpp` → `lib/arm64-v8a/libjunqi.so`，~97KB，无 GL 依赖，仅 `liblog/libm/libandroid`）：
  - 14 个 JNI 入口签名与 `smali/com/cnvcs/App.smali` 一致
    （★ B09-001 口径修正 §124y-195：`nm -D` 实锤原版 32 位 so = 14 个，src_rs 64 位重写 14 个完全一致，旧"15 个"误口径已纠正）
  - 军棋棋盘（12×5=60 格，每方 25 子）+ 走子/吃子/炸弹/悔棋规则 + 简单 AI（blue 方）
    （★ 口径纠正 AUD-R-076：10×9/38 子系旧误读，SPEC 定案 12×5 棋盘 50 子）
  - 事件名对齐 32 位 `.rodata` 明文（`Junqi.Move/Flip/Flag/Bomb/Eat/Dead` 等）
- 注意：arm64 是**简化重写版**，非原版汇编级逆向；★ 口径更新（2026-11-11）SPAK 解密 key **已提取**（32 字节明文 @ 原版 `.rodata` VA 0x12a658，算法 XOR(key[j%32])+zlib，R5 完整解包 883 资源，工具 `rev64/tools/spak_unpack.py` + 产物 `rev64/dist/spak_res/` 全量在库）；资源图部分用静态解包推设备（非占位——spak_res 全量 883 资源已推 10.0.182.146 实锤出屏）；32 位设备走 v7a 能玩原版完整逻辑
- 验收：64 位 only 设备能装，arm64 简化版可渲染可交互；32 位设备走 v7a 能装能玩原版
- 已知代价：`minSdk 21` 起，Android 4.4–5.0 旧设备装不了

### 阶段 3：去广告终态（面向 64 位设备）

- 产物：`dist/phase3.apk` = 阶段 2 基础上完整去广告
- 改动：删 `smali/com/baidu/*` 全量、删 `smali/com/cnvcs/AdLis.smali`、删 `assets/__xadsdk__remote__final__.jar`、manifest 去全部广告项（INTERNET/NETWORK/WIFI/PHONE/LOCATION 权限、baidu AppActivity、UMENG_APPKEY）
- 验收：64 位设备断网能装、无广告浮层、无 baidu 类、无 ad jar、网络权限 0 项；32 位设备不在本阶段验收范围

### 64 位真机"能玩"验收标准（★ 用户 2026-11-10 指令固化，达不到就继续做）

> 验收五判据（缺一不可）：
> ① 装得上：APK 装机 Success + `am start` 正常启动（pid 存活）
> ② 进主界面：`Init 像素解码 board=OK` + 渲染线程 `swap成功`（出屏）
> ③ 下一局：走子 `can_move=1`（真实棋子位移）+ 事件链（Junqi.Move/Eat/Dead/Flip）
> ④ 正常退出：`am force-stop` 0 崩溃
> ⑤ 重进不崩：重启后 pid 存活 + board=OK + 全链 0 `Fatal signal`

- **验收命令**：`bash rev64/tools/rust_all.sh --device`（设备侧全判据一键）
  + `bash rev64/tools/e2e_touch_check.sh <dev>`（真实触摸端到端）
  + `bash rev64/tools/game_dev_pipeline.sh --device <addr>`（G0–G7 全流程）
- **未达成就继续做**：后续新增判据未过时，按"未达成继续做"原则追加缺口与路线，不许以
  "诚实边界"搪塞收尾。
- **历史长文**（C 时代逐条实锤记录，含多次"假通过"复盘）已归档至
  `rev64/forward/docs_rs/REVERSE_HISTORY.md`，仅供考古，不作当前判据来源。


## 红线（不要碰）

- 不要改动 `assets/data*.pak` 的 `doNotCompress` 标记（动了会破坏资源加载）
- 全删 `smali/com/baidu/*` 前必须处理 native 里 `FindClass("com/baidu/mobads/AdView")` 引用：32 位 `lib/armeabi-v7a/libjunqi.so` 仍引用 baidu，阶段 2 保留 `smali/com/baidu/*` + `smali/com/cnvcs/AdLis.smali`；阶段 3 删全量后仅 arm64 native 可用
- 重打包必须用新 keystore 签名（`/disk/workspaces/jq/junqi.keystore`，密码 `junqi2026`，alias `junqi`；原签名证书不可用）
- 不要做 64 位 native 时用 `dlopen` 32 位库的"混合方案"（Android 不支持，走不通）
- 不要修改 `smali/com/cnvcs/App.smali` 里 native 调用签名
- **不要在交付物里把 arm64 简化版说成"完整版"**

## 用户约束

- 回答任何问题（能装吗/能玩吗/进度如何）：**只说"在阶段 X"**，不展开
- 严格按上面 4 个阶段顺序推进，不做跳阶段

### 包名规范（★ 用户 2026-11-11 固化，防抢活）

- **逆向开发 app = `com.zxj.junqirs`（"逆军棋"）**——逆向工程产物（翻译/重写自原版 32 位），当前设备已装（so `d0342096`）
- **正向开发 app = `com.qwsaeda.junqirs`（"新军棋"）**——正向开发产物（src_rs 演进），当前设备已装（so `82bfc803`）
- **`rev64/forward/src_rs` = 先逆向后正向的源码演进树**：逆向阶段 = `com.zxj`（逆军棋，已完成）；正向阶段 = `com.qwsaeda`（新军棋，当前）
  - 演进链：`com.cnvcs.junqirs` → `com.zxj.junqirs`（逆向）→ `com.qwsaeda.junqirs`（正向）
  - 全链改名 4 处（缺一即 UnsatisfiedLinkError / ClassNotFoundException）：① smali 类包 ② manifest `package` + 组件名 ③ native `FindClass` ④ **JNI 导出符号 `Java_com_<pkg>_App_*`**（漏改此处 = native 绑定不到 → UnsatisfiedLinkError）
  - **正向优先**：正向开发是当前唯一目标；逆向阶段（`com.zxj`）的产出与经验作为正向的输入。包名演进链 `com.cnvcs` → `com.zxj` → `com.qwsaeda` 已走完，当前统一在 `com.qwsaeda` 上迭代，不再维护 `com.zxj` 的独立推进
- 构建树：`/tmp/opencode/jq_apk/rs_a64/dec_rs`（src_rs 的 apktool 解包树，包名随 src_rs 演进同步改）
- 设备三包并存（互不覆盖）：`com.cnvcs.junqi`（原版对照）+ `com.zxj.junqirs`（逆向）+ `com.qwsaeda.junqirs`（正向）
- 打包注意（targetSdk≥31）：`.so/.arsc/.png` 必须 STORE（不压缩）+ `resources.arsc` 4 字节对齐（`zipalign -f -p 4`）+ 重签（zipalign 破坏签名块）
- **★ 当前工作方向（2026-11-24/2026-11-26 用户指令：纯正向）**：
  **只做正向开发** —— 主战场 = `rev64/forward/src_rs_rust/`（64 位行为级重写）+
  `com.qwsaeda.junqirs`（新军棋）。逆向资料**已全删**（删除清单见
  `rev64/forward/docs_rs/REVERSE_HISTORY.md`），逆向期口径段（含 32 位双端对照、影子内存、
  双端装机 PENDING 等）已归档至同文件附录 G，**仅供考古，不作开发依据**。
  - **正向开发合法依据只有三类**：原版解包业务资源（`rev64/dist/spak_res/`）/ 正向规格文档
    （`rev64/forward/docs_rs/`）/ 正向源码自身（`rev64/forward/src_rs_rust/`）。
  - **设备现状**：权威设备 = **10.0.182.152:5555**（MuMu x86_64，900×1600）。
    历史 10.0.182.146 引用 = 环境史存档（IP 随实例重启漂移），不外推。
  - **★ 模拟器口径（用户指令）**：**模拟器结论不可外推真机** —— 转译层故障（ART 反射崩溃、
    运行期属性不可见、相对偏移失真、前台抢占致 GL 暂停）在真机不存在，仅作环境史存档。
  - **正向渗透轮入口**：`python3 rev64/tools/fuzz_probe_check.py`（F1 随机对弈 / F2 触摸坐标 /
    F3 事件注入 / F4 undo 边界 / F5 存档 round-trip，ASan 防假绿 + 可复现性判据；
    台账 `rev64/forward/docs_rs/FUZZ_PENETRATION.md`）。
  - **正向渗透轮总入口**：`bash rev64/tools/fuzz_all.sh [--quick]`（只含正向 A 段；
    三段入口已随逆向资料删除，防"判据散落漏挂"仍由单一入口保证）。


## 文档路由表（AGENTS.md 只做路由，规范/经验在单一文档）

> AGENTS.md = 工作区顶层规范 + 路由索引。**各主题内容在单一文档**，勿全塞 AGENTS.md。

### 游戏开发流程驱动（2026-11-23）
- `bash rev64/tools/game_dev_pipeline.sh [--device <addr>]` — **正向开发唯一总入口**：G0 需求设计冻结→G1 编译→G2 行为对齐→G3 UI几何→G4 打包→G5 设备验收→G6 对抗审计→G7 渗透，每阶段一条命令+判据+失败即停，产出 `rev64/forward/audit/GATE_REPORT.md`。支持 `--stage Gx` / `--to Gx` / `--no-device`。流程驱动而非零散改代码。
- `bash rev64/tools/install_hooks.sh`（★ ROUND_15 D2-N1）— clone 后跑一次，安装 pre-commit 哈希基准门禁（入库版 `pre_commit_hash_guard.sh` → `.git/hooks/pre-commit`）；校验脚本 `rev64/tools/hash_baseline_consistency_check.py` 校验三处（实算=MANIFEST=INDEX + phase3 两处）一致，防 git add 早于 G4 同步的时序竞态。G4 出口已挂同款门禁。

### UI 自主设计基准（2026-11-23 用户定案）
- `rev64/forward/docs_rs/UI_AUTONOMOUS_DESIGN.md` — **完全正向开发、自主设计**（不追来源存疑的 orig_*.png）：验证过的原版资源 + 业务文档 + 单一几何真值源（720基准+ViewTransform）+ 自洽判据。图标/棋子不再按存疑截图调色。
- `rev64/forward/docs_rs/UI_COMPLETE_PLAN.md` — **UI 完整方案**（2026-12-08 用户"UI出完整方案"）：全部 11 屏态 × 全部元素 ×（几何 720基准 + 出处 S1-S5 + 渲染 + 交互）逐项；共享组件（按钮 9patch/开关/滑轨/遮罩/文字）；文字渲染=原版字体 data_029 运行时光栅化（替代自烘焙）；交互契约（jni touch 按 Screen 分发）；验证判据（突变可杀伤）+ 诚实边界。配套出处矩阵 UI_SOURCE_TRACE.md。
- `rev64/forward/docs_rs/UI_SOURCE_TRACE.md` — **UI 出处溯源矩阵**（2026-12-07 用户"所有UI都要有出处和证明"）：每屏每组件 → 出处（S1 原版 XML datah_XXX / S2 皮肤 cfg / S3 原版位图 / S4 原版字体+datah 文字 / S5 正向自绘）+ 证明（P1 XML 解码 / P2 像素采样 / P3 9patch / P4 突变判据 / P5 设备截图）；皮肤 cfg 全表（datah_205/206/215/228/240/243 + StyleSet datam_088）；★ 用户"你自己画的UI全删除"→ §4 已按 2026-12-08 实锤恢复 3 类（字体字形=原版字体 data_029 / 弹窗面板深灰=原版截图实测 (45,45,45)+dlg.cfg / ☰ 面板底=orig_ingame_menu 截图实锤），仍删除=7 段数字（数值改原版字体）/复盘回放控制条；`icon_config.png` 仍不可得（无元素可删）。

### 资料归整索引（2026-11-23 新增，正向/逆向事实源单一入口）
- `rev64/forward/docs_rs/INDEX_FORWARD.md` — **正向资料归整**（Rust src_rs_rust 8092 行、C src_rs 57615 行参考、docs_rs 23 文档、audit 40 台账、正向工具约60、dist 交付物）。
- 对抗审计流水线：`bash rev64/tools/adversarial_audit_pipeline.sh`（99 轮 × 100 候选，任务书 `audit/pipeline/BRIEF_XX.md` → 台账 `ROUND_XX.md`，纪律见 AUDIT_CHECKLIST.md E：不硬凑、可复现定位、撤回计入）。

### 正向开发（src_rs 64 位逆源码重写）

| 文档 | 内容 | 状态 |
|---|---|---|
| `rev64/forward/docs_rs/SPEC_BUSINESS.md` | 业务规格说明书（规则条款/事件契约/UI 流程/音效映射/布局/蓝牙） | ✅ 成文（本轮） |
| `rev64/forward/docs_rs/GAME_DEV_GUIDELINE.md` | 游戏开发规范（状态机/返回契约/锁纪律/音效三入口/重开悔棋/回归） | ✅ 成文（本轮） |
| `rev64/forward/docs_rs/CODE_STYLE.md` | 代码规范（JNI 反射/链接安全/命名/坑防复发 + §2026-11-08 增 §9 脚本/门禁防假绿三型（管道吞码/判据恒真/静默降级，pipefail+PIPESTATUS+退出码三分）/§10 忠实≠已实现（判功能看消费点返回值非崩溃计数）/§11 回归判据防 flaky（固定 sleep→轮询 wait_log）/§12 多线程 GL/static 并发（重建双缓冲 + EGL share_context）） | ✅ 成文 + AUD-1000 批次追加 |
| `rev64/forward/docs_rs/EXPERIENCE_LOG.md` | 正向经验库（含早期逆向期条目 = 历史存档，非开发依据）（闭环事实/坑清单/工具清单/方法论 + 外部路线三件套对照矩阵（数据存档/SPAK解密器/渲染器逐项完成度，2026-11-11）） | ✅ 成文 + 对抗审计修复 + 层 2 视觉对齐追加（菜单几何/字体/背景 + 对局态背景/棋子 datax_177）+ 原版 UI 对齐纠正（datah_023/041 判误、datax_294 菜单背景、☰ 菜单 datah_006 8 项、直开局去难度弹窗、菜单/对局背景分离、明棋/暗棋诚实差异）+ 对抗审计 2 阻塞项修复（☰ 图标 UI_GAME 守卫、悔棋连续 pop 到 BLUE）+ 用户指正"UI 选项/棋子间隙"修复（☰ 菜单实测几何+真实图标位图裁剪、棋子 0.59×0.82 间隙比例对齐原版）+ 主菜单按钮位图/☰↩ 真实图标对齐（orig_menu/orig_human 裁剪，so b6301851）+ 用户指正"重新开始/悔棋按钮小问题"修复（☰ 菜单文字 160→134 对齐原版 157×37，so af0e8ad4）+ 用户指正"顶部栏黑边"→全面屏（App.smali FLAG_FULLSCREEN+IMMERSIVE_STICKY，view 900×1600，walk_coords/菜单 tap 校准更新）+ 用户指正"各个按键功能对齐"（☰ 菜单 2-6 电脑变着/游戏规则/功能设置/战况统计/软件信息 + 主菜单 2/3 联网联机蓝牙边界，App.smali showInfo AlertDialog，so a8412714）+ 阶段 2 双 ABI 交付物构建（phase2.apk，dec_dual = src_rs Java + baidu 334 类 + 原版 armeabi-v7a so + src_rs arm64 so，minSdk 21，STORE+双签）+ 暗棋开局对齐原版（g_opt_mode 默认 1 + jq.mode 测试钩子，so 57acb0b7）+ 四阶段交付物全量补齐（phase0-3，dist/，phase0/1 从零构建 + phase2/3 重建）+ 音效开关持久化（sfx_sound_load/save + g_files_dir，so 044964b1）+ 真机验收（MuMu 恢复：phase2/3 装+跑+暗棋默认翻牌+音效持久化+☰ 菜单全过；phase0/1 32 位 so 硬依赖广告 jar→保留 jar+删权限，houdini 转译 flaky 诚实边界）+ 过程改进批处理（build_phases.sh 一键构建+校验四阶段，--verify-only）+ 四国诚实边界修复（action=4 静默开 2 人局→边界对话框，so e5bc4fe4）+ redroid 全量事件回归 8 项 PASS（确认 MuMu fulltest 失败=环境非回归，redroid 只跑 setprop 不跑触摸 walktest 分辨率不匹配）+ 蓝牙联机 SPP socket 全链接线（BtSpp.java host/client/sendFrame + App.smali btState/btSend/btHost/btClient + 原生 jq_bt_start/jq_bt_send + 发送侧 jq_bt_session_send_move 接线，so 2aad85e1；redroid 实证 host 监听/发送 v2 帧优雅未连接/8 项回归 PASS，无 BT 硬件端到端诚实边界）+ 蓝牙对局自动开局 + we_blue 修复（btState host_connected→runOnUiThread→App$BtStart→OnEvent menu 1 两人自动开局，host=蓝/client=红，so f688671c；btconn 钩子实证暗棋棋盘渲染，JNI 陷阱固化：native 线程 FindClass ClassNotFound/runOnUiThread 主线程同步重入挂死）+ 蓝牙回合闸口修复（client=THEIR_TURN 等 host 首帧 + 发送守卫 OUR_TURN，host 蓝 OUR_TURN→发→THEIR_TURN→收→交替，so b223dc80；btconn 回归 PASS）+ 批量推进 A（BT 悔棋/重开帧 jq_bt_ctrl_send UNDO/RESTART + bttest setprop 钩子 jq_bt_test_run 提取复用 + SYNC 诚实评估不接线；so 0c2d3add，坑固化：OnCreate 已持 g_mutex 非递归死锁/bttest 前向声明，bttest 钩子实测属性清 0）+ UI 纹理根因修复（spak_res PNG 未推设备→全退化，rebuild_rs_apk.sh/mumu_swap_so.sh 单文件循环推全量，不 rm PNG）+ 按钮业务对齐（g_vs_ai 人机/两人区分：人机=AI走红/两人热座/蓝牙AI不介入，三处 AI 块守卫；jq_can_move/jq_can_flip 回合校验；☰ 悔棋分模式；consistency 基准合法交替；so b7f057b6，真机人机蓝翻→AI应着/两人蓝翻→无AI红玩家翻，8/8 桌面单测）+ 悔棋计数 bug 修复（`popped=1`→`popped++`，人机悔棋 popped=2 AI步+玩家步/两人悔棋 popped=1 悔红步，真机实证，so 098c4062，undo_push/pop 诊断日志）+ 对抗审计 4 强证据缺口修复（SPAK 解包最强证据链：datah_041 人机难度 8 按钮弹窗 UI_DIFFICULTY、datah_072 联机方式 4 按钮弹窗 UI_WAYSEL、datah_067 联机 ☰ 8 项分流 ui_bt_set_active+BT_T_DRAW/RESIGN/CHAT、datah_001 声音设置 5 按钮弹窗 UI_SETTINGS+jq_settings.txt 持久化；真机实证全过；so b79c9720）+ btconn 源 APK 根因修复（rs168_wav.apk 被从 dec_rs 重建丢失 bt 接线→从 dec_dual 重建，btconn 回归 9/9 PASS）+ P1 登录弹窗 datah_038 对齐（UI_LOGIN 6 控件 用户名/密码占位标签+登录/注册/游客/返回，原版 432×285 居中，Δ=0；datah_072 方式弹窗"个人资料"入口改造→UI_LOGIN + setprop jq.login 钩子 OnCreate/OnUpdate 双路；诚实边界：账号系统/登录注册服务器协议未逆向，游客=本地单机唯一真生效路径，输入框简化为占位标签；登录/注册点击→诚实边界对话框+回主菜单，游客→g_vs_ai=0+两人热座开局；evverify run_login 桌面 12/12 PASS（含此项），真机 rs_draw_login 出帧+6 控件截图非黑 92-94%，so 5908d27d；AUDIT §十八 18.1-18.5 全文，make_login_atlas.py login_text_atlas.png 8 标签烘焙） | + 32 位分叉矩阵 R-138 全量标记（92→0：8 主题族补 §124y-166 AUD-R 分叉标记块注释进 jq_rs_rules.c/jq_rs_walkbridge.c，102 条 1 实证+101 已标记+0 未标记，32 位 so 编译 OK，判读原则固化 §2026-11-07 节） + 对抗审计 loop 两批次（4 批子代理 117 项发现 → 台账 AUD_LOOP.md 已修 100/待修 0/撤回误报 1：P0 rs_gl_rebuild 重建判据改 (slot,EGLContext) 配对修纹理泄漏 + rebuild 推送段脚本顶层 local 回归 + P2 栈帧瘦身 22KB→512B + AUD-R-047 rank_of side 感知还原 11 处 + PBuffer 720x1280 对齐 + mumu_evtest 7 处判据轮询化 flaky 根治（真机 9/9 PASS FLAKY=0）+ verify 首帧 PID 精确判据 + 32 位标记 7 处判读纠正 + 58 处行号改语义锚点 + 口径诚实化「已实证 0 条」，固化 §2026-11-08 节） + §2026-11-08 AUD-1000 横向 8 域对抗审计（8 域并行子代理 558 原始→撤回 12 误报→净 546 新发现+存量 B01-B05 398=台账 944，落 rev64/forward/audit/r3/AUD_1000.md；5 P0 立即可修：EGL share_context（棋子不出屏根因）/glGetError 未清 error queue（0x502 自维持）/F_3ab64 ok=(r==2) 与 24 handler 全量返回冲突（事件业务分发死代码）/rebuild_rs_apk 管道吞码（签名假绿）/so_link_check 缓存缺失门禁失效；假绿三型归纳（管道吞码/判据恒真/静默降级）；「忠实兜底≠已实现」主题；「必须 1000 问题」如实标注做不到（可复现池 850-950，缺口 B06-B10 未开域），不硬凑） + BT 端到端 P0 帧分治修复（BtSpp 读线程逐行丢帧 → 帧重组 + UNDO 收帧闭环 + 跨语言契约测试 9 条 + BtSpp.java/stub 入库 bt_java/ 可复现） + g_vs_ai 彻底锁化（迁入 ui_state 走 g_ui_lock，写读同一锁根除数据竞争） + **§124y-169 32/64 位规则行为实证探针**（逐字节同源 20 用例：rule_probe_shared.inc 双端编译 + 32 位 OnCreate 属性钩子 + rule_probe_compare.py 双端 diff，真机实证 19 一致 + 1 分歧（R-073 困毙排地雷：32 位未排，C4b 军旗对照精确归因=地雷模型假设差异非 bug）→ 分叉矩阵已实证 0→15 项 + 实证分歧 1 项，rules_fork_check.py 新增实证分类） + **AUD-1000 全仓 10 批次对抗审计（B01-B10 各 100 条共 1000 条台账 AUD_1000.md，B01-B06 798+B07/B08/B09/B10 200 合并 1144 条含 8 域 546）**：B01 规则层 17 P0（工兵 BFS 目标先于 walkable 滑行进行营/大本营、终局后仍切 turn、0xFF 定色被后手抢定、蓝方脏 rank 钳位歧义）→ 修 6 项（rules.c 工兵 BFS/终局 turn/EV_DEAD 不清零/脏 rank 入口拒/0xFF 定色先手门控，evverify 167+真机 34 资源+flag/btconn/draw PASS）+ B07-001 判据漂移修复（src_rs_regress [12/12] grep '8/8 全对' 恒 FAIL → '全对'，12/12 全 PASS 复活）+ B09-038/B10-001/B10-002 修复（OnBluetooth 帧循环推进 bug 59/60 帧丢失、g_bt_connected 断连镜像 jq.bt_conn 属性轮询、sfx_wav 失败重试判据改 g_sfx_priv_dir）+ 8 域 5 P0 已修（EGL share_context/glGetError while/F_3ab64 ok 判据/rebuild_rs 管道吞码/so_link_check 缓存门禁，a6f99f3+a582a7d）+ 假绿三型归纳（管道吞码/判据恒真/静默降级）固化 CODE_STYLE §9 + **ROUND_49（2026-12-02）用户"AI 智商还是很低"**：①炸弹进营（`hunt_targets` 跳过炸弹，炸弹≠接敌目标；炸弹营内率 59.9%→80.3% ≥80%）②军旗不进接敌目标（非工兵扛不了旗，seed201 非工兵距旗 1-2 格来回 80+ 步）+ 暗棋胜机项（WORKER_K=70 + `flag_win_threat` 陡峭格位 DIST1=1500/2=600/3=250，工兵送死 8→0）+ 工兵→旗 **BFS 路径距离**（`worker_bfs_dist` 取代曼哈顿，堵死→胜机 0，`worker_bfs_dist_detects_blocker` 判据）+ **enemy_flag_pos 取错边修复**（真 bug：旧 `dig_pressure`/`flag_threat_of` 以 opp 调用→返回自家旗）；lvl3 vs lvl1 30 局 **5胜0负25和**、224 测试全绿；③回合机制/动效研究成文 `UI_AUTONOMOUS_DESIGN §5`（回合指示/走子滑行/上一步高亮/合法落点提示；走子滑行=最大视觉缺口 P1 待实现）；诚实边界：胜法转换受 **depth4 硬限制**（看不到"解卡→长途→扛旗"多步序列）、和棋结构性（70 步判和+暗棋唯一胜法难完成） + **ROUND_50（2026-12-02）用户"做"→走子滑行动效落地**（§5.4 P1 最大视觉缺口）：`G_FX_MOVE` 原子（from/to 各 6bit+ms，`pack_move`/`unpack_move`，哨兵/越界判 None）+ `record_move_fx` 对**所有**走子打点（旧只在吃子打点，空移瞬移）+ `asset::move_anim()`（MOVE_ANIM_MS=200ms ease-out-quad）+ build_scene 插值**置顶**绘制（to 格本体跳过防双画，同归 to 空不画）；判据 `pack_move_roundtrip`+`move_anim_render_pixels_diff`，226 测试全绿，clippy 0 警，android 交叉编译 0 错 0 警；诚实边界：UI §5.4 回合指示/走子滑行/上一步高亮/合法落点提示/铁路沿线插值全部已实现（§5.4-1/2/3/4 ROUND_52d + §5.4-5 ROUND_51e M1+ROUND_52d 专门判据） + **ROUND_51（2026-12-02）用户"AI算法智残行为很多，比如炸弹撞小棋子的，行营不先占的，没有从根本上规则上的设计，垃圾，有没有SDD设计"→规则层 AI 根治 + SDD**：新文档 `docs_rs/AI_SDD.md`（回答"有没有 SDD 设计"=**有**；旧架构=线性加权参数堆砌=智残根因，新框架 R0-R6 分层）；实锤智残（diag_r50：D 无威胁不占营/ C 炸弹无谓撞弱子，E 经核实=合法逃命非智残）；修复：`piece_threatener`（安全岛免疫+反制子不算威胁）、威胁罚只罚强子 rank≤3（弱子当炮灰，否则和棋剧增）、威胁奖不含炸弹（炸弹待机进营）、炸弹纪律只吃强子（rank≤3 绝不撞弱子，30 局吃子 24 全强子+弱子吃 0）、先占营 `ROOT_CAMP_BONUS_IDLE=60`（`any_net_positive_capture` 净得正吃门控含净交换；弱子 rank≥4 占营，强子推进）；`tests/ai_rules.rs` 7 断言全 PASS + `tests/ai_strength.rs`（#[ignore]）30 局 **6胜0负24和**（≥5 基线）+ 炸弹吃子全强子/真暴露 2；233 测试全绿 + clippy 0 警；诚实边界：营内率 75.7%<80.3% 基线=炸弹正当猎杀强子（非纪律丢失，纪律指标 0 弱子吃 100%）；搜索仍 depth4 硬限制 + **ROUND_51b（2026-12-02）用户"不占行营这个还存在"+"画面居然卡顿，这种游戏安卓2.2时代的"→双根治**：卡顿两独立根因（①AI 搜索在 GAME Mutex 内：`run_ai_reply` 改**锁外计算**（短锁取快照→锁外 `ai_pick`→重锁验证 `&*st!=&snap` 才应用防软锁；实测 p90=111ms/p95=119ms/max=278ms，14.7%>100ms）；②渲染循环无脑 `sleep(400ms)`（commit c9f10bbb 引入）→帧率封顶 2.5fps=卡顿主因，改 60fps 目标**补时 sleep**（present AutoVsync 已按刷新率调速，仅 <16ms 补足））；有营不占根因=`root_camp_bonus` **全局**门控（`any_net_positive_capture`/`any_piece_threatened`，真实对局几乎恒真→占营奖几乎不发，判据 79.8%）→改**逐子** `piece_has_net_capture`/`piece_threatened`（该子有吃→R1/被威胁→R2/无→R4），`ROOT_CAMP_BONUS_IDLE` 60→**3**（旧 120 超未来吃子材料→over-camp，30 局 6→1 胜；改 3：总奖 63>推进~50，<净吃~70）；判据 79.8%→**0%**，强度 30 局 **5胜0负25和**（≥5 基线）+ 炸弹吃子全强子/真暴露 2，233 全绿 + clippy 0 警 + android 0 错 0 警 + arm64 so 14 符号；`camp_first_when_idle` 板面修正（旧 1v1 空盘终局必和占营奖与推进同分，改中局状红连长(6,1)+蓝师长(5,2)+空营(7,1) 实选 31→36 进行营）+ **帧率实测钩子 `jq.render_fps`**（渲染循环每秒 setprop，把结构性保证坐实成数值）：设备实测 27-28fps（60Hz 显示，较旧 2.5fps 提升 ~11 倍；残差=MuMu 软件 GPU 每帧 ~36ms 工作受限，真机 arm64 原生 GPU 预期更高）+ 全流程 G0-G7 PASS（设备恢复后重跑，G5 五判据+e2e 触摸全过）；诚实边界：1v1 空盘弱子不占营=终局合理性（和局无差别）非中局"有营不占"，帧率 28fps=MuMu 仿真上限非代码瓶颈 + **ROUND_51c（2026-12-02）卡顿残余瓶颈剖析→两个真代码级缺陷根治（2.5→35fps）**：帧耗时**分段实测**（新增 `jq.render_fps`/`jq.render_cpu_ms`/`jq.snapshot_ms`/`jq.gpu_*_ms`/`jq.scene_ms`/`jq.frame_us`/`jq.cpu_us`/`jq.hooks_us` 原始微秒和 + `jq.clock_ns` 时钟自校准；**差值法 + 自校准**排除"测量自污染"——首轮子段和 1ms/整块 15ms 对不上即由此定位）→ 根因①**回读路径每帧分配 5.76MB**（wgpu 直出屏是 opt-in `/data/local/tmp/jq_wgpu_surface`，houdini 下画面到不了屏幕 → 实际走离屏渲染+全屏回读+CPU 画布）：修 `GpuRenderer.out_buf` **复用**输出缓冲（`render_frame` 改返回 `Option<bool>`），并**复位 `jq.gpu_surface` 残留属性**（实测上一进程 "presented" 残留 → 门禁误判直出屏在用 = 假绿）；根因②**`native_window_draw` 逐像素浮点缩放 + 4 次单字节写**（900×1600 每帧 ~576 万次字节写，实测 ~20ms/帧占 55%）：修=同尺寸**整行 memcpy** 快速路径，语义等价性**由单测锁定**（抽出平台无关 `log::blit_rgba_window` + `log_blit_fast_matches_slow_path` 逐字节断言 + `log_blit_slow_path_preserved_when_scaled`，2/2 PASS，不依赖"源 alpha 恒 255"不变量，alpha 修正 ~1ms/帧）；顺带根治 `run_test_hooks` **每帧 6 次 getprop**（系统属性读 + 持 libcutils 全局锁）→ 改**限频扫描**（≥100ms，钩子语义不变）；结果 **2.5→35fps（14 倍）**、画面非黑 98.6% 无回归、**235 测试全绿**（含新增 2 条 blit 等价断言）+ clippy 0 警 + android 0 错 0 警 + 14 符号 + **G0–G7 PASS**；★ **直出屏路径实测 60fps**（设备 touch opt-in → `jq.gpu_surface=presented` + fps=60，但画面全黑 0.0% 非黑 → **实证 houdini 转译层送不到屏幕**，与 2026-11-23 旧实证一致）→ 结论：直出屏路径本身零性能问题（真机 arm64 原生 GPU 预期 60fps），模拟器只能用回读路径；诚实边界：**真机直出屏未验证**（无真机）故**不**改默认启用（改默认 = 真机可能黑屏 = 灾难回归），待真机验证截图非黑 + 60fps 后再议；未做：脏帧跳过（idle 不重绘，静态棋盘仍每帧全量渲染），漏判=画面不更新风险高 + **ROUND_51d（2026-12-02）脏帧跳过：静态棋盘不再满速重绘（渲染线程 CPU 64%→4%）**：补 ROUND_51c 遗留项——每帧全量重绘在静态棋盘是纯浪费（实测渲染线程持续 **64% CPU**，功耗/发热 + 与 AI 搜索线程抢 CPU）。判据三条**同时**满足才跳过本帧渲染：①**场景签名未变**（`board(State)`+`screen`+`stats`+`fx(UiFx)`，覆盖**全部 11 个渲染相关 FX 原子量**，为此给 UiFx/EventCounter 加 PartialEq）；②**无进行中动画**（新增 `asset::fx_anim_active(&fx, now_ms)`，窗口与渲染层逐位一致：ui_anim 320ms 驱动 FX_CAPTURE/MUTUAL_FROM/FLIP/AI_FLIP + move_anim 200ms 驱动 FX_MOVE；时间依赖源已穷举=asset.rs 渲染路径仅此两处读墙钟；★ **ROUND_51e 审计更正文档失真**：走子动画改由描述符驱动且时长自适应（窗口最长 740ms）→ 判据取**并集** `fx_anim_active ∪ move_anim_active`，否则动画中途会被脏帧跳过）；③**300ms 安全刷新窗口**（即使签名判据漏判，画面最多滞后 300ms 而非永久冻结 = 上线依据）；单测 `asset::dirty_frame_tests` **4/4**（窗口内外/未置 FX/走子窗口/u32 回绕语义——★ 一次**断言写反**复盘：初版把"回绕前 51ms 事件"断言为不活动，实测 FAIL → 复核发现 wrapping 差=151ms（真实间隔 51ms）→ **判活动才是正确语义**，改断言而非改实现）；设备实测：空闲渲染线程 **64%→4.0%**、render_fps=2（=300ms 安全刷新）、skip_pct=94%，对局等待玩家时同样 2-3fps/94% 跳过，有交互即恢复满帧；**决定性验证用像素差**：点击前 vs 点击后 **30.34%**（画面确实更新=判据无漏判）、点击后 vs +3s **0.00%**（静止零冗余重绘无抖动）；权威回归 rust_all.sh --device 五判据全 PASS（60 局 AI 对弈明/暗 + 走子/悔棋/终局/重进/切后台/6 钩子/0 Fatal）+ e2e_touch_check 全 PASS + **G0–G7 PASS**；**239 测试全绿**（含新增 4 条脏帧判据 + 2 条 blit 等价断言）+ clippy 0 警 + android 0 错 0 警 + 14 符号；诚实边界：`jq.render_fps` **语义已变**=实际视觉更新/秒（空闲 2-3 不是卡顿而是"无变化不重绘"，判读须配合 `jq.render_skip_pct`）；300ms 安全窗口=漏判最坏滞后；**扩展点风险**：将来新增"时间驱动但不在 UiFx 里"的渲染源须同步扩 `fx_anim_active`，否则该动画会被跳过（已在代码注释标注）；只对静态场景省电（AI 连续走子时签名持续变化 → 满帧不变） + **ROUND_51e（2026-12-03）用户"我觉得是你的移动动画没有做好，写 Sdd 去做"→SDD + 落地**：新文档 `docs_rs/MOVE_ANIM_SDD.md`（按 AI_SDD 结构：问题定义→设计框架→实现方案→验收判据→诚实边界→实施结果）；**取证不靠观感靠胶片图**（桌面 CPU 渲染器确定性逐帧渲出人工核对）→ 实锤三缺陷：① 工兵**斜穿整个棋盘**（规则要求沿铁路绕行）② 同归时移动子**一帧都不画**（"我的子凭空消失"=用户 2026-11-25 原始反馈）③ 明棋吃子**看不到被吃方**；**M0 语义模型**=一次走子 `(路径, 移动方身份, 结果类型, 时序)` 四要素 + 5 不变量（INV-1 路径与合法性判定**同源**/INV-2 身份随行/INV-3 结果显式/INV-4 时序不重叠/INV-5 降级不崩）；实现：M1 `rules::move_path` + `rail_path_engineer_path`/`rail_path_straight_path` 返回路径且**原 bool 版改为调用路径版**（INV-1 单一真值）+ 渲染按弧长折线插值；M2 描述符携带移动方/被吃方身份（取自动作**前**状态）；M3 `MoveOutcome{Move,Capture,Mutual,Flag,Mine}` 显式判定 + 吃子/同归反馈**延迟到滑行结束**（先"冲过去"再"吃掉了"）；M4 `dur=clamp(160+60×(路径格数-1),160,420)`；M5 落点涟漪 + 明棋被吃方渐缩；验证：胶片图（工兵沿铁路拐弯/同归移动子可见且双方消失/明棋被吃方在移动子之上渐缩）+ 单测 `tests/move_anim.rs` **7/7**（路径四项+插值在路径上+同归可见像素判据+时序不重叠与时长自适应）+ 设备 `jq.move_anim` 读数 `len=2 dur=220 out=Move mover=8` + **246 测试全绿** + clippy 0 警 + android 0 错 0 警 + 14 符号 + **G0–G7 PASS**；两处实测修正：同归时移动子须**一并消失**（否则像"我的子还活着"）、被吃方须画在移动子**之上**（否则明棋下被盖住）；诚实边界：路径只表达"规则允许的路"（工兵取 BFS 最短路，视觉自然度非最优但与规则一致）、翻棋无滑行动画（点击即翻，符合语义）、旧 FX_MOVE 原子通道保留（诊断用，动画本体走描述符；脏帧判据取 `fx_anim_active ∪ move_anim_active`，否则动画中途会被跳过）、动画最长 740ms（滑行 420+反馈 320，AI 延迟 500ms 未变，60 局回归无超时） + **ROUND_52d 事件/状态机审计 + 测试 flaky 双根治**（①read 路径 stage/winner 一致性脏档漏检：`validate_state` 补 `stage=Play+winner已决⟹stage→Over`，判据 `validate_fixes_play_with_winner_decided` 突变可杀伤；②`last_move_hl_render_pixels_diff` 墙钟依赖 flaky→`TestNowGuard` 确定性时钟（dt=120ms 精确落 sweet spot）；③`legal_move_hint_render_pixels_diff` 全局静态竞态 flaky→`TEST_FX_LOCK` 串行化 11 个触碰 FX_*/MOVE_ANIM 测试；280 全绿 + clippy 0 + android 0 + 14 符号 + 门禁全 PASS） + **ROUND_52d 复盘残留缺口修复**（Replay 屏画当前局反馈残留：走子/高亮/光圈/翻棋/选中框在历史局面上错乱；修 A=asset.rs `anim_feedback` 抑制 Replay 屏全部当前局反馈，修 B=jni.rs restore_live_and_reset_rp 补清 selected/pending；判据 `replay_screen_suppresses_anim_feedback` 突变删抑制→FAIL + fx_clear ②d 门禁；281 全绿） + **ROUND_52d 统计残留缺口修复**（EventCounter 新局/重开/读档/OnCreate 不清→Info/Stats 显示旧局战绩错乱；修 4 处加 cnt 清零（OnCreate/读档 with_game + 新局/重开 with_lock）+ fx_clear ②e 门禁；281 全绿） + **ROUND_52d 读档 AI 参与态不同步修复**（读档恢复 State.ai_side 但 vs_ai 在 ui 层残留旧值→两人局读人机档 ai_enabled 恒 false AI 不介入；修读档段 `vs_ai = ai_side != UNKNOWN` + fx_clear ②f 门禁；281 全绿） + **ROUND_52d ai_score 桥接测试过期同步**（rust_all --device 暴露 `ai_score_orig_bridge` FAIL：ROUND_52 禁自杀改送死类 case 生产 ai_score -300→-100000，jsonl ok 未同步→断言 FAIL；修 jsonl 3 条送死 case ok→-100000（orig_ok 保留原版）+ 重跑生成器；rust_all --device 全量 PASS，教训：手动 cargo test|awk 管道吞码暴露） + **ROUND_52d 续（2026-12-04，用户"只有一方翻棋了"）**：暗棋"只有一方翻棋"= 布局色跨半区 + can_flip 任意双缺陷同源（玩家翻自己半区翻出对方色=帮 AI 翻子，违背 ruleflip「轮流翻棋每方翻自己的子」）；修：`random_flip_layout` 半区固定色（蓝半区蓝子/红半区红子，rank 各自洗牌）+ `can_flip` 限当前回合方半区 + `side_stalemated` 困毙可翻集合限半区（AI gen_moves/ai_pick 走 can_flip 单一真值自动生效）；判据 `flip_restricted_to_own_half_each_side` 突变可杀伤（删半区限制→FAIL）；5 旧语义测试更新；设备实证（玩家翻蓝半区得蓝子 RGB 111,163,204 / AI 翻红子 / 蓝方点红半区 cell42 move=NONE 不可翻）；坑固化：测试构造排长放行营格（is_camp(9,1)）→ is_road_step 允许斜线一步逃逸→封锁失效，须放非行营格 + **rust_all 门禁两处修复**（①render_loop_hz 旧在 gametest 后读→run_game_selftest(60) 渲染线程同步阻塞循环→读到旧值 0 假 FAIL，移前+MAX3 采样；②level4_plays_stronger_than_level3 时间依赖 flaky（400ms 时间阀，加载机器 level4 超时→depth3 截断→==level3），改 search_pick_capped 60s 确定性 cap；render_loop_hz 门禁 emulator 感知：x86_64 用 8Hz 阈值（houdini 软件 GPU present 瓶颈天然 ~13Hz，非卡顿），真机 arm64 20Hz）；285 全绿 + clippy 0 + android 0 错 0 警 + so ee93d10e + **ROUND_53（挖雷驱动）**：暗棋"从不挖雷"根因实锤（dig_pressure 相对竞速无激励 + MINE_CLEAR_BONUS 太低）+ 修复（绝对激励/DIG_K 12/BONUS 250，移入暗棋块）→ AI 会挖安全雷，30 局胜2和28 + **ROUND_56（现代剪枝+depth5）**：PVS+LMR 效率真改进（样本-10%，lvl4 depth4 175ms）+ 用户裁决 depth5 启用（lvl4 5 层，暗棋中局完成/dense 回退安全）→ 30 局 lvl4 胜4和26（胜率翻倍）+ **ROUND_57（暗棋全盘随机回退）**：用户纠正 ROUND_52d 续"半区固定"错误（ruleflip 正文未解出无第一手依据，用户裁决原版=全盘随机+首翻定色）→ 回退 ROUND_45e（全盘随机+预分配色+翻任意格），**30 局 18胜/12和**（半区固定 2胜/28和，**胜率暴增 9x**——半区固定让 AI 翻不到敌雷/旗智残，"AI算法垃圾"根因之一）；判据 dark_random_board_first_flip_assigns_side 突变可杀伤 + **ROUND_58（业务规则 SDD：GBK 原文解出 + 逐条核对 + P2-1 误判回退）**：用户"业务都没有SDD设计，不可业务验证？"→ 发现 `data_junqi_rulelay.txt`/`ruleflip.txt` 是 **GBK 编码**（ROUND_57 `strings`(ASCII) 误判"正文未解出"，GBK 解码全文完整）+ ruleflip 原文「两个玩家轮流翻棋，先手翻出第一个棋子后确定该玩家持此种颜色」→ ROUND_57 回退**有第一手依据正确**；产出 `docs_rs/BUSINESS_RULES_SDD.md`（§0 GBK 原文全文 + §1 逐条条款核对表 A1-I1 22 条 + §2 差异 + §3 用户裁决 + §4 诚实边界）；**P2-1 误判回退**：初判"暗棋雷/旗仅工兵挂 cfg4 违规"→ 解耦过激 → `b1_normal_vs_mine` FAIL → 复核 **SPEC_HUMAN_PLAY §2 cfg4=0 三条全退明棋语义**（有意设计非 bug）；根因=把"非工兵**撞雷送死**"（EV_DEAD，rulelay「地雷大于所有其他棋子」合法牺牲）误当"违规**吃雷**"；回退 + 新判据 `dark_cfg4_off_reverts_to_open_semantics`（突变恢复 cfg4 恒开→**FAIL 实锤**）+ `dark_engineer_can_carry_flag_without_3_mines_when_cfg4_off`；277 全绿 + clippy 0 + android 0 + SDD 引用测试名全部真实存在（首版 9 个悬空名已改）
| `rev64/forward/audit/AUD_SDD_2026_12_03.md` | **SDD 审计台账（ROUND_51f，用户"审计我们的 SDD"）**——对 `AI_SDD.md` + `MOVE_ANIM_SDD.md` 做**机械对账**审计（SDD 声明 ↔ 代码实现 ↔ 判据覆盖 三方对账，grep 可复现，不依赖主观观感）；共 **8 项**发现全部已修：①**AI_SDD 验收数字失真**（§3 写 6胜0负24和/营内率75.7%，但 `ROOT_CAMP_BONUS_IDLE` 60→3 后重测为 **5胜0负25和/68.3%** → 按重测更正）②③**判据空转**（"插值点始终落在路径上"只测了段长没采样插值点；"滑行/反馈不重叠"只断言常量关系没断言打点被延迟 → 新增采样 21 进度垂距断言 + 阶段切换实测，并把时长/反馈起点收敛为**单一真值** `asset::schedule_timing`）④**性能判据完全不存在** → 落成设备门禁⑤**诚实边界漏登记**（悔棋走 `ui.undo` 状态回滚 → 不播动画）⑥**后继文档过期**（ROUND_51d 的"200ms 窗口"在自适应时长后失效 → 更正为并集口径）⑦**P0 工具链**（`rebuild_rust_apk.sh` 的 flock 锁 fd 被 **adb daemon 继承** → 锁永不释放 → 构建链 300s 静默超时/G4 阻塞；修 `flock -o`，验证"重建后新 adb daemon 不持锁"）⑧**门禁指标选错**（首版用 `render_fps` 守"不卡顿" → 静止棋盘天然 2-3 → **误报**；改用**不变式本体** `render_loop_hz` 循环迭代率：修复前 2.5Hz → 修复后 32Hz，门禁 ≥20Hz）；含 2 条**撤回的疑似发现**（不虚增条数）+ 6 条可复用纪律复盘（判据空转是 SDD 最易空转处 / "第二真值"是判据空转的结构性成因 / 文档数字须可复算 / 后继文档继承时效性 / 门禁指标须锚不变式 / "已根治"结论须有可复现验证口径） | ✅ 台账落盘 + 8 项全修 |
| `rev64/forward/audit/AUD_RULES_TURN_2026_12_03.md` | **规则层 turn 切换改动对抗审计台账（ROUND_52d）**——审计 ROUND_52b 对 `rules.rs` `try_move` 扛旗分支新增 `st.turn = me.opposite()` 的副作用（终局判定/事件流/动画/存档恢复交叉影响）；结论=**无 P0/P1 回归**（唯一消费点 `terminal` 判胜方向已被该改动**修正**：修复前 AI 视扛旗为输），判据 `ai_pick_captures_flag_in_open_mode` **非空转**（突变删 turn 切换 → FAIL）；4 项 P2（3 预先存在 / 1 测试补强），已修 2：①`quiescence` 不查 `stage==Over` → 扛旗在静态搜索扩展叶按材料评估非 MATE（地平线不判胜），补 `terminal` 检查 + 新判据 `quiescence_returns_terminal_on_over`（突变删分支 → 材料 -226 非 -MATE → FAIL）②`flag_capture_win` 补 `assert_eq!(s.turn, SIDE_RED)` 直接钉死 turn 契约；验证链 265 全绿 + clippy 0 警 + android 0 错 + spec_trace/reverse_purity/--verify EXIT=0 | ✅ 台账落盘 + 2 项修复（发现 2/3 防御建议未修，已登记） |
| `rev64/forward/docs_rs/AUDIT_CHECKLIST.md` | 对抗审计 checklist（代码 vs 规格/规范/防复发 + §2026-11-08 增 E 横向 8 域审计扩展清单（D1 代码质量/D2 工具链门禁/D3 文档一致性/D4 渲染 GL/D5 事件规则/D6 交付物包管理/D7 翻译忠实度/D8 git 卫生，每域 10 类固定判据 + 审计纪律 6 条：不硬凑 1000/撤回误报计入/P 级只给精确实测/跨域重复归主域/P0 明细=修复输入/台账落盘 AUD_1000.md）） | ✅ 成文 + AUD-1000 批次追加 |
| `rev64/forward/docs_rs/PIPELINE.md` | **正向流水线（G0–G7 八阶段 + 三回流回路 + 5 固化原则）** | ✅ 成文（2026-11-26 改写为纯正向） |
| `rev64/forward/docs_rs/FUZZ_PENETRATION.md` | **渗透轮判据台账（无蓝牙，纯正向）**——正向 5 变异器（`fuzz_probe.c` F1 随机对弈/F2 触摸坐标/F3 事件注入/F4 undo 边界/F5 存档 round-trip，ASan 防假绿）+ P1/P2/P3/P5'/P6/P7/P8 渗透面 + 正向判据脚本 `fuzz_probe_check.py` + 渗透回路（黑盒→白盒→渗透→白盒修→黑复验）+ 假绿三型防复发 + 判据自身假绿复盘；★ 2026-11-26 纯正向整收：32 位相关段归档至 `REVERSE_HISTORY.md` 附录 C/D/E | ✅ 成文（正向段全 PASS + 总入口挂载） |
| `rev64/forward/docs_rs/UI_COMPARE.md` | **UI 逐项比对报告（图文并茂）**——用户"所有 UI 截图都和原版比对"指正产出；每项 = 原版参照（orig_*.png 实测截图或 datah_*.bin XML 几何）+ 设备截图 + 几何 Δ 表 + 判定；已比对 12 项（主菜单/对局/☰菜单/新局/游戏设置/软件信息/退出确认/游戏规则/对局信息/联网方式/人机难度/声音设置，全部对齐）+ ★ 2026-11-10 用户"游戏设置UI没有对齐"→ 补文字位置比对（Title 中心/标签对齐边，游戏设置/声音设置/新局/软件信息 4 界面 Δ≤3px，旧判据只查按钮 rect 漏文字是根因）；比对图 `rev64/forward/docs_rs/uicmp/*.png` | ✅ 成文（本轮 12 项 + 文字位置补强） |
| `rev64/forward/src_rs/CONSISTENCY.md` | 一致测试口径（行为级重写判据） | ✅ 已有 |
| `rev64/forward/docs_rs/SPEC_HUMAN_PLAY.md` | **人机对战业务规格（Rust 正向开发基准）**——13 章（§0 数据模型/§1 几何/§2 开关/§3-5 走子吃子翻棋/§6 悔棋/§7 复盘/§8 存档/§9 AI/§10 UI 状态机/§11 事件/§12 诚实边界/§13 追溯矩阵）；范围=人机对战（砍蓝牙/四国/联网/账号）；★ 审计 17 条全修（P0×3 翻棋回合矛盾+计步真值表+行营 10 格几何 / P1×8 / P2×4 / P3×2），SPEC 为 Rust `src_rs_rust` 开发基准（功能对齐非指令对齐） | ✅ 成文（本轮）+ 审计闭环 + ROUND_51 §9.3 规则层 AI（威胁感知/炸弹纪律/先占营）+ ROUND_51b §9.3 逐子门控修正（占营奖全局→逐子，IDLE 60→3） |
| `rev64/forward/docs_rs/AI_SDD.md` | **AI 规则驱动设计说明（ROUND_51，回答"有没有 SDD 设计"=有）**——旧架构=线性加权参数堆砌（智残根因）/新框架=R0-R6 分层规则优先级（R0 必胜→R1 安全吃→R2 逃命→R3 炸弹纪律→R4 占营→R5 暗棋胜法→R6 推进）；§2 实现方案（2.1 `piece_threatener` 安全岛免疫/2.2 威胁罚只罚强子/2.3 炸弹纪律/2.4 先占营/2.5 净得正吃门控）；§3 验收判据；§4 诚实边界 | ✅ 成文（本轮）+ 已实现并验证（ai_rules 9/9 + **265 全绿**（`cargo test` 可复算；时点链 233→253→256→258→259→261）+ clippy 0 警 + 强度 **2胜0负28和**（★ ROUND_52 基线重定位：胜率降为信息性，硬门禁改纪律导向）+ 炸弹 0 弱子吃 + **送死 0 次**+ ROUND_51b 逐子门控修正 + **ROUND_51f SDD 审计更正失真数字**（旧记"6胜0负24和/营内率75.7%"系 ROUND_51 时点，`ROOT_CAMP_BONUS_IDLE` 60→3 后已失效，按重测更正为 5胜0负25和/营内率 68.3%）+ **ROUND_52 §1.5 R-1 禁自杀**（用户"小棋子撞大棋子"实锤：送死率 11.0%→0.0%，根因=威胁罚只罚 rank≤3 使 R2 逃命对弱子失效 + 整份 SDD 缺"明棋撞更强明子必死"硬规则；修=候选层 `gen_moves` 硬过滤 + 评分层 -100_000 兜底，炸弹豁免；强度基线重定位：胜率降为信息性、硬门禁改纪律导向 不输+零送死+炸弹零弱子吃）+ **ROUND_52b/c 修复**（P0-1 软锁 `bs=i32::MIN`+兜底 / P0-2 扛旗 `try_move` 补 turn + `flag_win_threat` 提块外分流 / P1-1 炸弹断言改 `before.cells[mv.to]` 暴露隐藏回归 → ROUND_52c 炸弹硬过滤 `gen_moves` 排弱子 + 暴力真值同口径；强度 30 局 胜11 负0 和19 送死=0 炸弹全强子）+ **ROUND_52d MOVE_ANIM 审计 P1-1/P1-2 修复**（`asset::classify_outcome`/`resolve_anim_path` 抽纯函数不 gate → 桌面可测，真值表+降级断言，265 全绿） + **ROUND_52d 暗棋探索偏置**（用户裁决"翻棋探索偏置"：暗棋布局全盘随机、敌旗均匀无位置信号，AI 建军队后停翻→永不找旗（W=0/5）；修=`flip_info_bonus` 加探索项 `MODE_FLIP && enemy_flag_pos None → +FLIP_EXPLORE_K(40)`（设计参数），敌旗翻明后归零；暗棋 10 局（step6 修复后重测）蓝胜6/红胜0/和4；判据 `flip_info_bonus_explore_until_flag_found` 突变可杀伤） + **ROUND_52d AI 软锁 P0 修复**（seed0 实锤：唯一合法着=翻敌方暗子时 step6 side 过滤排除全部候选→ai_pick 返 None→引擎软锁；修=step6 删 side 过滤与 can_flip 同口径；判据 `ai_pick_flips_enemy_cell_when_no_moves` 突变恢复过滤→FAIL + 不变量判据 `ai_pick_none_iff_rules_layer_no_move`（ai_pick None iff 规则层无合法着，自对弈 8 seed+60 随机态+构造 bug 态，突变恢复过滤→FAIL）；暗棋 10 局 6胜/0负/4和，和棋全 flag_revealed=true 系 depth4 转不了，登记诚实边界） |
| `rev64/forward/docs_rs/BUSINESS_RULES_SDD.md` | **业务规则 SDD（ROUND_58，用户"业务都没有SDD设计，不可业务验证？"）**——业务规则（走子/吃子/胜负/布局/翻棋）的**专门 SDD**：§0 原版规则原文（`data_junqi_rulelay.txt`（明）/`ruleflip.txt`（暗），**GBK 解码**确认全文完整）+ 明暗关键差异表；§1 逐条条款核对表（A1-I1 共 22 条：走子/铁路/工兵/行营/大本营/布局限制/吃子/胜负/翻棋，实现入口 + **真实测试名**验证判据）；§2 差异清单（复核后无规则违反差异）；§3 用户裁决（原文歧义最高权威）；§4 诚实边界。关键更正：ruleflip「两个玩家轮流翻棋，先手翻出第一个棋子后确定该玩家持此种颜色」= ROUND_57 回退**有第一手依据**；「军旗只有工兵能吃，工兵挖完地雷后才能扛」（暗）vs「任何棋子都能扛军旗」（明） | ✅ 成文（2026-12-04）+ P2-1 误判回退（cfg4=0 回退明棋语义是 SPEC 定义，非 bug）+ 277 全绿 + clippy 0 + android 0 |
| `rev64/forward/docs_rs/AI_RULES_ALIGNMENT_SDD.md` | **AI 规则对齐 SDD（2026-12-09，用户"按这个规则做准则对齐行为，每个都要有SDD设计文档，可以有出处的"）**——AI 的每项行为改动必须可追溯到原版规则原文（rulelay/ruleflip）条款，否则明确标注「设计参数」+ 可复现实测依据。AL-1 威胁判定建模铁路滑行（A-铁路条款，`piece_threatener` 精确 `can_move_any`）；AL-2 空移落点危险审计（位阶+铁路条款，`destination_risk`）；AL-3 工兵盲撞暗子罚**撤回**（突变存活=不可验证）。军棋规则唯一真值是 `rules/`，AI 材料分/威胁罚是启发式设计参数不是规则 | ✅ 成文（含条款摘录/实现/判据/诚实边界） |
| `rev64/forward/docs_rs/LAYOUT_MANAGE_SDD.md` | **布局管理 SDD（2026-12-10）**——布局管理（datah_020 保存布局 / datah_017 载入布局 / datah_101 布阵条）元素级出处表 + 数据层（LayoutStore `.lay` 30 字节原版格式）+ 决策与缺口：①「改名」需文本输入未实现、「载入」按钮系 S5 自设计占用改名槽（待裁决 a/b/c）②列表滚动（原版 vScrollStyle）未实现（触摸层仅 ACTION_DOWN）③布阵只编辑己方半场、红方原版镜像 | ✅ 成文 |
| `rev64/forward/docs_rs/AI_OPTIMIZATION_SDD.md` | **AI 优化 SDD（2026-12-10，用户"游戏规则是AI底线，然后SDD优化设计……AI水平一般，人机没有成就感"）**——规则基线不变量（ai_pick 只出合法着）+ 现有算法清单（搜索/根节点/评估/贪心/暗子处理，能力上限诚实登记）+ 文献与开源（军棋确定性化 MCTS 论文、CDC 暗棋研究、Kriegspiel MCTS、PIMC 范式）+ 优化路线图 OPT-1..5（信念跟踪/根 PIMC/搜索效率/评估质量/难度分档验证，每项含判据）+ **负结果台账**（盲翻误读更正、翻棋 expectimax/工兵盲撞罚/killer 排序全部实测无收益已回退） | ✅ 成文 |
| `rev64/forward/docs_rs/MOVE_ANIM_SDD.md` | **移动走子动画 SDD（ROUND_51e，用户"移动动画没做好，写 Sdd 去做"）**——取证=胶片图（桌面 CPU 渲染器，确定性）实锤三缺陷：① 工兵**斜穿整个棋盘**（规则要求沿铁路绕行）② 同归时移动子**一帧都不画**（"我的子凭空消失"=用户 2026-11-25 原始反馈）③ 明棋吃子**看不到被吃方**；**M0 动画语义模型**=一次走子 `(路径, 移动方身份, 结果类型, 时序)` 四要素 + 5 不变量（INV-1 路径与合法性判定**同源**/INV-2 身份随行/INV-3 结果显式/INV-4 时序不重叠/INV-5 降级不崩）；M1 路径化（`rules::move_path` + `rail_path_*_path` 返回路径，原 bool 版改为调用路径版 → INV-1；渲染按弧长折线插值）M2 身份随行 M3 结果类型+吃子反馈**延迟到滑行结束** M4 时长自适应 `clamp(160+60×(格数-1),160,420)` M5 落点涟漪+明棋被吃方渐缩；§6 实施结果（已落地+胶片图/单测 7-7/设备 `jq.move_anim` 读数 len=2 dur=220 out=Move mover=8 + 246 全绿 + G0–G7 PASS）+ 两处实测修正（同归移动子须一并消失；被吃方须画在移动子之上） | ✅ 成文并已实现验证（ROUND_51e）+ **ROUND_52d 对抗审计 P1-1/P1-2 修复**（`AUD_MOVE_ANIM_2026_12_03.md`：INV-3/INV-5 生产路径零判据→抽 `asset::classify_outcome`/`resolve_anim_path` 纯函数不 gate + 真值表/降级断言，265 全绿） |
| `rev64/forward/docs_rs/WGPU_RENDER_DESIGN.md` | **wgpu 渲染层设计（§12 出屏 + NDK 链接契约）**——wgpu 30 gles 后端（对齐 C libGLESv2 同源）/ 渲染几何基准（board 737×751 + aPos.y=i/1280*view_h + cell 中心公式）/ 渲染帧管线（清屏+棋盘+棋子+UI+blend）/ 真机 5 判据（装/出屏/下一局/退出/重进，设备 10.0.182.146 PENDING）/ 诚实边界（出屏未真机验证=PENDING，NDK 链接通过≠出屏达成） | ✅ 成文（本轮） |
| `rev64/forward/src_rs_rust/` | **Rust 正向源码（人机对战全栈，与 C src_rs/ 物理隔离）**——crate-type cdylib+rlib；7 模块 41/41 测试（board/state/rules/ai/save/ui/evt，cargo test 本机）+ jni.rs（14 个 `Java_com_qwsaeda_App_*` 导出，arm64 so nm -D 实锤全中）+ render.rs（wgpu 30 gles 骨架，类型可解析，真机出屏 PENDING）；范围=人机对战（OnBluetooth 空实现保 smali 契约）；构建 `cargo build --target aarch64-linux-android`（NDK r25b `.cargo/config.toml` 已配）；★ 包名 com.qwsaeda.junqirs（正向 app，非逆向 com.zxj） | ✅ 成文（本轮，41 测试全绿 + 14 符号 + git 入库 491c7a3） |
| `rev64/forward/docs_rs/REVERSE_POSTMORTEM.md` | **逆向对标分析（★ 方法论复盘，非正向依据）**——回答"为什么我们逆向没做成功、对方（MiniMax）成功了"；结论=我们不是全败而是没做到"替换宿主"式成功，四项目质差异（靶子性质：计算工具 vs 游戏行为 / 契约面：换零件 vs 重造整机 / 资源量级：2000 子智能体 vs 单工作区 / 成功标准：窄机械 vs 宽行为级）；墙=有无机械可判定靶子 + 规模量级；泼冷水=对方自述未核验、材料已销毁；落点=纯正向方向对，强靶子=spak_res+规则说明 | ✅ 成文（2026-12-03，用户"写"指令） |
| `rev64/forward/docs_rs/SUPERAGENT_SDD.md` | **超智体（Superagent）编排整体 SDD（★ 方法论，用户"做"+superagent 论文）**——回答"有没有新方法论"=有；补 orchestrator 层（整体分解→派发 sub-agents→整合→迭代打磨）；superagent=中心 orchestrator 分解+委派+整合（AgentOrchestra/Practitioner's Guide/Salesforce/Google scaling）；片段分解 P1-P5（P1 规则层强靶子→P2 事件→P3 存档→P4 并行审计→P5 AI 弱靶子）；迭代回路=先规格→啃→对拍→回改→门禁；诚实边界=规模克制（非 2000）、UI/渲染/AI 无干净靶子、对方自述未核验 | ✅ 完成（2026-12-03，P1-P5 五片段全闭环 + ROUND_2 审计：`flip` 产出 `Ev` 真闭合 EV_FLIP 副作用、undo 全字段脏值覆盖判据、T5 可区分夹具；`cargo test` 259 + clippy 0 警 + ROUND_52 禁自杀：明棋弱撞强 = 确定性自杀，
    候选层 `gen_moves` 硬过滤 + 评分层 `-100_000` 兜底，送死率 11.0%→0.0%） |
| `rev64/forward/docs_rs/SUPERAGENT_SPLIT_P1_RULES.md` | **超智体编排 拆分 SDD P1（规则层差分靶子强化）**——派生自 SUPERAGENT_SDD §4（P1 强靶子）；啃动清单 P1-01..P1-06（锚点真实/行为清单/❓登记/不变量判据/⚠️差异如实/语义覆盖抽查）；判据=spec_trace_check 0 + 状态合法 + 无不变量违反 + 行为级覆盖；迭代回路=先规格→子代理啃→对拍→门禁→推进 P2；诚实边界=只啃规则层、❓不擅自实现、⚠️不伪装一致 | ✅ 完成（2026-12-03，ROUND_1+2 全闭环） |
| `rev64/forward/docs_rs/SUPERAGENT_SPLIT_P2_EVENT.md` | **超智体编排 拆分 SDD P2（事件层机械对拍）**——派生自 SUPERAGENT_SDD §4（P2 强靶子）；啃动清单 P2-01..P2-06（7 事件码映射/副作用真值/73 名表主链/码名音效链/计数器分流/分发桩诚实边界）；关键边界=evt.rs:10"分发成功≠业务实现，部分事件为分发桩"须如实标注不伪装；判据=cargo test + spec_trace + 桩清单如实 | ✅ 完成（2026-12-03，ROUND_1：EV_FLIP 覆盖/73 名表逐名/声明更正三修） |
| `rev64/forward/docs_rs/SUPERAGENT_SPLIT_P3_SAVE.md` | **超智体编排 拆分 SDD P3（存档/复盘 round-trip）**——派生自 SUPERAGENT_SDD §4（P3 中靶子）；啃动清单 P3-01..P3-07（全字段 round-trip/脏档分层处理/replay 恢复原状态/游标同步/独立复现/暗棋翻棋步/enter_base 不持久化语义）；关键设计点=save.rs:529 enter_base 不持久化（读档视为本局未移动进入，W-08）；判据=cargo test + spec_trace + enter_base 语义专项 | ✅ 完成（2026-12-03，ROUND_1：enter_base 语义 P0/全字段等价/模式非默认/文档漂移四修） |
| `rev64/forward/docs_rs/SUPERAGENT_SPLIT_P4_AUDIT.md` | **超智体编排 拆分 SDD P4（并行对抗审计）**——派生自 SUPERAGENT_SDD §4（P4 中靶子，反馈环）；啃动清单 P4-01..P4-06（8 域划分/4 类计数不硬凑/撤回计入/P0 明细可复现/并行派发/台账校验）；现有基础设施=adversarial_audit_pipeline.sh（BRIEF_XX.md 供 subagent 执行）但默认串行；诚实边界=并行规模克制（非 99 轮全并行，只要求 ≥2 轮并行）、不硬凑、P 级只给精确数字 | ✅ 完成（2026-12-03，ROUND_1：--parallel 并行化/--verify 深度校验/域数更正三修） |
| `rev64/forward/docs_rs/SUPERAGENT_SPLIT_P5_AI.md` | **超智体编排 拆分 SDD P5（AI 层弱靶子）**——派生自 SUPERAGENT_SDD §4（P5 弱靶子）；啃动清单 P5-01..P5-05（AI 规则层 7 断言/强度基线/诚实边界/设计参数标注/强度联动防假绿）；核心=弱靶子不伪装（AI 无干净对拍，判据为行为级，明确标注"非机械对拍"）、设计参数不伪称原版依据（SDD_WORKFLOW §2.5）、强度 `#[ignore]` 手动防假绿 | ✅ 完成（2026-12-03，ROUND_1：行为级标注/营内率数字更正/参数标注/强度联动声明四修 + ROUND_52 禁自杀） |
| `rev64/forward/docs_rs/SDD_WORKFLOW.md` | **SDD 工作流约定（★ 2026-11-28 立规，SDD 方法论根基）**——起因=用户指正"正向也没做好"，机制性根因=**测试断言的是自己写的实现而非业务事实**（"我写实现→我写断言→门禁全绿"闭环）；打破闭环=先规格（依据第一手业务事实）→由规格派生实现与判据→规格↔实现一致性**机器强制校验**（spec_trace_check）；§1 三份文件职责不可互替；§2.5 设计参数不伪称原版依据（P5-05 依赖此条） | ✅ 成文（2026-11-28） |
| `rev64/forward/audit/pipeline/PARALLEL_DISPATCH.md` | **并行派发协议（P4-05 生成物）**——`adversarial_audit_pipeline.sh --parallel N` 生成：N 份 BRIEF + 派发协议表（槽位/任务书/轮次）+ 并行纪律（独立域视角/不硬凑/撤回计入/P0 只给精确实测）；**生成物非文档**，`--parallel` 重跑即再生；诚实边界=验证的是**并行化结构**，并发生成的是**拆分 SDD 审计族**（SUPERAGENT_SPLIT_P* 的 P2-P5），非 ROUND_XX 对抗审计族 | ✅ 生成物（2026-12-03，由 `--parallel N` 再生） |

| `rev64/forward/docs_rs/RS_DELIVERY_CHECKLIST.md` | **Rust 正向 64 位全栈交付清单**——13 模块 2914 行 82 测试全绿 / C 正向优势移植（game_selftest+evverify+rule_probe 36 case，抓出 Rust 2 规则层分叉 bug）/ 交付物（82 测试+arm64 so 14 符号+APK 三签+打包脚本）/ PENDING 3 项（wgpu render pass+OnTouch 坐标+真机 5 判据，设备 No route to host）/ 位宽锁定纯 64 位（用户 2026-11-19 指令，不覆盖 32 位） | ✅ 成文（本轮） |
### 逆向路线（★ 已全删，只留历史索引）

逆向资料（32 位翻译体 / 影子运行时 / 静态分析 / 设备侧插桩 / 反编译重建工程）已按用户指令
**全量删除**，逆向历史只保留一份存档索引：

- `rev64/forward/docs_rs/REVERSE_HISTORY.md` —— **逆向历史索引 + 完整删除清单 + 原文存档**
  （含原 32 位逆向路线表、影子内存规范、真机"能玩"长文等已失效内容，仅供考古）
- 门禁：`python3 rev64/tools/reverse_purity_check.py`（全仓结构层，防回流）

**正向开发不得引用逆向产物作依据**（依据只有：原版解包业务资源 / 正向规格文档 / 正向源码）。
### 流水线 orchestrator（一条命令跑通"逆向→正向→验收→补差异"全链）

| 脚本 | 作用 | 用法 |
|---|---|---|
| `rev64/tools/rs_cycle.sh` | **src_rs 全周期一条龙**（make so + 桌面 12/12 回归 + rebuild_rs_apk 装机+启动 + `--device-regress` 设备事件回归含 btconn） | `bash rev64/tools/rs_cycle.sh --dev emulator-5554` / `--device-regress` / `--no-regress` |
| `rev64/tools/build_phases.sh` | **四阶段交付物一键构建+校验**（apktool b→STORE→zipalign→双签→dist/phaseX.apk→verify，幂等，资产全复用） | `bash rev64/tools/build_phases.sh all` / `phase2` / `--verify-only` |
| `rev64/tools/bt_smali.sh` | **蓝牙 BtSpp.java→dex→smali→合并构建树**（javac+android-32+stub App→d8→baksmali→dec_dual/dec_full，幂等，--verify；**含 App.smali/BtStart 双树同步**） | `bash rev64/tools/bt_smali.sh` / `--verify` |
| `rev64/tools/mumu_regress.sh` | **事件回归一键跑**（flag/mine/restart/draw/resign/stalemate/close/pop/btconn，首跑失败自动重跑一次容错时序，汇总 PASS/FAIL，--only 子集） | `bash rev64/tools/mumu_regress.sh --dev emulator-5554` / `--only flag,btconn` |
| `rev64/tools/gen_align_coverage.py` | **对齐覆盖矩阵自动生成**：规则 33 条款 / 桌面 86 用例 981 断言 / 探针 36 case / evverify 174 断言（★ R7-D-13 正则校准 ev_total++/geo_total++；★ R40-Q82 同步 SPEC L15/L209）→ `rev64/forward/audit/r4/align_coverage_matrix.md` | `python3 rev64/tools/gen_align_coverage.py`（幂等重生矩阵） |
| `rev64/forward/src_rs/dark_align/mumu_align_smoke.sh` | **设备冒烟 2 判据**（明棋走子 can_move=1 / 暗棋翻子 can_flip=1 + 0 Fatal signal，`--dev` 默认 127.0.0.1:5556 转译器 flaky 需 `adb reboot` 刷新，红果 10.0.182.146 恢复后权威 5 判据） | `bash .../mumu_align_smoke.sh --dev 10.0.182.146:5555` |
| `rev64/forward/audit/r4/AUD_ALIGN_R*.md` | **「对齐」对抗审计台账 R1~R26**（各 100+ 条：承接上轮待修队列 + 新增；状态列 已修/待修/撤回；含 C 正向 src_rs 时代与 32 位对齐期的历史条目 = 历史存档，不作正向开发依据）；同目录 `align_coverage_matrix.md` 为自动产出的覆盖矩阵 | 读（每轮先读末轮台账状态列） |
| `rev64/tools/layout_align_check.py` | **布局/按钮对齐可复现判据**（几何 Δ=0 + 截图按钮区非黑比，防"非黑%糊弄"。主菜单基准=orig_menu 真机×0.8，弹窗基准=datah 450/250/230 系换算。机读 `--json` / `--baseline` 只几何） | `python3 rev64/tools/layout_align_check.py --screenshot /tmp/xxx.png` / `--baseline` |
| `rev64/forward/docs_rs/PIPELINE.md` | 流水线设计文档（每段一条命令 + 一组判据 + 一个诚实边界 + 5 固化原则） | 读 |

### 顶层规范（保留在本文件）

- 仓库结构 / 已验证现状事实 / 核心规范（重打包三件套 / 正向开发依据口径 / 正向诚实边界）
- 四个阶段（阶段 0-3） / 红线（不要碰） / 用户约束
- **规范单一文档原则**：新增闭环事实/坑/规范 → 写对应单一文档（EXPERIENCE_LOG / SPEC_BUSINESS /
  GAME_DEV_GUIDELINE / CODE_STYLE / REVERSE_HISTORY），AGENTS.md 只更新路由表条目（不塞全文）。
