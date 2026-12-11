# Behaviors and Rewrite Rules

Existing passes know nothing about your ops beyond their trait bits. To make them understand your
ops, implement the relevant **behavior** for your op structs and register it into the pass instance.

## Trait bits first

Many questions are answered by bits alone; declare them in `traits(..)`:

| bit | effect on passes |
| --- | --- |
| `NoMemoryEffect` (or `Pure`-style sets) | DCE may delete unused results, CSE may merge |
| `HasRecursiveMemoryEffects` | effects = union of nested ops |
| `IsTerminator`, `ReturnLike` | block structure, region control flow |
| `IsCommutative` | canonicalize moves constants to the right |
| `IsolatedFromAbove` | op may be lent out and processed in parallel |
| `ConstantLike` | treated as a constant by folding and CSE |

Only implement a behavior when a bit is not enough.

## Implementing a behavior

Example: side effects for a store-like op.

```rust
use mliruno::context::OpId;
use mliruno::format::SsaCfg;
use mliruno::pass::{Effect, Effects};

impl<'a> Effects<'a> for MyStore {
    fn effects(&self, _ssa: &SsaCfg<'a>, _op: OpId, out: &mut Vec<Effect>) {
        out.push(Effect::write(self.addr));
    }
}
```

Register it into the passes that should see it:

```rust
let mut dce = TrivialDeadCodeElimination::new();
dce.effects_mut().add::<MyStore>();

let mut cse = CommonSubexpressionElimination::new();
cse.effects_mut().add::<MyStore>();

let mut canon = Canonicalize::new();
canon.behaviors_mut().effects_mut().add::<MyStore>();
```

Each pass owns its tables, so two pipelines in one program can see different sets of ops.

## Available behaviors

| behavior | trait | table | what it answers |
| --- | --- | --- | --- |
| side effects | `Effects` | `EffectsTable` | what the op reads, writes, allocates, frees |
| folding | `Fold`, `Materialize` | `FoldTable` | fold to a constant / existing value; build a constant op for a dialect |
| branches | `Branch` | `BranchTable` | which operands feed which successor's block arguments |
| region control flow | `RegionBranch`, `RegionTerminator` | `RegionBranchTable` | how control enters, loops and leaves regions (`scf.for`, `scf.if` …) |
| slot promotion | `Allocation`, `SlotAccess` | `PromoteTable` | which ops allocate / load / store a promotable slot (mem2reg) |
| global data | `GlobalData` (in `mlirtarget`) | `DataTable` | bytes, symbol and section for a global (object output) |

`Behaviors` bundles effects, fold, branch and region-branch tables for passes that need all of them;
`Behaviors::upstream()` registers every upstream implementation.

## Folding

```rust
use mliruno::context::Attribute;
use mliruno::pass::{Fold, Folded};

impl<'a> Fold<'a> for SatAdd {
    /// `consts[i]` is the constant value of operand i, if it is a constant.
    fn fold(&self, _ssa: &SsaCfg<'a>, _op: OpId, consts: &[Option<&Attribute<'a>>]) -> Option<Vec<Folded>> {
        match consts {
            [_, Some(rhs)] if is_zero(rhs) => Some(vec![Folded::Value(self.lhs)]),   // x + 0 → x
            [Some(a), Some(b)] => Some(vec![Folded::Attr(sat_add_const(a, b)?)]),    // both constant
            _ => None,                                                              // can't fold
        }
    }
}
canon.behaviors_mut().fold_mut().add::<SatAdd>();
```

`fold` returns, per result, either an existing value or a constant attribute. Constants are turned
back into ops by the dialect's `Materialize` implementation. `fold_in_place` (optional) may return a
modified copy of the op instead, e.g. after merging constant operands. `is_zero` and
`sat_add_const` above are your own helpers.

## Rewrite rules

A rule is a standalone unit with a root op type and a benefit. It changes IR only through the
`Rewriter`, which records each change so the driver knows which ops to revisit.

```rust
use mliruno::context::OpId;
use mliruno::pass::{Rewriter, Rule};

/// sat_add(x, 0) → x
pub struct SatAddZero;

impl<'a> Rule<'a> for SatAddZero {
    type Root = SatAdd;
    const BENEFIT: u16 = 1;

    fn rewrite(&self, r: &SatAdd, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(c) = rw.constant(r.rhs) else { return false };   // no match → change nothing
        if !is_zero(&c) { return false }
        rw.replace(op, &[r.lhs]);
        true
    }
}

let mut canon = Canonicalize::new();
canon.rules_mut().add(SatAddZero);
```

Useful `Rewriter` methods: `def::<T>(value)` (defining op as a struct), `constant(value)`,
`create(&t, before)` / `create_at(&t, at)`, `update`, `replace`, `replace_all_uses`, `erase`,
`inline_region_before`, `split_block`, `merge_blocks`, `clone_region`.

Rules:

- If the rule does not match, return `false` **without changing anything**.
- Build new ops from structs (`rw.create(&MulAcc { .. }, op)`), never from raw `Operation`s.
- Rules run concurrently on different functions: no shared mutable state in the rule struct.

## Where to put the code

In mliruno itself, behavior implementations live in `mlirpass/src/behaviors/<behavior>/<dialect>.rs`,
each file with a registration function called by `upstream()`. In your own crate, mirror that: one
`register(&mut XTable)` function per behavior for your dialect, and call them where you build your
passes.
