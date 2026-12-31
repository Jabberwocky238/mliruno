# Passes and Behaviors

`mlirpass` does IR transformation of any shape, across the whole IR range — from `scf` loops down
to aarch64 instructions — always on `SsaCfg`.

## The `Pass` trait

Each pass is a struct. `PassManager` is itself a `Pass`, so managers nest.

```rust
pub trait Pass<E: Executor + Sync>: Send + Sync {
    fn name(&self) -> &str;
    fn anchor(&self) -> Option<&str> { None }   // e.g. Some("func.func")
    fn per_function(&self) -> bool { false }    // only touches one function at a time
    fn run(&self, exec: &E, rw: &mut PassRewriter<'_, '_>, op: OpId) -> Result<(), PassError>;
}
```

- `rw` is the only way to change IR: read through `rw.ssa()`, edit with its methods (`create_at`, `replace`, `erase` …). It also gives
  `rw.ctx()`, `rw.dialects()` and `rw.behaviors()`.
- `exec` is the executor the entry point made, passed down as it is. Parallel work goes through
  `exec.scope(|s| { s.execute(task, None); .. })`, which works like `std::thread::scope`: tasks may
  borrow from the caller, may start at once, and are all finished when `scope` returns; a task may
  open a `scope` again (nested parallelism). Pool threads have 4 MiB of stack: keep the work list of
  anything that goes as deep as the input is long on the heap.
- A pass runs on one op and everything inside it. If its anchor does not match the op, that is an
  error, not a silent skip.

## Nested parallelism

```rust
let pm = PassManager::on("func.func")
    .add(Canonicalize::new())
    .add(CommonSubexpressionElimination::new());
let behaviors = Behaviors::upstream(&dialects);
pm.run(&MultiThreadExecutor::default(), &dialects, &behaviors, &mut ssa)?;
```

- `PassManager::on(anchor)` runs its passes, in order, on every top-level op named `anchor`.
  `nest(anchor, inner)` runs `inner` on each **direct child** op named `anchor`.
- Those ops are lent out with `SsaCfg::lend` as independent IRs, processed in parallel by the
  executor, and returned with `unlend`; ids are unchanged.
- An op processed in parallel must be isolated from above (no operands, results or successors; no
  references to outside values) — otherwise it is an error.
- Neighbouring passes that declare `per_function` are grouped: each function is lent out once, goes through the whole group
  and comes back.
- With a single op nothing is lent; passes run in place (lending costs O(function size)). Whether ops
  are lent does not depend on the number of threads, so the output is the same for any.
- Pipelines can be assembled at run time from names (`Vec<Box<dyn Pass>>`), which is what `uno-opt`'s
  `--pass-pipeline` does.

## Behaviors

Trait bits answer "does the op have X?". **How** an op does something is a *behavior*, defined and
implemented in `mlirpass`, organised by behavior rather than by op:

| behavior | Rust trait | on `Behaviors` | used by |
| --- | --- | --- | --- |
| constant folding | `Fold` / `Materialize` | `fold()` | canonicalize, conversions |
| branch operands | `Branch` | `branch()` | region simplification, CFG passes |
| region control flow | `RegionBranch` | `region()` | canonicalize, dataflow |
| slot promotion | `Allocation` / `SlotAccess` | `promote()` | mem2reg |
| bufferization | `Bufferize` | `bufferize()` | one-shot-bufferize |
| rewrite rules | `Rule` | `RuleTable` | canonicalize, instcombine, conversions |
| instruction selection | `Select` | (fixed list, internal) | `convert-llvm-to-*` |

The pattern is always the same:

- A behavior is a Rust trait implemented for **concrete op structs**. The op struct (in
  `mlirformat`) does not know which behaviors it has.
- One table, `Behaviors`, has a row per op and a column per behavior. The concrete type `T` is known at registration,
  so a lookup calls `T`'s implementation directly — no downcasting.
- The table is built once for a given `Dialects` and **shared by the whole pipeline**; passes borrow it. Extensions register an op
  once and every pass sees it: `behaviors.op::<MyOp>().fold()`. Rewrite rules are the exception: a pass keeps its own `RuleTable`.
- Implementations are split by dialect; `Behaviors::upstream(&dialects)` registers all of them.
- What only one op does is a method on that op, not a behavior.

## Memory effects

There is one source: the op definition. `traits(..)` takes `Reads(addr, value)`, `Writes(..)`, `ReadsBytes(addr, len)`,
`Allocates(result)`, `Frees(x)`, `ReadsAny`, `Ordered(..)` and more; ops whose accesses cannot be written that way implement
`MemAccess` by hand. Passes ask the registry (`Dialects`), in this order: `NoMemoryEffect` → none; declared → those;
`HasRecursiveMemoryEffects` → plus the nested ops; otherwise unknown, treated as "may touch anything".

The alias layer (`mlirpass/src/analysis/alias/`) builds on it: one data layout, one way to split an address into base and offset, one
escape analysis, used by GVN, LICM, the scheduler and the vectorizers. Passes that share a name with an upstream MLIR pass
(`cse`, `canonicalize`, `loop-invariant-code-motion`) keep upstream semantics; stronger versions are separate `llvm-*` passes.

## Analyses

`mlirpass/src/analysis/` holds the structs that compute facts from the IR for passes to query: dominator trees, natural
loops, liveness, the call graph, integer ranges, aliasing and so on, one folder each. They only read the IR. Dependencies go one way:
`behaviors` ← `analysis` ← `passes`. Whatever differs per op is a behavior, which an analysis looks up in a table instead of
branching on the op.

## Optimization and code generation

For the `llvm` dialect there is an LLVM-style mid-end in `passes/dialects/llvm/` (SROA, instcombine, GVN, loop passes, constraint
elimination, loop and SLP vectorization …). Then, per target: instruction selection (one op at a time, nothing clever), removal of
redundant extensions, scheduling, register allocation, and on aarch64 a final cleanup. The order is in
`exts/rustc_codegen_mliruno/src/target.rs`.

## Rewrite rules

Canonicalization patterns are standalone `Rule` units with a root op type and a benefit. There are no
callbacks: a rule edits through a `RuleRewriter`, which records every change, and the driver uses that
log to decide which ops to revisit.

```rust
pub trait Rule<'a>: Send + Sync {
    type Root: Op<'a>;
    const BENEFIT: u16 = 1;
    /// Return false (and change nothing) if the rule does not match.
    fn rewrite(&self, root: &Self::Root, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool;
}
```

## Source layout

```text
mlirpass/src/
  behaviors/<behavior>/{mod.rs, <dialect>.rs}   definition, table, per-dialect impls
  layout/                                       size, alignment and field offsets of types
  analysis/                                     dominance, loops, block frequency, integer ranges, aliasing
  passes/manager.rs                             PassManager
  passes/transforms/                            general transforms, scheduling, register allocation
  passes/conversions/<src>_to_<dst>.rs          e.g. arith_to_llvm, scf_to_cf, llvm_to_riscv
  passes/dialects/<dialect>/...                 dialect-specific passes (the llvm mid-end is here)
```

Struct names are spelled out (`TrivialDeadCodeElimination`, `CommonSubexpressionElimination`); file names
keep the abbreviation (`cse.rs`).
