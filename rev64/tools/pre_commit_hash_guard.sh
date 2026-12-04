#!/bin/bash
# ROUND_15 D2-N1：哈希基准 pre-commit 门禁（入库版，clone 后需 install）
# 由 rev64/tools/install_hooks.sh 安装到 .git/hooks/pre-commit。
# 仅当本次提交涉及哈希基准文档时校验三处一致；APK 缺失或文档未改动则跳过。
# ★ ROUND_25 D8-01：定位仓库失败必须阻断（旧版 exit 0 把哈希门禁整个绕过）——
#   在非 git 目录/损坏 .git 下提交会"无声成功"，门禁形同虚设。
#   注意不能用 `cd "$(git ...)" || exit`——git 失败时 $(...) 为空、`cd ""` 在 bash 返回 0，
#   `||` 永不触发（实测）。必须先取 ROOT 检查 git 返回码，再 cd。
ROOT=$(git rev-parse --show-toplevel 2>/dev/null) || { echo "✗ pre-commit: 无法定位仓库根（git rev-parse 失败），哈希门禁被绕过" >&2; exit 1; }
cd "$ROOT" || { echo "✗ pre-commit: 无法进入仓库根 $ROOT" >&2; exit 1; }
# ★ D2 审计（2026-12-04）：`git diff --cached` 失败（索引损坏/权限）→ STAGED 空 → grep 不中
#   → 门禁静默跳过（与 ROUND_25 D8-01 同类"定位失败绕过"）。修：git diff 失败必须阻断。
STAGED=$(git diff --cached --name-only 2>/dev/null) || { echo "✗ pre-commit: git diff --cached 失败（索引不可读），哈希门禁被绕过" >&2; exit 1; }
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
