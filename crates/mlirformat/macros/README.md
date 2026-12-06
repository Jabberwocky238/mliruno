# mlirformat-macros

English | [中文](README.zh-CN.md)

The proc-macro sub-crate of `mlirformat`. Depend on `mlirformat` only and use these as `mlirformat::mlir::*`;
do not depend on this crate directly.

- `#[op("ns.name", format = "..", asmfmt = "..", mc = "..")]`: generates `IRParse`/`IRPrint`, `AsmParse`/`AsmPrint`
  and `MCParse`/`MCPrint` at compile time from the three format strings; an omitted string means not implemented.
- `#[dialect("ns")]`: a dialect (op table and `mlirformat::Dialect`).
- `#[derive(Cases)]`: the value table of an enum attribute.
- `affine_map!("..")` / `affine_set!("..")`: affine map / affine set constants parsed at compile time.
