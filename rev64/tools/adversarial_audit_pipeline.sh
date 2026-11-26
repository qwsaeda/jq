#!/usr/bin/env bash
# adversarial_audit_pipeline.sh — 对抗审计流水线（每轮目标 100 问题 × 99 轮）
#
# ★ 审计纪律（AUDIT_CHECKLIST.md E）：不硬凑。每轮真实扫描产出 4 类计数：
#   真问题(reproducible: 文件:行+证据) / 撤回误报 / 跨域重复 / 未开域。
#   目标 100 是"最多扫 100 个候选"，不达 100 时如实记录缺口，禁止编造凑数。
#
# 用法:
#   bash rev64/tools/adversarial_audit_pipeline.sh --rounds 99 --per-round 100
#   bash rev64/tools/adversarial_audit_pipeline.sh --round 1 --per-round 100 --launch   # 只启动第1轮的子代理任务书
#   bash rev64/tools/adversarial_audit_pipeline.sh --status                            # 查看各轮台账进度
#   bash rev64/tools/adversarial_audit_pipeline.sh --verify                            # 校验所有台账格式
#
# 每轮产出: rev64/forward/audit/pipeline/ROUND_XX.md（域划分 + 100 候选 + 核验 + Top P0）
# 子代理任务书: rev64/forward/audit/pipeline/BRIEF_XX.md（供 opencode subagent 直接执行）
set -uo pipefail
WS=/disk/workspaces/jq
AUDIT=$WS/rev64/forward/audit/pipeline
PER=100
ROUNDS=99
START=1
MODE=run

while [ $# -gt 0 ]; do
  case "$1" in
    --rounds) ROUNDS=$2; shift 2;;
    --per-round) PER=$2; shift 2;;
    --round) START=$2; ROUNDS=$2; shift 2;;
    --launch) MODE=brief; shift;;
    --status) MODE=status; shift;;
    --verify) MODE=verify; shift;;
    *) echo "未知参数: $1"; exit 2;;
  esac
done

mkdir -p "$AUDIT"
log(){ echo "[audit_pipeline] $*"; }

# 8 域（对齐 AUDIT_CHECKLIST E + 正向/逆向两侧）
DOMAINS=(
  "D1代码质量" "D2工具链门禁" "D3文档一致性" "D4渲染GL"
  "D5事件规则" "D6交付物包管理" "D7翻译忠实度" "D8git卫生与规范"
  "D9正向业务对齐" "D10真机与设备侧"
)

gen_brief(){
  local r=$1
  local f="$AUDIT/BRIEF_$(printf '%02d' $r).md"
  {
    echo "# 对抗审计任务书 ROUND $(printf '%02d' $r)"
    echo
    echo "## 纪律（必读）"
    echo "1. 目标 ${PER} 个候选问题，分到 8-10 个域；每域独立视角，不偏向开发方。"
    echo "2. 每条必须：\`文件:行 — 问题描述 — 证据摘录(≤60字)\`。无文件:行 = 不计数。"
    echo "3. 四类计数分开写：真问题 / 撤回误报 / 跨域重复 / 未开域。禁止为凑数编造。"
    echo "4. 真问题给 P0/P1/P2/P3 分级（P0 只给精确实测）。"
    echo "5. 跨域重复归主域，不重复计数。"
    echo
    echo "## 审计域（每域 ${PER}/10 ≈ $((PER/10)) 条候选）"
    for d in "${DOMAINS[@]}"; do echo "- $d"; done
    echo
    echo "## 资料索引"
    echo "- 正向资料：rev64/forward/docs_rs/INDEX_FORWARD.md"
    echo "- 审计纪律：rev64/forward/docs_rs/AUDIT_CHECKLIST.md"
    echo
    echo "## 产出"
    echo "写入 \`rev64/forward/audit/pipeline/ROUND_$(printf '%02d' $r).md\`，含：域划分表 + 逐条候选 + 核验结论 + Top P0。"
  } > "$f"
  log "任务书生成: $f"
}

verify_round(){
  local f=$1
  [ -f "$f" ] || { log "缺失: $f"; return 1; }
  # 格式校验：必须有域划分/核验/Top P0 三个锚点
  for anchor in "域" "撤回" "P0"; do
    grep -q "$anchor" "$f" || { log "格式缺锚点 '$anchor': $f"; return 1; }
  done
  # ★ ROUND_26 D2-01：只查三锚点会让"空台账"（有标题无候选）也判格式 OK = 门禁自身假绿。
  #   必须校验至少有候选行 + 文件:行覆盖（审计内容真实存在），防子代理产出空台账蒙混。
  local cand=$(grep -cE '^\| D[0-9]+-[0-9]+ ' "$f")
  [ "$cand" -ge 1 ] || { log "格式缺候选行（cand=0，空台账）: $f"; return 1; }
  local fref=$(grep -cE '`[^`]+:[0-9]+`' "$f")
  [ "$fref" -ge 1 ] || { log "格式缺 文件:行 引用（无可复现锚点）: $f"; return 1; }
  log "格式OK: $f（cand=$cand fref=$fref）"
}

case "$MODE" in
  brief)
    for r in $(seq "$START" "$ROUNDS"); do gen_brief "$r"; done
    ;;
  status)
    log "审计流水线进度（目标 $ROUNDS 轮 × $PER 候选）"
    done=0; total_true=0
    for r in $(seq 1 "$ROUNDS"); do
      f="$AUDIT/ROUND_$(printf '%02d' $r).md"
      if [ -f "$f" ]; then
        done=$((done+1))
        # ★ ROUND_02 D2-08：候选行格式为 `| D1-01 |` / `| R-01 |`，旧正则只数撤回行导致个位数
        n=$(grep -cE '^\| *[A-Z][0-9]+-[0-9]+ *\|' "$f" 2>/dev/null || echo 0)
        log "ROUND $(printf '%02d' $r): 已产出 ($n 候选行)"
      fi
    done
    log "完成 $done/$ROUNDS 轮"
    ;;
  verify)
    bad=0
    for r in $(seq 1 "$ROUNDS"); do
      f="$AUDIT/ROUND_$(printf '%02d' $r).md"
      [ -f "$f" ] && verify_round "$f" || bad=$((bad+1))
    done
    log "校验完成，缺/坏 $bad 轮"
    [ $bad -eq 0 ]
    ;;
  run)
    log "生成 $ROUNDS 轮任务书（每轮 $PER 候选）→ $AUDIT"
    for r in $(seq "$START" "$ROUNDS"); do gen_brief "$r"; done
    log "任务书已就绪。用 opencode subagent 逐轮执行 BRIEF_XX.md，产出 ROUND_XX.md。"
    log "进度: bash $0 --status ; 校验: bash $0 --verify"
    ;;
esac
