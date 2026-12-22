#!/bin/sh
# mlirtarget 链接验证（SPEC 8.2 / 8.3）：test_link 写出的 .o 分别用 ld.lld 与 mlirtarget 自己的 Linker 静态链接
# （裸 _start，以及 musl 的 main），在 docker 镜像 mliruno-cross 里用 qemu-user 运行（aarch64 另在真内核上直接跑），
# 期望每个都打印 "hi" 并以 42 退出。
#
# 用法：scripts/link-check.sh <工作目录>
#   LLD=ld.lld 路径（默认 ~/llvm-project/build-lld/bin/ld.lld）
#   musl 取自 Alpine 的 musl-dev（只用 crt1.o crti.o crtn.o libc.a），首次运行下载到 <工作目录>/musl/<架构>
set -eu
W=${1:?需要工作目录}
LLD=${LLD:-$HOME/llvm-project/build-lld/bin/ld.lld}
MUSL_VER=1.2.6-r7
ROOT=$(cd "$(dirname "$0")/.." && pwd)
mkdir -p "$W"
W=$(cd "$W" && pwd)

ARCHS="aarch64 x86_64 i386 riscv64"
for a in $ARCHS; do
    d=$a; [ "$a" = i386 ] && d=x86
    m="$W/musl/$d/usr/lib"
    if [ ! -f "$m/libc.a" ]; then
        mkdir -p "$W/musl/$d"
        curl -sSLf "https://dl-cdn.alpinelinux.org/alpine/latest-stable/main/$d/musl-dev-$MUSL_VER.apk" |
            tar xzf - -C "$W/musl/$d" usr/lib/crt1.o usr/lib/crti.o usr/lib/crtn.o usr/lib/libc.a 2>/dev/null
    fi
done

# 目标文件，以及自己的链接器链接出的 ours_start_* / ours_musl_*
(cd "$ROOT" && MLIRTARGET_DUMP="$W" MLIRTARGET_MUSL="$W/musl" cargo test -q -p mlirtarget --all-features --release test_link -- --test-threads=1)
chmod +x "$W"/ours_*

for a in $ARCHS; do
    d=$a; [ "$a" = i386 ] && d=x86
    m="$W/musl/$d/usr/lib"
    "$LLD" -static -e _start -o "$W/start_$a" "$W/link_$a.o"
    "$LLD" -static -o "$W/musl_$a" "$m/crt1.o" "$m/crti.o" "$W/link_main_$a.o" "$m/libc.a" "$m/crtn.o"
done

# colima 不共享临时目录：经标准输入传进容器
(cd "$W" && tar cf - start_* musl_* ours_*) | docker run --rm -i mliruno-cross sh -c '
    mkdir /w && cd /w && tar xf - && fail=0
    check() { if [ "$1" = hi ] && [ $2 = 42 ]; then echo "ok   $3"; else echo "FAIL $3: [$1] exit=$2"; fail=1; fi; }
    for a in '"$ARCHS"'; do
        for k in start musl ours_start ours_musl; do
            out=$(qemu-$a ./${k}_$a) && code=0 || code=$?
            check "$out" $code "$k $a"
        done
    done
    for k in ours_start ours_musl; do
        out=$(./${k}_aarch64) && code=0 || code=$?
        check "$out" $code "$k aarch64（真内核）"
    done
    exit $fail'
