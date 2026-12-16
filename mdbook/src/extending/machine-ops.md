# Machine Ops: asmfmt and mcfmt

A target instruction is an ordinary op that additionally implements the assembly and machine-code
traits. The op macro generates them from two more strings:

| argument | generates |
| --- | --- |
| `asmfmt = "..."` | `AsmParse` / `AsmPrint` (and `AsmParse::MNEMONICS`) |
| `mcfmt = "..."` | `MCParse` / `MCPrint` (and `MCParse::MATCH`) |

The macro only handles ops where **one assembly spelling corresponds to one encoding**. Everything
else is written by hand against the same traits — you can hand-write just one of the two.

## Register classes

Registers are value types. A register class is a Rust type implementing `mlirformat::Reg`:

```rust
pub trait Reg: Sized + Copy + Default {
    fn from_type(t: &Type<'_>) -> Result<Self, ()>;   // !myisa.r<5> → R(5); !myisa.r → virtual
    fn to_type(self) -> Type<'static>;
    fn asm_name(&self) -> Option<String>;               // "r5"; None if virtual
    fn from_asm(s: &str) -> Option<Self>;
    fn num(&self) -> Option<u32>;                       // encoding number
    fn with_num(self, n: u32) -> Option<Self>;
    fn unit(&self) -> u32;                              // register unit, for tracking across ops/blocks
    fn def_unit(&self) -> Option<u32>;                  // unit written when used as a result (None: zero reg)
}
```

- "Same number, different meaning" is expressed with different types (aarch64 `GprSp` where 31 is
  `sp`, `Gpr` where 31 is `xzr`).
- Sub-registers share a unit; the **op** decides the read width.

## Fields

```rust
#[dtype(reg = Gpr)] pub rs1: ValueId,                 // register operand: value type must be Gpr
#[dtype]            pub rd:  Gpr,                     // register result
                    pub imm: UImm<12>,                // immediate: any type with AsmValue + McBits
                    pub dest: BlockId,                // successor → label / fixup
#[dtype(reg = Frm, when = rm)] pub frm: Option<ValueId>,  // implicit operand, present when rm is dynamic
```

Register fields that appear in neither format (e.g. flags) still take part in register tracking:
operands through `read_reg`, results through `def_reg`.

## `asmfmt`

Same elements as `format`, without decorations:

| element | meaning |
| --- | --- |
| `` `add` `` `` `,` `` `` `#` `` `` `[` `` | literals; the first is the mnemonic (→ `MNEMONICS`) |
| `$f` | read/write via the field type: registers via `Reg`, immediates/symbols via `AsmValue`, successors as labels |
| `( .. $f^)?` | optional group anchored on a bool / `Option` / list field |

## `mcfmt`

A sequence of bit fields from high to low; the total width is the instruction width (32 or 16, stored
little-endian).

| element | meaning |
| --- | --- |
| `0` `1` `100010` | fixed bits; also produce the decode `MATCH` |
| `f:n` | field `f` takes n bits (registers: their number) |
| `f[h:l]` / `f[i]` | slice of a field; slices must cover a contiguous `[l, h]`; uncovered low bits must be 0; signed types sign-extend |
| `{a.x, b.x}:1` | one bit bound to several values (aarch64 `sf`): must agree when encoding, all set when decoding |
| `@fixup(K)` | last: when the field is a block/symbol, the bits are 0 and fixup `K` is recorded |

A field that does not fit (out of range, non-zero low bits, virtual register) is a `PrintError`.
With two successors and only the first in `mcfmt`, the second is the fall-through.

## Examples

```rust
#[mlir::op("aarch64.b",
    format = "$dest (`(` $dest_args^ `:` type($dest_args) `)`)? attr-dict",
    asmfmt = "`b` $dest",
    mcfmt  = "000101 dest[27:2] @fixup(BRANCH26)",
    traits(IsTerminator))]
pub struct B { pub dest: BlockId, pub dest_args: Vec<ValueId> }

#[mlir::op("riscv.fmsub_s",
    format = "$rs1 `,` $rs2 `,` $rs3 (`[` `rm` `=` $rm^ `]`)? (`implicit` `(` $frm^ `)`)? attr-dict `:` type($rs1) `,` type($rs2) `,` type($rs3) (`,` type($frm)^)? `->` type($rd)",
    asmfmt = "`fmsub.s` $rd `,` $rs1 `,` $rs2 `,` $rs3 (`,` $rm^)?",
    mcfmt  = "rs3:5 00 rs2:5 rs1:5 rm:3 rd:5 1000111")]
pub struct FmsubS {
    #[dtype(reg = Fpr)] pub rs1: ValueId,
    #[dtype(reg = Fpr)] pub rs2: ValueId,
    #[dtype(reg = Fpr)] pub rs3: ValueId,
    #[dtype] pub rd: Fpr,
    pub rm: Rm<7>,
    #[dtype(reg = Frm, when = rm)] pub frm: Option<ValueId>,
}
```

## What to write by hand

- Aliases (`mov` ↔ `add #0`, `neg`, `cmp`) — in `AsmParse` / `AsmPrint` of the canonical op.
- Encoding chosen by value (`ldr` scaled vs. `ldur` unscaled), compressed forms, width-dependent
  scaling, branches with successors on x86. Put shared pieces in a trait or struct of the dialect. (x86 encodings are described by
  the strings of the Intel manual instead of `mcfmt`; the x86 dialect interprets them when it is registered.)

## How to split instructions into ops

- One op = one semantics. Encoding-only variants are one op with distinguishing fields.
- A parameter of the same operation becomes an attribute (condition code, rounding mode, signedness).
- Different operand/result shapes or different semantics are separate ops.
- Short and long branch forms are separate ops; switching between them is a pass.
- An ISA extension is enabled by **registering** its ops — there is no feature switch. A 32-bit
  variant of an ISA is a type parameter that registers a different set (`Riscv<Rv32>`, `Riscv<Rv64>`). Width variants of one
  instruction are one op with a width field, not four ops.

## The dialect for a target

Target dialects implement `Dialect` by hand so they can supply fixups:

```rust
pub struct MyIsa { ops: OpTable }

impl Dialect for MyIsa {
    const NAMESPACE: &str = "myisa";
    fn ops(&self) -> &OpTable { &self.ops }
    fn ops_mut(&mut self) -> &mut OpTable { &mut self.ops }
    fn fixups(&self) -> Option<Box<dyn Fixups>> { Some(Box::new(MyIsaFixups)) }
}

impl MyIsa {
    pub fn all() -> Self {
        let mut d = MyIsa { ops: OpTable::new() };
        d.register_op::<Add>();  d.register_asm::<Add>();  d.register_mc::<Add>();
        // ...
        d
    }
}
```

### Fixups

```rust
pub const BRANCH: FixupKind = FixupKind(0);
pub const CALL:   FixupKind = FixupKind(1);

pub struct MyIsaFixups;

impl Fixups for MyIsaFixups {
    /// `target` and `f.insn` are byte addresses from the start of the output; patch `insn`, check the range.
    fn apply(&self, f: &Fixup, target: i64, insn: &mut [u8]) -> Result<(), PrintError> { /* ... */ }
    /// Format-independent name; mlirtarget maps it to a relocation type.
    fn name(&self, kind: FixupKind) -> Option<&'static str> {
        match kind { BRANCH => Some("branch"), CALL => Some("call"), _ => None }
    }
}
```

Block fixups are applied by the format layer after layout; symbol fixups are handed to `mlirtarget`,
which maps the fixup name to a relocation (see [Targets and Containers](targets.md)).

## Validation

Compare against `llvm-mc` on the same input: `uno-mc --show-encoding` vs.
`llvm-mc --show-encoding`, and disassembly round trips (`bytes → asm → bytes` must be identical). `scripts/mc/compare.py` does this over LLVM's own test suite. Take expected bytes
from `llvm-mc`, never from our own output.
