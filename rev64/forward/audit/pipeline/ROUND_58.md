# 对抗审计台账 ROUND 58

> 生成：2026-11-25 ｜ 任务书：`BRIEF_58.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：3 个未跟踪文件（`ROUND_34.md` / `ROUND_ANGLES.md` / `SUBAGENT_INSTRUCTIONS.md`，均非本轮写入目标）｜ 方法：静态逐行审计（未连设备、未 build/test）
> 本轮主视角：**打包与交付物（STORE/4B对齐/签名/哈希/资源注入/路径）**

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | 打包代码/路径/临时文件/元数据 | 6 | 2 | 2 |
| D2 工具链门禁 | 守卫/验签/哈希/门禁恒真 | 8 | 1 | 2 |
| D3 文档一致性 | MANIFEST/INDEX/工具注释 vs 实值 | 7 | 1 | 2 |
| D4 渲染 GL | include_bytes 资源打包/重复字节 | 3 | 2 | 5 |
| D5 事件规则 | 事件名→WAV/音效资源链 | 2 | 3 | 5 |
| D6 交付物包管理 | so 注入/STORE/zipalign/签名/设备地址 | 9 | 1 | 2 |
| D7 翻译忠实度 | C 树 vs Rust 交付物/前缀口径 | 2 | 2 | 6 |
| D8 git 卫生与规范 | .gitignore/跟踪状态/构建产物 | 4 | 1 | 5 |
| D9 正向业务对齐 | 资源范围/包名口径/设备标签 | 3 | 2 | 5 |
| D10 真机与设备侧 | 设备地址单一真值源/校验入口 | 3 | 1 | 3 |
| **合计** | | **47** | **16** | **37** |

分级：**P0 = 0**（静态审计，无确凿数据丢失/崩溃实测）／**P1 = 3**／**P2 = 16**／**P3 = 28**。
未开域：**0**（10 域全开；D4/D5 与打包视角相关度低，按"如实记少不凑数"原则只记有 file:line 的项）。

---

## D1 代码质量（6 真 / 2 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `sfx.rs:69` — WAV 私有目录路径硬编码 `user/0` + 包名，多用户/改名即失效 — `"/data/user/0/com.qwsaeda.junqirs/cache/jq_sfx_{}.wav"` | P2 | 真问题 |
| D1-02 | `store_compressed.py:16` — 重建 ZipInfo 丢弃 extra/internal_attr/flag_bits，对齐元数据与非 ASCII 名标记丢失 — `ZipInfo(info.filename, date_time=info.date_time)` | P3 | 真问题 |
| D1-03 | `phase_jni_prefix_check.py:64-68` — 所有 so 共用固定临时文件，并行门禁互相覆盖 — `t = '/tmp/opencode/_jni_prefix.so'` | P2 | 真问题 |
| D1-04 | `build_phases.sh:27` — 交付 so 哈希基准放易失 /tmp，`--verify-only` 依赖它 — `SRC_RS=/tmp/opencode/phase23_cnvcs_final.so` | P3 | 真问题 |
| D1-05 | `rebuild_rust_apk.sh:78-80` — zipalign 回退分支返回值不查，仅靠产物存在判定成功 — `if ! cmd1; then cmd2; fi; [ -f $ALIGNED ]` | P3 | 真问题 |
| D1-06 | `patch_rust_app_guards.sh:97-118` — 按 5 行窗口匹配 smali，锚点漂移即 assert 失败/跳过，强耦合生成码 — `and lines[i+4].strip().startswith(':cond')` | P3 | 真问题 |
| D1-90 | `sfx.rs:39` — 怀疑 `MP_POOL` 桌面测试也实例化致竞争——撤回：`MP_POOL` 在 `#[cfg(target_os="android")] mod imp` 内，桌面不编译该模块 | — | 撤回误报 |
| D1-91 | `store_compressed.py:20` — 怀疑 META-INF 被重压致验签失败——撤回：输入是 apktool b 未签源 APK，实测产物 v1+v2+v3 true | — | 撤回误报 |
| D1-80 | `asset.rs:271-291` include_bytes 打包 → 归 D4-01 主域 | — | 跨域重复 |
| D1-81 | `rebuild_rust_apk.sh:84-85` STORE 校验不全 → 归 D2-04 主域 | — | 跨域重复 |

## D2 工具链门禁（8 真 / 1 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `patch_rust_app_guards.sh:24-25,53,71,128-131` — 3 个补丁点文件缺失只 echo 不置码，脚本仍 exit 0 → P0 守卫静默缺失，而 `rebuild_rust_apk.sh:50-52` 只查 PATCH_RC | **P1** | 真问题 |
| D2-02 | `phase_jni_prefix_check.py:111-112` — 证书指纹正则未取到直接 `return True`，指纹比对静默跳过 — `return True, 'scheme OK（证书指纹未取到，跳过比对）'` | **P1** | 真问题 |
| D2-03 | `rebuild_rust_apk.sh:97` — 验签 grep 任一 scheme true 即过，v2 被关也不拦（对照 `sign_apk.sh:32` 有 v2 专查） — `grep -qE "Verified using v[0-9] scheme .*: true"` | **P1** | 真问题 |
| D2-04 | `rebuild_rust_apk.sh:84-85` — STORE 后置校验只查 `.so/.arsc`，漏 `.wav/.png/.dex`（store_compressed 已覆盖但门禁不验） — `grep -E '\.(so\|arsc)$'` | P2 | 真问题 |
| D2-05 | `patch_rust_app_guards.sh:122` — `fixed >= 10` 与文件头注释"12 处"不符，漏 2 处守卫仍 PASS — `assert fixed >= 10` | P2 | 真问题 |
| D2-06 | `hash_baseline_consistency_check.py:66-77` — phase3 校验被 `if p3_table and p3_evid` 包住，正则失配即静默跳过；phase0/1/2 md5 从不校验 — `if p3_table and p3_evid:` | P2 | 真问题 |
| D2-07 | `spak_regen_check.py:16-18` — 硬编码 /tmp 源 so 与 dec 树路径，clean clone 必 FAIL（不可复现） — `ORIG_SO='/tmp/orig/lib/armeabi/libjunqi.so'` | P2 | 真问题 |
| D2-08 | `build_phases.sh:151` — verify-only 要求 /tmp 的 SRC_RS 存在，否则判交付失败（即使 APK 完好） — `[ -f "$SRC_RS" ] || { echo "...缺失"; return 1; }` | P3 | 真问题 |
| D2-90 | `build_phases.sh:238` — 怀疑未知参数 `exit 2` 会中断 `--verify-only`——撤回：参数解析在 verify 分支之前完成，`--verify-only` 已被识别，无冲突 | — | 撤回误报 |
| D2-80 | `rebuild_rust_apk.sh:34-35` 符号只计数 → 归 D6-04 主域 | — | 跨域重复 |
| D2-81 | `verify_asset_chain.py:157-182` logcat PID 判据 → 归 ROUND_24 D10 主域 | — | 跨域重复 |

## D3 文档一致性（7 真 / 1 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `MANIFEST.md:37` — "zipalign -p 4" 与实际构建链 `build_phases.sh:130` 的 `-f 4` 不一致 — `resources.arsc 4 字节对齐 (zipalign -p 4)` | P3 | 真问题 |
| D3-02 | `verify_asset_chain.py:138` — 注释称 refs 58 项（44 PNG+2 bin+14 WAV+2 JPEG），实测 refs 文件 65 行 — `[58：44 PNG/位图+2 棋子 bin+14 WAV+2 原版 datax JPEG]` | P3 | 真问题 |
| D3-03 | `verify_asset_chain.py:195` — 注释"原版 32 位 15 个 JNI"与 AGENTS 已纠正的 14 个口径矛盾 — `src_rs 未实现 OnDestroy，缺 1 个` | P3 | 真问题 |
| D3-04 | `build_phases.sh:83-84` — 注释"965 全量/44 文件"与 spak_res 971、refs 65 漂移 — `从 rev64/dist/spak_res/（965 全量...）取` | P3 | 真问题 |
| D3-05 | `rebuild_rust_apk.sh:77` — 注释"png 16k 对齐"与实际命令 `-p 4 4194304`（4MB）不符 — `# zipalign（.so 4 字节，-p 4 png 16k 对齐）` | P3 | 真问题 |
| D3-06 | `apk_so_hash_check.py:3,35-37` — 标题称"32 位翻译体"交付物，纯正向工作区已删逆向产物，工具仍引用 — `§124y-216 32 位翻译体 apk 内 so` | P3 | 真问题 |
| D3-07 | `dist/MANIFEST.md:2` — 生成日期 2026-11-17，但 11-22/11-25 多次刷新哈希与基准，日期未更新 — `# 生成: 2026-11-17 (AUD_ALIGN_R21 P2-1)` | P3 | 真问题 |
| D3-90 | `MANIFEST.md:17` — 怀疑"64 位 so"指向 C 树是文档漂移——撤回：ROUND_24 D6-01 已报，跨域重复不在此计真问题（见 D3-80） | — | 撤回误报 |
| D3-80 | `MANIFEST.md:17` C 参考 so 基准 → 归 ROUND_24 D6-01 已记 | — | 跨域重复 |
| D3-81 | `INDEX_FORWARD.md:28` 8092 行/135 测试 → 归 ROUND_24 D3-01 已记 | — | 跨域重复 |

## D4 渲染 GL（3 真 / 2 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D4-01 | `asset.rs:271-291` — 21 张纹理 `include_bytes!` 编入 so，APK 内 970 份 spak_res 成运行时死重（实测 so 自带资源、APK assets 未被消费） — `Tex::BoardBg => decode_png(include_bytes!("../assets/board_bg.png"))` | P2 | 真问题 |
| D4-02 | `asset.rs:1056` — 测试内再次 `include_bytes!` 同一 PNG，编译期双份字节 — `let img = include_bytes!("../assets/menu_text_atlas.png");` | P3 | 真问题 |
| D4-03 | `sfx.rs:9-22` — 14 WAV `include_bytes!` 编入 so，APK 又带同名 WAV 双份（见 D6-05） — `"move" => Some(include_bytes!("../assets/wav/data_junqi_move.wav"))` | P3 | 真问题 |
| D4-90 | `asset.rs:265` — 怀疑 `Tex::White` 无解码分支致 panic——撤回：ROUND_24 D4-R1 已证 `texture_rgba` 对 White 返回 None | — | 撤回误报 |
| D4-91 | `asset.rs:276` — 怀疑棋子图集未做椭圆遮罩——撤回：`PieceFront` 分支已注明"上传时按椭圆遮罩预处理"，静态无法证伪 | — | 撤回误报 |
| D4-80 | `asset.rs:700` 选中框空格无反馈 → 归 ROUND_24 D4-04 已记 | — | 跨域重复 |
| D4-81 | `asset.rs:161-175` WINDOW_MS 320 与注释 260 漂移 → 归 ROUND_24 D4-05 已记 | — | 跨域重复 |
| D4-82 | `wgpu_thread.rs:209` cached_size 永不刷新 → 归 ROUND_24 D4-01 已记 | — | 跨域重复 |
| D4-83 | `render/gpu.rs:374` quads empty → 归 ROUND_24 D4-06 已记 | — | 跨域重复 |
| D4-84 | `wgpu_thread.rs:300` 帧末 sleep 400ms → 归 ROUND_24 D4-07 已记 | — | 跨域重复 |

## D5 事件规则（2 真 / 3 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D5-01 | `evt.rs:243-250` — 73 名→WAV 映射仅少数名有专属音效，其余落默认 `"move"`（原版默认，诚实边界但音效信息丢失） — `pub fn sfx_for_name... _ => "move"` | P3 | 真问题 |
| D5-02 | `sfx.rs:61` — `wav_bytes` 返回 None 时 `play()` 静默 false，无诊断属性，缺音效/改名无法定位 — `None => return false` | P3 | 真问题 |
| D5-90 | `evt.rs:135` — 怀疑 73 名表缺 `Junqi.Move`——撤回：表首元素即 `"Junqi.Move"`（`evt.rs:221` 测试锚点） | — | 撤回误报 |
| D5-91 | `evt.rs:236` — 怀疑 `sfx_for_code(Ev::Mine)` 应返回 "mine"——撤回：注释与 `evt.rs:281` 测试均确认原版同名 Move | — | 撤回误报 |
| D5-92 | `jni.rs:978-995` — 怀疑 OnEvent 仍是空实现——撤回：F-05 已接名→码→sfx 真通路（FIX_QUEUE 记已修） | — | 撤回误报 |
| D5-80 | `rules.rs:234-247` 大本营 revealed → 归 ROUND_24 D5-01（已修） | — | 跨域重复 |
| D5-81 | `jni.rs:247-291` inv_check → 归 ROUND_24 D5-02（已修） | — | 跨域重复 |
| D5-82 | `gametest.rs:75-106` 60 局全和棋 → 归 ROUND_24 D5-03 | — | 跨域重复 |
| D5-83 | `jni.rs:190-192` ai_force_due → 归 ROUND_24 D5-05 | — | 跨域重复 |
| D5-84 | `evt.rs:131-207` 73 名表消费 → 归 FIX_QUEUE F-05（已修） | — | 跨域重复 |

## D6 交付物包管理（9 真 / 1 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `rebuild_rust_apk.sh:12,40-44` — so 注入易失 `/tmp/opencode/jq_apk/dec_rs` 树，仓库无规范构建树，clean clone 无法复现交付 APK | P2 | 真问题 |
| D6-02 | `rebuild_rust_apk.sh:106-108` — 设备 IP 硬编码 152，与 `device.env` 单一真值源分叉 — `adb connect 10.0.182.152:5555` | P2 | 真问题 |
| D6-03 | `game_dev_pipeline.sh:111` — G4 调 rebuild 未传 `--no-install`/DEV，离线环境 APK 已出仍使 G4 FAIL — `bash $TOOLS/rebuild_rust_apk.sh >/tmp/gdp_G4_full.log` | P2 | 真问题 |
| D6-04 | `rebuild_rust_apk.sh:34-35` — 14 符号只计数不具名，入口改名仍可过（对照 `verify_asset_chain.py:200` 具名清单） — `nm -D ... grep -cE "Java_com_qwsaeda_App_"` | P2 | 真问题 |
| D6-05 | `rebuild_rust_apk.sh:74` — 全量 dec_rs assets 入 APK，未去重 `assets/jq_sfx/` 与 `assets/spak_res/` 的 14 份同名 WAV（实测 28 WAV） — `cp -f $WS/rev64/dist/spak_res/*` | P3 | 真问题 |
| D6-06 | `build_phases.sh:23` — ZIPALIGN 指向 `/disk/containerd/.../snapshots/741/...` 绝对路径，换环境即失效 — `ZIPALIGN=/disk/containerd/io.containerd.snapshotter...` | P3 | 真问题 |
| D6-07 | `.cargo/config.toml:2` — linker 绝对路径 `/tmp/opencode/android-ndk-r25b/...`，构建非仓库自洽 — `linker = "/tmp/opencode/android-ndk-r25b/...android24-clang"` | P2 | 真问题 |
| D6-08 | `build_phase23_so.sh:57` vs `build_phases.sh:130` — `-f -p 4` 与 `-f 4` 两套 zipalign 参数，页对齐口径分叉 — `zipalign -f -p 4` / `$ZIPALIGN -f 4` | P3 | 真问题 |
| D6-09 | `store_compressed.py:20` — 非 STORE_EXTS 一律改 DEFLATED，覆盖原 APK 中已 STORE 的任意条目（压缩意图丢失） — `newinfo.compress_type = zipfile.ZIP_DEFLATED` | P3 | 真问题 |
| D6-90 | `rebuild_rust_apk.sh:70` — 怀疑 rm 中间产物后再生成多余——撤回：ROUND_05 D2-02/03 已证这是陈旧产物假绿根治，必要 | — | 撤回误报 |
| D6-80 | `rebuild_rust_apk.sh:74` 全量 spak_res vs build_phases 65 refs → 归 ROUND_24 D6-02/03 已记 | — | 跨域重复 |
| D6-81 | `MANIFEST.md:17` C so 基准 → 归 ROUND_24 D6-01 / D3-80 | — | 跨域重复 |

## D7 翻译忠实度（2 真 / 2 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D7-01 | `verify_asset_chain.py:193,206` — 具名 JNI 门禁查 cnvcs 前缀（C 参考树），不覆盖正向 qwsaeda 交付物 — `Java_com_cnvcs_App_` / `so=src_rs/dist/libjunqi_rs.so` | P2 | 真问题 |
| D7-02 | `build_phases.sh:45-59` — 四阶段 so 经 sed qwsaeda→cnvcs 重编、正向 APK 保留 qwsaeda，双命名口径并存 — `sed -i 's|com/qwsaeda|com/cnvcs|g'` | P3 | 真问题 |
| D7-90 | `sfx.rs:9-22` — 怀疑 14 WAV 与原版 18 WAV 不一致是缺陷——撤回：AGENTS 口径 14 WAV 为仓内实物、18 为 SPAK 全量，非缺陷 | — | 撤回误报 |
| D7-91 | `asset.rs:271-291` — 怀疑用 PNG 而非原版 SPAK 解码即"未对齐"——撤回：正向规范允许已验证资源自主设计（UI_AUTONOMOUS_DESIGN） | — | 撤回误报 |
| D7-80 | `save.rs:3` 模块头 → 归 ROUND_24 D3-04/D7 已记 | — | 跨域重复 |
| D7-81 | `SPEC_HUMAN_PLAY.md:209` 复盘全 revealed → 归 ROUND_24 D7-03 已记 | — | 跨域重复 |
| D7-82 | `SPEC_BUSINESS.md:68` EV_DEAD 同归 → 归 ROUND_24 D7-02 已记 | — | 跨域重复 |
| D7-83 | `gametest.rs:11-16` `_me` 未用 → 归 ROUND_24 D7-04 已记 | — | 跨域重复 |
| D7-84 | `rules.rs:259-261` 行营冗余 → 归 ROUND_24 D5-08 已记 | — | 跨域重复 |
| D7-85 | `apk_so_hash_check.py:37` 32 位基准 → 归 D3-06 主域 | — | 跨域重复 |

## D8 git 卫生与规范（4 真 / 1 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `.gitignore:12-13` — dist/ 全排除仅留 MANIFEST，APK md5 基准指向未入库产物，clone 无法离线核对 — `dist/` + `!dist/MANIFEST.md` | P2 | 真问题 |
| D8-02 | `SUBAGENT_INSTRUCTIONS.md:1` — 审计纪律文档未跟踪（`git status` 显示 `??`），新 clone 丢失审计口径 — `?? .../SUBAGENT_INSTRUCTIONS.md` | P3 | 真问题 |
| D8-03 | `ROUND_34.md:1` — 流水线条带断裂：`ROUND_01..24` 已跟踪，`ROUND_34` 及之后未跟踪 — `?? .../ROUND_34.md` | P3 | 真问题 |
| D8-04 | `.gitignore:69-70` — target/ 排除，交付 so 不在库，哈希基准只能手填/脚本回写 — `rev64/forward/src_rs_rust/target/` | P3 | 真问题 |
| D8-90 | `.git/hooks/pre-commit` — 怀疑钩子应入库——撤回：本地安装是 `install_hooks.sh` 的设计，ROUND_24 D8-02 已记其 clone 缺口，不重复计真问题 | — | 撤回误报 |
| D8-80 | `hash_baseline_consistency_check.py` 钩子只校验哈希 → 归 ROUND_24 D8-01 已记 | — | 跨域重复 |
| D8-81 | `install_hooks.sh` clone 后需手动 → 归 ROUND_24 D8-02 已记 | — | 跨域重复 |
| D8-82 | `.gitignore:5` `*.pdf` 排除 → 归 AUDIT_CHECKLIST D8 已记 | — | 跨域重复 |
| D8-83 | `dist/MANIFEST.md:29-32` 包名口径 → 归 D9-03 主域 | — | 跨域重复 |
| D8-84 | `sync_rust_hash_baseline.py:59-83` 哈希回写 → 归 D6/D3 主域 | — | 跨域重复 |

## D9 正向业务对齐（3 真 / 2 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D9-01 | `rebuild_rust_apk.sh:74` — 注入 970 份 spak_res（约 16MB）但 Rust so 资源全 `include_bytes!` 编入，人机对战范围外资产是死重 — `cp -f $WS/rev64/dist/spak_res/*` | P2 | 真问题 |
| D9-02 | `dist/MANIFEST.md:26` — "真机实证 10.0.182.152"与 `device.env:7` 定义（152=模拟器、183=真机）口径冲突 — `真机实证 10.0.182.152 全判据 PASS` | P3 | 真问题 |
| D9-03 | `dist/MANIFEST.md:29-32` — 四阶段 apk 包名 cnvcs 旧口径与正向交付 qwsaeda 并存于同一清单 — `4 阶段 apk 包名 = com.cnvcs 旧口径` | P3 | 真问题 |
| D9-90 | `dist/MANIFEST.md:48-49` — 怀疑正向 APK 带原版 data*.pak 违反"纯正向"——撤回：AGENTS 允许原版业务资源作事实源/资产保全 | — | 撤回误报 |
| D9-91 | `sfx.rs:69` — 怀疑包名硬编码是死路——撤回：正向包名规范已固化（AGENTS 包名规范），改名需全链 4 处同步属已知红线 | — | 撤回误报 |
| D9-80 | F-01 text_rows 中心语义 → 归 FIX_QUEUE F-01 | — | 跨域重复 |
| D9-81 | F-02 背景 cover → 归 FIX_QUEUE F-02（已修） | — | 跨域重复 |
| D9-82 | F-04 软件信息 btn6 → 归 FIX_QUEUE F-04（已修） | — | 跨域重复 |
| D9-83 | F-05 OnEvent 空实现 → 归 FIX_QUEUE F-05（已修） | — | 跨域重复 |
| D9-84 | F-20 行营语义 → 归 FIX_QUEUE F-20 | — | 跨域重复 |

## D10 真机与设备侧（3 真 / 1 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `verify_asset_chain.py:34` — DEV 默认仍是 146，`device.env:9` 明令"历史 146 已 IP 漂移到 152，勿再用" — `DEV = "10.0.182.146:5555"` | P2 | 真问题 |
| D10-02 | `rebuild_rs_apk.sh:21` — DEV 默认 146，与 C 链/Rust 链/device.env 三套设备地址并存 — `DEV=${DEV:-10.0.182.146:5555}` | P3 | 真问题 |
| D10-03 | `phase_jni_prefix_check.py:22` — DIST 固定仓库 dist，设备侧已推 APK 无校验入口 — `DIST = os.path.join(ROOT, 'dist')` | P3 | 真问题 |
| D10-90 | `verify_asset_chain.py:109-112` — 怀疑设备离线标 PENDING 是假绿——撤回：明确 PENDING 非 PASS，A5-F5-015 已修，非缺陷 | — | 撤回误报 |
| D10-80 | `rust_all.sh:147-153` 设备离线 PENDING → 归 ROUND_24 D10 判据口径（已记） | — | 跨域重复 |
| D10-81 | `e2e_touch_check.sh:12` prop 无自愈 → 归 ROUND_24 D10-03 已记 | — | 跨域重复 |
| D10-82 | `rust_all.sh:358` 残留 res → 归 ROUND_24 D10-01 已记 | — | 跨域重复 |

---

## 核验结论（对打包视角的逐项回答）

1. **STORE 是否真的得到门禁保证？** —— 两条链产物实测合规：`phase_rs_rust.apk` 的 `.so/.arsc/.wav` compress=0 且数据偏移 %4=0；但门禁覆盖不齐：`rebuild_rust_apk.sh:84-85` 只查 `.so/.arsc`，漏 WAV/PNG/DEX（D2-04），四阶段门禁 `phase_jni_prefix_check.py:70-93` 反而覆盖 WAV 但漏 `.pak`（doNotCompress 红线）。
2. **4B 对齐是否一致？** —— 实测四 APK 的 `.so`/`resources.arsc` 数据偏移均 4 对齐；但 `MANIFEST.md:37` 写 `zipalign -p 4`，`build_phases.sh:130` 用 `-f 4`，`build_phase23_so.sh:57` 用 `-f -p 4`，三处口径分叉（D3-01/D6-08）；实测 `phase_rs_rust.apk` .so 的 extra 字段长 4041B（页对齐 Padding），四阶段 APK 仅 1/3B，证明两条链确用不同对齐策略。
3. **签名是否真 v1+v2+v3？** —— 实测交付 APK 验签一致；但 `rebuild_rust_apk.sh:97` 只要求"任一 scheme true"，而四阶段门禁 `phase_jni_prefix_check.py:95-116` 明查 v1/v2/v3 —— 正向主交付物验签弱于四阶段（D2-03）。`phase_jni_prefix_check.py:112` 证书指纹取不到即跳过（D2-02）。
4. **哈希基准是否一致？** —— 实算 `phase0 f47d204d` / `phase1 726264f1` / `phase2 e399b495` / `phase3 98f56e7f` / `phase_rs_rust 81808a84`，与 MANIFEST 全一致；但 `hash_baseline_consistency_check.py:66-77` 对 phase0/1/2 从不实算，phase3 校验受正则命中条件保护（D2-06），即"当前一致"不能推出"门禁能拦未来漂移"。
5. **资源注入口径？** —— Rust APK 含 970 份 spak_res + 28 WAV，`build_phases` 四阶段只注入 65 refs；两链资源集分叉（ROUND_24 D6-02/03 已记，本轮只标跨域重复）。新增发现：Rust so 资源全 `include_bytes!` 编入，APK 内 970 份属运行时死重（D4-01/D9-01），14 WAV 在 so+jq_sfx+spak_res 三处同源（D4-03/D6-05）。
6. **路径是否自洽？** —— 构建树 `/tmp/opencode/jq_apk/dec_rs`、so 基准 `/tmp/opencode/phase23_cnvcs_final.so`、linker `/tmp/opencode/android-ndk-r25b`、zipalign `/disk/containerd/.../snapshots/741` 均为易失绝对路径（D1-04/D6-01/D6-06/D6-07）；设备地址三套（146/152/183）并存（D6-02/D10-01/D10-02）。
7. **守卫是否齐全？** —— `patch_rust_app_guards.sh` 三处"文件不存在只 echo" + 固定 exit 0，`rebuild_rust_apk.sh:50-52` 的 PATCH_RC 查不到缺失（D2-01，本轮最高杠杆）；`fixed >= 10` 与注释 12 处不符（D2-05）。

## Top 优先修复（按 P 级 + 打包链影响）

1. **P1 — `patch_rust_app_guards.sh:24-25,53,71,128-131`**：三处文件缺失分支必须 `exit 1`（或置 FAILED 标志末尾非零退出），使 `rebuild_rust_apk.sh:50-52` 的 PATCH_RC 真正能拦；否则 surfaceDestroyed P0 守卫/predictive-back/s_native_ok 早退守卫静默缺失而 APK 照常出。
2. **P1 — `phase_jni_prefix_check.py:111-112`**：证书指纹未取到时不得 `return True`；改为显式 FAIL（或把 keystore 指纹作为硬编码基准，不依赖 keytool 解析）。
3. **P1 — `rebuild_rust_apk.sh:97`**：验签改为 `sign_apk.sh:32` 同款 v2 专查 + v1/v3 显式检查，勿用"任一 scheme true"判据。
4. 次优先：`hash_baseline_consistency_check.py:66-77` 覆盖 phase0/1/2 并去掉正则命中条件保护（D2-06）；`verify_asset_chain.py:34` / `rebuild_rs_apk.sh:21` / `rebuild_rust_apk.sh:106-108` 统一 source `device.env`（D6-02/D10-01/02）；`patch_rust_app_guards.sh:122` 改 `fixed == 12`（D2-05）。

## 方法论沉淀

- **静态实测优先**：对 5 个 dist APK 实算 md5、解析 ZIP local header 数据偏移/压缩方式/extra 长度、统计 WAV 与 spak_res 条目数，用结果反证"文档口径 vs 构建链口径"的分叉（D3-01/D6-05/D6-08），不靠印象判定。
- **门禁强度自检**：逐条对比"门禁声称检查什么"与"正则/条件实际能拦什么"，抓出 3 个 P1（守卫缺失静默、证书跳过、任一 scheme）和 2 个条件性假绿（D2-06/D6-04）。
- **去重纪律**：47 真 / 16 撤回 / 37 跨域重复，均按"有 file:line"才计数执行；ROUND_24 D6/D3/D4/D5/D10 已记项一律标跨域重复，不重复计真问题；16 条撤回均写明撤回理由。
- **工作树**：仅写入 `ROUND_58.md`，未改其它文件、未 `git add/commit`、未 `cargo build/test`、未连设备；另外 3 个未跟踪文件为其他会话产物，本轮未触碰。

---

候选总数=100，真问题=47/撤回=16/跨域重复=37/未开域=0。
