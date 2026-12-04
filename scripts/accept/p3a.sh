#!/usr/bin/env bash
# SPEC phase 3A acceptance (mlirllvm): one `ok` / `FAIL` line per item, with its numbers.
# Exit status 0 if and only if every item passes.
#
#   scripts/accept/p3a.sh              every item
#   scripts/accept/p3a.sh P3A-2 P3A-5  only these
#
# LLVM_MC: llvm-mc for the machine-code tests (default ~/llvm-project/build/bin/llvm-mc).
# P3A-3 writes the .ll corpus (scripts/accept/ll_corpus.sh; its ELF part needs docker).
# P3A-5 runs M3 on this Mac (m3-host.sh); M1, M3 and M4 on every target need docker and are
# scripts/accept/m1.sh, m3.sh, m4.sh.
set -u
cd "$(dirname "$0")/../.."
ROOT=$PWD
LOG=$ROOT/target/accept
mkdir -p "$LOG"
export LLVM_MC=${LLVM_MC:-$HOME/llvm-project/build/bin/llvm-mc}
C=crates/mlirllvm
FEATURES="target.x86_64 target.aarch64 target.x86 target.mips32 target.mips64 target.riscv32"
FAILED=0
WANT=("$@")

want() {
  [ ${#WANT[@]} -eq 0 ] && return 0
  local w
  for w in "${WANT[@]}"; do [ "$w" = "$1" ] && return 0; done
  return 1
}

# result <item> <status> <numbers...>
result() {
  local item=$1 st=$2
  shift 2
  if [ "$st" -eq 0 ]; then echo "ok   $item $*"; else echo "FAIL $item $*"; FAILED=1; fi
}

# zero warnings and errors in a cargo log
clean() { ! grep -qE '^(warning|error)(\[|:)' "$1"; }

# the cargo test summary lines of a log, summed: "<passed> passed, <failed> failed"
tally() { awk '/^test result/ { p += $4; f += $6 } END { printf "%d passed, %d failed", p, f }' "$1"; }

if want P3A-1; then
  st=0; why=""
  # [dependencies] and [dev-dependencies] of mlirllvm
  deps=$(awk '/^\[(dev-)?dependencies\]/ { on = 1; next } /^\[/ { on = 0 } on' $C/Cargo.toml)
  if echo "$deps" | grep -qE '^(mlirformat|mlirpass|mlirbytecode)\b'; then st=1; why="$why deps"; fi
  n=$(grep -rlE 'mlirformat::|mlirpass::|\bBody\b' $C/src | wc -l | tr -d ' ')
  [ "$n" -eq 0 ] || { st=1; why="$why mlir-in-src:$n-files"; }
  for p in src/passes src/patterns src/targets src/registry.gen.rs src/transform.rs; do
    [ -e "$C/$p" ] && { st=1; why="$why has:$p"; }
  done
  for p in src/ir src/intrinsics/mod.rs src/opt src/object src/main.rs; do
    [ -e "$C/$p" ] || { st=1; why="$why missing:$p"; }
  done
  cargo build -q -p mlirllvm --bin mlirllvm > "$LOG/p3a-1.txt" 2>&1 || { st=1; why="$why bin"; }
  result P3A-1 $st "${why:-no MLIR crates or code; ir, intrinsics, opt, object, the binary}"
fi

if want P3A-2; then
  st=0; why=""
  files=0; untested=""
  for f in $(find $C/src/intrinsics -name '*.rs' ! -name mod.rs ! -name expand.rs ! -name testing.rs); do
    files=$((files + 1))
    grep -q '#\[test\]' "$f" || untested="$untested $(basename "$f")"
  done
  [ -z "$untested" ] || { st=1; why="$why untested:$untested"; }
  # codegen does not branch on an intrinsic's name (the special globals `llvm.global_ctors`,
  # `llvm.used`, ... are not intrinsics)
  names=$(grep -rnE '"llvm\.[a-z]' $C/src/codegen | grep -vE '"llvm\.(global_ctors|global_dtors|used|compiler\.used)"' | wc -l | tr -d ' ')
  [ "$names" -eq 0 ] || { st=1; why="$why intrinsic-names-in-codegen:$names"; }
  cargo test -q -p mlirllvm --lib intrinsics > "$LOG/p3a-2.txt" 2>&1 || { st=1; why="$why unit"; }
  cargo test -q -p mlirllvm --test plugin >> "$LOG/p3a-2.txt" 2>&1 || { st=1; why="$why plugin"; }
  result P3A-2 $st "intrinsic files: $files; $(tally "$LOG/p3a-2.txt")${why:+;$why}"
fi

if want P3A-3; then
  st=0; why=""
  n=$(grep -rlE 'MlirOpt|to_mlir' $C/src/ir $C/src/intrinsics $C/src/codegen $C/src/object $C/src/main.rs 2>/dev/null | wc -l | tr -d ' ')
  [ "$n" -eq 0 ] || { st=1; why="$why mlir-on-the-path:$n"; }
  cargo test -q -p mlirllvm --lib ir:: > "$LOG/p3a-3.txt" 2>&1 || { st=1; why="$why ir-tests"; }
  scripts/accept/ll_corpus.sh > "$LOG/p3a-3-corpus.txt" 2>&1 || { st=1; why="$why corpus"; }
  MLIRLLVM_LL_CORPUS=$ROOT/target/accept/ll-corpus cargo test -p mlirllvm --test ll_corpus -- --ignored --nocapture >> "$LOG/p3a-3.txt" 2>&1 || { st=1; why="$why read-back"; }
  grep -q "docker is not running" "$LOG/p3a-3-corpus.txt" && { st=1; why="$why no-ELF-corpus(docker)"; }
  result P3A-3 $st "$(grep -h '^ll corpus' "$LOG/p3a-3.txt" | tr '\n' ';')${why}"
fi

if want P3A-4; then
  st=0; why=""
  if [ -d $C/src/opt ]; then
    # every pass test goes through opt::check, which also holds ThreadSingle and ThreadMulti equal
    cargo test -q -p mlirllvm --lib opt:: > "$LOG/p3a-4.txt" 2>&1 || { st=1; why="$why tests"; }
    # a directory of expectations per pass, each up to date with opt 23.1.5
    passes=0
    for d in $C/tests/opt/*/; do
      [ -d "$d" ] || continue
      passes=$((passes + 1))
      ls "$d"*.expected.ll > /dev/null 2>&1 || { st=1; why="$why no-expectations:$(basename "$d")"; }
    done
    [ $passes -gt 0 ] || { st=1; why="$why no-passes"; }
    scripts/opt/expect.sh --check > "$LOG/p3a-4-expect.txt" 2>&1 || { st=1; why="$why stale:$(grep -c '^stale' "$LOG/p3a-4-expect.txt")"; }
    result P3A-4 $st "passes: $passes; $(tally "$LOG/p3a-4.txt")${why}"
  else
    result P3A-4 1 "no src/opt"
  fi
fi

if want P3A-5; then
  st=0; why=""
  cargo test -p mlirllvm --test machine_code -- --nocapture > "$LOG/p3a-5-mc.txt" 2>&1 || { st=1; why="$why machine_code"; }
  grep -q "skipped" "$LOG/p3a-5-mc.txt" && { st=1; why="$why llvm-mc-missing"; }
  warn=0
  for f in none $FEATURES all; do
    case $f in
      none) a="--no-default-features" ;;
      all) a="" ;;
      *) a="--no-default-features --features $f" ;;
    esac
    cargo check -p mlirllvm --all-targets $a > "$LOG/p3a-5-$f.txt" 2>&1
    clean "$LOG/p3a-5-$f.txt" || { warn=$((warn + 1)); why="$why warnings:$f"; }
  done
  cargo clippy -p mlirllvm --all-targets > "$LOG/p3a-5-clippy.txt" 2>&1
  clean "$LOG/p3a-5-clippy.txt" || { warn=$((warn + 1)); why="$why clippy"; }
  [ $warn -eq 0 ] || st=1
  scripts/accept/m3-host.sh > "$LOG/p3a-5-m3.txt" 2>&1 || { st=1; why="$why m3-host"; }
  eq=$(awk '/ equal/ { n += $3 } END { print n + 0 }' "$LOG/p3a-5-m3.txt")
  result P3A-5 $st "$(tally "$LOG/p3a-5-mc.txt"); M3 on this Mac: $eq equal${why}"
fi

exit $FAILED
