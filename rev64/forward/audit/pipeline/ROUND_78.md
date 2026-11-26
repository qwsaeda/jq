# 对抗审计台账 ROUND 78

> 生成：2026-11-25 ｜ 任务书：`BRIEF_78.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：并行子代理在途 ROUND 台账未跟踪（production 源码 clean）｜ 方法：静态逐行审计（未连设备、未 build/test）
> 本轮主视角：**字符串与编码**（JNI 字符串 / UTF-8 / 分隔符转义 / 事件名映射）
> 去重说明：ROUND_28 与主视角相同且已覆盖本角度绝大多数面，本轮逐项 grep 去重；54 条跨域重复如实标注，不把已记项包装成新增真问题。全部 100 候选以 `Dxx-nn` 编号，分类写在「结论」列（满足 95≤grep 计数≤105 与四类和=100）。

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | 字符串缓冲/反序列化文本/CString/JNI 串 | 3 | 2 | 5 |
| D2 工具链门禁 | 编码解码/正则提取/源码文本解析门禁 | 6 | 1 | 3 |
| D3 文档一致性 | 行号映射注释/文案真值表述/死链 | 2 | 1 | 7 |
| D4 渲染 GL | 图集行号索引/字形/诊断串/JNI 描述符 | 3 | 4 | 3 |
| D5 事件规则 | 事件名映射/码值镜像/73 名表 | 1 | 3 | 6 |
| D6 交付物包管理 | 生成器产物路径/死常量/资源全量拷贝 | 4 | 2 | 4 |
| D7 翻译忠实度 | 人工行号标注/映射绑定/文案自证 | 2 | 2 | 6 |
| D8 git 卫生与规范 | 审计台账编排/视角重复/未跟踪 | 2 | 3 | 5 |
| D9 正向业务对齐 | 文案真值双源/结果文案语义/行号注释 | 2 | 1 | 7 |
| D10 真机与设备侧 | 属性字符串解析/宿主路径（只读分析，未连设备） | 1 | 1 | 8 |
| **合计** | | **26** | **20** | **54** |

分级：**P0 = 0**（静态审计无崩溃/数据丢失级实测）／**P1 = 0**／**P2 = 3**／**P3 = 23**。
未开域：**0**（10 域全开；D5/D10 的可复现新面大多已被 ROUND_28 同角度覆盖，按纪律归跨域重复而非硬凑真问题）。

---

## D1 代码质量（3 真 / 2 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `save.rs:500-503,537` — `deserialize_state` 对输入全文不 trim；shell 写档尾部换行使末格 `revealed="1\n"` 落入 `_ => false`，最后一颗子的已翻态被静默清除 — `text.split('|')` / `"1" => true, _ => false` | P2 | 真问题（NEW） |
| D1-02 | `jni.rs:514` — 读档 `read_to_string` 原样传入，外部 echo 写档必带 `\n` → 触发 D1-01（归 D1-01 主域）— `read_to_string(path).ok().and_then(...deserialize_state)` | — | 跨域重复 |
| D1-03 | `jni.rs:780` — `setprop("jq.autosave", e.as_str())` 把 OS 错误串（可含空格/等号）无转义写属性，破坏 `name=value` 探针格式 — `Err(e) => Err(format!("write:{}", e))` | P3 | 真问题（NEW） |
| D1-04 | `jni.rs:371,375,402,405` — `.trim().parse::<u64>().unwrap_or(0)` 把非数字属性值静默归 0 → 钩子不触发且无诊断 — `getprop("jq.mutualtest").trim().parse::<u64>().unwrap_or(0)` | P3 | 真问题（NEW） |
| D1-05 | `log.rs:65-66` — CString 内嵌 NUL 时 fallback 写 "invalid"/"(invalid)" 属性名/值，静默污染 — `CString::new(name).unwrap_or_else(\|_\| ...("invalid"))` | — | 跨域重复（ROUND_24 D1-04） |
| D1-06 | `log.rs:124` — getprop 侧同型 CString NUL fallback（归 D1-05 主域，调用点不同）— `CString::new(name)...("invalid")` | — | 跨域重复 |
| D1-07 | `log.rs:129` — getprop 用 `from_utf8_lossy` 解码属性字节 — `String::from_utf8_lossy(&bytes).into_owned()` | — | 跨域重复（ROUND_28 D1-02） |
| D1-08 | `jni.rs:104-108` — GetStringUTFChars 返 MUTF-8 按标准 UTF-8 lossy 解码，ASCII 事件名不可达的已知边界 — `CStr::from_ptr(c).to_string_lossy()` | — | 跨域重复（ROUND_11 D1-N1 / ROUND_28 D1-08） |
| D1-09 | `save.rs:480-494` — 疑 JQRS1 全字段数值型用 `\|`/`,` 分隔存在注入 — 撤回：逐字段实读全为数值，ROUND_28 D7-07 已正面核验，无字符串字段可注入 | — | 撤回误报 |
| D1-10 | `jni.rs:87-88` — 疑 `new_string(title/text)` 遇内嵌 NUL 会截断 — 撤回：`NewString` 按 UTF-16 复制，NUL 合法，非 C 串截断面 | — | 撤回误报 |

## D2 工具链门禁（6 真 / 1 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `rodata_event_taxonomy.py:20` — 正则 `Junqi\.[A-Za-z]+` 不含 `%`，把模板名 `Junqi.GameType%d` 截成 `Junqi.GameType`；实测 taxonomy 集含 `Junqi.GameType`、event_code 集含 `Junqi.GameType%d`，各 73 但差此一名 — `re.finditer(rb'Junqi\.[A-Za-z]+', so)` | P2 | 真问题（NEW，已用 python 实测对照） |
| D2-02 | `text_static_check.py:31-32` — 注释「15 个 On* 符号」与 §124y-195 口径 14 个不符；`known_sym` 仅一条前缀，`len(dynsym_vis)>=1` 恒真 — `[b"Java_com_cnvcs_App_On"]` | P3 | 真问题（NEW） |
| D2-03 | `render/quad.rs:133-149` — 测试用 `split("pub(crate) enum Tex {")` 解析源码文本做纹理覆盖门禁；枚举声明格式一改即 `expect` panic 假 FAIL，而非精确语义检查 — `.split("pub(crate) enum Tex {").nth(1).expect(...)` | P3 | 真问题（NEW） |
| D2-04 | `ui_static_cmp.py:22` — `decode('gbk', errors='replace')` 把坏字节换成 U+FFFD 后继续比对，非 ASCII 文案错码不可检出 — `open(path,'rb').read().decode('gbk', errors='replace')` | P3 | 真问题（NEW） |
| D2-05 | `ui_truth_verify.py:41` — `decode('gbk',errors='ignore')` 静默丢不可解码字节，丢字后 XML 文本仍可抽取 rect 通过门禁 — `open(f,'rb').read().decode('gbk',errors='ignore')` | P3 | 真问题（NEW） |
| D2-06 | `spak2ui.py:115-116` — 仅当 GBK 严格解码失败才回退 UTF-8 且用 `errors="ignore"`；GBK 宽松接受多数字节序列，UTF-8 资源几乎不会走到回退 — `except UnicodeDecodeError: txt = raw.decode("utf-8","ignore")` | P3 | 真问题（NEW） |
| D2-07 | `ui_control_audit.py:43` — gbk→gb18030→utf-8 猜编码、忽略 XML 声明（归 ROUND_28 D2-06 主域）— `for enc in ("gbk","gb18030","utf-8")` | — | 跨域重复 |
| D2-08 | `geometry_const_check.py:22` — `errors="ignore"` 解码后抽几何数字（归 ROUND_28 D2-03 主域）— `.decode("gbk", errors="ignore")` | — | 跨域重复 |
| D2-09 | `event_code_map_check.py:44` — 疑 `x.replace('%d','')` 误伤名字中段模板 — 撤回：实测 76 名仅 `Junqi.GameType%d`/`Misc.Graph%d` 两个模板，归一化正确 | — | 撤回误报 |
| D2-10 | `glview_smali_check.py:39-40` — 两处 `errors='replace'` 后继续比对（归 ROUND_28 D2-05 主域）— `open(f, encoding='utf-8', errors='replace')` | — | 跨域重复 |

## D3 文档一致性（2 真 / 1 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `gen_forward_text_atlas.py:16-18` vs `:27-29` — 同一文件对 datah_001 原版行号给两套口径：顶部称 0/1/2/3/4=Sound…取消，ROWS 注释称 2/3/4/5/6；按顶部口径找行会取错字 — `0=Sound 1=BtnSound...` / `(2,"Sound"),(3,"BtnSound")...` | P3 | 真问题（NEW） |
| D3-02 | `asset.rs:897` vs `:908-910` — 注释称「新行13=布局/12=翻棋」，实现与 `:908` 注释及 gen 表实证的 12=布局/11=翻棋冲突；照 :897 改即两标签互换 — `新行 13=布局 / 12=翻棋` / `dlg_label(t, 12...) // 布局` | P3 | 真问题（NEW） |
| D3-03 | `text_static_check.py:31` — 「15 个」陈旧口径（归 D2-02 主域）— `原版 32 位 so 15 个 On* 符号` | — | 跨域重复 |
| D3-04 | `strings.rs:1-3` — 头注把 `.rodata` GBK 池/C 头文件当真值源（归 ROUND_28 D3-04、ROUND_43 D1-04 主域）— `源自原版 .rodata GBK 字符串池` | — | 跨域重复 |
| D3-05 | `INDEX_FORWARD.md:59` — 引用已删除的 `event_names_alignment_check.py`（归 ROUND_28 D3-01 主域）— `event_names_alignment_check.py` | — | 跨域重复 |
| D3-06 | `evt.rs:5-6` — 头注「音效按名匹配 14 WAV」与生产走 `sfx_for_code` 分叉（归 ROUND_05 D3-01 主域）— `音效按名匹配 14 WAV` | — | 跨域重复 |
| D3-07 | `save.rs:3` vs `:123-125` — 「强制全 revealed=1」与「删掉强制翻开」相反（归 ROUND_24 D3-04 主域）— `重建强制全 revealed=1` | — | 跨域重复 |
| D3-08 | `INDEX_FORWARD.md:9,28,71` — 同文档行数口径 7,562 vs 8,092 自相矛盾（归 ROUND_28 D3-05 主域）— `Rust 源码合计 8,092 行` | — | 跨域重复 |
| D3-09 | `ui.rs:399` — 疑注释引用 `Junqi.ExitConfirm` 文案但未绑定 `strings.rs:22` — 撤回：纯说明性注释，两处文案字面一致，无运行期绑定承诺 | — | 撤回误报 |
| D3-10 | `gen_forward_text_atlas.py:8-11` — 「视觉确认行号」无机器判据（归 D7-01 主域）— `按【视觉确认的行号】抽取` | — | 跨域重复 |

## D4 渲染 GL（3 真 / 4 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `asset.rs:472-474` — `dlg_label` 以裸数字 `row` 索引文字图集（隐式字符串表），无符号名绑定；`gen_forward_text_atlas.py` ROWS 顺序一变即静默显示错字且无断言 — `dlg_label_tex(t, Tex::DlgBatchText, 28, row, ...)` | P3 | 真问题（NEW，与 ROUND_28 D4-10 的工具侧行号推算焦点不同） |
| D4-02 | `render/gpu.rs:565,571,631` — 诊断返回串 `"null_window"`/`"null_nonnull"`/`"no_result"` 无门禁 grep 绑定；改名或改拼写不触发任何 FAIL，判据只认 jq.gpu_state — `return "null_window".to_string()` | P3 | 真问题（NEW） |
| D4-03 | `asset.rs:8-13` — `MENU_TEXT_W/X/Y` 三段并行数组与文字图集重烘焙无同步判据；图集字宽变化后裁切区错位 — `MENU_TEXT_W: [u32;5] = [136,136,66,68,134]` | P3 | 真问题（NEW） |
| D4-04 | `asset.rs:498-499` — 数字字形仅 0/1/2/3，改用 7 段自绘 — 撤回：注释已诚实标注为原版字形缺失边界，非本视角静默缺陷 | — | 撤回误报 |
| D4-05 | `render/gpu.rs:257,483` + `wgpu_thread.rs:294` — 疑 `.chars().take(40/60)` 截断切断多字节 — 撤回：`chars()` 按 Unicode 标量计数，不会截断 UTF-8 序列 | — | 撤回误报 |
| D4-06 | `gen_forward_text_atlas.py:27-46` — 疑 ROWS 行数与 `dlg_label` 的 `rows_total=28` 不符 — 撤回：实数 ROWS = 5+6+2+8+3+4 = 28，一致 | — | 撤回误报 |
| D4-07 | `canvas.rs:41-45` / `gles.rs:11-27` — 疑 JNI 方法描述符串写错 — 撤回：逐字核对 `(Ljava/lang/String;Ljava/lang/String;)V`、`(FFFF)V`、`(Landroid/graphics/Bitmap$Config;)` 均正确 | — | 撤回误报 |
| D4-08 | `asset.rs:527-539` — `text_rows` 行高由最大行号反推（归 ROUND_28 D4-01 主域）— `tex_h / (max_row+1)` | — | 跨域重复 |
| D4-09 | `asset.rs:487-489` — `rh=th/rows_total` 整除截断（归 ROUND_28 D4-03 主域）— `let rh = th / rows_total;` | — | 跨域重复 |
| D4-10 | `asset.rs:897` 行号矛盾（归 D3-02 主域）— `13=布局/12=翻棋` | — | 跨域重复 |

## D5 事件规则（1 真 / 3 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `evt.rs:31-57` — `Ev::as_u8` 与 `Ev::from_u8` 两套 match 手工镜像同一组 7 码值，且与 `EV_NAME` 索引无互逆/全覆盖断言；新增变体漏一处即码值↔名表静默分叉（ROUND_28 D7-04 只记 7 表 vs 73 表重复，未覆盖此对）— `Match self { Move=>0,... } / match v { 0=>Move,... }` | P3 | 真问题（NEW） |
| D5-02 | `evt.rs:208,212-214` — `Junqi.GameType%d` 模板名全等查找缺口（归 ROUND_28 D5-01 主域）— `position(\|&n\| n == name)` | — | 跨域重复 |
| D5-03 | `evt.rs:243-255` — 73 名中 61 名落默认 `"move"`（归 ROUND_28 D5-02、ROUND_58 D5-01 主域）— `_ => "move"` | — | 跨域重复 |
| D5-04 | `fuzztest.rs:89-90` — F3 丢弃 `name_to_73_index` 返回值（归 ROUND_28 D5-05、ROUND_31 D1-06 主域）— `let _ = crate::evt::name_to_73_index(name);` | — | 跨域重复 |
| D5-05 | `evt.rs:16-24` — 疑 `EV_NAME[5]` 与 `[0]` 同名致按名反解错 — 撤回：原版 EV_MINE 与 EV_MOVE 同名不同码是既定设计，`sfx_for_code`/`EventCounter` 按码分流已核验（ROUND_12 W-03） | — | 撤回误报 |
| D5-06 | `evt.rs:260-269` — 疑 `code_for_event_name` 只返 6 码漏终局类 — 撤回：终局类无 7 码既定设计（ROUND_28 D5-07 核验） | — | 撤回误报 |
| D5-07 | `evt.rs:27-29` — 疑 `EV_NAME[ev.as_u8()]` 越界 panic — 撤回：`Ev` 为封闭 7 变体枚举、`as_u8` 穷尽匹配，无 ≥7 路径 | — | 撤回误报 |
| D5-08 | `evt.rs:135-209` — 73 名保留已砍域名（归 ROUND_28 D5-03 主域）— `Junqi.LoginFail/RegOk/JoinGame` | — | 跨域重复 |
| D5-09 | `jni.rs:980` — smali 未主动调 OnEvent，名级链实际不触发（归 ROUND_43 D5-05 主域）— `当前 smali 声明本导出但未主动调用` | — | 跨域重复 |
| D5-10 | `jni.rs:987-989` — 三次独立查表无一致性断言（归 ROUND_28 D5-04 主域）— `name_to_73_index` / `code_for_event_name` / `sfx_for_name` | — | 跨域重复 |

## D6 交付物包管理（4 真 / 2 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `make_login_atlas.py:11,19` — 生成器把产物 `login_text_atlas.png` 直接写回 `rev64/dist/spak_res/`（原版解包事实源目录），与「spak_res 不动」规范冲突；重跑即污染第一手资源 — `DST = ".../rev64/dist/spak_res"` / `im.save(OUT)` | P2 | 真问题（NEW） |
| D6-02 | `make_login_atlas.py:11,20` — 登录弹窗 8 标签硬编码在生成器 `labels` 列表，与 `datah_038` 及 `strings.rs` 无机器绑定；改一侧即文案分叉 — `labels = ["登录","用户名","密码",...]` | P3 | 真问题（NEW，ROUND_28 D9-01 记 make_newgame/make_sound，本条记 make_login） |
| D6-03 | `event_code_map_check.py:24` — `EVT_NAMES` 常量定义后全文件零引用，`rev64/dist/event_names_76.json` 从未参与任何判据，死路径却暗示 76 名已校验 — `EVT_NAMES = os.path.join(ROOT, "...event_names_76.json")` | P3 | 真问题（NEW） |
| D6-04 | `rebuild_rust_apk.sh:74-76` — `cp -f $WS/rev64/dist/spak_res/*` 全量拷贝，把 D6-01 的生成物一并打进 APK assets，口径与 63 张 refs 清单不一致 — `cp -f $WS/rev64/dist/spak_res/*` | P3 | 真问题（NEW） |
| D6-05 | `gen_forward_text_atlas.py:25` — 疑输出路径硬编码改名即静默丢纹理 — 撤回：`asset.rs:285` `include_bytes!` 编译期解析，路径不符直接编译失败，非静默 | — | 撤回误报 |
| D6-06 | `dlg_text_index.py:16` — 疑 SPAK 路径硬编码 — 撤回：由 `ROOT` 相对推导，检出目录变化可跟随 | — | 撤回误报 |
| D6-07 | `text_static_check.py:18,23-24` — 判据依赖宿主绝对路径（归 D10-09 主域）— `ORIG_SO = "/tmp/opencode/orig_so/..."` | — | 跨域重复 |
| D6-08 | native 侧 7 处 `/data/user/0/com.qwsaeda.junqirs/` 硬编码（归 ROUND_28 D6-01 主域）— `sfx.rs:69` / `log.rs:70,77` / `jni.rs:513,533,771` | — | 跨域重复 |
| D6-09 | `MANIFEST.md:17` so 基准指向 C 树（归 ROUND_24 D6-01 主域）— `src_rs/dist/libjunqi_rs.so` | — | 跨域重复 |
| D6-10 | `sfx.rs:69` 音效路径含包名（归 ROUND_28 D6-02 主域）— `jq_sfx_{}.wav` | — | 跨域重复 |

## D7 翻译忠实度（2 真 / 2 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `gen_forward_text_atlas.py:8-11,27-46` — 裁剪行号全部靠人工「视觉确认」标注，无机器判据验证第 i 行确实是该 label 的字形；标错行即渲染错字而所有测试仍绿 — `# 视觉确认（读原版图集黑底合成）` / `(118,"翻棋"),(282,"布局")` | P3 | 真问题（NEW） |
| D7-02 | `evt.rs:230-240` vs `sfx.rs:9-22` — `sfx_for_code` 返回的 7 个键与 `wav_bytes` 的 14 个 WAV 名无逐名绑定断言；改名/漏名只会让音效静默变 `return false`（ROUND_28 D7-02 记「未被消费」，本条记「映射未绑定」）— `Ev::Move => "move"` / `"move" => Some(include_bytes!...)` | P3 | 真问题（NEW） |
| D7-03 | `rodata_event_taxonomy.py:20` 模板名截断（归 D2-01 主域）— `Junqi.GameType` ≠ `Junqi.GameType%d` | — | 跨域重复 |
| D7-04 | `strings.rs:40-44` — 文案测试只断言常量等于自身同一字面量（归 ROUND_28 D7-01 主域）— `assert_eq!(BLUE_WIN, "蓝方胜利！")` | — | 跨域重复 |
| D7-05 | `asset.rs:498-499` 7 段数字边界 — 撤回：注释已明示，非静默漂移 | — | 撤回误报 |
| D7-06 | `save.rs:476,500-503` JQRS1 magic 无原版交叉（归 ROUND_28 D7-03 主域）— `parts[0] != SAVE_MAGIC` | — | 跨域重复 |
| D7-07 | `strings.rs:1` GBK/.rodata 表述（归 ROUND_43 D1-04、ROUND_68 D1-03 主域）— `对齐 C jq_strings.h` | — | 跨域重复 |
| D7-08 | `jni.rs:1281` 软件信息文案硬编码（归 ROUND_28 D9-03 主域）— `"版本 1.6.8 · 64 位正向重写版"` | — | 跨域重复 |
| D7-09 | `spak2ui.py:115` GBK 回退（归 D2-06 主域）— `raw.decode("gbk")` | — | 跨域重复 |
| D7-10 | `make_exit_atlas.py:16` vs `strings.rs:22` 问号宽度 — 撤回：ROUND_28 D4-05 已实测同为全角「？」 | — | 撤回误报 |

## D8 git 卫生与规范（2 真 / 3 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `ROUND_ANGLES.md:5-45` — 声称 25–99 共 75 轮「99 轮 × 100 候选」编排，当前 `pipeline/` 实际仅 50 个 ROUND 文件、多个轮次缺台账；编排声明与落地不一致 — `25–99 视角轮换表` vs `ls ROUND_*.md \| wc -l = 50` | P3 | 真问题（NEW） |
| D8-02 | `ROUND_ANGLES.md:9,34` — 第 28 轮与第 78 轮主视角同为「字符串与编码」，25 轮周期使同角度重复编排，本轮 54 条跨域重复即其直接后果 — `28 \| 字符串与编码` / `78 \| 字符串与编码` | P3 | 真问题（NEW，编排缺陷非代码缺陷） |
| D8-03 | `gen_forward_text_atlas.py:2` — 疑缺 `# -*- coding: utf-8 -*-` 头致中文标签编码错 — 撤回：Python3 默认 UTF-8 读源码，实测文件为合法 UTF-8 | — | 撤回误报 |
| D8-04 | `make_login_atlas.py:2` — 同上缺 coding 头 — 撤回：Python3 默认 UTF-8，中文 `labels` 字面量正常 | — | 撤回误报 |
| D8-05 | 工作树含 27 个未跟踪 `ROUND_*.md` — 撤回：ROUND_28 D8-04 已定性为并行子代理在途产物，按流水线设计不提交 | — | 撤回误报 |
| D8-06 | `SUBAGENT_INSTRUCTIONS.md` 未跟踪（归 ROUND_28 D8-05 主域）— `?? .../SUBAGENT_INSTRUCTIONS.md` | — | 跨域重复 |
| D8-07 | `install_hooks.sh` clone 后需手动安装（归 ROUND_24 D8-02 主域）— `clone 后需 install` | — | 跨域重复 |
| D8-08 | pre-commit 只校三处哈希（归 ROUND_24 D8-01 主域）— `hash_baseline_consistency_check.py` | — | 跨域重复 |
| D8-09 | `event_names_alignment_check.py` 死链归属（归 ROUND_28 D3-01 主域）— `AGENTS.md:617` | — | 跨域重复 |
| D8-10 | 本轮同视角去重归并（归 D8-02 主域）— `ROUND_28 ↔ ROUND_78` | — | 跨域重复 |

## D9 正向业务对齐（2 真 / 1 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `gen_forward_text_atlas.py:27-46` — ROWS 中文标签（确定/取消/重新开始/悔棋/软件信息…）硬编码在生成器，与 `strings.rs` 文案真值不共享单一源；ROUND_28 D9-01 记 make_newgame/make_sound，本条记主图集生成器 — `(17,"重新开始"),(18,"悔棋"),...` | P3 | 真问题（NEW） |
| D9-02 | `strings.rs:26-31` — `result_text` 多 true 组合优先级未定义：`(true,true,false)` 与 `(false,true,true)` 都返回非红胜文案，签名三布尔无法表达互斥终局；ROUND_28 D9-05 只记全 false — `if draw {...} else if blue_win {...} else if red_win {...}` | P3 | 真问题（NEW） |
| D9-03 | `make_login_atlas.py:11` 登录标签无共享真值（归 D6-02 主域）— `labels = ["登录",...]` | — | 跨域重复 |
| D9-04 | `asset.rs:897` 行号矛盾致布局/翻棋可互换（归 D3-02 主域）— `13=布局/12=翻棋` | — | 跨域重复 |
| D9-05 | `jni.rs:1123-1125` 边界对话框文案硬编码（归 ROUND_28 D9-02 主域）— `("功能边界","当前为人机对战版本...")` | — | 跨域重复 |
| D9-06 | `jni.rs:1281` 版本 1.6.8 硬编码（归 ROUND_24 D9-03 主域）— `"版本 1.6.8"` | — | 跨域重复 |
| D9-07 | `evt.rs:251` 终局音效归并与文案分类差（归 ROUND_28 D9-04 主域）— `"Junqi.BlueWin" => "win"` | — | 跨域重复 |
| D9-08 | `asset.rs:478` 开/关字形跨图集行号 — 撤回：实测 `make_gameset_atlas.py:16` labels[5]=开/labels[6]=关，与注释行 5/6 一致 | — | 撤回误报 |
| D9-09 | `make_login_atlas.py:19` 产物写 spak_res（归 D6-01 主域）— `DST = .../spak_res` | — | 跨域重复 |
| D9-10 | `ui.rs:399` 注释引用文案（归 D3-09 主域）— `Junqi.ExitConfirm` | — | 跨域重复 |

## D10 真机与设备侧（1 真 / 1 撤回 / 8 跨域重复，只读分析未连设备）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `text_static_check.py:18,23-24` — 判据依赖宿主绝对路径 `/tmp/opencode/orig_so/`，新 clone/真机侧无该文件即 `return 2`，「非加壳 so / `.text` 明文」静态指纹无法复跑（ROUND_28 D10-05 记 event_code_map_check，本条记 text_static_check）— `if not os.path.exists(ORIG_SO): return 2` | P3 | 真问题（NEW） |
| D10-02 | `log.rs:76-78` — 疑 `write_result` 用未净化 name 拼路径 — 撤回：调用点 name 全为内部常量（cfgtest/endtest/undotest/...），无外部输入可达 | — | 撤回误报 |
| D10-03 | `jni.rs:371,375` 非数字属性值静默归 0（归 D1-04 主域）— `.parse::<u64>().unwrap_or(0)` | — | 跨域重复 |
| D10-04 | `jni.rs:780` autosave 错误串入属性（归 D1-03 主域）— `setprop("jq.autosave", e.as_str())` | — | 跨域重复 |
| D10-05 | `jni.rs:1004` 事件名入属性（归 ROUND_28 D1-05 主域）— `format!("{}->{} idx73={:?}", name_s, sfx, idx73)` | — | 跨域重复 |
| D10-06 | `log.rs:65-66` setprop NUL fallback（归 ROUND_24 D1-04 主域）— `CString::new("invalid")` | — | 跨域重复 |
| D10-07 | `jni.rs:982-985` read_jstring_raw 在 exception_check 前（归 ROUND_55 D1-05 主域）— `read_jstring_raw` 先于 `exception_check` | — | 跨域重复 |
| D10-08 | `rust_all.sh:358` 真机清 hook 文件不清 `_res`（归 ROUND_24 D10-01 主域）— `rm -f /data/local/tmp/jq_hook_*` | — | 跨域重复 |
| D10-09 | `e2e_touch_check.sh:12` `prop()` 无 adb_ensure（归 ROUND_24 D10-03 主域）— `adb shell getprop` | — | 跨域重复 |
| D10-10 | `save.rs:500-503` 尾部换行在 shell echo 写档场景可达（归 D1-01 主域）— `revealed="1\n" => false` | — | 跨域重复 |

---

## 核验结论（对主视角「字符串与编码」的逐项回答）

1. **JNI 字符串边界**：`read_jstring_raw` 的 MUTF-8/标准 UTF-8 错配是 ROUND_11 D1-N1 已记边界（73 名全 ASCII 不可达），本轮不重计；新面在「JNI 字符串进入系统属性无转义」——`jq.autosave` 写 OS 错误串（D1-03）、`.trim().parse::<u64>().unwrap_or(0)` 把非数字属性静默归 0（D1-04）、`new_string` 内嵌 NUL 截断疑点已撤回（D1-10）。
2. **UTF-8 / 编码解码**：新发现全部在**工具侧**且此前未记——`rodata_event_taxonomy.py:20` 模板名截断（D2-01，python 实测 `Junqi.GameType` vs `Junqi.GameType%d`）、`ui_static_cmp.py:22` / `ui_truth_verify.py:41` / `spak2ui.py:115` 三处 `errors=replace/ignore` 让门禁基于残缺文本判定（D2-04/05/06）。`dlg_text_index.py`/`geometry_const_check.py` 等同型归 ROUND_28 主域。
3. **分隔符转义**：`JQRS1` 存档全字段数值型，`|`/`,` 无注入风险（ROUND_28 D7-07 已正面核验，本轮 D1-09 撤回）。真正的新缺口是**尾部空白**：`deserialize_state` 不 trim，末格 `revealed="1\n"` 静默变 false（D1-01，P2），这是「分隔符转义≠空白容错」的独立面。
4. **事件名映射**：ROUND_28 D5-01（GameType%d 全等查找）、D5-02（61 名落默认 move）、D5-05（fuzz 丢弃结果）已充分覆盖，本轮归跨域；新面为码值镜像 `Ev::as_u8`/`from_u8` 双 match 无互逆断言（D5-01，P3）。
5. **行号映射/文案真值**：`gen_forward_text_atlas.py` 顶部与 ROWS 注释行号自相矛盾（D3-01）、`asset.rs:897` vs `:908` 行号注释冲突（D3-02）、人工「视觉确认」行号无机器判据（D7-01）、生成器产物污染 spak_res 事实源（D6-01）——四条为本轮文字/编码域最高价值新增。
6. **同视角重复编排**：ROUND_28 与 ROUND_78 同为「字符串与编码」，导致本轮 54 条跨域重复（占 54%）。此为 `ROUND_ANGLES.md` 25 轮周期视角轮换的结构性后果（D8-02），如实标注而非改判为真问题。

## Top P0

本轮无 P0（静态审计，无崩溃/数据丢失级实测）。

优先修复（按杠杆）：
1. **P2 — D1-01 `save.rs:500-503,537`**：`deserialize_state` 入口对全文 `trim()`，或 `revealed` 匹配改 `cell_fields[2].trim()`；补一条「尾部换行 round-trip 保留末格 revealed=1」回归。影响外部 shell 写档与任何带尾随空白的存档。
2. **P2 — D2-01 `rodata_event_taxonomy.py:20`**：正则改 `rb'(?:Junqi|Misc)\.[A-Za-z0-9%]+'`（与 `event_code_map_check.py:29` 同源），恢复 `Junqi.GameType%d` 模板名真值。
3. **P2 — D6-01 `make_login_atlas.py:19`**：把生成物输出改到 `rev64/forward/src_rs_rust/assets/`，禁止写回 `rev64/dist/spak_res/`；同步 `rebuild_rust_apk.sh` 的 refs 口径。

次优先：D1-03/D1-04（属性字符串转义与数值解析）、D3-01/D3-02（行号注释矛盾）、D4-02（诊断串无门禁绑定）、D5-01（码值互逆断言）。

## 方法论沉淀

- **同视角去重优先**：先 grep ROUND_01–77 + FIX_QUEUE 再下结论；ROUND_28 同角度全覆盖，本轮把 54 条已记项归跨域重复，符合「重复不可避免、如实标注是纪律」。
- **实测对照防误判**：D2-01 用 `python3 -c` 对照两个正则对 `Junqi.GameType%d` 的匹配结果，坐实截断（taxonomy=`Junqi.GameType`，event_code=`Junqi.GameType%d`）；D4-06 实数 ROWS=28 行撤回疑点；D9-08 读 `make_gameset_atlas.py:16` labels[5/6] 撤回行号疑点。
- **新面定位法**：ROUND_28 已记「分隔符注入安全」，本轮转而查「尾部空白容错」；已记「7/73 表重复」，本轮转查「as_u8/from_u8 镜像」——同角度换子面而非重复计数。
- **诚实边界**：未 build/test、未连设备；P0=0；真问题 26 全部可复现定位（file:line + 证据），撤回 20 全部写出反证，跨域 54 全部指名主域。

候选总数=100，真问题=26/撤回=20/跨域重复=54/未开域=0。
