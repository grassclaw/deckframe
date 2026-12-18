#!/bin/sh
set -eu
author=$(git log -1 --format='%an <%ae>')
trailers=$(git log -1 --format='%(trailers:key=Signed-off-by,unfold,valueonly)')
if ! printf '%s\n' "$trailers" | grep -Fqx -e "$author"; then
    echo "Missing DCO trailer matching the commit author" >&2
    exit 1
fi
