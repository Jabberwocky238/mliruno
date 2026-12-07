# IR: SsaCfg and Operation

`SsaCfg` (in `mlirformat`) sets the tone of the whole compiler: **every** analysis and transform in
mliruno operates on it. It keeps MLIR's layering — operation, region, block, value, attribute, type,
dialect — with a storage model built for parallel work.

## Storage

- Operations, values, blocks and regions each live in a table indexed by an id (`OpId`, `ValueId`,
  `BlockId`, `RegionId`). Everything refers to everything else by id.
- Each value records its definition and all of its uses (use-def chains are always up to date).
- An op node stores an untyped `Operation` — name, flat operand / result / successor / region lists,
  group sizes, attributes, location, result types — plus its links inside the block.

## Splitting and joining

Each `SsaCfg` allocates new ids from its own **id range**. Two pairs of operations build on that:

| operation | meaning |
| --- | --- |
| `fork` / `absorb` | build new IR separately (possibly on another thread) and merge it back |
| `lend` / `unlend` | lend an isolated op out as an independent `SsaCfg`, modify it elsewhere, return it |

Ids do not change across the round trip, so references held outside stay valid. The id-range
counter (`Arc<AtomicU32>`) is the only atomic the architecture allows.

## Operation vs. op struct

There are two views of an op:

- **`Operation`** (defined in `mlircontext`) is the raw, untyped state. It is what the IR stores and
  what generic parsing/printing touches.
- **Op structs** are typed views, one per op, e.g. `mlirformat::dialects::arith::AddI`. They are
  plain structs with `pub` fields and `#[derive(Default)]`, have no lifetime parameter, and are what
  passes work with.

Every op struct implements `mlircontext::Op`, which requires `for<'o> TryFrom<&'o Operation>`:

```rust
if let Some(add) = ssa.get::<arith::AddI>(op) {   // TryFrom<&Operation>
    // add.lhs, add.rhs, add.overflow_flags, add.result
}
ssa.is::<arith::AddI>(op);                          // compares DIALECT.NAME
```

Writing a modified struct back:

| call | effect |
| --- | --- |
| `ssa.update(op, &t)` | in place, same op name: `OpId`, result ids and regions are kept; operands (and use chains), successors, attributes, properties, result types are updated |
| `ssa.rewrite(op, &t, kind)` | replace with another op (A → B): new op is created before the old one, regions are moved over, uses of old results are redirected, the old op is erased |

Both only check counts (result groups, region groups). Region *contents* are edited through the
block / region API of `SsaCfg`, not through the struct.

New ops are created from a struct, never by hand-assembling operand groups: construct with
`Default` plus field assignment (`AddI { lhs, rhs, result, ..Default::default() }`) and let the
macro-generated `Op::state()` produce the `OperationState`.

## Dialects and registration

- `Dialect` (in `mlirformat`) has a `NAMESPACE` and an `OpTable`. Registration is at **run time**
  and by **type**: `dialect.register_op::<AddI>()`.
- The table stores the op struct itself (`Box::new(T::default())`) as `Box<dyn OpUNO>`. `OpUNO` is the
  object-safe face of every `Op + IRParse + IRPrint` struct; `AsmUNO` and `McUNO` likewise for the
  other modes. Assembly and machine-code abilities are registered separately with `register_asm` /
  `register_mc`.
- A `Dialects` set collects dialects; each registered op gets a dense number stored in
  `Operation::kind`, so printing dispatches by index.
- Ops can only be registered into a dialect. Unregistered ops are parse errors.

## Traits are bits

`traits(IsTerminator, NoMemoryEffect, ...)` on an op does **not** generate Rust trait impls. Trait
names are string constants on `mlircontext::Traits`; the macro emits `Op::TRAITS`, and a misspelled
name fails to compile. `Dialects::declare_traits(&mut ctx)` fills a per-op bitmap in the `Context`,
and `ctx.has_trait(op, Traits::IS_TERMINATOR)` is a table lookup.

## Context

`Context` (in `mlircontext`) holds registered dialect information and uniqued objects such as types
and attributes. It is a *relative* singleton — it exists only so that equal objects compare equal
within one context — and it is an ordinary value: create it, pass it by reference. There is no
global context.

## Aliases

Alias definitions (`#map = ...`, `!t = ...`) are expanded while parsing; `SsaCfg` keeps no aliases.
When printing, aliases are recomputed. Which attributes get aliases is decided by each dialect
(`Dialect::aliases()`, `#[mlir::dialect("ns", aliases = [..])]`), not by a global table.

## Affine maps

`AffineMap` and `AffineSet` are shared built-in attributes. Constants are written with macros that
parse at compile time:

```rust
let m = mlir::affine_map!("(d0, d1) -> (d1)");
let s = mlir::affine_set!("(d0)[s0] : (d0 - s0 >= 0)");
```
