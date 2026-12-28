# Design

This part describes each layer of mliruno. The crate graph is strictly layered:

```text
            moremath            numeric types, dominator tree
               │
           mlircontext          Context, Operation, Op/TypeTrait/AttrTrait, ids, raw types/attrs
               │
           mlirformat           SsaCfg, IR/Asm/MC traits, #[mlir::op], all dialects
             ┌─┴─┐
      mlirpass   mlirtarget     transforms, codegen  |  containers (ELF, linker, JIT)
             └─┬─┘
            mliruno             re-exports only; ships uno-opt / uno-mc / uno-ld / uno-readelf
```

| crate | depends on |
| --- | --- |
| `moremath` | — |
| `mlircontext` | `moremath` |
| `mlirformat` | `mlircontext`, `moremath`, `functable` |
| `unoalloc` | — (the register allocator, a fork of regalloc2; not re-exported) |
| `mlirpass` | `mlirformat`, `mlircontext`, `moremath`, `unoalloc`, `functable` |
| `mlirtarget` | `mlirformat`, `mlircontext`, `moremath`, `functable` (**not** `mlirpass`) |
| `mliruno` | all of the above except `unoalloc`; the command line tools also use `functable` |

`functable` lives outside this repository and provides the executors and function pointer tables. Other third-party
dependencies are not listed.

`mlirpass` and `mlirtarget` sit side by side: the target layer only lays out and writes what the
format layer has already encoded. Passes that prepare code for a target (register allocation,
scheduling, block layout) belong to `mlirpass`.

## The root crate

`mliruno` contains no implementation. It re-exports each member crate whole under a short name:

```rust
pub use mlircontext as context;
pub use mlirformat as format;
pub use mlirpass as pass;
pub use mlirtarget as target;
pub use moremath;
```

so users write `mliruno::format::SsaCfg`, `mliruno::pass::Canonicalize`, and so on.

## The rustc backend

`exts/rustc_codegen_mliruno` is not part of this graph: it is a separate workspace that needs nightly Rust. rustc does parsing,
type checking and monomorphization; the backend builds `llvm`-dialect ops directly from MIR, runs the mid-end and code
generation passes of `mlirpass`, and writes `.o` files with `mlirtarget`. aarch64 Linux is the main target.

## Versioning

All dependencies between crates — including a crate and its own `-macros` sub-crate — are exact
published versions (`foo = "=x.y.z"`). There are no `path =` or `workspace = true` dependencies.
During local development the root `Cargo.toml` redirects them to `crates/` with `[patch.crates-io]`.

## Chapters

- [IR: SsaCfg and Operation](ir.md) — the one container every analysis and transform uses.
- [Three Modes and the Op Macro](modes.md) — IR text, assembly and machine code from one struct.
- [Addresses and Control Flow](control-flow.md) — fixups, explicit edges, registers across blocks.
- [Passes and Behaviors](passes.md) — nested parallel pass manager, behaviors, memory effects.
- [Target Output and Linking](target.md) — object model, streaming ELF writer, static linker, JIT.
