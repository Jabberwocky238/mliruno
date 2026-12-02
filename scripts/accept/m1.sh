#!/usr/bin/env bash
# M1 gate: object files and the llc-style command line. Every function of the machine_code test
# modules becomes an object file for each target at -O0..-O3 (`mlirpass --emit=obj`), which
# llvm-objdump reads back (instructions, relocation kinds), which links with a C driver and runs
# (Mach-O here, ELF in the container under qemu), printing what the driver linked with the C
# reference prints; COFF links with MinGW. Then the regression gate R.
set -u
. "$(dirname "$0")/lib.sh"
export PATH=$HOME/.cargo/bin:$PATH
fail=0
cd "$ROOT"
cargo build --release -q -p mlirtarget --bin mlirpass || { echo "FAIL build"; exit 1; }
M1=$OUT/m1
rm -rf "$M1"; mkdir -p "$M1"
# <target> <modules> (run.mlir is i64; run32 / run32f i32 and floats: what each backend takes)
specs="macho-arm64:run macho-x86_64:run elf-aarch64:run elf-x86_64:run coff-x86_64:run
       elf-mips64el:run,run32,run32f elf-i686:run32,run32f elf-mipsel:run32,run32f elf-riscv32:run32"
n=0
for spec in $specs; do
    t=${spec%%:*}
    for m in $(echo "${spec#*:}" | tr , ' '); do
        for o in 0 1 2 3; do
            if target/release/mlirpass "crates/mlirllvm/tests/machine_code/$m.mlir" --emit=obj --target="$(triple "$t")" -O$o -o "$M1/$m.$t.O$o.o" 2> "$M1/$m.$t.O$o.err"; then
                n=$((n + 1))
            else
                echo "FAIL compile $t $m O$o: $(head -2 "$M1/$m.$t.O$o.err")"; fail=1
            fi
        done
    done
done
echo "ok   $n object files"
OBJDUMP=$(xcrun -f llvm-objdump 2> /dev/null || command -v llvm-objdump) bash scripts/accept/m1-link.sh $TARGETS_HOST || fail=1
docker run --rm -v "$ROOT:/work" -e ROOT=/work "$IMAGE" bash scripts/accept/m1-link.sh $TARGETS_DOCKER $TARGETS_LINK_ONLY || fail=1
bash scripts/accept/r.sh || fail=1
runs=$(ls "$M1"/*.exe.out 2> /dev/null | wc -l | tr -d ' ')
[ $fail = 0 ] && echo "M1 PASS: $n object files, $runs runs equal to the C reference" || echo "M1 FAIL"
exit $fail
