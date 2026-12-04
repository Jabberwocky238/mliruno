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

## Ops and registries

An op is a struct of its attributes and properties, and an `OpSpec`: its name, the groups of its
operands, results, successors and regions (`Group::one`, `optional`, `variadic`), its traits and
memory effects. The struct holds no operand, result, successor or region: those are in the `SSA`.

A registry (`Registry`) is an enum of every op a program knows, each boxed: the `O` of
`SSA<'a, O>`. `Contains<T>`: the registry has op `T`; a pass that uses `T` asks for it
(`O: Registry + Contains<T>`), and a registry without `T` does not compile with it.

mlircontext has the traits alone. mlirformat's macros write them: `#[mlir::op]` an op,
`#[mlir::dialect("ns", ops = [..])]` a dialect, `#[mlir::registry]` a registry of dialects.

## `SSA<'a, O>`

The one IR: values with their definition and their uses, ops in order in blocks, blocks in
regions, regions on ops. A reader builds it; a printer, a verifier, a pass and an exporter work on
it.

| | |
| --- | --- |
| make | `create(T { .. }, OperationState::default().operand(v).result(ty).region())`, `insert(op, At::End(block))`, `detach`, `move_op`, `erase`, `replace_op` |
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
