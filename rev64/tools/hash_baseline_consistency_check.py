#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""ROUND_12 D8-N1：哈希基准三处一致性门禁（根治 git 层漂移 + 提交时序竞态）

背景：APK 经 apksigner 签名 md5 非确定性，每次 G4 rebuild 都变；sync_rust_hash_baseline.py
回写 MANIFEST/INDEX_FORWARD 两个被 git 跟踪的文档。若 git add 早于 G4 同步 →
HEAD 里两文档基准不一致（82a00fff 实证：MANIFEST=5debbb58 / INDEX=23a8e943）。

本脚本校验三处哈希一致：
  ① dist/phase_rs_rust.apk 实算 md5（真值）
  ② dist/MANIFEST.md 记录的 APK md5
  ③ rev64/forward/docs_rs/INDEX_FORWARD.md 记录的 APK md5（8 位前缀）
任一不一致 → rc=2 阻断。挂到 game_dev_pipeline.sh G4（sync 之后）作流程出口门禁；
亦可作 pre-commit 检查（.git/hooks/pre-commit）防提交时序竞态。

用法：python3 rev64/tools/hash_baseline_consistency_check.py
  rc=0 三处一致；rc=2 漂移（文档需重新 sync）。
"""
import hashlib, os, re, sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
APK = os.path.join(ROOT, "dist/phase_rs_rust.apk")
MANIFEST = os.path.join(ROOT, "dist/MANIFEST.md")
INDEX = os.path.join(ROOT, "rev64/forward/docs_rs/INDEX_FORWARD.md")


def real_md5():
    if not os.path.exists(APK):
        return None
    return hashlib.md5(open(APK, "rb").read()).hexdigest()


def manifest_md5():
    if not os.path.exists(MANIFEST):
        return None
    m = re.search(r'\| APK \| `dist/phase_rs_rust\.apk` md5 = \*\*([0-9a-f]{32})\*\*',
                  open(MANIFEST, encoding="utf-8").read())
    return m.group(1) if m else None


def index_md5_prefix():
    if not os.path.exists(INDEX):
        return None
    m = re.search(r'`phase_rs_rust\.apk`（[^）]*，md5 `([0-9a-f]{8})…`',
                  open(INDEX, encoding="utf-8").read())
    return m.group(1) if m else None


def main():
    real = real_md5()
    man = manifest_md5()
    idx = index_md5_prefix()
    print("实算 APK md5     = %s" % (real or "<APK 缺失>"))
    print("MANIFEST APK md5 = %s" % (man or "<未匹配>"))
    print("INDEX APK md5(8) = %s" % (idx or "<未匹配>"))
    if real is None:
        print("✗ APK 缺失，无法核对"); return 2
    if man is None or idx is None:
        print("✗ 文档哈希未匹配（格式变动？需更新同步脚本）"); return 2
    errs = []
    if man != real:
        errs.append("MANIFEST(%s) != 实算(%s)" % (man, real))
    if idx != real[:8]:
        errs.append("INDEX(%s) != 实算前8(%s)" % (idx, real[:8]))
    # ★ ROUND_14 D6-N1：phase3 两处 md5 一致性（表格 vs 真机实证段）
    # ★ ROUND_25 D8-03：正则漂移导致 p3_table/p3_evid 为 None 时旧版静默跳过整项，最终仍返回 0——
    #   这是"门禁自身失败即通过"。phase3.apk 存在但文档正则匹配不到 → 格式漂移，必须显式 FAIL。
    p3_apk = os.path.join(ROOT, "dist/phase3.apk")
    if os.path.exists(p3_apk) and os.path.exists(MANIFEST):
        import re as _re
        p3_real = hashlib.md5(open(p3_apk, "rb").read()).hexdigest()
        m_text = open(MANIFEST, encoding="utf-8").read()
        p3_table = _re.search(r'\| phase3 \|[^\n]*?\| ([0-9a-f]{32})\s*\|', m_text)
        p3_evid = _re.search(r'phase3\.apk \(md5 ([0-9a-f]{8}), targetSdk34', m_text)
        if p3_table is None or p3_evid is None:
            errs.append("MANIFEST phase3 正则未匹配（table=%s evid=%s，格式漂移？）"
                        % ("None" if p3_table is None else "ok", "None" if p3_evid is None else "ok"))
        else:
            if p3_table.group(1) != p3_real:
                errs.append("MANIFEST phase3 table(%s) != 实算(%s)" % (p3_table.group(1), p3_real))
            if p3_evid.group(1) != p3_real[:8]:
                errs.append("MANIFEST phase3 evidence(%s) != 实算前8(%s)" % (p3_evid.group(1), p3_real[:8]))
    if errs:
        for e in errs:
            print("✗ 哈希基准漂移: %s" % e)
        print("→ 修复：python3 rev64/tools/sync_rust_hash_baseline.py")
        return 2
    print("✓ 哈希基准一致（实算=MANIFEST=INDEX + phase3 两处）")
    return 0


if __name__ == "__main__":
    sys.exit(main())
