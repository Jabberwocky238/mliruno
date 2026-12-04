#!/usr/bin/env bash
# P3A-3's corpus: clang's LLVM IR for every tests/e2e program (but what skip.txt leaves out; the
# C++ one with clang++), every target, at -O0 and -O2, into target/accept/ll-corpus/<target>/
# <program>.<source>.O<n>.ll. Mach-O with this Mac's clang; ELF with the container's clang, if
# docker is running (else only the Mach-O targets are written, and said so).
#
#   ll_corpus.sh                 every target
#   ll_corpus.sh <target>...     only these (in the container: ELF targets)
set -u
. "$(dirname "$0")/lib.sh"
cd "$ROOT"
DIR=$OUT/ll-corpus
fail=0

# ll <target> <clang> <flags...>: the IR of every program for the target (`clang++` for C++)
ll() {
    local t=$1 cc=$2; shift 2
    local d=$DIR/$t; mkdir -p "$d"
    local n=0
    while read -r prog srcs; do
        skipped "$t" "$prog" && continue
        for s in $srcs; do
            b=$(basename "${s%.*}")
            c=$cc; case $s in *.cpp) c=${cc}++ ;; esac
            for o in 0 2; do
                if $c "$@" -S -emit-llvm -O$o -w -Xclang -disable-O0-optnone "$E2E/$s" -o "$d/$prog.$b.O$o.ll"; then n=$((n + 1)); else echo "FAIL ll $t $prog -O$o"; fail=1; fi
            done
        done
    done < <(programs)
    echo "$t: $n files"
}

if [ $# -gt 0 ]; then
    for t in "$@"; do ll "$t" clang --target="$(triple "$t")" $(ll_flags "$t"); done
    exit $fail
fi

rm -rf "$DIR"
for t in $TARGETS_HOST; do
    ll "$t" $(cc_of "$t")
done
if command -v docker > /dev/null && docker info > /dev/null 2>&1; then
    docker run --rm -v "$ROOT:/work" -e ROOT=/work "$IMAGE" bash scripts/accept/ll_corpus.sh $TARGETS_DOCKER || fail=1
else
    echo "docker is not running: the ELF targets are not written"
fi
exit $fail
