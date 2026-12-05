# Command line

The root package's binary `mliruno` (`--features cli`) has two subcommands, taking the arguments of
the upstream 23.1.5 tools:

| Subcommand | Upstream | Input → output |
|---|---|---|
| `mliruno opt` | `mlir-opt` | MLIR text → passes → MLIR text |
| `mliruno translate` | `mlir-translate`'s export | MLIR text → mlirtarget's output |

`.ll` to an object file is not here: that is mlirllvm's own binary `mlirllvm` (see
[mlirllvm](crates/mlirllvm.md)).

## `mliruno opt`

```sh
mliruno opt input.mlir --pass-pipeline='builtin.module(func.func(canonicalize,cse))' -o out.mlir
mliruno opt input.mlir --canonicalize --cse            # pass flags
mliruno opt - < input.mlir                             # standard input
mliruno opt input.mlir --mlir-disable-threading        # one thread
```

- Threads are on by default (as in `mlir-opt`); all the work shares one `moremath::ThreadMulti` pool,
  and `--mlir-disable-threading` makes it a single thread. The output does not depend on the number
  of threads.
- `--pass-pipeline` is the one place something is chosen by name at run time: pass names are looked up
  in the set of passes compiled in.

## `mliruno translate`

```sh
mliruno translate --mlir-to-llvmir   input.mlir -o out.ll     # llvm dialect → LLVM IR text
mliruno translate --serialize-spirv  input.mlir -o out.spv    # spirv dialect → SPIR-V binary
mliruno translate --spirv-to-glsl    input.mlir -o out.comp   # spirv dialect → GLSL source
```

`translate` runs no pass: its input should already be lowered to the dialect it exports (lower it
with `mliruno opt` first).

## A whole path

```sh
mliruno opt prog.mlir --pass-pipeline='...convert-to-llvm...' -o prog.llvm.mlir
mliruno translate --mlir-to-llvmir prog.llvm.mlir -o prog.ll
mlirllvm -O2 -mtriple=x86_64-linux-gnu prog.ll -o prog.o
```
