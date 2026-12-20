#!/usr/bin/env bash
# Run one Windows qualification command and annotate its failure in Actions.
set -euo pipefail
title=$1
shift
log=$(mktemp)
trap 'rm -f "$log"' EXIT

# Native Rust writes can abort on Git Bash's asynchronous pipes. Give both
# output streams a regular file, then replay the complete log after exit.
status=0
"$@" > "$log" 2>&1 || status=$?
if (( status == 0 )); then
    cat "$log"
    exit 0
fi
cat "$log" || true

# Keep the last command and error within the 4 KiB annotation. Cargo JSON
# artifact records can individually exceed that limit.
diagnostic=$(
    awk '/^\+ / { command = $0 } END { if (command != "") print substr(command, 1, 800) }' "$log"
    awk '!/^\{"reason":/ && !/^\+ /' "$log" | tail -n 45 | tail -c 3000
) || true
diagnostic=${diagnostic//%/%25}
diagnostic=${diagnostic//$'\r'/%0D}
diagnostic=${diagnostic//$'\n'/%0A}
printf '::error title=%s::%s\n' "$title" "$diagnostic" || true
exit "$status"
