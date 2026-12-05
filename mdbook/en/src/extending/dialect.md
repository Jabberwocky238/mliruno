# Ops, dialect and registry

## Ops

Declare each op with `#[mlir::op]` (see [Declaring ops](../crates/mlirformat-op.md) for every
argument). A multiply-accumulate, as the XuanTie `th.mula` instruction does it (`rd += rs1 * rs2`):

```rust
use mlirformat::{mlir, Type, ValueId};

#[mlir::op(
    "xuantie.mula",
    format = "$acc `,` $lhs `,` $rhs attr-dict `:` type($result)",
    results(result),
    effects()           // no memory effect: pure
)]
pub struct Mula<'a> {
    #[slot(result)]
    pub acc: ValueId,
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    pub result: Type<'a>,
}
```

The struct is a declaration: `acc`, `lhs`, `rhs` are operands of type variable `result`, which is the
result's type too. The generated struct keeps only properties (`Mula` has none); the operands are read
from the `SSA` through `Mula::acc(&ssa, op)`, and an op is built with
`Mula::state(MulaParts { acc, lhs, rhs, result }, attrs, loc)`.

## Dialect

```rust
#[mlir::dialect(
    "xuantie",
    ops = [Mula<'a>, Muls<'a>, Addsl<'a>, Mveqz<'a>, Mvnez<'a>, Ext<'a>, Extu<'a>, Rev<'a>, Ff1<'a>],
    interfaces = []
)]
pub enum XuantieDialect<'a> {}
```

- Every op listed must be named `xuantie.*`, or it does not compile.
- Dialect-level rules go in `impl VerifyDialect for XuantieDialect<'_>`.

## Registry

Your program's registry: your dialects next to the upstream ones you want.

```rust
#[mlirformat::mlir::upstream]   // every upstream dialect whose dialect.* feature is on
#[mlir::registry]
pub enum Ops<'a> {
    Xuantie(XuantieDialect<'a>),
}
```

Or name exactly the dialects you need — smaller, faster to build, and it documents what you accept:

```rust
#[mlir::registry]
pub enum Ops<'a> {
    Builtin(mlirformat::builtin::BuiltinDialect<'a>),
    Func(mlirformat::func::FuncDialect<'a>),
    Arith(mlirformat::arith::ArithDialect<'a>),
    Cf(mlirformat::cf::CfDialect<'a>),
    Llvm(mlirformat::llvm::LlvmDialect<'a>),
    Xuantie(XuantieDialect<'a>),
}
```

## Use it

```rust
let (ssa, aliases) = mlirformat::parse::<Ops>(src)?;
mlirformat::verify(&ssa)?;
let text = mlirformat::print(&ssa, &aliases, false)?;
```

Ops of dialects not in `Ops` are reported unregistered. A test registry with fewer dialects is a good
way to prove which dialects a stage of your pipeline really leaves behind.

A complete, tested example of a dialect composed this way is MLIR's `test` dialect in mlirformat's
own tests: `crates/mlirformat/tests/test_dialect/` and `crates/mlirformat/tests/test_dialect.rs`.
