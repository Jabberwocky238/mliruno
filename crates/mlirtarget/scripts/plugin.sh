#!/usr/bin/env bash
# The dynamic plugin path end to end: builds the command line and sampleplugin/ (a cdylib made
# with `mlirtarget::plugin!`) in release, then checks that `--load-plugin` brings the plugin's
# dialect and pass, that MLIR's `--load-pass-plugin` spelling works, and that a library that is
# not a plugin is refused.
set -eu
ROOT=$(cd "$(dirname "$0")/../../.." && pwd); cd "$ROOT"
export PATH=$HOME/.cargo/bin:$PATH
cargo build --release -q -p mlirtarget --bin mlirpass
(cd crates/mlirtarget/sampleplugin && CARGO_TARGET_DIR="$ROOT/target" cargo build --release -q)
case "$(uname)" in Darwin) LIB=libmlirtarget_sampleplugin.dylib ;; *) LIB=libmlirtarget_sampleplugin.so ;; esac
PLUGIN=target/release/$LIB
SRC='func.func @f(%a: i32) -> i32 {
  %0 = sample.twice %a : i32
  return %0 : i32
}'
fail=0
check() { if "$@"; then echo "ok   $name"; else echo "FAIL $name"; fail=1; fi; }
name="unknown without the plugin"; check bash -c "! echo '$SRC' | target/release/mlirpass -p 'builtin.module(sample-mark)' >/dev/null 2>&1"
out=$(echo "$SRC" | target/release/mlirpass --load-plugin="$PLUGIN" -p 'builtin.module(sample-mark,canonicalize)')
name="--load-plugin: dialect and pass"; check grep -q 'sample.seen' <<<"$out"
name="--load-plugin: custom form printed"; check grep -q 'sample.twice %arg0 : i32' <<<"$out"
name="--load-pass-plugin <path>"; check bash -c "echo '$SRC' | target/release/mlirpass --load-pass-plugin '$PLUGIN' -p 'builtin.module(sample-mark)' | grep -q sample.seen"
name="a file that is no plugin library is refused"; check bash -c "echo 'module {}' | target/release/mlirpass --load-plugin=target/release/mlirpass 2>&1 | grep -q '^error: '"
LL='llvm.func @g(%a: i32) -> i32 {
  llvm.return %a : i32
}'
obj=$(echo "$LL" | target/release/mlirpass --load-plugin="$PLUGIN" --emit=obj --target=sample-none-elf)
name="--emit=obj goes to the plugin's backend"; check test "$obj" = "SAMPLE
g"
name="other triples stay built in"; check bash -c "echo '$LL' | target/release/mlirpass --load-plugin='$PLUGIN' --emit=obj --target=x86_64-linux-gnu | head -c4 | grep -q ELF"
[ $fail = 0 ] && echo "PLUGIN PASS"
exit $fail
