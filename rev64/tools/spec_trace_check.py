#!/usr/bin/env python3
"""spec_trace_check.py — 规格↔实现 双向一致性门禁（SDD 落地判据）。

问题背景（用户 2026-11-28 指正"你的正向也没做好"）：
  旧 `SPEC_HUMAN_PLAY.md §13 追溯矩阵` 只是文档里的一张表，**没人校验**：
  - 表里写错/写不存在的测试函数名 → 照样全绿（假绿）；
  - 代码里新增/删除测试 → 矩阵不更新 → 漂移无人发现；
  - 规格条款与实现语义不符（如 §9.2 旧扁平表 vs 实现材料表）→ 无任何机制发现。

本门禁做四件事（全部机器判定，不靠人读）：
  ① 矩阵里的每个测试锚点必须在源码中**真实存在**（grep 函数名）——堵假绿；
  ② 源码中每个 `#[test]` 函数必须在矩阵里被引用——堵漂移（可选白名单豁免）；
  ③ 规格中出现的"条款 ID"必须在矩阵里有行——堵规格无覆盖；
  ④ 规格正文出现的**过时数值表**检测（已知历史陷阱：§9.2 旧扁平表 +1000/900/800/700）。

退出码：0 = 一致；1 = 不一致（列出全部问题）；2 = 环境缺失（文件不在）。
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DOC = ROOT / "rev64/forward/docs_rs/SPEC_HUMAN_PLAY.md"
# 规则层规格正本（原文驱动）：SPEC_RULES.md
RULES_DOC = ROOT / "rev64/forward/docs_rs/SPEC_RULES.md"
SRC = ROOT / "rev64/forward/src_rs_rust"

# §13 追溯矩阵表格的表头标记
MATRIX_HEAD = "## 13. 追溯矩阵"
MATRIX_COL_SPEC = "规格条目"
MATRIX_COL_TEST = "Rust 测试锚点"

# 豁免：这些测试是工具/临时性质，不必进规格追溯矩阵
TEST_EXEMPT_PATTERNS = [
    r"^dbg_",          # 临时诊断
    r"^tmp_",
    r"^ignore_",
]

# ★ 反向追溯（"源码测试必须在矩阵被引用"）只对【规格相关模块】强制：
#   规格描述的是规则/AI/存档/事件/UI 状态机/棋盘几何这些业务面；
#   渲染管线内部（render/quad、asset 打包）、字符串表、模糊测试等属实现细节，
#   强制进矩阵只会把矩阵撑成噪声，反而掩盖真正的漏项。
#   规则：这些模块里的测试必须被矩阵引用；其他模块豁免。
TRACE_REQUIRED_MODULES = {
    "src/rules.rs",
    "src/board.rs",
    "src/state.rs",
    "src/ai.rs",
    "src/save.rs",
    "src/evt.rs",
    "src/ui.rs",
    "src/gametest.rs",
    "src/rprobe.rs",
    "src/evtest.rs",
    "tests/ai_behavior_probe.rs",
    "tests/ai_intelligence.rs",
    "tests/ai_pick_decision_check.rs",
    "tests/rule_probe_bridge.rs",
    "tests/board_conservation.rs",
}


def parse_matrix(text: str) -> list[tuple[str, list[str]]]:
    """解析 §13 表格 → [(规格条目, [测试函数名...])]

    锚点写法：`rules::move_legal_adjacent` / `move_legal_turn_gate` / `settle_*`
    —— 支持 `*` 通配（匹配同模块前缀的多个测试）。
    """
    if MATRIX_HEAD not in text:
        return []
    tail = text.split(MATRIX_HEAD, 1)[1]
    rows = []
    for line in tail.splitlines():
        line = line.strip()
        if not line.startswith("|"):
            if rows:
                break  # 表格结束
            continue
        if MATRIX_COL_SPEC in line or MATRIX_COL_TEST in line:
            continue  # 表头
        if set(line.replace("|", "").strip()) <= set("-: "):
            continue  # 分隔行
        cols = [c.strip() for c in line.strip("|").split("|")]
        if len(cols) < 2:
            continue
        spec, tests = cols[0], cols[1]
        names = re.findall(r"`([^`]+)`", tests)
        # 形如 `rules::move_legal_adjacent` / `move_legal_turn_gate`（第二个无模块前缀）
        flat = []
        for n in names:
            parts = n.split("::")
            flat.append(parts[-1])
        rows.append((spec, flat))
    return rows


def expand_anchor(anchor: str, tests: dict[str, str]) -> list[str]:
    """锚点 → 实际测试名列表。支持 `settle_*` 通配。"""
    if "*" in anchor:
        prefix = anchor.rstrip("*")
        return sorted(fn for fn in tests if fn.startswith(prefix))
    return [anchor] if anchor in tests else []


def collect_test_fns() -> dict[str, str]:
    """源码中所有 #[test] 函数名 → 所在文件相对路径"""
    out: dict[str, str] = {}
    for p in sorted(SRC.rglob("*.rs")):
        try:
            text = p.read_text(encoding="utf-8")
        except Exception:
            continue
        for m in re.finditer(r"#\[test\]\s*(?:#\[[^\]]*\]\s*)*fn\s+([A-Za-z_][A-Za-z0-9_]*)", text):
            out[m.group(1)] = str(p.relative_to(ROOT))
    return out


def raw_anchors(text: str) -> list[str]:
    """反引号内**原始**引用（含模块/枚举前缀，如 `rules::move_legal`、`Ev::Dead`）。"""
    return re.findall(r"`([A-Za-z_][A-Za-z0-9_:]*)`", text)


def anchors_in(text: str) -> list[str]:
    """提取反引号内的判据锚点，归一化到末段（支持 `module::fn`）。

    ★ P1 审计 F-P0-1（2026-12-03）：旧正则 `[A-Za-z0-9_]*` 不含 ':'，对 `board::rail`
      这种 `module::fn` 判据**永不匹配**（捕获=[]）→ 锚点存在性检查"判据空转"，
      幽灵锚点必然漏网。修复：字符类加 ':'，并把捕获值归一化到 `::` 末段
      （`tests` 集合键为裸函数名，如 `rail` / `settle_eat`）。
    """
    return [a.split("::")[-1] for a in raw_anchors(text)]


# 规格条款的"实现位置"列可引用的**生产函数**（非测试）——白名单。
# 目的：条款行里出现的函数名，要么是真实判据（#[test]），要么是白名单内的生产函数，
#       否则规格可以写一个不存在的名字糊弄过去。
PRODUCTION_FNS = {
    # board.rs
    "is_rail", "is_camp", "is_base", "is_road_step", "cell_index", "cell_row", "cell_col",
    "rail_edge_h", "rail_edge_v",  # ★ P1 审计 F-P1-3：真实生产函数，此前缺失致误报
    # rules.rs
    "move_legal", "can_move", "can_move_any", "try_move", "can_flip", "flip",
    "side_stalemated", "side_has_normal", "on_draw", "on_stalemate", "validate_layout",
    "rail_path_engineer", "rail_path_straight",  # ★ F-P1-3 真实生产函数
    "on_flag_capture", "stalemate_after", "death_detail",  # ★ F-P1-3 真实生产函数
    "setup_ming",  # ★ F-P1-3 规则用例 helper（非 #[test]，rules.rs:981）
    # state.rs
    "rank_of", "mobile_count", "draw_pressure", "undo_restore",
    # ai.rs
    "material", "evaluate", "ai_score", "exchange_adjust", "ai_pick", "search_pick",
    "root_draw_bonus", "pst_position", "advance_bonus", "mine_progress",
    "gen_moves",  # ★ F-P1-3 真实生产函数（ai.rs:1950）
    # jni.rs
    "record_death_log",  # ★ F-P1-3 真实生产函数（jni.rs:354）
    # 常量
    "DRAW_MOVES_SINCE_EAT", "DRAW_TOTAL_MOVES", "MODE_FLIP", "MODE_LAY",
    "RANK_FLAG", "RANK_MINE", "RANK_BOMB", "RANK_WORKER",
    # gametest.rs
    "init_from_layout_30", "make_flip_layout", "make_default_layout",
    # 开关字段
    "mode", "cfg", "mines_cleared", "turn", "revealed",
}


def check_rules_spec(tests: dict[str, str]) -> list[str]:
    """SPEC_RULES.md 校验：
    ① 每条款的**判据列**引用的名字必须是真实 `#[test]` 函数（规格不许写虚的）；
    ② 条款行的状态列首字符必须是 ✅⚠️❌❓ 之一（防拼错导致统计失效）；
    ③ 待裁决 R-xx 行必须有"建议"列内容。
    """
    problems: list[str] = []
    if not RULES_DOC.exists():
        return [f"规格正本缺失: {RULES_DOC.relative_to(ROOT)}"]
    text = RULES_DOC.read_text(encoding="utf-8")

    # 表格行：| ID | 条款 | 实现位置 | 判据 | 状态 |
    for ln_no, line in enumerate(text.splitlines(), 1):
        stripped = line.strip()
        if not stripped.startswith("|"):
            continue
        cells = [c.strip() for c in stripped.strip("|").split("|")]
        # 表头/分隔行跳过
        if not cells or set(cells[0]) <= set("-: "):
            continue
        if "ID" in cells[0] or cells[0].startswith("---"):
            continue
        # 找"判据"列：含反引号函数名、且不是"实现位置"列的最后一列
        # 约定：判据列 = 倒数第二列；状态列 = 最后一列
        if len(cells) < 4:
            continue
        is_pending = cells[0].startswith("R-")
        # R-xx（待裁决）表：列 = ID | 事项 | 原文状况 | 实测证据 | 建议（无状态列）
        if is_pending:
            if len(cells) >= 5 and not cells[-1]:
                problems.append(
                    f"③ 待裁决条目缺建议列: {RULES_DOC.relative_to(ROOT)}:{ln_no} → {cells[0]}"
                )
            continue
        status_col = cells[-1]
        judge_col = cells[-2]
        is_rule_row = bool(re.match(r"^[BLCFMWS]-\d{2}$", cells[0]))
        if not is_rule_row:
            continue
        # ② 状态列首字符
        if status_col and status_col[0] not in "✅⚠️❌❓":
            problems.append(
                f"② 规格条款状态标记非法: {RULES_DOC.relative_to(ROOT)}:{ln_no} → {status_col[:30]}"
            )
        # ① 判据列锚点必须真实存在（★ F-P0-1：用 anchors_in 归一化，模块前缀也能匹配）
        for a in anchors_in(judge_col):
            if a not in tests:
                problems.append(
                    f"① 规格条款引用不存在的判据: {RULES_DOC.relative_to(ROOT)}:{ln_no} → {a}"
                )
        # ①c 行为完整性（ROUND_43/PIPELINE §四.4）：条款声明【行为:N】时，判据列去重锚点数
        #    必须 ≥ N。spec_trace 只查判据存在不查行为覆盖（工兵滑行吃子/死亡日志漏网根因），
        #    本检查强制"每个可观察行为 → 独立判据"，防止判据存在但行为漏测。
        beh = re.search(r"【行为:(\d+)】", cells[1])
        if beh:
            n_beh = int(beh.group(1))
            anchors = set(anchors_in(judge_col))
            if len(anchors) < n_beh:
                problems.append(
                    f"①c 行为完整性不足: {RULES_DOC.relative_to(ROOT)}:{ln_no} → "
                    f"{cells[0]} 声明 {n_beh} 行为但判据列仅 {len(anchors)} 锚点"
                )
        # ①b 条款行里**任何**反引号函数名都必须是真实存在的（实现列写的生产函数也算），
        #    否则规格可以拿"看起来像测试名"的东西糊弄。
        #    ★ F-P2-5：`Ev::Dead` 是事件枚举变体（非函数）——`Ev::` 前缀引用豁免。
        for col in cells[:-1]:
            for raw in raw_anchors(col):
                if raw.startswith("Ev::"):
                    continue  # 事件枚举变体（Ev::Move/Eat/...），非函数
                a = raw.split("::")[-1]
                if a not in tests and a not in PRODUCTION_FNS:
                    problems.append(
                        f"① 规格条款引用既非判据也非生产函数: "
                        f"{RULES_DOC.relative_to(ROOT)}:{ln_no} → {a}"
                    )
    # ⑥ 状态统计 + 待裁决项可见性：❓（原文未定义）条款必须同时登记到 §4 待裁决表，
    #    否则就是"知道没依据却悄悄实现"——SDD 禁止这种灰区。
    if RULES_DOC.exists():
        rtext = RULES_DOC.read_text(encoding="utf-8")
        pending_ids = set(re.findall(r"^\|\s*(R-\d{2})\s*\|", rtext, re.M))
        for ln_no, line in enumerate(rtext.splitlines(), 1):
            stripped = line.strip()
            if not stripped.startswith("|"):
                continue
            cells = [c.strip() for c in stripped.strip("|").split("|")]
            if len(cells) < 3:
                continue
            if not re.match(r"^[BLCFMWS]-\d{2}$", cells[0]):
                continue
            if cells[-1].startswith("❓"):
                refs = set(re.findall(r"R-\d{2}", cells[-1]))
                if not refs:
                    problems.append(
                        f"④ 原文未定义(❓)条款未登记待裁决项: {RULES_DOC.relative_to(ROOT)}:{ln_no} → {cells[0]}"
                    )
                for r in refs:
                    if r not in pending_ids:
                        problems.append(
                            f"④ 条款引用不存在的待裁决项: {RULES_DOC.relative_to(ROOT)}:{ln_no} → {r}"
                        )
        # ★ P1 审计 F-P2-4：旧统计对"任何以 | 开头且含 '| ✅' 的行"计数，会把 §0 状态机
        #   图例行（SPEC_RULES.md:17-22，状态在首格）各计 1 次 → 数字失真（✅53 实为 52 等）。
        #   修复：只统计规则条款行（首格匹配 ^[BLCFMWS]-\d{2}$），状态取末格首字符。
        stat = {"✅": 0, "⚠️": 0, "❌": 0, "❓": 0}
        for line in rtext.splitlines():
            stripped = line.strip()
            if not stripped.startswith("|"):
                continue
            cells = [c.strip() for c in stripped.strip("|").split("|")]
            if not cells or not re.match(r"^[BLCFMWS]-\d{2}$", cells[0]):
                continue
            if cells[-1] and cells[-1][0] in stat:
                stat[cells[-1][0]] += 1
        print(
            f"规则正本条款状态: ✅{stat['✅']} ⚠️{stat['⚠️']} ❌{stat['❌']} ❓{stat['❓']}"
            f" | 待裁决登记 {len(pending_ids)} 项"
        )
    return problems


def main() -> int:
    if not DOC.exists() or not SRC.exists():
        print("环境缺失：SPEC_HUMAN_PLAY.md 或 src_rs_rust 不存在")
        return 2
    text = DOC.read_text(encoding="utf-8")
    rows = parse_matrix(text)
    if not rows:
        print("✗ §13 追溯矩阵未找到或格式异常")
        return 1
    tests = collect_test_fns()
    referenced: set[str] = set()
    problems: list[str] = []

    # ① 矩阵锚点必须真实存在（支持 `settle_*` 通配）
    for spec, names in rows:
        for n in names:
            hit = expand_anchor(n, tests)
            if not hit:
                problems.append(f"① 矩阵引用不存在的测试: [{spec}] → {n}（源码中无匹配 #[test]）")
            referenced.update(hit)

    # ② 规格相关模块的测试必须在矩阵被引用（其他模块豁免）
    for fn, path in tests.items():
        if fn in referenced:
            continue
        if any(re.search(pat, fn) for pat in TEST_EXEMPT_PATTERNS):
            continue
        if path not in TRACE_REQUIRED_MODULES:
            continue
        problems.append(f"② 规格相关模块测试未被追溯引用: {fn}（{path}）")

    # ③ 规格章节标题必须在矩阵有对应行
    spec_secs = set()
    for m in re.finditer(r"^#{2,3}\s+([0-9]+(?:\.[0-9]+)*)\s", text, re.M):
        sec = m.group(1)
        if sec.split(".")[0] in {"13"}:
            continue  # 追溯矩阵自身
        spec_secs.add(sec)
    matrix_secs = set()
    for spec, _ in rows:
        for m in re.finditer(r"§([0-9]+(?:\.[0-9]+)*)", spec):
            matrix_secs.add(m.group(1))
    missing = sorted(spec_secs - matrix_secs, key=lambda s: [int(x) for x in s.split(".")])
    for s in missing:
        problems.append(f"③ 规格章节无追溯行: §{s}")

    # ④ 已知过时数值表残留（历史陷阱：§9.2 旧扁平表）
    stale = []
    for pat, why in [
        (r"^\+\s*1000\s+吃子", "§9.2 旧扁平表 +1000（实现已是材料感知表）"),
        (r"^\+\s*900\s+同级互毁", "§9.2 旧扁平表 +900"),
        (r"^\+\s*800\s+炸弹同归", "§9.2 旧扁平表 +800"),
        (r"^\+\s*700\s+工兵挖雷", "§9.2 旧扁平表 +700"),
    ]:
        for m in re.finditer(pat, text, re.M):
            stale.append(f"④ {why}：行 {text[: m.start()].count(chr(10)) + 1}")
    problems.extend(stale)

    problems.extend(check_rules_spec(tests))

    print(f"规格: {DOC.relative_to(ROOT)}")
    print(f"规则正本: {RULES_DOC.relative_to(ROOT)}" if RULES_DOC.exists() else "规则正本: 缺失")
    print(f"矩阵行: {len(rows)}   源码 #[test]: {len(tests)}   已引用: {len(referenced)}")
    if problems:
        print(f"\n✗ 规格↔实现不一致：{len(problems)} 项")
        for p in problems:
            print("   ", p)
        return 1
    print("\n✓ 规格↔实现双向一致（锚点全部存在 / 测试全部被追溯 / 章节全覆盖 / 无过时数值表）")
    return 0


if __name__ == "__main__":
    sys.exit(main())
