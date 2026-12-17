#!/usr/bin/env bash
# 主进程专用：把 game 仓库推送到独立 GitHub 仓库 inliver233/new-worldbox-game（私有）。
# 用法：GH_TOKEN 从 E:\新worldbox项目调查\.secrets\gh_token.txt 读取（不在仓库内，不入库）。
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
TOKEN_FILE="$(cd "$ROOT/.." && pwd)/.secrets/gh_token.txt"
[ -z "${GH_TOKEN:-}" ] && [ -f "$TOKEN_FILE" ] && GH_TOKEN="$(cat "$TOKEN_FILE")"
if [ -z "${GH_TOKEN:-}" ]; then echo "缺少 GH_TOKEN" >&2; exit 1; fi
export https_proxy="${HTTPS_PROXY:-http://127.0.0.1:7892}" http_proxy="${HTTP_PROXY:-http://127.0.0.1:7892}"
GAME="$(cd "$ROOT/.." && pwd)/game"
REMOTE="https://x-access-token:${GH_TOKEN}@github.com/inliver233/new-worldbox-game.git"
git -C "$GAME" push "$REMOTE" HEAD:refs/heads/main "$@"
echo "[push-game] $(git -C "$GAME" rev-parse --short HEAD) -> inliver233/new-worldbox-game main"
