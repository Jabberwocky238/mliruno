# mliruno-macros

The proc macros of mliruno, all in one crate. Each macro is a file of its own; `lib.rs` holds only
their entries. The code a macro writes names the crate it is for, so a crate using one depends on
both (`mliruno-macros` and that crate), each by its exact version.

| macro | for | what |
| --- | --- | --- |
| `#[dialect("ns", ops = [A, B<'a>, ..])]` | mlircontext | on an empty enum, the one place a dialect is declared: its enum (`<Name>Dialect`, each op boxed), `Dialect`, `DialectSet`, `Contains<T>` and `Leaf`; an op not named `ns.<..>` does not compile |
| `#[derive(DialectSet)]` | mlircontext | on an enum of dialects (`Cf(CfDialect)`, ..): `DialectSet`, `Embed<D>` for each dialect, `Contains<T>` for each of their ops |

```rust
use mlircontext::{Group, Op, OpSpec};
use mliruno_macros::{dialect, DialectSet};

#[derive(Debug, Clone, PartialEq)]
pub struct Const { pub value: i64 }

impl Op for Const {
    const SPEC: &'static OpSpec = &OpSpec { results: &[Group::one("result")], ..OpSpec::new("toy.const") };
}

#[dialect("toy", ops = [Const])]
pub enum ToyDialect {}

#[derive(Debug, Clone, PartialEq, DialectSet)]
pub enum Ops {
    Toy(ToyDialect),
}
```

The other crates' macros (moremath-macros, mlirformat-macros, mlirpass-macros) come here as each
crate moves; until then they stay where they are.

## License

MIT
