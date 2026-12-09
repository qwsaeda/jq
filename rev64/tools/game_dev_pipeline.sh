#!/usr/bin/env bash
# game_dev_pipeline.sh — 新军棋（com.qwsaeda.junqirs）标准游戏开发流程驱动
#
# 用"游戏开发流程"推动正向开发：需求/设计冻结 → 编译 → 行为对齐 → UI/几何 → 打包 → 设备验收 → 对抗审计 → 渗透。
# 每阶段 = 一条命令 + 一组判据 + 失败即停 + 产出落盘。不散着改代码，流程驱动。
#
# 用法:
#   bash rev64/tools/game_dev_pipeline.sh              # 跑全流程 G0-G7
#   bash rev64/tools/game_dev_pipeline.sh --stage G2   # 只跑某阶段
#   bash rev64/tools/game_dev_pipeline.sh --to G5      # 跑到某阶段（含）
#   bash rev64/tools/game_dev_pipeline.sh --no-device  # 跳过 G5 设备段
#   bash rev64/tools/game_dev_pipeline.sh --device 10.0.182.152:5555
# rc: 0=全 PASS / 1=有 FAIL / 3=PENDING（设备离线等非代码问题）
set -uo pipefail
WS=/disk/workspaces/jq
TOOLS=$WS/rev64/tools
export PATH="$HOME/.cargo/bin:$PATH"

STAGE=""; TO_STAGE=""; NO_DEVICE=0; DEV=10.0.182.152:5555
while [ $# -gt 0 ]; do
  case "$1" in
    --stage) STAGE=$2; shift 2;;
    --to) TO_STAGE=$2; shift 2;;
    --no-device) NO_DEVICE=1; shift;;
    --device) DEV=$2; shift 2;;
    *) echo "未知参数: $1"; exit 2;;
  esac
done
# ★ ROUND_06 D2-02 修复：单阶段运行不能覆盖全量报告——单阶段写到带后缀文件（参数解析后赋值）
if [ -n "$STAGE" ] || [ -n "$TO_STAGE" ]; then
  REPORT=$WS/rev64/forward/audit/GATE_REPORT_${STAGE:-to${TO_STAGE}}.md
else
  REPORT=$WS/rev64/forward/audit/GATE_REPORT.md
fi

RESULTS=()   # "Gx:PASS/FAIL/PENDING:备注"
log(){ echo "[game_dev] $*"; }
run_gate(){
  local id=$1 name=$2; shift 2
  log "=== $id $name ==="
  if "$@" >/tmp/gdp_${id}.log 2>&1; then
    log "PASS $id $name"; RESULTS+=("$id:PASS:$name")
    return 0
  else
    local rc=$?
    # ★ ROUND_06 D2-03 修复：rc=3 = PENDING（工具缺失/设备离线），与 G5 口径统一，不冒充 FAIL
    if [ $rc -eq 3 ]; then
      log "PENDING $id $name (rc=3)"; RESULTS+=("$id:PENDING:$name(rc=3)")
      return 0   # PENDING 不置 fail，但记录到 RESULTS（最终判定会区分）
    fi
    # ★ ROUND_09 D2-N1 修复：诊断读真实 _full.log（wrapper .log 只有函数自身 echo，几乎为空）
    log "FAIL $id $name (rc=$rc)"; tail -12 /tmp/gdp_${id}_full.log 2>/dev/null || tail -8 /tmp/gdp_${id}.log
    RESULTS+=("$id:FAIL:$name(rc=$rc)")
    return 1
  fi
}

# G0 需求/设计冻结：业务文档 + 自主设计规范 + 资料索引存在且非空
gate_G0(){
  local ok=0
  for f in \
    rev64/forward/docs_rs/SPEC_HUMAN_PLAY.md \
    rev64/forward/docs_rs/SPEC_BUSINESS.md \
    rev64/forward/docs_rs/GAME_DEV_GUIDELINE.md \
    rev64/forward/docs_rs/UI_AUTONOMOUS_DESIGN.md \
    rev64/forward/docs_rs/SPEC_RULES.md \
    rev64/forward/docs_rs/SDD_WORKFLOW.md \
    rev64/forward/docs_rs/INDEX_FORWARD.md; do
    [ -s "$WS/$f" ] || { echo "缺文档: $f"; ok=1; }
  done
  # ★ ROUND_17 P1-1：挂正向纯净度门禁（G0 是需求/设计冻结，正适合检查"文档/代码不依赖逆向"）
  python3 $TOOLS/forward_purity_check.py || { echo "正向纯净度 FAIL（逆向资料不得影响正向开发）"; ok=1; }
  # ★ 2026-12-07：挂 UI 出处溯源门禁（用户"所有UI都要有出处和证明"）。
  #   防"无出处元素"回流：每个弹窗/皮肤/图集必须在 UI_SOURCE_TRACE.md 有出处或诚实边界。
  python3 $TOOLS/ui_source_check.py || { echo "UI 出处溯源 FAIL（有无出处元素，见 UI_SOURCE_TRACE.md）"; ok=1; }
  # ★ 2026-11-26：挂全仓逆向纯净度门禁（结构层：逆向产物/工具回流 + 悬空引用）。
  #   forward_purity 只扫正向代码/文档，对 tools/ 根脚本/顶层逆向报告/已删工具的死调用不可见。
  python3 $TOOLS/reverse_purity_check.py || { echo "全仓逆向纯净度 FAIL（逆向资料回流或悬空引用）"; ok=1; }
  # ★ ROUND_36 SDD 落地：规格↔实现**双向**一致性门禁。
  #   为什么放 G0（需求/设计冻结）：SDD 的核心是"规格驱动"，若规格与实现漂移，
  #   后面所有门禁（G1 编译 / G2 行为对齐 / G5 设备验收）都在给漂移的实现背书——
  #   这正是用户 2026-11-28 指正"你的正向也没做好"的机制性根因：
  #   旧追溯矩阵只是文档里的一张表，没人校验 → 矩阵写虚的照样全绿。
  #   机器判定：① 追溯矩阵锚点必须真实存在 ② 规格相关模块的测试必须被追溯
  #   ③ 规格章节必须有追溯行 ④ 规则正本(SPEC_RULES.md)每条款判据必须真实存在
  #   ⑤ 规格正本里的过时数值表残留检测。
  python3 $TOOLS/spec_trace_check.py || { echo "规格↔实现一致性 FAIL（规格漂移，见上）"; ok=1; }
  return $ok
}
# G1 编译门禁（rust_all 的 [1][2][3]）
gate_G1(){ bash $TOOLS/rust_all.sh --quick >/tmp/gdp_G1_full.log 2>&1; }
# G2 行为对齐（rust_all 的 [4] 系列，非 quick）
gate_G2(){
  bash $TOOLS/rust_all.sh >/tmp/gdp_G2_full.log 2>&1 || return 1
  # ★ 2026-12-09：规则符合性证据（原文条款→SDD 映射→测试实测，见 BUSINESS_RULES_SDD §1.1）。
  #   条款改坏 / SDD 引用悬空测试名 → 非 0 → G2 FAIL。
  export PATH="$HOME/.cargo/bin:$PATH"
  python3 $TOOLS/rules_conformance_report.py >>/tmp/gdp_G2_full.log 2>&1
}
# G3 UI/几何门禁
gate_G3(){
  cd "$WS/rev64/forward/src_rs_rust" || return 1
  export PATH="$HOME/.cargo/bin:$PATH"
  # ★ ROUND_10 D2-N1：所有子步输出统一进 _full.log，供 run_gate FAIL 分支诊断
  #   （ROUND_09 改 FAIL 读 _full.log，但 G3 从不写它 → 失败零根因）
  : >/tmp/gdp_G3_full.log
  cargo run --release --example render_ui >>/tmp/gdp_G3_full.log 2>&1 || return 1
  # ★ 端到端流程门（ROUND_08 新增）：菜单→难度→开局→走子→终局→重开 + 退出确认
  cargo run --release --example flow_test >/tmp/gdp_G3_flow.log 2>&1 || {
    cat /tmp/gdp_G3_flow.log >>/tmp/gdp_G3_full.log; return 1; }
  python3 $TOOLS/ui_offline_check.py >/tmp/gdp_G3_ui.log 2>&1 || { cat /tmp/gdp_G3_ui.log >>/tmp/gdp_G3_full.log; return 1; }
  python3 $TOOLS/ui_color_check.py >>/tmp/gdp_G3_ui.log 2>&1 || { cat /tmp/gdp_G3_ui.log >>/tmp/gdp_G3_full.log; return 1; }
  python3 $TOOLS/geometry_const_check.py >>/tmp/gdp_G3_ui.log 2>&1 || { cat /tmp/gdp_G3_ui.log >>/tmp/gdp_G3_full.log; return 1; }
  # ★ ROUND_36 SDD：铁路拓扑像素判据——board.rs 的铁路声明必须与运行时原版底图一致。
  #   取错图（d095_aligned.png）曾导致 col2 被误判为纵向铁路，非工兵可竖直滑行（原版不允许）。
  python3 $TOOLS/board_rail_probe.py --check >>/tmp/gdp_G3_ui.log 2>&1 || { cat /tmp/gdp_G3_ui.log >>/tmp/gdp_G3_full.log; return 1; }
  python3 $TOOLS/layout_align_check.py --baseline >>/tmp/gdp_G3_ui.log 2>&1 || { cat /tmp/gdp_G3_ui.log >>/tmp/gdp_G3_full.log; return 1; }
  # ★ 用户 2026-11-24 指正"声音设置UI是屎UI"后新增：界面控件对账门禁——
  #   把原版 datah XML（业务第一手）的控件清单与正向实现逐控件比对，
  #   抓「控件名不符 / 原版带字而我用自烘焙 / Slider 画成色块 / 空实现」四类自创 UI。
  #   此前所有 UI 判据都是几何自证（我的实现 == 我的常量），从不断言我的常量 == 原版控件。
  python3 $TOOLS/ui_control_audit.py >/tmp/gdp_G3_uictrl.log 2>&1
  local uictrl_rc=$?
  cat /tmp/gdp_G3_uictrl.log >>/tmp/gdp_G3_full.log
  if [ $uictrl_rc -ne 0 ]; then
    echo "★ 界面控件对账 FAIL（原版 datah 控件清单 vs 正向实现 有差异，见日志）"
    return 1
  fi
  cat /tmp/gdp_G3_ui.log >>/tmp/gdp_G3_full.log
  return 0
}
# G4 打包交付（编译→注入→STORE→zipalign→双签→装机→对账）
gate_G4(){
  # ★ ROUND_12 D6-N1 修复：rebuild 失败（如设备离线装机失败 exit 1）时 APK 其实已产出，
  #   哈希基准仍须同步——旧版 `|| return $?` 提前返回导致 sync 永不执行 → 基准陈旧。
  #   现无论 rebuild rc 如何都先 sync（APK 存在即同步），最后再返回 rebuild 的失败信号。
  bash $TOOLS/rebuild_rust_apk.sh >/tmp/gdp_G4_full.log 2>&1
  local rebuild_rc=$?
  # ★ ROUND_10 D6-N1 根治：打包后自动回写哈希基准（MANIFEST/INDEX_FORWARD），
  #   否则每次 rebuild 产物哈希变更 → 三文档基准陈旧、设备侧三方核对口径失效。
  #   sync 脚本内部有 APK 存在性检查，APK 缺失时自身 rc=2（不会误同步）。
  python3 $TOOLS/sync_rust_hash_baseline.py >>/tmp/gdp_G4_full.log 2>&1
  local sync_rc=$?
  if [ $sync_rc -ne 0 ]; then
    echo "哈希基准同步失败 rc=$sync_rc（文档格式失配？）"; tail -5 /tmp/gdp_G4_full.log
    return $sync_rc
  fi
  # ★ ROUND_12 D8-N1 提交级门禁：sync 后校验三处一致（实算=MANIFEST=INDEX），
  #   防 git add 早于同步的时序竞态混入不一致基准（82a00fff 实证）。
  python3 $TOOLS/hash_baseline_consistency_check.py >>/tmp/gdp_G4_full.log 2>&1
  local check_rc=$?
  if [ $check_rc -ne 0 ]; then
    echo "哈希基准一致性门禁 FAIL rc=$check_rc"; tail -6 /tmp/gdp_G4_full.log
    return $check_rc
  fi
  return $rebuild_rc
}
# G5 设备验收（MuMu 五判据）
gate_G5(){
  DEV="$DEV" bash $TOOLS/rust_all.sh --device >/tmp/gdp_G5_full.log 2>&1 || return $?
  # ★ 用户 2026-11-24 质问"E2E测试了没有"：补真实触摸路径判据——
  #   暗棋单击即翻 / 明棋切换 / 重进。之前只验 input tap 属性注入 + 纯状态机，
  #   从没验"点一下就翻"的用户实际路径（旧版要点两次 + 点A翻B）。
  bash $TOOLS/e2e_touch_check.sh "$DEV" >/tmp/gdp_G5_e2e.log 2>&1
  local erc=$?
  tail -12 /tmp/gdp_G5_e2e.log >>/tmp/gdp_G5_full.log
  return $erc
}
# G6 对抗审计（一轮，产出 ROUND_XX，不自动修——修是回路）
gate_G6(){
  # ★ ROUND_06 D2-01 修复：旧版吞 rc + 无条件 return 0 = 恒 PASS 假绿。
  #   查审计脚本真退出码；任务书生成成功只证明"任务书就绪"（审计由子代理执行），
  #   校验 BRIEF 文件确实生成，否则 FAIL。
  # ★ ROUND_26 D2-03/D8-01：next 计算 + BRIEF 生成是"读最大轮号+1→写"两段，两个并行 G6
  #   实例可算出同一 next 互相覆盖 BRIEF。用 flock 串行化整段（锁文件在 /tmp，防跨进程竞态）。
  #   单实例流水线不受影响（锁即时获得）；并行实例第二个会等第一个完成再算 next（跳号不冲突）。
  local glock=/tmp/gdp_g6_next.lock
  exec 9>"$glock"
  flock 9
  local last=$(ls $WS/rev64/forward/audit/pipeline/ROUND_*.md 2>/dev/null | grep -oE 'ROUND_[0-9]+' | grep -oE '[0-9]+' | sort -n | tail -1)
  # ★ 前导0八进制陷阱：ROUND_08 的 "08" 在 $(()) 里是非法八进制 → 用 10# 强制十进制
  local next=$(( 10#${last:-0} + 1 ))
  bash $TOOLS/adversarial_audit_pipeline.sh --round $next --per-round 100 >/tmp/gdp_G6_full.log 2>&1
  local rc=$?
  [ $rc -eq 0 ] || { echo "审计任务书生成失败 rc=$rc"; tail -5 /tmp/gdp_G6_full.log; return 1; }
  local brief="$WS/rev64/forward/audit/pipeline/BRIEF_$(printf '%02d' $next).md"
  [ -s "$brief" ] || { echo "任务书未生成: $brief"; return 1; }
  echo "审计任务书 BRIEF_$(printf '%02d' $next) 已生成并校验；子代理执行后产出 ROUND_$(printf '%02d' $next).md"
  flock -u 9
  return 0
}
# G7 渗透（fuzz_all quick）
gate_G7(){ bash $TOOLS/fuzz_all.sh --quick >/tmp/gdp_G7_full.log 2>&1; }

write_report(){
  {
    echo "# 游戏开发流程门禁报告（game_dev_pipeline.sh）"
    echo "> 生成: $(date '+%Y-%m-%d %H:%M:%S') / 设备: $DEV"
    echo
    echo "| 阶段 | 结果 | 内容 |"
    echo "|---|---|---|"
    for r in "${RESULTS[@]}"; do
      IFS=: read -r id st name <<< "$r"
      echo "| $id | $st | $name |"
    done
    echo
    echo "## 阶段定义"
    echo "- G0 需求/设计冻结：业务文档+自主设计规范+资料索引存在且非空"
    echo "- G1 编译门禁：cargo test + clippy 0警 + android so 0警 + 14 JNI 符号"
    echo "- G2 行为对齐：rprobe 34case + ai_score + ai_pick + 魔数收敛门禁（逆向对照已移除）"
    echo "- G3 UI/几何门禁：render_ui + flow_test(端到端流程) + ui_offline + ui_color + ui_icon_pos(自洽) + geometry_const + layout_align"
    echo "- G4 打包交付：rebuild_rust_apk（编译→注入→STORE→zipalign→双签→装机→对账）"
    echo "- G5 设备验收：MuMu 五判据（装/出屏/走子/退出/重进）"
    echo "- G6 对抗审计：生成下一轮任务书（子代理执行→台账→父会话核验→回路修复）"
    echo "- G7 渗透：fuzz_all --quick（正向渗透 A 段）"
    echo
    echo "## 回路（失败即触发）"
    echo "G1/G2/G3 FAIL → 定位修复 → 重跑该阶段；G4 FAIL → 查打包链；"
    echo "G5 FAIL → 回 G1-G3；G6 真问题 → 修复回路 → 全流程重跑；G7 FAIL → 白盒定位修复。"
  } > "$REPORT"
  log "报告: $REPORT"
}

# 执行
should_run(){
  local id=$1
  [ -z "$STAGE" ] && [ -z "$TO_STAGE" ] && return 0
  [ -n "$STAGE" ] && [ "$STAGE" = "$id" ] && return 0
  [ -n "$TO_STAGE" ] && { local a=${id#G}; local b=${TO_STAGE#G}; [ "$a" -le "$b" ]; } && return 0
  return 1
}

fail=0
should_run G0 && { run_gate G0 "需求设计冻结" gate_G0 || fail=1; }
should_run G1 && { run_gate G1 "编译门禁" gate_G1 || fail=1; }
should_run G2 && { run_gate G2 "行为对齐" gate_G2 || fail=1; }
should_run G3 && { run_gate G3 "UI几何门禁" gate_G3 || fail=1; }
should_run G4 && { run_gate G4 "打包交付" gate_G4 || fail=1; }
if should_run G5; then
  if [ $NO_DEVICE -eq 1 ]; then
    # ★ ROUND_07 D2-N1 修复：用户主动 --no-device 是 SKIP 非 PENDING——不该让全流程 exit 3
    RESULTS+=("G5:SKIP:设备段跳过(--no-device)")
  else
    gate_G5; grc=$?
    if [ $grc -eq 3 ]; then RESULTS+=("G5:PENDING:设备离线(非FAIL)");
    elif [ $grc -eq 0 ]; then RESULTS+=("G5:PASS:设备验收五判据"); log "PASS G5 设备验收";
    else RESULTS+=("G5:FAIL:设备验收(rc=$grc)"); fail=1; fi
  fi
fi
should_run G6 && { run_gate G6 "对抗审计任务书" gate_G6 || fail=1; }
should_run G7 && { run_gate G7 "渗透门禁" gate_G7 || fail=1; }

write_report
# ★ ROUND_06 D2-03：有 PENDING 时不报"全流程 PASS"——rc=3 区分（设备离线/工具缺失非代码问题）
pending=0
for r in "${RESULTS[@]}"; do case "$r" in *:PENDING:*) pending=$((pending+1));; esac; done
if [ $fail -ne 0 ]; then log "判定: FAIL（见 $REPORT）"; exit 1;
elif [ $pending -gt 0 ]; then log "判定: PENDING（$pending 阶段未验，非 FAIL；见 $REPORT）"; exit 3;
else log "判定: 全流程 PASS（见 $REPORT）"; exit 0; fi
