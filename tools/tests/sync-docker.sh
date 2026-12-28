#!/usr/bin/env bash
set -euo pipefail
sync="$(cd "$(dirname "$0")/.." && pwd)/sync-docker.sh"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
export GIT_AUTHOR_NAME=Fixture GIT_COMMITTER_NAME=Fixture
export GIT_AUTHOR_EMAIL=fixture@example.invalid GIT_COMMITTER_EMAIL=fixture@example.invalid
git init -q -b main "$tmp/upstream"
cd "$tmp/upstream"
mkdir reference
printf 'original\n' > reference/connect
touch reference/obsolete
git add .
git commit -qm initial

git init -q -b main "$tmp/sdk"
cd "$tmp/sdk"
mkdir -p examples/docker
cp -R "$tmp/upstream/reference" examples/docker/reference
git -C "$tmp/upstream" rev-parse HEAD > examples/docker/SOURCE
git config url."$tmp/upstream".insteadOf https://github.com/commandoperator/cmdop-docker.git
git add .
git commit -qm baseline

cd "$tmp/upstream"
chmod +x reference/connect
git rm -q reference/obsolete
printf 'new file\n' > reference/new
git add reference
git commit -qm update

cd "$tmp/sdk"
printf 'local edit\n' > examples/docker/SOURCE
if "$sync"; then exit 1; fi
test "$(cat examples/docker/SOURCE)" = 'local edit'
git diff --cached --exit-code
git restore examples/docker/SOURCE
"$sync"
test -x examples/docker/reference/connect
test ! -e examples/docker/reference/obsolete
test "$(cat examples/docker/SOURCE)" = "$(git -C "$tmp/upstream" rev-parse HEAD)"
git commit -qm synced
test "$(git rev-parse HEAD:examples/docker/reference)" = "$(git -C "$tmp/upstream" rev-parse HEAD:reference)"
git -C "$tmp/upstream" commit -q --allow-empty -m unrelated
"$sync"
test -z "$(git status --porcelain)"
