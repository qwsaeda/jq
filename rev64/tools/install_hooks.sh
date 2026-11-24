#!/bin/bash
# ROUND_15 D2-N1：安装 git hooks（clone 后跑一次；ROUND_12 的 hook 只在本地 .git/hooks 未入库）
# 用法：bash rev64/tools/install_hooks.sh
set -e
cd "$(git rev-parse --show-toplevel)"
HOOKS=.git/hooks
mkdir -p "$HOOKS"
cp rev64/tools/pre_commit_hash_guard.sh "$HOOKS/pre-commit"
chmod +x "$HOOKS/pre-commit"
echo "✓ 已安装 pre-commit 哈希基准门禁 → $HOOKS/pre-commit"
echo "  校验脚本: rev64/tools/hash_baseline_consistency_check.py"
