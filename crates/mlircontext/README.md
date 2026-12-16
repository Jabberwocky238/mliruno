# mlircontext

English | [中文](README.zh-CN.md)

The context layer of mliruno; depends on `moremath` only.

- `Context`: a relative singleton passed explicitly to avoid rebuilding — never a global.
- `Operation`: the raw, untyped state of an op; `OperationState` builds one.
- Interning: types and strings live once per `Context` and are referred to by 4-byte handles (`Ty`, `Sym`); the table is lock-free
  and shared with every IR built from that context. Handles have no ordering on purpose.
- Base traits: `Op`, `TypeTrait`, `AttrTrait`; trait-name constants in `Traits`.
- Raw IR data: ids, `Str`, `Type`, `Attribute` (constants hold numbers, not literal text), locations and diagnostics.

Typed op structs implement `Op`: `from_op` reads one out of an `Operation`, `state` goes back. They derive `Default` and expose public fields.
