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

    changed = []
    # MANIFEST.md：| APK | ... md5 = **<32hex>** ... ；| arm64 so（APK 内） | ... md5 = **<32hex>**
    if os.path.exists(MANIFEST):
        s = open(MANIFEST, encoding="utf-8").read()
        orig = s
        s = re.sub(r'(\| APK \| `dist/phase_rs_rust\.apk` md5 = \*\*)[0-9a-f]{32}(\*\*)',
                   lambda m: m.group(1) + apk_md5 + m.group(2), s)
        s = re.sub(r'(\| arm64 so（APK 内） \| `lib/arm64-v8a/libjunqi\.so` md5 = \*\*)[0-9a-f]{32}(\*\*)',
                   lambda m: m.group(1) + so_md5 + m.group(2), s)
        if s != orig:
            open(MANIFEST, "w", encoding="utf-8").write(s); changed.append("MANIFEST.md")

    # INDEX_FORWARD.md：`phase_rs_rust.apk`（27MB，md5 `<8hex>…`，... arm64 so `<8hex>…`）
    if os.path.exists(INDEX):
        s = open(INDEX, encoding="utf-8").read()
        orig = s
        s = re.sub(r'(`phase_rs_rust\.apk`（27MB，md5 `)[0-9a-f]{8}(…`)',
                   lambda m: m.group(1) + apk_md5[:8] + m.group(2), s)
        s = re.sub(r'(arm64 so `)[0-9a-f]{8}(…`)',
                   lambda m: m.group(1) + so_md5[:8] + m.group(2), s)
        if s != orig:
            open(INDEX, "w", encoding="utf-8").write(s); changed.append("INDEX_FORWARD.md")

    print("回写: %s" % (", ".join(changed) if changed else "已最新（幂等无改动）"))
    return 0


if __name__ == "__main__":
    sys.exit(main())
