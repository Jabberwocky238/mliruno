#!/bin/sh
# 端到端检查：rustc + 本后端 → mliruno llvm 方言 → mlir-translate → llc → 与 C 驱动链接运行，比对输出。
# 本后端还产不出目标代码，所以借上游 mlir-translate / llc 验证翻译的语义。
# 用法：tests/run.sh   （可用 MLIR_TRANSLATE / LLC 指定工具）
set -e
here=$(cd "$(dirname "$0")" && pwd)
root=$(dirname "$here")
translate=${MLIR_TRANSLATE:-$HOME/llvm-project/build-mlir/bin/mlir-translate}
llc=${LLC:-$HOME/llvm-project/build/bin/llc}
(cd "$root" && cargo build -q)
backend=$(ls "$root"/target/debug/librustc_codegen_mliruno.* | grep -E '\.(dylib|so)$' | head -1)
out=$(mktemp -d)
# O0 时 core 里的前置条件检查会调 panic：带上本机的 libcore（与 compiler_builtins）
sysroot=$(rustc +nightly --print sysroot)/lib/rustlib/$(rustc +nightly -vV | sed -n 's/^host: //p')/lib
rlibs="$(ls "$sysroot"/libcore-*.rlib) $(ls "$sysroot"/libcompiler_builtins-*.rlib)"
trap 'rm -rf "$out"' EXIT
# 每个用例：<名字>.rs 与 <名字>_driver.c。期望输出：同一份 .rs 用普通 rustc（LLVM 后端）编出来跑的结果
# 有 <名字>_peer.rs 的另带一个目标文件：互相调用的另一方，总由普通 rustc 编
for name in basic globals arith regs args narrow; do
    peer=
    if [ -f "$here/${name}_peer.rs" ]; then
        peer="$out/peer.o"
        rustc +nightly -Cpanic=abort -O --emit=obj -o "$peer" "$here/${name}_peer.rs" 2>/dev/null
    fi
    rustc +nightly -Cpanic=abort -O --emit=obj -o "$out/ref.o" "$here/$name.rs" 2>/dev/null
    cc -w "$here/${name}_driver.c" "$out/ref.o" $peer $rlibs -o "$out/ref"
    expect=$("$out/ref")
    for opt in "" "-O"; do
        rustc +nightly -Zcodegen-backend="$backend" -Cpanic=abort $opt --emit=llvm-ir -o "$out/b.mlir" "$here/$name.rs" 2>/dev/null
        "$translate" --mlir-to-llvmir "$out/b.mlir" -o "$out/b.ll"
        "$llc" -filetype=obj "$out/b.ll" -o "$out/b.o"
        cc -w "$here/${name}_driver.c" "$out/b.o" $peer $rlibs -o "$out/t"
        got=$("$out/t")
        if [ "$got" != "$expect" ]; then
            echo "FAIL $name (opt='$opt')"; echo "got:"; echo "$got"; echo "expect:"; echo "$expect"; exit 1
        fi
        echo "ok $name (opt='$opt')"
    done
done
