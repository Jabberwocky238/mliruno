#!/usr/bin/env bash
# M2 gate: LLVM IR import / export. Every corpus program, as clang's LLVM IR at -O0 and -O2:
#  (a) `mlirpass x.ll --emit=llvm` (read into the llvm dialect, written back) builds with clang and
#      runs, printing what the reference prints;
#  (b) reading and writing that output again changes nothing;
#  (c) bitcode: `--emit=bc` builds with clang and runs the same; clang's own bitcode read by
#      mlirpass and written as LLVM IR runs the same; our bitcode read back is our LLVM IR;
#  (d) upstream mlir/test/Target/LLVMIR/Import (split at `// -----`): what imports, written as
#      LLVM IR and as bitcode, passes LLVM's verifier, at least FLOOR_UP of them.
# Then the regression gate R.
set -u
. "$(dirname "$0")/lib.sh"
export PATH=$HOME/.cargo/bin:$PATH
FLOOR_UP=336
fail=0
cd "$ROOT"
cargo build --release -q -p mlirtarget --bin mlirpass || { echo "FAIL build"; exit 1; }
MP=$ROOT/target/release/mlirpass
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
        rt=(); bc=(); fc=(); ok=1
        for s in $srcs; do
            b=$(basename "${s%.*}")
            x=$d/$b
            $DRV -S -emit-llvm -O$o -w "$E2E/$s" -o "$x.ll" || { echo "FAIL clang $prog $s O$o"; fail=1; ok=0; continue; }
            cp "$x.ll" "$M2/ll/$prog.$b.O$o.ll"
            files=$((files + 1))
            if ! $MP "$x.ll" --emit=llvm -o "$x.rt.ll" 2> "$x.err"; then echo "FAIL (a) $prog $b O$o: $(head -c 300 "$x.err")"; fail=1; ok=0; continue; fi
            $MP "$x.rt.ll" --emit=llvm -o "$x.rt2.ll" 2>> "$x.err" && cmp -s "$x.rt.ll" "$x.rt2.ll" || { echo "FAIL (b) $prog $b O$o: not stable"; fail=1; }
            $MP "$x.ll" --emit=bc -o "$x.rt.bc" 2>> "$x.err" || { echo "FAIL (c) $prog $b O$o: --emit=bc: $(tail -c 300 "$x.err")"; fail=1; ok=0; }
            $MP "$x.rt.bc" --emit=llvm -o "$x.rtbc.ll" 2>> "$x.err" && cmp -s "$x.rt.ll" "$x.rtbc.ll" || { echo "FAIL (c) $prog $b O$o: our bitcode read back differs"; fail=1; }
            $DRV -c -emit-llvm -O$o -w "$E2E/$s" -o "$x.clang.bc"
            $MP "$x.clang.bc" --emit=llvm -o "$x.fc.ll" 2>> "$x.err" || { echo "FAIL (c) $prog $b O$o: clang's bitcode: $(tail -c 300 "$x.err")"; fail=1; ok=0; }
            rt+=("$x.rt.ll"); bc+=("$x.rt.bc"); fc+=("$x.fc.ll")
        done
        [ $ok = 1 ] || continue
        $DRV -w "${rt[@]}" -o "$d/rt.exe" && check_run "$d/rt.exe" "$prog" "(a) $prog O$o" || { [ -f "$d/rt.exe" ] || { echo "FAIL (a) $prog O$o: clang rejects our LLVM IR"; fail=1; }; }
        $DRV -w "${bc[@]}" -o "$d/bc.exe" && check_run "$d/bc.exe" "$prog" "(c) $prog O$o ours" || { [ -f "$d/bc.exe" ] || { echo "FAIL (c) $prog O$o: clang rejects our bitcode"; fail=1; }; }
        $DRV -w "${fc[@]}" -o "$d/fc.exe" && check_run "$d/fc.exe" "$prog" "(c) $prog O$o clang's" || { [ -f "$d/fc.exe" ] || { echo "FAIL (c) $prog O$o: clang's bitcode read wrong"; fail=1; }; }
    done
done < <(programs)
echo "ok   $files LLVM IR files, $runs runs equal to the reference"
LLVMIR_DIR=$M2/ll cargo test -q --release -p mlirbytecode --test llvmir > "$M2/test.log" 2>&1 && echo "ok   mlirbytecode llvmir test" || { echo "FAIL mlirbytecode llvmir test"; tail -20 "$M2/test.log"; fail=1; }
# (d) upstream import fixtures
UP=${LLVM_PROJECT:-$HOME/llvm-project}/mlir/test/Target/LLVMIR/Import
if [ -d "$UP" ]; then
    for f in "$UP"/*.ll; do
        awk -v b="$(basename "$f" .ll)" -v d="$M2/up" 'BEGIN{n=0; out=d"/"b"."n".ll"} /^(; )?\/\/ -----/{n++; out=d"/"b"."n".ll"; next} {print > out}' "$f"
    done
    up=0; upbc=0; total=0
    for f in "$M2"/up/*.ll; do
        case $f in *.rt.ll) continue ;; esac
        total=$((total + 1))
        if $MP "$f" --emit=llvm -o "${f%.ll}.rt.ll" 2> /dev/null && clang -w -c -emit-llvm -x ir "${f%.ll}.rt.ll" -o /dev/null 2> /dev/null; then up=$((up + 1)); fi
        if $MP "$f" --emit=bc -o "${f%.ll}.rt.bc" 2> /dev/null && clang -w -c -emit-llvm "${f%.ll}.rt.bc" -o /dev/null 2> /dev/null; then upbc=$((upbc + 1)); fi
    done
    if [ $up -ge $FLOOR_UP ] && [ $upbc -ge $FLOOR_UP ]; then echo "ok   upstream import fixtures: $up of $total as LLVM IR, $upbc as bitcode (floor $FLOOR_UP)"; else echo "FAIL upstream import fixtures: $up / $upbc of $total (floor $FLOOR_UP)"; fail=1; fi
else
    echo "FAIL no $UP"; fail=1
fi
bash scripts/accept/r.sh || fail=1
[ $fail = 0 ] && echo "M2 PASS: $files LLVM IR files, $runs runs equal to the reference, upstream $up/$total" || echo "M2 FAIL"
exit $fail
