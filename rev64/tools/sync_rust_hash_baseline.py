#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""ROUND_10 D6-N1：Rust 正向交付物哈希基准自动同步（根治"三文档哈希陈旧/互不一致"）

根因：rebuild_rust_apk.sh 每次打包产出新 APK/so，但 dist/MANIFEST.md 与
rev64/forward/docs_rs/INDEX_FORWARD.md 记录的 md5 是手填静态值，rebuild 后不回写 →
基准陈旧、设备侧三方哈希核对口径失效。

本脚本从【实际 APK 产物】实测两个 md5（APK 本体 + APK 内 arm64 so），
正则回写两文档到实测值；已是最新则不改（幂等）。挂到 game_dev_pipeline.sh gate_G4
（rebuild 之后）每次打包自动同步。

用法：python3 rev64/tools/sync_rust_hash_baseline.py
  rc=0 同步成功/已最新；rc=2 APK 缺失或结构异常。
"""
import hashlib, os, re, sys, zipfile

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
APK = os.path.join(ROOT, "dist/phase_rs_rust.apk")
MANIFEST = os.path.join(ROOT, "dist/MANIFEST.md")
INDEX = os.path.join(ROOT, "rev64/forward/docs_rs/INDEX_FORWARD.md")
SO_MEMBER = "lib/arm64-v8a/libjunqi.so"


def md5_bytes(b):
    return hashlib.md5(b).hexdigest()


def main():
    if not os.path.exists(APK):
        print("✗ APK 不存在: %s" % APK); return 2
    apk_md5 = md5_bytes(open(APK, "rb").read())
    try:
        with zipfile.ZipFile(APK) as z:
            names = z.namelist()
            if SO_MEMBER not in names:
                print("✗ APK 内无 %s" % SO_MEMBER); return 2
            so_md5 = md5_bytes(z.read(SO_MEMBER))
    except zipfile.BadZipFile:
        print("✗ APK 非有效 zip"); return 2

    print("实测 APK md5 = %s" % apk_md5)
    print("实测 APK 内 so md5 = %s" % so_md5)

    def sub_required(pattern, repl, text, label):
        """★ ROUND_11 D2-N1 根治：每处 re.sub 必须命中 ≥1，否则 FAIL——
        旧版 4 处全不命中仍打印"已最新" return 0 = 静默假绿，架空 D6-N1 哈希根治。
        文档格式一变（如 INDEX 的"27MB"字面量变动）正则失配必须报错，不能蒙混过关。"""
        out, n = re.subn(pattern, repl, text)
        if n == 0:
            raise RuntimeError("正则失配（0 命中）: %s —— 文档格式已变，需更新同步脚本" % label)
        return out, n

    changed = []
    # MANIFEST.md：| APK | ... md5 = **<32hex>** ... ；| arm64 so（APK 内） | ... md5 = **<32hex>**
    if os.path.exists(MANIFEST):
        s = open(MANIFEST, encoding="utf-8").read()
        orig = s
        s, _ = sub_required(r'(\| APK \| `dist/phase_rs_rust\.apk` md5 = \*\*)[0-9a-f]{32}(\*\*)',
                            lambda m: m.group(1) + apk_md5 + m.group(2), s, "MANIFEST APK")
        s, _ = sub_required(r'(\| arm64 so（APK 内） \| `lib/arm64-v8a/libjunqi\.so` md5 = \*\*)[0-9a-f]{32}(\*\*)',
                            lambda m: m.group(1) + so_md5 + m.group(2), s, "MANIFEST so")
        # ★ ROUND_14 D6-N1：同步 phase3.apk 两处 md5（表格行 + 真机实证段），根治同文档内
        #   phase3 md5 自相矛盾（第12行 98f56e7f vs 第41行陈旧 ba5322b3）。
        phase_apk = os.path.join(ROOT, "dist/phase3.apk")
        if os.path.exists(phase_apk):
            p3 = md5_bytes(open(phase_apk, "rb").read())
            s, _ = sub_required(r'(\| phase3 \|[^\n]*?\| )[0-9a-f]{32}(\s*\|)',
                                lambda m: m.group(1) + p3 + m.group(2), s, "MANIFEST phase3 table")
            s, _ = sub_required(r'(phase3\.apk \(md5 )[0-9a-f]{8}(, targetSdk34)',
                                lambda m: m.group(1) + p3[:8] + m.group(2), s, "MANIFEST phase3 evidence")
        if s != orig:
            open(MANIFEST, "w", encoding="utf-8").write(s); changed.append("MANIFEST.md")

    # INDEX_FORWARD.md：`phase_rs_rust.apk`（<size>，md5 `<8hex>…`，... arm64 so `<8hex>…`）
    # ★ 去掉 "27MB" 硬编码：用 [^）]* 容忍任意大小描述，文档体积变动不再致失配。
    if os.path.exists(INDEX):
        s = open(INDEX, encoding="utf-8").read()
        orig = s
        s, _ = sub_required(r'(`phase_rs_rust\.apk`（[^）]*，md5 `)[0-9a-f]{8}(…`)',
                            lambda m: m.group(1) + apk_md5[:8] + m.group(2), s, "INDEX APK")
        s, _ = sub_required(r'(arm64 so `)[0-9a-f]{8}(…`)',
                            lambda m: m.group(1) + so_md5[:8] + m.group(2), s, "INDEX so")
        if s != orig:
            open(INDEX, "w", encoding="utf-8").write(s); changed.append("INDEX_FORWARD.md")

    print("回写: %s" % (", ".join(changed) if changed else "已最新（幂等无改动）"))
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except RuntimeError as e:
        # ★ ROUND_11 D2-N1：正则失配 → 明确报错 + 非零 rc（阻断 G4，不容静默假绿）
        print("✗ 哈希基准同步失败: %s" % e)
        sys.exit(2)
