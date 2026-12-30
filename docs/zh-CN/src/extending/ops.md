# op 与方言

## 定义方言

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
    /// 注册了全部 op 的方言；`default()` 是空表。
    pub fn all() -> Self {
        let mut d = Self::default();
        d.register_op::<MulAcc>();
        d.register_op::<SatAdd>();
        d
    }
}
```

`#[mlir::dialect]` 生成 `Dialect` 实现（命名空间、op 表、`Default`）。选项：

- `aliases(..)`——哪些属性打印成别名（`#foo = ...`），同 MLIR 的 `OpAsmDialectInterface::getAlias`。

## 定义 op

一个 op 一个文件。结构体字段 `pub`、不带生命周期，`Default` 由宏派生。

```rust
// src/dialect/sat_add.rs
use mliruno::context::{Ty, ValueId};
use mliruno::format::mlir;

/// 饱和加：`%r = mydsp.sat_add %a, %b : i16`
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

得到的东西：来自 `format` 的 `IRParse` / `IRPrint`，`Op`（`NAME = "sat_add"`、`DIALECT = "mydsp"`、`TRAITS`、`state()`、`from_op`）
和 `Default`。没写 `asmfmt`/`mcfmt` → 不实现汇编和机器码 trait。

### 宏参数

三个定义宏的参数是固定的一组，不增加也不删除：

| 宏 | 参数 |
| --- | --- |
| `#[mlir::op]` | `format`、`asmfmt`、`mcfmt`、`traits(..)`、`verify(..)` |
| `#[mlir::ty]` | `format` |
| `#[mlir::attr]` | `format`、`bits` |

它们表达不了的，在 op 旁边用普通 Rust 写：常量（结果名写 `NAMES`，region 里的默认方言写 `IRPrint::DEFAULT_DIALECT`）、
字段类型（`@name` 用 `SymbolName`），或手写 `IRParse` / `IRPrint`。

### 字段角色

| 字段 | 角色 |
| --- | --- |
| `ValueId` / `Option<ValueId>` / `Vec<ValueId>` | operand：单个 / 可选 / 变长 |
| `Ty` / `Option<Ty>` / `Vec<Ty>` | 结果：单个 / 可选 / 变长（它的类型） |
| `#[dtype] rd: Gpr`（寄存器类型） | 类型是寄存器的结果 |
| `#[dtype(reg = Gpr)] rs: ValueId` | 值类型必须是寄存器类 `Gpr` 的 operand |
| `#[dtype(reg = Frm, when = rm)] frm: Option<ValueId>` | 只在 `rm` 要求时出现的 operand（隐式 operand） |
| `#[dtype(is = ..)]` | 类型固定的结果（不打印） |
| `#[attr(..)] x: Option<Attr>` 或类型化的值 | 属性 / property；`default = "..", int = "..", dense = ".."` |
| `SymbolName` | 符号名属性，写成 `@name` |
| `RegionId` 或 `#[region]` | region |
| `BlockId` / `Vec<BlockId>` 或 `#[successor]` | successor |
| `#[name = "overflowFlags"]` | 文本里的写法与字段名不同时 |

### 格式语言

`format` 字符串是 MLIR 的声明式 assembly format：`$field`、反引号字面量、`type($x)`、`attr-dict`、`attr-dict-with-keyword`、
`functional-type(..)`、`$region`、`$succ`、可选组 `( ... $anchor^ )?`。mliruno 为替代 `custom<..>` 增加了：

- 可选组可以以可选结果为锚点；
- `` ` ` `` 是空白字面量；
- `async($token, $deps)`——gpu 风格的异步前缀；
- `index_list($dynamic, $static)`——混排的 `[%a, 4, %b]` 列表（静态数组里 `i64::MIN` 表示动态位置）。

确实表达不了的 op，就为它手写 `IRParse` / `IRPrint`，共用片段放方言辅助函数。刻意不提供通用的 custom 指令回调。

### 约束

约束的名字和报错文字同 MLIR 的 ODS。只凭 op 结构体和操作数的类型就能判断的写在 `traits(..)` 里：

- 类型：`I32(x)`、`AnyMemRef(m)`、`AnyTypeOf<(I32, F32)>(x)`、`VectorOfLengthAndType<3, I32>(v)`；
- 属性：`I32Attr(m)`、`ConfinedAttr<I64Attr, (IntMinValue<0>, IntMaxValue<15>)>(x)`；
- 多个字段：`AllTypesMatch(a, b)`、`SameOperandsAndResultType`。

要看上下文（父 op、region、操作数由谁定义）的写在 `verify(..)` 里，如 `verify(HasParent(FuncOp))`。

其余的写一个标记结构体：`traits(..)` 用的实现 `mlirformat::Constraint`，拿到的是操作数的类型；`verify(..)` 用的实现
`mlirformat::ContextConstraint`，另有 `ctx`、`ssa`、`op`。检查只在要求时才跑：代码里调 `dialects.verify(&ctx, &ssa, op)`，
`uno-opt` 用 `--verify`。

### 枚举属性

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[cases(dialect = "mydsp.round")]
pub enum Round { Nearest, Zero, Up, Down }   // 第一个是缺省值
```

`#[derive(mlir::Cases)]` 让枚举可以作为属性字段；`#[cases(int = ..)]` 改为按整数存放。

## 在代码里建 op、改 op

一律经结构体：

```rust
use mliruno::format::At;

let i16 = ssa.value(a).ty();                         // 已有值的类型
let result = ssa.interners().legacy_ty(i16);         // 它的句柄（所有 op 都改用 Ty 之后，这个名字会去掉）
let add = SatAdd { lhs: a, rhs: b, result, ..Default::default() };
let id = dialects.create_op(&mut ssa, &add, At::Before(user));   // 规则里用 rw.create(&add, before)

if let Some(mut s) = ssa.op(id).get::<SatAdd>() {
    s.rhs = c;
    ssa.op_mut(id).update(&s)?;                      // 原地
}
ssa.op_mut(id).rewrite(&MulAcc { .. }, dialects.kind_of("mydsp.mulacc"))?;  // 换成 A → B
```

> 在 pass 里优先用 `Rewriter`（见[行为与改写规则](behaviors.md)）；它会记下改动，让驱动重新查看受影响的 op。

## 注册与使用

```rust
let mut dialects = Dialects::new();
dialects.add(dialect!(Builtin));
dialects.add(dialect!(Func));
dialects.add(MyDspDialect::all());
let mut ctx = Context::new();
dialects.declare_traits(&mut ctx);
```

基于这个 `Dialects` 的 `uno-opt` 式工具就能解析和打印 `mydsp.*`，`ctx.has_trait` 也能回答你的 op 的问题。

## 测试

- 只涉及一个 op 的测试写在该 op 文件末尾（`#[cfg(test)] mod tests`）。
- 涉及多个 op 或整个方言的测试放同目录的 `test_*.rs`（`test_dialect.rs`，共用工具放 `test_util.rs`），在 `mod.rs` 里用
  `#[cfg(test)] mod test_dialect;` 引用。
- 每种格式都要往返：解析 → 打印 → 解析必须稳定，custom 和通用格式都要测。
