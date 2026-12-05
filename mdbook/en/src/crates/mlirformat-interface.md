# Interfaces

An interface is an **ordinary trait, implemented by whoever defines the trait**:

- Interfaces that say **what an op is** (`BranchOpInterface`, `RegionBranchOpInterface`,
  `InferTypeOpInterface`, memory effects, symbols, `CastOpInterface`, `ViewLikeOpInterface`, ...) are
  defined in mlirformat and implemented there, in the op's file.
- Interfaces about **the work of passes** (folds, canonicalization patterns, constant
  materialization, bufferization, inlining, ConvertToLLVM / ConvertToEmitC) are defined in mlirpass
  and implemented there for mlirformat's ops — a local trait for a foreign type, which the orphan rule
  allows.

## The op level

An interface's supertrait is `Op`; read-only methods take `&self`, the `SSA` and the `OpId`:

```rust
impl<'a> BranchOpInterface<'a> for CondBr<'a> {
    fn get_successor_operands<O: Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, index: u32)
        -> SuccessorOperands<'a>
    {
        group_successor(ssa, op, 1 + index as usize)
    }
    // ...
}
```

Methods that change the IR are associated functions taking `&mut SSA` (or a rewriter) and an `OpId`,
reading the op themselves with `get::<Self>` — so no borrow of an op inside the `SSA` while changing
the `SSA`.

## The enum level

Each interface comes with a visitor and an `…Ops` trait:

```rust
pub trait BranchOpInterfaceVisitor<'a> {
    type Out;
    fn visit<T: BranchOpInterface<'a>>(self, op: &T) -> Self::Out;
}

pub trait BranchOpInterfaceOps<'a> {
    fn visit_branch_op_interface<V: BranchOpInterfaceVisitor<'a>>(&self, v: V) -> Option<V::Out>;
}
```

`#[mlir::dialect]` writes `…Ops` for the dialect enum from its `interfaces = [..]` list (a `match`;
ops not listed give `None`), and `#[mlir::registry]` delegates to the dialects. Helper functions wrap
the visitor for callers:

```rust
fn successor_operands<'a, O: Registry<'a> + BranchOpInterfaceOps<'a>>(ssa: &SSA<'a, O>, op: OpId, index: u32)
    -> Option<SuccessorOperands<'a>>;
```

A pass states the interfaces it needs in its bounds:
`fn run<O: Registry<'a> + BranchOpInterfaceOps<'a>>(..)`.

An op listed without an `impl` does not compile; an `impl` not listed is caught by the acceptance
script.
