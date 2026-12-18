#!/bin/sh
set -eu
export PATH="$(pwd)/target/debug:$PATH"
python3 hack/acceptance/exports.py
