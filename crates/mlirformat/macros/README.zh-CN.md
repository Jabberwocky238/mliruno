# mlirformat-macros

[English](README.md) | 中文

`mlirformat` 的过程宏子 crate。请只依赖 `mlirformat`，经 `mlirformat::mlir::*` 使用，不要直接依赖本 crate。

- `#[op("ns.name", format = "..", asmfmt = "..", mc = "..")]`：按三段格式字符串在编译期生成
  `IRParse`/`IRPrint`、`AsmParse`/`AsmPrint`、`MCParse`/`MCPrint`，不写就不实现。
- `#[dialect("ns")]`：方言（op 表与 `mlirformat::Dialect`）。
- `#[derive(Cases)]`：枚举属性的取值表。
- `affine_map!("..")` / `affine_set!("..")`：编译期解析的 affine map / affine set 常量。
