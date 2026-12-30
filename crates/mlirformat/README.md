# mlirformat

English | [中文](README.zh-CN.md)

The format layer of mliruno; depends on `mlircontext`.

- The IR itself (`ControlFlowGraph`, `StaticSingleAssignment`, `DominatorTree`, interned `Ty` / `Attr`) comes from `mlircontext`;
  `Dialects::parse` returns a `ControlFlowGraph`.
- Six read/write traits and three aggregates:
  - `IRParse` / `IRPrint` (aggregate `IR`): IR text;
  - `AsmParse` / `AsmPrint` (aggregate `Asm`): assembly;
  - `MCParse` / `MCPrint` (aggregate `MC`): machine code.
- Dialect registration: the `Dialect` trait and runtime `register_op::<T>()`; whole-block `parse_asm` / `print_asm` /
  `parse_mc` / `print_mc` look ops up by dense kind id, mnemonic table and machine-code decode buckets.
- Verification: constraints are declared in the op definition (`traits(..)` / `verify(..)`, ODS names and messages) and checked by
  `IRVerify`, on request only. See [Constraints](#constraints).
- Memory behaviour is declared there too (`Reads`, `Writes`, `Allocates`, ...); it is the single source for alias analysis.
- Every dialect lives here: `mlirformat::dialects::<dialect>::<Op>`, one folder per dialect, one file per op.
  Upstream dialects (builtin, func, arith, gpu, linalg, ...) use `#[mlir::op]`; aarch64, riscv and x86
  instructions are handwritten, one struct per instruction.

The x86, aarch64 and riscv dialects are behind the features `dialect-x86`, `dialect-aarch64` and `dialect-riscv`, all off by default.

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

## Constraints

Every rule belongs to exactly one of two folders, one file per category:

| Written in | Folder | Implements | Decides from |
|---|---|---|---|
| `traits(..)` | `src/traits/` | `TypeConstraint`, `AttrConstraint`, `Constraint`, `MemAccess` | the op's own fields and their types; it never gets the IR |
| `verify(..)` | `src/verifys/` | `ContextConstraint` | the surrounding IR: parent op, target blocks, regions, defining ops |

- `src/traits/`
  - types: `type_constraint` (the trait, `AnyTypeOf`), `integer`, `float`, `complex`, `like`, `shaped`, `vector`, `tensor`, `memref`, `llvm`, `transform`
  - attributes: `attr_constraint` (the trait, `ConfinedAttr`, `AnyAttrOf`), `attr_scalar`, `attr_array`, `attr_predicate`
  - whole op: `op_types` (`SameOperandsAndResultType`, ...), `type_match` (`AllTypesMatch`, `TypesMatchWith`), `index_count`, `slice`, `reshape`
  - memory behaviour: `mem_access` (`Reads`, `Writes`, `Allocates`, ...) — a declaration for alias analysis, not a check
- `src/verifys/`: `branch`, `parent` (`HasParent`, `ParentOneOf`), `regions` (`SingleBlock`, `NoRegionArguments`), `segments`, and the message type `verify_msg`.
  `AttrSizedOperandSegments` / `AttrSizedResultSegments` and `regions` are written in `traits(..)` as in ODS, but need the IR, so they live here.

All type constraints go in `traits(..)`. Rules used by a single dialect live in `traits/dialects/<dialect>.rs` and
`verifys/dialects/<dialect>.rs`; names follow ODS, prefixed with the dialect when two dialects share one (`TensorExpandShape`).
