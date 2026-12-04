# mlirformat

[中文](README.zh-CN.md)

MLIR text ⇄ IR ⇄ typed Rust ops, built to read and write large modules in parallel.

MLIR behavior follows **MLIR 23.1.5** (llvm-project `llvmorg-23.1.5`): the textual format, the
dialects and their assembly formats are checked against `mlir-opt` 23.1.5.

```sh
cargo add mlirformat        # the library (no_std + alloc with --no-default-features)
```

## Strictly typed: undeclared means error

mlirformat is a **strictly typed** parser. Every op it accepts is declared ahead of time as a Rust
struct (`#[mlir::op]`, or a hand-written `Print` / `Parse`) and registered in the `MlirOpt` through
its dialect (`opt.load(...)`, `MlirOpt::upstream()`). The declaration is the contract: the op's
name, its operands, results, regions, successors, properties and their types. Text that does not
match it is an error, never a guess.

- **Undeclared op → error.** An op whose name has no registered template fails with
  ``unregistered op `x.y` ``, in the custom form and in the generic form `"x.y"(...)` alike. There
  is no `allow-unregistered-dialect` mode and no opaque fallback that keeps unknown text around.
- **Mismatched types or shape → error.** If the text does not fit the declared op (a missing or
  extra operand, a wrong result count, a type that does not fit its type variable, a property of
  the wrong kind), the op's `parse` fails and the error points at the offending text.
- **The custom form must parse as declared.** When the op's own `parse` rejects the text, that is
  the error that is reported; the parser does not store the op as raw text instead.
- **To accept a new op, declare it.** Write a `#[mlir::op]` struct, put it in a `#[mlir::dialect]`, and `load` the dialect.

```rust
let opt = MlirOpt::upstream();
assert!(opt.parse(r#"%0 = "demo.max"(%a, %b) : (i32, i32) -> i32"#).is_err()); // demo is not loaded
```

## Architecture

mlirformat is built on five parts. Each one has a single job:

| part | job | where |
|---|---|---|
| **NameTable** | holds the heavy content: the strings | `src/names.rs`, `src/text.rs` |
| **Ir** | holds the structure as lightweight indices, `XxxId` | `src/ids.rs`, `src/ir.rs` |
| **`print` / `parse`** | the core of an **op**: each op knows its own syntax | `Print` / `Parse` in `src/common.rs` |
| **Printer / Parser** | the core of **serialization**: they walk a whole module | `src/printer.rs`, `src/parser.rs` |
| **`execute`** | native parallelism: an IR is built in segments, and segments run on an executor | `moremath::Executor` |

```text
 text ──► Parser ──(Parse::parse, per op)──► Module ──(Print::print, per op)──► Printer ──► text
                                               │
                 ┌─────────────────────────────┼──────────────────────────────┐
                 │ Operation   results / operands: ValueId                    │
                 │             successors: BlockId    regions: RegionId       │
                 │ Ir          RegionId → [BlockId]   BlockId → { args, ops } │
                 │ NameTable   ValueId → "%arg0" / "%3"   BlockId → "^bb1"    │
                 └────────────────────────────────────────────────────────────┘
              each segment is built apart and runs on moremath::Executor::execute
```

### NameTable: the strings

The text of a name is the heavy part of an IR. It is kept in exactly one place, the
`NameTable<'a, V, B>` (`V` = `ValueId`, `B` = `BlockId`). Neither an `Operation` nor the `Ir`
stores a name.

- **Reading** (name → id): it follows MLIR's scoping rules. Each region opens a scope (`push` /
  `pop`). A use may come before its definition within the region (across the blocks of a CFG),
  so a scope is `seal`ed once all its names are defined. Lookups (`value`, `block`) come after
  the seal. A redefinition, or an inner name that shadows a visible outer one, is an error. A
  pack `%x:2` defines two values, used as `%x#0` and `%x#1` (`packs` / `packs_of`).
- **Writing** (id → name): a value either has a number (`Head::Num`, spelled once for the whole
  table by `spell`) or keeps the string it was read with (`Head::Str`, stored by the segment of
  its id). `spelling` / `write` / `label_of` give the final text: `%3`, `%arg0#1`, `^bb2`.
- **Strings** are `Str<'a>`: one pointer plus a length whose top bit says whether the string is
  owned. By default a `Str` borrows the source text, so reading copies no names.

### Ir: the ids

`OpId`, `ValueId`, `BlockId` and `RegionId` are each a `NonZeroU64`: the high 32 bits are the
**segment** and the low 32 bits are the **index** within it (`Id::seg`, `Id::index`,
`XxxId::at(seg, index)`). An id is 8 bytes, `Copy`, and `Option<XxxId>` is still 8 bytes.

- An `Operation` holds only ids for its SSA structure: `results` / `operands` are `ValueId`,
  `successors` are `BlockId`, `regions` are `RegionId`. Its attributes, types and location are
  stored inline.
- An `Ir` holds what the ids point at. `IdVec<RegionId, Vec<BlockId>>` holds each region's
  blocks, and `IdVec<BlockId, BlockNode>` holds each block's arguments and ops. `names` is the
  `NameTable`, and `problems` lists name errors in the order MLIR would report them.
- `IdVec<K, T>` stores one row per segment. Segments built apart are merged with `take_seg` /
  `absorb`: whole rows move and no id changes.
- A `Module` is `{ items, ir }`: the top-level items, plus the one `Ir` their ops point into.
- The printer reads an IR through the `Source` trait (`names`, `blocks`, `args`, `len`, `ops`).
  `Ir` implements it, and an IR from another crate (mlirpass's body) can implement it too and
  reuse the same printer.

While parsing, a use is often read before the name's definition. It becomes a placeholder id
(the top bit of the index set: `value_ref` / `block_ref`), and `Ir::resolve` replaces it by scope
at the end. If no scope defines the name, the error goes into `problems` and the name still gets
a value of its own, so the text can be written back exactly as it was read.

`mlirformat::index::Index::new(&ir, &op)` is a separate, read-only numbering of one op and
everything inside it. Its ids are dense (`0..count`, kept apart from the `Ir`'s ids), for writers
that encode by position: bytecode value numbers, one SPIR-V id per value.

### `print` / `parse`: the core of an op

Every op is a Rust struct that implements `Print` and `Parse`. Together these two traits are the
whole syntax of the op:

```rust
pub trait Print { fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result; }
pub trait Parse: Sized { fn parse(p: &mut Parser<'_, '_>) -> R<Self>; }
pub trait Op: Print + Parse + Serialize + DeserializeOwned { const NAME: &str; const FORMAT: &str; … }
```

- `#[mlir::op(..., format = "...")]` generates both from the ODS assembly format.
- `#[mlir::op(..., custom)]` means `Print` / `Parse` are written by hand.
- An op without `format` has no custom form and is always printed in the generic form.

From the ODS format:

```rust
use mlirformat::{MlirOpt, Type, ValueId, mlir};

#[mlir::op("demo.max", format = "$lhs `,` $rhs attr-dict `:` type($result)", results(result))]
pub struct Max<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    pub result: Type<'a>,
}

#[mlir::dialect("demo", ops = [Max])]
pub struct DemoDialect;

let mut opt = MlirOpt::upstream();
opt.load(DemoDialect);
let module = opt.parse(r#"%0 = "demo.max"(%a, %b) : (i32, i32) -> i32"#)?;
assert_eq!(opt.print(&module, None, &[], &moremath::ThreadSingle)?, "%0 = demo.max %a, %b : i32\n");
```

By hand (`func.call_indirect`): the op deals only in ids. The `Parser` turns names into ids and
the `Printer` turns ids back into names:

```rust
impl Print for CallIndirect<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::NAME)?;
        p.write_char(' ')?;
        p.value(self.callee)?;                      // ValueId → "%f"
        p.write_char('(')?;
        p.values(&self.callee_operands, ", ")?;
        p.write_char(')')?;
        p.attr_dict("", &self.attrs, &[])?;
        write!(p, " : {}", self.callee_ty)?;
        p.loc(&self.loc)
    }
}

impl Parse for CallIndirect<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let callee = p.value()?;                    // "%f" → ValueId
        p.expect("(")?;
        let callee_operands = p.list(")", Parser::value)?;
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let ty = p.fn_ty()?;
        /* … build the struct … */
    }
}
```

`Op::template()` wraps an op's `parse` / `print` in a `Template`: function pointers that work on
the untyped `Operation`. `MlirOpt` stores one template per op name, so the serializer never needs
to know an op's Rust type. Typed and untyped ops convert with `Operation::to_op::<O>()` and
`Operation::of_op(&op)`. The ids pass through unchanged.

#### Field markers

The Rust type of a field gives its MLIR role. A `ValueId` field is an operand, `RegionId` is a
region, `BlockId` is a successor, `Type` is a type variable, and any other type is a property
(`bool` is a unit attribute). A `Vec` field is variadic. The MLIR name is the field name unless
`name = "..."` is given.

| marker | the field is |
|---|---|
| `#[slot(T)]` | an operand (`ValueId`), typed by the type variable `T` |
| `#[dtype]`, `#[dtype(i1)]`, `#[dtype(i1 = x)]`, `#[dtype(of = attr)]`, `#[dtype(eq = x)]`, `#[dtype(is = index)]`, `#[dtype(el = x)]`, `#[dtype(width = x)]` | a type variable (results are listed in `results(...)`), and how the custom form infers it when it is not written |
| `#[attr]`, `#[attr(int = "i32")]`, `#[attr(dialect = "arith.overflow", default = "<none>")]`, `dense = "i64"`, `symbol`, `bits = ...` | a property. A property with a `default` is an `Option`: parsing fills in the default and printing leaves it out |
| `#[region]`, `#[successor]` | a region (`RegionId`), a successor (`BlockId`) |

The macro adds `attrs` (discardable attributes) and `loc` fields. `#[derive(mlir::Cases)]` on
an integer enum gives `TryFrom<i64>` by case value.

### Printer / Parser: the core of serialization

`Parser<'a, 'd>` and `Printer<'p, 'd>` handle module-level work and give ops their primitives.
Op-level syntax belongs to each op's `parse` / `print`.

- **Parser** reads aliases (`#a = …`, `!t = …`), `{-# … #-}` metadata, the generic form
  `"x.y"(…) : (…) -> …`, regions, blocks, block arguments and locations, and builds the `Ir` as
  it reads. For a custom form it looks up the template by op name (also trying the default
  dialect and `builtin` as prefixes) and calls its `parse`. An op with no template is an error
  (``unregistered op `x.y` ``), and so is text that the template's `parse` rejects.
  Primitives for an op's `parse`: `value` / `successor` / `region` / `block_arg` (text → id),
  `ty`, `attr`, `fn_ty`, `list`, `opt_dict`, `eat`, `expect`, …
- **Printer** writes items, op results (with their packs, `%a, %b:2 = `) and the generic form.
  For each op it calls the template's `print`; if that fails, it rolls back and prints the
  generic form instead (`attempt`: print to a buffer first). It reads names and blocks from a
  `Source` (`with_source`; `module` uses the module's own `ir`). Primitives for an op's `print`:
  `value` / `values` / `successor` / `block_arg` / `region` (id → text), `ids()` (names inside
  `write!`), `op_name`, `attr_dict`, `nl`, `nested`, `loc`, …

Reading and writing take an executor (any `moremath::Executor`; `ThreadSingle` runs in order):

```rust
let (opt, x) = (MlirOpt::upstream(), moremath::ThreadSingle);
let module = opt.parse(src, &x)?;                          // text → Module { items, ir }
let module = opt.parse_file(src, "a.mlir", &x)?;           // and gives ops loc("a.mlir":line:col)
let op     = opt.parse_op(&aliases, "%0 = arith.addi %a, %b : i32", &x)?; // one op
let text   = opt.print(&module, None, &[], &x)?;           // Module → text
let text   = opt.print(&op, Some(&ir), &aliases, &x)?;     // one op, its ids named by `ir`
```

### `execute`: native parallelism

Parallelism is part of the data model, not a layer added on top. Each run of work gets its own
**segment**, so it creates ids without locks. Merging segments only moves rows and never
renumbers. Every parallel path goes through `moremath::Executor::execute` (`ThreadMulti` with
`std`; with a single-thread executor the same code runs serially).

- **Reading**: when a block holds at least `MlirOpt::PARALLEL_BYTES` of ops, `parse` cuts it
  at op starts into runs (about `threads × 4`). Each run takes a new segment from an `AtomicU32`
  (segment 0 belongs to the top-level parser) and gets its own `Parser` and `Ir`. An op bigger
  than a run splits again inside its own regions. When the runs return, `Ir::absorb` merges
  their segments in order, and `Ir::resolve` then resolves the names.
- **Naming**: `NameTable::spell` turns the numbers `0..max` into strings in parallel, on the
  same executor.
- **Writing**: `print` prints the ops of a module's body in runs, each into its own `String`,
  and joins them in order.

The output is byte for byte what a single-threaded executor gives.

```rust
let exec = moremath::ThreadMulti::default();
let module = opt.parse(src, &exec)?;
let text   = opt.print(&module, Some(&module.ir), &[], &exec)?;
```

## MlirOpt: the context

`MlirOpt` is the registry that `Parser` and `Printer` consult:

- `load(dialect)` / `unregister(ns)`: register or remove a dialect's op templates.
- `inject(template)` / `eject(name)`: replace or remove the syntax of a single op. This is how
  hand-written forms override generated ones, so the generated forms stay as they were written.
- `format(name)`: the parsed ODS format of an op, built once.
- `spec(name)` / `traits(name)` / `knows_dialect(ns)`: what the op struct registered for a name
  declares (its fields, inherent attributes, traits, effects and ODS constraints).
- `verify(&module)`: whether an IR is valid (ODS constraints, traits, the dialects' rules).
- `plugin(&dyn Plugin)`: a `Plugin` from an outside crate adds its dialects. Each higher crate's
  registry (mlirbytecode → mlirpass → mlirllvm → mlirtarget) holds this one.

## Dialects

`MlirOpt::upstream()` registers every dialect of MLIR 23.1.5: `affine`, `arith`, `async`,
`bufferization`, `builtin`, `cf`, `complex`, `emitc`, `func`, `gpu`, `index`, `linalg`, `llvm`,
`math`, `memref`, `pdl`, `scf`, `shape`, `tensor`, `tosa`, `ub`, `vector`, `x86`, `arm_neon`,
`arm_sve`, `arm_sme`, `nvgpu`, `nvvm`, `amdgpu`, `rocdl`, `xegpu`, `xevm`, `spirv`, `acc`, `irdl`,
`ml_program`, `mpi`, `omp`, `pdl_interp`, `ptr`, `quant`, `shard`, `smt`, `sparse_tensor`,
`transform`, `vcix`, `wasmssa`.

- **Hand-written**: `arith`, `builtin`, `cf`, `complex`, `func`, `index`, `math`, `ub`.
- **Declared from ODS** (`*.gen.rs`): all the others.
- **Hand-written overrides**, for syntax that ODS leaves to C++: `affine_ops`, `scf_hand`,
  `vector_hand`, `gpu_hand`, `llvm_hand`, `linalg_hand`, `bufferization_hand`.
- **Type readers**: `llvm_types`, `emitc_types`, `spirv_types`.

An op whose syntax the format engine cannot express stays in the generic form, which is still
valid MLIR. `tests/dialects.rs` checks every custom form against `mlir-opt` 23.1.5.

### Custom directives

Upstream leaves the syntax of an ODS `custom<X>(...)` directive to C++. `src/syntax.rs`
declares it instead, once per directive:

```rust
syntax! {
    /// `[%a, 7, 42]`
    DynamicIndexList($values, $integers) = "[" zip($integers, $values) "]";
}
```

## Value layer

Attributes and types keep their source text (`Attribute::Builtin { name, body }`, a dialect
type's `Extended`), so round trips are exact. `src/values/` interprets that text as values for
code that computes on the IR:

| what | as | MLIR |
|---|---|---|
| numbers | `ApInt`, `ApFloat` | `APInt`, `APFloat` |
| constants | `Const` ⇄ `Attribute` | `IntegerAttr`, `FloatAttr`, `DenseElementsAttr` |
| memref layouts | `StridedLayout` ⇄ `Attribute` | `StridedLayoutAttr` |
| affine maps and sets | `AffineMap`, `IntegerSet`, `AffineExpr` | same names |
| quantized types | `UniformQuantized` ⇄ `Type` | `quant::UniformQuantizedType` |
| locations | `Loc`, `Loc::fuse` | `FusedLoc` |

`IntoStatic::into_static` makes a value own all of its text, and `Reborrow::reborrow` returns a
view that borrows it again. Ids are `Copy` and stay the same either way.

## An op's declaration

Everything about an op is on its own `#[mlir::op(..)]`; nothing is looked up in a table by name:

| argument | what it declares |
|---|---|
| `format = ".."`, `custom`, `results(..)`, `segments = ".."` | its syntax |
| `traits(IsTerminator, SingleBlockImplicitTerminator = Yield, HasParent = [A, B], NVVMRequiresSM = [90])` | its traits (`OpTraits`; a parameter names an op struct, checked when it compiles) |
| `effects(read(operand = 0), alloc(result = 0, resource = ".."))`, `effects(custom)` | its memory effects |
| `ods("attr" = C::Int { .. }, ..)`, `kinds(operands = [K::Index], results = [K::Integer])` | the ODS constraints its verifier checks |
| `asm_name = ".."`, `asm_names = f`, `asm_arg_names = f` | the names its results and block arguments print with |

`#[mlir::op]` refuses a declaration its struct contradicts (`SameOperandsAndResultType` over
operands and results of different type variables). An op's inherent attributes are its `#[attr]`
fields.

## Layout

`src/` is `lib.rs`, `ir.rs` (the IR's data and its verification), `op.rs` (an op's declaration:
`Op`, its spec, traits, interfaces, `MlirOpt`, plugins, the shared directives), `parse.rs`,
`print.rs`, `values/` and `dialects/`. A dialect is a directory, one file per op:
`dialects/<d>/<op>.rs` (its struct, its parse and print, its unit cases), `_types.rs` / `_syntax.rs`
(what the dialect's ops share), `mod.rs` (the dialect's declaration and its own cases).

## Unit cases

An op's file and a dialect's `mod.rs` end with `mlir_cases! { .. }`: `accept` (input, the default
form and the generic form expected), `reject_parse` and `reject_verify` cases, each a `#[test]`.
Their expectations are `mlir-opt` 23.1.5's output, never this crate's
(`scripts/accept/op_cases.py`, `synth_cases.py`, `make_cases.py` write them;
`scripts/accept/unit_ref.py` checks them against `mlir-opt`).

## Features

| feature | default | what it is |
|---|---|---|
| `std` | yes | the standard library and moremath's threads. Without it the library is `no_std` + `alloc` |
| `all-dialects` | yes | every `dialect.*` below |
| `dialect.<name>` | yes | one MLIR 23.1.5 dialect's ops (46 of them: `dialect.acc` … `dialect.xevm`); `builtin` is always in. A dialect whose ops use another's turns it on: `linalg`, `memref`, `vector` → `affine`; `math` → `arith`; `transform` → `emitc`, `ml_program`, `pdl_interp`, `async` |

A dialect left out is not registered: its ops are `unregistered op` errors, as any op no dialect
declares.

## License

MIT
