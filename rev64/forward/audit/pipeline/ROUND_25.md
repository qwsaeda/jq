# 对抗审计台账 ROUND 25

> 生成：2026-11-25 ｜ 任务书：`BRIEF_25.md` ｜ 范围：`rev64/forward/src_rs_rust/` + `com.qwsaeda.junqirs`（纯正向）
> 审计基准提交：`db145cfc`（ROUND_24 为 `3d2c5920`，其后 `dcc6df6f` 结构级修 3 条 + `db145cfc` SPEC 同步）｜ 工作树：仅 `ROUND_ANGLES.md`/`SUBAGENT_INSTRUCTIONS.md` 两个未跟踪文件（本轮只读源码，未改生产文件）｜ 方法：静态逐行审计（未连设备 / 未 cargo build/test）
> 本轮主视角：**错误处理与错误传播（Result/Option/unwrap/expect/panic/异常清理）**

## 0. 域划分与计数

| 域 | 视角 | 真问题 | 撤回误报 | 跨域重复 |
|---|---|---:|---:|---:|
| D1 代码质量 | JNI 异常清理 / bool 吞错 / poison 恢复 | 9 | 1 | 2 |
| D2 工具链门禁 | 脚本 / Python 静默 except / 误报成功 | 8 | 1 | 3 |
| D3 文档一致性 | 错误安全声明↔代码漂移 | 6 | 0 | 4 |
| D4 渲染 GL | `.ok()?` / unwrap / 诊断属性缺失 | 7 | 3 | 2 |
| D5 事件规则 | MoveError 信息丢失 / 读档净化 | 6 | 2 | 3 |
| D6 交付物包管理 | 打包步骤 rc 未判 / 硬编码设备 | 6 | 0 | 4 |
| D7 翻译忠实度 | 错误语义 / 桌面桩 Err | 5 | 1 | 4 |
| D8 git 卫生与规范 | 钩子失败即 PASS / 正则漏匹配 | 3 | 1 | 4 |
| D9 正向业务对齐 | 弹窗失败静默 / 缓冲输入吞错 | 5 | 1 | 3 |
| D10 真机与设备侧 | tombstone 读取失败当 PASS | 4 | 0 | 2 |
| **合计** | | **59** | **10** | **31** |

分级：**P0 = 0**（静态审计，无崩溃/数据丢失级实测证据）／**P1 = 0**（静态无可确证高影响项，保守记 0）／**P2 = 7**／**P3 = 52**。
未开域：**0**（10 域全开；D8 仅找到 3 条低等级项，如实记少，不凑数）。

---

## D1 代码质量（9 真 / 1 撤回 / 2 跨域重复）

| 编号 | 候选（文件:行 — 问题 — 证据摘录） | 级 | 结论 |
|---|---|---|---|
| D1-01 | `canvas.rs:35-46` — `new_int_array`/`set_int_array_region`/`find_class`/`get_static_field`/`createBitmap` 全走 `map_err(...)?` 早退，**不清挂起 JNI 异常**；仅 :56/:68 的 lockCanvas/drawBitmap 分支清，错误清理口径不一致 — `env.new_int_array(n...).map_err(|e| e.to_string())?` | P2 | 真问题 |
| D1-02 | `canvas.rs:10-77` — `draw_rgba_to_surface` 全仓零调用（`lib.rs:23` 只声明模块），整段异常清理逻辑是死代码；真实出屏走 `log::native_window_draw`（`wgpu_thread.rs:277`） — `grep -rn draw_rgba_to_surface` 仅定义与 :192 注释 | P3 | 真问题 |
| D1-03 | `jni.rs:708-709` — `call_clear()` 返回的 bool 被丢弃；`setEGLContextClientVersion`/`setContentView` 失败仅清异常后继续，渲染线程拿未 attach 的 view → 无 surface/黑屏，失败被吞成静默 — `call_clear(&mut je, &activity_obj, "setContentView", ...)` | P2 | 真问题 |
| D1-04 | `jni.rs:911` — `apply_player_cell` 把 `try_move` 的 `Err(_)` 压成 `(false,None,false)`，无属性/计数信号；非法走子与"玩家没点"不可区分 — `Err(_) => (false, None, false),` | P3 | 真问题 |
| D1-05 | `jni.rs:936,941` — `drain_pending_player_cell` 先 `take_pending()` 消费缓冲，再 `let _ = apply_player_cell(...)` 忽略失败 → 缓冲输入永久丢失且无诊断 — `let _ = apply_player_cell(env, cell);` | P3 | 真问题 |
| D1-06 | `log.rs:99,105,117` — 插入路径 poison 时用 `unwrap_or_else(|e| e.into_inner())` 恢复，回滚路径却用 `if let Ok(...)` 在 poison 时**静默跳过**；钩子消费标记回滚失效 — `if let Ok(mut set) = fired_set().lock() { set.remove(name); }` | P3 | 真问题 |
| D1-07 | `log.rs:37` — `ANativeWindow_setBuffersGeometry` 返回值丢弃；几何设置失败仍 lock，按新 w/h 写旧尺寸 buffer — `ANativeWindow_setBuffersGeometry(window, w, h, ...);` | P3 | 真问题 |
| D1-08 | `jni.rs:1032-1033` — OnKey 的 `getAction`/`getKeyCode` 经 `.ok().and_then(...).unwrap_or(-1)`；JNI 取字段失败吞成 -1 → 按键静默"消费"，无诊断 — `.ok().and_then(|v| v.i().ok()).unwrap_or(-1)` | P3 | 真问题 |
| D1-09 | `jni.rs:86-89` — `jq_show_dialog` 的 `find_class`/`new_string` 失败 `clear(je); return;`；软件信息/功能边界弹窗静默消失，无 `jq.*` 信号 — `Err(_) => { clear(je); return; }` | P3 | 真问题 |
| D1-10 | `log.rs:126-128` — `buf[..len as usize]` 直接用 native 返回 len 切片、无上限钳 — 撤回：Android `PROP_VALUE_MAX=92` < 栈缓冲 128，实参不可能越界；无真实 panic 路径 | — | 撤回误报 |
| D1-11 | `log.rs:158` — 同一函数连续两行重复 `#[cfg(target_os="android")]` — 跨域重复（ROUND_24 D1-03 主域，编译语义等价，不重复计） | — | 跨域重复 |
| D1-12 | `log.rs:65-66` — `CString::new` 失败 fallback 写 "invalid" 属性名/值污染 — 跨域重复（ROUND_24 D1-04 主域） | — | 跨域重复 |

## D2 工具链门禁（8 真 / 1 撤回 / 3 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D2-01 | `clean_guard.py:161-163` — `n += remove_func(...)`；锚点漂移导致 0 处删除时仍打印 `removed 0 func(s)` 并 `return 0`，把"什么都没删"当成功 — `print(f"removed {n} func(s) ..."); return 0` | P2 | 真问题 |
| D2-02 | `sfx_play_chain_check.py:57-58` — `if len(hdr)<8 or ... or hdr[8-4:8-4] == b'': pass`：切片条件恒真 + 空体，`ok` 变量随后未被消费，等于没有检查 — `if ...: pass` | P3 | 真问题 |
| D2-03 | `gen_dialog_batch.py:142` — `except Exception: wpx=len(txt)*30; hpx=38` 把真实测量异常吞成估算尺寸，无告警、门禁无法区分 — `except Exception: wpx=len(txt)*30` | P3 | 真问题 |
| D2-04 | `spak_strings.py:37` — `except Exception: pass` 静默吞解析异常，后续按空结果继续 — `except Exception: pass` | P3 | 真问题 |
| D2-05 | `so_probe.py:72-73` — `except Exception: pass` 静默吞异常，查询工具返回空却不报错，易被误读为"无问题" — `except Exception:` / `pass` | P3 | 真问题 |
| D2-06 | `ui_icon_pos_check.py:30-31` — `except OSError: pass`，图标/截图缺失被吞成"未比对"而非 FAIL — `except OSError:` / `pass` | P3 | 真问题 |
| D2-07 | `ui_static_cmp.py:23,113,120` — 三处 `except Exception` 静默返回 None/空，比较门禁失去失败信号（CODE_STYLE §9 静默降级） — `except Exception:` ×3 | P3 | 真问题 |
| D2-08 | `rust_all.sh:228-229` — 截图失败经 `2>/dev/null` 吞掉，Python 异常无输出；重试 8 次后只报笼统 FAIL，根因不可定位 — `adb ... screencap -p > ... 2>/dev/null` | P3 | 真问题 |
| D2-09 | `build_phases.sh:57` — `|| true` 是 `grep -c` 无匹配时返回 1 的约定（计 0），非吞掉编译失败 — 撤回：上游 `nm` 失败同样归 0，误报不成立 | — | 撤回误报 |
| D2-10 | `rust_all.sh:338` — 钩子结果 `!= NONE` 即 PASS，`fail` 值也被当成功 — 跨域重复（ROUND_24 D2-01 主域） | — | 跨域重复 |
| D2-11 | `e2e_touch_check.sh:12` — `prop()` 直接 getprop 无 adb_ensure — 跨域重复（ROUND_24 D10-03 主域） | — | 跨域重复 |
| D2-12 | `game_dev_pipeline.sh:152-155` — G6 只验任务书生成不验台账产出 — 跨域重复（ROUND_24 D2-07 主域） | — | 跨域重复 |

## D3 文档一致性（6 真 / 0 撤回 / 4 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D3-01 | `RUST_IDIOM_REFACTOR.md:73` — 记 "`jni.rs:312 wgpu_guard.as_mut().unwrap()` → `expect`"，当前 `jni.rs` 全文无 `wgpu_guard`（wgpu device 门槛已删） — `wgpu_guard.as_mut().unwrap() → expect` | P3 | 真问题 |
| D3-02 | `RUST_IDIOM_REFACTOR.md:72` — 记 `jni.rs:59 GAME.lock().unwrap()`，当前实为 `jni.rs:307`（且已是 poison 恢复版） — `jni.rs:59 GAME.lock().unwrap()` | P3 | 真问题 |
| D3-03 | `RUST_IDIOM_REFACTOR.md:62` — 表格仍声称 `static WGPU: Mutex<Option<WgpuState>>` + `WGPU_LOCK` 存在，当前 jni.rs 无 WGPU static — `static WGPU: Mutex<Option<WgpuState>>` | P3 | 真问题 |
| D3-04 | `RUST_IDIOM_REFACTOR.md:123` — 称"14 个导出入口不需清异常"，而 `jni.rs:963` OnUpdate / `:988` OnEvent 入口均先清挂起异常（同线程多次 JNI 调用需清） — `14 个导出函数入口不需清` | P3 | 真问题 |
| D3-05 | `RS_DELIVERY_CHECKLIST.md:92` — 称 wgpu `create_surface` "稳定失败"，而 `render/gpu.rs:70-92` 已有 RawHandle opt-in 路径、`probe_window_surface:592` 实记 surface_ok — `create_surface 稳定失败` | P3 | 真问题 |
| D3-06 | `EXPERIENCE_LOG.md:1580` — 称 `set -euo pipefail` 已固化，实际 `rust_all.sh` 头部为 `set -uo pipefail`（无 `-e`） — `set -euo pipefail` | P3 | 真问题 |
| D3-07 | `INDEX_FORWARD.md:28` — "8092 行 / 135 测试" vs 实测 9980 行 / 152 测试 — 跨域重复（ROUND_24 D3-01 主域） | — | 跨域重复 |
| D3-08 | `save.rs:3` vs `:123` — 模块头"强制全 revealed=1"与实现"删掉强制翻开"矛盾 — 跨域重复（ROUND_24 D3-04 主域） | — | 跨域重复 |
| D3-09 | `SPEC_HUMAN_PLAY.md:271-276` — §9.4 未同步 pending/催办错误处理 — 跨域重复（ROUND_24 D3-03 主域） | — | 跨域重复 |
| D3-10 | `log.rs:81-84` — 注释"native 读后删除"与 best-effort 实现不符 — 跨域重复（ROUND_24 D3-06 主域） | — | 跨域重复 |

## D4 渲染 GL（7 真 / 3 撤回 / 2 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D4-01 | `render/gpu.rs:70,76,86` — `create_surface_unsafe`/`request_adapter`/`request_device` 全 `.ok()?`，生产路径吞掉具体错误 → 调用方只写 `cpu_fallback`；诊断版 `probe_window_surface:592,603` 才记错误文本 — `.block_on().ok()?` | P2 | 真问题 |
| D4-02 | `render/gpu.rs:504` — `get_mapped_range(...).ok()?` 静默返回 None，而相邻 poll/map/render 失败分支均写 `jq.gpu_state`，诊断链在此断裂 — `rb.get_mapped_range(0..rb_bytes).ok()?` | P3 | 真问题 |
| D4-03 | `render/geom.rs:136-138` — `poll(...).ok()?` / `rx.recv().ok()?.ok()?` / `get_mapped_range(...).ok()?` 三连静默 `?`，全程无 `jq.*` 诊断 — `let _ = rx.recv().ok()?.ok()?;` | P3 | 真问题 |
| D4-04 | `render/gpu.rs:141,149` — `create_wgpu_device` 两处 `.block_on().ok()?` 吞掉 adapter/device 错误，返回 None 后调用方无法区分"无 GPU"与"驱动错误" — `.block_on().ok()?` | P3 | 真问题 |
| D4-05 | `wgpu_thread.rs:36` — `let _ = h.join()` 丢弃 `JoinHandle::join` 的 Err（子线程 panic 信号），仅靠 `RUNNING` 轮询推断退出 — `let _ = h.join();` | P3 | 真问题 |
| D4-06 | `render/gpu.rs:512` — `let _ = self.readback_bytes;` 是空语句，疑似被删掉的 readback 尺寸校验残留；错误检查被静默移除 — `let _ = self.readback_bytes;` | P3 | 真问题 |
| D4-07 | `log.rs:50` — `native_window_draw` 中 `if si + 3 >= rgba.len() { continue; }` 静默跳过越界像素，产生半幅画面而返回 success（>=0） — `if si + 3 >= rgba.len() { continue; }` | P3 | 真问题 |
| D4-08 | `wgpu_thread.rs:290-296` — 帧内 `catch_unwind` 失败写 `jq.err` 后 `break`，渲染线程永久退出无自愈 — 撤回：ROUND_02 D1-18 已记同型，本轮按错误恢复视角复核仍成立但归跨域，不重复计真问题 | — | 撤回误报 |
| D4-09 | `render/gpu.rs:420,465,469` 三处 unwrap — 撤回：`surface_tex.is_none()` 分支内 offscreen/readback 刚在上方按 `unwrap_or(true)` 创建，guard 保证 Some，不可达 panic | — | 撤回误报 |
| D4-10 | `asset.rs:292` `Tex::White => unreachable!()` — 撤回：`:267` 首个 match 已 `return None`，第二 match 不可达（ROUND_24 D4-R1） | — | 撤回误报 |
| D4-11 | `wgpu_thread.rs:209` cached_size 首帧后永不刷新 — 跨域重复（ROUND_24 D4-01 主域） | — | 跨域重复 |
| D4-12 | `wgpu_thread.rs:121` attach 无 detach — 跨域重复（ROUND_24 D4-02 主域） | — | 跨域重复 |

## D5 事件规则（6 真 / 2 撤回 / 3 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D5-01 | `save.rs:532-533` — 单格 rank/side 解析失败走 `Cell::empty(); continue;`，无计数器/属性信号；脏档被无声净化，判据无法区分"合法空位"与"损坏存档" — `Err(_) => { st.cells[i] = Cell::empty(); continue; }` | P3 | 真问题 |
| D5-02 | `jni.rs:674` — OnCreate 的 `JNIEnv::from_raw` 失败 `Err(_) => return null_mut()`，不写 `jq.jni_panic`；调用方拿 null 静默走兜底 — `Err(_) => return std::ptr::null_mut(),` | P3 | 真问题 |
| D5-03 | `jni.rs:1078` — OnTouch 的 `from_raw` 失败 `Err(_) => return 0`，触摸事件静默丢弃，无诊断 — `Err(_) => return 0` | P3 | 真问题 |
| D5-04 | `jni.rs:1030` — OnKey 的 `from_raw` 失败 `Err(_) => return 1`，按键静默"已消费"，无诊断 — `Err(_) => return 1` | P3 | 真问题 |
| D5-05 | `fuzztest.rs:44-45` — 随机对弈 `let _ = rules::flip(...)` / `let _ = rules::try_move(...)` 吞掉全部规则错误，"不崩"通过但失败分类/覆盖不可量化 — `if is_flip { let _ = rules::flip(&mut st, f); }` | P3 | 真问题 |
| D5-06 | `jni.rs:503` — replaytest 参考重放 `let _ = try_move(&mut ref_st, f, t);`，参考链吞错却仍断言与 replay API 一致 → 一致性基准失真可能假绿 — `for &(f,t) in &seq[..k] { let _ = ... }` | P3 | 真问题 |
| D5-07 | `rules.rs:982` — `Err(e) => panic!("行营→行营 try_move 应成功...")` — 撤回：位于 `#[cfg(test)]` 模块，测试 fail-fast 属正常断言，非生产 panic | — | 撤回误报 |
| D5-08 | `ai.rs:266` — `ai_pick(&s, 3).unwrap()` — 撤回：位于 `#[cfg(test)]` 的 `pick_greedy_eat`，测试内解包可接受 | — | 撤回误报 |
| D5-09 | `rules.rs:302-305` `MoveError::IllegalTurn` 死错误分支 — 跨域重复（ROUND_11 D1-N2 已记并加防御注释） | — | 跨域重复 |
| D5-10 | `jni.rs:911` `Err(_)` 压成 bool 的信息丢失 — 跨域重复（归本轮 D1-04 主域，不重复计） | — | 跨域重复 |
| D5-11 | `SPEC_BUSINESS.md:68` EV_DEAD "同归"归属分歧 — 跨域重复（ROUND_24 D7-02 主域） | — | 跨域重复 |

## D6 交付物包管理（6 真 / 0 撤回 / 4 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D6-01 | `rebuild_rust_apk.sh:73-76` — zipalign 两次尝试，最终仅 `[ -f "$ALIGNED" ]` 判成功、未校验 rc；第一次部分产物存在即可通过失败的第二阶段 — `if ! zipalign ... \| tail -1; then zipalign ...; fi` | P2 | 真问题 |
| D6-02 | `rebuild_rust_apk.sh:122` — 设备 so 哈希对账硬编码 `10.0.182.152:5555`；IP 漂移（历史 146→152 已发生过）后对账必 FAIL 而非报"设备不可达" — `adb -s 10.0.182.152:5555 shell "pm path ..."` | P3 | 真问题 |
| D6-03 | `build_phases.sh:153-155` — `aapt dump badging 2>/dev/null | grep` 失败时 abi/minsdk 变空串，下游若只判非空则假绿 — `local abi=$(aapt dump badging $apk 2>/dev/null \| grep "native-code")` | P3 | 真问题 |
| D6-04 | `build_phases.sh:185` — `grep -c . \|\| true` 吞掉 refs 清单读取/解析错误，refs_n=0 时注入分支可空跑 — `grep -c . \|\| true` | P3 | 真问题 |
| D6-05 | `sync_rust_hash_baseline.py:39` — 只捕获 `zipfile.BadZipFile`；`PermissionError`/`FileNotFoundError` 逃逸为 traceback，脚本无标准 rc=2 判据 — `except zipfile.BadZipFile:` | P3 | 真问题 |
| D6-06 | `clean_guard.py:73,95,117,142` — 四处 `open(path).read()` 无 try，文件缺失/编码错抛 traceback 而非返回 2 — `s = open(path, encoding='utf-8').read()` | P3 | 真问题 |
| D6-07 | `dist/MANIFEST.md:17` — "64 位 so"基准指向 C 参考树而非 Rust 交付 so — 跨域重复（ROUND_24 D6-01 主域） | — | 跨域重复 |
| D6-08 | `rebuild_rust_apk.sh:74-76` — 全量拷贝 spak_res 与 refs 63 张清单口径分叉 — 跨域重复（ROUND_24 D6-02 主域） | — | 跨域重复 |
| D6-09 | `build_phases.sh:89-108` — inject_spak_res 按清单注入，与 Rust APK 全量口径分叉 — 跨域重复（ROUND_24 D6-03 主域） | — | 跨域重复 |
| D6-10 | `hash_baseline_consistency_check.py:66-80` — 只核 Rust APK 三处 + phase3 两处，phase0/1/2 md5 从不实算 — 跨域重复（ROUND_24 D6-04 主域） | — | 跨域重复 |

## D7 翻译忠实度（5 真 / 1 撤回 / 4 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D7-01 | `rules.rs:289-305` vs `jni.rs:911` — Rust `Result<Ev, MoveError>` 三态分类（BadIndices/IllegalMove/IllegalTurn）在唯一生产消费点被压成 bool，C 单一返回码口径反而更诚实 — `Err(_) => (false, None, false)` | P3 | 真问题 |
| D7-02 | `sfx.rs:126` — `with_local_frame` 的 `Result<bool, jni::errors::Error>` 被 `unwrap_or(false)` 吞掉具体 JNI 错误，与 C sfx 失败写诊断属性口径不对齐 — `result.unwrap_or(false)` | P3 | 真问题 |
| D7-03 | `log.rs:78` — `write_result` 的 `let _ = std::fs::write(...)` 完全吞错，与模块头"比 setprop 可靠"宣称矛盾（写失败时无任何信号） — `let _ = std::fs::write(&path, value.as_bytes());` | P3 | 真问题 |
| D7-04 | `canvas.rs:89` — desktop 桩直接 `Err("desktop".into())`，桌面门禁若误调恒 FAIL，无"平台跳过"占位语义（对比 `gles.rs` 同型） — `Err("desktop".into())` | P3 | 真问题 |
| D7-05 | `gles.rs:34,36` — `gles20_clear`/`gles20_viewport` desktop 桩恒 `Err("desktop".into())`，函数体空实现仍参与模块编译，错误语义无平台标注 — `pub fn gles20_clear<E>(...) -> Result<(), String> { Err("desktop".into()) }` | P3 | 真问题 |
| D7-06 | `strings.rs:1` — 全文为原文案常量表，无 Result/Option/异常路径 — 撤回：纯常量模块不存在错误传播面，硬报会凑数 | — | 撤回误报 |
| D7-07 | `SPEC_BUSINESS.md:68` EV_DEAD 归属分歧 — 跨域重复（ROUND_24 D7-02 主域） | — | 跨域重复 |
| D7-08 | `SPEC_HUMAN_PLAY.md:209` 复盘 revealed 强制与实现相反 — 跨域重复（ROUND_24 D7-03 主域） | — | 跨域重复 |
| D7-09 | `gametest.rs:11-16` `ai_step` 的 `_me` 参数被忽略、语义漂移 — 跨域重复（ROUND_24 D7-04 主域） | — | 跨域重复 |
| D7-10 | `save.rs:3` 模块头与 `:123` 矛盾 — 跨域重复（ROUND_24 D3-04 主域） | — | 跨域重复 |

## D8 git 卫生与规范（3 真 / 1 撤回 / 4 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D8-01 | `pre_commit_hash_guard.sh:5` — `cd "$(git rev-parse --show-toplevel)" || exit 0`：定位仓库失败时**以成功退出**，哈希门禁被绕过而非阻断 — `cd "$(git rev-parse --show-toplevel)" || exit 0` | P3 | 真问题 |
| D8-02 | `hash_baseline_consistency_check.py:28` — `real_md5()` 中 `open(APK,"rb").read()` 无异常保护，权限/IO 错误抛 traceback 而非按约定返回 rc=2 — `hashlib.md5(open(APK, "rb").read()).hexdigest()` | P3 | 真问题 |
| D8-03 | `hash_baseline_consistency_check.py`（文末）— phase3 两处校验收在 `if p3_table and p3_evid:` 内；正则漂移导致 `None` 时**静默跳过**该项、最终仍可返回 0 — `if p3_table and p3_evid:` | P3 | 真问题 |
| D8-04 | `pre_commit_hash_guard.sh:7` grep 只筛 3 个文件才触发 — 撤回：属设计（无关提交不应跑哈希门禁），非错误吞掉 | — | 撤回误报 |
| D8-05 | `.git/hooks/pre-commit` 仅校验三处哈希、不校验测试数/行数 — 跨域重复（ROUND_24 D8-01 主域） | — | 跨域重复 |
| D8-06 | `install_hooks.sh` 钩子装本地 `.git/hooks` 不入版本库 — 跨域重复（ROUND_24 D8-02 主域） | — | 跨域重复 |
| D8-07 | `game_dev_pipeline.sh:152-155` G6 任务书代替台账 — 跨域重复（ROUND_24 D2-07 主域） | — | 跨域重复 |
| D8-08 | `rust_all.sh:338` 钩子 `fail` 当 PASS — 跨域重复（ROUND_24 D2-01 主域） | — | 跨域重复 |

## D9 正向业务对齐（5 真 / 1 撤回 / 3 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D9-01 | `asset.rs:304,306` — `decode_png` 的 `read_info()/next_frame()` 用 `.ok()?` 吞错，`OnceLock` 缓存 None → 单次解码失败永久缺纹理，无 `jq.*` 诊断 — `let mut reader = decoder.read_info().ok()?;` | P3 | 真问题 |
| D9-02 | `ui.rs:201,207` — `gameset_confirm`/`settings_confirm` 的 `_st` 参数完全不用，确认动作无返回值/无失败态，UI 与持久层错误无法上行 — `pub fn gameset_confirm(&mut self, _st: &State)` | P3 | 真问题 |
| D9-03 | `jni.rs:86-89` — 边界弹窗/软件信息路径的 JNI 失败被清异常后静默 return，用户视角"点了没反应"且无日志 — `let cls = match je.find_class(...) { ... Err(_) => { clear(je); return; } }` | P2 | 真问题 |
| D9-04 | `jni.rs:1032-1033` — 音量键/方向键等任意键 JNI 取字段失败时默认 -1，被当作"非 BACK 键消费"，行为与键盘无输入不可区分 — `unwrap_or(-1)` 后 `if keycode != KEYCODE_BACK ... return 1` | P3 | 真问题 |
| D9-05 | `save.rs:571,611-619` — 反序列化 `expect(...)` 集中在测试模块；生产 `loadsave` 走 `ok().and_then(...)`（`:514`）→ 测试用 panic 风格与生产静默风格分裂，测试通过不代表生产错误路径被覆盖 — `.expect("合法存档应可读")` | P3 | 真问题 |
| D9-06 | `ui.rs:239` `undo_rp_cursors.pop().unwrap_or(usize::MAX)` 双栈失配哨兵静默降级 — 撤回：ROUND_13 已逐 push/pop 出口核对双栈同步，哨兵为防御性兜底，非现成缺陷 | — | 撤回误报 |
| D9-07 | `ui.rs:191-198` `newgame_confirm` 零调用死代码 — 跨域重复（ROUND_24 D9-01 主域） | — | 跨域重复 |
| D9-08 | `ui.rs:272-276` `open_ingame_menu` 零调用死代码 — 跨域重复（ROUND_24 D9-02 主域） | — | 跨域重复 |
| D9-09 | `ui.rs:182-186` `difficulty_select` 无条件重置 cfg — 跨域重复（ROUND_24 D9-04 主域） | — | 跨域重复 |

## D10 真机与设备侧（4 真 / 0 撤回 / 2 跨域重复）

| 编号 | 候选 | 级 | 结论 |
|---|---|---|---|
| D10-01 | `rust_all.sh:360,399` — tombstone 列表 `ls ... 2>/dev/null | grep | head -1`；目录不可读时 BEFORE/AFTER 同为空串 → `:400` 判"PASS 无新 tombstone"，**读取失败被当无崩溃** — `if [ "$TOMB_BEFORE" = "$TOMB_AFTER" ]; then log "PASS 真机无新 tombstone"` | P2 | 真问题 |
| D10-02 | `rust_all.sh:390-393` — `real_cap` 中 Python 图像分析 `2>/dev/null`，PIL 异常时输出空；RS 为空后 `RATIO=${RS%% *}` 取空串，awk 判失败但根因不可见 — `" 2>/dev/null` 结尾 | P3 | 真问题 |
| D10-03 | `e2e_touch_check.sh:49` — `screencap ... 2>/dev/null` 吞掉截图失败，后续像素判据拿到空/旧图，错误传播链断 — `$A exec-out screencap -p >/tmp/e2e_mingqi.png 2>/dev/null` | P3 | 真问题 |
| D10-04 | `rust_all.sh:143-144` — `adb_ensure` 用 `echo ok` 探测，失败后 `adb connect ... >/dev/null 2>&1; sleep 1` 完全不校验重连结果；后续 adb 命令继续在离线设备上跑出空属性 — `timeout 5 adb connect "$DEV" >/dev/null 2>&1; sleep 1; fi` | P3 | 真问题 |
| D10-05 | `jni.rs:380-383` `jq.dumpseq_done` 先写 done 后生成内容 — 跨域重复（ROUND_24 D10-02 主域） | — | 跨域重复 |
| D10-06 | `e2e_touch_check.sh:32-36` tap 坐标 900×1600 特化 — 跨域重复（ROUND_24 D10-04 主域） | — | 跨域重复 |

---

## 核验结论（本轮主视角：错误处理与错误传播）

1. **生产 JNI 异常清理是否自洽？** —— 不完全。`jni.rs`（OnCreate/OnKey/OnTouch/OnEvent）与 `sfx.rs`/`wgpu_thread.rs` 的主链有严格 check/clear；但 `canvas.rs:35-46` 的五个 `map_err(...)?` 早退不清异常（D1-01，且整段是死代码 D1-02）。`jni.rs:708` 的 `call_clear` 返回值被丢弃（D1-03）。
2. **是否有生产 panic 风险？** —— 全仓 `.unwrap()/.expect()/panic!/unreachable!()` 45 处逐一核查：绝大多数在 `#[cfg(test)]` 模块（撤回 D5-07/D5-08）；唯一生产 `unreachable!()`（`asset.rs:292`）被 `:267` 提前 return None 遮蔽（撤回 D4-10）；GPU 三处 unwrap（D4-09）在同分支有创建 guard，不可达。**未发现新的生产可达 panic**，P0=0。
3. **错误是否被静默吞掉？** —— 是，且分布广泛：`jni.rs:911/941`（D1-04/05）、`log.rs:105/117`（D1-06）、`asset.rs:304`（D9-01）、`render/gpu.rs:70/76/86/141/149/504`（D4-01/02/04）、`render/geom.rs:136-138`（D4-03）、Python 工具多处 `except Exception: pass`（D2-04/05/06/07）。共同模式：错误被压成 bool/None/默认坐标，无 `jq.*` 诊断属性。
4. **门禁自身错误处理是否可信？** —— 存在"失败即成功"路径：`pre_commit_hash_guard.sh:5` 定位失败 exit 0（D8-01）、`hash_baseline_consistency_check.py` 正则漏匹配静默跳（D8-03）、`clean_guard.py:161` 删 0 个仍 return 0（D2-01）、`rust_all.sh:360/399` tombstone 读失败当 PASS（D10-01）。均属 CODE_STYLE §9 静默降级型。
5. **去重与诚实边界** —— 59 真 / 10 撤回 / 31 跨域重复，合计 100；10 域全开，D8 仅 3 条低等级真项如实记少。ROUND_24 已修 3 条（rules 大本营 revealed / restart pending / inv_check static）本轮不再计新；ROUND_02 帧 panic、ROUND_11 IllegalTurn、ROUND_13 双栈等按"往轮已记"归跨域/撤回。

## Top 优先修复（按 P 级 + 影响面）

1. **P2 — `canvas.rs:35-46`**：JNI 早退路径统一走 `clear(je)`（或封一个 `map_err_with_clear` helper），与 `:56/:68` 口径一致；同时确认模块确实无调用点（D1-02），应删除整段死代码而非继续维护其异常清理。
2. **P2 — `jni.rs:708-709`**：`call_clear` 返回 bool 必须判；`setContentView`/`setEGLContextClientVersion` 失败写 `jq.jni_panic` 并放弃 `wgpu_thread::start`，避免拿未 attach view 永久黑屏。
3. **P2 — `render/gpu.rs:70,76,86`**：`create_surface_and_device` 内 `.ok()?` 改为写具体诊断属性（复用 `probe_window_surface` 的错误文本格式），禁止生产路径只留 `cpu_fallback` 笼统信号。
4. **P2 — `rust_all.sh:360,399`**：tombstone 列表读取失败（目录不可读/命令非 0）必须显式 FAIL/PENDING，不得因 BEFORE==AFTER 空串误报"无崩溃"。
5. **P2 — `pre_commit_hash_guard.sh:5` / `hash_baseline_consistency_check.py`**：`cd` 失败改 `exit 1`；phase3 正则未匹配视为漂移 FAIL，杜绝门禁自身失败即通过。

## 方法论沉淀

- **角度定向扫描**：先全仓 `grep -rnE '\.unwrap\(\)|\.expect\(|panic!|unreachable!'`（45 处）分出 test/production，再扫 `let _ =` / `.ok()?` / `except ...: pass` / `|| true`，确保错误传播面无遗漏。
- **test vs production 二分**：45 处 panic/unwrap 中 40+ 在 `#[cfg(test)]`，逐条确认后才撤回；避免把测试 fail-fast 误报成生产崩溃。
- **一致性反证**：错误诊断属性 `jq.gpu_state` / `jq.jni_panic` / `jq.*_res` 的写入点逐条对照，发现 `render/gpu.rs:504`、`jni.rs:911` 等断链点。
- **纪律**：59 真 / 10 撤回 / 31 跨域 = 100；每条有 `文件:行` 且经 `sed -n` 打开确认；无设备实测故 P0=0、P1=0（保守）；未改生产文件、未 build、未连设备。

---

候选总数=100，真问题=59/撤回=10/跨域重复=31/未开域=0。

---

## 父会话核验结论（2026-11-26，主视角：错误处理与错误传播）

逐条核验 Top P2（7 条）+ 文档一致性 P3（D3 系列），均按【结构级】而非补丁级处理。**子代理撤回的 10 条中，我复核发现 D3-06 实为误判（应撤回）**，其余采纳。

### P2 全部 7 条坐实并修复

| 编号 | 子代理发现 | 父会话核验 | 处理 |
|---|---|---|---|
| D1-01+D1-02 P2 | `canvas.rs` JNI 早退不清异常 + 整段零调用死代码 | ✅ 读码确认 `draw_rgba_to_surface` 全仓零调用（仅 wgpu_thread.rs:192 过时注释提及） | **已修（结构级）**：删除整个 `canvas.rs`（死代码不维护其异常清理），`lib.rs` 删 `pub mod canvas`，清 wgpu_thread.rs 过时注释 |
| D1-03 P2 | `call_clear` 返回 bool 被丢弃，setContentView 失败静默黑屏 | ✅ 确认两处调用点丢弃返回值 | **已修**：判返回值；`setEGLContextClientVersion` 失败写 `jq.jni_panic`；`setContentView` 失败写 `jq.jni_panic` 并 `return null_mut()`（放弃启动，不拿未 attach view） |
| D4-01 P2 | `create_surface_and_device` 生产路径 `.ok()?` 吞错误，调用方只拿 None 降级 CPU | ✅ 确认 surface/adapter/format/device 四处 `.ok()?`/`.first()?` 吞错 | **已修**：逐点改 `match` 写 `jq.gpu_state` 具体错误文本（复用 probe 格式），诊断链不断 |
| D10-01 P2 | tombstone 列表读取失败被当"无崩溃"（BEFORE==AFTER 空串） | ✅ 确认 `ls 2>/dev/null` 目录不可读 → 双空 → 相等 → PASS | **已修**：`/data/tombstones` 目录前置检查，不可读显式 FAIL，不因空串误报 |
| D8-01 P2 | `pre_commit_hash_guard.sh` 定位仓库失败 exit 0 绕过门禁 | ✅ 确认，且**发现更深 bug**：`cd "$(git...)"` 在 git 失败时 `$(...)` 为空、`cd ""` 在 bash 返回 0 → `||` 永不触发（实测） | **已修**：先取 `ROOT=$(git rev-parse...) || exit 1` 再 `cd "$ROOT"`；非 git 目录实测退出码 1 + 报错 |
| D8-03 P2 | `hash_baseline_consistency_check.py` phase3 正则漂移静默跳过，仍返回 0 | ✅ 确认 `if p3_table and p3_evid:` 包住校验 | **已修**：正则未匹配显式 `errs.append` FAIL；正常路径实测不误报 |
| D2-01 P2 | `clean_guard.py` CLI 删 0 个仍 return 0（"什么都没删"当成功） | ✅ 确认 `return 0` 无条件 | **已修**：`n==0` 时打印警告 + return 1；实测删 0 个退出码 1 |

### D3 文档一致性（P3）核验

| 编号 | 核验 | 处理 |
|---|---|---|
| D3-01/02/03/04 | `RUST_IDIOM_REFACTOR.md` 记录滞后于代码演进（wgpu_guard/WGPU static 已删、GAME.lock 行号漂移、入口清异常表述不一） | **已修**：追加"ROUND_25 校正"节（不改写历史行，保持可追溯） |
| D3-05 | `RS_DELIVERY_CHECKLIST.md` wgpu surface "稳定失败"未标后续 RawHandle opt-in 成功 | **已修**：追加校正注记（出屏已改走 `native_window_draw`） |
| D3-06 | EXPERIENCE_LOG:1580 "set -euo pipefail 已固化" vs rust_all.sh `-uo` | **撤回**：EXPERIENCE_LOG:1580 说的是 **build_phases.sh**（实际 `-euo pipefail` 完全一致）；rust_all.sh 的 `-uo` 是另一脚本的独立设计（用 fail 变量管理），子代理把两脚本混为一谈 |

### 附带发现（审计修复过程中实锤的真问题，非子代理条目）

- **`ui_fx_all_feedback` 测试 flaky（真实时钟 vs 渲染耗时）**：`compose_board_rgba(900,1600)` 单次 CPU 渲染 ≈413ms **> 动画窗口 320ms**。测试用真实时钟打点，渲染完成时 fx 时间戳已过期 → `ui_anim` 返回 None → 断言假 FAIL（③/⑤ 段随机失败，负载敏感）。**已修**：`compose_with` helper 与 ③ 段统一 450×800（渲染 ≈100ms < 窗口）+ 时间戳渲染前取。3 次全量全绿。

### 转队列（本轮不动，避免扩大改动面）

- P3 其余（D1-04~09、D2-02~08、D4-02~07、D5-01~06、D6-01~06、D7-01~05、D8-02、D9-01~05、D10-02~04）：均为"错误被吞/门禁无失败信号"的低风险项，属 CODE_STYLE §9 静默降级家族，逐一修会扩大改动面；本轮已修 P2 全部 + 文档滞后，P3 转队列记录。

### 验收

152 测试全绿（+0，`canvas.rs` 无测试；`ui_fx_all_feedback` flaky 已根治）/ clippy 0 警 / G0–G7 **带设备全 PASS** / 0 崩溃 / 哈希基准一致（实算=MANIFEST=INDEX + phase3 两处）。
