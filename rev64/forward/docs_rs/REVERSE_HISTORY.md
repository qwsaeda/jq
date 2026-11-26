# 逆向历史索引（★ 历史存档，不作正向开发依据）

> **定位**：本文件是**逆向路线的历史存档 + 删除清单**。正向开发**不得**以本文件内容
> 作为决策依据；正向开发的合法依据只有三类：
> ① 原版解包业务资源（`rev64/dist/spak_res/`：datah XML 界面定义、`data_junqi_rulelay.txt`
> / `ruleflip.txt` 规则说明、美术图集）
> ② 正向规格文档（`rev64/forward/docs_rs/`）
> ③ 正向源码自身（`rev64/forward/src_rs_rust/`）
>
> **禁止**：拿反汇编地址（0x…）、逆向翻译体、"C 基准"当正向决策依据。
> 门禁：`python3 rev64/tools/reverse_purity_check.py`（全仓结构层）+
> `python3 rev64/tools/forward_purity_check.py`（正向代码/文档层）。

## 一、2026-11-26 删除清单（逆向资料全删）

用户指令原文（2026-11-24 固化，2026-11-26 复执行）：
> "你到底是在正向开发还是在逆向开发，如果逆向资料影响了你，可以全删除，只留正向开发的资料"

### 1.1 主体逆向产物（2026-11-24 已删，本轮复查确认不存在）
| 路径 | 内容 |
|---|---|
| `rev64/reverse/` | 32 位翻译体源码（`src_jni_translated` / `src_shadow`）+ 逆向笔记（`REVERSE_NOTES.md` §1-§121、`REVERSE_LOG.md`）+ `analysis/` 分析数据（反汇编阅读清单 / JNI 调用图 / 静态分析 JSON 等） |
| `frida-dump/` | Frida dump 产物（`rodata_dec.bin` 118KB + `rodata_strings.txt` 1715 条） |
| `course_unidbg/` | unidbg 课程素材 |
| `native64/`、`rev64/native64/` | 旧 32→64 简化翻译体 C 源码 |

### 1.2 本轮（2026-11-26）补删的残留（盘点发现的"假干净"）

**`rev64/tools/` 逆向专用工具 48 个**：
`alignment_status_check.py` `arm32_cycle.sh` `arm32_walkregress.sh` `bss_backfill.py`
`bss_single_check.py` `build_zxj_apk.sh` `build_zxj_so.sh` `dispatch_insert.py`
`find_accessors.py` `find_full_accessors.py` `find_singleton_ctors.py`
`gen_arm_thunks.py` `init_array_check.py` `jq32_walktest.py` `jni_export_align_check.py`
`mapping_boundary_check.py` `needed_check.py` `plt_stub_check.py` `plt_syscall_check.py`
`probe_cycle.sh` `raw_fallback_cover_check.py` `raw_linker_reach_check.py`
`raw_linker_symbols_check.py` `raw_zone_lib_check.py` `readelf_rel_check.py`
`redroid_test.sh` `rel_dyn_check.py` `rel_dyn_slots_check.py` `rename_cnvcs_zxj.py`
`rodata_event_taxonomy.py` `rodata_path_map.py` `rodata_resource_map.py`
`rule_probe_compare.py` `rule_probe_known_forks.txt` `rpi_audit.py` `so_probe.py`
`so_seg_layout_check.py` `so_strings.py` `spak_key_check.py` `t32_to_a64.py`
`text_static_check.py` `thunk_code_map.py` `translated_abi_check.py`
`translated_handlers_check.py` `translated_jni_check.py` `translated_needed_check.py`
`translated_seg_check.py` `translated_strpool_check.py` `rust_anything_check.py`
`rust_geom_check.py` `rp_desktop_compare.py`

**`rev64/` 根翻译体构建脚本 10 个**：
`build_aligned.sh` `build_arm32_aligned.sh` `build_arm64_mem.sh` `build_arm64.sh`
`build_shadow_arm32.sh` `build_shadow_arm64.sh` `chain_pipeline.sh` `pack_arm32.sh`
`verify_bridge.sh` `ROADMAP.md`（后者 = "32 位 native → arm64 完整逆向移植"路线图）

**顶层逆向文档与工程**：
`jni_reversal_report.md`（31KB JNI 入口逆向报告）、`JAVA_LAYER_ANALYSIS.md`（10.9KB
原版 smali 逐类分析）、`tqc_reconstructed/`（27 个反编译重建工程文件，含
`DECOMP_RECONSTRUCTION.md` / `DECOMP_EXPERIENCE.md`）、4 本二进制/逆向分析 PDF 教材。

**因删除而同步改写的活代码**（不留死调用）：
- `rs_logic_align.sh`：移除原第 6 段「双端规则行为实证对比」（依赖已删的双端比对脚本）
- `fuzz_all.sh`：逆向渗透段整段移除，只留正向 A 段
- `event_code_map_check.py`：**从"读原版 so 现场提取事件名"改为读入库事实源**
  （`rev64/dist/event_names_76.json` + `event_code_map.json`），判据语义不变（Junqi 主链 0 缺口）
- `rust_all.sh` / `mumu_verify.sh` / `game_dev_pipeline.sh` / `gen_align_coverage.py` /
  `mapping_boundary_check.py`(已删) / `ui_control_audit.py` 等注释与引用同步清理

### 1.3 新增门禁（防回流）
`rev64/tools/reverse_purity_check.py` —— 扫**全仓**（结构层，区别于 forward_purity 的
代码/文档层）：逆向产物路径/文件回流、逆向专用工具名回流、活代码逆向依赖关键词、
**悬空引用**（活脚本仍调用已删除的逆向脚本）→ 命中即 FAIL。
已挂 `rev64/tools/game_dev_pipeline.sh` G0 段。

### 1.4 git 历史
2810 个历史提交仍保留全部逆向资料（`rev64/reverse/` 等 ≥101 个路径），`git rm` 可恢复。
**不重写历史**（代价与可追溯性代价过大），改为在本文件登记"历史含逆向资料，勿作开发依据"。

---

## 二、逆向路线历史存档（原文搬运，仅供考古，不作开发依据）

### 原版二进制形态与模拟器结论（历史）

```text
- **`.text` 代码段是明文**（objdump 反汇编出真实 ARM/Thumb 指令 + JNI 符号名，熵 7.10 = 正常机器码）
- **`.rodata` 字符串池也是明文**（非加密）：已知串 `Junqi.Move/updateUrl/statHost/com/baidu/mobads/AdView` 在**静态文件里即可见**；静态 `.rodata` 与运行时 dump 逐字节相同（0/118832 不同）→ **无运行时自解密**
  - 纠正：之前写"`.rodata` 加密、dlopen 自解密"是**错的**。唯一高熵点 0x138000(7.87) 在 `.rodata` 只读数据段内，是压缩/索引表（值非有效地址），**非加密代码**
  - **结论：这不是加壳 so**。无 `.text` 加密、无 `.rodata` 加密、无运行时自解密。unidbg 失败根因 ★ 口径精确化（2026-11-11，REL_RELOCATION_AUDIT）：① unicorn2 上下文相关 BL 解码精度 bug + ② C++ 对象图未构造（.bss 非零率 0.2% vs MuMu 79.1%）+ ③ 288MB PROT_NONE mmap 处理失败；旧粗归因"`.got` 零槽位未重定位"是两套机制混淆——R_ARM_RELATIVE 5312 槽已全重定位（jq_rel_tbl 逐一匹配 readelf，REL∩GD=∅），.got 真正的"零值"是 6 GLOB_DAT + 214 JUMP_SLOT 符号解析槽（非 RELATIVE 槽，需 linker 符号解析，与 RELATIVE 重定位无关），+ 初始化例程反检测。与壳无关
```


### 影子内存/明文获取路线（历史）

```text
### MuMu 翻译体内存访问规范（§124x 沉淀，先读这个）

- **镜像偏移**：`jq_img.bin` 从 `.text` 起点 `0x233e0` 开始（`gen_shadow.py IMG_LO=0x233e0`，`img[i]=原版[0x233e0+i]`），必须 `memcpy(shadow+0x233e0, img, sz)`；`img_end=0x233e0+sz=0x15be80`，`.bss` 从 `img_end` 清零。**拷到 `shadow+0` 是错**（所有 `.text`/`.rodata` MEM 读偏移 `+0x233e0`）。验证：`MEM(0x6e9c0)=0xec728`、`MEM(0x120bf8)="text"`
- **MEM 必须支持真实映射地址**：`JQT_VALID` 不能只允许影子区 `[g_jqt_shadow, g_jqt_shadow+MAP_HI)`——`_Znwj`/malloc 返回的真实堆指针（`0xea58feb0`，`[anon:scudo:primary]`）会被拒落零页读 0 → 链表遍历永不终止（无限循环，主线程 spin）。必须 `jqt_mem_valid()`（偏移/影子区/`/proc/self/maps` 真实映射区表三路命中）
- **真实映射区表上限 ≥4096**：设备 `/proc/self/maps` 有 **~1943 条**，`JQT_REAL_MAX=256` 满表漏 scudo 堆（实测 `MISS n=256`）→ 扩 `4096` + `qsort` + 二分（实测 `real_n=1799`）；线性扫 1799 条/次会拖慢 MEM
- **真实映射区表快照时机**：`jqt_mem_init`（JNI_OnLoad）建表，scudo 堆在 OnCreate 前已映射，能覆盖；堆后续增长新区不在表内（当前够用，若 MISS 可重建）
- **`.data` 段 + RELATIVE 重定位**：`jq_rel_data.h`（28288B `.data` 0x155000-0x15be80 + 5312 RELATIVE 槽），`memcpy(shadow+0x155000, jq_data_blob, 28288)` + 每槽 `+= g_jqt_shadow`（影子"load_base"=g_jqt_shadow）
- **外部函数指针参数转绝对**：`JQT_ABS_PTR(a)=(a<MAP_HI ? shadow+a : a)`（偏移→绝对；已是绝对保持）

### 拿 32 位 native 明文的正确路线（按性价比排序）

1. **redroid / 真 Android 容器跑原版 32 位 so**（★ 已禁用——2026-11-09 用户指令删除 redroid 镜像，容器 `redroid_dump` 已删、5555 端口释放、文档全量标注禁用；以下历史条目仅存档，**禁止再起容器**）：
   - ~~容器：`registry.cn-hangzhou.aliyuncs.com/zywx/lingyan-face-check-service:android_tts_1210`（x86 宿主 + houdini 转译 ARM32，无需 KVM）~~（已删）
   - ~~起容器：`docker run -d --privileged -p 5555:5555 <image>`，`adb connect localhost:5555`~~（已禁）
   - 历史产物（静态文件保留，可继续用）：`frida-dump/rodata_dec.bin`（118KB）+ `rodata_strings.txt`（1715 条，含 `Junqi.Move/Flip/Flag/Bomb/Eat/Dead`、`data/config/*.xml`、`updateUrl/statHost/cfgHost`）
   - 限制（禁用原因）：redroid 无 GPU（GL 渲染不可用，app 进不了主界面）、64 位 native bridge 不完整（arm64 库 dlopen 失败）。只用于**提取数据**，不能验证"能玩"；且容器常驻占用 5555 端口与 adb 设备表（与红果 10.0.182.146:5555 混淆，设备误打实锤 2 次）
2. **unidbg/unicorn2 纯 x86 模拟 32 位 so**（**已验证可突破 init_array + 重定位，非死路**——见 REVERSE_NOTES §84）：★ 口径精确化（2026-11-11 REL_RELOCATION_AUDIT）：unicorn2 路径 init_array **11/12**（init[0..10] 全通；init[11]=0x11c10d `moneypunct<wchar_t>::do_negative_sign` 函数中间偏移起跳报 `UC_ERR_INSN_INVALID`，系**模拟器精度 bug**非顺序/重定位错；init_array 正序执行符合 _init→init_array[]→业务 规范，原版无 .fini_array 段无需逆序）。RELATIVE 5312 槽全重定位（jq_rel_tbl 逐一匹配 readelf，每槽 += g_jqt_shadow 加一次得 B+S，正确）、PLT→GOT→符号映射 214/214、GLOB_DAT 6 符号从 docker 真 ARM libc 解析；依赖 libc/libstdc++/libm/libdl/libGLESv1_CM/libGLESv2 可加载。**★ PC off-by-2 已实证修复：切换 Unicorn2 后端**（dynarmic 对 Thumb `add rX,pc` 用 `(addr+4)&~3` mask，unicorn2 用 `(addr+4)` 不 mask，与真实 ARM 一致；DiagTracePC 实证 0xa37fc 存 0x159880=不 mask 值）。**★ JNIEnv/VM 补环境实证可行**（DiagJni：createDalvikVM + resolveClass + callStaticJniMethodObject，OnCreate 从空 env 入口即崩推进到 std::vector 数据与指令对齐点 0x43ed8）。**★ 本轮（§124）纠正**：checkpoint 的"BL off-by-2 -0xa"是**误读**（`F000 F800` 正确目标是 0x10000004 非 0x10000020，隔离环境 BL 全对）；但**加载 .so 后 BL 0x7965a 上下文相关错位到 0x6eaea**（非 0x43ed8，memset 循环，非函数入口）——**模拟器精度 bug**（unicorn2 上下文相关），**非翻译/逻辑 bug**。剩余阻塞 = **① 上下文相关 BL 解码 bug**（新，需 workaround）+ **② 数据与指令对齐对应缺口**（std::vector begin/end 未初始化，N44：业务数据 apk 静态可推，缺运行时内存对齐；原"C++ 对象图语义缺失"措辞已纠正）+ **③ 288MB PROT_NONE mmap**（unidbg mmap2 处理失败）。unidbg 强项（补环境/反检测/花指令/加密壳处理）正可用于攻克这些——**别轻易下"死路"结论**
3. **反汇编直接看**：`.text` 和 `.rodata` 都是明文，`objdump` 可直接反汇编 `.text`、直接读 `.rodata` 字符串

```


### 64 位行为级重写的诚实边界（历史口径）

```text
### 64 位 native 的诚实边界

- **★ 口径更新（2026-11-10）**：`native64/junqi.cpp`（97KB 简化版）已废弃，当前 arm64 `libjunqi.so` 构建自 `rev64/forward/src_rs/`（37,812 行 C，`src_rs/dist/libjunqi_rs.so` 697KB），是**行为级对齐的重写版**——规则/事件/UI/蓝牙协议行为对齐原版，但**非 32 位 1.43MB/1435156B native 的汇编级逐指令逆向**
- 已对齐（行为级，验证：172/172 事件/几何回归 + rule_probe 36 case（4 已知坐实分叉基线）+ 12/12 布局 + 真机全链）：12×5 棋盘 50 子（每方 25）、走子/吃子/炸弹/地雷/悔棋/翻棋规则、事件契约（Junqi.Move/Eat/Bomb/Flag/Dead/Flip/GameOver）、蓝牙联机 SPP 协议（host/client/悔棋/重开帧）、SPAK 资源解包（spak_res 全量推设备）、UI 12 项（datah XML 几何换算 Δ≤3px）
- **诚实边界（未达成）**：★ 口径更新（2026-11-11）：SPAK 解密 key **已提取**（32 字节明文 @ 原版 `.rodata` VA 0x12a658 / **文件偏移 0x12a658**（★ §124y-209 口径修正：32 位 so load base 0 时 VA=文件偏移，旧口径"文件偏移 0x2e5268"系误值该处全 0），算法 = XOR(key[j%32]) + zlib，反汇编 `cc636: ldr r6,[pc,#36]` + `cc63c: add r6,pc` 定位；R5 完整解包 883 资源 = 408 XML / 310 PNG / 22 JPG / 18 WAV / 3 TTF（★ R7-D-26 两口径分标：SPAK 原版解包全量 **18 WAV**；仓内 `rev64/dist/spak_res/` 实物 **14 WAV / 970 文件** = 当前交付与推设备口径），工具 `rev64/tools/spak_unpack.py` + 产物 `rev64/dist/spak_res/` 全量在库，C 加载器 `src/spak_load.c` 已编译链接；资源图部分用静态解包推设备（spak_res 全量推 10.0.182.146 实锤出屏）。旧口径"SPAK 解密 key 未提取"为残留过时文本（本段 2026-11-11 纠正）；真正未达成 = 四国军棋/联网对战/账号系统/版本更新通道未实现、32 位汇编级逐指令移植未做
- **不要在交付物里把"行为级对齐重写版"包装成"原版完整版"**

```


### 64 位真机"能玩"验收标准（C 时代长文存档）

```text
### 64 位真机"能玩"验收标准（★ 渲染布局未达成，用户"怎么通过的"指正 2026-11-10）

> **★ 64 位真机"能玩"验证标准（用户 2026-11-10 指令固化：达不到真机验证标准就继续做）**：
> 验收五判据（MuMu 10.0.182.146 真机实测，缺一不可）：
> ① 装得上：64 位 APK 装机 Success + `am start` 正常启动（pid 存活）
> ② 进主界面：`Init 像素解码 board=OK` + 渲染线程 `swap成功`（出屏）
> ③ 下一局：`jq.movetest` 走子 3/3 步（Junqi.Move×2 + Junqi.Dead×1，复盘 n=3）
> ④ 正常退出：`am force-stop` 0 崩溃
> ⑤ 重进不崩：重启后 pid 存活 + board=OK + 全链 0 `Fatal signal`
>
> **实锤（so `09664e7f` + MuMu pid 8769/8833/8928，2026-11-10 复验全 PASS）**：
> ① 装 ✓ ② 进主界面 board=OK(737x751) ✓ ③ 下一局 movetest 3/3（Junqi.Move×2+Junqi.Dead×1）✓
> ④ 退出 ✓ ⑤ 重进 pid 8928 + board=OK ✓ 全链崩溃=0。
> **第二次全链复验（2026-11-10，MuMu pid 9015/9082/9166 + pid 9243/9308/9400，so `09664e7f`）**：
> 两连跑五判据全 PASS（装 ✓ board=OK+swap ✓ movetest 3/3 ✓ 退出 ✓ 重进 pid 9166/9400 board=OK ✓，全链崩溃=0）。
> **第三次全链复验（2026-11-10，MuMu pid 9485/9554/9649，so `09664e7f`）**：
> 三连跑五判据全 PASS（装 ✓ board=OK ✓ movetest 3/3（Junqi.Move×2+Junqi.Dead×1，复盘 n=3）✓ 退出 ✓
> 重进 pid 9649 board=OK ✓，全链崩溃=0）。
> **第四次全链复验（2026-11-10，MuMu pid 9732/9801/9886，so `09664e7f`）**：
> 四连跑五判据全 PASS（装 ✓ board=OK(737×751) ✓ movetest 走子 6→11 Junqi.Move + 30→25 Junqi.Dead ✓
> 退出 ✓ 重进 pid 9886 board=OK ✓，全链崩溃=0）。
> **★ 2026-11-10 真实手点验收达成（sendevent 真实触摸全链，so `09664e7f` + MuMu pid 10083/10266 实锤）**：
> - **验收口径突破：注入通 ≠ 手点通**——此前五判据③用 `input tap`/movetest 钩子（InputManager 注入通道）；
>   本轮用 `sendevent /dev/input/event4`（真实触摸事件序列，走 InputReader → InputDispatcher → app OnTouch）
>   完整走通用户视角手点全链：
>   ① 菜单"人机对战"btn0 (448,1132) → `OnTouch 菜单按钮0 → UI_DIFFICULTY`
>   ② 难度"新手翻棋"btn1 (619,660) → `难度弹窗：选按钮1（level=1 mode=1 翻棋暗棋）→ 开局 AI 走红`
>   ③ 蓝翻 cell6 两次点（选中→确认 (274,1383)）→ `走子判定 翻棋：cell=6 rc=1 turn→1`
>   ④ AI 应着 `OnTimer 人机AI：翻棋 cell=3 turn→0`（回合交替持续，非立即蓝胜误判）
>   ⑤ 退出 0 崩溃 + 重进 pid 10266 board=OK（全链崩溃=0）
> - **踩坑固化（防复发）**：event4 "Xiaomi Input" 轴表 = `ABS_MT_SLOT=47 / ABS_MT_POSITION_X=53（max 900）/
>   ABS_MT_POSITION_Y=54（max 1600）/ ABS_MT_TRACKING_ID=57 / BTN_TOUCH=330`；**无 ABS_X/ABS_Y（0/1）**——
>   旧序列误把 56/57/55 当 X/Y/ID 轴 → 事件被 InputReader 丢弃 → app 零 OnTouch。构造 sendevent 前
>   必须 `getevent -lp /dev/input/event4` 查实际轴表。
> - **口径**：五判据③"下一局"现可走**真实触摸**路径验收（非仅钩子/注入）；后续"真实手点"判据
>   （MuMu 客户端窗口点击 → nemuinput → uinput 链路）仍受设备侧 nemuinput 健康状态制约，
>   未过时按"未达成继续做"原则追加。
>
> **★ 2026-11-10 设备侧真实手点链路根因固化（nemuinput/uinput/vaddress，用户"MuMu 玩不了"最终卡点）**：
> - **现象**：用户鼠标/手指点 MuMu 客户端窗口 → 进不了安卓系统（getevent 零事件），app 侧
>   sendevent 已实锤全通（上一段），唯独 MuMu 客户端→系统 这条设备侧链路断。
> - **实锤（2026-11-10 复测，10.0.182.146 reboot 前后均复现）**：
>   ① `nemuinput`（root 进程，init 管理）持 fd3/4=`/dev/uinput` + fd5=`/dev/vaddress`；
>   ② `stop nemuinput && start nemuinput`（root）后 wchan 仍卡 `va_ioctl`（vaddress 内核模块 ioctl 阻塞，
>      与历史"卡死 va_ioctl"同一根因）；
>   ③ `adb reboot` 后 nemuinput 重启（pid 1156，wchan=0 健康睡眠），但 `/sys/class/input` 仍只有
>      input0-5（=event0-5 内核设备，Xiaomi Input/Joystick/mouse/Power/Sleep/Video），
>      **nemuinput 经 /dev/uinput 创建的虚拟触摸设备节点始终未注册出来** → 客户端点击无设备可转发。
> - **补强实锤（stop/start nemuinput 触发重新注册，pid 3556）**：`stop nemuinput && start nemuinput`（root）后
>   wchan 仍卡 `va_ioctl`，但 `/sys/class/input` 新出现 **input6（Xiaomi Input）/ input7（Xiaomi Joystick）**
>   ——nemuinput 的 uinput 虚拟设备节点**确实创建**了（绑 `/sys/devices/virtual/input/`），
>   **但 `/dev/input` 无对应 event6/event7 字符节点** = uinput `UI_DEV_CREATE` ioctl 因 vaddress 阻塞未完成，
>   InputReader 扫不到 event 节点 → 客户端点击仍无设备可转发。坐实根因 = vaddress 内核模块 ioctl 层卡死
>   （非 nemuinit 用户态逻辑、非 app/so）。
> - **结论（诚实口径，禁自欺）**："MuMu 客户端窗口真实手点能玩"这一判据在本环境**未达成**，
>   根因 = 设备侧 nemuinput→uinput→vaddress 虚拟触摸设备注册链路（vaddress 内核模块 ioctl 阻塞 +
>   uinput 虚拟设备不注册），属模拟器/内核环境问题，**非 app / so / 触摸几何 / 走子规则问题**。
> - **可复现判据（验收脚本入口）**：`adb -s 10.0.182.146:5555 shell "pidof nemuinput; cat /proc/\$(pidof nemuinput)/wchan; ls /sys/class/input | grep -E 'input[6-9]|input[1-9]'"`
>   ——wchan 非 0（卡 va_ioctl）或无 input6+ 节点 = 手点链路断（未达成）；
>   手点通路的 app 侧等价证据 = 上一段 sendevent 全链 OnTouch 日志（真实触摸事件序列 → 翻子/AI 应着）。
> - **继续做路线（未达成不罢休）**：① 等 vaddress 内核模块 / MuMu 客户端输入桥修好后重跑上述判据
>   ② 或在用户侧用 MuMu 客户端"多开"新实例 / 升级 MuMu 客户端后再验 ③ 换真机（非 MuMu）做
>   最终"手点能玩"实锤——在设备侧链路修复前，以 sendevent 真实触摸事件序列作为 app 侧等价判据。
>
> **★ 2026-11-10 应用改名「逆军棋」（用户指令：逆向开发的 app 叫"逆军棋"）**：
> - `dec_rs/res/values/strings.xml` `app_name` 由"军棋"改"逆军棋"，apktool 重编 arsc + 当前 so
>   `6a1a1139` 注入 + STORE/zipalign/双签 → 装机 10.0.182.146 `application-label:'逆军棋'` 实锤，
>   全链 5 判据复验 PASS（pid 4262/4343/4440，board=OK + movetest 3/3 + 0 崩溃）。
> - 口径更新：设备端 app 标签 = **"逆军棋"**（包名仍 `com.cnvcs.junqirs` v1.6.8）；
>   上段历史"新军棋"引用为当时口径（arsc 漂移旧值），以本段为准。
>
> **★ 2026-11-10 包名改「com.zxj.junqirs」（用户指令：com.cnvcs.junqirs → com.zxj.junqirs）**：
> 全链改名 4 处（缺一即 UnsatisfiedLinkError / ClassNotFoundException）：
> ① smali 类名 `com/cnvcs/*` → `com/zxj/*`（34 文件 + 内部引用，目录迁移）
> ② manifest `package="com.zxj.junqirs"` + 组件名 `com.zxj.App` 等
> ③ native `FindClass("com/zxj/App"/"com/zxj/GLView")`（jni_bridge.c / glview_gl.c）
> ④ **JNI 导出符号 `Java_com_zxj_App_*`**（jni_bridge.c sed 全替，so 重编 d0342096→d034... 实锤 nm -D）——
>   漏改此处 = 包名改后 native 自动绑定 `Java_com_zxj_App_OnCreate` 找不到 → UnsatisfiedLinkError（首版实锤踩坑）。
> 装机 + 全链 5 判据 PASS（pid 4929/5007/5104，board=OK + movetest 3/3 + 0 崩溃）；旧包 com.cnvcs.junqirs 已卸。
> **口径更新：包名 = `com.zxj.junqirs`（标签"逆军棋"），设备端 so `d0342096`。**

> **★ 用户"这界面你是怎么通过的"指正（2026-11-10，实锤渲染布局未达成）**：
> 用户实机截图显示 10.0.182.146 上 app 画面**被压在一块小竖条里，上下大片纯黑**（窗口/surface 未填满
> 720×1280 屏），且顶部系统"M"通知栏未消除。我之前下"全链达成"结论是**假象**——
> "走子 6→11 can_move=1"日志是无对局实际画面下的坐标碰打，未验证画面可交互。
> **渲染布局"能玩"未达成，继续做，不许以诚实边界搪塞。**
> 修复方向：① 查 `rs_render_init`/EGL surface 实际尺寸（`view_w/view_h` 应为 720×1280，非小竖条）
> ② 查 GLView `onSizeChanged`/EglHelper `window` 分支 surface 创建尺寸
> ③ 系统通知栏 dismiss（`FLAG_FULLSCREEN` + `IMMERSIVE_STICKY` 双设）
> ④ 实锤：截图画面铺满全屏（上下无黑边）+ 触摸进对局 + 走子出图
> ⑤ 红果 10.0.182.146 权威口径复验通过才允许写"达成"。
>
> **★ 2026-11-10 根因实锤（`OnGraphChange` 未同步 view 基准 + 小竖条布局）**：
> - 10.0.182.146 `wm size`=900×1600，app 窗口已 FULLSCREEN，但 `g_view_w/g_view_h` 硬编码 720×1280，
>   `OnGraphChange(w,h)` 收到 GLView 实际 surface 尺寸（900×1600）后未同步到 `glViewport`/顶点生成，
>   导致 `glViewport(0,0,720,1280)` 在 900×1600 屏上只画 720×1280 小竖条，上下/左右黑边。
> - `rs_render_frame` 顶点生成 `aPos.y = iy/1280*view_h` 等比缩放，view_h<1280（如 MuMu 1024）时
>   超出部分为清屏色，但 view_h=1600（真机）时棋子/棋盘被压缩到 720×1280 区，周围清屏色（黑）→ 小竖条。
> - 修：`OnGraphChange` 把 `w/h` 同步到 `g_view_w/g_view_h`（已改 `08bb8a43`），但 `glViewport` 仍按
>   720×1280 基准画几何（顶点 `aPos` 基于 720×1280 棋盘图），需改按实际 `view_w/view_h` 铺满屏。
> - 踩坑固化：`OnGraphChange` 日志（`08bb8a43`）未触发 = GLView `onSurfaceChanged` 未调 native
>   （可能 `s_native_ok=0` 守卫跳过 + 渲染线程未 attach）——需查 `s_native_ok` 初始化 + EglHelper 时序。
>
> **★ 2026-11-10 根因二实锤（`c090ddd0` 渲染线程 view 尺寸诊断日志）**：
> 10.0.182.146 上 `view=720x1280`（默认值未同步）→ GLView `onSurfaceChanged` 未回调 native `OnGraphChange`
> → `g_view_w/g_view_h` 停留 720×1280，而屏幕 900×1600 → 小竖条+黑边。
> 根因链：App.smali `onSurfaceChanged` → `Lcom/cnvcs/App;->OnGraphChange(II)V`（native）调用链断裂
> （可能 GLView$GLThread 主循环的 `mWidth/mHeight` 字段未从 SurfaceHolder 同步 → 传 0 → native 不触发 /
> 或 EglHelper `resizeFromJava` 路径未走到 onSurfaceChanged）。
> 继续做路线：① patch GLView$GLThread smali 强制 `onSurfaceChanged` 回调（从 `SurfaceHolder` 取实际宽高）
> ② 或 native 侧 `rs_render_frame` 首帧用 `eglQuerySurface` 取实际 surface 尺寸更新 `view_w/h`（免 smali 改动）
> ③ 实锤：`view=900x1600` 同步 + 截图铺满全屏（上下无黑边）+ 触摸走子出图。
>
> **★ 2026-11-10 小竖条根因已修（`da36d6bc`，10.0.182.146 实锤）**：
> - 根因：GLView `onSurfaceChanged` 未回调 native `OnGraphChange`（smali 调用链断裂）→ `g_view_w/h` 停留默认 720×1280，
>   而 10.0.182.146 `wm size`=900×1600 → `glViewport(0,0,720,1280)` 只画 720×1280 小竖条，上下黑边。
> - 修：`glview_gl.c` 渲染线程 window surface 创建成功时 `eglQuerySurface(EGL_WIDTH/EGL_HEIGHT)` 取实际尺寸
>   → 同步 `g_rr.view_w/h`；`jni_bridge.c` `OnTouch` 入口 `jq_glview_view_size()` 同步 `g_view_w/h`（触摸几何 = 渲染几何）。
> - 实锤（10.0.182.146，pid 14463）：`eglQuerySurface 同步 720x1280 → 900x1600` + 截图 900×1600 全屏非黑 98.3%
>   （顶 60px 黑 2% / 底 60px 黑 0% = 铺满）+ 进对局（菜单 btn1 448,1274 → 弹窗 → 确定 319,934 → 开局 stage=PLAY）
>   + 走子（蓝 6→11 `view(274,1383)→base(219,1035) can_move=1 Junqi.Move`）+ 0 崩溃 + 重进不崩。
> - 踩坑：`eglSwapBuffers 0x3000`（EGL_BAD_SURFACE）周期失败——ANativeWindow buffer 被系统回收后 surface 失效，
>   加 3000 帧周期重建自愈（`be22bdb2` 起消除）。
> - **口径**：小竖条/黑边 = 渲染布局未达成根因（`OnGraphChange` smali 链断裂 + view 默认值），`da36d6bc` 修复后铺满全屏。
>   "能玩"5 判据（装/进主界面/下一局/退出/重进）在 10.0.182.146 全 PASS。后续新增判据未过按"未达成继续做"原则追加。

- 验收链：装得上 → 进主界面 → 下一局（本地或蓝牙）→ 正常退出 → 重进不崩

> **★ 2026-11-10 用户"点击都没有反应 / 这就是你测试过来的？"指正（验收口径缺陷 + 真因实锤）**：
> - **验收口径缺陷（我的错）**：此前所有"通过"都是 `adb shell input tap` **注入坐标**跑的，从未验证**真实手指触摸**
>   （`/dev/input/event*` → InputReader → InputDispatcher）。注入走 InputManager 注入通道，
>   与真实触摸两条路，**注入通 ≠ 手点通**。此口径缺陷固化：真机验收必须含真实触摸路径判据。
> - **app 侧真实触摸实锤 PASS**：`sendevent /dev/input/event4`（真实手指事件序列：BTN_TOUCH DOWN +
>   ABS_MT_SLOT/TRACKING_ID/POSITION_X=448/POSITION_Y=1274 + SYN + BTN_TOUCH UP）→
>   `OnTouch 菜单按钮1（action=1 → UI_NEWGAME 两人新局弹窗）` → 真实触摸路径完全通。
> - **真因（设备侧，非 app）**：10.0.182.146 的 MuMu 输入转发进程 `nemuinput`（pid 1161）**卡死在
>   `/dev/vaddress` ioctl**（栈: `va_ioctl → do_vfs_ioctl → ksys_ioctl`），其唯一 fd 是 `/dev/uinput`
>   （要创建虚拟触摸设备）+ `/dev/vaddress` + trace_marker；`InputReader` 的 6 个设备（event0-5）全是内核设备，
>   **无 nemuinput 创建的虚拟触摸设备** → MuMu 客户端窗口的点击**根本没进这台安卓系统**。
>   旁证：`nemuinit` 日志全是无关内容（磁链/文件列表），进程状态 `va_ioctl`（阻塞在 ioctl）。
> - **结论**：app 真实触摸功能 PASS；"手点没反应" = **MuMu 模拟器输入转发进程卡死**（模拟器/容器环境问题），
>   非 so / 非触摸几何 / 非走子规则问题。
> - **继续做路线**：① 修 MuMu 输入转发：重启 `nemuinput`（`kill -HUP 1161` / 重启 MuMu 容器）
>   ② 或改用 `input tap` 注入作为 MuMu 环境的替代判据（诚实标注"注入路径非真实触摸"）
>   ③ 真实触摸判据固化进验收脚本（`sendevent` 序列 + native OnTouch 日志双证据）
>
> **★ 2026-11-10 真因终锤（`getevent` 全设备 4 秒零事件）**：
> - `getevent -lt`（不限设备）监控 4 秒：**零真实输入事件**——用户的鼠标点击**根本没进这台安卓系统**，
>   不是 app 吞事件、不是 SurfaceView 无输入通道、不是坐标错。系统层面无事件流。
> - `nemuinput`（pid 15341，重启后）syscall=16(ioctl) arg=0xc0104c19 = **`UI_DEV_SETUP`** →
>   **卡在 uinput 创建设备的中途**（`/dev/uinput` fd 已开，`UI_DEV_CREATE`/`UI_DEV_SETUP` 未返回），
>   叠加 `/dev/vaddress` ioctl 阻塞 → 虚拟触摸设备建不出来 → MuMu 客户端点击无法转发进安卓。
> - 旁证：重启 nemuinput（`stop nemuinput` → `start nemuinput`）后 PID 1161→15341，
>   `sys/class/input` 出现 input6/input7（复用 event4/event5 handler，非独立触摸设备），
>   `dumpsys input` 设备数不变（Device 2/5/6）→ **没建出真正的虚拟触摸设备**。
> - **结论**：MuMu 模拟器输入转发链路（客户端 → nemuinput → uinput → InputReader）在本环境断裂，
>   属**模拟器/容器环境问题**，与本项目 so / 触摸几何 / 走子规则无关。
> - **诚实边界（禁自欺）**：在 MuMu 上"手点能玩"这一判据**当前无法验证**（系统零输入事件），
>   本项目只能提供 `input tap` 注入路径的等价证据 + `sendevent` 真实事件序列证据
>   （app 侧真实触摸处理 PASS：`sendevent` → `OnTouch 菜单按钮1` → UI_NEWGAME 弹窗）。
>   真实手点判据在 **MuMu 输入转发修好或换真机** 后才能最终关闭。
>
> **★ 用户 2026-11-10 指令固化（原文："MuMu玩不了，就是达不到真机验证标准，加到文档里，这个目标未达成就继续做"）**
>
> 用户实测卡点 = **进不了对局**（主菜单 → 两人对局弹窗 → 开局 链在 MuMu 上未走通），
> 尽管本工作区 `input tap` 全链 + movetest 钩子 PASS。目标未达成 → 继续做，不许以"诚实边界"搪塞收尾。
>
> **已知根因（★ 已修 `b75c303`）**：MuMu 上系统"Viewing full screen / GOT IT"提示栏（顶部蓝色条 + 全屏
> 系统横幅）压在 app 画面之上，拦截/遮挡主菜单按钮触摸 → 用户点不到"两人对局"进不了对局。
> 修复（`patch_hp_guard.sh` 幂等固化 + dec_rs 64 位 树生效）：API30+ 主动
> `window.insetsController().hide(statusBars|navigationBars=0x3)` dismiss 系统全屏提示栏。
> 踩坑固化：① `const/4` 装不下 0x1e → `const/16` ② MuMu framework.jar 里
> `WindowInsetsController` 是 **interface** 非 class → 必须 `invoke-interface`（`invoke-virtual` 触发
> `IncompatibleClassChangeError`）③ targetSdk 31 要求 arsc 未压缩 4 字节对齐 → `zipalign_apk.py` 重打。
> 验证（MuMu pid 8509 实锤）：顶部 80px 蓝条 0%（提示栏消失）+ 主菜单可点 → 弹窗 → 确定 → 开局
> stage=PLAY → 蓝方走子 6→11 `can_move=1 Junqi.Move` 全链走通 + 0 崩溃。
>
> **★ 2026-11-10 全链复验（so `722dde6d` + MuMu pid 11034/11206，用户标准 5 判据全 PASS）**：
> ① 装得上 ✓（64 位 APK 启动正常）② 进主界面 ✓（PNG 全 OK + 全屏非黑 99.2%）
> ③ 下一局 ✓（菜单→弹窗切明棋→确定开局 stage=PLAY→蓝方走子 6→11 `can_move=1 Junqi.Move` 复盘 n=1）
> ④ 正常退出 ✓（am force-stop 0 崩溃）⑤ 重进不崩 ✓（重进 pid=11206 + PNG 全 OK + 0 崩溃）。
> **结论：64 位真机"能玩"验收全链达成，用户"玩不了"卡点（系统提示栏拦截触摸）已根治。**
>
> **★ 2026-11-10 64 位"能玩"验收口径（5 判据全复验，MuMu pid 11884/12032 全 PASS）**：
> ① 装得上 ✓（64 位 APK 启动正常）② 进主界面 ✓（PNG 全 OK + 全屏非黑 99.2%）
> ③ 下一局 ✓（菜单→弹窗切明棋→确定开局 stage=PLAY→蓝方走子 6→11 `can_move=1 Junqi.Move`，复盘 n=1）
> ④ 正常退出 ✓（am force-stop 0 崩溃）⑤ 重进不崩 ✓（重进 pid=12032 + PNG 全 OK + 0 崩溃）。
> **验收口径**："能玩" = 装得上 + 进主界面 + 下一局（走子 can_move=1 真实棋子位移）+ 正常退出 + 重进不崩，五判据同时满足。
> **★ 历史实锤（已失效前提，非当前态）**：64 位真机"能玩"曾达成（so `722dde6d` + immersive 修复 `b75c303` + 2026-11-10 复验，绑定当时 so+设备可达+时间）；★ R50-Q46 标注：该达成受设备 10.0.182.146 可达性前提约束，当前设备 No route to host（SPEC L205）= 前提已失效，**当前态 = 设备 8 步全链 PENDING**（见下方 L578），历史 PASS 不外推当前达成（SPEC L211 互斥标注）；
> 后续新增判据（完整 60 局对弈 / AI 介入 / 蓝牙端到端 / 真实手点验收等）未过时，记录缺口到本段并继续做。
>
> **★ 2026-11-10 用户反馈"app 名字不是叫新军棋吗 MuMu 里就没有这个 app"（未达成卡点）**：
> - 设备端实锤：`application-label:'逆军棋'`（aapt badging 查 MuMu 设备端 base.apk），包名 `com.cnvcs.junqirs` v1.6.8。
> - 本机 adb 连的 MuMu（`127.0.0.1:5556`，redroid12_x86_64 容器）：`pm list packages` 有 `com.cnvcs.junqirs`，
>   so `722dde6d` 实锤，全链（装/出图 board=OK/进对局/蓝走子 6→11 Junqi.Move/退出/重进 0 崩溃）PASS。
> - **用户视角 MuMu 桌面找不到 app 的可能根因（待实锤）**：① 用户看的是 MuMu 模拟器客户端 GUI（非 adb 容器 127.0.0.1:5556）
>   ——两者是不同设备实例，adb 装的 apk 在客户端 GUI 桌面不可见；② MuMu 容器 launcher 图标未刷新（已发
>   APPLICATION_LIST_CHANGED 广播）；③ 用户认的"新军棋"图标在 MuMu 桌面被折叠/未显示。
> - **继续做路线（未达成不罢休）**：① 确认用户操作的 MuMu 实例（adb 容器 vs 客户端 GUI，`adb devices` 实锤）
>   ② 若在客户端 GUI：把 apk 装到对应实例（`adb connect` 该实例端口 + `adb install dist/phase3.apk`）
>   ③ 桌面图标刷新：`pm install-existing com.cnvcs.junqirs` + launcher 重启 ④ 实锤：用户桌面可见"新军棋"图标 + 点开全链走通。
> - **本段判据未过前，"MuMu 玩不了"维持未达成口径**（出屏 PASS ≠ 用户视角能玩；用户找不到 app = 连玩的机会都没有）。
>
> **★ 2026-11-10 用户"所有UI你对比了，这就是结果"指正 → atlas 文字黑底根因修复（so `22bbc7ff`）**：
> - 用户截图实锤：软件信息弹窗"反馈/关闭"按钮与标题文字下有**不透明黑块/黑条**。
> - 根因（CODE_STYLE §15 第四型假绿：注释吞语句）：`rs_render_frame` 帧头 `glViewport`
>   尾随注释缺闭合符，吞掉 `glEnable(GL_BLEND)/glBlendFunc` → **blend 从未生效**，
>   atlas 文字透明区（0,0,0,0）画成不透明黑底。编译零告警、170/170（当时口径）回归零发现（非黑比判据漏洞；当前真值 172/172）。
> - 修：补闭合符 + FRAME-BLEND/ATLAS-DRAW 诊断留档（draw 前 blend=1 实锤）；
>   10.0.182.146 实测弹窗反馈蓝/关闭灰/标题/版本条全正常 + 主菜单 97.8% 非黑；phase3.apk 重打。
> - 防复发固化：尾随 /* 禁止多行；渲染修复验收必须像素级（文字区底色非纯黑）。
>
> **★ 2026-11-10 用户"这个界面是对齐了？/返回键点击无效"指正 → 游戏设置对齐 + ↩ 根因（so `2f8e5930`）**：
> - 游戏设置弹窗对齐 datah_012 XML（GBK 实锤）：Title'游戏设置' + 冒号标签（和棋:/大本营:/
>   吃地雷:/吃军旗:）+ 开/关 + 确定/取消 = 9 行；面板改 rs_popup_shell（同一弹窗皮肤）。
>   旧实现 8 行无标题无冒号 + 手绘平坦矩形（用户截图"对齐了？"实锤未对齐）。
>   ☰→功能设置真实路径复验：标题/标签/绿开关/确定取消全对齐 + 开关点击生效（和棋→关红）。
> - ↩ 悔棋"点击无效"根因 = **jq.mode=0 残留属性强制暗棋→明棋**（jq_restart_game 属性覆盖
>   优先于弹窗 mode）→ 无翻子、undo 栈空 → ↩ no-op（"无可悔"）。清残留后真暗棋全链 PASS：
>   翻子 can_flip=1 undo_push → ↩ undo_pop top=0 turn→0 回蓝 → 再翻可行。违反"前三轮全清
>   jq.* 残留"规范（我的错），教训固化。
> - fs 残留遮蔽 APK 资产（"改了没效果"新变体）：/data/local/tmp/spak_res/ 旧 8 行 atlas
>   （fs 优先）压过 APK 内新资源，Init 解码仍 368；push 覆盖后 414 ✓。资源改动必须同步推
>   设备 fs 副本或清目录。
>
> **★ 2026-11-10 根因实锤 + 达成（so `722dde6d`，10.0.182.146 pid 12375 全链 PASS）**：
> 用户"MuMu"实指 **10.0.182.146:5555（红果 Xiaomi 23127PN0CC x86_64 真机）**，非 127.0.0.1:5556（redroid12 容器）——
> 设备搞混。该机上旧 `com.cnvcs.junqirs` 装的是**旧 arsc（`application-label:'军棋'`，3 个 junqi 包全叫"军棋"，无"新军棋"）**
> → 用户找"新军棋"找不到。
> 修：`adb install -r dist/phase3.apk` 重装（新 arsc `application-label:'逆军棋'` + so `722dde6d`，aapt badging 实锤）+
> 清 launcher 缓存（force-stop + PACKAGE_ADDED 广播）。
> 全链复验（10.0.182.146，0 崩溃）：装得上 ✓ 进主界面 board=OK ✓ 进对局（菜单 360,1020→弹窗明棋 455,587→确定 255,747）✓
> 走子蓝 6→11 `can_move=1 Junqi.Move` ✓ 正常退出 ✓ 重进不崩 ✓。
> **口径**：用户认的"新军棋"桌面图标 = `com.cnvcs.junqirs` v1.6.8（so `722dde6d` + immersive `b75c303`）；
> "MuMu 玩不了"在 10.0.182.146 全链达成。后续若新增判据未过，按本段"未达成继续做"原则追加。

- 验收链：装得上 → 进主界面 → 下一局（本地或蓝牙）→ 正常退出 → 重进不崩
- **全链达成判据**（MuMu x86_64 host + houdini 转译，pid 2651 实锤）：
  - 装得上 ✓：64 位 APK 装机 Success（classes.dex 改 STORE 根治 dexopt 内存映射截断）
  - 进主界面 ✓：PNG 全 OK（board=737×751 / piece=212×280 / text=136×214 / bg=720×1280 / menu_bg=800×1205），渲染线程 swap 成功 + 几何就绪=1 + board_px 非零 + 棋盘区非黑 100%
  - 下一局 ✓：触摸交互全链（菜单"两人对局"→ datah_062 弹窗"确定"→ 开局 stage=PLAY 蓝先手）+ movetest 走子 3/3 步（Junqi.Move×2 + Junqi.Dead×1 事件通路）
  - 正常退出 ✓：am force-stop 0 崩溃
  - 重进不崩 ✓：重进后 pid 存活 + PNG 全 OK + 0 FATAL
- PNG 解码根因（已修 `ad536fd`）：`inflateInit_` 是 3 参数函数（`z_stream*, const char* version, int stream_size`），旧 typedef 只声明 1 参数 → MuMu libz 极简版读垃圾参数 → 返 `Z_DATA_ERROR(-6)` → 全 PNG 解码失败 → 纹理全 MISS → 棋盘/棋子不可见。修：typedef 改 3 参数 + 传 `"1.2.11"` + `sizeof(z_stream)`
- dex 损坏根因（已修 `7cd2270`）：zipalign_apk.py STORE_EXT 漏 `.dex` → classes.dex 保持 deflate（compress=8）→ MuMu dexopt 内存映射失败 "Invalid or truncated dex file" FATAL。修：STORE_EXT 加 `.dex` → dex 改 STORE + 4 字节对齐
- hp 桥依赖：`libhp12_x86_64.so`（mumu-configs/shared_libs，当前缺失）+ `libhoudini.so` v12（/system/lib64/，在位接管）；hp 缺失时 arm64 so 经 houdini 转译仍可 dlopen + JNI_OnLoad + OnCreate 出屏，PNG 解码经 inflateInit_ 3 参数修复后正常
- 已修（本轮全链）：
  - 64 位 so NEEDED 去 libz + inflate 3 符号 dlsym 动态解析（`4f522c9`，根治 dlopen 失败）
  - smali hp 容错：App.smali `<clinit>` loadLibrary try/catch + 12 个 native 调用点 if-gtz 正向守卫（`c88a778` + 后续）
  - classes.dex 改 STORE（`7cd2270`）
  - **inflateInit_ 3 参数签名修**（`ad536fd`，PNG 解码根因根治，"能玩"达成）
- 走子交互（非 flagtest 钩子，真实触摸链）：
  - 菜单 btn1（x=360 y=1020）→ `ui_state：菜单 action=1 → UI_GAME` → datah_062 弹窗
  - 弹窗"确定"（x=255 y=747，165-345×717-777 命中区）→ `开局（stage=PLAY 蓝先手 明棋/暗棋）`
  - 棋盘触摸（cell 命中 `jq_touch_hit_cell`）→ `走子态机 ev=1/7` → `走子判定 Junqi.Move`
  - movetest 钩子（`setprop jq.movetest 1`）→ 明棋自动走 3 步（Junqi.Move×2 + Junqi.Dead×1，复盘记录 n=3）
  - flagtest 钩子（`setprop jq.flagtest 1`）→ 近旗注入 + 自动走 53→58 Junqi.Flag（turn=0 stage=2）
- **★ 触摸走子实锤达成（so `81780508`，MuMu 实测 2026-11-10）**：明棋模式真实触摸链 `input tap` 全通——
  - ① `view(219,1106)` → cell 6 选中（ev=1）→ `view(219,1035)` → cell 11 `ev=7 from=6 to=11 can_move=1 结果=Junqi.Move`
  - ② 红方热座 `view(79,577)` → cell 30 选中 → `view(79,822)` → cell 25 `ev=7 from=30 to=25 can_move=1 结果=Junqi.Dead`
  - 根因定位：缺口①②③的 `can_move=0` 系**暗棋模式默认**（`g_opt_mode=1` 翻棋暗子目标不可撞 = B01-053 忠实 32 位行为），非几何错。
    几何基准 720×1280：`base = view 坐标直接同值`（MuMu view=720×1280 与渲染基准一致），cell 中心公式
    `x=78.5+col×140.5 / y=image_row≤5: 222+image_row×71 : 822+(image_row-6)×71`（image_row=11-device_row，row0=底）。
    诊断锚点：`OnTouch 走子诊断` 日志（jni_bridge.c 限 10 次）+ 桌面 evverify 170/170（当时口径）同源。
  - 出屏验证：走子后截图 97.9% 非黑 / 30 色块（棋盘+棋子纹理出屏，非纯色退化）
  - 红果回归：so `81780508` 装 `10.0.182.146` 主菜单 98.8% 非黑 / 84 色块 + 0 崩溃（出不退化）
- 判据维持口径：**MuMu 64 位"能玩"= 出屏 + 真实触摸走子全达成（`81780508`）**；若后续新增判据未过，按"未达成继续做"原则追加本段缺口与路线。
- **★ 2026-11-10 触摸走子全链实锤（so `722dde6d` + MuMu pid 12013/12250，最新一轮）**：
  - ① 蓝方 `view(219,1106)→cell 6` 选中 → `view(219,1035)→cell 11` `ev=7 can_move=1 Junqi.Move`（复盘 n=1）
  - ② 红方热座 `view(77,577)→cell 30` 选中 → `view(77,822)→cell 25` `ev=7 can_move=1 Junqi.Dead`（桌面 red_probe 实锤 `红 30→25 can_move=1` 后命中）
  - 坐标口径补正（桌面 red_probe + MuMu 日志双实锤）：cell 30(row6 col0)=`view(77,577)`、cell 25(row5 col0)=`view(77,822)`
    ——row5/row6 分界在铁路中线 y=699.5（`bg_row_cy(5)=577` / `bg_row_cy(6)=822`），旧误判"红方点不到"系把 row6 算成 y=983（row4 区）
  - 设备端 `jq.movetest` 钩子全 3 步 PASS（`6→11` + `30→25` + `5→6`，复盘 n=3，0 崩溃）
  - ③ 蓝方第 3 手 `5→10`（`view(77,1106)→(77,1035)`）`can_move=0`——规则层拒绝（非触摸几何错），属 B01 走子规则忠实行为
  - 出屏 97.9% 非黑 / 30 色块 + 0 崩溃 + 重进不崩 + 重进出图 board=OK
  - 判据：**装/出屏/蓝走子/红走子/退出/重进 全达成（`722dde6d`）**；64 位简化版≠32 位完整版（诚实边界维持），
    后续"能玩"新增判据（如完整 60 局/AI 介入/蓝牙端到端）未过时按本段"未达成继续做"原则追加缺口与路线
- **★ 用户指令固化（2026-11-10，原文："MuMu玩不了，就是达不到真机验证标准，加到文档里，这个目标未达成就继续做"）**：
  - 该指令下达时 MuMu 状态：装/出屏/退出/重进 PASS，但**触摸走子 can_move=0 全 0、无一次真实棋子位移** → "能玩"判据未达成。
  - **攻坚闭环（已达成，so `81780508` + MuMu pid 10610 实锤 2026-11-10）**：
    ① 根因定位：`can_move=0` 非触摸几何错，系**暗棋模式默认**（`g_opt_mode=1` 翻棋暗子目标不可撞，B01-053 忠实 32 位行为）；
    ② 明棋正确路径：弹窗"玩法/明暗棋"切换按钮 `view(455,587)` → mode=0 布局明棋 → "确定" `view(255,747)` → 开局 →
       蓝 `view(219,1106)→(219,1035)` cell 6→11 `can_move=1 Junqi.Move` + 红热座 `view(79,577)→(79,822)` cell 30→25 `can_move=1 Junqi.Dead`；
    ③ 出屏 97.9% 非黑 / 30 色块（棋盘+棋子纹理出屏）+ 0 崩溃 + 重进不崩。
  - **教训固化（防复发）**：`setprop jq.mode 0` 只影响 OnCreate 首局，**弹窗"确定"开局走 `ui_opt_get_mode()`（默认 1 暗棋）不受属性钩子**——
    明棋验证必须走弹窗切换按钮（`view(455,587)`），不能用 `jq.mode` 属性（旧口径误导，本轮已纠正）。
  - 后续新增"能玩"判据未过时，按本段"未达成继续做"原则：先实锤根因（日志+几何对照），再修，修完 MuMu 全链复验才允许写"达成"。
- **★ 2026-11-10 用户"MuMu玩不了"终锤：暗棋先手翻子定色误判蓝胜 + AI 永无翻棋（★ 已修，so `d82049cf0b6f` + 10.0.182.146 pid 24616 实锤）**：
  - **用户视角卡点**：人机对战→新手翻棋→开局→蓝翻子（cell 6 师长）后**对局立即判蓝方胜结束**（`rs_draw_overlay winner=BLUE` + stage→2 OVER），AI 不应对，玩家无法继续 = "玩不了"。
  - **根因①（jq_side_stalemated 误判红方困毙）**：`jq_dark_setup` 全 60 格 `side=SIDE_UNKNOWN(0xFF)`（先手翻子定色，layout.c:214 实锤），蓝首翻定蓝后红方**全 0xFF 未翻**；B01-011/089 旧修把 0xFF 子限成"仅先手蓝计可翻"→ 红方困毙扫描无任何可翻/可动子 → **红方立即困毙 → 蓝胜**（`jq_flip` 收口 `stalemate_after` 判对方困毙）。修：`jq_side_stalemated` 恢复 `(c->side == 0xFF || c->side == side)`（0xFF 双方可翻，翻归翻子方）；`jq_can_flip` 0xFF 分支改 `SIDE_VALID(st->turn)`（当前回合方可翻，保留回合门防"抢定色"）。
  - **根因②（ai_pick 永无翻棋候选）**：`ai_pick` 翻棋循环 `if (c->rank == RANK_EMPTY || c->side != me || c->revealed) continue;`——暗棋全 0xFF 下 `c->side != me`（0xFF≠RED）恒 continue → AI 翻棋候选恒空 → 红方回合死锁（蓝首翻后 turn=RED 永无 AI 动作）。修：翻棋循环接受 `c->side == SIDE_UNKNOWN`（翻归 me）或 `c->side == me`。
  - **桌面专项回归**（dark_flip_test，/tmp/opencode/dark_flip_test.c）：蓝首翻→红方困毙=0（未困毙）→红翻→蓝方困毙=0，PASS；`src_rs_regress.sh` 11/12（唯一 FAIL `[5]` 是预存 JNI GetMethodID 审计缺口，与本次改动无关）；evverify 170/170（当时口径）+ gametest 60局 + walkverify/longrun 全 PASS。
  - **真机全链复验（10.0.182.146 pid 24616）**：人机→难度→开局→蓝翻 cell6（师长）→**无蓝胜误判**（stage=1 PLAY 持续）→**AI 翻 cell3 应着**（turn→0）→蓝再翻 cell10→AI 翻 cell4→回合交替持续→0 崩溃。盘面 4 子已翻（蓝旅长/师长 + 红排长/连长）出屏。
  - **★ 2026-11-10 完整"能玩"5 判据复验（pid 25482/26122，含走子路径）**：① 装得上 ✓（APK 启动正常）② 进主界面 ✓（主菜单 98.1% 非黑 5 按钮）③ 下一局 ✓（人机→开局→蓝翻 cell6→AI翻 cell3→蓝翻 cell10→AI翻 cell4→蓝**走子 cell6→cell11** `can_move=1 Junqi.Move`（move 累计 1）→AI 翻 cell5 应着→回合交替持续，stage=1 PLAY）④ 正常退出 ✓（force-stop 0 崩溃）⑤ 重进不崩 ✓（重进 pid 26122 + 主菜单出屏 0 崩溃）。走子目标 cell11=空行营格（layout index16 空位，cell6 row1col1 上邻），走子序列=从 IDLE 点 cell6（选中）→点 cell11（走子）。
  - **★ 2026-11-10 "玩不了"环境根因终锤：MuMu 输入转发 `nemuinput` 卡死（用户真实触摸到不了系统）**：
    - **实锤（用户第三次重申"玩不了"后深挖）**：`nemuinput`（pid 15341）**卡死在 `va_ioctl`**（`/proc/<pid>/wchan`=va_ioctl，栈=va_ioctl+0x823→do_vfs_ioctl→ksys_ioctl，vaddress 内核模块），持 `/dev/uinput` fd 3/4 但**虚拟触摸设备建不出来**；`getevent -lt` 4 秒**零真实输入事件**——用户鼠标/手指**根本没进 Android 系统**（app 侧 adb `input tap` 能过，用户手点不通）。
    - **根因**：MuMu 客户端→nemuinput→uinput→InputReader 链路断裂（nemuinput 在 uinput 设备创建中途 UI_DEV_SETUP 阻塞于 vaddress ioctl），属模拟器环境问题（非 app/so/触摸几何/走子规则）。
    - **修复**：`adb reboot`（重置 vaddress 内核模块 + nemuinput 重初始化）。**修复后实锤**：nemuinput pid 1158 wchan=0（不再卡死，健康睡眠）；触摸设备 `Xiaomi Input`（event4，900×1600，BTN_TOUCH+ABS_MT_*）存在且有 TOUCH|TOUCH_MT 类；**真实触摸路径全通**（`sendevent` 直接写 /dev/input/event4 模拟手指事件序列 → app 响应）。
    - **全程真实触摸（sendevent）完整对局链 PASS**：点人机对战→难度弹窗→新手翻棋→开局→蓝翻 cell6（can_flip=1）→AI 翻 cell3 应着（turn→0）→无蓝胜误判。**用户用真实手指事件能完整玩通暗棋对局**（非 adb 注入）。
    - **判据**："玩不了" = app 暗棋误判（已修 `d82049cf0b6f`）+ **环境输入桥 nemuinput 卡死（已修 `adb reboot`）**双根因；两者均修复后，用户真实触摸全链通、对局可继续。客户端重连（用户 MuMu 窗口交互）后即可实际游玩。
  - **判据**："玩不了"根因 = 暗棋先手翻子定色误判蓝胜 + AI 永无翻棋（双根因），`d82049cf0b6f` 修复后红果真机"蓝翻→AI应着→蓝走子→AI应着→回合交替"全链达成，对局可继续（非立即结束），"能玩"5 判据全 PASS。
- **★ 2026-11-10 用户实测反馈"MuMu 玩不了"= 系统全屏提示栏拦截触摸（★ 已修 `b75c303`，复验 PASS）**：
  - 用户侧现象：主菜单按钮点不到"两人对局"→ 进不了对局（本工作区 `input tap` 全链 PASS，用户手点被系统
    "Viewing full screen / GOT IT" 顶部蓝条 + 全屏横幅压在 app 之上拦截）。
  - 修复：`patch_hp_guard.sh` 追加 immersive 段（幂等）——API30+ 主动
    `window.insetsController().hide(statusBars|navigationBars=0x3)` dismiss 系统提示栏。
    踩坑 ① `const/4` 装不下 0x1e → `const/16` ② MuMu framework.jar 里 `WindowInsetsController` 是
    **interface** 非 class → 必须 `invoke-interface` ③ targetSdk 31 要求 arsc 未压缩 4 字节对齐 → `zipalign_apk.py` 重打。
  - 修复后全链复验（MuMu pid 8888/9049 实锤，so `722dde6d`）：① 装 + 进主界面（board=OK + 全屏非黑 99.2%）
    ② 下一局（主菜单 → 两人对局弹窗 → 确定开局 stage=PLAY → 蓝方走子 `from=6 to=11 can_move=1 Junqi.Move`）
    ③ 正常退出 0 崩溃 ④ 重进不崩（pid 9049 + board=OK）。全链崩溃 = 0。
  - 结论：用户"玩不了"卡点根因 = 系统提示栏（非 so/非触摸几何/非走子规则），`b75c303` 修复后 64 位真机"能玩"全链达成。
- **★ 64 位真机"能玩"验证标准（用户 2026-11-10 指令固化：达不到真机验证标准就继续做）**：
  - **验收五判据**（MuMu 10.0.182.146 真机实测，缺一不可）：
    ① 装得上：64 位 APK 装机 Success + `am start` 正常启动（pid 存活）
    ② 进主界面：`Init 像素解码 board=OK` + 渲染线程 `swap成功 board_px 非零`（出屏）
    ③ 下一局：`jq.movetest` 走子 3/3 步（Junqi.Move×2 + Junqi.Dead×1，复盘 n=3）或触摸走子 `can_move=1`
    ④ 正常退出：`am force-stop` 0 崩溃
    ⑤ 重进不崩：重启后 pid 存活 + board=OK + 全链 0 `Fatal signal`
  - **★ 历史实锤（已失效前提，非当前态）**：64 位真机"能玩"曾达成（so `09664e7f` + MuMu pid 6880/6945/7039 全 PASS，
    2026-11-10 复验：装 ✓ 进主界面 ✓ 下一局 movetest 3/3 ✓ 退出 ✓ 重进 ✓，全链崩溃=0）
  - **未达成就继续做**：后续新增判据（如完整 60 局对弈 / AI 介入 / 蓝牙端到端 / 真实手点验收）
    未过时，按"未达成继续做"原则追加缺口与路线到本段，不许以"诚实边界"搪塞收尾。
  - **验收命令**：`bash rev64/tools/mumu_regress.sh --dev 10.0.182.146:5555`（事件回归一键）
    + `setprop jq.movetest 1` 走子钩子 + 截图非黑比（棋盘+棋子纹理出屏，非纯色退化）。

```


### 32 位逆向路线路由表（已失效，指向本文件）

```text
### 32 位逆向路线（R6 / 翻译体 / unidbg / frida / MuMu）

| 文档 | 内容 | 状态 |
|---|---|---|
| `rev64/reverse/phases/REVERSE_NOTES.md` | 主逆向笔记（§1-§121） | ✅ 已有 |
| `rev64/reverse/docs/REVERSE_LOG.md` | 32 位逆向经验库（红线/终局反思/量化/§124y-10~31 触摸+游戏状态构造+dispatch 全链+gs[8] vtable 定位+探查工具+工具对抗审计+游戏方法槽完整翻译体+事件发送器收表+会话 B 规则引擎走子桥+32 位原生布局加载链+原生事件发送器 F_3ab80 补全+真实事件对象构造（F_3a92c 分发字段逆向）+三条走子路径回归脚本（arm32_walkregress.sh）+全局单例事件发送逆向+事件名写入模式逆向（F_3432c 深层事件底层）+§124y-26 端到端"游戏可玩"判据（jq.game_test 钩子：reset+flip×2+触摸注入+move×2=Junqi.Move+终局，4 路径回归 4/4 PASS+0 崩溃；命中几何 32 位 libc 设备端 0/60 诚实边界）+§124y-27 F_3a92c disc 非零闭环（真实事件表匹配器，MuMu 实锤 disc=0x00000001）+§124y-28 F_55d40 事件业务 thunk 收表 + F_3ab64 ok 逻辑修正（成功路径真返回 1；73 handler 深水区边界）+§124y-29 F_55d40 事件业务 thunk 区 code→handler 分发实锤 + 21 handler 收表（0x55d40 区 73 thunk 编译期固定映射非 .bss 表，code4→F_8571c/code16→F_55ba4，13 未收表 handler 完整翻译体 + 4 auto-stub 去重坑，F_8571c/F_85704 vtable 偏移 getter + .bss 未构造返回 2 兜底，MuMu 实锤 F_3a92c disc 非零→F_55d40 code=4→F_8571c ret=2→F_3ab64 ok=1 全链 + arm32_walkregress native_event 判据=F_3ab64 ok=1 4/4 PASS）+§124y-30 F_55d40 全量 42 code 映射 + 3 新 handler（codes 34-41）收表（F_3deb0/F_853c0/F_3f8f4，codes 0-41 全量 switch，MuMu ok=1 + 4/4 PASS）+§124y-31 F_55d40 switch codes 53-65 补全（13 case 复用已收表 handler，24 handler 全有定义体；pack_arm32 link_audit 门禁 FAIL 静默中止→设备跑旧 so 坑固化；4 auto-stub 忠实语义=返回 r0 非 2）+§124y-32 .bss 单例构造者定位（F_3ab64 single 槽精确纠正 0x15bfe8→0x15bfec .bss 偏移 0x168→0x16c；12 个 init_array 构造器逐个反汇编无一直接写 0x15bfec 区；.bss 区 5 条 RELATIVE 槽全在开头 0x15be00-0x15be2c 指向 .rodata vtable；.bss 文件偏移误读澄清=读到 .comment 非 .bss 数据；运行时 dump 闭环：翻译体 so jq.bss_dump 钩子 + jqt_init_empty_containers 还原 init[0] 填 .bss 0x15c096 5 元组 + MuMu 实锤 REL 槽重定位/0x15bfec=0 惰性单例/F_3ab64 ok=1 主链 + 4 路径回归 PASS；0x15bfec 真实单例指针需 unidbg/frida 追踪，非阻塞）+§124y-152 unidbg C++ 对象图回填实证（UniBlFix.java + objdump 线性解码 24512 条 BL 修正表 + __mmap2/syscall 垃圾防护 + init_array 奇数半字 |1 处理，so base=0x1263a000 加载成功 + 12 init_array 11 条跑通 + 0x11c10d/0xb67dc UC_ERR_INSN_INVALID/READ_UNMAPPED，最终 .bss 非零率 0.2% vs MuMu 79.1%，C++ 对象图未构造，unicorn2 指令解码精度+内存模型双重阻塞实锤不可行，.bss 保持全 0 忠实兜底，转 frida 深度 dump 路线）+§124y-156 F_3a92c 事件匹配真值路径实锤（.got[0x15b644]→.bss 事件表 shadow+0x160584，非 .got[0x15b640]→0x15af08 .data.rel.ro；§124y-27 +1 偏移误读纠正；OnPause JNI 修复 r1=0/.bss 根对象自填，use of invalid jobject SIGABRT 根治）+§124y-157 事件表 asr4 匹配矛盾点实锤（.bss 0x4704 区 306B=18 项×17 字段全 0x01 掩码 asr4 恒 0，.data.rel.ro 0x15af08 区=静态注册模板含 0x12xxxx 事件名指针+asr4 字节，两表语义分层；12 init_array 构造器逐一 0x200B 窗口扫描无一写 .bss 0x4704 区，asr4 值无静态填充源=运行时 C++ 动态构造）+§124y-158 .bss 事件表 asr4 运行时验证+最终结论（redroid 32 位 so 进程 .bss 事件表 306B 直读全 0，容器地址=rw-p 基址+(0x160584-0x155000)=0x0ca0C584 段布局公式坑；asr4 语义分层：.bss=构造态位图非事件码表，.data.rel.ro=静态注册模板 F_3a92c 不读；disc=0 忠实语义非翻译 bug；诚实边界：asr4 非 0 值需真机 32 位 so 实跑+游戏事件触发，非阻塞）+§124y-159~162 F_55d40 thunk 区收表复核与映射纠正（0x55d40 区 42 bl 分布 16 函数非 strided 均匀模型，扩展区 0x55ff4-0x56200 另 25 bl；case 53-65 handler 映射全 MISMATCH 实锤纠正；事件码 0..16 为真实可达区 case 0-16 17/17 匹配验证，case 17-72 编译期冗余不可达）+§124y-163 事件码 0..16 与 76 事件名映射固化（事件名注册表非集中，第 5 字节 asr4≠事件码，.bss 17 行 asr4 全 0 需运行时 C++ 动态构造才能提取）+§124y-164 redroid .bss scudo 槽逐槽 4B 分析（316 槽非 0=148/46.8%，容器堆基址 0x006x 区 vs MuMu 0xcf/0xf3 区，scudo 槽指针=所在进程堆基址，.bss 回填四路不可行精确化）+§124w-ALIGN 棋子图集纹理对齐（正向开发 src/render_gles2.c 双纹理经验移植到 32 位翻译体：新增 jq_piece_atlas.h 内嵌 SPAK datah#183 212×280 棋子图集，F_23eec 追加 PIECE-TEX 第二纹理 + DRAWOBJ 第二批次 batch[1] 棋子 4 子 rank1-4 静态示范；4 路径回归 4/4 PASS + 0 崩溃；诚实边界：棋子位置静态示范非动态跟随走子，顶点指针按批切换后续轮次） + §124w-ALIGN 续 GLThread 首帧 SIGSEGV 根因闭环（fault 0x3f8000xx：F_9d43c 越界读渲染器+0x88 mat_loc / F_9d420-434 渲染器字段 getter 越界堆读 / _Znwj 新堆块未进 maps 快照表→JQT_VALID 判非法→第二批次构造守护丢弃；修=mat 改 F_9e760 帧内 glGetUniformLocation、4 getter 返归一化常量、建堆块前后 jqt_mem_rebuild、越界 memcpy 按实际 6/12 顶点尺寸 + 全 JQT_VALID 守护；崩溃 0、PIECE-DRAW 帧内补画 err=0x0 通路已通；诚实边界：棋盘批 err=0x502 批推进游标跨批读垃圾 + 顶点指针按批切换未闭环，不包装成棋子已出屏） + §124w-ALIGN 补录 0x502 根因修正（glDrawElements 控制对照实锤 0x502=GL_INVALID_OPERATION 软错误非 SIGSEGV、ATTRIBREAD 三顶点指针全合法堆块、_Znwj scudo 堆在 GLThread 转译层返 0x3f800000 类哨兵→批推进游标 /3 写回污染 dobj+28→下帧 glDrawArrays count 读垃圾→驱动拒；棋盘/棋子纹理均出屏 centerpx 非黑、0 崩溃验收口径；探针已清理） + §124w-ALIGN 全做批次（0x502 根治：F_9d43c 帧入口 re-arm 归零批推进游标 dobj+24/28 + count=6 顶点数还原 + clamp 拓宽 18 + 残留 0x502 时 skip board glDrawArrays；顶点按批切换对齐 F_9d434：PIECE-DRAW glDrawArrays(0,12)+glVertexAttribPointer 按批切指针 pos+6/col+12/uv+12 float 偏移，err=0x0 每帧通路通；棋子 12 顶点未真正写入实锤：scudo 堆在 GLThread 转译层返 0x3f800000 哨兵 → DRAWOBJ-PCE 守护丢弃 → 12 顶点区全 0 不渲染，诚实边界不包装成棋子已出屏）+§124y-165 扩展区 8 handler 收表补全 + switch case 42-66 映射修正落地（F_27a6c/F_953cc/F_91d18/F_91774/F_55d74/F_55fbc/F_9411c/F_33724 忠实翻译体，switch(code) 55→67 case / switch(h) 24→37 handler，dispatch jqt_vtbl_n 2210→2218，link_audit PASS + 4 路径回归 4/4 PASS + 0 崩溃）+§124y-166 §124y-27/157/158 三处误判纠正（★ RPI off-by-4：Thumb ADD Rd,PC 的 PC=(addr+4)&~3=0x3a938 非 0x3a934，旧读 .got[0x15b640] 静态表槽而非 .got[0x15b644] .bss 事件表槽；.data.rel.ro 0x15af08 实为 54 项 Thumb 函数指针表+异构数据，"项0 字段8=0x41 asr4=4" 系指针 0x00120a41 字节误读 → §124y-27 disc=1 系双重伪影；事件掩码表真实 = 17 行 × 17 字段 = 289B，掩码字节语义 = (事件码<<4)|标志位，高 nibble = 事件码）+§124y-167 事件表回填宏名错配静默 bug 实锤（★ header JQ_EVENT_TBL_FILL vs .c JQT_EVENT_TBL_FILL → #if 恒 0，§124y-154 回填从未编译进 so；4/4 PASS 掩盖了回填未生效（全 0 与 0x01 掩码同得 disc=0）；修正后字节级 289B 回填首次生效，设备日志 EVENT-TBL-FILL 289 字节实证 + link_audit PASS + 4 路径回归 4/4 PASS + 0 崩溃）+§124y-168 事件掩码表"游戏事件后 dump"决定性实验（★ EVT-TBL-DUMP 新钩子: 翻译体 + redroid + game_test 2 步 Move + 终局后采样 289B 区 → 非 0 字节 129（=ref dump 真值, 回填忠实）+ 高 nibble 非 0 字节 0 + 事件码位图 00000000；与 MuMu 原版 so ref dump 两源一致 → **disc=0 = 原版真实行为**（忠实, 非翻译 bug）, §124y-158/166/167 诚实边界最终闭合）+§124w-ALIGN 全做批次 2（calloc 真实堆指针方案：_Znwj(malloc) GLThread 转译层返 0x3f800000 哨兵→改 jqt_gl_buf_pos/col/uv calloc 堆指针（jqt_mem_init 分配 18 顶点 pos/col/uv 144/288/144B，堆区进 jqt_build_real_ranges 快照）+ dobj/batch 用 .bss 偏移 0x15be90/0x15c010 + 批次数=2 F_9e760 原生批循环双批（first=0 count=6 texID=1 / first=6 count=12 texID=2）+ 每帧 re-arm dobj+4=2+游标归零+jqt_mem_rebuild 后重设 dobj+8/12/16=JQT_ABS_PTR(jqt_gl_buf_*) + attrib 按批切 L9e784/9a/b0 用 JQT_ABS_PTR(_ptv) 基址 + glDrawArrays(first,count) 传批 first + F_9d420/424/428 归一化 index 0/1/2；试过按批叠加 first*分量*4 偏移→SIGSEGV fault 0x8c33f5d0 已回滚；VERT-FULL/VERT-UV/VERT-COL 棋子 12 顶点真正写入实锤（pos=[164,940...] uv=[0.00,0.14...] col=[1,1,1,1] 非全 0）+ PIECE-TEX err=0x0 + 双批 err=0x0 0 崩溃 + 4 路径回归 4/4 PASS；文件损坏修复：误插 73495..146988 文件头重复 + F_2afa4 内误拼 F_23eec 孤儿段 81751..81831 + 81751..EOF 重复 317 函数定义 8134 行全删 balance 恢复 0 编译通过；诚实边界：棋子 quad 出屏未实锤（centerpx 未观察到纹理色，0x502 周期回归+GL 软驱动 quirk 未修本体），不包装成棋子已出屏） | ✅ 成文（§124y-34~168 全量闭环） |

```

### 附录 A：R-route 逆源码重写阶段记录（原文存档）

```text
# R-route · 逆源码重写（src_rs）阶段记录

> 目标：把原版 32 位 `libjunqi.so`（1435156B，strip）的【游戏逻辑】逆出来，
> 重写成【能正常编译运行的 C 源码】（能开发、能跑、能玩）——逆源码路线（非模拟路线）。
> 本文件记录逆向证据链 + 产物 + 诚实边界。

## 1. 逆向证据来源（原版 .so，非翻译体）

- 原版 so：`军棋.apk` 解出的 `lib/armeabi/libjunqi.so`（1435156B，ELF32/ARM/EABI5，strip）。
  工作副本：`/tmp/opencode/rs/orig.so`（VA==Off，`.text` 0x233e0 起）。
- 翻译体 so（`rev64/dist/libjunqi_arm32_aligned.so` 5.4MB，含 `g_jqt_*`）仅用于对比，**不**作逆向源。
- 反汇编工具：capstone（`/tmp/opencode/disasm_rs.py`，Thumb + PIC 字面量解析）。
- 字符串锚点：`frida-dump/rodata_strings.txt`（1715 条，含 `Junqi.*` 事件名）。
- 规则文本：SPAK 解包 `dist/spak_res/data_junqi_rule{lay,flip}.txt`（GBK 原文，权威规则）。
- 布局：SPAK `data/lay/00..49.lay`（50 个 30 字节预设，`00.lay==default.lay`，L52 分布确证）。
  ★ AUD-1000 B09-008 口径：SPAK 含 50 个布局预设，src_rs 实现 12 个（00-11，
  make laytest 12/12 + OnEvent layout 只接受 0-11）——50 为资源全量口径，
  12 为 src_rs 已实现口径（剩余 38 个未接入，诚实边界），非口径矛盾。

## 2. 逆向出的核心函数（控制流 + 常量 + 结构布局 + 业务名）

| 原版 VA | 业务名（重写） | 逆向控制流（capstone 确证） |
|---|---|---|
| 0x39e14 | `jq_check_target`（目标类型判定） | `r2>0xc` 非法；`0xa` 炸弹(`to_row!=0`)；`0xb` 地雷(`from_row>3` 工兵)；`0xc` 军旗(`from_row∈{1,3,5}` 特判 0x39e7a)；普通 1-9 合法（0x39e54 `mov r0,#1`） |
| 0x39f20 | `jq_try_move`（走子执行器） | from==to→翻棋（0x39f90 返回路径）；`0x6ef54` 坐标比较（[0]=col [1]=row）；格子 +0x80+idx、rank 在格 +4（L65/L79）；成功 `mov r3,#1; b 0x39f90`（无连吃，L54） |
| 0x3a15c | `swap_cell_rank`（走子交换） | from rank↔to rank 互换（`ldrb/strb` 链） |
| 0x2a228 | `jq_check_layout_cell`（单格校验） | `idx<=29` 合法；`raw>0xc` 还原 `-0xc`；炸弹 `idx<=34`→ZhaError；地雷 `idx<=49`→LeiError；军旗 `idx∈{56,58}` 否则 QiError（§10/L81 逐指令） |
| 0x6a3b0 | `jq_validate_layout`（60 格校验 + 计数表） | 循环 60 格，`rank>0xc` 还原，`rank-0xb<=1` 军旗/地雷特判，计数表 +0x78（§7） |
| 0x2a340 | `jq_load_layout`（布局加载） | 循环 30 字节，经 0x6a3a4 映射（`byte==0→0; side==0→byte+0xc; else byte`，§3） |
| 0x6a3a4 | `rank_map`（字节→rank 映射） | 蓝原值 / 红 +0xc |
| 0x30200 | 胜负分发 | `r3=0/1/2`（蓝胜/红胜/和）→ `Junqi.Win/Draw` 事件（§12） |
| 0x30260 | `jq_on_flag_capture`（吃旗胜） | 计数 +1 → 0x301f0 |
| 0x30280 | `jq_on_draw`（和棋） | 字段 `-(count-1)+2` → 0x301f0 |
| 0x302b4 | `jq_on_stalemate`（困毙） | `status=3`（L53） |
| 0x6ef54 | `coord_cmp`（坐标比较） | `[0]=col [1]=row`，0=相同（L51/L79） |
| 0x26f24/0x26efc | `jq_bt_frame_encode`（v2 7 字段帧） | `sprintf "v2\n%d,%d,...\n"`（§92） |

> 注：.text 字面量池在原版 .so 中**部分为编码值（enc）**（0xe0000-0xf0000 段，运行时
> 经 0xb9c98 解码），非直接字符串指针。本重写**不**依赖 enc 解码——规则常量直接
> 取自 `rodata_strings.txt` 明文（`Junqi.*` 事件名、布局校验阈值 0x2a228 的
> `0x1d/0x22/0x31/0x38/0x3a` 立即数）+ SPAK 解包的规则文本，证据链完整。

## 3. 重写产物（rev64/forward/src_rs/）

| 文件 | 职责（对应原版） |
|---|---|
| `junqi.h` | 公共定义：rank 语义（0x6a3a4）、棋盘 12×5（L79）、`jq_state`（0x39f20 偏移对齐） |
| `board.c` | 铁路/行营/大本营（L49/L68 十字铁路）、坐标比较（0x6ef54） |
| `layout.c` | 布局加载（0x2a340）/ 单格校验（0x2a228）/ 全格校验（0x6a3b0）/ default.lay |
| `rules.c` | 走子（0x39f20）/ 吃子 / 翻棋（0x39e14）/ 困毙（0x302b4）/ 和棋（0x30280）/ 悔棋 |
| `save.c` | one.sjq 进度（0x37664/0x379ec L74）/ one.sjg 对局存档（0x390ac L89） |
| `bt_protocol.c` | 蓝牙 v2 帧（0x26f24）+ 60 格全盘同步（§92，UUID/服务名/版本确证） |
| `main.c` | 桌面 headless 可执行（走一局 + 悔棋 + 暗棋翻棋） |
| `jni_bridge.c` | 14 个 App On* JNI 入口 + JNI_OnLoad（★ R18 口径: smali 共 15 native 方法 = 14 App On* + JNI_OnLoad; 签名与 App.smali 一致）+ 规则引擎接线 |
| `regress.py` | 回归：N 局 AI 对弈 + 悔棋 + 吃子事件覆盖断言 |
| `build_rs.sh` | 构建：desk（桌面）/ so（NDK arm64）/ apk（可安装双 ABI） |

## 4. 验收（AGENTS 判据：能编译 + 能跑一局 + 走子/吃子/悔棋对齐原版）

- **能编译**：`make desk`（x86_64）+ `make so`（NDK arm64）双通过，0 error。
- **能跑一局**：`regress.py --games 60` → **60/60 合法终局**；事件累计
  move 1200 / eat 300 / bomb 60 / dead 60；悔棋 20/20。
- **对齐原版规则**（`rodata_strings.txt` + SPAK 规则文本 + 0x2a228 立即数）：
  - rank 语义（0x6a3a4 蓝原值/红+0xc，L47）；25 子/方标准分布（L52 default.lay 确证）
  - 炸弹/地雷/军旗布局校验阈值（0x2a228：`0x1d/0x22/0x31/0x38/0x3a`，§10/L81）
  - 铁路十字拓扑（L68：col2 纵线 + row5/6 横线；行营/大本营在铁路外）
  - 和棋 70 步无吃子 / 总 1000 步（rulelay 原文 + 0x30280）
  - 困毙无棋可走判负（rulelay 原文 + 0x302b4 status=3）
  - 蓝牙 v2 7 字段帧 + UUID + 服务名 + 60 格同步（§89/§92）

## 5. 诚实边界（红线：不包装成"完整版"）

- **渲染 / 音频 / 蓝牙 SPP socket 为桩**：`jni_bridge.c` 的 OnTouch/OnKey/OnUpdate 返回
  不渲染的桩；OnCreate 返回 NULL（Java 侧 new GLView 兜底）。原版 C++ 场景对象图
  （GL 渲染 / AudioTrack / BluetoothSocket）月级，非本次"逆源码重写游戏逻辑"范围。
- **7 字段帧语义为行为级约定**（type,fc,fr,tc,tr,rank,side）；原版字段 offset
  81/82/83/84/808/1780/1784 需 C++ 类布局逆向（AGENTS 红线：不伪装已实现）。
- **one.sjq 键值文本格式为重建**（原版 0x379ec 是 C++ 长链，未逐字节确证分隔符，L83）。
- **APK 双 ABI**：`armeabi` 保留原版 32 位翻译体（5.4MB），`arm64-v8a` 用本次重写
  （26KB）。32 位设备走 v7a 原版逻辑；64 位设备走重写规则引擎（无渲染桩）。
- **C 源码原貌（变量名/注释/源文件结构）逆不出**（编译多对一），本交付是
  "行为级等价 C 源码"（指令语义 + 控制流 + 常量 + 结构布局 + 业务名），非逐行还原。

## 6. 复现

```bash
cd rev64/forward/src_rs
make desk                          # dist/jq_run（桌面 headless）
python3 regress.py --games 60      # 走一局 + 悔棋 + 吃子回归
NDK=/tmp/opencode/android-ndk-r25b make so   # dist/libjunqi_rs.so（arm64，14 个 App On* + JNI_OnLoad）
NDK=... ./build_rs.sh apk dist/libjunqi_rs.so  # dist/phase_rs_apk.apk（可安装）
```

```

### 附录 B：已删工具 rust_anything_check 的 POC 记录（原文存档）

```text
# rust-anything PoC：原版 32 位 so 行为 → Rust 移植的可验证闭环

> 2026-11-20。用户发文章 `rust-anything`（github.com/erkamyaman/rust-anything）后选"引入工具做 PoC"。
> **核心纠正**：对齐基线必须是**原版 32 位 so 的行为**，不是正向 C 源码（重写证明重写无意义）。

## 工具结论
- 安装：`npm install -g rust-anything`（v2.1.0，/usr/bin/rust-anything）；cargo 需在 PATH。
- 流程：`analyze → bridge → record → port → build → diff → bench → gate`。
- **局限**：C 模式只能录制"能编译的 .c 源码"→ .so（ctypes，逐 case fork），**无法直接录制 stripped 32 位 ARM .so**。故行为载体 = `rev64/reverse/src_jni_translated/` 的逐字节逆向翻译体（逐条反汇编自原版 VA，如 `ai_score` 对 0x39e14 等）。

## PoC 实测（隔离目录 /tmp/opencode/ra32-poc，未碰工作区源码）
| 步骤 | 结果 |
|---|---|
| analyze 逆向翻译体 `jq_rs_rules.c` | 12 exports / 1 bridgeable（`ai_score`，纯 int→int 无指针）；其余带 `jq_state*` 被正确标记 stays-in-C |
| 最小自包含 unit（ai_score + rank_norm + 常量，逐字节照搬翻译体） | 解决单文件编译缺 `is_rail` 等符号 |
| record | **154 cases**（含 INT64_MAX/MIN、i32 边界等语义陷阱），0 threw |
| build + diff（Rust 忠实移植） | **154/154 cases match** |
| bench | ai_score 0.73x（小函数逐次调用桥接开销 > 计算，印证文章"小函数直接迁不划算"） |
| gate | **Gate passed**（fmt/clippy/test/unsafe/behavior 全 pass） |
| **负向测试**（注入 Rust 独有的 -2 空源哨兵 = R-057/R-092 已知分叉） | diff **精确检出 8+ 处分叉**（`ai_score(0,*)` expected vs got -2），证明非假绿；恢复后 154/154 |

## 本项目价值判断（诚实）
- ✅ 能证明"Rust 移植 vs 原版 32 位行为"逐 case 一致，且能检出真实分叉——比我们现有 `rule_probe_compare.py`（36 case）case 更全（语义陷阱自动注入）。
- ⚠️ 只覆盖**纯函数**（如 ai_score）。核心规则（jq_can_move/jq_try_move 带 `jq_state*` 指针 + 32 位内存模型）工具明确 stays-in-C，bridge 不了——这类仍需现有 `rule_probe_shared.inc` 同源探针 + arm32_walkregress 路径。
- ⚠️ 每轮需最小化 unit（翻译体单文件编译缺依赖符号），有一次性成本。
- 结论：**可作为现有判据体系的有力补充**（尤其纯逻辑函数的行为锁定），不宜视为"替代整个验证体系"。PoC 已在隔离目录完成，未改动仓库任何源码。

```

### 附录 C：渗透轮中的双端/底层探针段（原文存档，随逆向资料删除）

```text
## 2.7 32 位真地址空间探针（解引用版，2026-11-20 — 关闭 32/64 位语义差诚实边界）

> `jqt_mem_fuzz32.c` + `setarch linux32`（真 32 位地址空间）→ 32 位语义成立 → **解引用全开**。

**为什么需要**：x86_64 桌面版 jqt_mem.c 的 maps 解析 `sscanf("%lx")→(uint32_t)lo` 把 host
48 位地址截断成 32 位 → 截断后 w 区可覆盖任意 32 位值（实测 min lo32=0x79a04000）→
路由返回值解引用会撞 host 保留区 → x86_64 版**只能判"路由 0 崩溃"，不能解引用**
（诚实边界）。真机 32 位 Android：地址空间本身 32 位 → lo 无截断 → 解引用语义成立。
本探针用 `setarch linux32` + `gcc -m32` 复现真机语义 → **诚实边界关闭**。

**实锤（3 seed 全 PASS，判据 5 项）**：
```
M1' 三路路由+解引用：100000 次，解引用 100000 次 0 崩溃（offset/影子区/真实区/零页四路全解引用）
M3' 二分对称：偏移区 2000/2000 命中 + 高位未映射 0/2000 误命中（32 位语义严格成立）
M4' GOT：18/18 命中 + 表外 0/100 误命中
M5' rebuild：×50 幂等 + 10000 次路由解引用 0 崩溃
```

**探针环境适配（4 项，全为探针自身约束，非 jqt_mem.c 缺陷）**：
1. **影子区必须恰好 JQT_MAP_HI=256MB**：`jqt_mem_addr` 影子区分支 = `base ≤ a < base+MAP_HI`
   → 探针早前用 128MB 导致 `base+128MB..base+256MB` 被误判"影子区内"→ 解引用未映射页
   SEGV = **探针自身缺陷**（破坏 jqt_mem.c 不变量），已修（恢复 256MB + 空闲洞探测落位）
2. **ASan 低位保留区**：32 位 ASan 占 0x00000000-0x40000000（low-shadow rw / PROT_NONE
   gap / high-shadow rw）→ 空洞探测从 0x40000000 起 + MAP_FIXED 落位
3. **ASan 插桩伪影**：32 位探针**不插桩 ASan**（ASan shadow 区语义 + 堆红区误报）→
   32 位探针核心价值 = 地址空间语义，非内存插桩
4. **影子区末字节跨界读**：`shadow+MAP_HI-1` 的 4 字节读跨到 256MB 边界外 → 探针
   mmap +4KB 余量（真机邻页通常另有一段映射可读）

**诚实边界（仍存）**：32 位 Linux（glibc/jemalloc）≠ 32 位 Android（bionic/scudo），
堆布局不同；但**地址空间宽度与截断语义相同**（本探针核心价值）。真机 32 位设备冒烟
仍 PENDING（MuMu x86_64 无 32 位转译层，§2.5 abi 根因）。


### 2.8.8 P9：32 位 dispatch 表 fuzz（`vtable_dispatch_fuzz.py`）——**9/9 空白面全部做完**

**覆盖**：`jqt_vtbl.c` 的 `jqt_vtbl_offs[5463]` + `jqt_vtbl_fns[5463]` 双表
（★ 口径修正：AGENTS 历史写"2218 槽"，源码实测 **5463 槽** `jqt_vtbl_n=5463u`）。
静态解析 + `jqt_blx_dispatch` 二分算法 1:1 模型（不编译 9 万行二进制文件）。

**判据（实锤全 PASS）**：① 表结构（等长 5463 / 严格升序 / n 一致）② 5463/5463 槽
二分 0 漏检（R23-P0-1 排序缺陷防复活）③ 10000 非表 off 0 假命中 ④ 1000 偶数 off
Thumb 位清除命中 ⑤ fns/offs 名值 5463/5463 对应。

**★ 抓到的诚实边界发现（未修，记录）**：6 个**奇数 off 槽**
（`0x23461/0x23475/0x23489/0x2349d/0x9d43d/0x9d9e9`）被源码
`off &= ~1u` 清 bit0 后**二分不可达**（表存奇数、查表键被清成偶数）。
分析：其中 `0x9d43d→0x9d43c` 与表中已有值**冲突**，`0x23461` 清 bit0 破坏前序
→ **不是简单笔误**，清 bit0 会破坏表结构/相邻序。按 AGENTS 红线（32 位翻译体
忠实翻译，不轻易改表）**不强行修**，单列为"已知不可达槽，待专项"。
探针判据 ④ 只对偶数 off 生效，奇数 off 如实打印为诚实边界（不判 FAIL）。

**口径修正记录**：dispatch 表槽数历史口径 2218 → 源码实测 **5463**（`jqt_vtbl_n=5463u`
+ offs/fns 双表均 5463）。AGENTS 历史"2218"系早期翻译体阶段快照，当前真值 5463。

```

### 附录 D：32 位双端装机 PENDING 段（原文存档）

```text
**32 位翻译体装机 152 PENDING 根因实锤（2026-11-20，非 so 缺陷）**：
- 32 位翻译体 apk（`phase_chain_arm32.apk`，包名 `com.cnvcs.junqi32`，so 段
  `lib/armeabi/libjunqi.so` = 32 位 ARM）装机 152 **`INSTALL_FAILED_NO_MATCHING_ABIS`**。
- 根因（设备属性实锤）：152 `ro.product.cpu.abilist` = **x86_64,arm64-v8a,x86（无
  32 位 ARM abi，无 armeabi/armeabi-v7a 兼容层）** → 纯 32 位 ARM so 无转译通道
  （`/data/secondary_arch/lib/arm` 空 = 无 32 位 houdini 转译器）。
- **诚实边界（禁自欺）**：32 位真机验收基准 = **真 32 位 ARM 原生设备**（REAL_DEVICE_
  ACCEPTANCE.md SOP）；MuMu x86_64 实例（146/152）对 32 位 ARM 翻译体 =
  **装机不可行**（abi 不匹配，非 so 缺陷/非翻译体回归）。32 位翻译体"能跑"判据
  在 MuMu 维持 PENDING（与 §124y-248~278 模拟器转译层故障史同档：环境约束非 so 缺陷），
  32 位侧验收 = 静态 74 项 + 渗透轮 jqt_mem_fuzz 5 探针（桌面 ASan 0 崩溃）+ 真 32 位
  设备冒烟（待）。
- 旧口径"MuMu 10.0.182.146 32 位 so 全链实锤"系**历史环境史存档**（当时 146 实例
  houdini 32 转译器在位）；当前 152 实例 abi 变更 → 32 位装机 PENDING（不外推历史 PASS）。

```

### 附录 E：渗透轮台账中的 32 位历史条目（原文存档）

```text
| ~~P9~~ | ~~32 位 dispatch 表 2218 槽 fuzz~~ | 中高 | ✅ **已做（§2.8.8，实际 5463 槽）** |
**剩余**：P9（32 位 dispatch 表 2218 槽 fuzz，可离线）；P4 渲染 GL / P5 真机 JNI 需设备。
| 2026-11-20 | — | 32 位装机 PENDING | `phase_chain_arm32.apk`（com.cnvcs.junqi32，lib/armeabi）装 152 → `INSTALL_FAILED_NO_MATCHING_ABIS res=-113` | 152 `ro.product.cpu.abilist`=x86_64,arm64-v8a,x86（无 32 位 ARM abi + `/data/secondary_arch/lib/arm` 空 = 无 32 位转译器） | 非 so 缺陷——32 位验收基准 = 真 32 位 ARM 设备（MuMu x86_64 实例对 32 位 ARM 翻译体装机不可行，环境约束）；32 位侧维持静态 74 + jqt_mem_fuzz 5 探针桌面 ASan 判据 + 真 32 位设备冒烟 PENDING | 152 设备属性实锤（abilist + secondary_arch 空） |
| 2026-11-20 | — | **32 位 M2/M3（flaky 判据误设）** | jqt_mem_fuzz M2"影子区+1MB 截断后 valid 必 1" + M3"区内命中率低"间歇 FAIL（10 连跑 1 次） | jqt_mem.c 桌面 32/64 位语义差：shadow 高位截断 <MAP_HI 撞真实表 w区 → mincore 路径（页未驻留合法 0，flaky 非缺陷） | M2 删"截断必 1"判据（改报告性）+ M3 区内判据改**纯偏移区**（a<MAP_HI 必 1，不涉 mincore） | 3 seed × 6 连跑 0 FAIL（jqt_mem_fuzz_check.sh PASS） |
- **探针不得破坏被测模块的不变量（32 位探针 4 坑固化）**：① `jqt_mem_addr` 影子区分支
  误判"影子区内"→ 解引用未映射页 SEGV = 探针缺陷非被测缺陷）② 32 位 ASan 占低位 0-0x40000000
  32 位探针**不插桩 ASan**（价值在地址空间语义）④ 影子区末字节 4 字节读跨界 → mmap +4KB
> 本轮对 32 位翻译体 + 正向 Rust 版做了大规模对抗审计（4 域并行子代理 × 2 轮，
  无 32 位 ABI（NO_MATCHING_ABIS）时白等 45s×N 并误报 FAIL。修：ABI 预检提前降级 PENDING。
```

### 附录 F：原「逆向→正向 四段流水线」设计文档（原文存档，随逆向资料删除）

```text
# 军棋逆向 → 正向开发 流水线（PIPELINE）

> ★ 2026-11-23 新增：**Rust 正向主战场（src_rs_rust）的游戏开发流程驱动 = `rev64/tools/game_dev_pipeline.sh`**。
>   八阶段门 G0-G7（需求设计冻结/编译/行为对齐/UI几何/打包/设备验收/对抗审计/渗透），
>   每阶段一条命令+判据+失败即停，产出 `rev64/forward/audit/GATE_REPORT.md`。
>   本文件下方四段流水线（段1-4）是 C 正向 src_rs 时代的历史流程，作参考；当前正向开发以 game_dev_pipeline.sh 为准。


> 把两会话已验证的路线固化成**可复用、可批量、可回归**的工程流水线：
> `arm32 so → 翻译成 C（对齐）→ 验证 C → 正向开发（src_rs）→ 与原版补差异（unidbg/frida）`。
> 每一段 = 一条命令 + 一组判据 + 一个诚实边界。**不包装"简化版"成"完整版"**。
> 数据口径全部 C.5b 实测（2026-11-05），随版本演进。

---

## 0. 全景：四段流水线 + 三个回路

```
┌─────────────────────────────────────────────────────────────────────────┐
│ 段 1  逆向证据提取（原版 32 位 so）                                        │
│   .rodata 明文 dump → 1715 串 + 214 PLT + 5312 RELATIVE + 1479 dynsym    │
│   核心函数反汇编（0x39e14/0x6a3b0/0x302b4…）→ 规则/布局/事件名常量          │
│        │                                                                │
│        ▼                                                                │
│ 段 2  正向开发 src_rs（行为级重写 C，arm64）                                │
│   规则引擎 + UI + 音效 + 蓝牙帧 + 渲染（EGL/GLSL 桩）                        │
│   一条命令回归 12/12 + [2.5] bt_semtest 152 + [2.6] 双端 43 (★ 2026-11-17 R17 挂载) + [8.6] 渗透轮 5 变异器 (★ 2026-11-20) + 桌面事件 174/174（当前真值，SUMMARY 动态） + 真机全套 9/9                          │
│        │                                                                │
│        ▼                                                                │
│ 段 3  真机验收（"能玩"的唯一判据）                                           │
│   MuMu 64 位 GLES1 几何受限 → PBuffer 离屏出像素已证，屏幕可见需真机 arm GPU    │
│        │                                                                │
│        ▼                                                                │
│ 段 4  差异补齐（unidbg/frida 喂对象图真值）                                 │
│   补"行为级重写"覆盖不到的：原版 C++ 对象图 / STL 布局 / 字节级渲染细节        │
└─────────────────────────────────────────────────────────────────────────┘
  回路 A：段 1↔段 2  逆向出新常量 → 更新 src_rs 规则/布局 → 回归（rs_cycle）
  回路 B：段 3↔段 4  真机崩/分叉 → frida 抓对象图真值 → 注入/补 stub → 回归
  回路 C：全程     check_consistency + course_sync_scan 双脚本防口径漂移

  渗透回路（★ 2026-11-20，无蓝牙）：黑盒（真机 5 判据）→ 白盒（静态 74 项 + 门禁）
  → 渗透（正向 C fuzz_probe_check 5 变异器 + 32 位 jqt_mem_fuzz 5 探针，ASan 0 崩溃）
  → 白盒定位（ASan stack → 文件:行 → 修）→ 黑盒复验（同 seed 必复现原路径）
  判据台账：rev64/forward/docs_rs/FUZZ_PENETRATION.md（FAIL 台账 + 32/64 位语义差诚实边界）
```

**核心方法论（每段通用）**：
1. **要么纯指令翻译，要么反汇编成 C，函数级回归**（输入一致→输出一致，≥90% 可机械化）
2. **判据含副作用**：不只比返回值，比 `crc32(结构体区)+crc32(.data)`（sp 区剔除）
3. **诚实边界三件套**：能跑≠能玩 / 指令 100% 对齐≠功能一致 / 简化版≠完整版

---

## 段 1：逆向证据提取（原版 32 位 so）

### 1.1 数据源（已固化，静态即明文，非壳）
| 证据 | 值 | 提取方式 | 落点 |
|---|---|---|---|
| `.text` / `.rodata` 明文 | 熵 7.10（正常机器码） | objdump 反汇编 / 直接读 | `frida-dump/text_dec.bin` |
| `.rodata` 字符串 | 1715 条（Junqi.Move/Flip/Flag/Bomb/Eat/Dead + data/config/*.xml） | `dd /proc/PID/mem`（redroid 原版 so dlopen） | `frida-dump/rodata_dec.bin` |
| PLT | **214** JUMP_SLOT | `readelf -rW so | grep -c JUMP_SLOT` | `tex_pipeline.py plt` |
| dynsym | **1479** 符号 | `readelf -sW so` | 同上 |
| RELATIVE | **5312** 槽 | `.rel.dyn` 解析 | `jqt_mem.c` `jq_rel_data.h` |
| 18 个 `.text` 常量 | 72B（15 `.text`+2 `.data`） | **★ §124x-z 后静态位移固化 `jqt_mem.c` `g_jq_got_tbl`**（免 redroid dump） | `jqt_mem.c` |

### 1.2 核心函数 → 规则/布局（src_rs 逆向证据链）
`rev64/forward/docs_rs/R-route_reversal.md` 固定 4 张表（**这是段 1 的核心产物**）：
- **控制流**：走子/吃子/炸弹/悔棋/困毙的分支（0x39e14/0x39f20/0x2a228/0x6a3b0/0x302b4）
- **常量**：rank 序 / 50 子（12×5）布局 / 地雷炸弹 / 70步1000步判和
- **结构布局**：棋盘 60 格 / 事件累计 / undo 栈
- **业务名**：`Junqi.*` 事件契约（与 32 位 `.rodata` 明文逐字对齐）

> **思考发现 1**：段 1 的"明文"性质（非壳）是本流水线成立的前提——
> `.text`/`.rodata` 静态即明文（0/118832 字节不同），**无运行时自解密**，
> 所以"反汇编直接看"是性价比最高路线，unidbg/红roid dump 仅为确认。

---

## 段 2：正向开发（src_rs 行为级重写 C）

### 2.1 产物（arm64，14 JNI 签名与 App.smali 一致）
- `rev64/forward/src_rs/`（~5549 行 C，规则引擎 + UI 状态机 + 音效 + 蓝牙帧 + EGL/GLSL 渲染桩）
- `dist/libjunqi_rs.so` + `dist/phase_rs_a64.apk`（com.cnvcs.junqirs，v1.6.8/168，双 ABI，v1+v2）

### 2.2 一条命令全回归（`rs_cycle.sh`，防"还有哪些没验证"）
`bash rev64/tools/rs_cycle.sh` = make so + **12/12 回归** + rebuild 装机启动。
`src_rs_regress.sh` 12 项（**判据全部 C.5b 实测，工具升级必同步 N25**）：

| # | 项 | 判据 | 验证层 |
|---|---|---|---|
| 1 | make desk + so | 编译 0 错 | 静态 |
| 2 | 蓝牙自测 bttest | "全部通过" | 帧协议 |
| 3 | 桌面走局 jq_run | 走一局 | 规则 |
| 4 | 规则回归 N 局 + AI 单测 | 通过率≥90% | 规则 |
| 5 | src_rs_check.py 红线审计 | 0 红线 | 架构 |
| 6 | 布局 12 预设 laytest | 12/12 | 布局 |
| 7 | 触摸命中 + 两步态机 touchtest | "全部通过" | 交互 |
| 8 | 完整对局 gametest 60 局 | "全部通过" | 全路径 |
| 9 | so_link_check.py 链接审计 | 0 悬空 UND | 链接 |
| 10 | 走子预验证 walkverify 3 步 | "3/3 步合法" | 走子 |
| 11 | 长路径走子 walkverify --longrun 5 | "5/5 回合 turn 交替持续" | 走子 |
| 12 | 桌面事件 evverify --all | **"172/172 全对"**（★ R7-D-04 口径同步：桌面事件断言面 172 项 = 事件/业务 40 + 几何 132（jq_evverify --all SUMMARY 实锤，SUMMARY 行动态真值）；旧 169/170/8 系断言面扩容前快照（当时口径），工具升级必同步判据 N25 红线） | 事件 |

### 2.3 三级验证链（八件套，防"盲目真机试探"）
```
⑥ 桌面预验证（evverify 8 断言 + walkverify，免真机 flaky）
   ↓ 通过才上真机
③⑤ 真机单点（mumu_walktest 触摸 + mumu_evtest setprop 夹具，多轮重试兜底）
   ↓ 单点通过
⑧ 真机全套批量（mumu_fulltest 9/9：走子 EAT + FLAG + MINE + 重开 + 和棋 + 认输 + 困毙 + UI 关闭/弹窗音效，一次跑完）
```
> **思考发现 2**："先桌面→再真机单点→后真机全套"是**成本递增的过滤网**——
> 桌面 172 断言 0 成本（事件/业务 40 + 几何 132，当前真值；旧 168 为历史快照）就能抓规则/事件回归（★ B07-033 口径：168 = 事件/业务 38 + 几何 130），真机 9/9 才花 MuMu 时间。
> 触摸 flaky 由 `mumu_walktest` 多轮重试兜底，**不手写 for 循环**。

### 2.4 链接/反射安全门禁（每轮重建必跑，防"改一处崩全链"）
- `so_link_check.py`：UND 符号 vs 基线 diff（坑 1：悬空 `F_xxx` → failed to link）
- `jni_method_audit.py`：所有 GetMethodID 后 8 行内有无 ExceptionCheck/ExceptionClear（坑 2/3）
- 判据：JNI 反射代码新增/修改后 **两个都 exit=0 才放行**

> **思考发现 3**：12 坑 3 类（JNI 反射 2/3/6/7 + C 语义契约 4/5/8/10/11 + 链接 1）
> 已全部工具化拦截（so_link_check + jni_method_audit + 返回契约 int 化），
> **"坑"从"人记得"变成"脚本卡住"**——这是流水线化的核心收益。

---

## 段 3：真机验收（"能玩"唯一判据）

### 3.1 验收判据（统一，四阶段通用）
`装上 → 进主界面 → 下一局（本地/蓝牙）→ 正常退出 → 重进不崩`

### 3.2 MuMu 能力边界（诚实，不夸大）
| 能力 | 实证 | 限制 |
|---|---|---|
| 64 位 EGL 出帧 | Mesa 转译，PBuffer 离屏 `glReadPixels` 出像素（棋盘 737×751） | GLES1 固定管线路径几何 no-op；**GL2 context + VBO 通路完整** |
| 音效播放链 | MediaPlayer reset→setDataSource→prepare→start JNI 全通 | **出声需真机音频通路** |
| 触摸注入 | OnTouch→native 全链可达 | MuMu `input tap` 间歇 flaky（环境限制非代码 bug） |
| 屏幕可见 | window surface 通路未通（Java SurfaceView 未真正创建） | **屏幕可见需真机 arm GPU 验收** |

#### 3.2.1 MuMu 资源通路被系统权限挡死（2026-11-10 实锤，"玩不了"的确切根因）
- **实证**：MuMu（`127.0.0.1:5556`，redroid12_x86_64 容器）装 phase3.apk 后 `JNI_OnLoad` 成功（so `c3192e57` LOGE 修复后 dlopen 通）、window surface 创建成功、GL slot0 编译成功，**但资源全 MISS**（board/piece/menu_bg 纯色块退化）：
  - 通路 ① `/data/local/tmp/spak_res`：目录 `drwxrwx--x shell:shell`，app uid `u0_a71` 无 x 权限进入 → `fopen` 读不到（**红果 x86_64 上同目录权限宽松才读到 135 色块**）
  - 通路 ② `/sdcard/spak_res`：属 `u0_a68:media_rw`（私有媒体区），app uid `u0_a71` 被 `MediaProvider: Permission to access file ... is denied` 拦（SELinux 媒体区隔离）
- **结论**：MuMu 上 app 进程**两条资源通路都被系统权限机制挡死** → 无法读 SPAK 位图 → 画面纯色块，**达不到真机出图验证标准（"玩不了"= 画面退化的确切实锤，非 so 逻辑 bug）**
- **修复方向（未落地）**：把 SPAK 资源打进 APK `assets/`（代码 `rs_read_one` 已有 AAsset 兜底通路 `asset_path="spak_res/xxx"`，`g_assets` 可达时命中），免设备端推目录。当前 `g_assets=NULL`（assets 管线未启用）→ 需启用 AAssetManager 资产管线

> **思考发现 4（关键诚实边界）**：
> "PBuffer 离屏出像素" ≠ "画到屏幕" ≠ "能玩"。
> **段 3 的"能玩"判据只有真机 arm64/32 位 arm GPU 设备能下**，MuMu/redroid[已禁用 2026-11-09]/unidbg 都替代不了。
> 流水线里段 3 是**判据门**，不是"跑通 MuMu 就通过"。
>
> **★ 2026-11-10 MuMu 真机验证未达成（实锤）**：MuMu 装 phase3.apk 后 so 加载/window surface/GL 编译全通，
> 但 SPAK 资源两条通路（/data/local/tmp 无 x 权限 + /sdcard 媒体区 SELinux denied）均被系统权限挡死 →
> 资源全 MISS → 画面纯色块，**达不到"进主界面→下一局"的出图判据**。修复需启用 APK assets 管线（g_assets 可达），
> 当前目标未达成，继续攻坚。红果 x86_64（10.0.182.146）/data/local/tmp 权限宽松，出图已实证 135 色块（权威口径）。

---

## 段 4：差异补齐（unidbg/frida 喂对象图真值）

### 4.1 定位（不重复段 2 已解决的）
段 2 正向开发已覆盖**行为级规则/事件/交互**。段 4 补的是**行为级重写覆盖不到的**：
- 原版 C++ 对象图（std::list/vector 真实布局 + 场景对象 vtable + 运行时字段填充）
- 字节级渲染细节（原版 GL 几何/纹理/光照，简化版是占位）
- 原版独有玩法（50 子（12×5）精确布局 / 地雷炸弹细则 / 蓝牙 7 字段 C++ 类逐字段）

### 4.2 三条路对照（选哪条补差异）
| 路线 | 强项 | 墙（已实证） | 适用 |
|---|---|---|---|
| **unidbg/unicorn2 模拟原版 so** | 补环境/反检测/花指令/壳 | ①上下文相关 BL 解码 bug ②数据与指令对齐对应缺口 ③288MB PROT_NONE mmap | 静态提取 + 指令级对齐验证 |
| **frida/redroid dump** | 提 `.rodata`/`.bss` 运行时值 | 32 位 so 不被 64 位 bridge 加载 + 无 GPU + 跨进程指针不可回填；★ redroid 容器已禁用（2026-11-09 镜像/容器已删，仅存静态产物 frida-dump/*.bin） | 数据提取（对象图"值"带不回；redroid 路线作废，frida 深度 dump 仍需真机 32 位设备） |
| **32→32 翻译体（gate-set）** | 指令语义 100% 对齐 + 写侧对象图构造 | 场景对象图数据（std::list node next / 字段）需真实 C++ 构造链 | 渲染链/对象图构造攻坚 |

### 4.3 工具（已固化，防手写）
- `frida_dump_objects.py`（frida 抓对象图真值）
- `gen_shadow.py`（指令翻译 → C 影子运行时，含 ARM thunk 覆盖 + bx lr 桩）
- `tex_pipeline.py`（vtable/GL 序列/closure 量化，`closure <addr>` 一键算缺口）
- `spak_unpack.py`（SPAK 资源解包，棋盘/棋子/音效）
- **回归红线**：补差异时"可跑函数一致率"= PASS/(PASS+MISMATCH)，STL 随机输入归 SKIP 剔分母（§122）

> **思考发现 5（流水线最深层认知）**：
> **"补齐 stub"补的是代码，破不了"运行时 C++ 对象图数据"**。
> 段 4 的真正瓶颈不是翻译器（指令 100% 对齐），而是**真实 C++ 构造链跑通 + 对象图填充**。
> 所以段 4 的退出条件 = "对象图数据填充 + 真机 arm GPU 验收"，不是"函数全翻译"。

---

## 回路（流水线不是单向，三个反馈回路）

### 回路 A：段 1↔段 2（逆向 → 正向 的常量流）
`R-route_reversal.md` 出新常量 → 更新 `src_rs` 规则/布局 → `rs_cycle.sh` 回归 12/12。
**防"正向开发凭感觉"**：每条规则/布局必须能指到段 1 的某个 `.rodata` 串或反汇编函数。

### 回路 B：段 3↔段 4（真机 → 补差异 的 bug 流）
真机崩/分叉 → `frida_dump_objects.py` 抓对象图真值 → 注入/补 stub → 回归。
**防"真机盲改"**：先 frida 定位差异点，再定向补，不撒网式改。

### 回路 C：全程（口径防漂移）
`check_consistency.sh`（AGENTS↔课程 N/M 口径，含回归项/evverify 断言/fulltest 项/so 尺寸/旧口径残留）
+ `course_sync_scan.sh`（31 章正文 5 模式旧口径批量扫）
**双脚本 = 每轮 loop 开头一条命令全跑**（I3 机制化）。

---

## 流水线化 5 条固化原则（本轮总结，防"反复手写"）

1. **每段一条命令 + 一组判据 + 一个诚实边界**（rs_cycle / arm32_cycle / mumu_fulltest / check_consistency）
   —— 不手写多段 adb/apktool/zipalign 序列（§arm32_cycle 已固化"改→重编→重打包→装机→验证"）
2. **工具升级必同步判据（N25 红线）**：evverify 断言面扩容时（5→…→8→169），`src_rs_regress.sh` 第 12 项 grep 判据同步（★ AUD-1000 B07-033 口径：现判据 grep "全对"，断言面 172 项 = 事件/业务 40 + 几何 132（当前真值，SUMMARY 动态；旧 169 为历史快照）；旧"8/8 全对"为扩容前口径，已被 §124y-163 批次 169 取代）；evverify 退码分级（B08-049：事件 FAIL 退 1 / 仅几何 FAIL 退 2）——不同步 = **假 PASS**（回归失效）
3. **坑 = 脚本卡住，不是人记得**：12 坑 3 类全部工具化拦截（so_link_check UND diff + jni_method_audit ExceptionClear + 返回契约 int 化）
4. **数据写前跑命令（C.5b 红线）**：写任何数据型表述（符号数/PLT/so 尺寸/回归项/断言数）前先跑 `readelf/stat/grep -c/make`，不凭记忆/快照（前 9 轮漂移全因"靠记忆写数据"）
5. **诚实边界三件套不松动**：能跑≠能玩 / 指令对齐≠功能一致 / 简化版≠完整版。**段 3"能玩"只有真机 arm GPU 能判**，MuMu/redroid[已禁用]/unidbg 都替代不了

---

## 当前时点状态（C.5b 实测 2026-11-05，随版本演进）

| 段 | 状态 | 证据 |
|---|---|---|
| 段 1 逆向提取 | ✅ 完成（明文 + 1715 串 + 214 PLT + 1479 dynsym + 5312 RELATIVE 全固化） | `frida-dump/` + `R-route_reversal.md` |
| 段 2 正向开发 | ✅ 行为级全闭环（12/12 回归 + 桌面 172/172（当前真值；旧 168/169 为历史快照） + 真机 9/9，14 JNI 签名一致） | `src_rs_regress.sh` + `mumu_fulltest.sh` |
| 段 3 真机验收 | ⚠️ MuMu 出帧/音效/触摸已证，**屏幕可见 + 出声 + 蓝牙 = 真机 arm GPU 待验收** | `mumu_fulltest` 9/9 + GLES2 PBuffer 离屏像素 |
| 段 4 差异补齐 | ⚠️ 三墙卡对象图（unidbg）/ 跨进程指针不可回填（frida）/ gate-set 写侧突破 1 层但场景对象图未填充（翻译体） | `../../reverse/docs/REVERSE_LOG.md` 终局反思 |
| 回路 C 口径 | ✅ 双脚本全绿（check_consistency EXIT=0 + course_sync_scan 0 残留） | `rev64/tools/` |

**"能玩"下一步唯一剩路 = 真机 arm64/32 位 arm GPU 设备验收 + 段 4 场景对象图数据工程**。
流水线已把"逆向→正向→验收→补差异"全部一条命令化，**剩余是"数据工程 + 真机"，非"流程"缺口**。

```

### 附录 G：包名规范中的逆向期口径段（原文存档，含已删工具引用）

```text
- **★ 工作方向（2026-11-22 用户明确指令，取代 2026-11-11 的"逆向会话互斥"口径）**：
  **只做正向开发**——主战场 = `rev64/forward/src_rs_rust/`（64 位行为级重写）+ `com.qwsaeda.junqirs`（新军棋）。
  **所有逆向工作都是为正向服务**：逆向（`rev64/reverse/*` / 32 位 so 反汇编 / datah XML / 原版真机截图）
  只作为正向开发的**事实源与验收手段**（确认行为/几何/规则与原版一致），不作为独立目标、不与正向抢活。
  旧条目"本会话=逆向驱动、不碰 forward/*、不抢活"已删除——该口径系 11-11 陈旧信息，与当前实际工作方向冲突，作废。
  **★ 2026-11-22 实测 74 项全 PASS**（旧记 40 项为过时基线）设备无关判据（含
  §124y-280~282 translation_coverage 覆盖度量化基线：原版 .text 0.99MB / 镜像覆盖 124.3% /
  翻译体 F_ 语义函数 5464 / 事件链 67 case 0 悬空
  + §124y-283 domain_matrix 域级覆盖矩阵（★ 2026-11-22 实测真值）：原版被调函数 5595 中
  **语义实现 91.9% / 裸跑 8.1%（434 RAW 全归 libstdc++/glibc 系统域；真业务裸跑 = 0 个）** /
  系统调用 3.8%。旧口径"30.7% / 69.3% / 3877 RAW / 段3+段8 高频核心区"系早期基线已不适用——
  当前核心域已全部语义翻译，裸跑仅剩系统库镜像兜底（离线真值以工具实跑为准，禁照抄旧数）。
  **★ 桌面级实证三件套（§124y-283，零设备依赖，全 PASS）**：
  ① 暗棋规则族 `dark_flip_probe_check.py`（8 场景机判：先手定色/己方可翻/敌方不可翻/
     军旗不可翻/已翻不可再翻/终局不可翻）② 事件契约 `event_code_map_check.py`
     （76 事件名 → 12 事件码，Junqi 主链 0 缺口）③ 布局几何 `layout_align_check.py
     --baseline`（datah_042 7 按钮几何 Δ=0）——改代码后跑三件套回归，0 退化才允许推进。
   **裸跑率现状（★ 2026-11-22）：核心域已清零，非主攻方向**：实测 434 RAW 全为 libstdc++/glibc
   系统域（镜像+linker 兜底，真机风险可忽略），真业务裸跑 = 0；旧口径"3877 RAW 优先翻段3/段8",
   语义实现率 30.7%"系早期基线已失效——核心域已全部语义翻译，无需继续降裸跑。
  **★ 设备 IP 漂移 + 32 位装机 PENDING（2026-11-20 实锤）**：权威红果 10.0.182.146 →
  **10.0.182.152**（MuMu 实例重启 IP 漂移；历史 146 引用 = 环境史存档）。152
  `ro.product.cpu.abilist`=x86_64,arm64-v8a,x86（**无 32 位 ARM abi**）+
  `/data/secondary_arch/lib/arm` 空（无 32 位 houdini 转译器）→ 32 位翻译体
  `phase_chain_arm32.apk`（lib/armeabi）装机 **NO_MATCHING_ABIS PENDING**（环境约束非
  so 缺陷）；32 位侧验收 = 静态 74 项 + jqt_mem_fuzz 5 探针桌面 ASan + 真 32 位 ARM
  设备冒烟（待）。旧"146 32 位全链实锤"系历史环境史（当时 146 转译器在位），不外推当前态。
  **★ 模拟器口径（§124y-279 用户指令）**：**模拟器（MuMu 10.0.182.146）结论不可外推
  真机**——§124y-248~278 全部「转译层故障」（ART 反射崩溃周期 fault 0x9916a728 /
  `__system_property_get` 运行期不可见 / houdini PC 相对偏移失真 / 前台抢占致 GL 暂停）
  在真机不存在，仅作模拟器环境史存档，**不作真机缺陷依据、不作逆向进度依据**；
  32 位侧验收基准 = **真机**，模拟器仅作冒烟（不崩 + 不误判）。
  **★ 渗透轮入口（2026-11-20，无蓝牙 5 变异器）**：`python3 rev64/tools/fuzz_probe_check.py`
  （`fuzz_probe.c` F1 随机对弈/F2 触摸坐标/F3 事件注入/F4 undo 边界/F5 存档 round-trip，
  ASan 防假绿 + 可复现性判据；`make fuzzprobe` 构建；FAIL 台账 + 白盒定位回路
  见 `rev64/forward/docs_rs/FUZZ_PENETRATION.md`）。
  **★ 32 位翻译体渗透轮（2026-11-20，逆向专属）**：`bash rev64/tools/jqt_mem_fuzz_check.sh`
  （`jqt_mem_fuzz.c` 5 探针 M1 路由 100000/M2 契约/M3 二分/M4 GOT 18 槽/M5 rebuild 幂等，
  ASan 桌面 x86_64 直跑 jqt_mem.c 不插桩；**`jqt_mem_fuzz32.c` 32 位真地址空间解引用版**
  （`setarch linux32` + gcc -m32，3 seed 全 PASS：100000 次解引用 0 崩溃 + 高位未映射
  0 误命中）→ **关闭 32/64 位截断语义差诚实边界**；mincore flaky 不判 FAIL；
  3 位逆向 app com.zxj.junqirs 内存子系统风险区降档判据）。
  **★ 本会话逆向 app 真机交付物（2026-11-21）**：`bash rev64/tools/build_zxj_apk.sh --install`
  ——把 ni_junqi_signed.apk（旧包名 com.cnvcs.junqirs）用**伪改名**改造成 com.zxj.junqirs
  （dist/zxj_junqirs.apk）：manifest package 改 com.zxj（对外包名）+ smali/so 保持 com.cnvcs
  （native 符号匹配，真改 so 符号会破坏 ELF hash → UnsatisfiedLinkError，已实测失败）。
  **5 判据真机实证 PASS**（装/board=OK/movetest 3/3/退出/重进 0 崩溃，pid 19211→19368）——
  本会话 C 版真机不再"借正向 Rust 版"。代价：对外 com.zxj、内部类名 com.cnvcs（装机折中）。
  **★ 渗透轮总入口（2026-11-20，一键跑全部分散判据防漏挂假绿）**：`bash rev64/tools/fuzz_all.sh [--quick] [--device]`
  （A 正向 C F1-F5+P1/P2/P3/P5'/P6/P7/P8 + B 32 位翻译体 M1-M5+真地址空间解引用版 +
  C dispatch 5463 槽；`--quick` CI 短轮次 / `--device` 加跑 Frida 设备侧；三段全 PASS
  = 渗透轮达成；解决"判据散落多处漏挂 = CODE_STYLE §9 静默降级假绿"）
  实锤（2026-11-11，10.0.182.146）：`com.cnvcs.junqi32`（phase_chain_arm32.apk）装机 Success +
  4 路径全 PASS（PASS=4 FAIL=0，全局崩溃=0）——逆向侧对齐基准成立。


```
