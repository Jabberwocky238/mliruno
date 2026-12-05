# mlirpass: transformations

mlirpass changes the IR: the pass manager, pattern rewriting, dialect conversion, analyses, folds and
canonicalizations, and upstream's transforms and lowerings that do not touch LLVM (the `*-to-llvm`
lowerings are on the mlirllvm side). It works on mlircontext's `SSA<O>`, and everything in it is
generic over the op set `O`.

> *In progress:* the port onto `SSA<O>` is under way. Sources not yet ported wait in `src/legacy/`
> (not built) and leave it as they are ported.

## Passes are types

```rust
pub trait Pass<'a, O, X> {
    const NAME: &'static str;
    const ANCHOR: Option<&'static str> = None;
    const OPTIONS: &'static [&'static str] = &[];

    /// Runs on `op`; work that can go in parallel runs on `x`
    fn run(ssa: &mut SSA<'a, O>, op: OpId, options: &Options<'_>, x: &X) -> Result<(), Error>;
}
```

What a pass needs of the ops is in its bounds. `trivial-dce` needs nothing beyond a registry;
`reconcile-unrealized-casts` needs the cast op:

```rust
impl<'a, O: Registry, X: Executor + Sync> Pass<'a, O, X> for TrivialDce { .. }
impl<'a, O: Registry + Contains<UnrealizedConversionCast<'a>>, X: Executor + Sync> Pass<'a, O, X>
    for ReconcileUnrealizedCasts { .. }
```

## Pass sets and the pipeline

A set of passes is a type list: `()`, `(P, Rest)`, or `BothPasses<A, B>` (trait `PassSet`).
Upstream's dialect-independent passes are

```rust
pub type Transforms = (Canonicalizer, (Cse, (StripDebugInfo, (TrivialDce, ()))));
```

and a user's set is `BothPasses<Transforms, Mine>` — no macro needed.

- `--pass-pipeline` is a run-time string; each pass is found by name in the set. Names in a set are
  unique (`check_unique`), so how a set is arranged or combined does not change the result.
- Lookup compares against the static list of types, monomorphized: no function pointers stored, no
  reflection.
- `PassManager<'a, O, X, P, V>` records the pass names and options of a pipeline and dispatches
  through `P`. The check after each pass is a type too (`trait Verify`; `NoVerify` for none).

```rust
let pm = mlirpass::parse::<O, X, BothPasses<Transforms, Mine>, NoVerify>(
    "builtin.module(func.func(canonicalize,cse))")?;
pm.run(&mut ssa, module, &moremath::ThreadMulti::default())?;
```

## Patterns

```rust
pub trait Pattern<'a, O> {
    const NAME: &'static str;
    const BENEFIT: u16 = 1;
    fn matches(op: &O) -> bool { true }
    fn apply(r: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool;
}
```

Sets are `()`, `(P, Rest)`, `BothPatterns<A, B>` (trait `Patterns`). The order patterns are tried in
is the `Selection`'s: by benefit, then by name — not the order of the type list.

Drivers:

- `apply_greedily` — the greedy pattern driver, with folding (`GreedyConfig`).
- `apply_partial_conversion`, `apply_type_conversion` — dialect conversion: which ops to convert and
  which are illegal are op sets too (`OpSet<O>`).

## The rewriter

Every change goes through `Rewriter` (`create`, `create_block`, `replace_op`, `replace_op_uses`,
`erase_op`, `convert_block_args`, ...). The rewriter, not the `SSA`, keeps what upstream's rewriter
keeps: the undo log, worklist notifications, incremental checks.

## Interfaces defined here

Interfaces about the work of passes — folds, canonicalization patterns, constant materialization,
bufferization, inlining, `ConvertToLLVM` / `ConvertToEmitC` — are defined in mlirpass and implemented
here for mlirformat's ops. Each dialect lists, in its `mod.rs`, which ops implement which of them;
mlirpass's own macros write the enum-level dispatch.

## Layout

| Path | Contents | Upstream |
|---|---|---|
| `pass.rs` | `Pass`, `PassSet`, `PassManager`, pipeline syntax, `Verify` | `mlir/Pass` |
| `rewrite.rs` | `Rewriter`, `Pattern`, greedy driver, dialect conversion | `PatternMatch`, `GreedyPatternRewriteDriver`, `DialectConversion` |
| `analysis.rs` | effects, dominance, data layout, memref layout | `Analysis`, `Interfaces` |
| `symbols.rs` | symbol tables | `SymbolTable` |
| `transforms/` | dialect-independent passes | `mlir/lib/Transforms` |
| `dialects/<d>/` | a dialect's interfaces, folds, canonicalizations, its own transforms | `Dialect/*/IR`, `Dialect/*/Transforms` |
| `conversion/` | dialect-to-dialect lowerings (`scf_to_emitc.rs`, `tosa_to_linalg.rs`, ...) | `mlir/lib/Conversion` |

## Features

`dialect.<name>` turns on a dialect's passes and patterns; a pass that spans dialects is built where
all its dialects are on. `std` is on by default; off, the crate is `no_std` + `alloc`.
