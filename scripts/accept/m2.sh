#!/usr/bin/env bash
# M2 gate: LLVM IR read and written by mlirllvm (`mlirllvm -S`; bitcode is gone, SPEC phase 3).
# What mlirllvm writes is LLVM 23.1.5's IR, which the system clang may not read: LLVM 23's `opt`
# (LLVM_OPT, default ~/llvm-project/build-mlir/bin/opt) verifies it, mlirllvm -O0 compiles it.
# Every corpus program, as clang's LLVM IR at -O0 and -O2:
#  (a) `mlirllvm -O0 -S x.ll` (read, written back) passes LLVM's verifier, and compiled, linked by
#      clang and run prints what the reference prints;
#  (b) reading and writing that output again changes nothing;
#  (c) `mlirllvm -O2 -S x.ll` (after mlirllvm's own passes) passes the verifier and runs the same;
#      exceptions (which mlirllvm does not compile yet, as in M3) only verified, not run;
#  (d) upstream mlir/test/Target/LLVMIR/Import (split at `// -----`): what reads, written as
#      LLVM IR, passes LLVM's verifier, at least FLOOR_UP of them.
# Then the regression gate R.
set -u
. "$(dirname "$0")/lib.sh"
export PATH=$HOME/.cargo/bin:$PATH
FLOOR_UP=336
fail=0
cd "$ROOT"
cargo build --release -q -p mlirllvm --bin mlirllvm || { echo "FAIL build"; exit 1; }
MP=${CARGO_TARGET_DIR:-$ROOT/target}/release/mlirllvm
OPT=${LLVM_OPT:-$HOME/llvm-project/build-mlir/bin/opt}
[ -x "$OPT" ] || { echo "FAIL no LLVM 23 opt at $OPT (LLVM_OPT)"; exit 1; }
# <x.ll> <out.o> <prog>: LLVM's verifier accepts it, mlirllvm -O0 compiles it (not exceptions)
verify_compile() {
    "$OPT" -passes=verify -disable-output "$1" 2>> "${1%.ll}.err" || return 1
    [ "$3" = exceptions ] && return 0
    $MP -O0 -mtriple=arm64-apple-macosx14.0.0 "$1" -o "$2" 2>> "${1%.ll}.err"
}
M2=$OUT/m2
rm -rf "$M2"; mkdir -p "$M2/ll" "$M2/up"
T=macho-arm64
CC=$(cc_of $T); CXX=$(cxx_of $T)
runs=0; files=0
# <exe> <prog> <what>: runs it, compares with the reference output
check_run() {
    { tmo 20 "$1"; echo "exit=$?"; } > "$1.out" 2> /dev/null
    if cmp -s "$1.out" "$E2E/expected/$2.$T.out"; then runs=$((runs + 1)); else echo "FAIL $3: output differs ($1.out)"; fail=1; fi
}
while read -r prog srcs; do
    case $srcs in *.cpp) DRV=$CXX ;; *) DRV=$CC ;; esac
    for o in 0 2; do
        d=$M2/$prog.O$o; mkdir -p "$d"
        rt=(); op=(); ok=1
        for s in $srcs; do
            b=$(basename "${s%.*}")
            x=$d/$b
            $DRV -S -emit-llvm -O$o -w "$E2E/$s" -o "$x.ll" || { echo "FAIL clang $prog $s O$o"; fail=1; ok=0; continue; }
            cp "$x.ll" "$M2/ll/$prog.$b.O$o.ll"
            files=$((files + 1))
            if ! $MP -O0 -S "$x.ll" -o "$x.rt.ll" 2> "$x.err"; then echo "FAIL (a) $prog $b O$o: $(head -c 300 "$x.err")"; fail=1; ok=0; continue; fi
            $MP -O0 -S "$x.rt.ll" -o "$x.rt2.ll" 2>> "$x.err" && cmp -s "$x.rt.ll" "$x.rt2.ll" || { echo "FAIL (b) $prog $b O$o: not stable"; fail=1; }
            $MP -O2 -S "$x.ll" -o "$x.opt.ll" 2>> "$x.err" || { echo "FAIL (c) $prog $b O$o: -O2: $(tail -c 300 "$x.err")"; fail=1; ok=0; }
            verify_compile "$x.rt.ll" "$x.rt.o" "$prog" || { echo "FAIL (a) $prog $b O$o: $(tail -c 300 "$x.rt.err")"; fail=1; ok=0; }
            verify_compile "$x.opt.ll" "$x.opt.o" "$prog" || { echo "FAIL (c) $prog $b O$o: $(tail -c 300 "$x.opt.err")"; fail=1; ok=0; }
            rt+=("$x.rt.o"); op+=("$x.opt.o")
        done
        [ $ok = 1 ] && [ "$prog" != exceptions ] || continue
        $DRV -w "${rt[@]}" -o "$d/rt.exe" && check_run "$d/rt.exe" "$prog" "(a) $prog O$o" || { [ -f "$d/rt.exe" ] || { echo "FAIL (a) $prog O$o: does not link"; fail=1; }; }
        $DRV -w "${op[@]}" -o "$d/opt.exe" && check_run "$d/opt.exe" "$prog" "(c) $prog O$o" || { [ -f "$d/opt.exe" ] || { echo "FAIL (c) $prog O$o: does not link"; fail=1; }; }
    done
done < <(programs)
echo "ok   $files LLVM IR files, $runs runs equal to the reference"
MLIRLLVM_LL_CORPUS=$M2/ll cargo test -q --release -p mlirllvm --test ll_corpus -- --ignored > "$M2/test.log" 2>&1 && echo "ok   mlirllvm ll_corpus test" || { echo "FAIL mlirllvm ll_corpus test"; tail -20 "$M2/test.log"; fail=1; }
# (d) upstream import fixtures
UP=${LLVM_PROJECT:-$HOME/llvm-project}/mlir/test/Target/LLVMIR/Import
if [ -d "$UP" ]; then
    for f in "$UP"/*.ll; do
        awk -v b="$(basename "$f" .ll)" -v d="$M2/up" 'BEGIN{n=0; out=d"/"b"."n".ll"} /^(; )?\/\/ -----/{n++; out=d"/"b"."n".ll"; next} {print > out}' "$f"
    done
    up=0; total=0
    for f in "$M2"/up/*.ll; do
        case $f in *.rt.ll) continue ;; esac
        total=$((total + 1))
        if $MP -O0 -S "$f" -o "${f%.ll}.rt.ll" 2> /dev/null && "$OPT" -passes=verify -disable-output "${f%.ll}.rt.ll" 2> /dev/null; then up=$((up + 1)); fi
    done
    if [ $up -ge $FLOOR_UP ]; then echo "ok   upstream import fixtures: $up of $total as LLVM IR (floor $FLOOR_UP)"; else echo "FAIL upstream import fixtures: $up of $total (floor $FLOOR_UP)"; fail=1; fi
else
    echo "FAIL no $UP"; fail=1
fi
bash scripts/accept/r.sh || fail=1
[ $fail = 0 ] && echo "M2 PASS: $files LLVM IR files, $runs runs equal to the reference, upstream $up/$total" || echo "M2 FAIL"
exit $fail
