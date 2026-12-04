#!/usr/bin/env bash
# The .ll corpus of P3A-3: every tests/e2e program of every target as clang writes it at -O0 and
# -O2, into $OUT/ll-corpus/<target>/<program>.<source>.O<level>.ll (Mach-O with this Mac's clang,
# ELF in the container's). Read by `cargo test -p mlirllvm --test ll_corpus -- --ignored` with
# MLIRLLVM_LL_CORPUS set to that directory.
#   ll_corpus.sh            # every target (the ELF ones through docker)
#   ll_corpus.sh <target>.. # only these (what the container runs)
set -u
. "$(cd "$(dirname "$0")/../../.." && pwd)/scripts/accept/lib.sh"
fail=0
targets=${*:-"$TARGETS_HOST"}
for t in $targets; do
    d=$OUT/ll-corpus/$t; rm -rf "$d"; mkdir -p "$d"
    if in_docker; then cc="clang --target=$(triple "$t") $(ll_flags "$t") -Xclang -opaque-pointers"; else cc=$(cc_of "$t"); fi
    while read -r prog srcs; do
        skipped "$t" "$prog" && continue
        for s in $srcs; do
            b=$(basename "${s%.*}")
            for o in 0 2; do
                extra=""; [ $o = 0 ] && extra="-Xclang -disable-O0-optnone"
                $cc -S -emit-llvm -O$o -w $extra "$E2E/$s" -o "$d/$prog.$b.O$o.ll" || { echo "FAIL ll $t $prog O$o"; fail=1; }
            done
        done
    done < <(programs)
done
if [ $# = 0 ] && ! in_docker; then
    docker run --rm -v "$ROOT:/work" -e ROOT=/work "$IMAGE" bash crates/mlirllvm/scripts/ll_corpus.sh $TARGETS_DOCKER || fail=1
fi
exit $fail
