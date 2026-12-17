#!/usr/bin/env bash
# 主进程专用：把当前提交推送到 GitHub 备份仓库。
# 用法：GH_TOKEN=<token> bash workspace/scripts/push_github.sh ["commit message"]
# 注意：
#   - 不要把 token 写入任何文件、.git/config 或提交历史；只在本次进程环境变量中传递。
#   - 默认推送到 main；如传入消息，先做一次 git add -A && commit 再推。
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"
if [ -z "${GH_TOKEN:-}" ]; then echo "缺少 GH_TOKEN 环境变量" >&2; exit 1; fi
export https_proxy="${HTTPS_PROXY:-http://127.0.0.1:7892}" http_proxy="${HTTP_PROXY:-http://127.0.0.1:7892}"
if [ $# -ge 1 ] && [ -n "$1" ]; then
  git add -A
  if ! git diff --cached --quiet; then
    git commit -m "$1

Co-Authored-By: Claude Code <noreply@anthropic.com>"
  fi
fi
REMOTE="https://x-access-token:${GH_TOKEN}@github.com/inliver233/new-worldbox-blue.git"
git push "$REMOTE" HEAD:refs/heads/main
echo "[push] main updated: $(git rev-parse --short HEAD)"
