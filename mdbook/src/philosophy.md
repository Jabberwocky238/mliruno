# Design Philosophy

mliruno is shaped by a small number of convictions. Each section below states one, and what it
forces in the code.

## 1. Parallelism is the architecture, not an optimisation

> Single-threaded speed is not required to beat anyone. Multi-threaded speed must beat every compiler.

Compilers are usually written sequentially and parallelised later, one hot spot at a time. mliruno
inverts that: the unit of work is designed to be split from the start.

- Every parse, translation and pass **receives an executor** (`moremath::Executor`, or `&dyn Exec`
  inside passes). The library never chooses one; only an entry point (a tool's `main`) picks
  `ThreadSingle` or `ThreadMulti`. There are no parallel `_in` variants of functions — the executor
  is part of the one and only signature.
- The IR container can be **split and rejoined**: `SsaCfg::fork` / `absorb` and `lend` / `unlend`
  let different threads build or modify disjoint parts of the IR, and ids survive the round trip.
- **No locks.** `Mutex`, `RwLock` and friends are forbidden. Atomics are avoided; the single approved
  one is the id-range allocator shared by forked `SsaCfg`s.
- Output is **streamed in order**: `Executor::execute_ordered` hands results back in task order
  while later tasks are still running, so an ELF file can be written function by function.

## 2. IR is assembly

MLIR stops at the LLVM dialect and hands off to a separate backend with its own IR (MIR), its own
printers and its own encoders. In mliruno the boundary does not exist:

- A target dialect (`aarch64`, `riscv`, `x86`) lives in the same crate, the same container and the
  same pass manager as `arith` or `scf`.
- One op struct implements up to three pairs of traits — `IRParse`/`IRPrint`,
  `AsmParse`/`AsmPrint`, `MCParse`/`MCPrint` — so the same `aarch64.madd` is IR text, an assembly
  line and a 32-bit machine word.
- Registers live **on value types** (`!aarch64.x` before allocation, `!aarch64.x<5>` after). Register
  allocation only changes types; the op does not change.

## 3. Generate the boring parts at compile time

The `#[mlir::op]` macro is the core of the library. From three format strings it generates the
parser and printer for IR text (`format`), assembly (`asmfmt`) and machine code (`mcfmt`) **at
compile time**, like MLIR's TableGen but without a separate tool or a runtime interpreter. A typo
in a format string or a trait name is a compile error.

The macro deliberately stays small: one assembly spelling ↔ one encoding. Aliases, value-dependent
encodings, compressed forms and variable-length encodings are written by hand against the same
traits. There is no general `custom<...>` escape hatch; ops that would need one are written by hand,
with shared fragments as dialect helper functions.

## 4. Static types where they pay, `dyn` where they must

- The IR stores untyped `Operation`s; passes work on **typed op structs** obtained with
  `ssa.get::<T>(op)` (via `TryFrom<&Operation>`). Parsing must end in a registered struct — an
  unknown op is an error, not a passthrough.
- Registration is by type: `dialect.register_op::<AddI>()`. The table stores the struct itself
  behind `dyn OpUNO`; no wrapper types, no reflection.
- Ops get dense numeric ids at registration; printing dispatches by id, assembly parsing by a
  mnemonic hash table, machine-code decoding by a bucketed mask table. Lookup is never a linear scan.

## 5. Traits answer "whether"; behavior lives with the pass

MLIR attaches interfaces (`MemoryEffectOpInterface`, `BranchOpInterface` …) to ops and dispatches
with `dyn_cast`. mliruno separates two questions:

- **Does this op have property X?** A bit in a trait bitmap: `traits(NoMemoryEffect, IsTerminator)`.
  Answered by `ctx.has_trait(op, Traits::X)`.
- **How does this op do X?** A Rust trait (`Effects`, `Fold`, `Branch` …) implemented in
  `mlirpass` for concrete op structs, collected into a per-behavior table **owned by the pass that
  uses it**. Op structs in `mlirformat` don't know which behaviors they have.

The payoff: anyone can teach an existing pass about a new op by registering into that pass
instance's table — no change to the op, no change to the pass.

## 6. Explicit over implicit

- Control-flow edges are always explicit. A conditional branch has two successors and the
  fall-through must be the next block in layout; a block with no terminator gets a zero-byte
  `<ns>.fallthrough`. This avoids the long tail of LLVM MIR bugs around implicit fall-through.
- Addresses are never computed during encoding. Every block or symbol reference becomes a `Fixup`;
  the dialect applies block fixups after layout, and symbol fixups become relocations.
- No relaxation in the format layer: a branch that does not fit is a `PrintError`. Choosing a longer
  form is a pass (`branch-relax`), not a side effect of printing.
- No environment variables, no global state. `Context` is a "relative singleton": a plain value you
  create and pass around.

## 7. Small surface, sharp boundaries

- Each crate has one job: `mlircontext` (raw data, base traits), `mlirformat` (read/write),
  `mlirpass` (transform), `mlirtarget` (containers). `mlirtarget` does not depend on `mlirpass`.
- Verification is not part of the format layer at all.
- Modules are private; the public API is exported with `pub use` and kept as small as possible.
  The only `pub mod` is the dialect tree (`mlirformat::dialects::<dialect>::<Op>`).
- Crates depend on each other by exact published version (`=x.y.z`), never by path.
