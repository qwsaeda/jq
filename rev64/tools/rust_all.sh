#!/usr/bin/env bash
# rust_all.sh — Rust 正向（src_rs_rust）一键全量回归（防判据散落漏挂 = CODE_STYLE §9 静默降级假绿）
#
# 背景：AGENTS.md 新增 fuzz_all.sh 串起 C/逆向渗透判据，但 Rust 侧判据
# （cargo test / clippy / android build / rust_anything 行为对齐）散落多处，
# 改了 Rust 代码后没有一键全量入口。本脚本补齐，与 fuzz_all.sh 并列。
#
# 用法：bash rev64/tools/rust_all.sh [--quick] [--device]
#   --quick   跳过耗时的 154 case 行为对齐（只跑编译门禁）
#   --device  加跑设备侧检查（需 adb，设备可达时查 installed so 哈希 + 无 Fatal）
# rc：0=全 PASS / 1=有 FAIL / 3=PENDING（工具缺失）
set -uo pipefail

WS=/disk/workspaces/jq
RUST=$WS/rev64/forward/src_rs_rust
export PATH="$HOME/.cargo/bin:$PATH"
QUICK=0; DEVICE=0
for a in "$@"; do
  case "$a" in
    --quick) QUICK=1;;
    --device) DEVICE=1;;
    *) echo "未知参数: $a"; exit 2;;
  esac
done

fail=0
log(){ echo "[rust_all] $*"; }
# ★ ROUND_03 D2-01 修复：tap 坐标按设备实际尺寸换算（900×1600 基准 → 当前 wm size）
#   坐标在 app 内经 ViewTransform 逆变换（720 基准等比+letterbox），tap 必须按同一变换换算。
tap(){ local bx=$1 by=$2
  # 用设备 wm size 与 900×1600 基准的等比+居中（与 app ViewTransform 一致）
  local iw ih ow oh s ox oy tx ty
  iw=$(adb -s "$DEV" shell wm size 2>/dev/null | tr -d '\r' | grep -oE '[0-9]+x[0-9]+' | head -1)
  ow=${iw%x*}; oh=${iw#*x}
  [ -z "$ow" ] && { ow=900; oh=1600; }
  # s=min(iw/900, ih/1600)，居中偏移
  s=$(awk -v w="$ow" -v h="$oh" 'BEGIN{sw=w/900; sh=h/1600; print (sw<sh?sw:sh)}')
  ox=$(awk -v w="$ow" -v s="$s" 'BEGIN{print (w-900*s)/2}')
  oy=$(awk -v h="$oh" -v s="$s" 'BEGIN{print (h-1600*s)/2}')
  tx=$(awk -v x="$bx" -v s="$s" -v o="$ox" 'BEGIN{printf "%d", x*s+o}')
  ty=$(awk -v y="$by" -v s="$s" -v o="$oy" 'BEGIN{printf "%d", y*s+o}')
  echo "$tx $ty"
}
# ★ ROUND_02 D2-01/02/03 修复：cargo test 结果统一严谨判据——
#   旧 `echo "$T"|grep -q 'test result: ok'` 管道吞退出码 + 子串匹配（0 passed/单binary失败）假 PASS。
#   改为：捕获命令真退出码 + 排 FAILED/error + ok 且 passed>0，三者一致才 PASS。
test_ok(){ local out=$1 rc=$2
  [ "$rc" -eq 0 ] || return 1
  echo "$out" | grep -qE 'test result: FAILED|error\[' && return 1
  echo "$out" | grep -qE 'test result: ok\. [1-9][0-9]* passed'
}

log "=== [1/4] cargo test --release（全测试）==="
T=$(cd "$RUST" && cargo test --release 2>&1); TEST_RC=$?
# ★ 2026-11-22 渗透审计 RTEST-001（P0 闸门假绿）：旧逻辑只 grep "test result: ok"
#   子串——多 test binary 一败一过（或 ok. 0 passed）即假 PASS。改：先看 cargo 真退出码，
#   再排 FAILED 行 + 统计 ok 行，三者一致才 PASS（CODE_STYLE §9 第2型判据恒真根治）。
if [ "$TEST_RC" -eq 0 ] && ! echo "$T" | grep -qE 'test result: FAILED|error\[' && \
   [ "$(echo "$T" | grep -cE 'test result: ok\. [1-9][0-9]* passed')" -ge 1 ]; then
  NP=$(echo "$T" | grep -oE '[0-9]+ passed' | head -1)
  log "PASS cargo test ($NP, rc=$TEST_RC)"
else
  echo "$T" | tail -10; log "FAIL cargo test（rc=$TEST_RC）"; fail=1
fi

log "=== [2/4] cargo clippy -D warnings（零警告门禁）==="
(cd "$RUST" && cargo clippy --all-targets --release -- -D warnings >/dev/null 2>&1)
if [ $? -eq 0 ]; then log "PASS clippy -D warnings"; else log "FAIL clippy"; fail=1; fi

log "=== [3/4] android target 编译（0 错 0 警 / 14 符号）==="
# ★ ROUND_12 D2-N1 假绿根治：对齐 rebuild_rust_apk.sh 三重守卫——
#   旧版只 grep 'error:' 文案判失败（linker error/OOM 等非该文案漏检）+ 不删旧 so
#   → 编译失败仍用陈旧 so 的 14 符号假 PASS，架空 G1/G2。
SO=$RUST/target/aarch64-linux-android/release/libjunqi_rs.so
rm -f "$SO"   # 先删旧产物，使后续 -f 守卫真正有意义
B=$(cd "$RUST" && cargo build --target aarch64-linux-android --release 2>&1)
BUILD_RC=$?
E=$(echo "$B" | grep -c 'error:'); W=$(echo "$B" | grep -c '^warning:')
S=$(nm -D "$SO" 2>/dev/null | grep -cE 'Java_com_qwsaeda_App_')
if [ "$BUILD_RC" -eq 0 ] && [ "$E" = 0 ] && [ "$W" = 0 ] && [ -f "$SO" ] && [ "$S" = 14 ]; then
  log "PASS android 0错/0警/14符号（rc=$BUILD_RC）"
else
  log "FAIL android rc=$BUILD_RC errors=$E warnings=$W symbols=$S so_exists=$([ -f "$SO" ] && echo yes || echo no)"
  echo "$B" | tail -8
  fail=1
fi

if [ "$QUICK" = 0 ]; then
  # ★ 用户 2026-11-24/2026-11-26 指令：只做正向开发，逆向资料全删。
  #   原「逆向侧 C 翻译体行为基准」判据属逆向驱动，已整段移除。正向行为对齐由下方纯正向判据覆盖：
  #   · rprobe.rs 23 case + rule_probe_bridge 11 case（依据=rulelay/ruleflip 原版规则文本 + SPEC）
  #   · ai_score_orig_bridge（[4a]，原版规则真值表测生产 ai_score）
  #   · ui_offline/ui_color/ui_icon_pos/ui_control_audit（[4d]，原版 datah/美术资源）
  log "=== [4/4] 逆向驱动行为基准判据已移除（正向行为对齐见 [4a][4c][4d]）==="
fi

# [4b] 行为对齐扩展：棋盘几何 950 case + 32/64 位规则双端（桌面 -m32）
if [ "$QUICK" = 0 ]; then
  # ★ P0-1 根因修复：原版真值表直接测生产 ai::ai_score（篡改生产函数必检出）
  log "=== [4a] ai_score_orig_bridge（原版154case→生产ai::ai_score，P0-1根因）==="
  # ★ ROUND_05 D2-04：查生成器 rc——失败时 cargo test 会跑陈旧生成文件造成假绿
  python3 "$WS/rev64/tools/gen_ai_score_bridge_test.py" >/dev/null 2>&1; GEN_RC=$?
  [ "$GEN_RC" -eq 0 ] || { log "FAIL ai_score 桥接测试生成失败（rc=$GEN_RC）"; fail=1; }
  BT=$(cd "$RUST" && cargo test --release --test ai_score_orig_bridge 2>&1); BT_RC=$?
  test_ok "$BT" "$BT_RC" && log "PASS 生产ai_score对齐原版真值" || { echo "$BT" | tail -8; log "FAIL 生产ai_score桥接测试"; fail=1; }
  # ★ 轮6：rule_probe_bridge —— 补 rprobe 缺失的 11 个 case（A2/D2/E3-E9/F3/G1），
  #   64 位真值直接测生产规则函数，消除"生产规则在这 11 场景无判据"的盲区
  log "=== [4c] rule_probe_bridge（原版11 case→生产规则函数）==="
  RP=$(cd "$RUST" && cargo test --release --test rule_probe_bridge 2>&1); RP_RC=$?
  test_ok "$RP" "$RP_RC" && log "PASS 生产规则对齐原版11 case（rprobe 补盲）" || { echo "$RP" | tail -8; log "FAIL rule_probe_bridge"; fail=1; }
  # ★ 轮8：弹窗配色原版真值校验（UI 元素非自创色值，取自原版 datah 渲染截图实采样）
  log "=== [4d] ui_offline_check（先生成PNG）+ ui_color_check/ui_icon_pos_check（后校验）==="
  # ★ ROUND_01 D2-02 修复：先跑 ui_offline_check 生成 /tmp/opencode/ui_offline/*.png，
  #   再跑读这些 PNG 的判据——旧顺序反了，干净首跑必 FAIL / 读陈旧缓存。
  UO=$(python3 "$WS/rev64/tools/ui_offline_check.py" 2>&1); UO_RC=$?
  [ $UO_RC -eq 0 ] && log "PASS $(echo "$UO" | tail -1)" || { echo "$UO"; log "FAIL ui_offline_check"; fail=1; }
  UC=$(python3 "$WS/rev64/tools/ui_color_check.py" 2>&1); UC_RC=$?
  [ $UC_RC -eq 0 ] && log "PASS $(echo "$UC" | tail -1)" || { echo "$UC"; log "FAIL ui_color_check"; fail=1; }
  # ★ 轮11：几何常量 vs datah XML 真值自动核对（25 项，防常量漂移）
  GC=$(python3 "$WS/rev64/tools/geometry_const_check.py" 2>&1); GC_RC=$?
  [ $GC_RC -eq 0 ] && log "PASS $(echo "$GC" | tail -1)" || { echo "$GC"; log "FAIL geometry_const_check"; fail=1; }
  # ★ 轮13：ai_pick 选着决策真值（C jni_bridge.c:309 逐分支）— 补"ai_score 对但选着错"盲区
  log "=== [4e] ai_pick_decision_check（C 选着语义→生产 ai_pick）==="
  AP=$(cd "$RUST" && cargo test --release --test ai_pick_decision_check 2>&1); AP_RC=$?
  test_ok "$AP" "$AP_RC" && log "PASS 生产ai_pick选着对齐C语义（6分支）" || { echo "$AP" | tail -8; log "FAIL ai_pick_decision_check"; fail=1; }
  # ★ 用户 2026-11-24 指令：逆向资料已全删，[4b] rust_geom_check（读逆向 jq_rs_board.c）
  #   与 rp_desktop_compare（32/64 双端）已移除。正向几何判据由 G3 的 geometry_const_check /
  #   layout_align_check / ui_control_audit（原版 datah XML 真值）覆盖，详见 G3。
  log "=== [4b] 逆向几何对照已移除（正向几何判据见 G3）==="
  # ★ 用户问"是不是写了很多硬代码"→ 魔数收敛门禁：8 项几何真值必须在 coord.rs 唯一源
  H=$(python3 "$WS/rev64/tools/magic_number_audit.py" 2>&1); HR=$?
  if [ $HR -eq 0 ]; then log "PASS $(echo "$H" | tail -1)"
  else echo "$H" | tail -8; log "FAIL 硬编码魔数散落 rc=$HR"; fail=1; fi
fi

if [ "$DEVICE" = 1 ]; then
  log "=== [5] 设备侧：installed so 哈希 + 无 Fatal + 能玩功能判据 ==="
  # ★ ROUND_01 D3-01：设备地址单一真值源 device.env（未设 DEV 时用默认回归设备）
  [ -f "$WS/rev64/tools/device.env" ] && . "$WS/rev64/tools/device.env"
  # ★ ROUND_46 D10-03 P1 根治：真机分流依赖 device.env 提供 DEV_REAL；
  #   若 env 缺失/被裁剪，`${DEV_REAL:-}` 为空 → 任何 DEV 都不等于空 → 全部走
  #   属性判据路线 → 真机（拒写 jq.* 属性）必假 FAIL。修：内联真机默认地址兜底，
  #   不依赖 env 文件存在（env 显式值仍优先）。
  DEV_REAL=${DEV_REAL:-10.0.190.183:5555}
  DEV=${DEV:-${DEV_DEFAULT:-10.0.182.152:5555}}
  # adb 瞬断自愈：MuMu/houdini 下 adb 偶发 offline（脚本跑一半掉线→属性假绿根源）
  adb_ensure(){ local o=$(timeout 5 adb -s "$DEV" shell "echo ok" 2>/dev/null | tr -d '\r');
    if [ "$o" != "ok" ]; then timeout 5 adb connect "$DEV" >/dev/null 2>&1; sleep 1; fi; }
  # ★ 快速探测：设备离线(No route to host)时立即 PENDING，不让 adb connect 阻塞整脚本
  if [ "$(timeout 5 adb -s "$DEV" shell "echo ok" 2>/dev/null | tr -d '\r')" != "ok" ]; then
    log "PENDING 设备离线（ping/adb 不可达，非 FAIL）—— 不抹掉已产生的桌面 FAIL"
    echo ""
    if [ "$fail" != 0 ]; then
      log "判定: FAIL（桌面判据有失败，设备离线不掩盖）"; exit 1
    fi
    log "判定: PENDING（桌面判据全过；设备侧未验，按 AGENTS §124y-189 PENDING 非 PASS）"; exit 3
  fi
  adb_ensure
  # ★ 清历史 logcat：Fatal 判据只统计本次脚本运行期间的崩溃（否则之前手动重启的 houdini 竞态会被误算）
  adb -s "$DEV" logcat -c >/dev/null 2>&1
  P=$(adb -s "$DEV" shell "pm path com.qwsaeda.junqirs" 2>/dev/null | sed 's/package://' | tr -d '\r' | head -1)
  if [ -n "$P" ]; then
    DH=$(adb -s "$DEV" exec-out "unzip -p $P lib/arm64-v8a/libjunqi.so" 2>/dev/null | md5sum | cut -d' ' -f1)
    # ★ 并发会话修正：对账基准取【交付 APK 内的 so】而非本地 target so。
    #   多会话并行时本地 target/so 可能已被下一次编译刷新（哈希漂移），但设备装的是 APK 里的那份；
    #   拿本地比会假 FAIL（实测 10be21ef vs f1ea4357），掩盖真实判据结果。
    LH=$(unzip -p "$WS/dist/phase_rs_rust.apk" lib/arm64-v8a/libjunqi.so 2>/dev/null | md5sum | cut -d' ' -f1)
    [ "$DH" = "$LH" ] && log "PASS 设备 so 对账 ($DH)" || { log "FAIL 设备 so 不一致 设备=$DH APK=$LH"; fail=1; }
    # ★ F-06 真机/模拟器分流：真机 10.0.190.183(Android 17) 拒绝 native 写 jq.* 属性
    #   （dmesg: Failed to set property）→ 属性判据必 FAIL；DEV_REAL 走 realjudge 无属性路线
    #   （截图非黑比+色彩数 + pid 存活 + tombstone 增量 + 图标位置判据），其余设备保留原属性判据段。
    #   so 对账（上方）与设备可达性（下方 else PENDING）两路共用，仅属性依赖部分分流。
    if [ "$DEV" != "${DEV_REAL:-}" ]; then
    # ===== 模拟器 / 其他设备：原属性判据段（保持原样，不动）=====
    # 轮询等属性（CODE_STYLE §11：固定 sleep→wait_log，抗 houdini 时序抖动）
    # ★ 关键：offline 时 getprop 返回 "adb: device offline"，绝不能当属性值匹配（假绿根源）
    wait_prop(){ local key=$1 want=$2 n=0; while [ $n -lt 15 ]; do
      adb_ensure
      local v=$(adb -s "$DEV" shell "getprop $key" 2>/dev/null | tr -d '\r')
      case "$v" in *offline*|*error*|"") ;; *) [ "$v" = "$want" ] && return 0;; esac
      sleep 1; n=$((n+1)); done; return 1; }
    # ★ RTEST-009：属性"发生变化"轮询（用于无法预知目标值的中间态，如 jq.touch=cellN）
    wait_changed(){ local key=$1 old=$2 n=0; while [ $n -lt 15 ]; do
      adb_ensure
      local v=$(adb -s "$DEV" shell "getprop $key" 2>/dev/null | tr -d '\r')
      case "$v" in *offline*|*error*|"") ;; *) [ "$v" != "$old" ] && { echo "$v"; return 0; };; esac
      sleep 1; n=$((n+1)); done; return 1; }
    # 每个 adb 操作前自愈
    adb_ensure
    # 干净重启（清残留钩子 + 文件探针）
    adb_ensure
    adb -s "$DEV" shell "setprop jq.gpu_state NONE; rm -f /data/local/tmp/jq_hook_*; am force-stop com.qwsaeda.junqirs" >/dev/null 2>&1
    sleep 2  # houdini JIT 竞态：force-stop 后立即 start 会 non-executable memory SIGSEGV（实测）
    adb -s "$DEV" shell "am start -n com.qwsaeda.junqirs/com.qwsaeda.App" >/dev/null 2>&1
    # ★ 出屏判据用截图像素（不依赖属性）：jq.wgpu_thread 会被设备 selinux 标记 denied
    #   永久锁死旧值（实测 adb setprop 也写不进），属性判据会假 FAIL/假绿。
    #   截图非黑比 > 85% = 画面真实渲染（棋盘+棋子出屏），不可伪造。
    check_screen(){
      local tag=$1
      adb -s "$DEV" shell "screencap -p /sdcard/jq_ra_${tag}.png" >/dev/null 2>&1 || return 1
      adb -s "$DEV" pull "/sdcard/jq_ra_${tag}.png" "/tmp/jq_ra_${tag}.png" >/dev/null 2>&1 || return 1
      python3 -c "
from PIL import Image
im=Image.open('/tmp/jq_ra_${tag}.png').convert('RGB'); w,h=im.size; px=im.load()
nb=sum(1 for y in range(0,h,16) for x in range(0,w,16) if sum(px[x,y])>45)
t=len(range(0,h,16))*len(range(0,w,16))
print(f'{nb/t:.3f}')
" 2>/dev/null
    }
    # ★ GPU 渲染管线专属判据（CODE_STYLE §9/§10 防假绿）：
    #   ① jq.gpu_state=render_ok 只由 GpuRenderer::render_frame 成功返回时写入（CPU 兜底写 cpu_fallback）
    #   ② 截图量化色数 ≥ 6 → 真实棋盘/棋子/按钮几何，排除"纯色验证帧 + 非黑比高"旧假绿
    check_scene_colors(){
      local tag=$1
      python3 -c "
from PIL import Image
im=Image.open('/tmp/jq_ra_${tag}.png').convert('RGB')
sm=im.resize((im.width//8, im.height//8))
cols={(r>>4,g>>4,b>>4) for (r,g,b) in sm.getdata()}
print(len(cols))
" 2>/dev/null
    }
    check_gpu(){ local tag=$1
      wait_prop jq.gpu_state render_ok && log "PASS GPU 渲染管线出图 ($tag: render_ok)" || {
        log "FAIL GPU 未出图 ($tag: $(adb -s "$DEV" shell getprop jq.gpu_state 2>/dev/null | tr -d '\r') / err=$(adb -s "$DEV" shell getprop jq.gpu_err 2>/dev/null | tr -d '\r'))"; fail=1; }
      # ★ 黑屏假绿根治（2026-11-23 用户实锤）：gpu_state=render_ok 只证明 GPU 算完，
      #   native_window_draw 失败(nwdraw_err)时屏幕全黑照样 render_ok。必须同时查出屏成功属性。
      wait_prop jq.wgpu_state3 rendering && log "PASS 出屏成功 ($tag: wgpu_state3=rendering)" || {
        log "FAIL 出屏失败 ($tag: wgpu_state3=$(adb -s "$DEV" shell getprop jq.wgpu_state3 2>/dev/null | tr -d '\r')) — GPU算完但没画到屏幕(黑屏)"; fail=1; }
      # ★ 重试必须【重新截图】——旧实现读固定文件，重试 8 次读同一张黑图永远不过（flaky 假 FAIL）
      local n=0 c=0; while [ $n -lt 8 ]; do
        adb -s "$DEV" exec-out screencap -p > "/tmp/jq_ra_${tag}.png" 2>/dev/null
        c=$(check_scene_colors "$tag" 2>/dev/null); [ -n "$c" ] && [ "$c" -ge 6 ] && break
        sleep 1; n=$((n+1)); done
      awk -v v="$c" 'BEGIN{exit !(v+0 >= 6)}' && log "PASS 场景真实几何 ($tag: $c 色)" || {
        log "FAIL 场景非真实几何 ($tag: $c 色 < 6)"; fail=1; }
    }
    # 轮询截图直到非黑比达标（启动/渲染有延迟，单次截图会拿到黑屏启动帧）
    wait_screen(){ local tag=$1 n=0 r="0.000"; while [ $n -lt 20 ]; do
      r=$(check_screen "${tag}_$n"); awk -v v="$r" 'BEGIN{exit !(v+0 > 0.85)}' && { echo "$r"; return 0; }
      sleep 1; n=$((n+1)); done; echo "$r"; return 1; }
    SR=$(wait_screen boot)
    awk -v r="$SR" 'BEGIN{exit !(r+0 > 0.85)}' && log "PASS 出屏截图非黑比 ($SR)" || { log "FAIL 出屏截图非黑比 ($SR)"; fail=1; }
    check_gpu boot_0   # ★ GPU render pass 消费点判据（非 CPU 兜底 + 非纯色帧）
    # ★ ROUND_51e SDD 审计补齐（MOVE_ANIM_SDD §4 第 4 条"性能判据"此前**完全不存在**）：
    #   **渲染循环频率**门禁——循环被节流/阻塞 = 卡顿回归（用户 2026-12-02 投诉项）。
    #   指标 = jq.render_loop_hz（循环迭代/秒 = 渲染帧 + 跳过帧）。
    #   ★ 指标选择的关键（审计实测踩坑）：**不能**用 jq.render_fps——它语义是"实际渲染帧/秒"，
    #     脏帧跳过生效时（静止棋盘）天然为 2-3 → 用它做门禁会**误报**（实测 render_fps=2 而
    #     画面完全正常）。循环频率才是"渲染线程活着且未被节流"的正确不变式。
    #   下限依据：修复前 sleep(400ms) → 循环 2.5Hz（画面 2.5fps）；修复后 60Hz。
    #   取 20Hz 作门禁（= 修复前的 8 倍，足够抓严重回归，又不因 CI 负载 flaky）。
    #   ★ ROUND_52d 续测量时序修正：旧实现在【gametest 钩子之后】读——但 run_game_selftest(60)
    #     在渲染线程同步跑（run_test_hooks 内），会阻塞渲染循环数分钟 → 钩子刚结束时循环还没
    #     发布新窗口，读到的是阻塞期旧值 ≈0 → **假 FAIL**（实测 render_loop_hz=0 而画面正常）。
    #     修：测量移到 gametest 之前（循环正常运行态），且轮询到新鲜非零值（启动有延迟）。
    adb_ensure
    # ★ ROUND_52d 续测量时序修正：旧实现在【gametest 钩子之后】读——但 run_game_selftest(60)
    #     在渲染线程同步跑（run_test_hooks 内），会阻塞渲染循环数分钟 → 钩子刚结束时循环还没
    #     发布新窗口，读到的是阻塞期旧值 ≈0 → **假 FAIL**（实测 render_loop_hz=0 而画面正常）。
    #     修：测量移到 gametest 之前（循环正常运行态）。另：emu 的 surface present 波动大
    #     （实测 3-27Hz，houdini 软件 GPU present 瓶颈），单次采样易抓瞬时 dip → 取 **MAX 3 采样**。
    #   ★ ROUND_52d 续（emu 感知）：20Hz 门禁按真机 arm64 原生 GPU（60Hz）设定；本设备 x86_64
    #     （houdini 转译）读回路径 present 每帧 ~136ms → 循环天然 ~13Hz（非卡顿，是软件 GPU 瓶颈，
    #     模拟器结论不外推真机）。x86_64 用 **8Hz** 阈值（远离旧 sleep(400ms) 卡顿回归 2.5Hz，
    #     低于 emu 正常 13-27Hz；抓到"回退到 2.5Hz 卡顿"即 FAIL），真机 arm64 保持 20Hz。
    RLMAX=0
    for rn in 1 2 3; do
      RLOOP=$(adb -s "$DEV" shell getprop jq.render_loop_hz 2>/dev/null | tr -d '\r')
      RLMAX=$(printf '%s\n%s\n' "${RLMAX:-0}" "${RLOOP:-0}" | sort -n | tail -1)
      sleep 1
    done
    RLOOP="$RLMAX"
    ABI=$(adb -s "$DEV" shell getprop ro.product.cpu.abi 2>/dev/null | tr -d '\r')
    case "$ABI" in *x86*) HZ_MIN=8; HZ_TAG="emu(x86)";; *) HZ_MIN=20; HZ_TAG="real(arm64)";; esac
    awk -v r="${RLOOP:-0}" -v m="$HZ_MIN" 'BEGIN{exit !(r+0 >= m)}' \
      && log "PASS 渲染循环频率 (render_loop_hz=$RLOOP ≥ $HZ_MIN [$HZ_TAG])" \
      || { log "FAIL 渲染循环频率过低 (render_loop_hz=$RLOOP < $HZ_MIN [$HZ_TAG]，渲染被节流/阻塞=卡顿回归)"; fail=1; }
    # ★ 设备侧完整对局判据（用户曾要求"完整 60 局"）：触发 native 钩子跑同一 run_game_selftest(60)，
    #   结果写入 jq.gametest_res=ok:wr:wb:dr:sm；与桌面 60 局测试同源，但实证在真机执行。
    adb_ensure
    adb -s "$DEV" shell "setprop jq.gametest_res NONE; echo 1 > /data/local/tmp/jq_hook_gametest" >/dev/null 2>&1
    GV=""; for gn in 1 2 3 4 5 6 7 8 9 10; do
      GV=$(adb -s "$DEV" shell getprop jq.gametest_res 2>/dev/null | tr -d '\r')
      case "$GV" in ok:*) break;; esac
      sleep 1; done
    # ★ ROUND_04 D5-01 加固：必须同时有明棋 ok: 段 + 发货暗棋 |dark: 段，防"只跑明棋"假绿
    case "$GV" in
      ok:*\|dark:*) log "PASS 设备 60 局完整对局（明棋+暗棋双模式 $GV）";;
      *) log "FAIL 设备 60 局完整对局（缺暗棋段或失败 $GV）"; fail=1;;
    esac
    # ★ 尺寸真值判据（AUDIT_DEEP_39 分辨率硬编码边界）：render_size 必须等于设备 wm size，
    #   而非旧的 450×800 / 900×1600 硬编码。jq.graph_size=NONE 是已知 smali 回调断裂，
    #   渲染线程走 SurfaceHolder.getSurfaceFrame() 兜底，故不拿 graph_size 做判据。
    WSIZE=$(adb -s "$DEV" shell wm size 2>/dev/null | tr -d '\r' | grep -oE '[0-9]+x[0-9]+' | head -1)
    RSIZE=$(adb -s "$DEV" shell getprop jq.render_size 2>/dev/null | tr -d '\r')
    [ -n "$WSIZE" ] && [ "$RSIZE" = "$WSIZE" ] && log "PASS 渲染尺寸真值 ($RSIZE = wm $WSIZE)" || {
      log "FAIL 渲染尺寸非真值 (render=$RSIZE wm=$WSIZE)"; fail=1; }
    # ★ 默认暗棋开局（原版 g_opt_mode=1）首手是翻子，走子/悔棋判据需显式切明棋：
    #   ☰(view272,874) → 电脑变着(INGAME_BTNS[2] 720基准中心447,545 ×1.25) → 新手布局(DIFF_BTNS_ORIG[0] 350,527 ×1.25)
    #   规则判据用明棋语义，与默认 mode 解耦（避免"暗棋首手非走子"假 FAIL）
    adb_ensure
    # ★ RTEST-009：三段点击改为逐段属性轮询（旧 sleep 1 固定等待在 houdini 慢帧下会丢中间态）
    adb_ensure
    adb -s "$DEV" shell "setprop jq.game_icon NONE; setprop jq.ingame_act NONE; setprop jq.difficulty NONE; input tap $(tap 272 874)" >/dev/null 2>&1
    wait_prop jq.game_icon menu || { log "FAIL ☰ 菜单未响应"; fail=1; }
    adb_ensure
    adb -s "$DEV" shell "input tap $(tap 559 681)" >/dev/null 2>&1
    wait_prop jq.ingame_act difficulty || { log "FAIL 电脑变着未响应"; fail=1; }
    adb_ensure
    adb -s "$DEV" shell "input tap $(tap 438 659)" >/dev/null 2>&1
    wait_prop jq.difficulty 1_0 && log "PASS 切明棋（难度=1_0）" || { log "FAIL 切明棋失败"; fail=1; }
    # ★ 2026-12-10 明棋现在先进入布阵屏（datah_101）：点「出征」(720基准 146,735 → view ×1.25)
    adb_ensure
    adb -s "$DEV" shell "setprop jq.setup_act NONE; input tap $(tap 182 919)" >/dev/null 2>&1
    wait_prop jq.setup_act ready || { log "FAIL 布阵出征未响应"; fail=1; }
    # 走子：蓝 6→11（tap 两下）
    adb_ensure
    adb_ensure
    adb -s "$DEV" shell "setprop jq.move NONE; setprop jq.touch NONE; input tap $(tap 274 1383)" >/dev/null 2>&1
    wait_changed jq.touch NONE >/dev/null || { log "FAIL 走子选中未响应"; fail=1; }
    adb_ensure
    adb -s "$DEV" shell "input tap $(tap 274 1312)" >/dev/null 2>&1
    wait_prop jq.move Move && log "PASS 走子 Move" || { log "FAIL 走子未触发 Move"; fail=1; }
    # 悔棋：☰ 菜单 undo（tap 620 750）
    adb_ensure
    adb -s "$DEV" shell "setprop jq.game_icon NONE; input tap $(tap 625 873)" >/dev/null 2>&1
    wait_prop jq.game_icon undo_ok && log "PASS 悔棋 undo_ok" || { log "FAIL 悔棋未触发 undo_ok"; fail=1; }
    # 终局"再来一局"按钮（对齐 C rs_draw_overlay）：钩子设 Over → 清钩子(houdini删不掉坑) → tap按钮 → 验restart
    adb_ensure
    adb -s "$DEV" shell "setprop jq.overtest_res NONE; echo 1 > /data/local/tmp/jq_hook_overtest" >/dev/null 2>&1
    wait_prop jq.overtest_res over_set || { log "FAIL 终局钩子未生效"; fail=1; }
    adb -s "$DEV" shell "rm -f /data/local/tmp/jq_hook_*" >/dev/null 2>&1
    adb_ensure
    adb -s "$DEV" shell "setprop jq.ingame_act NONE; input tap $(tap 450 1072)" >/dev/null 2>&1
    wait_prop jq.ingame_act restart && log "PASS 终局再来一局 restart" || { log "FAIL 终局按钮未触发 restart"; fail=1; }
    # 重开后棋盘应非空（50子）——tap 命中任一 cell 即证（jq.touch 被写 = 棋盘有子且触摸链活着）
    adb -s "$DEV" shell "setprop jq.touch NONE; input tap $(tap 274 1383)" >/dev/null 2>&1
    TC=$(adb -s "$DEV" shell "getprop jq.touch" 2>/dev/null | tr -d '\r')
    echo "$TC" | grep -qE '^cell[0-9]+$' && log "PASS 重开后棋盘可交互 ($TC)" || { log "FAIL 重开后棋盘无响应 ($TC)"; fail=1; }
    # ⑤ 重进不崩：force-stop 后重新 am start，等 pid 存活 + 出屏恢复
    #   （放在 Fatal 检查之前，重进过程的崩溃也能被下面的 Fatal 计数捕获）
    adb_ensure
    adb -s "$DEV" shell "setprop jq.gpu_state NONE; am force-stop com.qwsaeda.junqirs" >/dev/null 2>&1
    sleep 2  # 同上：避免 houdini 快速重启竞态
    adb -s "$DEV" shell "am start -n com.qwsaeda.junqirs/com.qwsaeda.App" >/dev/null 2>&1
    SR2=$(wait_screen restart)
    awk -v r="$SR2" 'BEGIN{exit !(r+0 > 0.85)}' && log "PASS 重进出屏恢复 ($SR2)" || { log "FAIL 重进未恢复出屏 ($SR2)"; fail=1; }
    check_gpu restart_0   # ★ 重进后 GPU 管线仍必须真正出图（属性重置防旧值假绿）
    RSIZE2=$(adb -s "$DEV" shell getprop jq.render_size 2>/dev/null | tr -d '\r')
    [ -n "$WSIZE" ] && [ "$RSIZE2" = "$WSIZE" ] && log "PASS 重进渲染尺寸真值 ($RSIZE2)" || {
      log "FAIL 重进渲染尺寸非真值 ($RSIZE2 vs $WSIZE)"; fail=1; }
    adb_ensure
    RP=""; for pn in 1 2 3 4 5; do adb_ensure; RP=$(adb -s "$DEV" shell "pidof com.qwsaeda.junqirs" 2>/dev/null | tr -d '\r' | head -1); [ -n "$RP" ] && break; sleep 1; done
    [ -n "$RP" ] && log "PASS 重进 pid 存活 ($RP)" || { log "FAIL 重进 pid 不存在"; fail=1; }
    # ⑥ 切后台→回前台（AUDIT_DEEP_39 P0 surfaceDestroyed NPE：force-stop 判据测不出，
    #   必须真走 HOME → onSurfaceDestroyed → 回前台 onSurfaceCreated 才能暴露）。
    adb_ensure
    adb -s "$DEV" shell "input keyevent 3" >/dev/null 2>&1  # KEYCODE_HOME
    sleep 2
    adb -s "$DEV" shell "setprop jq.gpu_state NONE; am start -n com.qwsaeda.junqirs/com.qwsaeda.App" >/dev/null 2>&1
    wait_prop jq.gpu_state render_ok && log "PASS 切后台→回前台 GPU 恢复" || {
      log "FAIL 切后台→回前台 GPU 未恢复 ($(adb -s "$DEV" shell getprop jq.gpu_state 2>/dev/null | tr -d '\r'))"; fail=1; }
    wait_prop jq.wgpu_state3 rendering && log "PASS 切后台→回前台出屏恢复" || {
      log "FAIL 切后台→回前台出屏失败 (wgpu_state3=$(adb -s "$DEV" shell getprop jq.wgpu_state3 2>/dev/null | tr -d '\r'))"; fail=1; }
    RP2=""; for pn in 1 2 3 4 5; do adb_ensure; RP2=$(adb -s "$DEV" shell pidof com.qwsaeda.junqirs 2>/dev/null | tr -d '\r' | head -1); [ -n "$RP2" ] && break; sleep 1; done
    [ -n "$RP2" ] && log "PASS 回前台 pid 存活 ($RP2)" || { log "FAIL 回前台 pid 不存在"; fail=1; }
    # ★ ROUND_14 D2-N1：消费钩子结果属性——旧版 6 个 *_res 钩子只写属性无门禁消费（写而不判假绿）。
    #   回前台后进程新起、钩子去重集合已清，可安全触发。savetest/cfgtest/endtest 是 clone probe
    #   或纯文件 I/O，稳定 ok → 强制判定；loadsave/undotest/replaytest 结果条件性（空栈/无档合法 fail）
    #   → 只要求结果属性被写入（非 NONE，证明钩子链路活着）。放此处不干扰前面的走子/终局测试。
    for h in savetest cfgtest endtest loadsave undotest replaytest; do
      adb -s "$DEV" shell "setprop jq.${h}_res NONE; echo 1 > /data/local/tmp/jq_hook_${h}" >/dev/null 2>&1
    done
    for h in savetest cfgtest endtest; do
      wait_prop "jq.${h}_res" ok && log "PASS 钩子 $h=ok" || {
        log "FAIL 钩子 $h 结果=$(adb -s "$DEV" shell getprop jq.${h}_res 2>/dev/null | tr -d '\r')"; fail=1; }
    done
    for h in loadsave undotest replaytest; do
      RV=""; for hn in 1 2 3 4 5 6; do RV=$(adb -s "$DEV" shell getprop jq.${h}_res 2>/dev/null | tr -d '\r'); [ -n "$RV" ] && [ "$RV" != "NONE" ] && break; sleep 1; done
      # ★ ROUND_71 D2-04 P1 根治：旧判据只要求"结果非 NONE"，钩子写 "fail" 也判 PASS
      #   （真失败不可检出 = 判据恒真，CODE_STYLE §9 第2型）。三个钩子的属性值域是
      #   ok/fail 二值（jni.rs:508/532/553 setprop if ok {"ok"} else {"fail"}）
      #   → 判据必须是【等于 ok】，fail/其他一律 FAIL。
      if [ "$RV" = "ok" ]; then
        log "PASS 钩子 $h=ok"
      else
        log "FAIL 钩子 $h 结果=${RV:-<空>}（要求 ok）"; fail=1
      fi
    done
    # ★ RTEST-008 修复：旧逻辑 F=$(logcat|grep -c) 不查 logcat rc——设备中途掉线时
    #   logcat 报错、grep -c 输出 0 → F=0 → 假"PASS 无 Fatal"（静默降级，CODE_STYLE §9 第3型）。
    #   改：先取 adb logcat 真退出码 + 输出非空，失败/空 → FAIL 不冒充 0 崩溃。
    LC=$(adb -s "$DEV" logcat -d 2>&1); LC_RC=$?
    if [ "$LC_RC" -ne 0 ] || [ -z "$LC" ]; then
        log "FAIL logcat 取日志失败（rc=$LC_RC/空输出）——禁止当 0 Fatal 假绿"; fail=1
    else
        # ★ 2026-12-10 判据误报修复：旧版统计 logcat 里**任意** Fatal signal，
        #   把系统服务崩溃（audioserver/HIDL 在模拟器上常见）算成本 app 失败。
        #   本判据的意图（见文件头）= 本 app 稳定；故只统计归属本 app 的行：
        #   ① pid 匹配本 app 进程；② 行内含 com.qwsaeda / libjunqi；
        #   ③ Surface/exception 类（通常是本 app 渲染线程）。
        #   被排除的系统崩溃**打印出来**（不静默）。
        APP_PID=$(adb -s "$DEV" shell pidof com.qwsaeda.junqirs 2>/dev/null | tr -d '\r' | awk '{print $1}')
        FATAL_ALL=$(printf '%s\n' "$LC" | grep -E 'Fatal signal|Surface has already been released|No pending exception')
        F=$(printf '%s\n' "$FATAL_ALL" \
            | grep -E "(pid ${APP_PID:-__none__})|com\.qwsaeda|libjunqi|Surface has already been released|No pending exception" \
            | grep -vc '^$' || true)
        EXCLUDED=$(printf '%s\n' "$FATAL_ALL" \
            | grep -Ev "(pid ${APP_PID:-__none__})|com\.qwsaeda|libjunqi|Surface has already been released|No pending exception" \
            | grep -vc '^$' || true)
        if [ "${EXCLUDED:-0}" -gt 0 ]; then
            log "NOTE 排除 ${EXCLUDED} 条非本 app 的 Fatal（系统服务崩溃，非本 app）："
            printf '%s\n' "$FATAL_ALL" | grep -Ev "(pid ${APP_PID:-__none__})|com\.qwsaeda|libjunqi|Surface" | head -3 | sed 's/^/      /'
        fi
        [ "$F" = 0 ] && log "PASS 无 Fatal（本 app，pid=${APP_PID:-?}）" || { log "FAIL Fatal=$F（本 app）"; fail=1; }
    fi
    # ===== 真机（DEV=DEV_REAL）：无属性判据路线（对齐 real_device.sh realjudge）=====
    #   Android 17 拒绝 native 写 jq.*，全程不碰 getprop/wait_prop：
    #   截图非黑比+色彩数 + pid 存活 + 图标位置判据(ui_icon_pos_check) + tombstone 增量(崩溃判据)。
    #   真机尺寸 1236×2664，截图像素按 sample step + resize 归一化，判据不依赖固定尺寸。
    else
      log "=== [5-real] 真机无属性判据路线（DEV=$DEV / DEV_REAL=$DEV_REAL）==="
      adb_ensure
      adb -s "$DEV" shell "rm -f /data/local/tmp/jq_hook_*; am force-stop com.qwsaeda.junqirs" >/dev/null 2>&1
      sleep 2
      # ★ ROUND_25 D10-01：崩溃判据不能"读取失败当无崩溃"。旧版 ls 目录不可读 → TOMB_BEFORE/AFTER
      #   同为空串 → 相等 → 误报"无新 tombstone"。必须先确认目录可读，不可读即显式 FAIL。
      TOMB_DIR=$(adb -s "$DEV" shell "test -d /data/tombstones && echo ok || echo missing" 2>/dev/null | tr -d '\r')
      if [ "$TOMB_DIR" != "ok" ]; then
        log "FAIL 真机 /data/tombstones 目录不可读（崩溃判据失效，不能当无崩溃）"
        fail=1
      fi
      TOMB_BEFORE=$(adb -s "$DEV" shell "ls -t /data/tombstones/tombstone_* 2>/dev/null | grep -v pb | head -1" | tr -d '\r')
      adb -s "$DEV" shell "am start -n com.qwsaeda.junqirs/com.qwsaeda.App" >/dev/null 2>&1
      # ① pid 存活（轮询，抗冷启动抖动）
      RP=""; for pn in 1 2 3 4 5 6 7 8 9 10; do
        adb_ensure; RP=$(adb -s "$DEV" shell pidof com.qwsaeda.junqirs 2>/dev/null | tr -d '\r' | head -1)
        [ -n "$RP" ] && break; sleep 1; done
      [ -n "$RP" ] && log "PASS 真机 pid 存活 ($RP)" || { log "FAIL 真机进程未存活"; fail=1; }
      # 截图像素（非黑比 + 色彩数），不落固定尺寸依赖：step=16 采样 + resize 量化色
      real_cap(){ local tag=$1
        adb -s "$DEV" shell "screencap -p /sdcard/jq_ra_real_${tag}.png" >/dev/null 2>&1 || return 1
        adb -s "$DEV" pull "/sdcard/jq_ra_real_${tag}.png" "/tmp/jq_ra_real_${tag}.png" >/dev/null 2>&1 || return 1
        python3 -c "
from PIL import Image
from collections import Counter
im=Image.open('/tmp/jq_ra_real_${tag}.png').convert('RGB'); w,h=im.size; px=im.load()
nb=sum(1 for y in range(0,h,16) for x in range(0,w,16) if sum(px[x,y])>45)
t=len(range(0,h,16))*len(range(0,w,16))
n=len(Counter(im.resize((max(1,w//8),max(1,h//8))).getdata()))
print(f'{nb/t:.3f} {n}')
" 2>/dev/null
      }
      # ② 出屏非黑比 + 色彩数（轮询截图，启动/渲染有延迟；单次截图会拿到黑屏启动帧）
      RS=""; for rn in 1 2 3 4 5 6 7 8 9 10; do
        RS=$(real_cap boot); RATIO=${RS%% *}
        awk -v v="$RATIO" 'BEGIN{exit !(v+0>0.85)}' && break
        sleep 1; done
      RATIO=${RS%% *}; NC=${RS##* }
      awk -v v="$RATIO" 'BEGIN{exit !(v+0>0.85)}' && log "PASS 真机出屏非黑比 ($RATIO)" || { log "FAIL 真机出屏非黑比 ($RS)"; fail=1; }
      awk -v v="$NC" 'BEGIN{exit !(v+0>=8)}' && log "PASS 真机场景色彩数 ($NC)" || { log "FAIL 真机场景色彩数 ($NC < 8)"; fail=1; }
      # ③ 进对局态（盲 tap + 图像验证，无属性反馈）：tap 900 基准按设备 wm size 等比映射（真机 1236×2664）
      adb -s "$DEV" shell "input tap $(tap 449 1131)" >/dev/null 2>&1  # 主菜单 人机对战 (720基 359,905 ×1.25)
      sleep 1
      adb -s "$DEV" shell "input tap $(tap 438 659)" >/dev/null 2>&1   # 难度弹窗 新手布局 (DIFF_BTNS_ORIG[0])
      sleep 2
      real_cap board >/dev/null 2>&1
      # ④ 图标位置判据（检测对局态 ☰/↩，归一化到 900×1600 基准，与真机固定尺寸无关）
      ICON=$(python3 "$WS/rev64/tools/ui_icon_pos_check.py" --render /tmp/jq_ra_real_board.png 2>&1); ICON_RC=$?
      [ $ICON_RC -eq 0 ] && log "PASS 真机图标位置对齐 ($(echo "$ICON" | tail -1))" || { echo "$ICON" | tail -4; log "FAIL 真机图标位置判据"; fail=1; }
      # ⑤ 崩溃判据（真机用 tombstone，模拟器用上方 logcat）：对比运行前后最新 tombstone 文件名
      TOMB_AFTER=$(adb -s "$DEV" shell "ls -t /data/tombstones/tombstone_* 2>/dev/null | grep -v pb | head -1" | tr -d '\r')
      if [ "$TOMB_BEFORE" = "$TOMB_AFTER" ]; then
        log "PASS 真机无新 tombstone（无 Fatal）"
      else
        log "FAIL 真机新 tombstone: $TOMB_AFTER"
        adb -s "$DEV" shell "cat $TOMB_AFTER" 2>/dev/null | grep -E 'Cmdline:|signal' | head -4
        fail=1
      fi
    fi
  else
    log "PENDING 设备不可达"
  fi
fi

echo ""
if [ "$fail" = 0 ]; then
  log "判定: PASS（Rust 全量判据无遗漏）"
  exit 0
else
  log "判定: FAIL（有判据未过）"
  exit 1
fi
