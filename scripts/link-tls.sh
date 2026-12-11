#!/bin/sh
# mlirtarget 链接器的 TLS 验证（SPEC 8.3 / 12.4）：scripts/link-tls/tls.ll 用 llc 编成各架构、各种 TLS 模型的目标文件，
# 与 musl 静态链接：
#   1. scripts/link-cmp.py 比 ld.lld 与 uno-ld 的产物（四个链接脚本 × 开 / 关松弛），要求逐项相同；
#   2. uno-ld 缺省布局与可运行的脚本布局各链一份，在 docker 镜像 mliruno-cross 的 qemu-user 里跑，期望打印 "hi"、以 42 退出。
#
# 用法：scripts/link-tls.sh <工作目录>
#   musl 用 scripts/link-check.sh 在同一工作目录下载的（<工作目录>/musl/<架构>）
#   LLC=llc 路径（默认 ~/llvm-project/build/bin/llc），LLD=ld.lld 路径（默认 ~/llvm-project/build-lld/bin/ld.lld）
#   UNO_LD=uno-ld 路径（默认 $CARGO_TARGET_DIR/debug/uno-ld，否则 target/debug/uno-ld）
set -eu
W=${1:?需要工作目录}
ROOT=$(cd "$(dirname "$0")/.." && pwd)
LLC=${LLC:-$HOME/llvm-project/build/bin/llc}
LLD=${LLD:-$HOME/llvm-project/build-lld/bin/ld.lld}
UNO_LD=${UNO_LD:-${CARGO_TARGET_DIR:-$ROOT/target}/debug/uno-ld}
mkdir -p "$W/tls"
W=$(cd "$W" && pwd)
T="$W/tls"
for a in aarch64 x86 x86_64 riscv64; do
    [ -f "$W/musl/$a/usr/lib/libc.a" ] || { echo "缺 $W/musl/$a：先跑 scripts/link-check.sh $W"; exit 1; }
done

# 目标文件：<架构><后缀>；d = TLSDESC，s = static（全是 LE），r = RISC-V 开 +relax
ll="$ROOT/scripts/link-tls/tls.ll"
rv="-mattr=+m,+a,+f,+d,+c -target-abi=lp64d"
rvr="-mattr=+m,+a,+f,+d,+c,+relax -target-abi=lp64d"
for a in aarch64 x86_64 i386; do
    "$LLC" -mtriple=$a-linux-musl -filetype=obj -relocation-model=pic "$ll" -o "$T/tls_$a.o"
    "$LLC" -mtriple=$a-linux-musl -filetype=obj -relocation-model=static "$ll" -o "$T/tls_${a}s.o"
done
for a in x86_64 i386; do
    "$LLC" -mtriple=$a-linux-musl -filetype=obj -relocation-model=pic -enable-tlsdesc "$ll" -o "$T/tls_${a}d.o"
done
for v in "$rv:" "$rvr:r"; do
    f=${v%%:*}; suf=${v#*:}
    # shellcheck disable=SC2086
    "$LLC" -mtriple=riscv64-linux-musl $f -filetype=obj -relocation-model=pic "$ll" -o "$T/tls_riscv64$suf.o"
    # shellcheck disable=SC2086
    "$LLC" -mtriple=riscv64-linux-musl $f -filetype=obj -relocation-model=pic -enable-tlsdesc "$ll" -o "$T/tls_riscv64${suf}d.o"
    # shellcheck disable=SC2086
    "$LLC" -mtriple=riscv64-linux-musl $f -filetype=obj -relocation-model=static "$ll" -o "$T/tls_riscv64${suf}s.o"
done

# 链接脚本：t1 / t2 / t3 只为比对（可写的孤儿节与只读节同页，跑不起来），t4 能跑
cat > "$T/t1.ld" <<'LD'
ENTRY(_start)
SECTIONS {
  . = 0x10000;
  .text : { *(.text*) }
  .rodata : { *(.rodata*) }
  . = ALIGN(0x10000);
  .data : { *(.data*) }
  .bss : { *(.bss*) *(COMMON) }
  /DISCARD/ : { *(.comment) *(.debug*) }
}
LD
cat > "$T/t2.ld" <<'LD'
ENTRY(_start)
SECTIONS {
  . = 0x400000 + SIZEOF_HEADERS;
  .rodata : { *(.rodata*) }
  .text : { *(.text*) }
  . = ALIGN(CONSTANT(MAXPAGESIZE));
  .data : { *(.data*) }
  .bss : { *(.bss*) *(COMMON) }
  /DISCARD/ : { *(.comment) *(.debug*) }
}
LD
cat > "$T/t3.ld" <<'LD'
SECTIONS {
  . = 0x10000 + SIZEOF_HEADERS;
  .text : { *(.text*) }
  .rodata : { *(.rodata*) }
  .data : { *(.data*) }
  .bss : { *(.bss*) *(COMMON) }
  /DISCARD/ : { *(.comment) *(.debug*) }
}
LD
cat > "$T/t4.ld" <<'LD'
ENTRY(_start)
SECTIONS {
  . = 0x10000 + SIZEOF_HEADERS;
  .text : { *(.text*) }
  . = ALIGN(0x10000);
  .rodata : { *(.rodata*) }
  . = ALIGN(0x10000);
  .tdata : { *(.tdata*) }
  .tbss : { *(.tbss*) }
  .data : { *(.data*) }
  .bss : { *(.bss*) *(COMMON) }
  /DISCARD/ : { *(.comment) *(.debug*) }
}
LD

arch_of() { echo "$1" | sed 's/[dnsr]*$//'; }
fail=0
rm -f "$T"/run_*
for o in "$T"/tls_*.o; do
    n=$(basename "$o" .o); n=${n#tls_}
    a=$(arch_of "$n"); d=$a; [ "$a" = i386 ] && d=x86
    m="$W/musl/$d/usr/lib"
    set -- "$m/crt1.o" "$m/crti.o" "$o" "$m/libc.a" "$m/crtn.o"
    for t in t1 t2 t3 t4; do
        for r in "" --no-relax; do
            out=$(python3 "$ROOT/scripts/link-cmp.py" --uno "$UNO_LD" --lld "$LLD" -- -static $r -T "$T/$t.ld" "$@" 2>&1 | head -3 | tr '\n' ' ')
            case "$out" in
                相同*) ;;
                *) echo "FAIL 比对 $n $t $r：$out"; fail=1 ;;
            esac
        done
    done
    "$UNO_LD" -static -o "$T/run_$n" "$@"
    "$UNO_LD" -static -T "$T/t4.ld" -o "$T/run_${n}_t4" "$@"
done
echo "比对完（失败的已列出）"
(cd "$T" && tar cf - run_*) | docker run --rm -i mliruno-cross sh -c '
    mkdir /w && cd /w && tar xf - && fail=0
    for f in run_*; do
        n=${f#run_}; n=${n%_t4}; a=$(echo $n | sed "s/[dnsr]*$//")
        out=$(qemu-$a ./$f 2>&1) && code=0 || code=$?
        if [ "$out" = hi ] && [ $code = 42 ]; then echo "ok   $f"; else echo "FAIL $f: [$out] exit=$code"; fail=1; fi
    done
    exit $fail' || fail=1
exit $fail
