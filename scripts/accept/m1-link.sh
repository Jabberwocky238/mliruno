#!/usr/bin/env bash
# M1, the part that links and runs: each object file target/accept/m1/<module>.<target>.O<n>.o
# (m1.sh wrote them) linked with tests/e2e/obj/<driver>.c and run, against the same driver linked
# with <driver>_ref.c; llvm-objdump reads each back (every instruction decoded, every relocation of
# the kinds the target has). Link-only targets are linked, not run.
#   m1-link.sh <target>...
set -u
. "$(dirname "$0")/lib.sh"
M1=$OUT/m1
OBJDUMP=${OBJDUMP:-$(command -v llvm-objdump || command -v llvm-objdump-14)}
CF="-fno-builtin -ffp-contract=off -w"
driver() { case $1 in run) echo run64 ;; *) echo "$1" ;; esac; }
# The relocation types each target's calls are written with.
relocs_of() {
    case $1 in
        macho-arm64) echo "ARM64_RELOC_BRANCH26" ;;
        macho-x86_64) echo "X86_64_RELOC_BRANCH" ;;
        elf-aarch64) echo "R_AARCH64_CALL26" ;;
        elf-x86_64) echo "R_X86_64_PLT32" ;;
        elf-i686) echo "R_386_32" ;;
        elf-mipsel) echo "R_MIPS_HI16 R_MIPS_LO16" ;;
        elf-mips64el) echo "R_MIPS_HIGHEST R_MIPS_HIGHER R_MIPS_HI16 R_MIPS_LO16" ;;
        elf-riscv32) echo "R_RISCV_CALL_PLT" ;;
        coff-x86_64) echo "IMAGE_REL_AMD64_REL32" ;;
    esac
}
fail=0
for t in "$@"; do
    cc=$(cc_of "$t"); run=$(runner_of "$t")
    # Absolute calls (i386 `R_386_32`, MIPS `HI16`/`LO16`): a position-dependent executable; n64's
    # `HIGHEST`/`HIGHER` to a shared library's function would need a PLT below 4 GiB: static.
    case $t in elf-i686 | elf-mipsel) cc="$cc -no-pie" ;; elf-mips64el) cc="$cc -static" ;; esac
    for obj in "$M1"/*."$t".O?.o; do
        [ -e "$obj" ] || continue
        base=$(basename "$obj" .o); m=${base%%.*}; d=$(driver "$m"); lvl=${base##*.}
        # (b) read back
        dis=$($OBJDUMP -dr "$obj" 2>&1)
        if echo "$dis" | grep -qiE "<unknown>|invalid|error"; then echo "FAIL objdump $t $m $lvl"; echo "$dis" | grep -iE "<unknown>|invalid|error" | head -3; fail=1; continue; fi
        for r in $(relocs_of "$t"); do
            echo "$dis" | grep -q "$r" || { echo "FAIL relocs $t $m $lvl: no $r"; fail=1; }
        done
        # (c)/(d) link and run
        exe=$M1/$base.exe
        if ! $cc $CF "$E2E/obj/$d.c" "$obj" -o "$exe" -lm 2> "$exe.err"; then echo "FAIL link $t $m $lvl: $(head -3 "$exe.err" | tr '\n' ' ')"; fail=1; continue; fi
        case " $TARGETS_LINK_ONLY " in *" $t "*) echo "ok   link $t $m $lvl"; continue ;; esac
        ref=$M1/$m.$t.ref
        if [ ! -e "$ref.out" ]; then
            $cc $CF "$E2E/obj/$d.c" "$E2E/obj/${d}_ref.c" -o "$ref" -lm || { echo "FAIL ref $t $m"; fail=1; continue; }
            (tmo 60 $run "$ref" > "$ref.out" 2>&1; echo "exit=$?" >> "$ref.out")
        fi
        (tmo 60 $run "$exe" > "$exe.out" 2>&1; echo "exit=$?" >> "$exe.out")
        if cmp -s "$ref.out" "$exe.out"; then echo "ok   run  $t $m $lvl"; else echo "FAIL run  $t $m $lvl"; diff "$ref.out" "$exe.out" | head -6; fail=1; fi
    done
done
exit $fail
