#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked
python3 hack/acceptance/guards.py
python3 hack/acceptance/run.py
if [ -e .git ] && git rev-parse --verify HEAD >/dev/null 2>&1; then
  ./hack/acceptance/signoff.sh
  git log --format=%H -1 > target/checked-head
fi
