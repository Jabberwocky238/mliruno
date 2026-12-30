# IR: SsaCfg and Operation

`SsaCfg` (in `mlirformat`) sets the tone of the whole compiler: **every** analysis and transform in
mliruno operates on it. It keeps MLIR's layering — operation, region, block, value, attribute, type,
dialect — with a storage model built for parallel work.

## Storage

- Operations, values, blocks and regions each live in a table indexed by an id (`OpId`, `ValueId`,
  `BlockId`, `RegionId`). Everything refers to everything else by id.
- Each value records its definition and all of its uses (use-def chains are always up to date).
- An op node stores an untyped `Operation` — name, flat operand / result / successor / region lists,
  group sizes, attributes, location, result types — plus its links inside the block and, for parsed ops, the byte
  offset in the source.

Everything is reached through **handles** that borrow the IR: `ssa.op(id)`, `ssa.value(v)`, `ssa.block(b)`,
`ssa.region(r)` for reading, `op_mut` / `value_mut` / `block_mut` / `region_mut` for changing. `SsaCfg` itself only has
whole-IR operations.

```rust
let users = ssa.value(v).uses();
let first = ssa.block(b).first_op();
ssa.op_mut(op).erase();
```

## Splitting and joining

Each `SsaCfg` allocates new ids from its own **id range**. Two pairs of operations build on that:

| operation | meaning |
| --- | --- |
| `fork` / `absorb` | build new IR separately (possibly on another thread) and merge it back |
| `lend` / `unlend` | lend an isolated op out as an independent `SsaCfg`, modify it elsewhere, return it |

Ids do not change across the round trip, so references held outside stay valid. The id-range
counter is an atomic, not a lock.

## Operation vs. op struct

There are two views of an op:

- **`Operation`** (defined in `mlircontext`) is the raw, untyped state. It is what the IR stores and
  what generic parsing/printing touches.
- **Op structs** are typed views, one per op, e.g. `mlirformat::dialects::arith::AddI`. They are
  plain structs with `pub` fields and `#[derive(Default)]`, have no lifetime parameter, and are what
  passes work with.

Every op struct implements `mlircontext::Op`: `from_op` reads a struct out of an `Operation`, `state` goes the other way.

```rust
if let Some(add) = ssa.op(op).get::<arith::AddI>() {   // Op::from_op
    // add.lhs, add.rhs, add.overflow_flags, add.result
}
ssa.op(op).is::<arith::AddI>();                        // only asks which op it is; does not build the struct
```

Writing a modified struct back:

| call | effect |
| --- | --- |
| `ssa.op_mut(op).update(&t)` | in place, same op name: `OpId`, result ids and regions are kept; operands (and use chains), successors, attributes, properties, result types are updated |
| `ssa.op_mut(op).rewrite(&t, kind)` | replace with another op (A → B): new op is created before the old one, regions are moved over, uses of old results are redirected, the old op is erased |

Both only check counts (result groups, region groups). Region *contents* are edited through the
block and region handles, not through the struct.

New ops are created from a struct, never by hand-assembling operand groups: construct with
`Default` plus field assignment (`AddI { lhs, rhs, result, ..Default::default() }`) and let the
macro-generated `Op::state()` produce the `OperationState`.

## Dialects and registration

- `Dialect` (in `mlirformat`) has a `NAMESPACE` and an `OpTable`. Registration is at **run time**
  and by **type**: `dialect.register_op::<AddI>()`.
- The table maps `(dialect, name)` to an `OpRecord`: one constant per op type, built at compile time, with the op's
  constants and function pointers for parsing, printing and checking. Hooks an op does not have are `None` and cost nothing.
  Assembly and machine-code abilities are registered separately with `register_asm` / `register_mc`.
- A `Dialects` set collects dialects; each registered op gets a dense number stored in
  `Operation::kind`, so printing dispatches by index.
- Ops can only be registered into a dialect. Unregistered ops are parse errors.

## Traits are bits

`traits(IsTerminator, NoMemoryEffect, ...)` on an op does **not** generate Rust trait impls. Trait
names are string constants on `mlircontext::Traits`; the macro emits `Op::TRAITS`, and a misspelled
name fails to compile. `Dialects::declare_traits(&mut ctx)` fills a per-op bitmap in the `Context`,
and `ctx.has_trait(op, Traits::IS_TERMINATOR)` is a table lookup.

## Context

`Context` (in `mlircontext`) holds the trait bitmaps and the tables that intern types, attributes and strings. It is a *relative*
singleton — it exists only so that equal objects compare equal within one context — and it is an ordinary value: create
it, pass it by reference. There is no global context.

Interned objects are referred to by 4-byte handles: `Ty` for types, `Attr` for attributes, `Sym` for strings. Comparing two types is comparing two
numbers. The table is append-only and lock-free, and every `SsaCfg` made from the context (and its forks and lent parts)
shares it. Handles have no ordering on purpose: their numbers depend on thread timing and must never reach the output.
`Operation` stores handles for both types and attributes. In op structs, type fields are `Ty`, while attribute fields
still hold the structured `Attribute`.

Constants hold numbers, not the text they were written as.

## Aliases

Alias definitions (`#map = ...`, `!t = ...`) are expanded while parsing; `SsaCfg` keeps no aliases.
When printing, aliases are recomputed. Which attributes get aliases is decided by each dialect
(`#[mlir::dialect("ns", aliases(loop_unroll, encoding = "sparse"))]`), not by a global table.

## Affine maps

`AffineMap` and `AffineSet` are shared built-in attributes. Build them from text or from expressions:

```rust
let m = AffineMap::parse("(d0, d1) -> (d1)").unwrap();
let id = AffineMap::identity(2);
let s = AffineSet::parse("(d0)[s0] : (d0 - s0 >= 0)").unwrap();
```
