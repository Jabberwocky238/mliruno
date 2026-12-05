# Folds, canonicalization and patterns

## Your dialect's rewrites: `DialectRewrites`

`canonicalize` (and every pass that folds) works on any registry whose dialects each have mlirpass's
`DialectRewrites`:

```rust
pub trait DialectRewrites<'a, O> {
    type Folds: FoldList<'a, O>;              // the ops that fold: (A, (B, ()))
    type Canonicalizations: Patterns<'a, O>;  // the canonicalization patterns of the dialect's ops
    type Constants: Materialize<'a, O>;       // how the dialect makes a constant (NoConstants if it does not)
}
```

Implement it for your dialect enum in your crate. A dialect with nothing to fold:

```rust
use mlirpass::{DialectRewrites, NoConstants};

impl<'a, O: mlirformat::Registry<'a>> DialectRewrites<'a, O> for XuantieDialect<'a> {
    type Folds = ();
    type Canonicalizations = ();
    type Constants = NoConstants;
}
```

Without it, a registry containing your dialect does not satisfy `canonicalize`'s bounds, and the
pipeline does not compile — you find out at build time, not at run time.

## Folds

A fold is `Fold<'a, O>` on the op: constants of its operands in, its results out.

```rust
impl<'a, O: Registry + Contains<Mula<'a>>> Fold<'a, O> for Mula<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, operands: Operands<'_, 'a>) -> FoldResult<'a> {
        // mula acc, x, 0 → acc
        match operands {
            [_, _, Some(z)] | [_, Some(z), _] if is_zero(z) => {
                FoldResult::Results(vec![Folded::Value(Mula::acc(ssa, op))])
            }
            _ => FoldResult::Failed,
        }
    }
}
```

and list it: `type Folds = (Mula<'a>, ());`.

## Patterns

A pattern is a type:

```rust
pub struct FuseMulAdd;

impl<'a, O> Pattern<'a, O> for FuseMulAdd
where
    O: Registry + Contains<Mula<'a>> + Contains<arith::Addi<'a>> + Contains<arith::Muli<'a>>,
{
    const NAME: &'static str = "xuantie-fuse-mul-add";
    const BENEFIT: u16 = 2;

    fn matches(op: &O) -> bool { <O as Contains<arith::Addi<'a>>>::as_op(op).is_some() }

    fn apply(r: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        // addi(muli(a, b), c) with the muli used once → xuantie.mula c, a, b
        // ...build with Mula::state(MulaParts { .. }, ..) and r.create, then r.replace_op(op, ..)
        true
    }
}
```

- Canonicalization patterns go in your dialect's `Canonicalizations`, so `canonicalize` runs them.
- Patterns of a transformation go in your own pass, run with `apply_greedily` over a `Selection` of a
  pattern set `(FuseMulAdd, (FuseShiftAdd, ()))`. They are tried by benefit, then name — never by the
  order you wrote them.
- Dialect conversion (`apply_partial_conversion`) takes the ops to convert and the illegal ops as op
  sets too.

All changes go through the `Rewriter`, which keeps the undo log and notifications.
