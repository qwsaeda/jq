#!/bin/bash
# ROUND_15 D2-N1：哈希基准 pre-commit 门禁（入库版，clone 后需 install）
# 由 rev64/tools/install_hooks.sh 安装到 .git/hooks/pre-commit。
# 仅当本次提交涉及哈希基准文档时校验三处一致；APK 缺失或文档未改动则跳过。
cd "$(git rev-parse --show-toplevel)" || exit 0
STAGED=$(git diff --cached --name-only)
if echo "$STAGED" | grep -qE 'dist/MANIFEST.md|INDEX_FORWARD.md|dist/phase_rs_rust.apk'; then
  python3 rev64/tools/hash_baseline_consistency_check.py >/tmp/precommit_hash_check.log 2>&1
  rc=$?
  if [ $rc -ne 0 ]; then
    echo "✗ pre-commit: 哈希基准漂移（git add 可能早于 G4 同步）"
    cat /tmp/precommit_hash_check.log
    exit 1
  fi
fi
exit 0
