# mlircontext: SSA and op sets

mlircontext is the core, the counterpart of upstream's `mlir/IR`: the one IR, `SSA<'a, O>`, and the
traits an op set satisfies. It is `no_std` + `alloc` and depends on nothing in MLIR but moremath.
It has no macros: the macros that write ops, dialects and registries live in
[mlirformat](mlirformat.md).

## Ops

An op is a struct holding **only its properties** (attributes stored on the op), together with an
`OpSpec`:

```rust
pub trait Op { const SPEC: &'static OpSpec; }
```

`OpSpec` says the op's name, the groups of its operands, results, successors and regions
(`Group::one`, `Group::optional`, `Group::variadic`), and its `Traits` (trait set and memory effects).
Operands, results, successors and regions are **not** fields of the struct: they live in the `SSA`.
Changing an operand never rebuilds the op struct.

A hand-written op, as mlirpass's tests declare one:

```rust
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Add;

impl Op for Add {
    const SPEC: &'static OpSpec = &OpSpec {
        operands: &[Group::one("lhs"), Group::one("rhs")],
        results: &[Group::one("result")],
        traits: Traits { set: TraitSet { is_commutative: true, ..TraitSet::EMPTY },
                         effects: Effects::Known(&[]), ..Traits::NONE },
        ..OpSpec::new("toy.add")
    };
}
```

In practice ops are declared with mlirformat's `#[mlir::op]`, which writes this and much more.

## Op sets: `Registry` and `Contains<T>`

The registry is an **enum of every op the program knows**, each leaf in a `Box`; it is the `O` of
`SSA<'a, O>`. There is no run-time context: different op set types *are* different contexts.

- `Registry` gives an op's name and `OpSpec`, cloning, comparison, and the list of all the set's specs.
- `Contains<T>` says the set has op `T`. `ssa.get::<T>(op)`, `ssa.get_mut::<T>(op)` and
  `ssa.create(T { .. }, state)` rely on it (a `match` inside). Code that uses `T` says so in its
  bounds, `O: Registry + Contains<T>`, and a set without `T` does not compile.

Layout: a dialect enum is a tag and a `Box`, two machine words; a registry adds a tag, three words.

## `SSA<'a, O>`

Values have a defining point and a use list; ops sit in order in blocks, blocks in regions, regions
belong to ops. Parsing builds it; printing, verifying, passes and export all use it directly. The
lifetime `'a` is the source text that types, attributes and locations borrow.

| | |
| --- | --- |
| Build | `create(T { .. }, OperationState::default().operand(v).result(ty).region())`, `insert(op, At::End(block))`, `detach`, `move_op`, `erase`, `replace_op` |
| Change | `set_operand`, `set_operand_group`, `replace_all_uses`, `replace_uses_if`, `set_successor`, `add_block`, `add_arg`, `erase_arg`, `split_block`, `splice`, `splice_region`, `clone_op` (with a `Mapping`) |
| Query | `get::<T>(op)`, `operands`, `operand_group`, `results`, `successors`, `regions`, `uses`, `def`, `defining_op`, `parent_op`, `block_ops`, `preorder`, `postorder` |
| Split | `fork` / `absorb` (pieces read apart, made one IR), `lend` / `unlend` (an isolated op taken out, changed on any thread, put back) |

### Ids and segments

`OpId`, `ValueId`, `BlockId`, `RegionId` are each a `NonZeroU64`: a **segment** in the high 32 bits,
an index in the low 32. Each `SSA` creates ids in its own segment, so parts built or changed apart
merge back with every id unchanged, whatever the executor. Segment numbers come from a counter shared
through an `Arc` handed to forked `SSA`s, not from a global.

### What is not in `SSA`

- Undo logs and incremental verification belong to mlirpass's rewriter (as upstream).
- The symbol table cache belongs to mlirpass.
- Diagnostics are collected by a `Diagnostics` the caller passes in.
- Aliases are syntax only: expanded when reading, regenerated when printing.
- Dialect resources *are* in `SSA`, since upstream keeps them in the context and there is none here.

## Features

| Feature | Default | Effect |
| --- | --- | --- |
| `std` | yes | serde's `std`; off: `no_std` + `alloc` |
