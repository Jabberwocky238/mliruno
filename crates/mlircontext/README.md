# mlircontext

English | [中文](README.zh-CN.md)

The context layer of mliruno; depends on no other mliruno crate.

- `Context`: a relative singleton passed explicitly to avoid rebuilding — never a global.
- `Operation`: the raw, untyped state of an op, also used to build one (`with_*`).
- `ControlFlowGraph`: the source of the IR: ops, blocks, regions, the edges between blocks, types.
- `StaticSingleAssignment`: definitions and uses of values, on top of the graph it borrows. The table is built on the first query, cached in the graph, and kept up to date by edits made through it.
- `DominatorTree`: the dominator tree of a region, kept in the graph it borrows and rebuilt when control flow changes.
- Interning: types, attributes and strings live once per `Context` and are referred to by 4-byte handles (`Ty`, `Attr`, `Sym`);
  the tables are lock-free and shared with every IR built from that context. Handles have no ordering on purpose.
- Base traits: `Op`, `TypeTrait`, `AttrTrait`; trait-name constants in `Traits`.
- Raw IR data: ids, `TypeData`, `AttrData`. Nested types, attributes and names are handles, constants hold numbers, not literal text.

Parsing, printing, constant arithmetic and affine maths do not belong here.

Typed op structs implement `Op`; typed dialect types and attributes implement `TypeTrait` / `AttrTrait` the same way: `from_op` reads one out of an `Operation`, `state` goes back. They derive `Default` and expose public fields.
