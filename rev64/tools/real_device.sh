#!/usr/bin/env bash
# real_device.sh — 真机（HONOR MLY-AN00 / 10.0.190.183:5555）adb 操作固化入口
# 用法:
#   bash rev64/tools/real_device.sh info          # 设备身份/ABI/分辨率/装包
#   bash rev64/tools/real_device.sh install       # 装当前 Rust APK（dist/phase_rs_rust.apk）
#   bash rev64/tools/real_device.sh launch        # 强启 app + 打印 pid
#   bash rev64/tools/real_device.sh probes        # 打印 jq.* 判据属性
#   bash rev64/tools/real_device.sh shot [名]     # 截图到 /tmp，打印非黑比/色彩数
#   bash rev64/tools/real_device.sh log [行]      # 最近 logcat（过滤 junqi/Fatal）
#   bash rev64/tools/real_device.sh debug         # 一键诊断：强启→属性→截图→日志
#   bash rev64/tools/real_device.sh regress       # 全量 rust_all.sh --device（指向本机）
#   bash rev64/tools/real_device.sh connect       # 重连设备（认证过期时用）
# 覆盖设备: DEV=10.0.190.183:5555 bash ...  或  --dev 参数
set -uo pipefail
WS=/disk/workspaces/jq
[ -f "$WS/rev64/tools/device.env" ] && . "$WS/rev64/tools/device.env"
DEV=${DEV:-${DEV_REAL:-10.0.190.183:5555}}
PKG=com.qwsaeda.junqirs
APK=$WS/dist/phase_rs_rust.apk

# 支持 --dev <addr> 覆盖（ROUND_01 D2-03：删除旧的空 case 残留行）
while [ $# -gt 0 ] && [ "$1" = "--dev" ]; do DEV=$2; shift 2; done
CMD=${1:-info}; shift 2>/dev/null || true
A="adb -s $DEV"

log(){ echo "[real_device:$DEV] $*"; }
ok(){ adb -s "$DEV" shell "echo ok" 2>/dev/null | tr -d '\r' | grep -q ok; }

connect(){ timeout 8 adb connect "$DEV" 2>&1; }
ensure(){ ok || { log "设备不可达，尝试重连"; connect; }; }

# ★ F-06：tap 坐标按设备 wm size 从 900×1600 基准等比+居中换算（与 rust_all.sh tap() 同源）。
#   真机 1236×2664 非 9:16，硬编码绝对像素会点偏；此函数保证导航坐标随设备尺寸自适应。
tap(){ local bx=$1 by=$2
  local iw ow oh s ox oy tx ty
  iw=$($A shell wm size 2>/dev/null | tr -d '\r' | grep -oE '[0-9]+x[0-9]+' | head -1)
  ow=${iw%x*}; oh=${iw#*x}
  [ -z "$ow" ] && { ow=900; oh=1600; }
  s=$(awk -v w="$ow" -v h="$oh" 'BEGIN{sw=w/900; sh=h/1600; print (sw<sh?sw:sh)}')
  ox=$(awk -v w="$ow" -v s="$s" 'BEGIN{print (w-900*s)/2}')
  oy=$(awk -v h="$oh" -v s="$s" 'BEGIN{print (h-1600*s)/2}')
  tx=$(awk -v x="$bx" -v s="$s" -v o="$ox" 'BEGIN{printf "%d", x*s+o}')
  ty=$(awk -v y="$by" -v s="$s" -v o="$oy" 'BEGIN{printf "%d", y*s+o}')
  echo "$tx $ty"
}

case "$CMD" in
  connect) connect; $A devices 2>/dev/null; Adb_devices=1; $A shell echo connected 2>/dev/null; ;;
  info)
    ensure
    log "身份: $($A shell getprop ro.product.brand | tr -d '\r') $($A shell getprop ro.product.model | tr -d '\r') / Android $($A shell getprop ro.build.version.release | tr -d '\r')"
    log "ABI:  $($A shell getprop ro.product.cpu.abilist | tr -d '\r')  GPU=$($A shell getprop ro.hardware | tr -d '\r')"
    log "分辨率: $($A shell wm size 2>/dev/null | tr -d '\r')"
    log "junqi 包:"; $A shell pm list packages 2>/dev/null | grep -E 'junqi|qwsaeda|zxj|cnvcs'
    log "装包版本:"; $A shell dumpsys package "$PKG" 2>/dev/null | grep -E 'versionName|primaryCpuAbi|targetSdk' | head -3
    ;;
  install)
    ensure
    log "安装 $APK"
    $A install -r "$APK" 2>&1 | tail -3
    log "设备 so md5: $($A exec-out "unzip -p $($A shell pm path $PKG 2>/dev/null | sed 's/package://' | tr -d '\r') lib/arm64-v8a/libjunqi.so" 2>/dev/null | md5sum | cut -d' ' -f1)"
    ;;
  launch)
    ensure
    $A shell am force-stop "$PKG"; sleep 1
    $A shell am start -W -n "$PKG/com.qwsaeda.App" 2>&1 | tail -6
    sleep 4
    log "pid: $($A shell pidof "$PKG" | tr -d '\r')"
    ;;
  probes)
    ensure
    for k in jq.gpu_state jq.gpu_surface jq.gpu_err jq.render_size jq.graph_size jq.wgpu_state3 jq.move jq.touch jq.difficulty jq.game_icon jq.ingame_act jq.gametest_res jq.err jq.panic; do
      printf '%-20s ' "$k"; $A shell getprop "$k" 2>/dev/null | tr -d '\r'
    done
    ;;
  shot)
    ensure
    NAME=${1:-live}
    $A shell screencap -p "/sdcard/jq_${NAME}.png" >/dev/null 2>&1
    $A pull "/sdcard/jq_${NAME}.png" "/tmp/jq_${NAME}.png" >/dev/null 2>&1
    python3 - "$NAME" <<'PY'
import sys
from PIL import Image
from collections import Counter
name=sys.argv[1]
im=Image.open(f'/tmp/jq_{name}.png').convert('RGB'); w,h=im.size; px=im.load()
nb=sum(1 for y in range(0,h,16) for x in range(0,w,16) if sum(px[x,y])>45)
t=len(range(0,h,16))*len(range(0,w,16))
c=Counter(im.resize((w//8,h//8)).getdata())
print(f'[{name}] {w}x{h} 非黑={nb/t:.3f} 色彩数={len(c)} top={c.most_common(3)}')
PY
    ;;
  log)
    ensure
    N=${1:-200}
    $A logcat -d -t "$N" 2>/dev/null | grep -iE 'junqi_rs|qwsaeda|Fatal|AndroidRuntime|SIG|UnsatisfiedLink|denied property' | tail -40
    ;;
  # ★ 真机 Android 17 拒绝写 jq.* 属性（dmesg: Failed to set property）→ 判据不能靠属性，
  #   改用截图非黑比 + 进程存活 + tombstone 增量（不依赖属性，真机可靠）。
  realjudge)
    ensure
    log "=== 真机判据（无属性依赖）==="
    $A shell am force-stop "$PKG"; sleep 1
    $A logcat -c >/dev/null 2>&1
    TOMB_BEFORE=$($A shell ls -t /data/tombstones/tombstone_* 2>/dev/null | grep -v pb | head -1)
    $A shell am start -n "$PKG/com.qwsaeda.App" >/dev/null 2>&1
    sleep 10
    PID=$($A shell pidof "$PKG" | tr -d '\r')
    # ★ ROUND_46 D10-02 P1 根治：此处在顶层 case 分支（:47 case "$CMD"），不在函数内，
    #   `return 1` 触发 bash "can only `return` from a function or sourced script"
    #   → 失败分支退出码被吞（return 失败后继续往下跑）→ "FAIL 进程未存活" 仍可能判 PASS。
    #   修：顶层直接用 exit 1。
    [ -n "$PID" ] && log "PASS 进程存活 pid=$PID" || { log "FAIL 进程未存活"; exit 1; }
    # 截图像素（直接 adb shell + python，不落临时文件依赖）
    $A shell screencap -p /sdcard/jq_rj.png >/dev/null 2>&1
    $A pull /sdcard/jq_rj.png /tmp/jq_rj.png >/dev/null 2>&1
    python3 - <<'PY'
from PIL import Image
from collections import Counter
im=Image.open('/tmp/jq_rj.png').convert('RGB'); w,h=im.size; px=im.load()
nb=sum(1 for y in range(0,h,16) for x in range(0,w,16) if sum(px[x,y])>45)
t=len(range(0,h,16))*len(range(0,w,16))
c=Counter(im.resize((w//8,h//8)).getdata())
r=nb/t; n=len(c)
print(f"[realjudge] {w}x{h} 非黑={r:.3f} 色彩={n}")
import sys
sys.exit(0 if r>0.85 and n>=8 else 1)
PY
    RC=$?
    [ $RC -eq 0 ] && log "PASS 出屏真实几何" || log "FAIL 出屏异常"
    # ★ F-06 对齐 rust_all --device 真机分支：进对局态 + 图标位置判据（全程无 jq.* 属性）
    #   盲 tap + 图像验证：主菜单 人机对战 → 难度弹窗 新手布局 → 对局态 ☰/↩ 图标位置。
    #   tap() 按设备 wm size 等比映射（真机 1236×2664）；ui_icon_pos_check 归一化到 900×1600 基准。
    $A shell "input tap $(tap 449 1131)" >/dev/null 2>&1  # 主菜单 人机对战 (720基 359,905 ×1.25)
    sleep 1
    $A shell "input tap $(tap 438 659)" >/dev/null 2>&1   # 难度弹窗 新手布局 (DIFF_BTNS_ORIG[0])
    sleep 2
    $A shell screencap -p /sdcard/jq_rj_board.png >/dev/null 2>&1
    $A pull /sdcard/jq_rj_board.png /tmp/jq_rj_board.png >/dev/null 2>&1
    ICON=$(python3 "$WS/rev64/tools/ui_icon_pos_check.py" --render /tmp/jq_rj_board.png 2>&1); ICON_RC=$?
    [ $ICON_RC -eq 0 ] && log "PASS 图标位置对齐 ($(echo "$ICON" | tail -1))" || { echo "$ICON" | tail -4; log "FAIL 图标位置判据"; }
    TOMB_AFTER=$($A shell ls -t /data/tombstones/tombstone_* 2>/dev/null | grep -v pb | head -1)
    if [ "$TOMB_BEFORE" = "$TOMB_AFTER" ]; then log "PASS 无新 tombstone"; else
      log "FAIL 新 tombstone: $TOMB_AFTER"
      $A shell "cat $TOMB_AFTER" 2>/dev/null | grep -E 'Cmdline:|signal' | head -4
    fi
    ;;
  debug)
    ensure
    log "=== 强启 app ==="
    $A shell am force-stop "$PKG"; sleep 1
    $A shell am start -n "$PKG/com.qwsaeda.App" >/dev/null 2>&1
    sleep 12
    log "=== pid ==="; $A shell pidof "$PKG" | tr -d '\r'
    log "=== 属性 ==="; bash "$0" --dev "$DEV" probes
    log "=== 截图 ==="; bash "$0" --dev "$DEV" shot debug
    log "=== 日志 ==="; bash "$0" --dev "$DEV" log 300
    ;;
  regress)
    ensure
    DEV="$DEV" bash "$WS/rev64/tools/rust_all.sh" --device
    ;;
  *)
    echo "未知命令: $CMD"
    echo "用法: bash $0 [info|install|launch|probes|shot [名]|log [行]|debug|realjudge|regress|connect]"
    exit 2
    ;;
esac
