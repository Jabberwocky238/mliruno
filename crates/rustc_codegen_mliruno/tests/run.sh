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
trap 'rm -rf "$out"' EXIT
expect='flag 1 0
-2147483648 42 9 45 3 7 9 536870912 0 15 0'
for opt in "" "-O"; do
    rustc +nightly -Zcodegen-backend="$backend" -Cpanic=abort $opt --emit=llvm-ir -o "$out/b.mlir" "$here/basic.rs"
    "$translate" --mlir-to-llvmir "$out/b.mlir" -o "$out/b.ll"
    "$llc" -filetype=obj "$out/b.ll" -o "$out/b.o"
    cc -w "$here/basic_driver.c" "$out/b.o" -o "$out/t"
    got=$("$out/t")
    if [ "$got" != "$expect" ]; then
        echo "FAIL (opt='$opt')"; echo "got:"; echo "$got"; echo "expect:"; echo "$expect"; exit 1
    fi
    echo "ok (opt='$opt')"
done
