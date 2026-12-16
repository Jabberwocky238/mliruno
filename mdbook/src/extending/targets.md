# Targets and Containers

`mlirtarget` never encodes instructions — your ops do that through `MCPrint`. It writes what surrounds them.

## A new output format

Implement `Target`. The inputs go into the struct; `emit` only writes:

```rust
use mliruno::format::Exec;
use mliruno::target::{Module, Target, TargetEmitter, TargetError};

pub struct MyFormat<'i, 'a> { module: Module<'i, 'a> }

impl Target for MyFormat<'_, '_> {
    fn emit(&self, out: &mut dyn TargetEmitter, exec: &dyn Exec) -> Result<(), TargetError> {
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

Follow `ElfObject` in `mlirtarget/src/elf/`: it runs `Exec::execute_ordered` over the functions and writes each one as soon as it and
all earlier ones are encoded.

## A new object-file architecture

This is **not possible from your own crate at the moment**. `ElfArch` and `LinkArch` are public traits, but the relocation type they
return (`ElfReloc`) has no public constructor, and `Linker` and `JitEngine` only accept the built-in architectures (`Aarch64`,
`X86_64`, `I386`, `Riscv`). The same goes for `GlobalData`: its result type `Global` cannot be built outside `mlirtarget`.
Until that is fixed, add the architecture inside `mlirtarget`:

1. `mlirtarget/src/elf/<arch>.rs`: implement `ElfArch` — machine number, class, byte order, `e_flags`, function alignment, and
   `relocs`, which maps one fixup to one or more relocations.
2. `mlirtarget/src/link/<arch>.rs`: implement `LinkArch` if the built-in linker should support it.
3. Add a variant to `Arch`.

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
