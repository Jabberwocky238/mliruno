# mlircontext

English | [中文](README.zh-CN.md)

The context layer of mliruno; depends on `moremath` only.

- `Context`: a relative singleton passed explicitly to avoid rebuilding — never a global.
- `Operation`: the raw, untyped state of an op; `OperationState` builds one.
- Base traits: `Op`, `TypeTrait`, `AttrTrait`; trait-name constants in `Traits`.
- Raw IR data: ids, `Str`, `Type`, `Attribute`, constants, locations and diagnostics.

Typed op structs implement `TryFrom<&Operation>`, derive `Default` and expose public fields.
