#!/bin/sh
# RV32（rv32imafdc / ilp32d）端到端对拍：progs/<名>.mlir 分别经
#   ours：ulang -target riscv32（scf→cf、ArithToRiscv、RiscvRegAlloc、mlirtarget ELF32）
#   ref ：mlir-opt（降到 llvm，index 32 位）→ mlir-translate → llc
# 编成目标文件，与 progs/<名>_driver.c（容器里 gcc 编，裸机、不用 libc）及 start.c 链接，在 qemu-riscv32 里跑，比对输出。
# 需要：ulang（ULANG，缺省 target/release/ulang）、~/llvm-project 的 mlir-opt / mlir-translate（MLIR_BIN）、llc（LLVM_BIN）、ld.lld（LLD）、docker 镜像 mliruno-cross。
# 参数：要跑的程序名（缺省全部）。
set -e
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)
ulang=${ULANG:-$repo/target/release/ulang}
llvm=${MLIR_BIN:-$HOME/llvm-project/build-mlir/bin}
llvm_bin=${LLVM_BIN:-$HOME/llvm-project/build/bin}
lld=${LLD:-$HOME/llvm-project/build/bin/ld.lld}
names=${*:-$(cd "$here/progs" && ls *.mlir | sed 's/\.mlir$//')}
names=$(echo $names)
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
ib=index-bitwidth=32
cflags="-march=rv32imafdc -mabi=ilp32d -O1 -ffreestanding -fno-builtin -nostdlib -w"

cp "$here/start.c" "$out/"
for n in $names; do cp "$here/progs/${n}_driver.c" "$out/"; done
(cd "$out" && tar cf - *.c) | docker run --rm -i mliruno-cross sh -c "
    mkdir /w && cd /w && tar xf - &&
    for f in *.c; do riscv64-unknown-elf-gcc $cflags -c \$f -o \${f%.c}.o || exit 1; done &&
    tar cf - *.o" | (cd "$out" && tar xf -)

for n in $names; do
    src="$here/progs/$n.mlir"
    "$llvm/mlir-opt" "$src" --expand-strided-metadata --lower-affine --convert-scf-to-cf --convert-math-to-llvm --convert-arith-to-llvm="$ib" --convert-index-to-llvm="$ib" \
        --finalize-memref-to-llvm="$ib" --convert-cf-to-llvm="$ib" --convert-func-to-llvm="$ib" --reconcile-unrealized-casts -o "$out/$n.ll.mlir"
    "$llvm/mlir-translate" --mlir-to-llvmir "$out/$n.ll.mlir" -o "$out/$n.ll"
    "$llvm_bin/llc" -mtriple=riscv32 -mattr=+m,+a,+f,+d,+c -target-abi=ilp32d -O2 -filetype=obj "$out/$n.ll" -o "$out/ref_$n.o"
    "$ulang" -target riscv32 -march=rv32imafdc -c "$src" -o "$out/$n.o"
    "$lld" -static -e _start -o "$out/x_ref_$n" "$out/start.o" "$out/${n}_driver.o" "$out/ref_$n.o"
    "$lld" -static -e _start -o "$out/x_$n" "$out/start.o" "$out/${n}_driver.o" "$out/$n.o"
done
(cd "$out" && tar cf - x_*) | docker run --rm -i mliruno-cross sh -c '
    mkdir /w && cd /w && tar xf - && fail=0
    for n in '"$names"'; do
        qemu-riscv32 ./x_ref_$n > exp.txt 2>&1; echo "exit $?" >> exp.txt
        qemu-riscv32 ./x_$n > got.txt 2>&1; echo "exit $?" >> got.txt
        if cmp -s exp.txt got.txt; then echo "ok $n ($(wc -l < exp.txt) 行)"
        else echo "FAIL $n"; diff exp.txt got.txt | head -20; fail=1; fi
    done
    exit $fail'
