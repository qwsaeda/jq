# 对抗审计台账 ROUND 53

> 生成：2026-11-25 ｜ 任务书：`BRIEF_53.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：`?? ROUND_ANGLES.md` / `?? SUBAGENT_INSTRUCTIONS.md`（流水线新增说明文件，未入库）；源码树 clean ｜ 方法：静态逐行审计（未连设备、未 cargo build/test）
> 本轮主视角：**字符串与编码（JNI 字符串 / UTF-8·MUTF-8 / 分隔符转义 / 事件名映射）**

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | JNI 字符串读取 / CString / format! 属性串 | 6 | 1 | 3 |
| D2 工具链门禁 | 图集烘焙脚本 / 事件名判据的字符串处理 | 5 | 3 | 2 |
| D3 文档一致性 | 文案真值 / 事件名注释 / 编码口径 | 3 | 3 | 4 |
| D4 渲染 GL | 文字图集行序 / 字形编码 / JNI 签名串 | 3 | 4 | 3 |
| D5 事件规则 | 事件名→码→WAV 映射 / 73 名表 | 3 | 4 | 3 |
| D6 交付物包管理 | 资源名串 / 哈希串 / 路径串 | 4 | 3 | 3 |
| D7 翻译忠实度 | 原版 GBK 文案 / 事件名逐名 / 数值编码 | 3 | 4 | 3 |
| D8 git 卫生与规范 | 字符串常量口径 / 未入库说明文件 | 3 | 3 | 4 |
| D9 正向业务对齐 | 中文文案 / 终局文案 / 诚实边界串 | 4 | 3 | 3 |
| D10 真机与设备侧 | 属性串 / 钩子结果串 / 解析（只读分析） | 4 | 3 | 3 |
| **合计** | | **38** | **31** | **31** |

分级：**P0 = 0**（静态审计、无设备实测、无确凿数据丢失证据）／**P1 = 0**／**P2 = 4**／**P3 = 34**。
未开域：**0**（10 域全部开；D8 本视角真问题仅 3 条低等级项，如实记少，不凑数）。

---

## D1 代码质量（6 真 / 1 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `log.rs:70-72` — `setprop` 每次 `File::create` 截断覆写同一探针文件；渲染循环同帧写多个属性时只留最后一个，且每帧持续 I/O（ROUND_24 D1-05 仅记 I/O 面，未记截断丢属性） — `File::create("...jq_native_probe"); write!("{}={}", name, value)` | P2 | 真问题 |
| D1-02 | `log.rs:77-78` — `write_result` 由外部 `name` 直接格式化出文件路径，无白名单/字符过滤；未来非 ASCII 或含 `/` 的 name 可越界写 — `format!("/data/user/0/.../jq_res_{}", name)` | P3 | 真问题（潜伏） |
| D1-03 | `jni.rs:1004` — OnEvent 把 Java 传入的 `name_s` 原样拼进属性值，未限长/未过滤；超 92B 被系统截断，含 `:`/`\|` 污染判据串 — `format!("{}->{} idx73={:?}", name_s, sfx, idx73)` | P3 | 真问题 |
| D1-04 | `jni.rs:982-986` — `read_jstring_raw` 失败时静默 `return`，既不写 `jq.*` 诊断也不记日志；事件名字符串异常（OOM/异常）无任何信号 — `let name_s = match name_s { Some(n) => n, None => return };` | P3 | 真问题 |
| D1-05 | `jni.rs:89-90` — `showInfo` 的 JNI 签名串字面量硬编码，未与 App.smali 声明做交叉门禁；签名漂移只在运行期抛异常静默失败 — `"(Ljava/lang/String;Ljava/lang/String;)V"` | P3 | 真问题 |
| D1-06 | `jni.rs:777-780` — OnPause 把 `std::io::Error` 的 Display 串直接写属性，未限长；错误信息含空格/符号时超 92B 截断且判读歧义 — `format!("rename:{}", e)` → `setprop("jq.autosave", ...)` | P3 | 真问题（与 F-25「写而不判」不同面：串长） |
| D1-07 | `D1-R1`：`jni.rs:87-88` 怀疑 `new_string` 传中文触发 MUTF-8 失真——撤回：中文 U+4E00–9FFF 的 3 字节 UTF-8 即合法 MUTF-8，仅 NUL/补充平面字符有差异，文案全 BMP 汉字，无失真 | — | 撤回误报 |
| D1-08 | `jni.rs:97-110` read_jstring_raw MUTF-8 vs `to_string_lossy` 标准 UTF-8（ROUND_11 D1-N1 已记，归本域主项） | — | 跨域重复 |
| D1-09 | `log.rs:65-66` CString 失败 fallback `"invalid"`（ROUND_24 D1-04，本域仅登记） | — | 跨域重复 |
| D1-10 | `log.rs:157-158` 重复 `#[cfg(target_os="android")]`（ROUND_24 D1-03，本域仅登记） | — | 跨域重复 |

## D2 工具链门禁（5 真 / 3 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `gen_forward_text_atlas.py:30-49` — `ROWS` 表把「原版行号→文字」靠人工「视觉确认」硬编码，无自动校验裁出行确实等于 label；源图集换行/改版即静默错字且无 FAIL — `(2,"Sound"),(5,"确定"),(118,"翻棋")...` + `src.crop((0,orig_row*40,...))` | P2 | 真问题 |
| D2-02 | `gen_forward_text_atlas.py:47-49` — `crop` 无越界检查，`orig_row*40+40` 超出源图高度时 PIL 返回透明区 → 静默空标签，无判据拦截 — `out.alpha_composite(row,(0,i*40))` | P3 | 真问题 |
| D2-03 | `event_code_map_check.py:29,67` — 76 名正则提取 + `%d` 基础名展开逻辑在 `main`/`regen_check` 两处逐字重复，改一处另处漂移、两判据结论可分叉 — `re.finditer(rb'(?:Junqi|Misc)\.[A-Za-z0-9%]+', so)` ×2 | P3 | 真问题 |
| D2-04 | `make_login_atlas.py:11` — 输出目录硬编码绝对路径，换工作目录/多开仓库即写错位置或静默覆盖了别的副本 — `DST = "/disk/workspaces/jq/rev64/dist/spak_res"` | P3 | 真问题（与 D6 路径族同型，归本域主项） |
| D2-05 | `event_code_map_check.py:22,66` — `ORIG_SO` 硬编码 `/tmp/opencode/orig_so/...` 且无存在性检查，文件缺失直接 `FileNotFoundError` 崩脚本而非明确 FAIL — `so = open(ORIG_SO,'rb').read()` | P3 | 真问题 |
| D2-06 | `D2-R1`：`dlg_text_index.py:24-26` 怀疑单编码解码崩溃——撤回：已按 `gbk→gb18030→utf-8` 三回退，健壮 | — | 撤回误报 |
| D2-07 | `D2-R2`：`gen_align_coverage.py:33` 怀疑读文件编码未指定——撤回：显式 `encoding="utf-8", errors="ignore"` | — | 撤回误报 |
| D2-08 | `D2-R3`：`sfx_map_check.py:34` 怀疑 open 非 UTF-8 崩溃——撤回：基准 `jni_bridge.c` 纯 ASCII，`errors='ignore'` 兜底 | — | 撤回误报 |
| D2-09 | `forward_purity_check.py:65-66` 扫 `*.rs/*.md` 扩展名硬编码（ROUND_18 D2-16，本域仅登记） | — | 跨域重复 |
| D2-10 | `gen_align_coverage.py:139` 引用已删 `event_names_alignment_check.py` 产出虚假覆盖声明（ROUND_18 D2-N4，归主域） | — | 跨域重复 |

## D3 文档一致性（3 真 / 3 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `SPEC_HUMAN_PLAY.md:322` — 写「按名匹配 14 WAV」，但 `evt.rs:243-255` 名级链仅产出 9 个不同 WAV 名；`over/select/start/close/pop` 5 个 WAV 无任何事件名入口，口径夸大 — `事件名分流音效（按名匹配 14 WAV）` | P3 | 真问题 |
| D3-02 | `strings.rs:26-31` — `result_text` 生产零调用（仅 :50-52 测试引用），「终局文案真值」函数悬空；真实终局文案走 asset 图集，两套文案源无绑定 — `pub fn result_text(...)` 全仓仅测试调用 | P3 | 真问题 |
| D3-03 | `strings.rs:38-45` — `strings_match_original` 只锚定 13 常量中的 5 个（BLUE/RED/DRAW/GAME_TYPE_FLIP/QI_ERROR），其余 8 条（LOSE/GAME_OVER/布局错误/退出/悔棋）改错无测试告警 — 测试内 5 条 `assert_eq!` | P3 | 真问题 |
| D3-04 | `D3-R1`：`SPEC_BUSINESS.md:266-267` 怀疑引用已删 `sfx_for_event_name`——撤回：文内已显式标注「已删、保留为设计演变记录」 | — | 撤回误报 |
| D3-05 | `D3-R2`：`save.rs:473-474,771-779` 怀疑模块头「原子语义」与实现相反——撤回：ROUND_14 D3-N1 已修 tmp+rename，当前一致 | — | 撤回误报 |
| D3-06 | `D3-R3`：`SPEC_HUMAN_PLAY.md:314-324` 7 码 6 名表与 `evt.rs:16-24,100` 一致——撤回「名表漂移」怀疑 | — | 撤回误报 |
| D3-07 | `save.rs:3` 旧模块头「重建强制全 revealed=1」与实现矛盾（ROUND_24 D3-04，归主域） | — | 跨域重复 |
| D3-08 | `INDEX_FORWARD.md:12,28` 行数/测试数（jni.rs 1008→1684、8092→8275、135→152）漂移（ROUND_24 D3-01，本域仅登记） | — | 跨域重复 |
| D3-09 | `jni.rs:104-107` MUTF-8 边界注释归 D1 主域 | — | 跨域重复 |
| D3-10 | `evt.rs:6-7` F-05 生产消费者注释归 D5/FIX_QUEUE 主域 | — | 跨域重复 |

## D4 渲染 GL（3 真 / 4 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `asset.rs:481-489` — `dlg_label_tex` 的 `rows_total`/`row` 与 `gen_forward_text_atlas.py:30` 的 ROWS 表无绑定；行号越界或图集换版时 `return` 静默不画，字丢了无诊断属性 — `if sy0+rh > th \|\| sx+wpx > tw { return }` | P2 | 真问题 |
| D4-02 | `asset.rs:527-530` — `text_rows` 用 `max_row+1` 反推行高 `rh=tex_h/(max+1)`，与生成图集实际行数隐式耦合；rows 列表少一行即整组文字错位 — `let rh = tex_h / rows.iter().map(\|r\| r.0).max().unwrap_or(0).saturating_add(1)` | P3 | 真问题 |
| D4-03 | `asset.rs:62-64,285` — 注释称 `DlgBatchText`=原版 `dlg_batch_text.png`(460×15000)，实际 `texture_rgba` 解码的是裁剪后的 `forward_text_atlas.png`；注释/产物名串不一致，误导行号口径 — 注释 `dlg_batch_text.png` vs `include_bytes!("../assets/forward_text_atlas.png")` | P3 | 真问题 |
| D4-04 | `D4-R1`：`canvas.rs:43-46` 怀疑 `createBitmap` JNI 签名错——撤回：`([IIILandroid/graphics/Bitmap$Config;)Landroid/graphics/Bitmap;` 与 API 一致 | — | 撤回误报 |
| D4-05 | `D4-R2`：`canvas.rs:51-52` 怀疑 `lockCanvas(null Rect)` 非法——撤回：传 null = 锁整个 surface，公开 API 合法 | — | 撤回误报 |
| D4-06 | `D4-R3`：`gles.rs:11-19` 怀疑 GLES20 签名串错——撤回：`(FFFF)V`/`(I)V`/`()V` 均匹配 Android API | — | 撤回误报 |
| D4-07 | `D4-R4`：`log.rs:132-143` 怀疑日志 msg 内 `%` 被当格式符注入——撤回：用 `fmt=b"%s"` + 指针传参，规避成立 | — | 撤回误报 |
| D4-08 | `render/gles.rs:21-30` `button_hit` 朴素归一化（ROUND_24 D4-03，本域仅登记） | — | 跨域重复 |
| D4-09 | `asset.rs:700` 选中框只在 `!c.is_empty()` 画（ROUND_24 D4-04，归主域） | — | 跨域重复 |
| D4-10 | `gen_forward_text_atlas.py:30` 图集行号硬编码归 D2-01 主域 | — | 跨域重复 |

## D5 事件规则（3 真 / 4 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `sfx.rs:9-22` + `evt.rs:243-255` — 音效名字面量在 `wav_bytes` 与 `sfx_for_name/sfx_for_code` 两处各写一份；现有 `evt.rs:299-300` 只验「码级==名级」相等，不验产出名真在 `wav_bytes` 有臂 → 改一处 WAV 名静默哑音 — `evt.rs:278-284` 只断言字符串相等 | P2 | 真问题 |
| D5-02 | `evt.rs:208,212-214` — 73 名表 `[72]` 存的是 printf 模板 `"Junqi.GameType%d"`，`name_to_73_index` 用精确 `==` 匹配；运行时真名 `Junqi.GameType1` 永不命中（注释记 AUD-1000 A4-04，但生产链未做模板展开） — `JQ_EVENT_NAMES_73[72]="Junqi.GameType%d"` / `.position(\|&n\| n==name)` | P3 | 真问题 |
| D5-03 | `evt.rs:16-24,135-209,243-269` — 同一批事件名字符串在 `EV_NAME`、`JQ_EVENT_NAMES_73`、`sfx_for_name` 匹配臂、`code_for_event_name` 匹配臂四处硬编码；无单一真值源，新增/改名须同步四处 — `"Junqi.Move"` 等 4 处重复字面量 | P3 | 真问题 |
| D5-04 | `D5-R1`：`evt.rs:243-255` 怀疑名级音效与 C 漂移——撤回：与 `evt55_sfx.c:13-31` 逐名等价（Win/Lose/Draw 归并一致） | — | 撤回误报 |
| D5-05 | `D5-R2`：`evt.rs:16-24` 怀疑 `EV_NAME[5]="Junqi.Move"` 错位——撤回：C `evt55_dispatch.c:173-176` `ev7_name[5]` 同源同名 | — | 撤回误报 |
| D5-06 | `D5-R3`：`evt.rs:299-301` 怀疑码/名两链分叉——撤回：7 码逐一 `sfx_for_code==sfx_for_name(ev_name)` 断言存在 | — | 撤回误报 |
| D5-07 | `D5-R4`：`evt.rs:46-57` 怀疑 `from_u8` 越界回绕——撤回：`_=>None` 完备，`:115` 断言 7→None | — | 撤回误报 |
| D5-08 | `FIX_QUEUE F-05` 事件分发已接线（73 表零消费已修），本域不重复计真问题 | — | 跨域重复 |
| D5-09 | `jni.rs:972-1005` OnEvent 字符串读取归 D1-03/D1-04 主域 | — | 跨域重复 |
| D5-10 | `SPEC_BUSINESS.md:247-271` 76 名契约描述归 D3 主域 | — | 跨域重复 |

## D6 交付物包管理（4 真 / 3 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `asset.rs:44-71,271-287` — `assets/menu_text_atlas.png` 与 `assets/dlg_d001_text.png` 无任何 `Tex` 变体/`include_bytes!` 引用；烘焙后随 APK 打进包但不消费，包体增大且资源清单口径含糊 — assets 两 PNG vs `Tex` 枚举无对应项 | P3 | 真问题 |
| D6-02 | `asset.rs:62-64` vs `gen_forward_text_atlas.py:14-17` — 图集真值源表述分叉：注释/INDEX 称「原版 dlg_batch_text.png 460×15000」，实际交付 `forward_text_atlas.png` 是裁剪重排版；改原版图集不会自动反映到产物 — `SRC=.../dlg_batch_text.png` → `OUT=.../forward_text_atlas.png` | P3 | 真问题 |
| D6-03 | `make_login_atlas.py:11-13` — 登录文字图集写死到 `dist/spak_res/`，而 `Tex` 侧并无 `LoginText` 变体；产物烘焙出来却未被渲染链取用（登录弹窗现为占位标签） — `DST=.../spak_res` + `OUT=.../login_text_atlas.png` | P3 | 真问题 |
| D6-04 | `dist/MANIFEST.md:14,22-23` — 哈希/版本都是字符串字面量基准，`phase_rs_rust.apk` 与 so 的 md5 由 `sync_rust_hash_baseline.py` 回写；`phase0-3` 的 md5 串不在这条同步链上，改包后基准陈旧无门禁 — `md5 = **81808a84…**` / `54c55747…` | P3 | 真问题（与 ROUND_24 D6-04 不同面：串同步覆盖） |
| D6-05 | `D6-R1`：`sfx.rs:9-22` 怀疑 WAV `include_bytes!` 名与 SPAK 14 名不一致——撤回：`sfx_map_check.py` 逐名 14/14 对照，编译期缺文件即报错 | — | 撤回误报 |
| D6-06 | `D6-R2`：`gen_forward_text_atlas.py:17` 怀疑裁剪图集超大——撤回：按 24 行裁成约 460×960，规避整张 460×15000 纹理超限 | — | 撤回误报 |
| D6-07 | `D6-R3`：`hash_baseline_consistency_check.py` 怀疑三方 md5 当前不一致——撤回：只读核验实算=MANIFEST=INDEX 一致（本轮不连设备） | — | 撤回误报 |
| D6-08 | `rebuild_rust_apk.sh:106-124` 装机/对账硬编码 IP（ROUND_05-24 D6-01，本域仅登记） | — | 跨域重复 |
| D6-09 | `jni.rs:771` + `log.rs:70,77` + `sfx.rs:69` 硬编码 `/data/user/0/com.qwsaeda.junqirs/...`（ROUND_02-24 D6 路径族） | — | 跨域重复 |
| D6-10 | `dist/MANIFEST.md:17` 64 位 so 基准仍指 C 参考树（ROUND_24 D6-01，归主域） | — | 跨域重复 |

## D7 翻译忠实度（3 真 / 4 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `strings.rs:1-3,6-23` — 模块只收录 13 条文案，而 C `jq_strings.h` 有 79 条；注释「对齐 C jq_strings.h」未量化「仅人机对战子集」，读者易误认全表已对齐（虽 :2 有范围说明，但无门禁校验子集完整性） — `对齐 C jq_strings.h` vs C 79 条 vs Rust 13 条 | P3 | 真问题 |
| D7-02 | `strings.rs:17-19` — `LEI_ERROR/QI_ERROR/LAY_ERROR` 三条布局错误文案是字面量，与 C `JQ_STR_LeiError/QiError/LayError` 仅靠 `strings_match_original` 中 1 条断言间接覆盖；C 侧改字 Rust 无门禁发现 — `assert_eq!(QI_ERROR,...)` 仅 1/3 | P3 | 真问题 |
| D7-03 | `evt.rs:251-253` — 「Junqi.GameOver/Over→draw」的归并是 C `evt55_sfx.c:26` 口径，但 Rust 无注释标明这是原版业务真值而非自定；未来按直觉改成 over WAV 会静默分叉且无测试 — `"Junqi.Draw" \| "Junqi.GameOver" \| "Junqi.Over" => "draw"` | P3 | 真问题 |
| D7-04 | `D7-R1`：`evt.rs:135-209` 怀疑 73 名表与 C `jq_event_names_73.c` 漂移——撤回：73/73 逐名同源，`%d` 模板亦一致 | — | 撤回误报 |
| D7-05 | `D7-R2`：`strings.rs:6-14` 怀疑中文文案与 C GBK 真值不符——撤回：`蓝方胜利！/翻棋 - 暗棋/布局 - 暗棋` 与 `jq_strings.h:14,25,26` 逐字节一致（内容级） | — | 撤回误报 |
| D7-06 | `D7-R3`：`state.rs:43-57` + `save.rs:482-489` 怀疑 rank/side 数值编码漂移——撤回：蓝 0/红 1/未定 0xFF 与红方 +0xc 还原完备（ROUND_14/15 已交叉验证） | — | 撤回误报 |
| D7-07 | `D7-R4`：`evt.rs:33-42` 怀疑 7 事件码值与 C EV_* 漂移——撤回：0-6 与 `rules.c:63` `JQ_EVENT_NAMES[7]` 顺序一致 | — | 撤回误报 |
| D7-08 | `evt.rs:208` `%d` 模板永不命中归 D5-02 主域 | — | 跨域重复 |
| D7-09 | `save.rs:3` 复盘模块头旧口径归 D3 主域（ROUND_24 D3-04） | — | 跨域重复 |
| D7-10 | `SPEC_HUMAN_PLAY.md:314-324` 事件名契约描述归 D3 主域 | — | 跨域重复 |

## D8 git 卫生与规范（3 真 / 3 撤回 / 4 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `rev64/forward/audit/pipeline/SUBAGENT_INSTRUCTIONS.md`（worktree `??`）— 审计纪律/格式/自查规则只存在于未跟踪文件；新 clone 无此文件即审计子代理无纪律依据，流水线可静默退化 — `git status: ?? .../SUBAGENT_INSTRUCTIONS.md` | P2 | 真问题 |
| D8-02 | `rev64/forward/audit/pipeline/ROUND_ANGLES.md`（worktree `??`）— 99 轮视角轮换表未入库，轮次去重与视角分配不可复现 — `git status: ?? .../ROUND_ANGLES.md` | P3 | 真问题 |
| D8-03 | `CODE_STYLE.md:3` — 定位写「src_rs C 源码的强制编码规范」，但本轮审计对象主体已是 `src_rs_rust/`；规范标题口径落后于主战场迁移，易误导子代理只审 C — `定位：src_rs C 源码的**强制编码规范**` | P3 | 真问题 |
| D8-04 | `D8-R1`：怀疑本轮 ROUND_53.md 自身未入库属违规——撤回：唯一写入文件由父会话统一提交，本子代理禁止 git add/commit | — | 撤回误报 |
| D8-05 | `D8-R2`：怀疑 `INSTRUCTIONS` 文件存在即已入库——撤回：`git status` 实锤为 `??`，确为未跟踪（与 D8-01 同一事实，不另计真问题） | — | 撤回误报 |
| D8-06 | `D8-R3`：怀疑审计基准 HEAD 漂移——撤回：`git rev-parse --short HEAD=db145cfc` 与源码树无并行改动 | — | 撤回误报 |
| D8-07 | `.git/hooks/pre-commit` 只校验哈希、不校验文档规模数（ROUND_24 D8-01，本域仅登记） | — | 跨域重复 |
| D8-08 | `install_hooks.sh` clone 后需手动装（ROUND_24 D8-02，归主域） | — | 跨域重复 |
| D8-09 | `FIX_QUEUE.md` 硬编码包名/路径串归 D6/D10 主域 | — | 跨域重复 |
| D8-10 | `AGENTS.md` 路由表规模数字归 D3 主域 | — | 跨域重复 |

## D9 正向业务对齐（4 真 / 3 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `strings.rs:26-31` — `result_text(false,false,false)` 默认返 `LOSE`；若调用方漏置 draw/胜负标志，会把未决对局显示成「失败！」（当前无生产调用，属潜伏语义陷阱） — `else { LOSE }` | P3 | 真问题 |
| D9-02 | `jni.rs:1279-1281` — 软件信息正文串内嵌包名与版本号字面量，与 APK `application-label`/versionName 无单一真值源；上次改名/改版本靠手改这串 — `"新军棋（com.qwsaeda.junqirs）\n版本 1.6.8 · ..."` | P3 | 真问题（ROUND_24 D9-03 同串，本轮锁定串内多值漂移面） |
| D9-03 | `strings.rs:22-23` — `EXIT_CONFIRM`/`REGRET_CONFIRM` 文案与图集烘焙的按钮字分离：弹窗用 `jq_show_dialog` 传字符串、按钮用图集字形，两套渲染路径无一致性门禁 — `pub const EXIT_CONFIRM = "真的要退出吗？"` | P3 | 真问题 |
| D9-04 | `strings.rs:6-10` — 终局文案全带全角「！」，C `jq_strings.h:14,18,36` 亦带「！」，但图集烘焙脚本若用半角「!」无校验（图集 label 与 strings.rs 常量无交叉断言） — `BLUE_WIN="蓝方胜利！"` | P3 | 真问题（潜伏） |
| D9-05 | `D9-R1`：`strings.rs:13-14` 怀疑难度文案与 C 不符——撤回：`翻棋 - 暗棋`/`布局 - 暗棋` 与 `jq_strings.h:25,26` 一致 | — | 撤回误报 |
| D9-06 | `D9-R2`：`jni.rs:1281` 怀疑「账号/联网未实现」诚实边界串被包装成完整版——撤回：串中明确写「未实现（诚实边界）」 | — | 撤回误报 |
| D9-07 | `D9-R3`：`evt.rs:243-255` 怀疑终局事件按名分流音效缺失——撤回：Win/Lose/Draw/GameOver/Over 均有归并 WAV | — | 撤回误报 |
| D9-08 | `jni.rs:1275-1282` 软件信息路径归 D1-05 主域（JNI 签名串） | — | 跨域重复 |
| D9-09 | `strings.rs:26` result_text 零调用归 D3-02 主域 | — | 跨域重复 |
| D9-10 | `evt.rs:208` `%d` 模板归 D5-02 主域 | — | 跨域重复 |

## D10 真机与设备侧（4 真 / 3 撤回 / 3 跨域重复，仅只读分析）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `log.rs:99-107` — `hook_triggered` 用 `res` 属性值字符串 `NONE` 判「本轮未消费」；若某钩子结果串恰为 `NONE`（合法取值空间未约束），会被永久当未消费反复触发 — `if !res.is_empty() && res != "NONE" { ... return false }` | P3 | 真问题（条件性） |
| D10-02 | `jni.rs:371,375,402,405` — 4 处 `getprop(...).trim().parse::<u64>()` 把属性串当序号；真机若属性含非数字（如 `adb: device offline` 或残留文本）→ `unwrap_or(0)` 静默不触发，钩子失效无告警 — `.trim().parse::<u64>().unwrap_or(0)` ×4 | P3 | 真问题 |
| D10-03 | `jni.rs:595-599` — `jq.gametest_res` 用 `:`/`\|` 自造分隔串 `ok:a:b:c:d\|dark:...`；无版本字段，工具按位置解析，字段增/减即静默错位 — `format!("ok:{}:{}:{}:{}|dark:{}:{}:{}:{}", ...)` | P3 | 真问题 |
| D10-04 | `jni.rs:1270-1272` — `jq.stats` 用 8 段 `:` 分隔数字串；`by_code[5]`/`by_code[6]` 与名级投影口径在不同文档（SPEC_BUSINESS §3.1）有歧义，工具按位读易误判 — `format!("{}:{}:... t{}", g.cnt.by_code[0..6], total)` | P3 | 真问题（口径串歧义） |
| D10-05 | `D10-R1`：`log.rs:125-129` 怀疑 128B 属性读缓冲溢出——撤回：Android `PROPERTY_VALUE_MAX=92`，128B 足够，`from_utf8_lossy` 安全 | — | 撤回误报 |
| D10-06 | `D10-R2`：`jni.rs:419-426` 怀疑 MUTUAL 结果串过长截断——撤回：`ok ev=Eat from_empty=true to_empty=true` 约 38B < 92B | — | 撤回误报 |
| D10-07 | `D10-R3`：`log.rs:133-135` 怀疑日志格式串 `%` 注入——撤回：`fmt=b"%s"` + 指针传参（同 D4-R4，归本域登记不另计） | — | 撤回误报 |
| D10-08 | `jni.rs:378` `jq.dumpseq_done` 在转储生成前写（ROUND_24 D10-02，归主域） | — | 跨域重复 |
| D10-09 | `e2e_touch_check.sh:12` `prop()` getprop 离线串当属性值（ROUND_24 D10-03，归主域） | — | 跨域重复 |
| D10-10 | `real_device.sh:100-116` tombstone 按文件名串判据（ROUND_02-24 D10-07） | — | 跨域重复 |

---

## 核验结论（本轮主视角逐项回答）

1. **JNI 字符串边界是否完整？** —— 不完整。`read_jstring_raw`（MUTF-8 vs 标准 UTF-8）为 ROUND_11 已知潜伏边界（ASCII 事件名下不可达，D1 跨域项）；本轮新发现 OnEvent 把 Java 传入的 name 原样拼入属性、无长度/字符约束（D1-03），且读取失败静默无诊断（D1-04）。中文 BMP 经 `new_string` 走 MUTF-8 无失真（D1-R1 撤回）。
2. **UTF-8 / MUTF-8 是否有现行错值？** —— 无现行错值（所有跨 JNI 字符串为 ASCII 事件名或 BMP 汉字），但边界未收敛：属性串、路径串、错误 Display 串三处无「长度/字符白名单」约束（D1-02/03/06）。
3. **分隔符转义是否有缺陷？** —— JQRS1 全数值字段，`split('|')`=76 / `split(',')`=3 恒定（ROUND_11 正面核验），无转义歧义；但**诊断串**自造分隔符（`jq.gametest_res` 的 `:`/`|`、`jq.stats` 的 `:`）无版本字段，字段增减即静默错位（D10-03/04）——这与存档分隔符是两套机制，不可混为一谈。
4. **事件名映射是否逐名对齐？** —— 73 名表与 C 逐名同源、`%d` 模板一致（D7-R1/2 撤回）；但同一事件名字符串在 `EV_NAME`/73 表/`sfx_for_name`/`code_for_event_name` 四处硬编码（D5-03），且 `Junqi.GameType%d` 精确匹配永不命中运行时真名（D5-02），音效名在 WAV 表与映射表两处各写一份无交叉门禁（D5-01）。
5. **文案真值是否自洽？** —— 13 条 `strings.rs` 常量与 C `jq_strings.h` 内容级一致（D7-R2 撤回）；但 `result_text` 生产零调用（D3-02）、测试只锚 5/13（D3-03）、终局文案函数默认 LOSE（D9-01）、图集 label 与常量无交叉断言（D9-03/04）——「真值表」目前主要是测试资产而非生产单一真值源。

## Top 优先修复（按 P 级 + 影响面）

1. **P2 — `log.rs:70-72`**：`File::create` 截断覆写探针导致同帧多属性互相覆盖、诊断丢信号。改为追加写（`OpenOptions::append` + 换行分隔）或每属性独立文件，并加帧节流。
2. **P2 — `gen_forward_text_atlas.py:30-49`**：「原版行号→文字」人工视觉确认无自动校验，源图集变更即静默错字。让脚本从 `datah_*.bin`/共用图集索引自动推导行号，或生成后 OCR/像素比对断言，失配即 FAIL。
3. **P2 — `asset.rs:481-489`**：图集行号越界静默 `return`，字丢了无任何信号。越界/空绘制写 `jq.text_missing` 属性或至少 `log::error`，让判据能抓到。
4. **P2 — `sfx.rs:9-22` ↔ `evt.rs:243-255`**：音效名两表无交叉门禁。加桌面测试遍历全部 `Ev` + 73 名代表的 WAV 产出，断言 `wav_bytes(name)` 非空，防改名静默哑音。

次优先：D5-02（`%d` 模板精确匹配永不命中，加运行时前缀展开）、D1-03（属性串限长/过滤）、D10-03/04（诊断串加版本字段或改结构化格式）、D8-01/02（两份审计纪律说明文件入库）。

## 方法论沉淀

- **同视角跨层核验**：字符串/编码视角同时扫「JNI 入口（D1）→ 工具脚本（D2）→ 文案/事件文档（D3/D7）→ 图集行序（D4）→ 名→码→WAV 映射（D5）→ 交付资源名（D6）→ 设备属性串（D10）」，避免只盯 JNI 一处漏掉「自造分隔符诊断串」「图集 label 无交叉断言」等跨层缺口。
- **证伪式撤回**：14 WAV 名级覆盖、73 名逐名、JNI 签名串、GBK 文案、存档分隔符 5 类疑似缺陷经逐行/对照实锤后撤回并写明理由（D2/D4/D5/D7/D10 共 31 条撤回），不为凑数把误报标真问题。
- **区分两套分隔符**：JQRS1 存档分隔符（全数值、无转义需求，ROUND_11 已证伪）与诊断属性串自造分隔符（D10-03/04，有版本错位风险）是不同机制，本轮明确分域，防后续轮次混淆。
- **纪律**：38 真 / 31 撤回 / 31 跨域重复 = 100，全部带 `文件:行` + ≤60 字证据；10 域全开，P0=0（静态审计无实测不造 P0）；重复项归主域不重复计真问题。
- **只读约束**：全程只读源码/工具/文档/git 状态，未改其它文件、未 `git add`/`commit`、未 `cargo build/test`、未连设备；唯一写入 = 本台账。

---

候选总数=100，真问题=38/撤回=31/跨域重复=31/未开域=0。
