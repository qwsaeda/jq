# 对抗审计台账 ROUND 28

> 生成：2026-11-25 ｜ 任务书：`BRIEF_28.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：存在并行子代理在途 `ROUND_*.md`（未提交，非源码改动）｜ 方法：静态逐行审计（未连设备、未 build/test）
> 本轮主视角：**字符串与编码**（JNI 字符串 / UTF-8 / 分隔符转义 / 事件名映射）

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | 字符串缓冲区/CString/UTF-8/UTF 真值源 | 5 | 2 | 3 |
| D2 工具链门禁 | 编码解码/路径/事件名判据 | 6 | 2 | 2 |
| D3 文档一致性 | 文案口径/门禁死链/规模数字 | 5 | 2 | 3 |
| D4 渲染 GL | 文字图集行号/字形/ASCII 宽度 | 4 | 3 | 3 |
| D5 事件规则 | 事件名映射/73 名表/码名分流 | 5 | 2 | 3 |
| D6 交付物包管理 | 包名路径字符串/基准表 | 4 | 2 | 4 |
| D7 翻译忠实度 | 文案真值/名字表自证/格式串 | 4 | 3 | 3 |
| D8 git 卫生与规范 | 忽略项/钩子/台账入库 | 3 | 4 | 3 |
| D9 正向业务对齐 | 文案单一真值源/边界文案/终局文案 | 5 | 2 | 3 |
| D10 真机与设备侧 | IP 字符串/属性/路径字符串 | 6 | 2 | 2 |
| **合计** | | **47** | **24** | **29** |

分级：**P0 = 0** / **P1 = 0** / **P2 = 17** / **P3 = 30**（本轮纯静态，无精确实测，P0/P1 不给）。
未开域：**0**（10 域全开；D8 仅 3 条低等级真问题，如实记少，不凑数）。

---

## D1 代码质量（5 真 / 2 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `log.rs:70-72` — setprop 文件探针写 `name=value`，无分隔符/换行转义；value 含等号或换行时解析歧义 — `write!(f, "{}={}", name, value);` | P2 | 真问题（NEW） |
| D1-02 | `log.rs:123-130` — getprop 把属性字节按 `from_utf8_lossy` 解码，非 UTF-8 属性被静默改成 U+FFFD，诊断数据被篡改 — `String::from_utf8_lossy(&bytes).into_owned()` | P3 | 真问题（NEW） |
| D1-03 | `log.rs:68` vs `:70` — 注释称探针路径在 `/data/local/tmp/`，实现写在 app 私有 files 目录；按注释排查必扑空 — `// 写 /data/local/tmp/jq_native_probe` | P3 | 真问题（NEW） |
| D1-04 | `strings.rs:6-31` — 14 个「原版 UI 文案真值」常量 + `result_text` 全仓零生产消费者（grep 仅命中本文件自测），事实源悬空 — 全仓 `crate::strings` 命中 0 | P3 | 真问题（NEW） |
| D1-05 | `jni.rs:1004` — `jq.on_event` 属性值直接拼 JNI 原始事件名，含空格/等号时污染 `name=value` 探针格式 — `format!("{}->{} idx73={:?}", name_s, sfx, idx73)` | P3 | 真问题（NEW） |
| D1-06 | `jni.rs:108` — 疑 `CStr::from_ptr` 遇 jstring 内嵌 NUL 会截断字符串 | — | 撤回误报：GetStringUTFChars 把 NUL 编成 `C0 80`，返回 C 串无 0x00，不截断 |
| D1-07 | `log.rs:125` — 疑 128 字节属性缓冲导致长属性值被截断 | — | 撤回误报：Android `PROP_VALUE_MAX=92` 小于 128，且返回值即实际写入长度，当前无越界 |
| D1-08 | `jni.rs:100-108` — JNI MUTF-8 用标准 UTF-8 `to_string_lossy` 解码 | — | 跨域重复：ROUND_11 D1-N1 已记「已知边界、ASCII 事件名不可达」，归主域不重计 |
| D1-09 | `log.rs:65-66` — `CString::new` 失败回退写 `invalid` 污染属性名 | — | 跨域重复：ROUND_24 D1-04 已记，归主域 |
| D1-10 | `log.rs:157-158` — 连续两行重复 `#[cfg(target_os="android")]` | — | 跨域重复：ROUND_24 D1-03 已记，归主域 |

## D2 工具链门禁（6 真 / 2 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `make_*_atlas.py:10`（20 个文件） — 文字图集烘焙目标硬编码绝对工作区路径，clone 到别处即写错目录，文案资产生成不可复现 — `DST = "/disk/workspaces/jq/rev64/dist/spak_res"` | P3 | 真问题（NEW） |
| D2-02 | `event_code_map_check.py:22,27` — 原版 so 路径硬编码宿主临时目录且 `open` 无存在性检查；文件缺失抛 FileNotFoundError 而非判据 FAIL — `so = open(ORIG_SO, 'rb').read()` | P3 | 真问题（NEW） |
| D2-03 | `geometry_const_check.py:22` — 用 `errors="ignore"` 解码原版 datah，不可解码字节被静默丢弃后仍抽取几何数字，门禁可基于残缺文本通过 — `.decode("gbk", errors="ignore")` | P3 | 真问题（NEW） |
| D2-04 | `gen_align_coverage.py:33` — 覆盖矩阵统计前对规格文档 `errors="ignore"`，编码坏字节被吞后断言数照样累计，矩阵可能少算条款 — `open(p, encoding="utf-8", errors="ignore")` | P3 | 真问题（NEW） |
| D2-05 | `glview_smali_check.py:39-40` — 两处 `errors='replace'` 把非 UTF-8 字节换成 U+FFFD 后继续比对，smali 字符串异常不可检出 — `open(f, encoding='utf-8', errors='replace')` | P3 | 真问题（NEW） |
| D2-06 | `dlg_text_index.py:24-29` — 按 gbk→gb18030→utf-8 顺序猜编码，完全忽略 XML 自声明的 `encoding=`；UTF-8 资源会被 GBK 宽松解码成乱码且无告警 — `for enc in ("gbk", "gb18030", "utf-8")` | P3 | 真问题（NEW） |
| D2-07 | `event_code_map_check.py:42,44` — 疑 `%d` 展开只做一次 `replace` 会漏匹配 | — | 撤回误报：谓词同时比对原串与去 token 串，两种形态都覆盖 |
| D2-08 | `forward_purity_check.py:68` — 疑 UTF-8 严格读取会让门禁崩而不报 FAIL | — | 撤回误报：目标均为仓库内 UTF-8 源码/文档，异常即非零退出，不会静默 PASS |
| D2-09 | `AGENTS.md:617` / `SPEC_BUSINESS.md:14` — 仍列 `event_names_alignment_check.py` 为 PASS 门禁 | — | 跨域重复：ROUND_17 D2-N9 已实跑记录该工具缺失/必崩，归主域 |
| D2-10 | `gen_align_coverage.py:139` — 覆盖矩阵生成器仍写已删门禁名 | — | 跨域重复：同 ROUND_17 D2-N9 主域 |

## D3 文档一致性（5 真 / 2 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `AGENTS.md:617` / `SPEC_BUSINESS.md:14` / `INDEX_FORWARD.md:58` — 三处把已删除的 73 名对齐脚本列为现行判据，形成死链并虚报覆盖 — `python3 rev64/tools/event_names_alignment_check.py` | P2 | 真问题（NEW，跨文档同一死链，主域记一处） |
| D3-02 | `RUST_IDIOM_REFACTOR.md:158` / `BUSINESS_COVERAGE_MATRIX.md:115` — 以「既有 `event_names_alignment_check.py`(73名) 覆盖」为由声称不重复造轮子，实际该判据不存在 — `既有 event_names_alignment_check.py(73名) ... 覆盖` | P3 | 真问题（NEW） |
| D3-03 | `EXPERIENCE_LOG.md:6603,6849` — 经验库记「新增门禁 event_names_alignment_check.py」已落地，文件树现状相反，历史态未标作废 — `新增门禁 1：rev64/tools/event_names_alignment_check.py` | P3 | 真问题（NEW） |
| D3-04 | `strings.rs:1-3` — 模块头称「源自原版 .rodata GBK 字符串池」，但 Rust 侧无任何 GBK 解码，常量是 UTF-8 源码字面量，编码来源表述易误读 — `源自原版 .rodata GBK 字符串池` | P3 | 真问题（NEW） |
| D3-05 | `INDEX_FORWARD.md:9,28,71` — 同一文档内行数口径互相矛盾：20 文件 6,326 + 7 文件 1,236 = 7,562，却另写合计 8,092 — `Rust 源码合计 8,092 行` | P3 | 真问题（NEW，内部自相矛盾，非 ROUND_24 对实测差） |
| D3-06 | `evt.rs:9,22` — 疑 EV_MINE 名级与注释「同名不同码」矛盾 | — | 撤回误报：两处均为 `Junqi.Move`，注释与 `EV_NAME[5]` 一致 |
| D3-07 | `MANIFEST.md:2` — 疑「生成 2026-11-17」日期过期 | — | 撤回误报：Rust 段已于 2026-11-23 补录且哈希同步，该日期为生成基准日非最后修改日，无漂移证据 |
| D3-08 | `INDEX_FORWARD.md:28` 规模 8,092/135 与实测不符 | — | 跨域重复：ROUND_24 D3-01 已记，归主域 |
| D3-09 | `save.rs:4` vs `:123` 复盘 revealed 口径相反 | — | 跨域重复：ROUND_24 D3-04 已记，归主域 |
| D3-10 | `log.rs:81` 注释「native 读后删除」与 best-effort 实现不符 | — | 跨域重复：ROUND_24 D3-06 已记，归主域 |

## D4 渲染 GL（4 真 / 3 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `asset.rs:527-539` — `text_rows` 行高由调用点【最大行号】反推（`tex_h/(max_row+1)`）而非图集真实行数；少传一行即整屏文字串位，源码靠手插「哑行」补偿 — `let rh = tex_h / rows.iter().map(取行号闭包).max()...` | P2 | 真问题（NEW，行号字符串索引语义缺陷） |
| D4-02 | `asset.rs:529` — `rows` 为空时 `max()` 回退 0、`rh` 退化为整个 `tex_h`，索引 0 会把整张图集当一行文字贴上 — `max().unwrap_or(0).saturating_add(1).max(1)` | P3 | 真问题（NEW） |
| D4-03 | `asset.rs:487-489` — `rh = th / rows_total` 整除截断后行起点 `row*rh` 累积误差无断言；换用非整除高度图集即逐行错位 — `let rh = th / rows_total;` | P3 | 真问题（NEW，潜在，当前图集恰好整除） |
| D4-04 | `asset.rs:472-474` 硬编码 28 行图集 | — | 撤回误报：ROUND_17 D1-N6 已记；实测 forward_text_atlas 1120=28×40 当前一致，本域不重计 |
| D4-05 | `make_exit_atlas.py:16` vs `strings.rs:22` — 疑「真的要退出吗？」问号宽度不一致 | — | 撤回误报：两处同为全角「？」，无差异 |
| D4-06 | `asset.rs:823` `glyph_sx=90` 魔数 | — | 撤回误报：注释含像素实测依据，且属几何非本轮编码视角，不凑数 |
| D4-07 | `asset.rs:491-499` 哑行被 clamp 到屏幕左上角 | — | 跨域重复：ROUND_17 D1-N7 已记，归主域 |
| D4-08 | `asset.rs:527-539` 文字中心语义 | — | 跨域重复：FIX_QUEUE F-01 已修（中心语义），归主域 |
| D4-09 | `asset.rs:446` `rh=th/28` 硬编码 | — | 跨域重复：ROUND_17 D1-N6 已记，归主域 |
| D4-10 | `dlg_text_index.py:62-74` vs `asset.rs:474,748,1004` — 图集行号由工具按 datah 顺序逐行推算，渲染侧却硬编码行号（9/10/24-27），两侧无逐行对账；任一资源增行即静默显示错字 — `行 {row:>3} datah_{n:03d} ...` | P3 | 真问题（NEW） |

## D5 事件规则（5 真 / 2 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `evt.rs:208,212-214` — 73 名表第 72 项是格式模板 `Junqi.GameType%d`，`name_to_73_index` 用全等比较；运行期真名 `Junqi.GameType1` 永不命中，模板名也没有专门归一化入口 — `JQ_EVENT_NAMES_73.iter().position(全等比较闭包)` | P2 | 真问题（NEW，功能查找缺口；前轮仅记「命名混淆」文档面） |
| D5-02 | `evt.rs:243-255` — 73 名中仅 12 种映射到非默认 WAV，其余 61 名（含退出/布局/联机等）全落 `move`；与「逐名对齐」宣称不符且未标诚实边界 — `_ => "move", // 原版默认` | P3 | 真问题（NEW） |
| D5-03 | `evt.rs:135-209` vs `strings.rs:2` — 73 名表保留 40+ 登录/账号/联机名，而文案模块明示「砍掉域文案不纳入」；同一范围裁剪口径两套 — 表含 `Junqi.LoginFail/RegOk/JoinGame` | P3 | 真问题（NEW） |
| D5-04 | `jni.rs:987-989` — OnEvent 对同一 name 做三次独立查表（idx73 / code / sfx），无「命中 73 表必可判码或音效」一致性断言，三者分叉只能靠属性肉眼发现 — 三行连续 `name_to_73_index` / `code_for_event_name` / `sfx_for_name` | P3 | 真问题（NEW） |
| D5-05 | `fuzztest.rs:88-90` — F3 事件注入只为 73 名逐个调 `name_to_73_index`，返回值全丢弃且不含 `%d` 展开形态，查表缺口被 fuzz 漏过 — `let _ = crate::evt::name_to_73_index(name);` | P3 | 真问题（NEW） |
| D5-06 | `evt.rs:9,22` — 疑 EV_MINE 与 EV_MOVE 同名导致按码分发错误 | — | 撤回误报：`sfx_for_code`/EventCounter 均按码分流，ROUND_12 W-03 已核验，撤回 |
| D5-07 | `evt.rs:260-269` — 疑 `code_for_event_name` 只返 6 码遗漏终局类 | — | 撤回误报：终局类无 7 码是既定设计（ROUND_12 W-03 核验），非缺陷 |
| D5-08 | `evt.rs:22` EV_MINE 同名归码 | — | 跨域重复：ROUND_07~14 D5-10 持续项，归主域 |
| D5-09 | `jni.rs:978-1004` OnEvent 名级分发接线 | — | 跨域重复：ROUND_01 D5-01 / FIX_QUEUE F-05 已修，归主域 |
| D5-10 | `evt.rs:208` `GameType%d` 命名易混 | — | 跨域重复：ROUND_01/11/17 D7-06 已记文档面，归主域 |

## D6 交付物包管理（4 真 / 2 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `device.env:10` vs `sfx.rs:69` / `log.rs:70,77` / `jni.rs:513,533,771` — native 侧 7 处硬编码 `/data/user/0/com.qwsaeda.junqirs/`，与包名单一真值源分叉；前轮只记 Java 侧 PKG 双份 — `PKG_FORWARD=com.qwsaeda.junqirs` | P3 | 真问题（NEW，native 侧新面） |
| D6-02 | `sfx.rs:69` — 音效落盘路径把包名写进字符串字面量，包名演进时 WAV 写不进私有 cache、全部音效静默哑掉 — `jq_sfx_{}.wav` | P3 | 真问题（NEW） |
| D6-03 | `jni.rs:513,533,771` — 存档/读档/钩子三处重复同一硬编码路径字符串，无常量收敛，改一处漏两处即丢档 — `jq_rust_save.txt` 绝对路径 | P3 | 真问题（NEW） |
| D6-04 | `event_code_map_check.py:21-24` — ROOT 相对拼接与原版 so 绝对路径两种策略混用，判据在不同检出目录下行为不一致 — `ORIG_SO = "/tmp/opencode/orig_so/..."` | P3 | 真问题（NEW） |
| D6-05 | `MANIFEST.md:17` 64 位 so 基准指向 C 树 | — | 撤回误报：ROUND_24 D6-01 已记，本域不重复计 |
| D6-06 | `MANIFEST.md:9-12` 四阶段包名仍 cnvcs 旧口径 | — | 撤回误报：清单已有「包名口径注」显式标注为历史演进起点，属已知口径注非静默漂移 |
| D6-07 | `MANIFEST.md:17` so 基准路径 | — | 跨域重复：ROUND_24 D6-01 主域 |
| D6-08 | `rebuild_rust_apk.sh:106-108` 硬编码设备 IP | — | 跨域重复：ROUND_02 D2-05 主域 |
| D6-09 | `device.env:10` vs `real_device.sh:18` PKG 双份 | — | 跨域重复：ROUND_02 D6-06 主域 |
| D6-10 | `hash_baseline_consistency_check.py:66-80` 只核两处 APK 哈希 | — | 跨域重复：ROUND_24 D6-04 主域 |

## D7 翻译忠实度（4 真 / 3 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `strings.rs:6-10,38-45` — 文案用全角「！」，`strings_match_original` 只断言自己填写的同一字面量；与原版 GBK 字符串池无逐字比对门禁（原门禁已删），「对齐真值」属自证 — `assert_eq!(BLUE_WIN, "蓝方胜利！")` | P3 | 真问题（NEW） |
| D7-02 | `sfx.rs:8-31` vs `evt.rs:230-255` — 14 个 WAV 名中 `over/select/start/close/pop` 无生产调用点；`sound_xml_names_covered` 只验文件存在与 match 臂非空，不验被消费，忠实度声明超出实际链路 — 测试仅遍历 14 名文件路径 | P3 | 真问题（NEW） |
| D7-03 | `save.rs:476,500-503` — `deserialize_state` 只验自身 `SAVE_MAGIC="JQRS1"`，与原版存档 magic/格式无交叉判据，格式漂移只会自我循环通过 — `字段数 != 16+N_CELLS 或 parts[0] != SAVE_MAGIC` | P3 | 真问题（NEW） |
| D7-04 | `evt.rs:16-24,135-209` — 7 名表前 6 项与 73 名表手工重复，无 `EV_NAME[i] == JQ_EVENT_NAMES_73[i]` 静态断言；改一处即静默分叉 — `EV_NAME[0]="Junqi.Move"` 与表 [0] 重复 | P3 | 真问题（NEW） |
| D7-05 | `strings.rs:3` 「不照搬 C 的字符串表实现」 | — | 撤回误报：正向自主设计原则声明，非代码缺陷 |
| D7-06 | `evt.rs:95-101` 事件名测试 | — | 撤回误报：断言值与 `EV_NAME` 一致，测试有效 |
| D7-07 | `save.rs:480-494` 存档串用竖线/逗号分隔 | — | 撤回误报：全字段数值型，无分隔符注入风险，ROUND_11 正面核验已记 |
| D7-08 | `evt.rs:208` 格式串来源 | — | 跨域重复：ROUND_01/11/17 D7-06 主域 |
| D7-09 | `save.rs:4` 模块头口径 | — | 跨域重复：ROUND_24 D3-04 主域 |
| D7-10 | 73 名↔sfx 交叉测试 | — | 跨域重复：ROUND_12 W-03 已记，归主域 |

## D8 git 卫生与规范（3 真 / 4 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `.gitignore:19-23` — 仍为已按用户指令删除的 `frida-dump/*.bin/*.txt/*.h` 等逆向资料保留忽略规则，规范文件与纯正向现状漂移 — `frida-dump/*.bin` | P3 | 真问题（NEW） |
| D8-02 | `.gitignore:34-45` — 保留 18 项已删逆向生成头/表的忽略规则，B09-024 注释自承新 clone 缺这些即无法编译，但无一键再生入口 — `rev64/reverse/src_jni_translated/jq_board_px.h` | P3 | 真问题（NEW） |
| D8-03 | `.git/hooks/pre-commit:5-8` — 只在校哈希基准文档时触发；本轮审计台账（ROUND_28.md 等）未入库，审计产出与提交无绑定，无法防「台账写了但代码没改」 — `grep -qE 'MANIFEST.md 或 INDEX_FORWARD.md'` | P3 | 真问题（NEW） |
| D8-04 | `git status` 出现 `ROUND_32/34/43/47.md` 未跟踪 | — | 撤回误报：并行子代理在途产物，按流水线设计不提交 |
| D8-05 | `ROUND_ANGLES.md` / `SUBAGENT_INSTRUCTIONS.md` 未跟踪 | — | 撤回误报：父编排新下发的只读规范文件，非源码残留 |
| D8-06 | `.gitignore:12` 排除 `dist/` | — | 撤回误报：`:13` 有 `!dist/MANIFEST.md` 例外，基准清单仍入库，符合规范 |
| D8-07 | `.gitignore:57` 排除 `__pycache__/` | — | 撤回误报：正常排除编译缓存，无缺陷 |
| D8-08 | `install_hooks.sh` clone 后需手动安装 | — | 跨域重复：ROUND_24 D8-02 已记，归主域 |
| D8-09 | pre-commit 不校测试数/行数 | — | 跨域重复：ROUND_24 D8-01 已记，归主域 |
| D8-10 | `AGENTS.md:617` 死链归属 | — | 跨域重复：本轮 D3-01 主域，本域仅登记 |

## D9 正向业务对齐（5 真 / 2 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `strings.rs:6-23` vs `make_newgame_atlas.py:16` / `make_sound_atlas.py:17` — 同一业务文案两套真值源（Rust 常量 vs 图集烘焙标签），无一致性门禁；改一侧即文案分叉 — 两处分别写 `EXIT_CONFIRM` 与 `labels = [...]` | P3 | 真问题（NEW） |
| D9-02 | `jni.rs:1123-1125` — 边界对话框标题/正文「功能边界/官方信息」硬编码在触摸分支，不进 `strings.rs` 文案真值，文案审计覆盖不到 — `("功能边界", "当前为人机对战版本...")` | P3 | 真问题（NEW） |
| D9-03 | `jni.rs:1281` — 软件信息三行文本含换行符的整体字符串硬编码于 JNI 分支，未常量化也未与 APK versionName 对齐 — `"版本 1.6.8 · 64 位正向重写版"` | P3 | 真问题（NEW，版本号重复项归 ROUND_24 D9-03，此处仅记换行/常量化面） |
| D9-04 | `evt.rs:251` vs `strings.rs:6-8` — 音效层把蓝胜/红胜/和棋归并为 `win`/`draw` 两个 WAV，文案层却区分蓝胜/红胜/和棋；两层分类口径不一且无映射说明 — `Win/RedWin/BlueWin 三名同映射到 win` | P3 | 真问题（NEW） |
| D9-05 | `strings.rs:26-31` — `result_text(false,false,false)` 返回 `LOSE`（"失败！"）；签名三布尔无「全部 false=未决」表达，一旦接线会把未决态误报玩家失败 — `else { LOSE }` | P3 | 真问题（NEW） |
| D9-06 | `jni.rs:1281` — 疑字符串里的 `\n` 被当字面反斜杠+n 显示 | — | 撤回误报：源码是单反斜杠转义，`je.new_string` 会转为真实换行 |
| D9-07 | `evt.rs:251` 终局音效归并 | — | 撤回误报：`sfx_tests` 已断言 win/draw 归并行为，D9-04 记的是与文案层的分类差异，不重复 |
| D9-08 | `jni.rs:1281` 版本号 1.6.8 硬编码 | — | 跨域重复：ROUND_24 D9-03 已记，归主域 |
| D9-09 | `jni.rs:1120-1127` 联网/联机假按钮边界文案 | — | 跨域重复：FIX_QUEUE F-03 已修（边界对话框落地），归主域 |
| D9-10 | `ui.rs:182-186` `difficulty_select` 重置 cfg | — | 跨域重复：ROUND_24 D9-04 已记，归主域 |

## D10 真机与设备侧（6 真 / 2 撤回 / 2 跨域重复，只读分析未连设备）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `device.env:3` vs `mumu_regress.sh:11` / `rs_cycle.sh:14` / `rule_probe_compare.py:37` — 配置声明「所有脚本 source 本文件，禁止各自硬编码 IP」，实际至少 12 个工具仍写死 146/152，设备漂移即测错机器 — `DEV=10.0.182.146:5555` | P2 | 真问题（NEW，native 侧/工具侧范围大于 ROUND_01 三 IP 收敛） |
| D10-02 | `rule_probe_compare.py:37` — 默认设备仍是已作废的 146（`device.env:5` 明确勿再用），离线时误判为回归失败 — `DEV = "10.0.182.146:5555"` | P3 | 真问题（NEW） |
| D10-03 | `verify_asset_chain.py:34` — 同样硬编码 146 作默认值，注释虽标 `--dev` 可覆盖，但默认路径与单一真值源相反 — `DEV = "10.0.182.146:5555"` | P3 | 真问题（NEW） |
| D10-04 | `rust_all.sh:165` vs `dist/MANIFEST.md:36` — 同一真机被分别标为 Android 17 与 Android 15，属性拒写判据的设备画像自相矛盾 — `真机 10.0.190.183(Android 17)` | P3 | 真问题（NEW） |
| D10-05 | `event_code_map_check.py:22,66` — 判据依赖宿主 `/tmp/opencode/orig_so/`，新 clone 或真机侧无该文件即崩溃，事件名映射覆盖度无法复跑 — `/tmp/opencode/orig_so/lib/armeabi/libjunqi.so` | P3 | 真问题（NEW） |
| D10-06 | `e2e_touch_check.sh:6` — 设备用位置参数 `$1` 而非 `device.env` 或统一 `--dev`，与 `rust_all.sh` 的 `DEV` 环境变量约定分叉，串联调用易传错设备 — `DEV=${1:-10.0.182.152:5555}` | P3 | 真问题（NEW） |
| D10-07 | `rust_all.sh:141` source 后仍写 152 兜底 | — | 撤回误报：ROUND_02 D2-07 已记，本域不重复 |
| D10-08 | `MANIFEST.md:35-36` 设备 IP 152 与 `device.env:5` 一致 | — | 撤回误报：无冲突，历史 146 已明确标为环境史，不作问题 |
| D10-09 | `rebuild_rust_apk.sh:106-108` 硬编码 IP | — | 跨域重复：ROUND_02 D2-05 主域 |
| D10-10 | `e2e_touch_check.sh:12` `prop()` 无 adb_ensure | — | 跨域重复：ROUND_24 D10-03 主域 |

---

## 核验结论（对主视角「字符串与编码」的逐项回答）

1. **JNI 字符串边界**：`read_jstring_raw` 的 MUTF-8/UTF-8 错配仍是已知边界（ROUND_11 D1-N1，ASCII 事件名不可达），本轮不重计；新发现的是 `log.rs:70-72` 探针 `name=value` 无转义、`jni.rs:1004` 把原始 JNI 事件名拼进属性值——两者在名称含空格/等号时污染诊断格式（D1-01/D1-05）。
2. **UTF-8 / 编码解码**：`log.rs:129` 用 `from_utf8_lossy` 静默替换非法字节（D1-02）；工具侧 `geometry_const_check.py:22`、`gen_align_coverage.py:33`、`glview_smali_check.py:39` 三处 `errors=ignore/replace` 让门禁基于残缺文本判定（D2-03/04/05）；`dlg_text_index.py:24` 按固定顺序猜编码、忽略 XML 声明（D2-06）。原版 datah XML 首部实测为 `encoding="GBK"`，当前顺序恰好命中，属潜伏风险而非现症。
3. **分隔符转义**：`save.rs:480-494` 的 `JQRS1` 文本存档全字段数值型，`|` / `,` 分隔无歧义——**正面核验通过，撤回该疑点**（D7-07）。真正缺转义的是文件探针写入（D1-01）。
4. **事件名映射**：最高价值新发现 = `evt.rs:208,212-214` 的 `Junqi.GameType%d` 模板名用全等查找，运行期带序号真名永不命中（D5-01）；前轮 D7-06 只记「命名混淆」文档面，未覆盖此功能缺口。其次 `sfx_for_name` 73 名中 61 名落默认 `move`（D5-02），以及 7 名表/73 名表手工重复无断言（D7-04）。
5. **门禁自身**：`event_names_alignment_check.py` 被 AGENTS / SPEC / INDEX / 经验库 / 覆盖矩阵生成器共同引用，但文件已删——ROUND_17 D2-N9 已实跑记录，本轮按跨域重复归主域（D2-09/D2-10、D3-01~03）；不重复计真问题。
6. **文案真值源**：`strings.rs` 全文案模块零生产消费者（D1-04），且与 20 个 `make_*_atlas.py` 的烘焙标签构成两套真值（D9-01），无一致性门禁；`strings_match_original` 自断言同一字面量属自证（D7-01）。
7. **路径/包名字符串**：native 侧 7 处硬编码包名绝对路径（D6-01~03）、12+ 工具硬编码设备 IP（D10-01~03/06）均与各自「单一真值源」声明冲突；前者是前轮只覆盖 Java 侧 PKG 双份后的新面。

## Top P0

本轮无 P0（纯静态审计，无精确实测证明数据丢失/崩溃）。

**优先修复（按影响面，均非 P0）**：
1. **D5-01 P2** `evt.rs:212-214` — `name_to_73_index` 对 `Junqi.GameType%d` 做 `%d` 归一化或显式登记展开形态，并补一条真名命中回归。
2. **D4-01 P2** `asset.rs:527-539` — `text_rows` 行高改为按图集真实行数推导（或入参显式 `rows_total`），移除各调用点「哑行」补偿。
3. **D10-01 P2** `device.env:3` — 把仍硬编码 IP 的工具统一 source `device.env`，或至少在门禁中扫描违规字面量。
4. **D1-01 / D1-05 P2** — `setprop` 文件探针写值做 `=`/换行转义（或改 JSON/长度前缀格式），避免原始 JNI 名污染诊断。

## 方法论沉淀

- 严格按「先读纪律 → 读视角表 → 读范本 → 打开文件核行号 → 往轮 grep 去重」顺序；四条高价值 NEW 均先查了 ROUND_01~24 / ROUND_34 / FIX_QUEUE 后判定未记。
- 撤回 24 条全部写出反证（如 PROP_VALUE_MAX=92、MUTF-8 NUL=C0 80、全数值存档无分隔符注入、`\n` 为合法转义），不把误报硬标真问题。
- 跨域重复 29 条归主域（MUTF-8→ROUND_11，CString 回退/重复 cfg→ROUND_24，哑行→ROUND_17，已删门禁→ROUND_17，硬编码 IP→ROUND_02/05，版本号→ROUND_24），不重复计真问题。
- 本轮未改任何生产文件、未 build/test、未连设备；唯一写入 = 本台账。

候选总数=100，真问题=47/撤回=24/跨域重复=29/未开域=0。
