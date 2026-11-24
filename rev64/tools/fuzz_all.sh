#!/usr/bin/env bash
# fuzz_all.sh — 渗透轮总入口（2026-11-20，所有渗透判据一键跑，无蓝牙）
#
# 定位：解决"判据散落在 fuzz_probe_check.py / jqt_mem_fuzz_check.sh / vtable_dispatch_fuzz.py
#   / src_rs_regress.sh 多处，漏挂 = 静默降级假绿（CODE_STYLE §9）"的问题。
#   本脚本 = 渗透判据的**单一入口**，CI/人工只需跑这一个。
#
# 三段：
#   A 正向 C 渗透面（fuzz_probe_check.py → F1-F5 + P1/P2/P3/P5'/P6/P7/P8 的 binary 判据）
#   B 32 位翻译体渗透面（jqt_mem_fuzz_check.sh → M1-M5 + 32 位真地址空间解引用版）
#   C 32 位 dispatch 表（vtable_dispatch_fuzz.py → 5463 槽）
#   D Frida 真机设备侧（可选 --device；环境依赖 frida-server，默认跳过）
#
# 判据：A/B/C 全 PASS = 渗透轮达成（D 为设备侧加分项，PENDING 不阻断）
# 用法：bash rev64/tools/fuzz_all.sh [--quick] [--device]
#   --quick  : 正向用短轮次（CI 快速门禁）
#   --device : 跑 Frida 设备侧（需 frida-server + app 运行）
set -uo pipefail
WS=/disk/workspaces/jq
QUICK=0
DEVICE=0
while [ $# -gt 0 ]; do
  case "$1" in
    --quick) QUICK=1; shift;;
    --device) DEVICE=1; shift;;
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

# ── B/C 逆向渗透面已删（2026-11-24 用户指令：只做正向，逆向资料全删）──
#   原 B 32位翻译体 / C dispatch / C2-C5 ELF/GOT/重定位/事件表 fuzz 全部依赖逆向产物，已移除。
#   正向渗透 = A 段（fuzz_probe_check.py F1-F5 + UI/触摸/事件/存档 round-trip）。

echo "════════ 汇总 ════════"
if [ $FAILS -eq 0 ]; then
  if [ $DEVICE -eq 1 ]; then
  echo "渗透轮判据: PASS（A 正向渗透 F1-F5 + UI/触摸/事件/存档 round-trip；逆向段已移除）"
else
  echo "渗透轮判据: PASS（A 正向渗透；逆向段已移除）"
fi
  exit 0
else
  echo "渗透轮判据: FAIL（$FAILS 段失败）"
  exit 1
fi
