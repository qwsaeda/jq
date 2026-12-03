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
#   bash rev64/tools/adversarial_audit_pipeline.sh --parallel 3 --round 96             # 并行派发 3 轮（生成 BRIEF + 派发协议）
#   bash rev64/tools/adversarial_audit_pipeline.sh --status                            # 查看各轮台账进度
#   bash rev64/tools/adversarial_audit_pipeline.sh --verify                            # 校验所有台账格式
#
# ★ P4-05（2026-12-03）并行派发：`--parallel N` 生成 N 份 BRIEF_XX.md + 一份
#   PARALLEL_DISPATCH.md（派发协议：N 轮并行 → N 个 subagent 槽位）。子代理并行执行
#   由 orchestrator（主会话）用 subagent 工具派发（本脚本不能直接启动 harness subagent）。
#   —— 结构验证：BRIEF_96/97/98 + PARALLEL_DISPATCH.md 生成正常；并发生成的是**拆分 SDD 审计族**
#   （SUPERAGENT_SPLIT_P* 的 P2/P3/P4/P5），非 ROUND_XX 对抗审计族（证据跨族，见 ROUND_2-B）。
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
    --parallel)
      PARALLEL=${2:-}; MODE=parallel; shift
      case "$PARALLEL" in
        --*) : ;;          # 值形如下一个 flag → 不吞，留给循环解析
        *) shift ;;        # 正常吞掉槽位数
      esac
      ;;
    --status) MODE=status; shift;;
    --verify) MODE=verify; shift;;
    *) echo "未知参数: $1"; exit 2;;
  esac
done

# ★ ROUND_2-B P3 修正：`--parallel` 参数校验。旧实现无校验，`set -u` 下
#   `--parallel abc` → `abc: unbound variable`（算术展开当变量名）、`--parallel` 缺值 →
#   `$2: unbound variable`、`--parallel 0` → 生成空协议不报错。
#   ★ 注意：此处**不得**再 `PARALLEL=0` 初始化——参数解析循环已赋值，重设会把解析值
#     覆盖成 0（实测：所有输入均落到"需 ≥1（当前: 0）"，正常值 3 也被误拒）。
if [ "$MODE" = "parallel" ]; then
  case "${PARALLEL:-}" in
    ''|*[!0-9]*) echo "--parallel 需正整数（当前: '${PARALLEL}'）"; exit 2;;
  esac
  if [ "$PARALLEL" -lt 1 ]; then echo "--parallel 需 ≥1（当前: $PARALLEL）"; exit 2; fi
  # 并发槽位不宜多（本地 subagent 资源克制；>8 无意义）
  if [ "$PARALLEL" -gt 8 ]; then echo "[audit_pipeline] 并行槽位封顶 8（请求 $PARALLEL）"; PARALLEL=8; fi
fi

mkdir -p "$AUDIT"
log(){ echo "[audit_pipeline] $*"; }

# ★ P4 审计更正（2026-12-03）：旧注释"8 域"与数组自相矛盾——DOMAINS 实为 10 域。
#   D1-D8 = AUDIT_CHECKLIST.md E 标准表（8 域）；D9（正向业务对齐）/D10（真机与设备侧）
#   为**合理扩展域**（正向开发期新增，非 E 标准内，但确属真实审计面）。
#   更正：注释如实写 10 域（D1-D8 E 标准 + D9/D10 扩展），不再声称"8 域"。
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
    echo "6. **撤回逐条并列**：撤回误报须逐条给 \`D#-R#\` 编号行（如 \`D1-R3\`），不得只报计数。"
    echo "   ROUND_100+ 起 \`--verify\` 对缺 DX-R# 行的台账**硬失败**（P4-06 门禁）。"
    echo "7. **四类和汇总行**（\`--verify\` 四类和=候选数 硬校验依赖）：正文末尾给一行"
    echo "   \`候选总数=X，真问题=Y/撤回=Z/跨域重复=W/未开域=V\`，且 X = Y+Z+W+V。"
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
  # ★ P4-06（2026-12-03）：深度校验——仅对**统一新格式**（`候选总数=…真问题=…撤回=…跨域重复=…未开域=…`
  #   汇总行，P4-06 后规范）强校验四类和=候选数；其余历史格式（早轮合计行列语义不同、
  #   legacy）警示放行（grandfather）。P0>0 时须带可复现定位（硬失败）。
  local wd=0 p0=0 fmt=legacy
  python3 - "$f" <<'PYEOF'
import re, sys
txt = open(sys.argv[1]).read()
# 统一新格式汇总行：`候选总数=100，真问题=7/撤回=29/跨域重复=64/未开域=0`
m_sum = re.search(r'候选总数\s*=\s*(\d+)[^\d]*真问题\s*=\s*(\d+)[^\d]*撤回\s*=\s*(\d+)[^\d]*跨域重复\s*=\s*(\d+)[^\d]*未开域\s*=\s*(\d+)', txt)
if m_sum:
    total = int(m_sum.group(1))
    s = sum(int(x) for x in m_sum.groups()[1:])  # 4 组件
    sys.exit(1 if s != total else 0)
# 无统一汇总行 → 历史格式（合计行列语义不一/legacy），警示放行
sys.exit(2)
PYEOF
  fmt=$?
  if [ "$fmt" -eq 1 ]; then log "四类计数和≠候选数（不硬凑纪律）: $f"; return 1; fi
  [ "$fmt" -eq 2 ] && { LEGACY+=("$f"); log "legacy/历史格式台账（无统一候选总数汇总行），四类和深度校验**结构性不可达**（B1② 边界，见 verify_round 注释）: $f"; }
  # 撤回并列 + P0 可复现 的取数（★ ROUND_2-B 合并入 python）：
  #   ① wd = 合计行撤回列；② p0 = P0 计数值。
  #   ★ p0 取数用负向先行 `(?!\s*条\s*P[1-3])`：ROUND_02 行 "…本轮无精确实测 P0：7 条 P1 + 3 条高杠杆 P2…"
  #     的数字 7 属 P1 计数（不是 P0 计数），裸 grep 会把 7 当 P0 计数 → 误伤真合规台账。
  #     旧 bash 链 `grep -oE '[0-9]+' | head -1` 另有一处死代码（见下 P0 可复现处）。
  read wd p0 < <(python3 - "$f" <<'PYEOF'
import re, sys
t = open(sys.argv[1]).read()
m = re.search(r'\|\s*\*{0,2}合计\*{0,2}\s*\|\s*\|?\s*\*{0,2}\d+\*{0,2}\s*\|\s*\*{0,2}(\d+)\*{0,2}', t)
print(m.group(1) if m else 0, end=' ')
p = re.search(r'P0[=:：]\s*\*{0,2}(\d+)(?!\s*条\s*P[1-3])', t)
print(p.group(1) if p else 0)
PYEOF
)
  # ★ P4-06 撤回并列：DX-R# 平行列表纪律。绝大多数历史轮有撤回计数但无逐条 DX-R# 行，
  #   强制 retroactive fail 会破坏全部历史台账（★ 不硬编码"XX 轮"：该数字随台账新增持续
  #   漂移，曾两次写错 57→55→95；实测计数见 --verify 末尾的 grandfather 统计行，可复算）。
  #   ★ ROUND_2-B 修正（P1）：
  #     ① 旧实现把警示也门控在 fmt=0，导致 legacy 轮撤回违规**零提示**——现在所有轮可见警示；
  #     ② 硬失败只对 **ROUND_100+**（P4-06 之后新产台账）生效——历史轮全部早于 P4-06，
  #        门禁对新轮真实可达，不 retroactive 破坏历史；
  #     ③ 旧注释"新轮强制应用"与代码仅警示**自相矛盾**——现对齐（新轮硬失败）。
  #   ★ B1② 已知不可达边界（不伪装成"已覆盖"）：legacy 台账**无**统一汇总行，四类计数藏在
  #     散文/表格行内，逐行反推四类计数的实测结果是 **23/25 轮"其他"占多数**（末列常是代码
  #     摘录而非分类词）→ 反推会大量误伤真合规台账。故 legacy 只走"撤回警示"，其**四类和
  #     对账在本门禁下结构性不可达**（ROUND_43.md:24 自述 44+20+34=98≠100 即因此被放行）。
  #     该盲区对新轮不存在（ROUND_100+ 走统一汇总行硬校验）。
  if [ "${wd:-0}" -gt 0 ] && ! grep -qE 'D[0-9]+-R[0-9]+' "$f"; then
    rnum=$(basename "$f" | grep -oE '[0-9]+' | tail -1)
    if [ "${rnum:-0}" -ge 100 ]; then
      log "格式缺撤回并列（P4-06 后新轮 撤回>0 但无 DX-R# 行）: $f"; return 1
    fi
    GRAND+=("$f")
    log "⚠️ 撤回>0 但无 DX-R# 平行列表（历史轮 grandfathered，ROUND_100+ 硬失败）: $f"
  fi
  # P0 可复现：P0 计数 >0 时，P0 行须带 文件:行 引用（P4-04 修复输入定位）
  # ★ ROUND_2-B P0 修正：旧取数 `grep -oE '[0-9]+' | head -1` 取到 "P0" 里的 0 → p0 恒 0，
  #   `[ p0 -gt 0 ]` 分支**永假**（判据恒真/死代码，CODE_STYLE §9 假绿三型之二）——
  #   现已改为上方 python 取尾部数字组 + 负向先行排除 "N 条 P1" 误伤。
  #   可达性实测：合成 `P0=3/P1=4` 且无 文件:行 的台账 → 本分支真触发 return 1（ROUND_2-B 沙箱验）。
  if [ "${p0:-0}" -gt 0 ] && ! grep -qE 'P0.*`[^`]+:[0-9]+`' "$f"; then
    log "格式缺 P0 可复现定位（P0>0 但无 文件:行）: $f"; return 1
  fi
  log "格式OK: $f（cand=$cand fref=$fref wd=${wd:-0} p0=${p0:-0} fmt=$fmt）"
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
    # ★ ROUND_2-B（B1②）：grandfather 计数可复算——不硬编码"XX 轮"，每次实测输出。
    GRAND=(); LEGACY=()
    bad=0
    for r in $(seq 1 "$ROUNDS"); do
      f="$AUDIT/ROUND_$(printf '%02d' $r).md"
      [ -f "$f" ] && verify_round "$f" || bad=$((bad+1))
    done
    log "校验完成，缺/坏 $bad 轮"
    # ★ B1② 边界登记（可复算，防"XX 轮"硬编码数字再次漂移）：
    #   legacy = 无统一候选总数汇总行 → 四类和对账结构性不可达（逐行反推实测 23/25 轮误伤）；
    #   grandfather = 撤回>0 但无 DX-R# 逐条行（历史轮警示，ROUND_100+ 硬失败）。
    printf '祖父条款台账 %s 轮（撤回>0 无 DX-R#） / legacy 台账 %s 轮（四类和不可达）\n' \
      "${#GRAND[@]}" "${#LEGACY[@]}" >&2
    [ $bad -eq 0 ]
    ;;
  parallel)
    # ★ P4-05（2026-12-03）：并行派发 N 轮。生成 N 份 BRIEF + 派发协议文档。
    #   子代理并行执行由 orchestrator 用 subagent 工具派发（本脚本不能启动 harness subagent）。
    N=$PARALLEL
    log "并行派发 $N 轮（ROUND $START..$((START+N-1))）"
    for i in $(seq 0 $((N-1))); do gen_brief $((START+i)); done
    proto="$AUDIT/PARALLEL_DISPATCH.md"
    {
      echo "# 并行派发协议（P4-05，2026-12-03）"
      echo
      echo "orchestrator 用 \`subagent\` 工具把以下 $N 份任务书**并行**派给 $N 个 subagent"
      echo "（每槽位一份 BRIEF_XX.md，互不重叠域）。"
      echo
      echo "| 槽位 | 任务书 | 轮次 |"
      echo "|---|---|---|"
      for i in $(seq 0 $((N-1))); do
        r=$((START+i))
        echo "| $((i+1)) | BRIEF_$(printf '%02d' $r).md | ROUND $(printf '%02d' $r) |"
      done
      echo
      echo "**并行纪律**（AUDIT_CHECKLIST E）：每槽位独立域视角、不硬凑、撤回计入、"
      echo "P0 只给精确实测。产出写 ROUND_XX.md。"
      echo
      echo "**诚实边界**：并行规模克制（本地有限 subagent，非 MiniMax 2000 量级）；"
      echo '本协议验证"并行化结构"（≥2 轮并行），不做 99 轮全并行。'
    } > "$proto"
    log "派发协议: $proto"
    log "派发：subagent 工具 × $N（BRIEF_$(printf '%02d' $START)..BRIEF_$(printf '%02d' $((START+N-1)))）"
    ;;
  run)
    log "生成 $ROUNDS 轮任务书（每轮 $PER 候选）→ $AUDIT"
    for r in $(seq "$START" "$ROUNDS"); do gen_brief "$r"; done
    log "任务书已就绪。用 opencode subagent 逐轮执行 BRIEF_XX.md，产出 ROUND_XX.md。"
    log "进度: bash $0 --status ; 校验: bash $0 --verify"
    ;;
esac
