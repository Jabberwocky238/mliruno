# mlirllvm

[中文](README.zh-CN.md)

LLVM in Rust: LLVM IR read from and written as `.ll`, its intrinsics, `-O0`..`-O3` on LLVM IR, and
CPU machine code and relocatable object files from it — what LLVM's `opt` and `llc -filetype=obj`
do. It depends only on [moremath](../moremath): no mlirformat, no mlirpass, no MLIR. The rest of
the workspace reaches it through `.ll` text (mlirtarget writes the llvm dialect as `.ll`).

LLVM behavior follows **LLVM 23.1.5** (llvm-project `llvmorg-23.1.5`): each pass is checked against
what `opt -passes=<pass>` 23.1.5 prints, each encoding against `llvm-mc`.

## Layout

| path | what | upstream |
| --- | --- | --- |
| `src/ir/` | LLVM IR in memory (module, function, block, instruction, type, constant); `.ll` read and written | `IR`, `AsmParser` |
| `src/intrinsics/` | one file per intrinsic: name and overloads, signature, properties, lowering; `aarch64/` for a target's own | `Intrinsics*.td` |
| `src/opt/` | passes on LLVM IR, `-passes=` by name, the pipeline of each `-O` level | `Transforms`, `PassBuilder` |
| `src/codegen/` | legalization, instruction selection, register allocation, encoding, JIT stencils, per CPU | `CodeGen`, `Target/*` |
| `src/object/` | ELF, Mach-O, COFF; a target from its triple | `MC`, `Object` |
| `src/plugin.rs` | `Plugin` and `Registry`: intrinsics and passes added from outside | — |
| `src/main.rs` | the `mlirllvm` binary, `llc` style | `llc` |
| `scripts/` | generators of the selection tables from LLVM's td (`isel.py`, `isel_dag.py`), the intrinsic list, the `.ll` corpus | — |

## Passes and pipelines

`sroa`, `mem2reg`, `early-cse`, `instsimplify`, `instcombine`, `simplifycfg`, `sccp`, `gvn`, `licm`,
`tailcallelim`. A function pass sees one function and the rest of the module; the functions of a
pipeline spread over a moremath executor (`ThreadSingle` or `ThreadMulti`), with the same result.

| level | pipeline |
| --- | --- |
| `-O0` | none |
| `-O1` | sroa, mem2reg, early-cse, tailcallelim, simplifycfg, licm, sccp, instcombine, simplifycfg |
| `-O2`, `-O3` | as `-O1`, with gvn after licm |

## Targets

| feature | CPU | object formats |
| --- | --- | --- |
| `target.x86_64` | x86-64 | ELF, Mach-O, COFF |
| `target.aarch64` | AArch64 (with NEON) | ELF, Mach-O, COFF |
| `target.x86` | i686 with SSE2 (cdecl) | ELF |
| `target.mips32` | MIPS32r2 (o32, little-endian) | ELF |
| `target.mips64` | MIPS64r2 (n64, little-endian) | ELF |
| `target.riscv32` | RV32I (ilp32) | ELF |

`all-targets` (default) turns on all of them; `std` (default) the binary and `ThreadMulti`. Without
`std` the crate is `no_std` + `alloc`. The 32-bit targets and MIPS64 use LLVM's fast selector
at `-O0` (every value in a frame slot).

## Use

```sh
cargo run -p mlirllvm --release -- -O2 -mtriple=x86_64-linux-gnu foo.ll -o foo.o
# mlirllvm [-O0|-O1|-O2|-O3] [-mtriple=<triple>] [-filetype=obj] [-o <out>] [--threads=<n>] [-print-lir] [<in.ll>|-]
```

With no `-mtriple` the module's `target triple` is used; with no `-o` the object goes beside the
input as `<stem>.o`.

```rust
use mlirllvm::{OptLevel, Registry, Target, compile, parse, write};

let m = parse(&std::fs::read_to_string("foo.ll")?)?;
let registry = Registry::builtin();
let target = Target::parse("arm64-apple-macosx14.0")?;
let compiled = compile(&m, &registry, target, OptLevel::O2, &moremath::ThreadMulti::default())?;
std::fs::write("foo.o", write(target, &compiled)?)?;
```

A single pipeline, as `opt -passes=` runs it (`examples/dumpopt.rs`):

```rust
let mut m = mlirllvm::parse(&text)?;
let passes = mlirllvm::Passes::builtin();
passes.parse("sroa,instcombine,simplifycfg")?.run(&mut m, &moremath::ThreadSingle);
print!("{m}");
```

## Extending

A `Plugin` registers what it brings into a `Registry` (`Registry::load`): intrinsics (`Intrinsic`:
signature, properties and lowering) and passes (`FunctionPass`, `ModulePass`), replacing any of the
same name. Nothing is global: the registry is a value the caller holds. An `llvm.*` declaration the
registry does not know is an error when the module is read.

Machine instructions come from outside the same way: an intrinsic kept for the target whose
`machine()` is `LegalOp::Ext(name)` is an instruction of that name, which the backend asks an
`Insts` to encode (`compile_with(.., &insts)`; `Riscv32Emit { optimism, insts }`). The backend reads
the operands into registers (a constant one is given as its value), the plugin writes the
instruction words, the backend writes the results back. A backend is generic over `Insts`: no
dynamic dispatch. `tests/xuantie.rs` is the example: T-Head XuanTie's `th.addsl`, `th.ff1`,
`th.rev` and `th.mveqz` (XTheadBa, XTheadBb, XTheadCondMov) for RV32, checked against llvm-mc.

## Tests

```sh
cargo test -p mlirllvm                                   # unit tests, tests/opt, plugin
cargo test -p mlirllvm --test machine_code               # encodings against llvm-mc (LLVM_MC), code run in process
MLIRLLVM_LL_CORPUS=<dir> cargo test -p mlirllvm --test ll_corpus -- --ignored   # .ll round trip
```

- `tests/opt/<pass>/*.ll` with `*.expected.ll`: what `opt -passes=<pass>` 23.1.5 prints.
- `scripts/ll_corpus.sh` writes the corpus of `ll_corpus`: clang's `.ll` of every `tests/e2e`
  program, each target, `-O0` and `-O2`.
- Acceptance: `scripts/accept/p3a.sh` at the workspace root.

## License

MIT
