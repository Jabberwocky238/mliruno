# Introduction

**mliruno** is a parallel-first compiler infrastructure written in Rust. It borrows the textual
format and the layered ideas of [MLIR](https://mlir.llvm.org/) — operations, regions, blocks,
dialects, attributes, types — but it is an independent project:

- **Parallel first.** Every parser, translation and pass takes an executor. Single-threaded speed is
  not a goal; with threads, mliruno aims to be faster than every existing compiler.
- **IR is assembly.** The same op structure reads and writes three representations: IR text,
  assembly, and machine code. A target instruction such as `aarch64.add_imm` is just another op.
- **No compatibility promise.** mliruno does not try to match the text, semantics or output of
  `mlir-opt`, `opt` or `clang`. Upstream tools are used for comparison and benchmarking, not as
  the definition of correctness.

## What is in the box

| path | crate | purpose |
| --- | --- | --- |
| `mliruno::context` | `mlircontext` | `Context`, `Operation`, the `Op` / `TypeTrait` / `AttrTrait` base traits, raw IR data |
| `mliruno::format` | `mlirformat` | `SsaCfg`, the IR / Asm / MC read-write traits, the `#[mlir::op]` macro, all dialects |
| `mliruno::pass` | `mlirpass` | `Pass`, `PassManager`, behaviors (folding, rewrite rules …), transforms, conversions, optimization, instruction selection and register allocation |
| `mliruno::target` | `mlirtarget` | object model, ELF writer, static linker, assembly text, JIT |
| `mliruno::moremath` | `moremath` | extra numeric types (bf16, f16, tf32, i4 …) and the dominator tree; executors come from `functable` |

Four command-line tools ship with the root crate: `uno-opt` (like `mlir-opt`), `uno-mc` (like `llvm-mc`), `uno-ld`
(like `ld.lld`, static linking) and `uno-readelf` (like `llvm-readelf`). `exts/rustc_codegen_mliruno` is a rustc backend:
it compiles Rust crates through mliruno instead of LLVM.

## How to read this book

- [Design Philosophy](philosophy.md) explains *why* mliruno looks the way it does. Read it first;
  most rules elsewhere follow from it.
- [Design](design/overview.md) walks through each layer: the IR container, the three modes, control
  flow and fixups, passes, and target output.
- [Usage](usage/overview.md) shows the tools and the library API.
- [Extending mliruno](extending/overview.md) is the part most readers want: how to add your own
  ops, dialects, behaviors, passes and targets — in particular from **your own crate**, without
  forking mliruno.

`SPEC.md` at the repository root is the authoritative specification. When this book and `SPEC.md`
disagree, `SPEC.md` wins — and the book should be fixed.
