# Interfaces on your ops

Upstream passes see your ops through interfaces. `cse` needs to know an op is pure, `canonicalize`
which ops are constants, control-flow simplification which ops branch.

## Traits and effects first

Much of what passes ask is answered by the declaration itself:

- `traits(..)` in `#[mlir::op]`: `IsTerminator`, `Commutative`, `ConstantLike`, `IsolatedFromAbove`,
  `SameOperandsAndResultType`, ...
- `effects(..)`: `effects()` for pure, `effects(read(operand = 0))`, `alloc(result = 0)`, ...

`cse` and `trivial-dce` work on your ops from these alone.

## Interfaces defined in mlirformat

Interfaces that say *what an op is* (`BranchOpInterface`, `RegionBranchOpInterface`,
`InferTypeOpInterface`, `CastOpInterface`, `ViewLikeOpInterface`, `SymbolOpInterface`, ...) are
mlirformat's traits. Implement them for your op in your crate — your type, foreign trait:

```rust
impl<'a> mlirformat::InferTypeOpInterface<'a> for Mula<'a> { /* .. */ }
```

and list the op in your dialect's `interfaces = [..]`, so the dialect's enum dispatches it:

```rust
#[mlir::dialect("xuantie", ops = [..], interfaces = [InferTypeOpInterface(Mula, Muls)])]
pub enum XuantieDialect<'a> {}
```

The registry delegates to the dialect; a pass bounded by `O: InferTypeOpInterfaceOps<'a>` now sees
your ops. Listing an op without an `impl` does not compile.

## Interfaces defined in mlirpass

Interfaces about the work of passes (folds, canonicalization, constant materialization,
bufferization, `ConvertToLLVM`, ...) are mlirpass's traits. Implement them for your dialect or ops in
your crate the same way — see [Folds, canonicalization and patterns](rewrites.md).

## Your own interfaces

An interface only your extension needs is just a trait in your crate, with your own visitor/`…Ops`
pair if you need enum-level dispatch. Upstream does not need to know.
