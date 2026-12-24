#!/bin/sh
# 端到端检查（全走 mliruno）：rustc + 本后端把 .rs 直接编成 aarch64 目标文件（MIR → llvm 方言 → mem2reg / 规范化 / CSE
# → 选指令 → 寄存器分配 → ELF），与 C 驱动、glibc 静态链接，在 qemu-aarch64 里跑，比对普通 rustc 编出来的结果。
#
# 需要：
# - docker 镜像 mliruno-cross（aarch64-linux-gnu-gcc 编 C 驱动并链接、qemu-aarch64 运行）
# - rustc +nightly 装了 aarch64-unknown-linux-gnu 目标
set -e
here=$(cd "$(dirname "$0")" && pwd)
root=$(dirname "$here")
(cd "$root" && cargo build -q)
backend=$(ls "$root"/target/debug/librustc_codegen_mliruno.* | grep -E '\.(dylib|so)$' | head -1)
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
names="basic globals arith regs args narrow"

for n in $names; do cp "$here/${n}_driver.c" "$out/"; done
# O0 时 core 里的前置条件检查会调 panic：带上目标的 libcore（与 compiler_builtins）
sysroot=$(rustc +nightly --print sysroot)/lib/rustlib/aarch64-unknown-linux-gnu/lib
cp "$sysroot"/libcore-*.rlib "$out/libcore.rlib"
cp "$sysroot"/libcompiler_builtins-*.rlib "$out/libcb.rlib"
# 有 <名字>_peer.rs 的另带一个目标文件：互相调用的另一方，总由普通 rustc 编
for n in $names; do
    if [ -f "$here/${n}_peer.rs" ]; then rustc +nightly --target aarch64-unknown-linux-gnu --crate-type=lib -Cpanic=abort -O --emit=obj -o "$out/${n}_peer.o" "$here/${n}_peer.rs" 2>/dev/null; fi
    rustc +nightly --target aarch64-unknown-linux-gnu --crate-type=lib -Cpanic=abort -O --emit=obj -o "$out/ref_$n.o" "$here/$n.rs" 2>/dev/null
    for opt in "" -O; do
        rustc +nightly -Zcodegen-backend="$backend" --target aarch64-unknown-linux-gnu --crate-type=lib --edition=2024 -Cpanic=abort -Ccodegen-units=1 $opt --emit=obj -o "$out/$n$opt.o" "$here/$n.rs" 2>/dev/null
    done
done
(cd "$out" && tar cf - .) | docker run --rm -i mliruno-cross sh -c '
    mkdir /w && cd /w && tar xf - && fail=0
    link() { aarch64-linux-gnu-gcc -static -o "$1" "$2" "$3" $(ls ${n}_peer.o 2>/dev/null) libcore.rlib libcb.rlib; }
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
