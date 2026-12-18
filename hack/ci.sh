#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked
python3 hack/acceptance/run.py
if git rev-parse --verify HEAD >/dev/null 2>&1; then
  git log --format=%H -1 > target/checked-head
  git log -1 --format=%B | grep -q '^Signed-off-by: ' || { echo "Missing DCO sign-off on HEAD" >&2; exit 1; }
fi
