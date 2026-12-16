#!/bin/sh
# RV32（rv32imafdc / ilp32d）端到端对拍：progs/<名>.mlir 分别经
#   ours：uno-opt（convert-scf-to-cf、convert-arith-to-riscv、riscv-regalloc，经 mlirtarget 出 ELF32 `.o`）
#   ll  ：同 ref 的 mlir-opt 降到 llvm 方言后交给 uno-opt（llvm-sroa、mem2reg、instcombine、inline、llvm-sroa、mem2reg、instcombine、gvn、instcombine、llvm-tailcallelim、instcombine、llvm-indvars、instcombine、llvm-loop-unroll、instcombine、llvm-sroa、mem2reg、instcombine、gvn、instcombine、llvm-licm、cse、convert-llvm-to-riscv、riscv-regalloc）
#   ref ：mlir-opt（降到 llvm，index 32 位）→ mlir-translate → llc
# 编成目标文件，与 progs/<名>_driver.c（容器里 gcc 编，裸机、不用 libc）、start.c、libgcc（i64 除法等）链接，
# 在 qemu-riscv32 里跑，比对输出。
#   rm  ：同 ours，寄存器分配加 docc 用的两个选项（riscv-regalloc{const-pool=gp,tp fpr-spill}）
#   lds ：ours 的目标文件改用 uno-ld（mlirtarget 的链接器）按 link.ld 链接；布局（各节的类型、地址、偏移、大小与各 PT_LOAD）先与
#         ld.lld 按同一脚本链接的比对（开松弛与 --no-relax 各一次），再跑开松弛的。KEEP=1 留下中间文件
# 需要：uno-opt / uno-ld（UNO_BIN 目录，缺省 target/release）、~/llvm-project 的 mlir-opt / mlir-translate（MLIR_BIN）、llc（LLVM_BIN）、ld.lld（LLD）、docker 镜像 mliruno-cross。
# 参数：要跑的程序名（缺省全部）。ABI=ilp32 / ilp32f / ilp32d（缺省）选调用约定（各方一起换）。
set -e
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)
bin=${UNO_BIN:-$repo/target/release}
llvm=${MLIR_BIN:-$HOME/llvm-project/build-mlir/bin}
llvm_bin=${LLVM_BIN:-$HOME/llvm-project/build/bin}
lld=${LLD:-$HOME/llvm-project/build/bin/ld.lld}
names=${*:-$(cd "$here/progs" && ls *.mlir | sed 's/\.mlir$//')}
names=$(echo $names)
out=$(mktemp -d)
trap '[ -n "$KEEP" ] && echo "留下 $out" || rm -rf "$out"' EXIT
ib=index-bitwidth=32
abi=${ABI:-ilp32d}
# libgcc 取与调用约定相符的 multilib（工具链没有 rv32imafdc 的 ilp32 / ilp32f）
case $abi in ilp32) libarch=rv32imac ;; ilp32f) libarch=rv32imafc ;; *) libarch=rv32imafdc ;; esac
cflags="-march=rv32imafdc -mabi=$abi -O1 -ffreestanding -fno-builtin -nostdlib -w"

cp "$here/start.c" "$out/"
for n in $names; do cp "$here/progs/${n}_driver.c" "$out/"; done
(cd "$out" && tar cf - *.c) | docker run --rm -i mliruno-cross sh -c "
    mkdir /w && cd /w && tar xf - &&
    for f in *.c; do riscv64-unknown-elf-gcc $cflags -c \$f -o \${f%.c}.o || exit 1; done &&
    cp \$(riscv64-unknown-elf-gcc -march=$libarch -mabi=$abi -print-libgcc-file-name) libgcc.a &&
    tar cf - *.o libgcc.a" | (cd "$out" && tar xf -)

for n in $names; do
    src="$here/progs/$n.mlir"
    "$llvm/mlir-opt" "$src" --expand-strided-metadata --lower-affine --convert-scf-to-cf --convert-math-to-llvm --convert-arith-to-llvm="$ib" --convert-index-to-llvm="$ib" \
        --finalize-memref-to-llvm="$ib" --convert-cf-to-llvm="$ib" --convert-func-to-llvm="$ib" --reconcile-unrealized-casts -o "$out/$n.ll.mlir"
    "$llvm/mlir-translate" --mlir-to-llvmir "$out/$n.ll.mlir" -o "$out/$n.ll"
    "$llvm_bin/llc" -mtriple=riscv32 -mattr=+m,+a,+f,+d,+c -target-abi=$abi -O2 -filetype=obj "$out/$n.ll" -o "$out/ref_$n.o"
    # 编不过的变体报出来，不链接（对拍时记 FAIL）
    tgt="--target=riscv32 -march=rv32imafdc -mabi=$abi"
    sel="march=rv32imafdc abi=$abi"
    llvm_sel="llvm-sroa{ptr-bits=32},mem2reg,instcombine,inline{default-pipeline= callee-limit=50},llvm-const-copy-elim,llvm-sroa{ptr-bits=32},mem2reg,instcombine,gvn{ptr-bits=32},instcombine,llvm-tailcallelim,instcombine,llvm-indvars,llvm-constraint-elim,instcombine,llvm-loop-unroll,instcombine,llvm-sroa{ptr-bits=32},mem2reg,instcombine,gvn{ptr-bits=32},instcombine,llvm-licm,cse,llvm-div-by-constant,llvm-remat-constants,convert-llvm-to-riscv{$sel}"
    # 源本身是 llvm 方言（有 llvm.func）的走 llvm 那条流水线，其余走 arith 直接下降
    if grep -q "llvm\.func" "$src"; then front=$llvm_sel; else front="convert-scf-to-cf,convert-arith-to-riscv{$sel}"; fi
    "$bin/uno-opt" "$src" $tgt -p "builtin.module($front,riscv-sched,riscv-regalloc{march=rv32imafdc})" -c -o "$out/$n.o" || echo "uno-opt 编不过：$n"
    "$bin/uno-opt" "$out/$n.ll.mlir" $tgt -p "builtin.module($llvm_sel,riscv-sched,riscv-regalloc{march=rv32imafdc})" -c -o "$out/ll_$n.o" || echo "uno-opt 编不过：ll_$n"
    "$bin/uno-opt" "$src" $tgt -p "builtin.module($front,riscv-sched,riscv-regalloc{march=rv32imafdc const-pool=gp,tp fpr-spill})" -c -o "$out/rm_$n.o" || echo "uno-opt 编不过：rm_$n"
    for v in ref_$n $n ll_$n rm_$n; do
        [ -f "$out/$v.o" ] && { "$lld" -static -e _start -o "$out/x_$v" "$out/start.o" "$out/${n}_driver.o" "$out/$v.o" "$out/libgcc.a" || echo "链接失败：$v"; }
    done
    if [ -f "$out/$n.o" ]; then
        set -- "$out/start.o" "$out/${n}_driver.o" "$out/$n.o" "$out/libgcc.a"
        layout() { "$llvm_bin/llvm-readelf" -S -l --wide "$1" | sed 's/^ *\[ *[0-9]*\] //' | awk '/^\./ && $0 ~ / A/ { print $1, $2, $3, $4, $5 } /^ *LOAD/ { print "LOAD", $2, $3, $5, $6, $7 }'; }
        # 开松弛（两边的缺省，跑的是这个）与 --no-relax 各比一次布局
        for relax in "" --no-relax; do
            tag=lds${relax:+_norelax}
            "$bin/uno-ld" $relax -T "$here/link.ld" "$@" -o "$out/x_${tag}_$n" || { echo "链接失败：${tag}_$n"; continue; }
            "$lld" -static $relax -T "$here/link.ld" "$@" -o "$out/lld_${tag}_$n"
            layout "$out/lld_${tag}_$n" > "$out/${tag}_exp"
            layout "$out/x_${tag}_$n" > "$out/${tag}_got"
            if ! diff "$out/${tag}_exp" "$out/${tag}_got" > "$out/${tag}_$n.diff"; then
                echo "布局与 ld.lld 不同：${tag}_$n"; head -20 "$out/${tag}_$n.diff"
            fi
        done
        rm -f "$out/x_lds_norelax_$n"
    fi
done
(cd "$out" && tar cf - x_*) | docker run --rm -i mliruno-cross sh -c '
    mkdir /w && cd /w && tar xf - && fail=0
    for n in '"$names"'; do
        qemu-riscv32 ./x_ref_$n > exp.txt 2>&1; echo "exit $?" >> exp.txt
        for v in $n ll_$n rm_$n lds_$n; do
            [ -f ./x_$v ] || { echo "FAIL $v（没编出来）"; fail=1; continue; }
            qemu-riscv32 ./x_$v > got.txt 2>&1; echo "exit $?" >> got.txt
            if cmp -s exp.txt got.txt; then echo "ok $v ($(wc -l < exp.txt) 行)"
            else echo "FAIL $v"; diff exp.txt got.txt | head -20; fail=1; fi
        done
    done
    exit $fail'
