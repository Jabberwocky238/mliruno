#!/bin/bash
# Every feature combination checked alone: std and each dialect (the targets are mlirllvm's and mlirtarget's) (`cargo check --lib --no-default-features`). Errors and warnings of each into target/featcheck/<features>.txt,
# a line a combination into target/featcheck/summary.txt.
cd "$(dirname "$0")/.."
out=target/featcheck
rm -rf "$out"; mkdir -p "$out"
dialects=$(sed -n 's/^all-dialects = \[\(.*\)\]/\1/p' Cargo.toml | tr -d '",' | sed 's/dialect\.//g')
combos="std"
for d in $dialects; do combos="$combos std,dialect.$d"; done
for c in $combos; do
  log=$(cargo check --lib --no-default-features --features "$c" --message-format=short --target-dir target/featcheck-build 2>&1 | grep -E "^src.*(error|warning)")
  e=$(echo -n "$log" | grep -c "error")
  w=$(echo -n "$log" | grep -c "warning")
  echo "$c: $e errors, $w warnings" | tee -a "$out/summary.txt"
  if [ -n "$log" ]; then echo "$log" > "$out/$c.txt"; fi
done
