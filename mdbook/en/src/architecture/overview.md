# Overview

## The crates

| Crate | Role | Upstream counterpart |
|---|---|---|
| `moremath` | Numbers beyond `core` (bf16, f16, tf32, u1/u4/i4) and the `Executor` that runs tasks | `APInt`/`APFloat` support, the thread pool |
| `mlircontext` | The one IR, `SSA<'a, O>`, with use-def; the `Op`, `Registry` and `Contains<T>` traits an op set satisfies | `mlir/IR`, `MLIRContext` |
| `mlirformat` | Reading text (parse), writing text (print), deciding whether IR is valid (verify); every upstream dialect's ops; the `#[mlir::op]`, `#[mlir::dialect]`, `#[mlir::registry]` macros | `AsmParser`, `AsmPrinter`, `Dialect/*/IR`, ODS |
| `mlirpass` | Changing the IR: the pass manager, pattern rewriting, dialect conversion, analyses, folds and canonicalizations, upstream's transforms and lowerings that do not touch LLVM | `mlir/Pass`, `mlir/Transforms`, `Conversion`, `Dialect/*/Transforms` |
| `mlirtarget` | One-way export: LLVM IR text, SPIR-V binaries, GLSL source, GPU machine code and images | `mlir/Target`, `mlir-translate` |
| `mlirllvm` | LLVM written in Rust: `.ll` in and out, intrinsics, `-O0`..`-O3`, CPU machine code and object files | `opt`, `llc -filetype=obj` |
| `mliruno` (root) | The crates under one name; the `mliruno` binary (`opt`, `translate`); cross-crate integration tests | `mlir-opt`, `mlir-translate` |

## Which way the dependencies point

```text
moremath ← mlircontext ← mlirformat ← mlirpass
                      ↖──────────── mlirtarget (reads SSA to export it)
mlirllvm: on its own (depends only on moremath)
```

- mlircontext depends on moremath and third-party crates only, never on mlirformat.
- mlirllvm does not depend on MLIR at all. The rest of the workspace meets it through `.ll` text:
  mlirtarget writes the llvm dialect as `.ll`, mlirllvm reads it.
- A crate depends on the others' published versions (`=x.y.z`), never on `path` or the workspace
  (see [Versions and publishing](../dev/versioning.md)).

## The life of a module

```text
            mlirformat::parse::<O>            mlirpass::PassManager            mlirtarget
 MLIR text ──────────────────────► SSA<O> ─────────────────────────► SSA<O> ─────────────► .ll / .spv / GLSL / GPU code
                                     │                                  │
                         mlirformat::verify                  mlirformat::print ──► MLIR text
                                                                                        .ll ──► mlirllvm ──► .o
```

1. **Parse.** `mlirformat::parse::<O>(src)` builds an `SSA<O>` straight from text. `O` is the op set:
   an op whose name is not in it is a parse error.
2. **Verify.** `mlirformat::verify(&ssa)` checks ODS constraints, traits and each dialect's rules.
3. **Transform.** mlirpass runs a pipeline of passes on the `SSA`, each generic over `O` and bounded by
   what it needs (`O: Contains<T>`, interfaces).
4. **Print or export.** `mlirformat::print` writes text back; mlirtarget writes the other formats.

There is **one** IR from start to finish: no conversion between a parser's IR, a pass IR and an
exporter's IR.
