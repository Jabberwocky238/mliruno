# mlircontext

[中文](README.zh-CN.md)

The core of MLIR in Rust, upstream's `mlir/IR` (MLIR **23.1.5**): one IR, `SSA`, and the op sets
it holds. `no_std` + `alloc`.

```sh
cargo add mlircontext
```

## No dynamic dispatch, no reflection

There is no `dyn Op`, no `TypeId`, no `Any`, no downcast and no registry looked up at run time.
What a program knows is its **op set**, an enum of every op it has; which dialects there are and
what each op can do is fixed by that type when the program compiles. An op that is not in the set
is not an op the program can read, make or match on: code using it does not compile.

## Ops and op sets

An op is a struct of its attributes and properties, and an `OpSpec`: its name, the groups of its
operands, results, successors and regions (`Group::one`, `optional`, `variadic`), its traits and
memory effects. The struct holds no operand, result, successor or region: those are in the `SSA`.

```rust
use mlircontext::{ops, Group, Op, OpSet, OpSpec};

#[derive(Debug, Clone, PartialEq)]
pub struct Const { pub value: i64 }

impl Op for Const {
    const SPEC: &'static OpSpec = &OpSpec { results: &[Group::one("result")], ..OpSpec::new("toy.const") };
}

#[derive(Debug, Clone, PartialEq)]
pub struct Add;

impl Op for Add {
    const SPEC: &'static OpSpec =
        &OpSpec { operands: &[Group::one("lhs"), Group::one("rhs")], results: &[Group::one("result")], ..OpSpec::new("toy.add") };
}

/// A dialect's op enum: one boxed variant per op
#[ops(Const, Add)]
pub enum ToyOp {}

/// An op set: an enum of dialects' op enums, one level
#[derive(Debug, Clone, PartialEq, OpSet)]
pub enum MyOps {
    Toy(ToyOp),
}
```

| item | what it is |
| --- | --- |
| `#[ops(A, B<'a>, ..)]` | on an empty enum: a dialect's op enum, `A(Box<A>)`, .. ; `OpSet`, `Contains<A>` for each op, `Leaf` naming the enum as the op's dialect |
| `#[derive(OpSet)]` | on an enum of dialects' op enums: `OpSet`, `Embed<D>` for each dialect, `Contains<T>` for every op of them |
| `OpSet` | the spec of the op held, the specs of every op of the set |
| `Contains<T>` | the set has op `T`: a pass that uses `T` asks for it (`O: OpSet + Contains<T>`) |

A set holds dialects only, never another set: upstream's dialects come into a user's set as
variants of their own (written by a convenience macro of the crate that defines them).

## `SSA<'a, O>`

The one IR: values with their definition and their uses, ops in order in blocks, blocks in
regions, regions on ops. A reader builds it; a printer, a verifier, a pass and an exporter work on
it.

| | |
| --- | --- |
| make | `create(T { .. }, New::default().operand(v).result(ty).region())`, `insert(op, At::End(block))`, `detach`, `move_op`, `erase`, `replace_op` |
| change | `set_operand`, `set_operand_group`, `replace_all_uses`, `replace_uses_if`, `set_successor`, `add_block`, `add_arg`, `erase_arg`, `split_block`, `splice`, `splice_region`, `clone_op` (with a `Mapping`) |
| read | `get::<T>(op)`, `operands`, `operand_group`, `results`, `successors`, `regions`, `uses`, `def`, `defining_op`, `parent_op`, `block_ops`, `preorder`, `postorder` |
| apart | `fork` / `absorb` (parts read apart, taken into one IR), `lend` / `unlend` (an isolated op changed apart, on any thread, and taken back) |

Ids are by segment: an `SSA` makes its ids in a segment of its own, so parts built or changed
apart come back together with no id changed, whatever executor ran them.

Not in the `SSA`: undo logs and incremental verification (the rewriter's), symbol tables (the
pass library's), diagnostics (a `Diagnostics` the caller hands in). Dialect resources are in it,
as MLIR keeps them in its context.

## Features

| feature | default | what |
| --- | --- | --- |
| `std` | yes | `std` for serde; without it, `no_std` + `alloc` |

## License

MIT
