#!/usr/bin/env bash
# fuzz_all.sh — 渗透轮总入口（正向单一入口，无蓝牙）
#
# 定位：渗透判据的**单一入口**，CI/人工只需跑这一个（原多段入口散落各处，
#   漏挂 = 静默降级假绿，CODE_STYLE §9）。
#
# 段：
#   A 正向渗透面（fuzz_probe_check.py → F1-F5 + P1/P2/P3/P5'/P6/P7/P8 的 binary 判据）
#
# ★ 2026-11-26 纯正向（用户指令"逆向资料全删"）：原 B/C/D 段（内存子系统渗透 /
#   虚表 fuzz / 设备侧动态插桩）依赖逆向产物，已随逆向资料整段移除。
#   正向渗透 = A 段。历史索引见 rev64/forward/docs_rs/REVERSE_HISTORY.md。
#
# 判据：A 段 PASS = 渗透轮达成
# 用法：bash rev64/tools/fuzz_all.sh [--quick]
#   --quick  : 正向用短轮次（CI 快速门禁）
set -uo pipefail
WS=/disk/workspaces/jq
QUICK=0
while [ $# -gt 0 ]; do
  case "$1" in
    --quick) QUICK=1; shift;;
    *) echo "未知参数: $1"; exit 2;;
  esac
done

echo "════════ 渗透轮总入口（fuzz_all.sh，无蓝牙）════════"
FAILS=0

# ── A 正向 C 渗透面 ──
echo "── A 正向 C（F1-F5 + P1/P2/P3/P5'/P6/P7/P8）──"
if [ $QUICK -eq 1 ]; then
  A_OUT=$(python3 "$WS/rev64/tools/fuzz_probe_check.py" --offline \
          --games 100 --touch 1000 --events 200 --saves 50 \
          --png-rounds 500 --ui-steps 300 2>&1)
else
  A_OUT=$(python3 "$WS/rev64/tools/fuzz_probe_check.py" --offline 2>&1)
fi
A_RC=$?
echo "$A_OUT" | grep -E "判据:|^④" | tail -12
[ $A_RC -ne 0 ] && { echo "  ✗ A 段 FAIL（rc=$A_RC）"; FAILS=$((FAILS+1)); } || echo "  ✓ A 段 PASS"

# ── 逆向渗透面已整段移除（2026-11-26 纯正向用户指令：逆向资料全删）──
#   正向渗透 = A 段（fuzz_probe_check.py F1-F5 + UI/触摸/事件/存档 round-trip）。

echo "════════ 汇总 ════════"
if [ $FAILS -eq 0 ]; then
  echo "渗透轮判据: PASS（A 正向渗透 F1-F5 + UI/触摸/事件/存档 round-trip）"
  exit 0
else
  echo "渗透轮判据: FAIL（$FAILS 段失败）"
  exit 1
fi
