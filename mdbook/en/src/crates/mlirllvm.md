# mlirllvm: LLVM IR to machine code

mlirllvm is LLVM written in Rust: it reads and writes `.ll` LLVM IR, knows the intrinsics, runs
`-O0`..`-O3` on LLVM IR, and produces CPU machine code and relocatable object files — what LLVM's
`opt` and `llc -filetype=obj` do. It depends only on moremath: not on mlirformat or mlirpass, and it
never goes through MLIR. The rest of the workspace reaches it through `.ll` text.

The reference is **LLVM 23.1.5**: each pass is checked against `opt -passes=<pass>`, each encoding
against `llvm-mc`.

## Layout

| Path | Contents | Upstream |
| --- | --- | --- |
| `src/ir/` | LLVM IR in memory (module, function, block, instruction, type, constant); `.ll` in and out | `IR`, `AsmParser` |
| `src/intrinsics/` | one intrinsic per file: name and overloads, signature, attributes, lowering | `Intrinsics*.td` |
| `src/opt/` | passes on LLVM IR, `-passes=` by name, the `-O` pipelines | `Transforms`, `PassBuilder` |
| `src/codegen/` | per-CPU legalization, instruction selection, register allocation, encoding | `CodeGen`, `Target/*` |
| `src/object/` | ELF, Mach-O, COFF; the target from a triple | `MC`, `Object` |

## Passes and pipelines

`sroa`, `mem2reg`, `early-cse`, `instsimplify`, `instcombine`, `simplifycfg`, `sccp`, `gvn`, `licm`,
`tailcallelim`. Pipelines split by function into tasks on a moremath executor; the result does not
depend on the executor.

| Level | Pipeline |
| --- | --- |
| `-O0` | none |
| `-O1` | sroa, mem2reg, early-cse, tailcallelim, simplifycfg, licm, sccp, instcombine, simplifycfg |
| `-O2`, `-O3` | as `-O1`, with gvn after licm |

## Targets

| Feature | CPU | Object formats |
| --- | --- | --- |
| `target.x86_64` | x86-64 | ELF, Mach-O, COFF |
| `target.aarch64` | AArch64 (with NEON) | ELF, Mach-O, COFF |
| `target.x86` | i686 + SSE2 (cdecl) | ELF |
| `target.mips32` | MIPS32r2 (o32, little endian) | ELF |
| `target.mips64` | MIPS64r2 (n64, little endian) | ELF |
| `target.riscv32` | RV32I (ilp32) | ELF |

## Usage

```sh
cargo run -p mlirllvm --release -- -O2 -mtriple=x86_64-linux-gnu foo.ll -o foo.o
# mlirllvm [-O0|-O1|-O2|-O3] [-mtriple=<triple>] [-filetype=obj] [-o <out>] [--threads=<n>] [<in.ll>|-]
```

```rust
use mlirllvm::{OptLevel, Registry, Target, compile, parse, write};

let m = parse(&std::fs::read_to_string("foo.ll")?)?;
let registry = Registry::builtin();
let target = Target::parse("arm64-apple-macosx14.0")?;
let compiled = compile(&m, &registry, target, OptLevel::O2, &moremath::ThreadMulti::default())?;
std::fs::write("foo.o", write(target, &compiled)?)?;
```

mlirllvm does not depend on MLIR, so the "no dynamic dispatch" rule does not apply to it: its
intrinsics and passes are trait objects in a registry the caller holds (still no globals).
