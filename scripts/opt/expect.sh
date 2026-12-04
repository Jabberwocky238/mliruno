#!/bin/sh
# Writes (or with --check, compares) tests/opt/<pass>/<case>.expected.ll of mlirllvm: what
# LLVM 23.1.5's `opt -passes=<pass> -S` makes of <case>.ll. OPT names the opt binary.
set -eu
OPT=${OPT:-$HOME/llvm-project/build-mlir/bin/opt}
root=$(cd "$(dirname "$0")/../../crates/mlirllvm/tests/opt" && pwd)
"$OPT" --version | grep -q 'version 23\.1\.5' || { echo "expect.sh: $OPT is not LLVM 23.1.5" >&2; exit 1; }
check=0
[ "${1:-}" = --check ] && check=1
bad=0
for dir in "$root"/*/; do
  pass=$(basename "$dir")
  for input in "$dir"*.ll; do
    case $input in *.expected.ll) continue ;; esac
    want=${input%.ll}.expected.ll
    got=$("$OPT" -passes="$pass" -S "$input" | grep -v '^; ModuleID\|^source_filename')
    if [ $check = 1 ]; then
      if [ "$got" != "$(cat "$want" 2>/dev/null)" ]; then echo "stale: $want"; bad=1; fi
    else
      printf '%s\n' "$got" > "$want"
    fi
  done
done
exit $bad
