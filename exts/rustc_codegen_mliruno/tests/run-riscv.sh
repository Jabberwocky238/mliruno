#!/bin/sh
# 端到端检查（全走 mliruno）：rustc + 本后端把 .rs 直接编成 riscv64 目标文件（MIR → llvm 方言 → mem2reg / 规范化 / CSE
# → 选指令 → 寄存器分配 → ELF），与 C 驱动、musl 静态链接，在 qemu-riscv64 里跑，比对普通 rustc 编出来的结果。
#
# 需要：
# - MUSL_RV64：riscv64 的 musl，目录里有 crt1.o crti.o crtn.o libc.a 与 include/（Alpine 的 musl-dev apk 解开即得）
# - LLD：ld.lld（缺省 ~/llvm-project/build-lld/bin/ld.lld）
# - docker 镜像 mliruno-cross（riscv64-unknown-elf-gcc 编 C 驱动、qemu-riscv64 运行；容器里的 bfd ld 会崩，所以在本机链接）
set -e
here=$(cd "$(dirname "$0")" && pwd)
root=$(dirname "$here")
lld=${LLD:-$HOME/llvm-project/build-lld/bin/ld.lld}
musl=${MUSL_RV64:?请把 MUSL_RV64 设为 riscv64 musl 的目录}
(cd "$root" && cargo build -q)
backend=$(ls "$root"/target/debug/librustc_codegen_mliruno.* | grep -E '\.(dylib|so)$' | head -1)
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
names="basic globals arith regs args narrow"

# C 驱动在容器里编，带出 libgcc.a
mkdir -p "$out/m"
cp -r "$musl/include" "$out/m/include"
for n in $names; do cp "$here/${n}_driver.c" "$out/"; done
(cd "$out" && tar cf - *.c m/include) | docker run --rm -i mliruno-cross sh -c '
    mkdir /w && cd /w && tar xf - &&
    for f in *_driver.c; do riscv64-unknown-elf-gcc -w -O1 -march=rv64gc -mabi=lp64d -isystem /w/m/include -c $f -o ${f%.c}.o; done &&
    cp $(riscv64-unknown-elf-gcc -march=rv64gc -mabi=lp64d -print-libgcc-file-name) libgcc.a &&
    tar cf - *_driver.o libgcc.a' | (cd "$out" && tar xf -)

# O0 时 core 里的前置条件检查会调 panic：带上目标的 libcore（与 compiler_builtins）
sysroot=$(rustc +nightly --print sysroot)/lib/rustlib/riscv64gc-unknown-linux-gnu/lib
rlibs="$(ls "$sysroot"/libcore-*.rlib) $(ls "$sysroot"/libcompiler_builtins-*.rlib)"
link() { "$lld" -static -o "$1" "$musl/crt1.o" "$musl/crti.o" "$2" "$3" $(ls "$out/${n}_peer.o" 2>/dev/null) "$musl/libc.a" $rlibs "$out/libgcc.a" "$musl/crtn.o"; }
# 有 <名字>_peer.rs 的另带一个目标文件：互相调用的另一方，总由普通 rustc 编
for n in $names; do
    if [ -f "$here/${n}_peer.rs" ]; then rustc +nightly --target riscv64gc-unknown-linux-gnu --crate-type=lib -Cpanic=abort -O --emit=obj -o "$out/${n}_peer.o" "$here/${n}_peer.rs" 2>/dev/null; fi
    rustc +nightly --target riscv64gc-unknown-linux-gnu --crate-type=lib -Cpanic=abort -O --emit=obj -o "$out/ref_$n.o" "$here/$n.rs" 2>/dev/null
    link "$out/x_ref_$n" "$out/${n}_driver.o" "$out/ref_$n.o"
    for opt in "" -O; do
        rustc +nightly -Zcodegen-backend="$backend" --target riscv64gc-unknown-linux-gnu --crate-type=lib --edition=2024 -Cpanic=abort -Ccodegen-units=1 $opt --emit=obj -o "$out/$n$opt.o" "$here/$n.rs" 2>/dev/null
        link "$out/x_$n$opt" "$out/${n}_driver.o" "$out/$n$opt.o"
    done
done
(cd "$out" && tar cf - x_*) | docker run --rm -i mliruno-cross sh -c '
    mkdir /w && cd /w && tar xf - && fail=0
    for n in '"$names"'; do
        qemu-riscv64 ./x_ref_$n > exp.txt 2>&1 || true
        for v in $n $n-O; do
            if qemu-riscv64 ./x_$v > got.txt 2>&1 && cmp -s exp.txt got.txt; then echo "ok $v"
            else echo "FAIL $v"; diff exp.txt got.txt | head -10; fail=1; fi
        done
    done
    exit $fail'
