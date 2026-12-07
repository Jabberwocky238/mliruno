# Ops and Dialects

## Define a dialect

```rust
// src/dialect/mod.rs
use mliruno::format::{mlir, Dialect as _};

mod mulacc;
mod sat_add;
pub use mulacc::MulAcc;
pub use sat_add::SatAdd;

#[mlir::dialect("mydsp")]
pub struct MyDspDialect;

impl MyDspDialect {
    /// The dialect with all of its ops registered; `default()` is an empty table.
    pub fn all() -> Self {
        let mut d = Self::default();
        d.register_op::<MulAcc>();
        d.register_op::<SatAdd>();
        d
    }
}
```

`#[mlir::dialect]` generates the `Dialect` impl (namespace, op table, `Default`). Options:

- `aliases = [..]` — which attribute kinds get printed as aliases (`#foo = ...`), like MLIR's
  `OpAsmDialectInterface::getAlias`.

## Define an op

One op per file. The struct has `pub` fields, no lifetime, and derives `Default` through the macro.

```rust
// src/dialect/sat_add.rs
use mliruno::context::{Type, ValueId};
use mliruno::format::mlir;

/// Saturating add: `%r = mydsp.sat_add %a, %b : i16`
#[mlir::op(
    "mydsp.sat_add",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    traits(IsCommutative, NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct SatAdd {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Type<'static>,
}
```

What you get: `IRParse` / `IRPrint` from `format`, `Op` (`NAME = "sat_add"`, `DIALECT = "mydsp"`,
`TRAITS`, `state()`), `TryFrom<&Operation>` and `Default`. No `asmfmt`/`mcfmt` → no assembly or
machine-code traits.

### Field kinds

| field | role |
| --- | --- |
| `ValueId` / `Option<ValueId>` / `Vec<ValueId>` | operand: single / optional / variadic |
| `Type<'static>` | result (its type) |
| `#[dtype] rd: Gpr` (register type) | result whose type is a register |
| `#[dtype(reg = Gpr)] rs: ValueId` | operand whose value type must be the register class `Gpr` |
| `#[dtype(reg = Frm, when = rm)] frm: Option<ValueId>` | operand present only when `rm` says so (implicit operand) |
| `#[dtype(is = ..)]` | result with a fixed type (not printed) |
| `#[attr(..)] x: Option<Attribute<'static>>` or a typed value | attribute / property; `dialect = "..", default = "..", int = .., symbol, dense = ..` |
| `RegionId` or `#[region]` | region |
| `BlockId` / `Vec<BlockId>` or `#[successor]` | successor(s) |
| `#[name = "overflowFlags"]` | spelling in the text, if different from the field name |

### Format language

The `format` string is MLIR's declarative assembly format: `$field`, literals in backticks,
`type($x)`, `attr-dict`, `attr-dict-with-keyword`, `functional-type(..)`, `$region`, `$succ`,
optional groups `( ... $anchor^ )?`. mliruno additions instead of `custom<..>`:

- optional groups can be anchored on an optional result;
- `` ` ` `` is a whitespace literal;
- `async($token, $deps)` — gpu-style async prefix;
- `index_list($dynamic, $static)` — mixed `[%a, 4, %b]` lists (static `i64::MIN` marks a dynamic slot).

If an op really cannot be expressed, write `IRParse` / `IRPrint` by hand for that op and put shared
fragments into dialect helper functions. There is deliberately no generic custom-directive callback.

### Enum attributes

```rust
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[cases(dialect = "mydsp.round")]
pub enum Round { #[default] Nearest, Zero, Up, Down }
```

`#[derive(mlir::Cases)]` makes an enum usable as an attribute field; `#[cases(int = ..)]` stores it as an
integer instead.

## Build and edit ops in code

Always through the struct:

```rust
use mliruno::context::Op as _;
use mliruno::format::At;

let add = SatAdd { lhs: a, rhs: b, result: i16.clone() };
let id = ssa.create("mydsp.sat_add", add.state());   // Op::state() lays out the operation
ssa.insert(id, At::Before(user));                    // or rw.create(&add, before) in a rule

if let Some(mut s) = ssa.get::<SatAdd>(id) {
    s.rhs = c;
    ssa.update(id, &s)?;                         // in place
}
ssa.rewrite(id, &MulAcc { .. }, dialects.kind_of("mydsp.mulacc"))?;  // replace A → B
```

> Inside passes, prefer the `Rewriter` (see [Behaviors and Rewrite Rules](behaviors.md)); it records
> changes so the driver can revisit affected ops.

## Register and use

```rust
let mut dialects = Dialects::new();
dialects.add(dialect!(Builtin));
dialects.add(dialect!(Func));
dialects.add(MyDspDialect::all());
let mut ctx = Context::new();
dialects.declare_traits(&mut ctx);
```

Now `uno-opt`-style tools built on these `Dialects` parse and print `mydsp.*`, and `ctx.has_trait`
answers for your ops.

## Testing

- A test touching one op goes at the end of that op's file (`#[cfg(test)] mod tests`).
- Tests over several ops or the whole dialect go into `test_*.rs` files next to them
  (`test_dialect.rs`, shared helpers in `test_util.rs`), referenced from `mod.rs` with
  `#[cfg(test)] mod test_dialect;`.
- Round-trip every format: parse → print → parse must be stable, in custom and generic form.
