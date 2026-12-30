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

- `aliases(..)` — which attribute kinds get printed as aliases (`#foo = ...`), like MLIR's
  `OpAsmDialectInterface::getAlias`.

## Define an op

One op per file. The struct has `pub` fields, no lifetime, and derives `Default` through the macro.

```rust
// src/dialect/sat_add.rs
use mliruno::context::{Ty, ValueId};
use mliruno::format::mlir;

/// Saturating add: `%r = mydsp.sat_add %a, %b : i16`
#[mlir::op(
    "mydsp.sat_add",
    format = "$lhs `,` $rhs attr-dict `:` type($result)",
    traits(IsCommutative, NoMemoryEffect, SameOperandsAndResultType, AnySignlessInteger(lhs))
)]
pub struct SatAdd {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Ty,
}
```

What you get: `IRParse` / `IRPrint` from `format`, `Op` (`NAME = "sat_add"`, `DIALECT = "mydsp"`,
`TRAITS`, `state()`, `from_op`) and `Default`. No `asmfmt`/`mcfmt` → no assembly or
machine-code traits.

### Macro parameters

The parameters of the three definition macros are a fixed set. None is added and none is removed:

| macro | parameters |
| --- | --- |
| `#[mlir::op]` | `format`, `asmfmt`, `mcfmt`, `traits(..)`, `verify(..)` |
| `#[mlir::ty]` | `format` |
| `#[mlir::attr]` | `format`, `bits` |

Anything they cannot express is written next to the op as ordinary Rust: a constant (`NAMES` for result names,
`IRPrint::DEFAULT_DIALECT` for the default dialect inside regions), a field type (`SymbolName` for `@name`), or a handwritten
`IRParse` / `IRPrint`.

### Field kinds

| field | role |
| --- | --- |
| `ValueId` / `Option<ValueId>` / `Vec<ValueId>` | operand: single / optional / variadic |
| `Ty` / `Option<Ty>` / `Vec<Ty>` | result: single / optional / variadic (its type) |
| `#[dtype] rd: Gpr` (register type) | result whose type is a register |
| `#[dtype(reg = Gpr)] rs: ValueId` | operand whose value type must be the register class `Gpr` |
| `#[dtype(reg = Frm, when = rm)] frm: Option<ValueId>` | operand present only when `rm` says so (implicit operand) |
| `#[dtype(is = ..)]` | result with a fixed type (not printed) |
| `#[attr(..)] x: Option<Attr>` or a typed value | attribute / property; `default = "..", int = "..", dense = ".."` |
| `SymbolName` | symbol name attribute, spelled `@name` |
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

### Constraints

Names and messages are those of MLIR's ODS. What the op struct and the types of its operands decide goes into `traits(..)`:

- types: `I32(x)`, `AnyMemRef(m)`, `AnyTypeOf<(I32, F32)>(x)`, `VectorOfLengthAndType<3, I32>(v)`;
- attributes: `I32Attr(m)`, `ConfinedAttr<I64Attr, (IntMinValue<0>, IntMaxValue<15>)>(x)`;
- several fields: `AllTypesMatch(a, b)`, `SameOperandsAndResultType`.

What needs the context (the parent op, a region, the op defining an operand) goes into `verify(..)`: `verify(HasParent(FuncOp))`.

Anything else is a marker struct: `mlirformat::Constraint` for `traits(..)`, which gets the types of the operands, or
`mlirformat::ContextConstraint` for `verify(..)`, which also gets `ctx`, `ssa` and `op`. The checks run only when asked for:
`dialects.verify(&ctx, &ssa, op)` in code, `--verify` in `uno-opt`.

### Enum attributes

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[cases(dialect = "mydsp.round")]
pub enum Round { Nearest, Zero, Up, Down }   // the first one is the default
```

`#[derive(mlir::Cases)]` makes an enum usable as an attribute field; `#[cases(int = ..)]` stores it as an
integer instead.

## Build and edit ops in code

Always through the struct:

```rust
use mliruno::format::At;

let i16 = ssa.value(a).ty();                         // the type of an existing value
let result = ssa.interners().legacy_ty(i16);         // its handle (this name goes away once all ops use `Ty`)
let add = SatAdd { lhs: a, rhs: b, result, ..Default::default() };
let id = dialects.create_op(&mut ssa, &add, At::Before(user));   // or rw.create(&add, before) in a rule

if let Some(mut s) = ssa.op(id).get::<SatAdd>() {
    s.rhs = c;
    ssa.op_mut(id).update(&s)?;                      // in place
}
ssa.op_mut(id).rewrite(&MulAcc { .. }, dialects.kind_of("mydsp.mulacc"))?;  // replace A → B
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
