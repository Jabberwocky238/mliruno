#!/bin/bash
# Checks mlirllvm's opt against LLVM 23.1.5's `opt` over a corpus of .ll files (default
# target/accept/ll-corpus/*/*.ll): each pass of the -O2 pipeline on what opt made of the
# passes before it, and the whole pipeline on the file. Prints the files that differ with the
# number of lines that do, by pass; exits 1 if any does. OPT names the opt binary, DUMPOPT
# mlirllvm's (the `dumpopt` example, built with `cargo build --release -p mlirllvm --examples`),
# JOBS how many files at once.
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
export OPT=${OPT:-$HOME/llvm-project/build-mlir/bin/opt}
export DUMPOPT=${DUMPOPT:-$root/target/release/examples/dumpopt}
JOBS=${JOBS:-8}
"$OPT" --version | grep -q 'version 23\.1\.5' || { echo "corpus.sh: $OPT is not LLVM 23.1.5" >&2; exit 1; }
[ -x "$DUMPOPT" ] || { echo "corpus.sh: no $DUMPOPT" >&2; exit 1; }
export WORK=$root/target/opt-corpus
rm -rf "$WORK"
mkdir -p "$WORK"
if [ $# -eq 0 ]; then set -- "$root"/target/accept/ll-corpus/*/*.ll; fi

one() {
  local f=$1 name w k p op ours opt n res=""
  name=$(basename "$(dirname "$f")").$(basename "$f" .ll)
  w=$WORK/$name
  mkdir -p "$w"
  norm() { grep -v '^;\|^attributes\|^!\|^target\|^source\|^$' | sed 's/ *;.*//; s/ #[0-9]*//g; s/, !.*//'; }
  cp "$f" "$w/0.ll"
  k=0
  for p in sroa mem2reg early-cse tailcallelim simplifycfg licm gvn sccp instcombine simplifycfg; do
    op=$p
    [ $p = licm ] && op='loop-mssa(licm)'
    "$DUMPOPT" $p "$w/$k.ll" 2>/dev/null | norm > "$w/ours" || true
    "$OPT" -passes="$op" -S "$w/$k.ll" 2>/dev/null > "$w/$((k + 1)).ll"
    norm < "$w/$((k + 1)).ll" > "$w/opt"
    n=$(diff "$w/ours" "$w/opt" | grep -c '^[<>]' || true)
    [ "$n" -gt 0 ] && res="$res $p:$n"
    k=$((k + 1))
  done
  "$DUMPOPT" "sroa,mem2reg,early-cse,tailcallelim,simplifycfg,licm,gvn,sccp,instcombine,simplifycfg" "$f" 2>/dev/null | norm > "$w/ours" || true
  "$OPT" -passes="sroa,mem2reg,early-cse,tailcallelim,simplifycfg,loop-mssa(licm),gvn,sccp,instcombine,simplifycfg" -S "$f" 2>/dev/null | norm > "$w/opt"
  n=$(diff "$w/ours" "$w/opt" | grep -c '^[<>]' || true)
  [ "$n" -gt 0 ] && res="$res pipeline:$n"
  if [ -n "$res" ]; then echo "$name$res"; else rm -rf "$w"; fi
}
export -f one

out=$(printf '%s\n' "$@" | xargs -P "$JOBS" -I{} bash -c 'one "$1"' _ {})
if [ -n "$out" ]; then
  printf '%s\n' "$out" | sort
  exit 1
fi
echo "corpus.sh: $# files, every pass and the pipeline as opt"
