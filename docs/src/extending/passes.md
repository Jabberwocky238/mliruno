# Writing a Pass

A pass is a struct implementing `Pass`. It runs on one op (and everything nested in it) and may be
called on several ops **at the same time** from different threads — hence `Send + Sync` and `&self`.

```rust
use functable::Executor;
use mliruno::context::OpId;
use mliruno::pass::{Pass, PassError, PassRewriter};

pub struct CountOps;

impl<E: Executor + Sync> Pass<E> for CountOps {
    fn name(&self) -> &str { "count-ops" }

    fn anchor(&self) -> Option<&str> { Some("func.func") }   // None: any op

    fn run(&self, _: &E, rw: &mut PassRewriter<'_, '_>, op: OpId) -> Result<(), PassError> {
        let n = rw.ssa().op(op).preorder().count();
        println!("{n} ops");
        Ok(())
    }
}
```

Report failures on the op they belong to: `Err(PassError::new(Pass::<E>::name(self), "why").at(op))`. `uno-opt` turns that into
`file:line:col: error: ..`.

If your pass changes one function at a time and never looks at the others, return `true` from `per_function`: the manager then
groups it with its neighbours and lends each function out only once.

## Plugging it into a pipeline

```rust
let pm = PassManager::on("func.func")
    .add(Canonicalize::new())
    .add(CountOps)
    .add(MySelect::new());
let behaviors = Behaviors::upstream(&dialects);   // shared by every pass
pm.run(&exec, &dialects, &behaviors, &mut ssa)?;
```

`PassManager` is a `Pass` too; build nested pipelines with `nest(anchor, inner)`. The manager lends
each anchored op out and runs the pipeline on them in parallel, so your pass sees one isolated op
per call and needs no synchronisation.

## Parallelism inside a pass

`exec` lets a pass split its own work with `scope`, which works like `std::thread::scope`: tasks
added inside the closure may borrow from the caller, and `scope` returns when all of them are done.
Idle threads pick tasks up; a task may call `scope` again (nested parallelism).

```rust
let mut parts: Vec<_> = /* independent pieces, e.g. lent-out sub-ops */;
exec.scope(|s| {
    for p in parts.iter_mut() {
        s.execute(move || work(p), None);
    }
});
```

Use `StaticSingleAssignment::lend` / `unlend` (isolated ops) or `fork` / `absorb` (newly built IR) to give each task
its own `ControlFlowGraph`. Do not introduce locks.

## Pass state and options

- Configuration goes in the struct, set before the run (builder style:
  `Canonicalize::new().region_simplify(RegionSimplify::Aggressive)`).
- Behavior tables the pass uses are fields of the struct, exposed through `*_mut()` accessors so
  users can register more ops (see [Behaviors](behaviors.md)).
- Nothing mutable is shared between runs on different ops. Per-run scratch data lives on the stack
  of `run`.

## Editing the IR

- Typed access: `ssa.op(op).get::<T>()`, `ssa.op(op).is::<T>()`; use `is` when you only ask which op it is.
- Write back: `ssa.op_mut(op).update(&t)` (same op) or `.rewrite(&t, kind)` (A → B).
- Create: `cx.dialects().create_op(ssa, &t, At::..)`.
- Blocks and regions: `ssa.block(b).ops()`, `.args()`, `.preds()`, `ssa.region(r).blocks()`, `ssa.region_mut(r).add_block()`.
- Uses: `ssa.value(v).uses()`, `ssa.value_mut(v).replace_all_uses(new)`.
- For pattern-style transforms, prefer a `Rule` registered into `Canonicalize` or your own driver on
  top of `Rewriter`.

## Dialect conversions

Conversions (`arith_to_llvm`, `scf_to_cf`, `llvm_to_riscv` …) are passes too. The convention in
mliruno is one file per source → target pair in `passes/conversions/`, named `<Src>To<Dst>` (e.g.
`ArithToLlvm`). A conversion folds source ops first, then rewrites each op into target ops through
their structs. Instruction selection for the built-in targets shares one driver and one description per source op
(`behaviors/select/`); that layer is internal, so an out-of-tree ISA writes its selection as an ordinary conversion.

## Making the pass available in a tool

`uno-opt` builds pipelines by name. In your own tool, map names to constructors in the same way:

```rust
fn pass_by_name(name: &str) -> Option<Box<dyn Pass>> {
    match name {
        "count-ops" => Some(Box::new(CountOps)),
        "myisa-select" => Some(Box::new(MySelect::new())),
        _ => None,
    }
}
```
