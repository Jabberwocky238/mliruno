#!/usr/bin/env bash
# M4, in the container, for the ELF targets:
#   m4-docker.sh ll <target>...   caller.c / callee.c as LLVM IR into target/accept/m4/<target>/
#   m4-docker.sh run <target>...  the reference (gcc both sides) and, at each level m4.sh compiled,
#                                 our callee with gcc's caller and gcc's callee with our caller,
#                                 each linked, run and compared with the reference
ulimit -c 0
set -u
. "$(dirname "$0")/lib.sh"
mode=$1; shift
SRC=$OUT/m4/src
fail=0
for t in "$@"; do
    d=$OUT/m4/$t; mkdir -p "$d"
    if [ "$mode" = ll ]; then
        for s in caller callee; do
            # shellcheck disable=SC2046
            clang --target="$(triple "$t")" $(ll_flags "$t") -S -emit-llvm -O0 -w -Xclang -disable-O0-optnone -Xclang -opaque-pointers \
                "$SRC/$s.c" -o "$d/$s.ll" || { echo "FAIL ll $t $s"; fail=1; }
        done
        continue
    fi
    cc=$(ld_of "$t"); libs=$(libs_of "$t"); run=$(runner_of "$t")
    # shellcheck disable=SC2086
    ccc=${cc%% -nostartfiles*}   # compiling only: without the bare RV32 runtime's sources
    $ccc -w -c "$SRC/caller.c" -o "$d/caller.ref.o" && $ccc -w -c "$SRC/callee.c" -o "$d/callee.ref.o" \
        && $cc "$d/caller.ref.o" "$d/callee.ref.o" -o "$d/ref.exe" $libs || { echo "FAIL $t reference build"; fail=1; continue; }
    { tmo 120 $run "$d/ref.exe"; echo "exit=$?"; } > "$d/ref.out" 2> /dev/null
    for obj in "$d"/*.O?.o; do
        [ -e "$obj" ] || continue
        b=$(basename "$obj" .o)
        case $b in caller.*) other=callee ;; *) other=caller ;; esac
        ok=1
        # shellcheck disable=SC2086
        $cc "$obj" "$d/$other.ref.o" -o "$d/$b.exe" $libs 2> "$d/$b.link" || ok=0
        if [ $ok = 1 ]; then
            { tmo 120 $run "$d/$b.exe"; echo "exit=$?"; } > "$d/$b.out" 2> /dev/null
            cmp -s "$d/$b.out" "$d/ref.out" || ok=0
        fi
        n=$(grep -c '^[fr][0-9]' "$d/ref.out")
        if [ $ok = 1 ]; then echo "$t ours=${b%%.*} ${b##*.}: $n lines equal"; else echo "FAIL $t ours=${b%%.*} ${b##*.}: $(cmp "$d/$b.out" "$d/ref.out" 2>&1 | head -1)"; fail=1; fi
    done
done
exit $fail
