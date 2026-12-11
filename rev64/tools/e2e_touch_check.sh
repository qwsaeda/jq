#!/bin/bash
# 真机 E2E 触摸判据（用户 2026-11-24 质问"E2E测试了没有"后固化）
# 走真实 input tap 路径验证：暗棋单击即翻 / 明棋切换 / 走子 / 重进，并抓图人工核对棋子显示。
# 用法: bash rev64/tools/e2e_touch_check.sh [设备地址]
set -uo pipefail
DEV=${1:-10.0.182.152:5555}
A="adb -s $DEV"
PKG=com.qwsaeda.junqirs
FAIL=0
pass(){ echo "  PASS $1"; }
fail(){ echo "  FAIL $1"; FAIL=1; }
prop(){ $A shell getprop "$1" 2>/dev/null | tr -d '\r'; }
tap(){ $A shell "input tap $1 $2" >/dev/null 2>&1; }
waitp(){ # key expect secs
  local k=$1 e=$2 n=$3 v
  for ((i=0;i<n;i++)); do v=$(prop "$k"); [ "$v" = "$e" ] && return 0; sleep 1; done
  return 1
}

echo "=== E2E 触摸判据 @ $DEV ==="
# ★ 2026-11-25 G5 FAIL 根治：先清掉所有残留 jq_hook_* 触发文件。
#   旧版 app 删不掉 /data/local/tmp 下的触发文件（SELinux），重启后钩子重放，
#   jq_hook_loadsave 自动读回上局 autosave → screen=Difficulty/stage=over，
#   导致"单击即翻"打在弹窗上（move=NONE）的假 FAIL。
$A shell "rm -f /data/local/tmp/jq_hook_*; setprop jq.mutualtest 0; setprop jq.dumpseq 0" >/dev/null 2>&1
$A shell "am force-stop $PKG; sleep 1; am start -n $PKG/com.qwsaeda.App" >/dev/null 2>&1
# ★ 2026-11-26 防 flaky：紧接 rust_all --device 重跑时，app 冷启动渲染慢（houdini 转译），
#   sleep 4 不够 → 首 tap 打在未就绪 surface 上（坐标命中=NONE/☰ 无响应）。
#   改为等 wgpu_state3=rendering（渲染线程首帧出屏）+ 再等 2s（输入通道就绪）才 tap。
waitp jq.wgpu_state3 rendering 10 || { $A shell "getprop jq.wgpu_state3"; }
sleep 2

# ① 暗棋单击即翻（用户"点击没反应/点A翻B"根因：旧版要点两次）
echo "[1] 暗棋单击即翻"
# ★ 2026-12-11 冷启动输入竞态：`wgpu_state3=rendering` 只说明出屏，输入通道可能仍未就绪
#   （MuMu/houdini 冷启动实测首个 tap 被吞，固定 sleep 2 不够）。按 CODE_STYLE §11 改轮询：
#   仅当 tap 完全未命中（touch=NONE）才重试，避免把已翻开的子再点一次。
M=NONE; T=NONE
for _ in 1 2 3 4 5 6 7 8 9 10; do
  $A shell "setprop jq.move NONE; setprop jq.touch NONE"
  tap 98 1470                     # 我方底线 col0 暗子
  sleep 1
  M=$(prop jq.move); T=$(prop jq.touch)
  [ "$T" != "NONE" ] && break
done
[ "$T" = "cell0" ] && pass "坐标命中 cell0" || fail "坐标命中=$T 期望 cell0"
[ "$M" = "Flip" ] && pass "单击即翻 move=Flip" || fail "单击未翻 move=$M（要点两次的 bug 回归）"

# ② 明棋切换（☰→电脑变着→布局 = mode0 明棋）
echo "[2] 切明棋"
$A shell "setprop jq.game_icon NONE"; tap 272 874; sleep 1
waitp jq.game_icon menu 5 && pass "☰ 打开游戏内菜单" || fail "☰ 无响应"
$A shell "setprop jq.ingame_act NONE"; tap 559 681; sleep 1
waitp jq.ingame_act difficulty 5 && pass "电脑变着→难度弹窗" || fail "变着无响应"
$A shell "setprop jq.difficulty NONE"; tap 438 659; sleep 1.5
D=$(prop jq.difficulty)
[[ "$D" == 1_0 || "$D" == 3_0 ]] && pass "切明棋 difficulty=$D" || fail "切明棋失败 difficulty=$D"

# ③ 抓图（棋子显示人工核对：明棋应 50 枚完整椭圆棋子）
$A exec-out screencap -p >/tmp/e2e_mingqi.png 2>/dev/null
echo "  截图: /tmp/e2e_mingqi.png（明棋棋子显示人工核对）"

# ④ 重进不崩
echo "[3] 重进不崩"
$A shell "am force-stop $PKG; sleep 1; am start -n $PKG/com.qwsaeda.App" >/dev/null 2>&1
# ★ D2 审计（2026-12-04）：固定 sleep 4 → 轮询 pidof——app 冷启动（houdini 转译）慢，
#   固定 sleep 抓不到 pid = flaky FAIL（CODE_STYLE §11 固定 sleep→轮询）。
PID=""
for i in 1 2 3 4 5 6 7 8 9 10; do
  PID=$($A shell pidof $PKG 2>/dev/null | tr -d '\r' | head -1)
  [ -n "$PID" ] && break
  sleep 1
done
[ -n "$PID" ] && pass "重进 pid=$PID" || fail "重进无 pid"

echo "=== E2E 判定: $([ $FAIL -eq 0 ] && echo PASS || echo FAIL) ==="
exit $FAIL
