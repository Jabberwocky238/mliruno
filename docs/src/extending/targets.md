# Targets and Containers

`mlirtarget` never encodes instructions — your ops do that through `MCPrint`. It writes what surrounds them.

## A new output format

Implement `Target`. The inputs go into the struct; `emit` only writes:

```rust
use functable::Executor;
use mliruno::target::{Module, Target, TargetEmitter, TargetError};

pub struct MyFormat<'i, 'a> { module: Module<'i, 'a> }

impl<E: Executor> Target<E> for MyFormat<'_, '_> {
    fn emit(&self, exec: &E, out: &mut dyn TargetEmitter) -> Result<(), TargetError> {
        // take an executor, encode functions as ordered tasks, write them as they finish,
        // then seek back and patch the header
        todo!()
    }
}
```

It then works with files and memory alike:

```rust
MyFormat { module }.emit(&mut OsFile::create("out.bin")?, &exec)?;
```

Follow `ElfObject` in `mlirtarget/src/elf/`: it encodes the functions in batches, in parallel, and writes each batch in order
before it starts the next.

## A new object-file architecture

Implement `ElfArch` (and `LinkArch` if the built-in linker or JIT should handle it) in your own crate:

1. `ElfArch`: machine number, class, byte order, `e_flags`, function alignment, and `relocs`, which maps one fixup to one or more
   relocations. Read the fixup through `Reloc`'s getters (`insn`, `len`, `at`, `fixup`, `target`, `addend`) and build the result
   with `ElfReloc::new(offset, r_type, addend, size)` (`.without_symbol()` for marker relocations such as `R_RISCV_RELAX`).
2. `LinkArch`: which relocations need a GOT slot and how to `apply` one. `RelocValue` gives P / S / A and the GOT
   (`place`, `symbol`, `addend`, `got_slot`, `got`, …) and the usual combinations (`sa`, `pc`, `tpa`, `got_pc`).

```rust
use mliruno::format::FixupKind;
use mliruno::target::{ElfArch, ElfReloc, LinkArch, Linker, Reloc, RelocValue, TargetError};

/// A made-up 32-bit little-endian architecture.
pub struct MyArch;

/// `e_machine` (unofficial number, for illustration)
const EM_MYARCH: u16 = 0x9000;
const R_MY_ABS32: u32 = 1;
const R_MY_PC24: u32 = 2;

/// Fixup kind of the dialect's 24-bit PC-relative branch (see `Fixups`).
const BRANCH24: FixupKind = FixupKind(1);

impl ElfArch for MyArch {
    fn machine(&self) -> u16 {
        EM_MYARCH
    }

    fn class64(&self) -> bool {
        false
    }

    fn function_align(&self) -> u64 {
        4
    }

    fn relocs(&self, r: &Reloc) -> Result<Vec<ElfReloc>, TargetError> {
        let (r_type, size) = match r.fixup() {
            FixupKind::ABS32 => (R_MY_ABS32, 4),
            BRANCH24 => (R_MY_PC24, 4),
            k => return Err(TargetError::new(format!("myarch: unknown fixup {}", k.0))),
        };
        Ok(vec![ElfReloc::new(r.insn() + u64::from(r.at()), r_type, r.addend(), size)])
    }
}

impl LinkArch for MyArch {
    fn uses_got(&self, _r_type: u32) -> bool {
        false
    }

    fn apply(&self, r_type: u32, v: &RelocValue, data: &mut [u8], at: usize) -> Result<(), String> {
        let field = data.get_mut(at..at + 4).ok_or("out of range")?;
        let old = u32::from_le_bytes(field.try_into().unwrap());
        let new = match r_type {
            R_MY_ABS32 => v.sa() as u32,
            R_MY_PC24 => {
                let d = v.pc() >> 2;
                if !(-(1 << 23)..1 << 23).contains(&d) {
                    return Err(format!("branch out of range: {d}"));
                }
                (old & 0xFF00_0000) | (d as u32 & 0x00FF_FFFF)
            }
            _ => return Err(format!("unknown relocation {r_type}")),
        };
        field.copy_from_slice(&new.to_le_bytes());
        Ok(())
    }
}

/// The built-in linker and JIT take any `LinkArch` through `for_arch`.
pub fn linker() -> Linker<MyArch> {
    Linker::for_arch(MyArch)
}
```

Ops that define **global data** implement `GlobalData` and return a `Global`:

```rust
use mliruno::context::OpId;
use mliruno::format::{Const, Linkage, SsaCfg, SymbolName, mlir};
use mliruno::target::{Global, GlobalData, Init, Layout, TargetError};

/// `mydsp.word @name 42`: a read-only 32-bit word
#[mlir::op(
    "mydsp.word",
    format = "$sym_name $value attr-dict"
)]
pub struct Word {
    pub sym_name: SymbolName,
    #[attr]
    pub value: i64,
}

impl<'a> GlobalData<'a> for Word {
    fn global(&self, ssa: &SsaCfg<'a>, _: OpId, _: &Layout) -> Result<Global, TargetError> {
        let init = Init::Bytes { bytes: (self.value as u32).to_le_bytes().to_vec(), relocs: Vec::new() };
        let name = Const::str_of(ssa.ctx(), self.sym_name.0).unwrap_or("");
        Ok(Global::new(String::from(name), Linkage::External, init, 4).read_only(true))
    }
}
```

`Global::new(name, linkage, init, align)` makes writable data in `.data` / `.bss`; `.read_only(true)`, `.section(Some(..))` and
`.thread_local(true)` change that. Addresses inside the bytes are `DataReloc::new(offset, symbol, addend)` in `Init::Bytes`.

Wire them up where you build the pipeline:

```rust
let mut builder = ObjectBuilder::new();
builder.data_mut().add::<Word>();                          // global-data ops
let writer = ElfWriter::new(MyArch);                       // object files: ElfObject::new(writer, &builder, module)
let linker = Linker::for_arch(MyArch);                     // the built-in static linker
let jit = JitEngine::for_arch(MyArch)?;                    // the JIT (host architecture only)
```

`Linker`, `CodeCache` and `JitEngine` are generic over the architecture with `Arch` (the built-in ones) as the default;
`new(..)` still takes a built-in architecture.

| `LinkArch` method | purpose |
| --- | --- |
| `page_size`, `base_address` | segment alignment and default load address |
| `uses_got(r_type)` | which relocations need a `.got` slot |
| `implicit_addend(r_type, data, at)` | read the addend from section data (REL) |
| `hi_value`, `is_lo_part` | paired high/low relocations (RISC-V `pcrel_hi20` / `pcrel_lo12`) |
| `tp_offset`, `tls_got` | thread-local storage |
| `apply(r_type, v, data, at)` | compute, range-check and patch the value |

Notes:

- The **fixup name** comes from `Fixups::name` in your dialect (see [Machine Ops](machine-ops.md#fixups)). Keep names
  format-independent (`branch26`, `abs64`); the ELF mapping lives here, a Mach-O or COFF mapping would sit next to it.
- `relocs` decides `r_offset` (start of instruction vs. address field) and the addend convention (x86 PC-relative subtracts the
  distance from the field to the end of the instruction).
- With REL (no addend field) architectures, the writer patches addends into section contents.
- Validate against ld.lld on the same inputs and run the result: `scripts/link-check.sh`, `scripts/link-cmp.py`.

## Data-defining ops

`ObjectBuilder` turns every op at module level into code or data. `func.func` is code; `memref.global` and `llvm.mlir.global` are
data; anything else is an error. Read-only data goes to `.rodata`, zero-initialised writable data to `.bss`, the rest to `.data`.
Addresses inside data become `abs64` / `abs32` relocations. From your own crate, lower your data ops to one of those two first.
