# 快速开始

## 构建

仓库是一个 Cargo workspace，根包 `mliruno` 把各 crate 收在一个名字下：

| 路径 | 内容 |
|---|---|
| `mliruno::format` | mlirformat：文本格式、IR、方言 |
| `mliruno::pass` | mlirpass：pass、模式改写、方言转换 |
| `mliruno::llvm` | mlirllvm：LLVM IR、优化、机器码 |

命令行程序需要 `cli` feature：

```sh
cargo build --release --features cli
./target/release/mliruno opt --help
```

各 crate 也可以单独使用，例如只要读写文本：

```sh
cargo add mlirformat
```

> crate 之间的依赖写的是发布到 crates.io 的精确版本（见[版本与发布](dev/versioning.md)），所以单独构建某个
> crate 时用的是它依赖的已发布版本，而不是仓库里的源码。

## 作为库：读、校验、写

先定义程序认识的 op 集合（注册表），再在它上面读写：

```rust
use mlirformat::arith::ArithDialect;
use mlirformat::builtin::BuiltinDialect;
use mlirformat::cf::CfDialect;
use mlirformat::func::FuncDialect;
use mlirformat::{mlir, parse, print, verify};

/// 只认识 builtin、func、arith、cf 四个方言
#[mlir::registry]
enum Core<'a> {
    Builtin(BuiltinDialect<'a>),
    Func(FuncDialect<'a>),
    Arith(ArithDialect<'a>),
    Cf(CfDialect<'a>),
}

let src = "func.func @f(%a: i32, %b: i32) -> i32 {
  %s = arith.addi %a, %b : i32
  return %s : i32
}";
let (ssa, aliases) = parse::<Core>(src)?;      // 文本 → SSA<Core>
verify(&ssa)?;                                   // 是否合法
let text = print(&ssa, &aliases, false)?;        // SSA → 文本（true 为通用形式）
```

读到 `Core` 里没有的方言（例如 `scf.for`）会报“未注册”。要认识全部上游方言，用便利宏
`#[mlirformat::mlir::upstream]` 写出所有已打开 feature 的上游方言变体，见
[方言与注册表](crates/mlirformat-dialect.md)。

## 下一步

- 想直接当 `mlir-opt` 用：看[命令行](cli.md)。
- 想理解 IR 的样子：看 [mlircontext](crates/mlircontext.md)。
- 想加自己的 op：看[从外部扩展 mliruno](extending/overview.md)。
