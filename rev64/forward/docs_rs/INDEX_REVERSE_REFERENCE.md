# 逆向参考资料归整索引（正向开发的事实源）

> 定位：**逆向只作为正向开发的事实源与验收手段**，不作为独立目标（AGENTS.md 2026-11-22 口径）。
> 本索引把所有逆向资料归整到一处，供正向审计/开发按需查证。
> 数据来自 2026-11-23 实盘扫描。C 源码同样只作参考。

## 0. 两处口径纠正（先读）
- `jni_reversal_report.md` 标题写"15 JNI"——B09-001 已纠正为 **14** 个 JNI 导出。
- AGENTS.md 写 spak_res "883 资源 / 970 文件"——实盘为 **971 文件**（883 .bin + 55 .png + 14 .wav + 3 .ttf + 16 杂项）。

## 1. 逆向主树 `rev64/reverse/`（130 文件）
| 子目录 | 内容 | 关键文件 / 规模 |
|---|---|---|
| `src/` | 32 位 so 翻译体源码（GL2/SPAK/规则/蓝牙）| 18 文件 ~3894 行：`junqi_jni.c` / `game_logic.c` / `bt_net.c` / `render_gles2.c` / `spak_load.c` |
| `src_jni_translated/` | **32 位 R6 机械翻译体** | 55 文件 ~446k 行：`jqt_vtbl.c`（9.88MB，dispatch 表）、`jq_texdata_board.h`/`jq_board_px.h`（各 6.77MB）、`jqt_OnCreate_full.c`（1.46MB）、`jqt_mem.c`、`jq_rs_rules.c`（40KB）、`jq_rs_walkbridge.c`、`jq_rs_layout.c`；`dist/` 4 个 fuzz/image 产物 |
| `src_shadow/` | jq_rt/jq_jni 影子运行时 | 6 文件 ~2679 行：`jq_imports.c` / `jq_jni.c` / `jq_rt.c` |
| `phases/` | 逆向笔记（§1-§124zz）| `REVERSE_NOTES.md`（索引）+ 4 个连续段文件（01_basics §1-83 / 02_unidbg §84-100 / 03_mechanized §101-106 / 04_shadow_r6 §107-124zz）+ R0-R6 阶段文档 + `hand_route.md` |
| `docs/` | 规范/经验库 | **`REVERSE_LOG.md`（7.16MB / 119k 行，§1→§124y-1960，主经验库）** + `LESSONS.md` / `REAL_DEVICE_ACCEPTANCE.md`（32 位真机 SOP）/ `SO2JAVA_CALLBACKS.md` / `FORWARD_HANDOFF.md` / `REL_RELOCATION_AUDIT.md` / `CONVENTIONS.md` |
| `analysis/` | 静态分析真值数据 | `callgraph.txt`（24.6k 行）/ `got_map.txt`(227) / `plt_map.txt`(214) / `func_boundaries.txt`(7.5k 行) / `rodata_strings.map` / SPAK key（32B）/ `jq_event_tbl_fill_289B.bin`（事件掩码表真值）/ `jni_export_syms_14.json` / 方法文档若干 |

## 2. Frida 工作流 `frida-dump/`（30 文件）
- **文档**：`FRIDA_NOTES.md`（731 行，13 节）——18 地址 dump / Jnitrace / server 部署 / Stalker 指令级模板 / §十二 .bss dump 基准（16 槽+17×17 事件表+scudo）/ §十三 事件分发完整数据模型（74 名→17 码→42 code→24 handler）。
- **明文 dump**：`rodata_dec.bin`（118KB .rodata 明文）/ `rodata_strings.txt`（1729 条）/ `rodata_plain_full.json` / `bss_offsets_static.json`。
- **脚本**（18 个 ~1818 行）：`frida_run.py` / `bss_dump_align.py` / `stalker_trace.py` / `frida_construct_singleton.py` 等。

## 3. unidbg 课程 `course_unidbg/`（144 文件）
31 章（ch01-ch31，4 目录：basics/principle/practice/counterpart）+ 14 根文档（`INDEX.md` / `AUDIT_LOOP.md`(130KB) / `APPENDIX_B_ELF_BUILDING.md` / `CORE_CHALLENGES.md` 等）+ `assets/`(58 PNG) + `videos/`(35 MP4)。

## 4. 根级逆向文档
- `REVERSE_PLAN.md`（3.2KB，32→64 全对齐计划）
- `jni_reversal_report.md`（842 行，14 个 JNI On* 逐个反汇编 + 全局态/vtable）
- `JAVA_LAYER_ANALYSIS.md`（169 行，原版 Java 薄壳 smali 分析）

## 5. SPAK 资源真值 `rev64/dist/spak_res/`（971 文件）
883 `.bin`（datah/datax XML 资源）/ 55 `.png` / 14 `.wav` / 3 `.ttf`。
关键 datah：`datah_001`(声音) / `datah_006`(☰) / `datah_041`(难度) / `datah_042`(布局基准) / `datah_050`(对局信息) / `datah_062`(新局) / `datah_067`(BT ☰) / `datah_072`(联网) / `datah_107`(复盘条) / `datah_183`(棋子图集 212×280)。
→ **UI 几何/渲染的事实源**（正向 `ui.rs *_ORIG` 常量多源于此）。

## 6. 逆向工具链 `rev64/tools/`（约 120 个逆向相关 / 共 233）
- 静态探针：`so_probe.py`（7 子命令）/ `dispatch_insert.py` / `thunk_code_map.py` / `link_audit.py` / `t32_to_a64.py` / `tex_pipeline.py`
- 矩阵 fuzz：`got_plt_matrix_fuzz.py` / `reloc_matrix_fuzz.py` / `vtable_dispatch_fuzz.py` / `event_tbl_matrix_fuzz.py`
- 覆盖/域矩阵：`translation_domain_matrix.py` / `translation_coverage_check.py` / `rules_fork_check.py` / `rust_anything_check.py`
- 门禁脚本：`arm32_static_evidence.sh`（74 项）/ `arm32_hook_check.sh` / `arm32_verify_all.sh` / `fuzz_all.sh` / `jqt_mem_fuzz_check.sh`
- 索引文档：`TOOLS.md` / `STATIC_EVIDENCE_INDEX.md`（38 项逆向静态证据）
- unidbg 诊断：`rev64/tools/unidbg/Diag*.java`（8 个）

## 7. 其他逆向产物 `rev64/dist/`
- so：`libjunqi_arm32_aligned.so`(9.5MB) / `libjunqi_arm_shadow.so`(14.5MB) / `libjunqi_arm64_aligned.so`(7.5MB)
- 反汇编：`rev64_full.S`(31.5MB)
- 事件表：`event_code_map.json`(73 名→码) / `event_names_76.json`
- APK：`phase_chain_arm32.apk` / `zxj_junqirs.apk`（逆向 app）
- 构建脚本：`rev64/build_*.sh` / `ROADMAP.md`

## 规模汇总
| 类别 | 文件数 | 文本行 |
|---|---|---|
| `rev64/reverse/` | 130 | ~177k（含 119k 行 REVERSE_LOG）|
| `frida-dump/` | 30 | ~10k |
| `course_unidbg/` | 144 | 31 章 + 14 文档 |
| 根级逆向文档 | 3+1 | ~1k |
| `spak_res/` | 971 | — |
| 逆向工具 | ~120 | — |
| **合计** | **~1500** | — |
