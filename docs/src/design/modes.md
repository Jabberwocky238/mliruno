# Three Modes and the Op Macro

Because IR is assembly, an op can be read and written in three modes:

| mode | meaning | parse | print | aggregate |
| --- | --- | --- | --- | --- |
| IR | IR text (MLIR-style) | `IRParse` | `IRPrint` | `IR` |
| Asm | assembly | `AsmParse` | `AsmPrint` | `Asm` |
| MC | machine code / bytecode | `MCParse` | `MCPrint` | `MC` |

Each aggregate trait is blanket-implemented for any type that has both halves. A type usually
implements several modes, so method names carry the mode prefix (`ir_parse`, `asm_print`,
`mc_print` …). All of them take the `Context`.

```rust
pub trait IRParse<'a> {
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError>
    where Self: Sized;
}
pub trait IRPrint {
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String;
}

pub trait AsmPrint {
    fn asm_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &AsmPrinter) -> Result<String, PrintError>;
}
pub trait MCPrint {
    fn mc_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError>;
}
```

The six format traits deliberately take **no executor**, so the printing traits can be used as
`dyn`. Parallelism lives one level up: the whole-IR entry points (`Dialects::parse`,
`Dialects::print`; whole-module output in `mlirtarget`) take an executor, split ops into batches, and call the per-op
implementation for each.

## IR text

- An op reads and writes its **custom form**, i.e. everything after the op name.
- `Cursor` tracks the text position, the name scope (`%x` → `ValueId`, with placeholders for forward
  references) and the region frames of the op being read. `SsaCfg` stores no names.
- `Printer` assigns value and block names (like MLIR's `SSANameState`) and prints regions.
- The custom vs. generic distinction is blurred: the generic form is simply "the format when no
  `format` is given". A `generic` switch on `print` remains, to match `--mlir-print-op-generic`.
- Parsing **must** end in a concrete struct: custom forms go through the struct's `IRParse` and back
  through `Op::state`; generic forms are read as `Operation` and must convert via `Op::from_op`.

## Assembly and machine code

- Printing emits one instruction (assembly without newline). Unallocated registers, width mismatches,
  out-of-range immediates are `PrintError`s.
- Parsing reads one instruction. If the text or bytes are not this op's form, it returns an error and
  the caller rewinds and tries another candidate.
- `AsmCursor` / `McCursor` also track **register unit → current value**. Reading a register yields
  its current value (or a new block argument, if live-in); after the op is built, `commit` makes its
  results the new current values of the registers it writes.
- Lookup is never linear:
  - `AsmParse::MNEMONICS` declares mnemonics (including aliases); each dialect has a
    mnemonic → candidates hash table.
  - `MCParse::MATCH` declares `(mask, fixed bits)`; each dialect builds a decode table bucketed by up
    to 8 discriminating fixed bits, with narrower masks first inside a bucket.
- Region-level entry points: `Dialects::{parse_asm, print_asm, parse_mc, print_mc}`.

## The op macro `#[mlir::op]`

The op macro is the heart of the library. It parses format strings **at compile time** and generates
the read/write code directly. Three parts; **if you don't write it, it isn't implemented**:

| argument | defines | generates |
| --- | --- | --- |
| `format = "..."` | IR text (MLIR declarative assembly format) | `IRParse` / `IRPrint` |
| `asmfmt = "..."` | assembly | `AsmParse` / `AsmPrint` |
| `mcfmt = "..."` | machine-code bit layout | `MCParse` / `MCPrint` |

It also generates `Op::NAME` / `DIALECT` / `TRAITS` / `state()` and `from_op` (grouping
the flat operand/result lists by field, reading `operandSegmentSizes` when needed), the checks for the constraints in
`traits(..)` (`IRVerify`), and the table of memory accesses declared there.

Optional printing hooks (custom printing, result names, block-argument names) are associated constants of `IRPrint`; an op
that has one sets it to `Some(Self::..)` in its own impl.

```rust
#[mlir::op(
    "arith.addi",
    format = "$lhs `,` $rhs (`overflow` `` $overflowFlags^)? attr-dict `:` type($result)",
    traits(AlwaysSpeculatableImplTrait, IsCommutative, NoMemoryEffect, SameOperandsAndResultType)
)]
pub struct AddI {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[name = "overflowFlags"]
    #[attr(default = "none")]
    pub overflow_flags: IntegerOverflowFlags,
    pub result: Ty,
}
```

Field kinds are inferred from field types and marked with attributes where needed:

| field | meaning |
| --- | --- |
| `ValueId`, `Option<ValueId>`, `Vec<ValueId>` | operand / optional operand / variadic operand |
| `Ty`, `Option<Ty>`, `Vec<Ty>`, or a register type with `#[dtype]` | result (its type) |
| `#[attr(..)]` | attribute or property |
| `#[region]`, `#[successor]` / `BlockId` | region, successor |
| `#[dtype(reg = Gpr)]` on an operand | the operand's value type must be register class `Gpr` |
| `#[name = ".."]` | the field's name in the text when it differs from the Rust name |

Format language extras, used instead of `custom<...>`: optional groups anchored on optional results,
the whitespace literal `` ` ` ``, fixed types `#[dtype(is = ..)]`, the built-in `async($token, $deps)`
(the gpu async prefix) and `index_list($dynamic, $static)` (MLIR's `DynamicIndexList`).

The parameters of the three definition macros are a fixed set. None is added and none is removed:

| macro | parameters |
| --- | --- |
| `#[mlir::op]` | `format`, `asmfmt`, `mcfmt`, `traits(..)`, `verify(..)` |
| `#[mlir::ty]` | `format` |
| `#[mlir::attr]` | `format`, `bits` |

Anything they cannot express is written next to the op as ordinary Rust: a constant (`NAMES` for result names,
`IRPrint::DEFAULT_DIALECT` for the default dialect inside regions), a field type (`SymbolName` for `@name`), or a handwritten
`IRParse` / `IRPrint`.

For the `asmfmt` / `mcfmt` languages see [Machine Ops](../extending/machine-ops.md).

## Organisation of dialects

- All dialects, including target dialects, live in `mlirformat`.
- One dialect per folder, one op per file. Upstream-style dialects use the macro; each op invocation
  is written out by hand (no `macro_rules!` wrapping the attribute macro). The x86 instructions are no exception.
- Exported path: `mlirformat::dialects::<dialect>::<Op>`, e.g. `mlirformat::dialects::aarch64::AddImm`.
