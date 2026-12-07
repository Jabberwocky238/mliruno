#!/bin/sh
# 端到端检查（全走 mliruno）：ulang 把 .rs 编成 aarch64 目标文件（rustc + 本后端 → llvm 方言 → mem2reg / 规范化 / CSE
# → 选指令 → 寄存器分配 → ELF），与 C 驱动、glibc 静态链接，在 qemu-aarch64 里跑，比对普通 rustc 编出来的结果。
#
# 需要：
# - ULANG：ulang 可执行文件（缺省 <仓库>/target/release/ulang）
# - docker 镜像 mliruno-cross（aarch64-linux-gnu-gcc 编 C 驱动并链接、qemu-aarch64 运行）
# - rustc +nightly 装了 aarch64-unknown-linux-gnu 目标
set -e
here=$(cd "$(dirname "$0")" && pwd)
root=$(dirname "$here")
repo=$(cd "$root/../.." && pwd)
ulang=${ULANG:-$repo/target/release/ulang}
(cd "$root" && cargo build -q)
export ULANG_RUSTC_BACKEND=$(ls "$root"/target/debug/librustc_codegen_mliruno.* | grep -E '\.(dylib|so)$' | head -1)
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
names="basic globals arith regs args"

for n in $names; do cp "$here/${n}_driver.c" "$out/"; done
# O0 时 core 里的前置条件检查会调 panic：带上目标的 libcore（与 compiler_builtins）
sysroot=$(rustc +nightly --print sysroot)/lib/rustlib/aarch64-unknown-linux-gnu/lib
cp "$sysroot"/libcore-*.rlib "$out/libcore.rlib"
cp "$sysroot"/libcompiler_builtins-*.rlib "$out/libcb.rlib"
for n in $names; do
    rustc +nightly --target aarch64-unknown-linux-gnu --crate-type=lib -Cpanic=abort -O --emit=obj -o "$out/ref_$n.o" "$here/$n.rs" 2>/dev/null
    for opt in "" -O; do
        "$ulang" -target aarch64 $opt -c "$here/$n.rs" -o "$out/$n$opt.o" 2>/dev/null
    done
done
(cd "$out" && tar cf - .) | docker run --rm -i mliruno-cross sh -c '
    mkdir /w && cd /w && tar xf - && fail=0
    link() { aarch64-linux-gnu-gcc -static -o "$1" "$2" "$3" libcore.rlib libcb.rlib; }
    for n in '"$names"'; do
        aarch64-linux-gnu-gcc -w -O1 -c ${n}_driver.c -o ${n}_driver.o
        link x_ref_$n ${n}_driver.o ref_$n.o
        qemu-aarch64 ./x_ref_$n > exp.txt 2>&1 || true
        for v in $n $n-O; do
            if link x_$v ${n}_driver.o $v.o && qemu-aarch64 ./x_$v > got.txt 2>&1 && cmp -s exp.txt got.txt; then echo "ok $v"
            else echo "FAIL $v"; diff exp.txt got.txt | head -10; fail=1; fi
        done
    done
    exit $fail'
