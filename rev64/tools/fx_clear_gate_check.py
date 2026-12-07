#!/usr/bin/env python3
"""★ ROUND_52d 门禁：走子动画/事件 FX 残留清除的可复现定位门禁。

背景：MOVE_ANIM（asset.rs）与 G_FX_*（jni.rs android_impl）都是"最近一次事件"的
语义快照，只在事件打点时写、从不显式清。任何非走子棋盘变更（悔棋/重开/新局/读档/
复盘恢复）必须使二者失效，否则窗口期内渲染残留移动子/光圈/翻棋动画（ROUND_52d 缺口）。

桌面判据不可行（G_FX_* 在 #[cfg(target_os="android")] android_impl 内，桌面 cargo test
不编译）——故本门禁做**可复现定位**（审计纪律：P0 明细带可复现定位）：
  ① clear_fx_atoms 必须清全部 7 个事件原子（G_FX_CAPTURE/G_FX_MUTUAL_FROM/G_FX_FLIP/
     G_FX_AI_FLIP/G_FX_CAPTURE_PIECE/G_FX_MOVE + G_AI_DUE_MS）；
  ② clear_fx_atoms 调用点必须 ≥6 处且覆盖悔棋/重开/新局/读档/复盘恢复五类入口；
  ③ MOVE_ANIM 清除（asset::clear_move_anim）的**行为判据**由单测覆盖（突变可杀伤），
     本门禁校验其在 ui.rs undo_with_rp/reset_for_new_game 的接线存在。

用法：python3 rev64/tools/fx_clear_gate_check.py   （退出码 0=PASS / 1=FAIL）
"""
import glob
import os
import re
import sys

ROOT = "/disk/workspaces/jq"
# ★ 2026-12-07：jni 域已从旧 jni.rs 拆入 src/jni/*.rs 子模块（oncreate/touch/test_hooks 等），
#   cnt 清零点 / loadsave_res / vs_ai 同步分散在子模块。读整个 jni 树拼接做模式搜索。
JNI_DIR = os.path.join(ROOT, "rev64/forward/src_rs_rust/src/jni")
# ★ 2026-12-07：UI 常量已拆入 src/ui/mod.rs（undo_with_rp/reset_for_new_game 均在）
UI = os.path.join(ROOT, "rev64/forward/src_rs_rust/src/ui/mod.rs")


def main() -> int:
    problems = []
    jni_files = sorted(glob.glob(os.path.join(JNI_DIR, "*.rs")))
    if not jni_files:
        print(f"FAIL: 找不到 {JNI_DIR}")
        return 1
    s = "\n".join(open(f, encoding="utf-8").read() for f in jni_files)

    # ① clear_fx_atoms 清全部 7 原子
    m = re.search(r"pub\(crate\) fn clear_fx_atoms\(\) \{(.*?)\n    \}", s, re.S)
    if not m:
        problems.append("clear_fx_atoms 定义缺失")
    else:
        body = m.group(1)
        targets = {
            "G_FX_CAPTURE": "FX_NONE",
            "G_FX_MUTUAL_FROM": "FX_NONE",
            "G_FX_FLIP": "FX_NONE",
            "G_FX_AI_FLIP": "FX_NONE",
            "G_FX_CAPTURE_PIECE": "0xFFFF_FFFF",
            "G_FX_MOVE": "0xFFFF_FFFF_FFFF_FFFF",
            "G_AI_DUE_MS": "0",
        }
        for atom, expect in targets.items():
            # 找该 atom 的 store 行（同一 body 内）
            store = re.search(
                rf"{re.escape(atom)}\.store\(\s*{re.escape(expect)}\s*,", body
            )
            if not store:
                problems.append(f"clear_fx_atoms 未清 {atom}（期望 store {expect}）")

    # ② 调用点覆盖
    calls = s.count("clear_fx_atoms();") + s.count("clear_fx_atoms(); //") + s.count(
        "if ok { clear_fx_atoms(); }"
    )
    # 精确：非定义的调用次数
    call_sites = len(re.findall(r"clear_fx_atoms\(\);", s))
    # 定义行本身不含 "clear_fx_atoms();"（是 "pub(crate) fn clear_fx_atoms() {"）
    if call_sites < 6:
        problems.append(f"clear_fx_atoms 调用点 {call_sites} 处 < 6")

    # ②b 覆盖五类入口：悔棋(undo_with_rp 旁)/重开(restart 旁)/新局/读档/复盘恢复
    for kw in ["复盘恢复", "读档", "新局", "重开", "终局重开"]:
        if f"★ ROUND_52d：{kw}" not in s:
            problems.append(f"缺 {kw} 清除标注")

    # ②c 读档（load_game）必须清 selected/pending（换棋盘，旧缓冲失效）——
    #    set_screen(Game) 同屏 no-op 时旧 selected/pending 残留 → OnTimer 兑现旧格。
    load_seg = re.search(
        r"读档后必须清 live_state.*?jq\.loadsave_res", s, re.S
    )
    if not load_seg:
        problems.append("读档段未定位")
    else:
        seg = load_seg.group(0)
        if "set_selected(None)" not in seg:
            problems.append("读档段缺 set_selected(None)")
        if "set_pending(None)" not in seg:
            problems.append("读档段缺 set_pending(None)")

    # ②d 复盘恢复出口（restore_live_and_reset_rp）必须清 selected/pending——
    #    进入复盘时玩家可能已选子/缓冲输入（进入 Replay 未清），返回对局后 OnTimer
    #    会兑现旧格（悔棋缓冲残留同类：错误走子）。复盘=换棋盘查看，旧缓冲一律作废。
    rp_seg = re.search(r"fn restore_live_and_reset_rp\(\) -> bool \{(.*?)\n    \}", s, re.S)
    if not rp_seg:
        problems.append("restore_live_and_reset_rp 未定位")
    else:
        seg = rp_seg.group(0)
        if "set_selected(None)" not in seg:
            problems.append("复盘恢复出口缺 set_selected(None)")
        if "set_pending(None)" not in seg:
            problems.append("复盘恢复出口缺 set_pending(None)")

    # ②e 非走子棋盘变更（OnCreate/新局/重开/读档）必须清零统计 EventCounter——
    #    新局/读档后 Info/Stats 屏显示旧局战绩（错乱）；存档不含 EventCounter，读档后
    #    统计须从读档点重新计。jni 路径桌面不编译 → 可复现定位（计数 + 标注）。
    with_game_reset = len(re.findall(r"g\.cnt = evt::EventCounter::new\(\);", s))
    with_lock_reset = len(re.findall(r"\*c = evt::EventCounter::new\(\);", s))
    total_reset = with_game_reset + with_lock_reset
    if total_reset < 4:
        problems.append(
            f"非走子变更清 cnt 共 {total_reset} 处 < 4（期望 OnCreate/读档用 with_game ≥1 + "
            f"新局/重开用 with_lock ≥2）"
        )
    if with_game_reset < 1:
        problems.append("with_game 路径清 cnt 缺失（OnCreate/读档）")
    if with_lock_reset < 2:
        problems.append("with_lock 路径清 cnt 缺失（新局/重开）")
    for kw in ["★ ROUND_52d：新局统计清零", "★ ROUND_52d：重开统计清零",
               "★ ROUND_52d：读档=换棋盘，统计须清零"]:
        if kw not in s:
            problems.append(f"缺 {kw} 标注")

    # ②f 读档后 AI 参与态须与存档局面一致——存档含 ai_side（State 层）但 vs_ai 在 ui 层，
    #    读档残留旧 ui 值 → 两人局读人机档 → ai_enabled=false → AI 不介入（错乱）。
    #    读档段必须同步 vs_ai = (ai_side 已定色)。
    load_seg2 = re.search(
        r"g\.cnt = evt::EventCounter::new\(\);.*?jq\.loadsave_res", s, re.S
    )
    if not load_seg2:
        problems.append("读档段（cnt 清零后至 loadsave_res）未定位")
    else:
        seg = load_seg2.group(0)
        if "g.ui.vs_ai = g.state.ai_side != crate::state::SIDE_UNKNOWN;" not in seg:
            problems.append("读档段缺 vs_ai 与 ai_side 同步")

    # ③ MOVE_ANIM 接线（ui.rs）
    try:
        u = open(UI, encoding="utf-8").read()
    except FileNotFoundError:
        problems.append("ui.rs 缺失")
        u = ""
    if "clear_move_anim()" not in u:
        problems.append("ui.rs 缺 asset::clear_move_anim 接线（MOVE_ANIM 残留同类）")
    else:
        for kw in ["undo_with_rp", "reset_for_new_game"]:
            # 该函数体内应有 clear_move_anim
            fn = re.search(rf"fn {kw}.*?\n    \}}", u, re.S)
            if fn and "clear_move_anim()" not in fn.group(0):
                problems.append(f"ui.rs {kw} 未接 clear_move_anim")

    if problems:
        print("FAIL（fx_clear_gate_check）：")
        for p in problems:
            print(f"  - {p}")
        return 1
    print(f"✓ fx_clear 门禁 PASS：clear_fx_atoms 清 7 原子 + 调用点 {call_sites} 处 + MOVE_ANIM 接线")
    return 0


if __name__ == "__main__":
    sys.exit(main())
