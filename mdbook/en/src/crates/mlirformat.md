# mlirformat: read, write, verify

mlirformat answers three questions about a piece of IR: does it **read** (parse), how is it
**written** (print), is it **valid** (verify). It also holds every upstream MLIR 23.1.5 dialect's ops
and the macros that declare ops, dialects and registries.

Passes, rewriting, folds, canonicalization and lowering are not here; they are in
[mlirpass](mlirpass.md).

## Entry points

```rust
pub fn parse<'a, O: Registry<'a>>(src: &'a str) -> R<(SSA<'a, O>, Vec<(String, String)>)>;
pub fn print<'a, O: Registry<'a>>(ssa: &SSA<'a, O>, aliases: &[(String, String)], generic: bool) -> Result<String, fmt::Error>;
pub fn verify<'a, O: Registry<'a>>(ssa: &SSA<'a, O>) -> Result<(), Invalid>;
```

All three are generic over the op set `O`. `parse` returns the IR and the aliases it read; `print`
takes them back (`generic = true` prints every op in the generic form).

## Reading

- The parser builds the `SSA` directly. The name scope table lives only in the parser; uses before
  definitions go through `SSA::forward` / `define`; regions read before their op are spliced onto it.
- A custom form is looked up by op name in `O` (also with the default dialect and `builtin` prefixes).
  A name not in `O` is ``unregistered op `x.y` ``, in the custom and the generic form alike.
- An op whose own `parse` rejects the text reports that error; the parser never falls back to keeping
  the text.
- Large blocks are cut at op boundaries and read in parallel, each piece in a `fork`ed `SSA`, then
  `absorb`ed in order.

## Writing

The printer reads `SSA` and generates value and block names (`%0`, `%arg0`, asm names, `^bb1`) by
`mlir-opt`'s rules, so output matches `mlir-opt` byte for byte. An op whose custom form cannot be
printed falls back to the generic form.

## Verifying

`verify` checks, per op, the ODS constraints and traits declared in `#[mlir::op]`, the op's own
`VerifyOp` where it has one, and each dialect's `VerifyDialect` rules. A verifier takes `&SSA` and an
`OpId` and reads operands through the generated accessors and types through `ssa.value_type`.

## Values

Attributes and types keep their source text, so round trips are exact. `values` interprets that text
for code that computes on the IR:

| What | Represented as | MLIR |
|---|---|---|
| Numbers | `ApInt`, `ApFloat` | `APInt`, `APFloat` |
| Constants | `Const` ⇄ `Attribute` | `IntegerAttr`, `FloatAttr`, `DenseElementsAttr` |
| memref layout | `StridedLayout` ⇄ `Attribute` | `StridedLayoutAttr` |
| Affine maps and sets | `AffineMap`, `IntegerSet`, `AffineExpr` | same names |
| Locations | `Loc`, `Loc::fuse` | `FusedLoc` |

## Layout

`src/` is `lib.rs`, `ir.rs` (verification), `op.rs` (op declaration: `Op`, specs, traits, shared
directives), `parse.rs`, `print.rs`, `values/`, `interfaces/` (one file per interface) and
`dialects/`. A dialect is a directory, one op per file: `dialects/<d>/<op>.rs` (the struct, its
interface impls, its unit cases), `_types.rs` / `_syntax.rs` for what the dialect's ops share, and
`mod.rs` for the dialect declaration.

## Features

| Feature | Default | What |
|---|---|---|
| `std` | yes | std and moremath's threads; off: `no_std` + `alloc` |
| `all-dialects` | yes | all `dialect.*` below |
| `dialect.<name>` | yes | one MLIR 23.1.5 dialect (46 of them); `builtin` is always in. A dialect that uses another turns it on |

A dialect whose feature is off is not in the upstream registry: its ops are unregistered.
