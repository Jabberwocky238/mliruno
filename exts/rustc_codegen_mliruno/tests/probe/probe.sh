#!/bin/sh
# 探测程序：常见 Rust 写法，O0 / -O 用本后端编，与普通 rustc（LLVM，同一优化级别）编出来的结果比对：
# 与 C 驱动（driver.c）、musl 静态链接，在 qemu 里跑。O0 开着溢出检查，panic 时驱动打印 PANIC。
# 用法：probe.sh <riscv64|aarch64|x86_64> [名字…]    （不给名字跑 SRC 下全部）
# 需要：musl（MUSL_RV64 / MUSL_A64 / MUSL_X64，缺省 ~/.cache/mliruno/musl/<arch>/usr，Alpine 的 musl-dev 解开即得）、
#       ld.lld（LLD）、docker 镜像 mliruno-cross（交叉 gcc 编驱动、qemu 运行；容器里的 bfd ld 会崩，所以在本机链接）。
#       BACKEND 指定后端 dylib（缺省 target/debug）、OUT 指定产物目录（缺省 mktemp）、SRC 指定程序目录（缺省 src/）。
# 输出：每个程序每个级别一行 ok / WRONG / COMPILEFAIL / LINKFAIL，另有指令数（insn，对比 LLVM -O）。
P=$(cd "$(dirname "$0")" && pwd)
arch=${1:-riscv64}; [ $# -gt 0 ] && shift
names="$*"
src=${SRC:-$P/src}
root=$(dirname "$(dirname "$P")")
backend=${BACKEND:-$(ls "$root"/target/debug/librustc_codegen_mliruno.* | grep -E '\.(dylib|so)$' | head -1)}
lld=${LLD:-$HOME/llvm-project/build-lld/bin/ld.lld}
OBJ=$HOME/llvm-project/build/bin/llvm-objdump
case $arch in
  riscv64) tgt=riscv64gc-unknown-linux-gnu; musl=${MUSL_RV64:-$HOME/.cache/mliruno/musl/riscv64/usr}; qemu=qemu-riscv64
           cc='riscv64-unknown-elf-gcc -march=rv64gc -mabi=lp64d' ;;
  x86_64)  tgt=x86_64-unknown-linux-gnu; musl=${MUSL_X64:-$HOME/.cache/mliruno/musl/x86_64/usr}; qemu=qemu-x86_64
           cc='x86_64-linux-gnu-gcc -nostdinc' ;;
  aarch64) tgt=aarch64-unknown-linux-gnu; musl=${MUSL_A64:-$HOME/.cache/mliruno/musl/aarch64/usr}; qemu=qemu-aarch64
           cc='aarch64-linux-gnu-gcc -nostdinc' ;;
  *) echo "不认识的架构 $arch"; exit 2 ;;
esac
crt=$musl; [ -f "$crt/crt1.o" ] || crt=$musl/lib
out=${OUT:-$(mktemp -d)}/$arch; rm -rf "$out"; mkdir -p "$out/m"
sysroot=$(rustc +nightly --print sysroot)/lib/rustlib/$tgt/lib
rlibs="$(ls "$sysroot"/libcore-*.rlib) $(ls "$sysroot"/libcompiler_builtins-*.rlib)"
# C 驱动在容器里编（musl 的头文件），带出 libgcc.a
cp "$P/driver.c" "$out/"; cp -r "$musl/include" "$out/m/include"
(cd "$out" && tar cf - driver.c m/include) | docker run --rm -i mliruno-cross sh -c "
  mkdir /w && cd /w && tar xf - && $cc -w -O1 -isystem /w/m/include -c driver.c -o driver.o &&
  cp \$($cc -print-libgcc-file-name) libgcc.a && tar cf - driver.o libgcc.a" | (cd "$out" && tar xf -)
link() { "$lld" -static -o "$1" "$crt/crt1.o" "$crt/crti.o" "$out/driver.o" "$2" "$crt/libc.a" $rlibs "$out/libgcc.a" "$crt/crtn.o"; }
ninsn() { $OBJ -d "$1" 2>/dev/null | grep -cE '^\s+[0-9a-f]+:'; }
[ -n "$names" ] || names=$(cd "$src" && ls *.rs | sed 's/\.rs$//' | tr '\n' ' ')
for n in $names; do f=$src/$n.rs
  for lv in O0 O; do
    if [ $lv = O ]; then opt=-O; else opt=; fi
    rustc +nightly --target $tgt --crate-type=lib --edition=2024 -Cpanic=abort $opt --emit=obj -o "$out/ref_${n}_$lv.o" "$f" 2>"$out/ref_${n}_$lv.err" || echo "REFFAIL $n $lv"
    link "$out/x_ref_${n}_$lv" "$out/ref_${n}_$lv.o"
    if rustc +nightly -Zcodegen-backend="$backend" --target $tgt --crate-type=lib --edition=2024 -Cpanic=abort -Ccodegen-units=1 $opt --emit=obj -o "$out/${n}_$lv.o" "$f" 2>"$out/${n}_$lv.err"; then
      link "$out/x_${n}_$lv" "$out/${n}_$lv.o" 2>>"$out/${n}_$lv.err" || echo "LINKFAIL $n $lv: $(head -c 300 "$out/${n}_$lv.err")"
      echo "insn $n ref=$(ninsn "$out/ref_${n}_O.o") $lv=$(ninsn "$out/${n}_$lv.o")"
    else
      echo "COMPILEFAIL $n $lv: $(grep -m2 -E 'error|不支持|panicked' "$out/${n}_$lv.err" | head -c 400)"
    fi
  done
done
(cd "$out" && tar cf - x_*) | docker run --rm -i mliruno-cross sh -c "
  mkdir /w && cd /w && tar xf -
  for n in $names; do for lv in O0 O; do
    [ -f x_ref_\${n}_\$lv ] || continue
    exp=\$(timeout 20 $qemu ./x_ref_\${n}_\$lv 2>&1)
    [ -f x_\${n}_\$lv ] || continue
    got=\$(timeout 20 $qemu ./x_\${n}_\$lv 2>&1); rc=\$?
    if [ \"\$got\" = \"\$exp\" ]; then echo \"ok \$n \$lv \$exp\"; else echo \"WRONG \$n \$lv rc=\$rc want=\$exp got=\$(echo \$got | head -c 200)\"; fi
  done; done"
