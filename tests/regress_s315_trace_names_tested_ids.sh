#!/bin/sh
# regress_s315_trace_names_tested_ids
cd "$(git rev-parse --show-toplevel)" || exit 2
out=$(sh .claude/factory/spec-trace.sh); fail=0
for id in F-AGG-1 F-AGG-3 F-SHW-4 F-SHW-8; do
  echo "$out" | grep -q "^built $id " || { echo "FAIL: $(echo "$out" | grep " $id ")"; fail=1; }
done
exit $fail
