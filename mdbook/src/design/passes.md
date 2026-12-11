# Passes and Behaviors

`mlirpass` does IR transformation of any shape, across the whole IR range — from `scf` loops down
to aarch64 instructions — always on `SsaCfg`.

## The `Pass` trait

Each pass is a struct. `PassManager` is itself a `Pass`, so managers nest.

```rust
pub trait Pass: Send + Sync {
    fn name(&self) -> &str;
    fn anchor(&self) -> Option<&str> { None }   // e.g. Some("func.func")
    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec)
        -> Result<(), PassError>;
}
```

- `PassCx` is the read-only environment: `cx.ctx()` and `cx.dialects()`.
- `Exec` (in `mlirformat`) is the object-safe face of any `moremath::Executor`, whose methods are
  generic and cannot be `dyn`. Parallel work goes through `exec.split(|s| { s.spawn(..); .. })`,
  which works like `std::thread::scope`: tasks may borrow from the caller and are all finished when
  `split` returns; a task may `split` again (nested parallelism). One virtual call per op per pass is
  negligible next to the pass's own work.
- A pass runs on one op and everything inside it. If its anchor does not match the op, that is an
  error, not a silent skip.

## Nested parallelism

```rust
let pm = PassManager::on("func.func")
    .add(Canonicalize::new())
    .add(CommonSubexpressionElimination::new());
pm.run(PassCx::new(&ctx, &dialects), &mut ssa, &ThreadMulti::default())?;
```

- `PassManager::on(anchor)` runs its passes, in order, on every top-level op named `anchor`.
  `nest(anchor, inner)` runs `inner` on each **direct child** op named `anchor`.
- Those ops are lent out with `SsaCfg::lend` as independent IRs, processed in parallel by the
  executor, and returned with `unlend`; ids are unchanged.
- An op processed in parallel must be isolated from above (no operands, results or successors; no
  references to outside values) — otherwise it is an error.
- With a single op or a single-threaded executor nothing is lent; passes run in place (lending costs
  O(function size)).
- Pipelines can be assembled at run time from names (`Vec<Box<dyn Pass>>`), which is what `uno-opt`'s
  `--pass-pipeline` does.

## Behaviors

Trait bits answer "does the op have X?". **How** an op does something is a *behavior*, defined and
implemented in `mlirpass`, organised by behavior rather than by op:

| behavior | Rust trait | table | used by |
| --- | --- | --- | --- |
| side effects | `Effects` | `EffectsTable` | DCE, CSE, canonicalize |
| constant folding | `Fold` / `Materialize` | `FoldTable` | canonicalize, conversions |
| branch operands | `Branch` | `BranchTable` | region simplification, CFG passes |
| region control flow | `RegionBranch` | `RegionBranchTable` | canonicalize, dataflow |
| slot promotion | `Allocation` / `SlotAccess` | `PromoteTable` | mem2reg |
| rewrite rules | `Rule` | `RuleTable` | canonicalize |

The pattern is always the same:

- A behavior is a Rust trait implemented for **concrete op structs**. The op struct (in
  `mlirformat`) does not know which behaviors it has.
- A table maps the full op name to an implementation. The concrete type `T` is known at registration,
  so a lookup calls `T`'s implementation directly — no downcasting.
- The table is **owned by the pass instance** that uses it (`TrivialDeadCodeElimination` holds an
  `EffectsTable`; `Canonicalize` holds a whole `Behaviors` set plus a `RuleTable`). Extensions add
  ops to the pass's table: `dce.effects_mut().add::<MyOp>()`.
- Upstream implementations are split by dialect, each with a registration function; `upstream()` on
  each table registers all of them.

Lookup order, e.g. for effects: trait bit first (`NoMemoryEffect` → none,
`HasRecursiveMemoryEffects` → union of the nested ops), then the table, and finally the worst case.

## Rewrite rules

Canonicalization patterns are standalone `Rule` units with a root op type and a benefit. There are no
callbacks: a rule edits through a `Rewriter`, which records every change, and the driver uses that
log to decide which ops to revisit.

```rust
pub trait Rule<'a>: Send + Sync {
    type Root: Op<'a>;
    const BENEFIT: u16 = 1;
    /// Return false (and change nothing) if the rule does not match.
    fn rewrite(&self, root: &Self::Root, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool;
}
```

## Source layout

```text
mlirpass/src/
  behaviors/<behavior>/{mod.rs, <dialect>.rs}   definition, table, per-dialect impls
  passes/manager.rs                             PassManager
  passes/transforms/{trivial_dce,cse,canonicalize,mem2reg,...}.rs
  passes/conversions/<src>_to_<dst>.rs          e.g. arith_to_llvm, scf_to_cf, llvm_to_riscv
  passes/dialects/<dialect>/...                 dialect-specific passes (planned)
```

Struct names are spelled out (`TrivialDeadCodeElimination`, `CommonSubexpressionElimination`); file names
keep the abbreviation (`cse.rs`).
