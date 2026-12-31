# Behaviors and Rewrite Rules

Existing passes know nothing about your ops beyond their trait bits. To make them understand your
ops, implement the relevant **behavior** for your op structs and register it into the pass instance.

## Trait bits first

Many questions are answered by bits alone; declare them in `traits(..)`:

| bit | effect on passes |
| --- | --- |
| `NoMemoryEffect` (or `Pure`-style sets) | DCE may delete unused results, CSE may merge |
| `HasRecursiveMemoryEffects` | effects = union of nested ops |
| `Reads(addr, result)`, `Writes(addr, value)`, `Allocates(result)` … | what memory the op touches; see below |
| `IsTerminator`, `ReturnLike` | block structure, region control flow |
| `IsCommutative` | canonicalize moves constants to the right |
| `IsolatedFromAbove` | op may be lent out and processed in parallel |
| `ConstantLike` | treated as a constant by folding and CSE |

Only implement a behavior when a bit is not enough.

## Memory effects

Memory effects are declared in the op, not registered into passes:

```rust
#[mlir::op(
    "mydsp.load",
    format = "$addr attr-dict `:` type($addr) `->` type($result)",
    traits(Reads(addr, result))
)]
pub struct MyLoad {
    pub addr: ValueId,
    pub result: Ty,
}
```

Every pass — DCE, CSE, GVN, LICM, the scheduler — sees them. An op that declares nothing and has no `NoMemoryEffect` is treated
as "may touch anything", which is always safe.

When the accesses cannot be expressed that way, add `CustomMemAccess` to `traits(..)` and write them by hand:

```rust
use mliruno::context::OpId;
use mliruno::format::{Access, AccessSize, MemAccess, MemAccessFn, SsaCfg};

impl MemAccess for MyOdd {
    // leaving this out is a compile error
    const ACCESS: Option<MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _ssa: &SsaCfg<'_>, _op: OpId) -> Option<Vec<Access>> {
        Some(vec![Access::write(self.addr, AccessSize::Whole)])   // None: unknown
    }
}
```

## Registering a behavior

Other behaviors are traits you implement for your op struct and register in the pipeline's `Behaviors`:

```rust
let mut behaviors = Behaviors::upstream(&dialects);
behaviors.op::<SatAdd>().fold();
```

The whole pipeline shares this one table: register an op once and every pass sees it. It only works with the `Dialects` it was built
for; the pipeline reports an error otherwise.

## Available behaviors

| behavior | trait | on `Behaviors` | what it answers |
| --- | --- | --- | --- |
| folding | `Fold`, `Materialize` | `fold()` | fold to a constant / existing value; build a constant op for a dialect |
| branches | `Branch` | `branch()` | which operands feed which successor's block arguments |
| region control flow | `RegionBranch`, `RegionTerminator` | `region()` | how control enters, loops and leaves regions (`scf.for`, `scf.if` …) |
| slot promotion | `Allocation`, `SlotAccess` | `promote()` | which ops allocate / load / store a promotable slot (mem2reg) |
| inlining | — | `InlineTable`, kept by the `Inline` pass | which ops are calls, callables and returns |
| bufferization | `Bufferize` | `bufferize()` | how a tensor op becomes a memref op |

`Behaviors::upstream(&dialects)` registers every upstream implementation; `Behaviors::new(&dialects)` starts empty.

## Folding

```rust
use mliruno::context::Attribute;
use mliruno::pass::{Fold, Folded};

impl<'a> Fold<'a> for SatAdd {
    /// `consts[i]` is the constant value of operand i, if it is a constant.
    fn fold(&self, _ssa: &SsaCfg<'a>, _op: OpId, consts: &[Option<&Attribute<'a>>]) -> Option<Vec<Folded>> {
        match consts {
            [_, Some(rhs)] if is_zero(rhs) => Some(vec![Folded::Value(self.lhs)]),   // x + 0 → x
            _ => None,                                                               // can't fold
        }
    }
}
behaviors.op::<SatAdd>().fold();
```

`fold` returns, per result, either an existing value or a constant attribute. Constants are turned
back into ops by the dialect's `Materialize` implementation. `fold_in_place` (optional) may return a
modified copy of the op instead, e.g. after merging constant operands. `is_zero` is your own helper:

```rust
fn is_zero(a: &Attribute<'_>) -> bool { a.as_i64() == Some(0) }
```

## Rewrite rules

A rule is a standalone unit with a root op type and a benefit. It changes IR only through the
`RuleRewriter`, which records each change so the driver knows which ops to revisit.

```rust
use mliruno::context::OpId;
use mliruno::pass::{Rule, RuleRewriter};

/// sat_add(x, 0) → x
pub struct SatAddZero;

impl<'a> Rule<'a> for SatAddZero {
    type Root = SatAdd;
    const BENEFIT: u16 = 1;

    fn rewrite(&self, r: &SatAdd, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let fold = rw.behaviors().fold();
        let Some(c) = fold.constant_attr(rw.ctx(), rw.ssa(), r.rhs) else { return false };   // no match → change nothing
        if !is_zero(&c) { return false }
        rw.replace(op, &[r.lhs]);
        true
    }
}

let mut canon = Canonicalize::new();
canon.rules_mut().add(SatAddZero);
```

Useful `Rewriter` methods: `ssa()`, `ctx()`, `behaviors()`, `create(&t, before)` / `create_at(&t, at)`, `create_value`, `replace_with`, `update`, `replace`, `replace_all_uses`, `erase`,
`inline_region_before`, `split_block`, `merge_blocks`, `clone_region`.

Rules:

- If the rule does not match, return `false` **without changing anything**.
- Build new ops from structs (`rw.create(&MulAcc { .. }, op)`), never from raw `Operation`s.
- Rules run concurrently on different functions: no shared mutable state in the rule struct.

## Where to put the code

In mliruno itself, behavior implementations live in `mlirpass/src/behaviors/<behavior>/<dialect>.rs` and are added in each table's
`upstream()`. In your own crate, keep one file per behavior and add them where you build your passes.
