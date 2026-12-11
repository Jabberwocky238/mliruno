#!/bin/sh
# 探测程序：16 个常见 Rust 写法，O0 / -O 用本后端编，与普通 rustc（LLVM -O）的结果比对。
# 用法：probe.sh <riscv64|aarch64> [名字…]    （不给名字跑 src/ 下全部）
# 需要：MUSL_RV64（缺省 ~/.cache/mliruno/musl/riscv64/usr）、ld.lld、docker 镜像 mliruno-cross；
#       OUT 指定产物目录（缺省 mktemp）。aarch64 只编译不运行。
P=$(cd "$(dirname "$0")" && pwd)
arch=${1:-riscv64}; [ $# -gt 0 ] && shift
names="$*"
root=$(dirname "$(dirname "$P")")
backend=${BACKEND:-$(ls "$root"/target/debug/librustc_codegen_mliruno.* | grep -E '\.(dylib|so)$' | head -1)}
lld=$HOME/llvm-project/build-lld/bin/ld.lld
OBJ=$HOME/llvm-project/build/bin/llvm-objdump
case $arch in
  riscv64) tgt=riscv64gc-unknown-linux-gnu; musl=${MUSL_RV64:-$HOME/.cache/mliruno/musl/riscv64/usr}; qemu=qemu-riscv64 ;;
  aarch64) tgt=aarch64-unknown-linux-gnu; qemu=qemu-aarch64 ;;
esac
out=${OUT:-$(mktemp -d)}/$arch; rm -rf $out; mkdir -p $out
sysroot=$(rustc +nightly --print sysroot)/lib/rustlib/$tgt/lib
rlibs="$(ls "$sysroot"/libcore-*.rlib) $(ls "$sysroot"/libcompiler_builtins-*.rlib)"
cp $P/driver.c $out/
if [ $arch = riscv64 ]; then
  mkdir -p $out/m; cp -r $musl/include $out/m/include
  (cd $out && tar cf - driver.c m/include) | docker run --rm -i mliruno-cross sh -c '
    mkdir /w && cd /w && tar xf - && riscv64-unknown-elf-gcc -w -O1 -march=rv64gc -mabi=lp64d -isystem /w/m/include -c driver.c -o driver.o &&
    cp $(riscv64-unknown-elf-gcc -march=rv64gc -mabi=lp64d -print-libgcc-file-name) libgcc.a && tar cf - driver.o libgcc.a' | (cd $out && tar xf -)
else
  (cd $out && tar cf - driver.c) | docker run --rm -i mliruno-cross sh -c 'mkdir /w && cd /w && tar xf - && aarch64-linux-gnu-gcc -w -O1 -c driver.c -o driver.o && tar cf - driver.o' | (cd $out && tar xf -)
fi
link() {
  if [ $arch = riscv64 ]; then "$lld" -static -o "$1" "$musl/crt1.o" "$musl/crti.o" $out/driver.o "$2" "$musl/libc.a" $rlibs "$out/libgcc.a" "$musl/crtn.o"
  else cp "$2" "$1.o"; fi
}
ninsn() { $OBJ -d "$1" 2>/dev/null | grep -cE '^\s+[0-9a-f]+:'; }
[ -n "$names" ] || names=$(cd $P/src && ls *.rs | sed 's/\.rs$//')
for n in $names; do f=$P/src/$n.rs
  rustc +nightly --target $tgt --crate-type=lib --edition=2024 -Cpanic=abort -O --emit=obj -o $out/ref_$n.o $f 2>$out/ref_$n.err || echo "REFFAIL $n"
  link $out/x_ref_$n $out/ref_$n.o
  for lv in O0 O; do
    if [ $lv = O ]; then opt=-O; else opt=; fi
    if rustc +nightly -Zcodegen-backend="$backend" --target $tgt --crate-type=lib --edition=2024 -Cpanic=abort -Ccodegen-units=1 $opt --emit=obj -o $out/${n}_$lv.o $f 2>$out/${n}_$lv.err; then
      link $out/x_${n}_$lv $out/${n}_$lv.o 2>>$out/${n}_$lv.err || echo "LINKFAIL $n $lv: $(head -c 300 $out/${n}_$lv.err)"
      echo "insn $n ref=$(ninsn $out/ref_$n.o) $lv=$(ninsn $out/${n}_$lv.o)"
    else
      echo "COMPILEFAIL $n $lv: $(grep -m2 -E 'error|不支持|panicked' $out/${n}_$lv.err | head -c 400)"
    fi
  done
done
if [ $arch = riscv64 ]; then
(cd $out && tar cf - x_*) | docker run --rm -i mliruno-cross sh -c '
  mkdir /w && cd /w && tar xf -
  for r in x_ref_*; do n=${r#x_ref_}; exp=$(qemu-riscv64 ./$r 2>&1); echo "ref $n $exp"
    for lv in O0 O; do [ -f x_${n}_$lv ] || continue; got=$(timeout 20 qemu-riscv64 ./x_${n}_$lv 2>&1); rc=$?
      if [ "$got" = "$exp" ]; then echo "ok $n $lv"; else echo "WRONG $n $lv rc=$rc got=$(echo $got | head -c 200)"; fi; done; done'
fi
