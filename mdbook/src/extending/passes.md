# Writing a Pass

A pass is a struct implementing `Pass`. It runs on one op (and everything nested in it) and may be
called on several ops **at the same time** from different threads — hence `Send + Sync` and `&self`.

```rust
use mliruno::context::OpId;
use mliruno::format::{Exec, SsaCfg};
use mliruno::pass::{Pass, PassCx, PassError};

pub struct CountOps;

impl Pass for CountOps {
    fn name(&self) -> &str { "count-ops" }

    fn anchor(&self) -> Option<&str> { Some("func.func") }   // None: any op

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, _exec: &dyn Exec)
        -> Result<(), PassError>
    {
        let n = ssa.preorder(op).count();
        let _ = (cx, n);
        Ok(())
    }
}
```

## Plugging it into a pipeline

```rust
let pm = PassManager::on("func.func")
    .add(Canonicalize::new())
    .add(CountOps)
    .add(MySelect::new());
pm.run(PassCx::new(&ctx, &dialects), &mut ssa, &exec)?;
```

`PassManager` is a `Pass` too; build nested pipelines with `nest(anchor, inner)`. The manager lends
each anchored op out and runs the pipeline on them in parallel, so your pass sees one isolated op
per call and needs no synchronisation.

## Parallelism inside a pass

`exec` lets a pass split its own work with `split`, which works like `std::thread::scope`: tasks
spawned inside the closure may borrow from the caller, and `split` returns when all of them are done.
Idle threads pick tasks up; a task may call `split` again (nested parallelism).

```rust
let mut parts: Vec<_> = /* independent pieces, e.g. lent-out sub-ops */;
exec.split(|s| {
    for p in parts.iter_mut() {
        s.spawn(move || work(p));
    }
});
```

Use `SsaCfg::lend` / `unlend` (isolated ops) or `fork` / `absorb` (newly built IR) to give each task
its own `SsaCfg`. Do not introduce locks or atomics.

## Pass state and options

- Configuration goes in the struct, set before the run (builder style:
  `Canonicalize::new().region_simplify(RegionSimplify::Aggressive)`).
- Behavior tables the pass uses are fields of the struct, exposed through `*_mut()` accessors so
  users can register more ops (see [Behaviors](behaviors.md)).
- Nothing mutable is shared between runs on different ops. Per-run scratch data lives on the stack
  of `run`.

## Editing the IR

- Typed access: `ssa.get::<T>(op)`, `ssa.is::<T>(op)`.
- Write back: `ssa.update(op, &t)` (same op) or `ssa.rewrite(op, &t, kind)` (A → B).
- Create: `ssa.create(name, t.state())` + `ssa.insert(id, At::..)`.
- Blocks and regions: `create_block`, `insert_block`, `insert_arg`, `blocks`, `regions`, `block_ops`.
- Uses: `uses`, `replace_all_uses`.
- For pattern-style transforms, prefer a `Rule` registered into `Canonicalize` or your own driver on
  top of `Rewriter`.

## Dialect conversions

Conversions (`arith_to_llvm`, `scf_to_cf`, `llvm_to_riscv` …) are passes too. The convention in
mliruno is one file per source → target pair in `passes/conversions/`, named `<Src>To<Dst>` (e.g.
`ArithToLlvm`). A conversion folds source ops first, then rewrites each op into target ops through
their structs. Instruction selection for a new ISA (`llvm → myisa`) is written the same way.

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
