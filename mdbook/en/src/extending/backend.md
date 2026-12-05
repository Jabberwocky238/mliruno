# Down to machine code

After your passes, the module is lowered to the llvm dialect; from there two stages remain.

```text
SSA<Ops> (llvm dialect) ──mlirtarget──► .ll ──mlirllvm──► .o
```

## Export: mlirtarget

mlirtarget writes the llvm dialect as LLVM IR text. Lower your own ops before it — to llvm dialect
ops, to calls of intrinsics (`llvm.call_intrinsic`, or a declared `llvm.*` function), or to
`llvm.inline_asm` — so the exporter never sees them.

## LLVM IR to object code: mlirllvm

mlirllvm does not depend on MLIR; it reads the `.ll` and has its own extension point, a `Plugin` that
adds to the caller's `Registry`:

```rust
use mlirllvm::{OptLevel, Plugin, Registry, Target, compile, parse, write};

struct XuantieBackend;

impl Plugin for XuantieBackend {
    fn register(&self, r: &mut mlirllvm::Registry<'_>) {
        r.intrinsic(Box::new(ThMula));      // llvm.riscv.th.mula: signature, attributes, lowering
        r.pass(xuantie_peephole());          // an LLVM-IR pass, selectable by -passes= and in -O pipelines
    }
}

let mut reg = Registry::builtin();
reg.load(&XuantieBackend);
let m = parse(&ll)?;
let target = Target::parse("riscv32-unknown-elf")?;
let obj = write(target, &compile(&m, &reg, target, OptLevel::O2, &pool)?)?;
```

An `Intrinsic` says its name, signature, properties and target, how a call **lowers** before
instruction selection, and, for a call kept for the target, which machine instruction it is
(`machine()`). A call of an intrinsic the registry does not have is an error when reading the `.ll`.

(mlirllvm is outside the "no dynamic dispatch" rule — its intrinsics and passes are trait objects —
but the registry is still a value the caller owns, never a global.)

## Instructions the backend does not know

> *In progress:* mlirllvm's RISC-V backend is RV32I, and an extension cannot yet add **new machine
> instructions** with their encodings: an intrinsic lowers only to the instructions mlirllvm knows,
> and its RV32 inline assembly accepts a handful of mnemonics. The planned generic extension point is
> upstream's: `.insn` in inline assembly (`.insn r opcode, funct3, funct7, rd, rs1, rs2`, and the other
> formats), and an intrinsic able to select to such an encoding. The vendor instructions themselves
> stay in the extension crate.
