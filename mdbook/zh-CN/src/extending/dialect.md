# op、方言与注册表

## op

每个 op 用 `#[mlir::op]` 声明（全部参数见[声明 op](../crates/mlirformat-op.md)）。一个乘加，和玄铁的 `th.mula` 指令
一样（`rd += rs1 * rs2`）：

```rust
use mlirformat::{mlir, Type, ValueId};

#[mlir::op(
    "xuantie.mula",
    format = "$acc `,` $lhs `,` $rhs attr-dict `:` type($result)",
    results(result),
    effects()           // 没有内存效应：纯的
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

结构体是一份声明：`acc`、`lhs`、`rhs` 是类型变量 `result` 的操作数，`result` 也是结果的类型。生成的结构体只留
property（`Mula` 没有）；操作数经 `Mula::acc(&ssa, op)` 从 `SSA` 读，建 op 用
`Mula::state(MulaParts { acc, lhs, rhs, result }, attrs, loc)`。

## 方言

```rust
#[mlir::dialect(
    "xuantie",
    ops = [Mula<'a>, Muls<'a>, Addsl<'a>, Mveqz<'a>, Mvnez<'a>, Ext<'a>, Extu<'a>, Rev<'a>, Ff1<'a>],
    interfaces = []
)]
pub enum XuantieDialect<'a> {}
```

- 列出的 op 必须都叫 `xuantie.*`，否则编译不过。
- 方言级规则写在 `impl VerifyDialect for XuantieDialect<'_>`。

## 注册表

程序的注册表：你的方言，加上你要的上游方言。

```rust
#[mlirformat::mlir::upstream]   // dialect.* feature 打开了的全部上游方言
#[mlir::registry]
pub enum Ops<'a> {
    Xuantie(XuantieDialect<'a>),
}
```

或者只列出需要的方言——更小、构建更快，也写清楚了你接受什么：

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

## 使用

```rust
let (ssa, aliases) = mlirformat::parse::<Ops>(src)?;
mlirformat::verify(&ssa)?;
let text = mlirformat::print(&ssa, &aliases, false)?;
```

不在 `Ops` 里的方言的 op 报“未注册”。用一个方言更少的测试注册表，可以证明管线某一阶段之后到底还剩哪些方言。

这样组合方言的一个完整、经过测试的例子，是 mlirformat 自己测试里的 MLIR `test` 方言：
`crates/mlirformat/tests/test_dialect/` 与 `crates/mlirformat/tests/test_dialect.rs`。
