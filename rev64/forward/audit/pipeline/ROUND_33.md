# 对抗审计台账 ROUND 33

> 生成：2026-11-25 ｜ 任务书：`BRIEF_33.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc` ｜ 工作树：`?? rev64/forward/audit/pipeline/SUBAGENT_INSTRUCTIONS.md` / `?? rev64/forward/audit/pipeline/ROUND_ANGLES.md`（其余 clean）｜ 方法：静态逐行审计 + 只读实算（未连设备、未 cargo build/test）
> 本轮主视角：**打包与交付物（STORE/4B对齐/签名/哈希/资源注入/路径）**

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | 打包脚本元数据/临时文件/并发 | 3 | 2 | 5 |
| D2 工具链门禁 | 判据鉴别力/覆盖缺口/计数语义 | 3 | 2 | 5 |
| D3 文档一致性 | 打包口径/资源数量/签名/对齐 | 6 | 1 | 3 |
| D4 渲染 GL | STORE/对齐/出屏（只读分析） | 0 | 2 | 8 |
| D5 事件规则 | JNI 符号/签名/规则（只读分析） | 0 | 2 | 8 |
| D6 交付物包管理 | **主域**：STORE/4B/签名/哈希/资源注入/路径 | 10 | 0 | 0 |
| D7 翻译忠实度 | 正向规格 vs 实现（只读分析） | 0 | 3 | 7 |
| D8 git 卫生与规范 | 交付物可恢复性/钩子触发范围 | 3 | 1 | 6 |
| D9 正向业务对齐 | 包名口径/交付基准/版本 | 0 | 4 | 6 |
| D10 真机与设备侧 | 设备地址/属性/钩子（只读） | 1 | 3 | 6 |
| **合计** | | **26** | **20** | **54** |

分级：**P0 = 0** / **P1 = 0** / **P2 = 10** / **P3 = 16**。
未开域：**0**（10 域全部开；D4/D5/D7/D9 非主视角，可复现新问题少，如实记少并以撤回/往轮重复补足，不把误报硬标真问题）。

---

## D1 代码质量（3 真 / 2 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `rev64/tools/store_compressed.py:16-22` — 重打包新建 ZipInfo 只继承 `date_time`/`external_attr`，丢 `flag_bits`/`create_system`/`comment`，zip 元数据不完整 — `newinfo=zipfile.ZipInfo(...); newinfo.external_attr=...` | P3 | 真问题 |
| D1-02 | `rev64/tools/phase_jni_prefix_check.py:64-67` — 所有 so 共用固定临时文件 `/tmp/opencode/_jni_prefix.so`，两条门禁并行时互相覆盖 → JNI 前缀误判 — `t='/tmp/opencode/_jni_prefix.so'; open(t,'wb').write(so_bytes)` | P3 | 真问题 |
| D1-03 | `rev64/sign_apk.sh:21` — 验签日志固定 `/tmp/opencode/sign_verify.log`，并行打包互踩 → 把一个 APK 的验签结果当另一个的 — `apksigner verify --verbose $OUT > /tmp/opencode/sign_verify.log` | P3 | 真问题 |
| D1-04 | 怀疑 `store_compressed.py` 丢 external_attr 致解压权限错 — 撤回：`:21` 明确复制 `external_attr`，5 APK zipfile 实读均可解压 | — | 撤回误报 |
| D1-05 | 怀疑 `verify_asset_chain.py:51` 全局 `fail` 跨层累加污染 — 撤回：`main():226-235` 三分支互斥（`--apk-only`/`--dev-only`/`--build-only`），单次只走一层 | — | 撤回误报 |
| D1-06 | `src/jni.rs:604` board_snapshot 多次独立 `with_lock`，渲染可拿撕裂快照 — 归 D1 主域 | — | 跨域重复（↔ROUND_24 D1-01） |
| D1-07 | `src/log.rs:70,77` + `src/sfx.rs:69` 硬编码 `/data/user/0/com.qwsaeda.junqirs/...` — 归 D6 主域 | — | 跨域重复（↔ROUND_02-24 D6-03） |
| D1-08 | `src/ui.rs:191,285` `newgame_confirm`/`open_ingame_menu` 零调用死代码 — 归 D9 主域 | — | 跨域重复（↔ROUND_24 D9-01/02） |
| D1-09 | `src/jni.rs:222` record_move_fx 判据依赖 try_move 后置状态 — 归 D1 主域 | — | 跨域重复（↔ROUND_24 D1-07） |
| D1-10 | `src/lib.rs:29,32` rprobe/fuzztest 生产构建编入设备探针模块 — 归 D1 主域 | — | 跨域重复（↔ROUND_24 D1-08） |

## D2 工具链门禁（3 真 / 2 撤回 / 5 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D2-01 | `rev64/tools/build_phases.sh:95` vs `:185` — refs 清单计数语义不一致：注入用 `grep -c .`（含注释/空白行），校验用 `grep -vE "^\s*#|^\s*$"`（排除）→ refs 加注释即注入/校验失配 — `refs_n=$(grep -c . "$refs")` | P3 | 真问题 |
| D2-02 | `rev64/tools/verify_asset_chain.py:95-100` — `nbin`/`npng`/`in_spak` 只 `print(f"信息: ...")` 不 `check()`，资源条目数不符不 FAIL，缺失被"信息行"掩盖 — `print(f"  信息: {name} spak_res 共 {nbin} .bin ...")` | P2 | 真问题 |
| D2-03 | `rev64/tools/hash_baseline_consistency_check.py:66-67` — phase3 段仅当 `p3_apk` 与 `MANIFEST` 同时存在才比对；phase3.apk 被删则整段静默跳过，门禁自称覆盖 phase3 落空 — `if os.path.exists(p3_apk) and os.path.exists(MANIFEST):` | P3 | 真问题 |
| D2-04 | 怀疑哈希基准现行漂移 — 撤回：本机实跑 `hash_baseline_consistency_check.py` rc=0（实算 81808a84 = MANIFEST = INDEX + phase3 两处） | — | 撤回误报 |
| D2-05 | 怀疑 `sync_rust_hash_baseline.py` 正则失配静默假绿复发 — 撤回：`:45-52` `sub_required()` 用 `re.subn` 强制 ≥1 命中，失配抛 RuntimeError→rc=2（ROUND_11 修复仍生效） | — | 撤回误报 |
| D2-06 | `rev64/tools/rust_all.sh:59` 测试门禁"至少 1 条 ok"即过，不校验总数 — 归 D2 主域 | — | 跨域重复（↔ROUND_24 D2-02） |
| D2-07 | `rev64/tools/rust_all.sh:251` 60 局全和棋 `ok:*\|dark:*` 也 PASS — 归 D2/D5 主域 | — | 跨域重复（↔ROUND_24 D2-03） |
| D2-08 | `rev64/tools/game_dev_pipeline.sh:74` G1 用 `--quick`，G1 PASS≠全量测试过 — 归 D2 主域 | — | 跨域重复（↔ROUND_24 D2-06） |
| D2-09 | `rev64/tools/game_dev_pipeline.sh:152-155` G6 只验任务书生成成功，无台账也可绿 — 归 D2 主域 | — | 跨域重复（↔ROUND_24 D2-07） |
| D2-10 | `rev64/tools/e2e_touch_check.sh:27,55` 固定 `sleep 4`，违反 CODE_STYLE §11 轮询化 — 归 D2 主域 | — | 跨域重复（↔ROUND_24 D2-08） |

## D3 文档一致性（6 真 / 1 撤回 / 3 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D3-01 | `dist/MANIFEST.md:37` — "STORE 三件套: .so/.arsc/.png"口径落后实现：`store_compressed.py:9` 实存 6 类（`.so/.arsc/.png/.pak/.dex/.wav`），验收文档漏列 .dex/.wav/.pak — `STORE 三件套: .so/.arsc/.png 不压缩` | P3 | 真问题 |
| D3-02 | `rev64/tools/build_phases.sh:83-84` — 注释"render.c 引用的 44 个文件 / 965 全量 / 3 张覆盖"与实测分叉：refs=65（47 png+4 bin+14 wav）、dist/spak_res=971 — `render.c 引用的 44 个文件` | P3 | 真问题 |
| D3-03 | `rev64/tools/rebuild_rs_apk.sh:8,69,178-181` — 同一资源链并存"63 张 / 969 全量 / 965 全量 / 44 张"四口径，与实测 971/65 均不符 — `63 张（spak_render_refs.txt 清单）` / `全量 969 张` / `44 张` | P3 | 真问题 |
| D3-04 | `rev64/tools/verify_asset_chain.py:195` — 注释仍称"原版 32 位 15 个 ... src_rs 未实现 OnDestroy，缺 1 个"，与 AGENTS B09-001 已纠正的 14 符号口径矛盾；`nm -D` 实锤 C so 含 OnDestroy — `原版 32 位 15 个 ... src_rs 未实现 OnDestroy` | P3 | 真问题 |
| D3-05 | `rev64/forward/src_rs/zipalign_apk.py:9` vs `:34-35` — 模块铁律②称"DEFLATE 条目 cdata 从源按 header_offset 取（不 zlib.compress）"，实现却 `zlib.compressobj(9,...)` 重压 — `铁律② ... 不 zlib.compress` / `comp=zlib.compressobj(9,...)` | P3 | 真问题 |
| D3-06 | `rev64/tools/phase_jni_prefix_check.py:16` — 门禁文档只称"STORE 不压缩 + 4 字节对齐"，与 AGENTS 重打包三件套要求的 `zipalign -p 4`（页对齐）口径不一致 — `resources.arsc / classes.dex / .so 均 STORE 不压缩 + 4 字节对齐` | P3 | 真问题 |
| D3-07 | 怀疑 `MANIFEST.md:41` phase3 md5 再次漂移 — 撤回：实算 98f56e7f 与 `:12` 表值、`:41` 实证段一致（ROUND_14 修复生效） | — | 撤回误报 |
| D3-08 | `rev64/forward/docs_rs/INDEX_FORWARD.md:28` 规模 8092 行/135 测试滞后于实测 — 归 D3 主域 | — | 跨域重复（↔ROUND_24 D3-01） |
| D3-09 | `src/save.rs:4` 模块头"重建强制全 revealed=1" vs `:123` "删掉强制全翻开" — 归 D3 主域 | — | 跨域重复（↔ROUND_24 D3-04） |
| D3-10 | `src/log.rs:81,110` 注释"native 读后删除" vs 实现 best-effort — 归 D3 主域 | — | 跨域重复（↔ROUND_24 D3-06） |

## D4 渲染 GL（0 真 / 2 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D4-01 | 怀疑 5 个交付 APK 的 `.so` 被压缩致装机失败 — 撤回：python zipfile 实查 `bad_store=0`（.so/.arsc/.png/.wav/.dex 全 compress=0） | — | 撤回误报 |
| D4-02 | 怀疑 `resources.arsc` 未 4 字节对齐 — 撤回：5 APK 实算 `header_offset%4=[0]` | — | 撤回误报 |
| D4-03 | `src/wgpu_thread.rs:209` cached_size 首帧后不刷新 — 归 D4 主域 | — | 跨域重复（↔ROUND_24 D4-01） |
| D4-04 | `src/wgpu_thread.rs:121` attach_current_thread 无 detach — 归 D4 主域 | — | 跨域重复（↔ROUND_24 D4-02） |
| D4-05 | `src/render/gles.rs:21` button_hit 朴素归一化不走 ViewTransform — 归 D4 主域 | — | 跨域重复（↔ROUND_24 D4-03） |
| D4-06 | `src/asset.rs:700` 空格无选中框反馈 — 归 D4 主域 | — | 跨域重复（↔ROUND_24 D4-04） |
| D4-07 | `src/asset.rs:170` WINDOW_MS=320 与 jni.rs 注释 260ms 口径漂移 — 归 D4 主域 | — | 跨域重复（↔ROUND_24 D4-05） |
| D4-08 | `src/render/gpu.rs:375` `quads.is_empty()` 误判 CPU fallback — 归 D4 主域 | — | 跨域重复（↔ROUND_24 D4-06） |
| D4-09 | `src/wgpu_thread.rs:300` 帧末固定 `sleep(Duration::from_millis(400))` — 归 D4 主域 | — | 跨域重复（↔ROUND_24 D4-07） |
| D4-10 | `src/jni.rs:1644` 桌面 board_snapshot stub 返回 None，静态/运行口径分离 — 归 D6 主域 | — | 跨域重复（↔ROUND_01-04 D6-06） |

## D5 事件规则（0 真 / 2 撤回 / 8 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D5-01 | 怀疑 C so 缺 OnDestroy（`verify_asset_chain.py:195` 注释）— 撤回：`nm -D rev64/forward/src_rs/dist/libjunqi_rs.so` 实锤 14 符号含 OnDestroy；前缀为 qwsaeda 与脚本期望 cnvcs 不符另记 D6-02 | — | 撤回误报 |
| D5-02 | 怀疑交付 APK 签名 scheme 缺失 — 撤回：apksigner verify 实跑 v1/v2/v3=true、单一 signer | — | 撤回误报 |
| D5-03 | `src/jni.rs:255` inv_check `changed.len()>3` 上限 — 归 D5 主域 | — | 跨域重复（↔ROUND_24 D5-02） |
| D5-04 | `src/gametest.rs:75-106` 双 AI 60 局全和棋、分支零覆盖但门禁恒绿 — 归 D2/D5 主域 | — | 跨域重复（↔ROUND_24 D5-03） |
| D5-05 | `src/jni.rs:1479` `u.set_pending(Some(cell))` 连点覆盖写 — 归 D5 主域 | — | 跨域重复（↔ROUND_24 D5-04） |
| D5-06 | `src/jni.rs:190` ai_force_due 设 now，动画未播完即落子 — 归 D5 主域 | — | 跨域重复（↔ROUND_24 D5-05） |
| D5-07 | `src/jni.rs:937` `drain_pending_player_cell` 无 AI 落子时不兑现不清理 — 归 D5 主域 | — | 跨域重复（↔ROUND_24 D5-06） |
| D5-08 | `src/jni.rs:884` `take_selected()` 先消费选中态，失败则玩家须重选 — 归 D5 主域 | — | 跨域重复（↔ROUND_24 D5-07） |
| D5-09 | `src/rules.rs:266` 行营收口在 rail_path_straight 后冗余 — 归 D5 主域 | — | 跨域重复（↔ROUND_24 D5-08） |
| D5-10 | `rev64/forward/docs_rs/SPEC_BUSINESS.md:68` EV_DEAD 名级"子被吃/同归"与 state.rs 定义分叉 — 归 D7 主域 | — | 跨域重复（↔ROUND_24 D7-02） |

## D6 交付物包管理（10 真 / 0 撤回 / 0 跨域重复）—— 本轮主域

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D6-01 | `rev64/tools/verify_asset_chain.py:187` — ROOT 计算少一层 `forward/`：脚本在 `rev64/tools/` 下，`ROOT=dirname(dirname(__file__))=/disk/workspaces/jq/rev64`，`so=ROOT/src_rs/dist/libjunqi_rs.so` 实路径不存在 → 构建层**永远 FAIL**。实跑 `--build-only` 输出 `NDK so 未构建（/disk/workspaces/jq/rev64/src_rs/dist/libjunqi_rs.so）` — `so = os.path.join(ROOT, "src_rs", "dist", "libjunqi_rs.so")` | **P2** | 真问题（决定性实跑） |
| D6-02 | `rev64/tools/verify_asset_chain.py:193,206` — 该层按 `Java_com_cnvcs_App_` 计数/具名校验，但 C so 现导出 `Java_com_qwsaeda_App_`（`nm -D` 实锤 14 qwsaeda / 0 cnvcs）→ 即使 D6-01 路径修好，14 具名入口仍全缺、`njni=0` 恒 FAIL — `njni = len(re.findall(r"Java_com_cnvcs_App_", p.stdout))` | **P2** | 真问题（nm 实锤） |
| D6-03 | `rev64/tools/verify_asset_chain.py:73-93` — "APK assets 层"只遍历 phase2/phase3，**完全不检主正向交付物 `dist/phase_rs_rust.apk`**（970 条 spak_res 注入无任何资源门禁覆盖）— `for name in ("phase2.apk", "phase3.apk"):` | **P2** | 真问题 |
| D6-04 | `rev64/tools/verify_asset_chain.py:138` — 设备层日志硬编码"refs 清单全量在[58：44 PNG/位图+2 棋子 bin+14 WAV+2 原版 datax JPEG]"，实测 refs=65（47 png+4 bin+14 wav），口径失配且误导判读 — `arm64 判据=refs 清单全量在[58：...]` | P3 | 真问题 |
| D6-05 | `rev64/tools/phase_jni_prefix_check.py:70-93` — 自称"STORE + 4B 对齐"门禁仅算 `data_off % 4`，**从不验 `.so` 页对齐**；`zipalign -c -p 4` 实跑 phase0-3 全 rc=1（Rust APK rc=0），该缺陷被门禁放过（与 ROUND_34 D6-01 的 `build_phases.sh:130` 同根因、不同文件，本条记门禁侧） — `if data_off % 4: bad.append(...)` | **P2** | 真问题（zipalign 实跑） |
| D6-06 | `rev64/tools/rebuild_rust_apk.sh:96-99` — `mv -f "$ALIGNED" "$OUTAPK"` 在 `apksigner verify` **之前**；验签失败 :98 `exit 1` 时未验证产物已覆盖 `dist/phase_rs_rust.apk`，随后 G4 又把坏哈希同步进 MANIFEST/INDEX — `mv -f "$ALIGNED" "$OUTAPK"` → `if ! apksigner verify ...` | **P2** | 真问题 |
| D6-07 | `rev64/tools/build_phases.sh:132-142` — `cp signed.apk → dist/$out` 在 `verify_one` **之前**；:139-142 verify 失败虽阻断，但坏 APK 已发布到 dist（与 D6-06 同型、另一条打包链） — `cp $RA/${phase}_signed.apk $WS/dist/$out` | **P2** | 真问题 |
| D6-08 | `rev64/tools/rebuild_rust_apk.sh:38-44` — Rust 交付链只注入 so，**不再注入 spak_res**；当前 APK 的 970 条资源依赖 `/tmp/opencode/jq_apk/dec_rs` 残留树，全新 clone/清树后 rebuild 将产出无资源 APK（当前态 APK 正常，属潜伏风险） — `cp "$RSO" "$LIBDIR/libjunqi.so"; rm -f "$LIBDIR/libjunqi_rs.so"`（全文无 spak_res） | **P2** | 真问题（条件性，诚实边界） |
| D6-09 | `rev64/tools/rebuild_rs_apk.sh:75-77` — `cp -f $WS/rev64/dist/spak_res/* assets/spak_res/ 2>/dev/null || true` 静默吞拷贝失败，紧接 `NSPAK=$(ls...)` 只 log 不判，资源为 0 也继续重打包 — `cp -f ... || true` / `log "assets/spak_res 注入 $NSPAK 张"` | **P2** | 真问题 |
| D6-10 | `dist/phase_rs_rust.apk` vs `rev64/dist/spak_res/` — 实算 APK 内 spak_res=970、磁盘源=971，差 `difficulty_text_atlas.png`；注入链无"源清单↔APK条目"对账门禁，源增删静默漏入（是否故意排除未标注） — `disk-only=['assets/spak_res/difficulty_text_atlas.png']` | P3 | 真问题 |

## D7 翻译忠实度（0 真 / 3 撤回 / 7 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D7-01 | 怀疑 phase2/3 spak_res 注入不全 — 撤回：`build_phases.sh verify_one` 实跑 65/65=refs 清单，未缺 | — | 撤回误报 |
| D7-02 | 怀疑交付 APK 内残留 qwsaeda 前缀 — 撤回：`phase_jni_prefix_check.py` 实跑 5 APK qwsaeda=0、cnvcs 前缀全 ✓ | — | 撤回误报 |
| D7-03 | 怀疑 32 位翻译体 so 与 APK 内 so 不一致（误打包）— 撤回：`apk_so_hash_check.py` 实跑 d8c98fd9 dist=apk=BASELINE 全 MATCH | — | 撤回误报 |
| D7-04 | `rev64/forward/docs_rs/SPEC_HUMAN_PLAY.md:209` 复盘"重建强制全 revealed=1" vs `src/save.rs:123` 已删 — 归 D3/D7 主域 | — | 跨域重复（↔ROUND_24 D7-03） |
| D7-05 | `src/gametest.rs:11` `ai_step(_me)` 参数完全不用 — 归 D7 主域 | — | 跨域重复（↔ROUND_24 D7-04） |
| D7-06 | `rev64/forward/docs_rs/SPEC_HUMAN_PLAY.md:355-361` §13 追溯矩阵未列本轮新增测试名 — 归 D7 主域 | — | 跨域重复（↔ROUND_24 D7-01） |
| D7-07 | `src/jni.rs:1281` 软件信息硬编码"版本 1.6.8" — 归 D9 主域 | — | 跨域重复（↔ROUND_24 D9-03） |
| D7-08 | `src/ui.rs:183` difficulty_select 无条件 `st.cfg=[1,1,1,1,1]` 重置用户开关 — 归 D9 主域 | — | 跨域重复（↔ROUND_24 D9-04） |
| D7-09 | `src/rules.rs:411` can_select_for_touch 暗棋双语义并存 — 归 D9 主域 | — | 跨域重复（↔ROUND_24 D9-05） |
| D7-10 | `rev64/forward/docs_rs/SPEC_HUMAN_PLAY.md:271-276` §9.4 未同步 AI 催办/输入缓冲 — 归 D3 主域 | — | 跨域重复（↔ROUND_24 D3-03） |

## D8 git 卫生与规范（3 真 / 1 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D8-01 | `.gitignore:12-13` — `dist/` 整体忽略、仅 `!dist/MANIFEST.md` 入库；5 个交付 APK（含主交付 27MB）不可从 git 恢复，新 clone 跑哈希门禁必然 rc=2 直至本地重建 — `dist/` / `!dist/MANIFEST.md`（`git ls-files dist` 仅 MANIFEST.md） | P3 | 真问题 |
| D8-02 | `git status --short` — 审计纪律与视角文件 `SUBAGENT_INSTRUCTIONS.md`/`ROUND_ANGLES.md` 为 `??` 未跟踪，新 clone 的审计缺少统一纪律/视角表 — `?? rev64/forward/audit/pipeline/SUBAGENT_INSTRUCTIONS.md` | P3 | 真问题 |
| D8-03 | `rev64/tools/pre_commit_hash_guard.sh:7` — 仅当 staged 文件命中 `MANIFEST.md`/`INDEX_FORWARD.md`/`phase_rs_rust.apk` 才校验哈希；仅提交源码或 ROUND 台账时文档漂移不被拦 — `if echo "$STAGED" | grep -qE 'dist/MANIFEST.md\|INDEX_FORWARD.md\|...'` | P3 | 真问题 |
| D8-04 | 怀疑 keystore 缺失致所有打包链必失败 — 撤回：`junqi.keystore` 在位，5 APK apksigner verify 实锤签名有效（single signer，证书匹配） | — | 撤回误报 |
| D8-05 | `.git/hooks/pre-commit` 本地安装不入版本库 — 归 D2/D8 主域 | — | 跨域重复（↔ROUND_15 D2-N1 / ROUND_24 D8-02） |
| D8-06 | `rev64/tools/hash_baseline_consistency_check.py:66-80` 只核 Rust APK 三处 + phase3 两处 — 归 D6 主域 | — | 跨域重复（↔ROUND_24 D6-04） |
| D8-07 | `dist/MANIFEST.md:2` 生成日固定 2026-11-17 与内容版本脱节 — 归 D6 主域 | — | 跨域重复（↔ROUND_02-24 D6-08） |
| D8-08 | `rev64/forward/src_rs_rust/target/` 构建产物靠 `.gitignore:69` 排除 — 归 D6 主域 | — | 跨域重复（↔ROUND_01-24 D6-05） |
| D8-09 | `rev64/tools/device.env:10` vs `rev64/tools/real_device.sh:18` 包名双真值源 — 归 D6 主域 | — | 跨域重复（↔ROUND_02-24 D6-04） |
| D8-10 | `rev64/forward/audit/GATE_REPORT.md:2` 无 commit 标记，交付台账与代码版本不可对账 — 归 D6 主域 | — | 跨域重复（↔ROUND_08-24 D6-07） |

## D9 正向业务对齐（0 真 / 4 撤回 / 6 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D9-01 | 怀疑 phase3 去广告终态仍残留 baidu 类/ad jar — 撤回：`phase_jni_prefix_check.py` 实跑 phase3 baidu=0 AdView=0 jar=0 | — | 撤回误报 |
| D9-02 | 怀疑明棋走子 `can_move=0` 是触摸几何错 — 撤回：默认暗棋 `g_opt_mode=1` 为忠实 32 位行为（AGENTS 已固化），非交付缺陷 | — | 撤回误报 |
| D9-03 | 怀疑 Rust so 非 14 导出 — 撤回：`nm -D target/aarch64-linux-android/release/libjunqi_rs.so` 实锤 14 `Java_com_qwsaeda_App_*` | — | 撤回误报 |
| D9-04 | 怀疑四阶段 ABI/minSdk/targetSdk 错配 — 撤回：`phase_jni_prefix_check.py` 实跑 4 阶段 sdk/ABI 全 ✓ | — | 撤回误报 |
| D9-05 | `dist/MANIFEST.md:28-32` 包名口径注：4 阶段走 cnvcs 旧口径、正向树 qwsaeda，双口径长期并存 — 归 D6 主域 | — | 跨域重复（↔ROUND_21 P1-1） |
| D9-06 | `rev64/tools/rust_all.sh:163` so 对账基准取 `dist/phase_rs_rust.apk` 内 so 而非当前源码产物 — 归 D6 主域 | — | 跨域重复（↔ROUND_01-24 D6-02） |
| D9-07 | `dist/MANIFEST.md:17` "64 位 so"仍指 C 参考树 `rev64/forward/src_rs/dist/libjunqi_rs.so` — 归 D6 主域 | — | 跨域重复（↔ROUND_24 D6-01） |
| D9-08 | `rev64/forward/docs_rs/RS_DELIVERY_CHECKLIST.md:43,45,54,62` so `d2934742`/764K/20M 三处口径并存，与当前交付 `54c55747`/27MB 漂移 — 归 D3/D6 主域 | — | 跨域重复（↔ROUND_03 D6-07） |
| D9-09 | `rev64/tools/verify_asset_chain.py:120` `pidof com.cnvcs.junqirs` 与正向包 `com.qwsaeda` 口径分叉 — 归 D6 主域 | — | 跨域重复（↔ROUND_02+ D6-04 包名双份） |
| D9-10 | `rev64/tools/build_phases.sh:26-27` `SRC_RS_RAW`(qwsaeda) 与 `SRC_RS`(cnvcs) 双路径并存 — 归 D6 主域 | — | 跨域重复（↔ROUND_24 D6-03） |

## D10 真机与设备侧（1 真 / 3 撤回 / 6 跨域重复）—— 只读分析，未连设备

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D10-01 | `rev64/tools/verify_asset_chain.py:34` — 默认 `DEV="10.0.182.146:5555"`，而 `dist/MANIFEST.md:45` 已记设备 IP 漂移 146→152 → 脚本默认调用设备层永远 PENDING（`get-state!=device` 直接 return），除非每次显式 `--dev` — `DEV = "10.0.182.146:5555"` / `MANIFEST:45 146 → 152 IP 漂移` | **P2** | 真问题（只读对照） |
| D10-02 | 怀疑设备不可达被当 FAIL 假红 — 撤回：本轮未连设备，所有设备相关项按纪律记 PENDING，不下真机结论 | — | 撤回误报 |
| D10-03 | 怀疑 phase3 装机失败 — 撤回：`MANIFEST.md:41-43` 记录 152 装机 Success + 五判据 PASS（历史实锤，按 AGENTS 不外推当前态） | — | 撤回误报 |
| D10-04 | 怀疑 `jq.render_size` 与 `wm size` 漂移 — 撤回：`MANIFEST.md:26` 记录 `jq.render_size == wm size`，`verify_asset_chain.py:157-168` PID 新鲜判据防历史残留 | — | 撤回误报 |
| D10-05 | `rev64/tools/rust_all.sh:188,358` `rm -f /data/local/tmp/jq_hook_*` 不清 `jq.<name>_res` — 归 D10 主域 | — | 跨域重复（↔ROUND_24 D10-01） |
| D10-06 | `src/jni.rs:375-378` `jq.dumpseq_done` 在转储生成前先写 — 归 D10 主域 | — | 跨域重复（↔ROUND_24 D10-02） |
| D10-07 | `rev64/tools/e2e_touch_check.sh:25` 清 seq 钩子用 `setprop jq.mutualtest 0`，不清 `_done` — 归 D2 主域 | — | 跨域重复（↔ROUND_24 D2-04） |
| D10-08 | `rev64/tools/rust_all.sh:257` `wm size` 判据未与脚本其他坐标路径共用单一真值源 — 归 D10 主域 | — | 跨域重复（↔ROUND_24 D10-04） |
| D10-09 | `rev64/tools/rust_all.sh:173-176` `wait_prop` 固定 15×1s 无总超时 — 归 D10 主域 | — | 跨域重复（↔ROUND_24 D10-05） |
| D10-10 | `rev64/tools/rebuild_rust_apk.sh:106-108,122-124` 装机/对账硬编码 152，不 source device.env — 归 D6 主域 | — | 跨域重复（↔ROUND_05-24 D6-01） |

---

## 核验结论（主视角逐条回应）

1. **STORE / 4B 对齐是否真达成？** —— 部分达成，但有两类落差。正面：5 APK 的 `.so/.arsc/.png/.wav/.dex` 全 `compress_type=0`、`resources.arsc header_offset%4=0`（D4-01/02 撤回）。落差一：四阶段 `zipalign -f 4` 无 `-p`，`zipalign -c -p 4` 实跑 phase0-3 **rc=1** 而 Rust APK rc=0（ROUND_34 D6-01 已记，本轮 D6-05 记门禁侧未覆盖）。落差二：文档 STORE 口径只列三件套，实现实存六类（D3-01）。
2. **签名/哈希基准是否可信？** —— 现行值可信（实跑 hash gate rc=0；apksigner v1/v2/v3=true、单签、证书匹配），但**发布时序有缺口**：`rebuild_rust_apk.sh:96` 与 `build_phases.sh:132` 都在验签/校验前先把产物写进 `dist/`，失败即"坏包已发布 + 坏哈希被自动同步"（D6-06/07）。
3. **资源注入是否闭合？** —— 不闭合。`verify_asset_chain.py` 构建层路径少一层 `forward/`（D6-01 决定性实跑 FAIL）、前缀期望 cnvcs 而 so 为 qwsaeda（D6-02）、APK 层漏检主交付 APK（D6-03）；Rust 打包链不再注入 spak_res（D6-08）；C 链 `cp || true` 静默吞失败（D6-09）；APK 与源差 1 文件（D6-10）。
4. **路径/口径是否单一真值源？** —— 否。资源数量存在 44/58/63/65/69/965/969/970/971 多口径（D3-02/03、D6-04/10）；设备默认 IP 仍 146 而 MANIFEST 已记 152（D10-01）。
5. **与往轮/并行轮去重结果** —— `build_phases.sh:130` 页对齐缺口已由 ROUND_34 D6-01 记录，本轮只记门禁侧新文件并标跨域；ROUND_24 D6-01/02/03/04、ROUND_05-24 D6-01/02/03 等跨轮持续项均标"跨域重复"，不计新增真问题。全部 26 条真问题均为本轮首次记录、带可复现 `文件:行` + 实跑证据。

## Top 优先修复（非 P0，按影响面）

1. **P2 — `verify_asset_chain.py:187,193,206`（D6-01/02）**：构建层路径改为 `ROOT/forward/src_rs/dist/libjunqi_rs.so`，JNI 期望前缀按被测 so 实际来源（C so=qwsaeda / 四阶段 so=cnvcs）分流，别用单一 cnvcs 硬编码；修后 `--build-only` 须从 FAIL 转 PASS。
2. **P2 — `rebuild_rust_apk.sh:96` + `build_phases.sh:132`（D6-06/07）**：验签/verify 通过后再发布到 `dist/`（先写临时名、通过才原子 rename），杜绝"失败即坏包覆盖 + 哈希同步坏值"。
3. **P2 — `phase_jni_prefix_check.py:70-93`（D6-05）**：对 `.so` 增加页对齐校验（`zipalign -c -p 4` 等价判据），并把 `build_phases.sh:130` 的 `-f 4` 改为 `-f -p 4`，与 Rust 链对齐。
4. **P2 — `verify_asset_chain.py:73-93,34`（D6-03/D10-01）**：APK 层纳入 `dist/phase_rs_rust.apk`；默认 DEV 改 10.0.182.152:5555（或统一 source `device.env`）。
5. **P2 — `rebuild_rust_apk.sh:38-44`（D6-08）**：Rust 打包链显式注入 refs 清单资源（复用 `build_phases.sh inject_spak_res` 或单一真源脚本），加"APK 资源条目数 == refs 数"门禁，防清树后产出空资源包。

## 方法论沉淀

- **实跑优先于声明**：D6 主域 10 条中 7 条用只读实跑坐实（`hash_baseline_consistency_check.py` rc=0、`phase_jni_prefix_check.py` PASS、`apk_so_hash_check.py` MATCH、`zipalign -c -p 4` rc=1/0、`zipfile bad_store=0`、refs=65、`nm -D` 14 符号），避免把"脚本自称 PASS"当证据。
- **失败路径审计**：不满足于"正常流程全绿"，专门检查验签/校验失败分支与发布顺序（D6-06/07）——正常态无法暴露的缺陷。
- **路径基准核对**：延续 ROUND_14 "覆盖位置"方法，对象从文档行号换到 Python `ROOT=dirname(dirname(__file__))` 的物理层级，抓出构建层少一层 `forward/` 的恒 FAIL（D6-01）。
- **纪律**：26 真 / 20 撤回 / 54 跨域重复，均按"有 file:line 才计数"执行；P0=0（静态审计无精确实测崩溃/数据丢失）；10 域全开，非主视角域如实记少并以撤回/往轮重复补足，未把误报硬标真问题。工作树未改生产代码，未提交，未连设备，未跑 cargo build/test。

---

候选总数=100，真问题=26/撤回=20/跨域重复=54/未开域=0。
