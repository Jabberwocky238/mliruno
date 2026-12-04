#!/usr/bin/env bash
# M3 on this Mac only, through mlirllvm's own binary (the `.ll` path of SPEC 3A): every corpus
# program (but exceptions and what tests/e2e/skip.txt leaves out) as clang -O0 LLVM IR ->
# mlirllvm -O<n> -> clang's linker -> run, against its reference output. No docker.
#
# usage: m3-host.sh            TARGETS="macho-arm64" LEVELS="0 2" m3-host.sh
set -u
. "$(dirname "$0")/lib.sh"
cd "$ROOT"
cargo build --release -q -p mlirllvm --bin mlirllvm || { echo "FAIL: build"; exit 1; }
BIN=$ROOT/target/release/mlirllvm
W=$OUT/m3-host
rm -rf "$W"; mkdir -p "$W/ll"
fail=0
for t in ${TARGETS:-$TARGETS_HOST}; do
    cc=$(cc_of "$t"); run=$(runner_of "$t")
    for o in ${LEVELS:-0 1 2 3}; do
        d=$W/$t.O$o; mkdir -p "$d"; pass=0; failed=""
        while read -r prog srcs; do
            [ "$prog" = exceptions ] && continue
            skipped "$t" "$prog" && continue
            objs=(); ok=1
            for s in $srcs; do
                b=$(basename "${s%.*}")
                ll=$W/ll/$t.$prog.$b.ll
                [ -e "$ll" ] || $cc -S -emit-llvm -O0 -w -Xclang -disable-O0-optnone "$E2E/$s" -o "$ll" || ok=0
                "$BIN" -O$o -mtriple="$(triple "$t")" "$ll" -o "$d/$prog.$b.o" 2> "$d/$prog.$b.err" || ok=0
                objs+=("$d/$prog.$b.o")
            done
            [ $ok = 1 ] && { $cc -w "${objs[@]}" -o "$d/$prog.exe" 2> "$d/$prog.link" || ok=0; }
            if [ $ok = 1 ]; then
                { tmo 60 $run "$d/$prog.exe"; echo "exit=$?"; } > "$d/$prog.out" 2> /dev/null
                cmp -s "$d/$prog.out" "$E2E/expected/$prog.$t.out" || ok=0
            fi
            if [ $ok = 1 ]; then pass=$((pass + 1)); else failed="$failed $prog"; fail=1; fi
        done < <(programs)
        echo "$t O$o: $pass equal${failed:+, FAIL:$failed}"
    done
done
exit $fail
