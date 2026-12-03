#!/usr/bin/env bash
# M3, in the container: the object files m3.sh compiled (target/accept/m3/<target>.O<n>/) read
# back by llvm-objdump (every instruction decoded), and each ELF target's linked and run against
# its reference output.
#   m3-run.sh <target>...
ulimit -c 0
set -u
. "$(dirname "$0")/lib.sh"
OBJDUMP=${OBJDUMP:-$(command -v llvm-objdump || command -v llvm-objdump-14)}
fail=0
for t in "$@"; do
    cc=$(cc_of "$t"); run=$(runner_of "$t")
    # Libraries after the objects (gcc links --as-needed): libm, and libatomic for __atomic_*.
    libs="-lm"
    case $t in
        elf-i686 | elf-mipsel) cc="$cc -no-pie"; libs="$libs -latomic" ;;
        elf-mips64el) cc="$cc -static"; libs="$libs -latomic" ;;
        elf-aarch64 | elf-x86_64) libs="$libs -latomic" ;;
        elf-riscv32) libs="" ;;
    esac
    for o in 0 1 2 3; do
        d=$OUT/m3/$t.O$o; [ -d "$d" ] || continue
        pass=0; failed=""
        for obj in "$d"/*.o; do
            [ -e "$obj" ] || continue
            if $OBJDUMP -d "$obj" 2>&1 | grep -qiE "<unknown>|invalid|error"; then
                echo "FAIL objdump $t O$o $(basename "$obj")"; fail=1
            fi
        done
        case $t in macho-*) continue ;; esac
        while read -r prog srcs; do
            [ "$prog" = exceptions ] && continue
            skipped "$t" "$prog" && continue
            objs=""; for s in $srcs; do b=$(basename "${s%.*}"); objs="$objs $d/$prog.$b.o"; done
            ok=1
            # shellcheck disable=SC2086
            $cc -w $objs -o "$d/$prog.exe" $libs 2> "$d/$prog.link" || ok=0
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
