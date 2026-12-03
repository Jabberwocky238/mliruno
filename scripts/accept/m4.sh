#!/usr/bin/env bash
# M4 gate: ABI conformance. abigen.py writes ~300 functions of random signatures (scalars of every
# width and signedness, floats, pointers, small / mixed / HFA / sret structs by value, variadic
# ones) as a callee and a caller translation unit. On every target, at O0 and O2, our callee
# linked with the system compiler's caller, and our caller with the system compiler's callee, print
# exactly what both sides built by the system compiler print. Plus R.
set -u
. "$(dirname "$0")/lib.sh"
cd "$ROOT"
export PATH=$HOME/.cargo/bin:$PATH
command -v docker > /dev/null && docker info > /dev/null 2>&1 || { echo "FAIL: docker is not running (colima start)"; exit 1; }
cargo build --release -q -p mlirtarget --bin mlirpass || { echo "FAIL: build"; exit 1; }
MP=$ROOT/target/release/mlirpass
M4=$OUT/m4
LEVELS="0 2"
rm -rf "$M4"; mkdir -p "$M4"
python3 scripts/accept/abigen.py "$M4/src" 300 4 || { echo "FAIL: abigen"; exit 1; }
fail=0

for t in $TARGETS_HOST; do
    d=$M4/$t; mkdir -p "$d"
    for s in caller callee; do
        $(cc_of "$t") -S -emit-llvm -O0 -w -Xclang -disable-O0-optnone "$M4/src/$s.c" -o "$d/$s.ll" || { echo "FAIL ll $t $s"; fail=1; }
    done
done
docker run --rm -v "$ROOT:/work" -e ROOT=/work "$IMAGE" bash scripts/accept/m4-docker.sh ll $TARGETS_DOCKER || fail=1

for t in $TARGETS_RUN; do
    for o in $LEVELS; do
        for s in caller callee; do
            "$MP" "$M4/$t/$s.ll" --emit=obj --target="$(triple "$t")" -O$o -o "$M4/$t/$s.O$o.o" 2> "$M4/$t/$s.O$o.err" \
                || { echo "FAIL compile $t $s O$o: $(head -1 "$M4/$t/$s.O$o.err")"; fail=1; }
        done
    done
done

for t in $TARGETS_HOST; do
    d=$M4/$t; cc=$(cc_of "$t"); run=$(runner_of "$t")
    $cc -w -c "$M4/src/caller.c" -o "$d/caller.ref.o" && $cc -w -c "$M4/src/callee.c" -o "$d/callee.ref.o" \
        && $cc "$d/caller.ref.o" "$d/callee.ref.o" -o "$d/ref.exe" || { echo "FAIL $t reference build"; fail=1; continue; }
    { tmo 120 $run "$d/ref.exe"; echo "exit=$?"; } > "$d/ref.out" 2> /dev/null
    n=$(grep -c '^[fr][0-9]' "$d/ref.out")
    for o in $LEVELS; do
        for s in caller callee; do
            [ -e "$d/$s.O$o.o" ] || continue
            case $s in caller) other=callee ;; *) other=caller ;; esac
            b=$s.O$o; ok=1
            $cc "$d/$b.o" "$d/$other.ref.o" -o "$d/$b.exe" 2> "$d/$b.link" || ok=0
            if [ $ok = 1 ]; then
                { tmo 120 $run "$d/$b.exe"; echo "exit=$?"; } > "$d/$b.out" 2> /dev/null
                cmp -s "$d/$b.out" "$d/ref.out" || ok=0
            fi
            if [ $ok = 1 ]; then echo "$t ours=$s O$o: $n lines equal"; else echo "FAIL $t ours=$s O$o: $(cmp "$d/$b.out" "$d/ref.out" 2>&1 | head -1)"; fail=1; fi
        done
    done
done
docker run --rm -v "$ROOT:/work" -e ROOT=/work "$IMAGE" bash scripts/accept/m4-docker.sh run $TARGETS_DOCKER || fail=1

[ "${SKIP_R:-}" ] || bash scripts/accept/r.sh || fail=1
if [ $fail = 0 ]; then echo "M4 PASS"; else echo "M4 FAIL"; fi
exit $fail
