# mlirformat-macros

English | [中文](README.zh-CN.md)

The proc-macro sub-crate of `mlirformat`. Depend on `mlirformat` only and use these as `mlirformat::mlir::*`;
do not depend on this crate directly.

- `#[op("ns.name", format = "..", asmfmt = "..", mcfmt = "..", traits(..), verify(..))]`: generates `IRParse`/`IRPrint`,
  `AsmParse`/`AsmPrint` and `MCParse`/`MCPrint` at compile time from the three format strings; an omitted string means not
  implemented. `traits(..)` holds static constraints, `verify(..)` those that need context.
- `#[ty("ns.name", format = "..")]`: a dialect type.
- `#[attr("ns.name", format = "..", bits = "|")]`: a dialect attribute; `bits` marks an enum of combinable flags and gives the separator.
- `#[dialect("ns")]`: a dialect (op table and `mlirformat::Dialect`).
- `#[derive(Cases)]`: the value table of an enum attribute.

## Macro parameters

The parameters of the three definition macros are a fixed set. None is added and none is removed:

| macro | parameters |
| --- | --- |
| `#[mlir::op]` | `format`, `asmfmt`, `mcfmt`, `traits(..)`, `verify(..)` |
| `#[mlir::ty]` | `format` |
| `#[mlir::attr]` | `format`, `bits` |

Anything they cannot express is written next to the op as ordinary Rust: a constant (`NAMES` for result names,
`IRPrint::DEFAULT_DIALECT` for the default dialect inside regions), a field type (`SymbolName` for `@name`), or a handwritten
`IRParse` / `IRPrint`.
