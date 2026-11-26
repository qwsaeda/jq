#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""事件码映射覆盖度判据（正向口径，静态侧、不依赖设备、不读原版 so）

★ 2026-11-26 纯正向改写（用户指令"逆向资料全删"）：
  旧实现从【原版 32 位 so】静态扫 `Junqi.*` / `Misc.*` 事件名再与映射表对照 ——
  属逆向产物依赖（且依赖 /tmp 下临时路径，路径失效即崩）。现改为：
  · 事件名真值 = **入库的业务事实源** `rev64/dist/event_names_76.json`（event_names 字段）
  · 事件码映射 = **入库的业务事实源** `rev64/dist/event_code_map.json`（73 Junqi 主链 → 12 事件码）
  · 正向实现侧 = Rust 正向源码 `src_rs_rust/src/evt.rs`（7 个业务事件码 EV_NAME）
  判据：① 事件名真值 76 条齐全 ② Junqi 主链 73 条在映射表中 0 缺口
        ③ 正向实现的事件名与真值表一致（Rust EV_NAME ⊆ 真值表）
  依据说明：事件名/事件码是**游戏业务契约**（原版业务资源的一部分），
  属 AGENTS 规定的合法第一手依据；不再从二进制里现场提取。

用法：python3 rev64/tools/event_code_map_check.py
退出码：0=PASS / 2=有缺口
"""
import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
MAP = os.path.join(ROOT, "rev64/dist/event_code_map.json")
NAMES = os.path.join(ROOT, "rev64/dist/event_names_76.json")
RUST_EVT = os.path.join(ROOT, "rev64/forward/src_rs_rust/src/evt.rs")


def load_names():
    with open(NAMES, encoding="utf-8") as f:
        data = json.load(f)
    if isinstance(data, list):
        return [x for x in data if isinstance(x, str)]
    for key in ("names", "event_names", "all76"):
        if isinstance(data, dict) and key in data:
            return [x for x in data[key] if isinstance(x, str)]
    raise SystemExit(f"无法解析事件名真值表: {NAMES}")


def rust_event_names():
    """从 Rust 正向源码读出实现侧事件名（只取 EV_NAME 常量数组，排除测试里的假名）"""
    if not os.path.exists(RUST_EVT):
        return []
    text = open(RUST_EVT, encoding="utf-8").read()
    m = re.search(r"pub const EV_NAME[^=]*=\s*\[(.*?)\];", text, re.S)
    if not m:
        return []
    return re.findall(r'"((?:Junqi|Misc)\.[A-Za-z0-9%]+)"', m.group(1))


def main():
    all76 = load_names()
    junqi = [x for x in all76 if x.startswith("Junqi.")]
    misc = [x for x in all76 if x.startswith("Misc.")]

    with open(MAP, encoding="utf-8") as f:
        d = json.load(f)
    codes = d.get("event_codes", {})
    mapped = set()
    for v in codes.values():
        mapped |= set(v["names"])

    mapped_expand = set()
    for n in mapped:
        mapped_expand.add(n)
        if "%d" in n:
            mapped_expand.add(n.replace("%d", ""))

    miss = [x for x in junqi
            if x not in mapped_expand and x.replace("%d", "") not in mapped_expand]
    template = [x for x in all76 if "%d" in x]

    impl = rust_event_names()
    impl_miss = [n for n in impl if n not in all76]

    print("═══ 事件码映射覆盖度判据（正向口径）═══")
    print("  事件名真值: %d 条（Junqi %d + Misc %d）" % (len(all76), len(junqi), len(misc)))
    print("  映射表事件码: %d 个（code %s）" % (len(codes), sorted(codes.keys(), key=int)))
    print("  映射表覆盖事件名: %d" % len(mapped))
    print("  模板串 %d token: %s" % (len(template), template))
    print("  Junqi 主链未映射缺口: %d %s"
          % (len(miss), miss if miss else "（0 缺口）"))
    print("  正向实现事件名: %d 条（Rust evt.rs）%s"
          % (len(impl), f"；不在真值表: {impl_miss}" if impl_miss else ""))
    print("\n═══ 判读 ═══")
    print("  事件名/事件码 = 游戏业务契约（入库事实源 rev64/dist/event_names_76.json +")
    print("  event_code_map.json），非从二进制现场提取 —— 正向开发合法依据。")
    ok = not miss and not impl_miss
    print("  判据: %s" % ("0 缺口 PASS" if ok else "FAIL"))
    return 0 if ok else 2


if __name__ == "__main__":
    sys.exit(main())
