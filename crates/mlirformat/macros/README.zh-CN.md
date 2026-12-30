# mlirformat-macros

[English](README.md) | 中文

`mlirformat` 的过程宏子 crate。请只依赖 `mlirformat`，经 `mlirformat::mlir::*` 使用，不要直接依赖本 crate。

- `#[op("ns.name", format = "..", asmfmt = "..", mcfmt = "..", traits(..), verify(..))]`：按三段格式字符串在编译期生成
  `IRParse`/`IRPrint`、`AsmParse`/`AsmPrint`、`MCParse`/`MCPrint`，不写就不实现；`traits(..)` 放静态约束，`verify(..)` 放要看上下文的约束。
- `#[ty("ns.name", format = "..")]`：方言类型。
- `#[attr("ns.name", format = "..", bits = "|")]`：方言属性；`bits` 表示枚举是可以组合的标志，引号里是分隔符。
- `#[dialect("ns")]`：方言（op 表与 `mlirformat::Dialect`）。
- `#[derive(Cases)]`：枚举属性的取值表。

## 宏参数

三个定义宏的参数是固定的一组，不增加也不删除：

| 宏 | 参数 |
| --- | --- |
| `#[mlir::op]` | `format`、`asmfmt`、`mcfmt`、`traits(..)`、`verify(..)` |
| `#[mlir::ty]` | `format` |
| `#[mlir::attr]` | `format`、`bits` |

它们表达不了的，在 op 旁边用普通 Rust 写：常量（结果名写 `NAMES`，region 里的默认方言写 `IRPrint::DEFAULT_DIALECT`）、
字段类型（`@name` 用 `SymbolName`），或手写 `IRParse` / `IRPrint`。
