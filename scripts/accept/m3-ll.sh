#!/usr/bin/env bash
# M3, in the container: each corpus program of each ELF target as LLVM IR (clang -O0, opaque
# pointers), into target/accept/m3/ll/<target>/<program>.<source>.ll.
#   m3-ll.sh <target>...
set -u
. "$(dirname "$0")/lib.sh"
fail=0
for t in "$@"; do
    d=$OUT/m3/ll/$t; mkdir -p "$d"
    flags=$(ll_flags "$t")
    while read -r prog srcs; do
        [ "$prog" = exceptions ] && continue
        skipped "$t" "$prog" && continue
        for s in $srcs; do
            b=$(basename "${s%.*}")
            clang --target="$(triple "$t")" $flags -S -emit-llvm -O0 -w -Xclang -disable-O0-optnone -Xclang -opaque-pointers \
                "$E2E/$s" -o "$d/$prog.$b.ll" || { echo "FAIL ll $t $prog"; fail=1; }
        done
    done < <(programs)
done
exit $fail
