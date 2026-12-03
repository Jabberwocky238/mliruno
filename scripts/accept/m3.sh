#!/usr/bin/env bash
# M3 gate: every corpus program (but exceptions, and what tests/e2e/skip.txt leaves out) through
# clang -O0 -> LLVM IR -> mlirpass --emit=obj at O0..O3 -> the system's linker -> run, on every
# target, equal byte for byte to its reference output; llvm-objdump decodes every object file. Plus R.
set -u
. "$(dirname "$0")/lib.sh"
cd "$ROOT"
export PATH=$HOME/.cargo/bin:$PATH
command -v docker > /dev/null && docker info > /dev/null 2>&1 || { echo "FAIL: docker is not running (colima start)"; exit 1; }
cargo build --release -q -p mlirtarget --bin mlirpass || { echo "FAIL: build"; exit 1; }
MP=$ROOT/target/release/mlirpass
M3=$OUT/m3
rm -rf "$M3"; mkdir -p "$M3"
fail=0

# LLVM IR: Mach-O with this Mac's clang, ELF with the container's.
for t in $TARGETS_HOST; do
    d=$M3/ll/$t; mkdir -p "$d"
    while read -r prog srcs; do
        [ "$prog" = exceptions ] && continue
        skipped "$t" "$prog" && continue
        for s in $srcs; do
            b=$(basename "${s%.*}")
            $(cc_of "$t") -S -emit-llvm -O0 -w -Xclang -disable-O0-optnone "$E2E/$s" -o "$d/$prog.$b.ll" || { echo "FAIL ll $t $prog"; fail=1; }
        done
    done < <(programs)
done
docker run --rm -v "$ROOT:/work" -e ROOT=/work "$IMAGE" bash scripts/accept/m3-ll.sh $TARGETS_DOCKER || fail=1

# Object files, every target and level.
for t in $TARGETS_RUN; do
    for o in 0 1 2 3; do
        d=$M3/$t.O$o; mkdir -p "$d"; n=0; bad=""
        for ll in "$M3/ll/$t"/*.ll; do
            [ -e "$ll" ] || continue
            base=$(basename "$ll" .ll)
            if "$MP" "$ll" --emit=obj --target="$(triple "$t")" -O$o -o "$d/$base.o" 2> "$d/$base.err"; then n=$((n + 1)); else bad="$bad $base"; fail=1; fi
        done
        echo "$t O$o: $n object files${bad:+, FAIL:$bad}"
    done
done

# Mach-O: linked and run here.
for t in $TARGETS_HOST; do
    cc=$(cc_of "$t"); run=$(runner_of "$t")
    for o in 0 1 2 3; do
        d=$M3/$t.O$o; pass=0; failed=""
        while read -r prog srcs; do
            [ "$prog" = exceptions ] && continue
            skipped "$t" "$prog" && continue
            objs=(); for s in $srcs; do b=$(basename "${s%.*}"); objs+=("$d/$prog.$b.o"); done
            ok=1
            $cc -w "${objs[@]}" -o "$d/$prog.exe" 2> "$d/$prog.link" || ok=0
            if [ $ok = 1 ]; then
                { tmo 60 $run "$d/$prog.exe"; echo "exit=$?"; } > "$d/$prog.out" 2> /dev/null
                cmp -s "$d/$prog.out" "$E2E/expected/$prog.$t.out" || ok=0
            fi
            if [ $ok = 1 ]; then pass=$((pass + 1)); else failed="$failed $prog"; fail=1; fi
        done < <(programs)
        echo "$t O$o: $pass equal${failed:+, FAIL:$failed}"
    done
done

# ELF: linked and run in the container (every target's objects decoded there too).
docker run --rm -v "$ROOT:/work" -e ROOT=/work "$IMAGE" bash scripts/accept/m3-run.sh $TARGETS_RUN || fail=1

bash scripts/accept/r.sh || fail=1
if [ $fail = 0 ]; then echo "M3 PASS"; else echo "M3 FAIL"; fi
exit $fail
