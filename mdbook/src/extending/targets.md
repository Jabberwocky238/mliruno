# Targets and Containers

`mlirtarget` never encodes instructions — your ops do that through `MCPrint`. What a new target
needs on the container side is:

1. a mapping from your dialect's **fixup names** to relocation types,
2. the architecture parameters of the object format,
3. optionally, link-time relocation application for the built-in static linker, and
4. optionally, global-data behaviors for your own data-defining ops.

## 1–2. `ElfArch`: object files

```rust
use mliruno::target::{ElfArch, ElfReloc, Layout, Reloc, TargetError};

pub struct MyIsaElf;

impl ElfArch for MyIsaElf {
    fn machine(&self) -> u16 { 0x1234 }             // e_machine
    fn class64(&self) -> bool { true }
    fn function_align(&self) -> u64 { 4 }
    // optional: big_endian, flags (e_flags), os_abi, rela, code_fill, mapping_symbol, layout

    /// One fixup → one or more ELF relocations (r_type, r_offset, addend).
    fn relocs(&self, r: &Reloc) -> Result<Vec<ElfReloc>, TargetError> {
        // r.fixup is the dialect's fixup name, e.g. "branch" / "call" / "abs64"
        /* look the name up in a table and build ElfReloc(s) */
    }
}
```

- The **fixup name** comes from `Fixups::name` in your dialect (see
  [Machine Ops](machine-ops.md#fixups)). Keep names format-independent (`branch26`, `abs64`); the
  ELF mapping lives here, a Mach-O or COFF mapping would sit next to it.
- `relocs` decides `r_offset` (start of instruction vs. address field) and the addend convention
  (e.g. x86 PC-relative subtracts the distance from the field to the end of the instruction). It may
  return several relocations for one fixup (RISC-V adds `R_RISCV_RELAX`).
- With REL (no addend field) architectures, the writer patches addends into section contents.

Then write object files exactly like the built-in architectures:

```rust
ElfWriter::new(MyIsaElf).write_module(&ObjectBuilder::new(), &exec, &dialects, &ctx, &ssa, ssa.top(), &mut out)?;
```

## 3. `LinkArch`: static linking

To link executables with `Linker` instead of an external linker, implement `LinkArch` (it extends
`ElfArch`):

| method | purpose |
| --- | --- |
| `page_size`, `base_address` | segment alignment and default load address |
| `uses_got(r_type)` | which relocations need a `.got` slot |
| `implicit_addend(r_type, data, at)` | read the addend from section data (REL) |
| `hi_value`, `is_lo_part` | paired high/low relocations (RISC-V `pcrel_hi20` / `pcrel_lo12`) |
| `apply(r_type, v, data, at)` | compute, range-check and patch the value |

```rust
let mut l = Linker::new(MyIsaElf);
l.add_object("main.o", &obj)?;
l.add_archive("libc.a", &libc_a)?;
l.link(&mut std::fs::File::create("a.out")?)?;
```

Validate against ld.lld on the same inputs and run the result (qemu-user works well; see
`scripts/link-check.sh` in the repository).

## 4. `GlobalData`: data-defining ops

`ObjectBuilder` turns every op at module level into code or data. Functions are handled by
`func.func`; anything else must have a `GlobalData` implementation, or building fails.

```rust
use mliruno::target::{Binding, Global, GlobalData, Init, Layout, TargetError};

impl<'a> GlobalData<'a> for MyConstPool {
    fn global(&self, ssa: &SsaCfg<'a>, op: OpId, layout: &Layout) -> Result<Global, TargetError> {
        Ok(Global {
            name: self.sym_name.to_string(),
            binding: Binding::Local,
            init: Init::Bytes { bytes: self.bytes(), relocs: Vec::new() },   // or Init::Zero(n) / Init::External
            align: 16,
            read_only: true,
            section: None,                        // .rodata / .data / .bss chosen automatically
        })
    }
}

let mut builder = ObjectBuilder::new();
builder.data_mut().add::<MyConstPool>();
```

Read-only data goes to `.rodata`, zero-initialised writable data to `.bss`, the rest to `.data`.
Addresses inside data become `abs64` / `abs32` relocations.

## Other output formats

New writers (Mach-O, COFF, EmitC, SPIR-V) sit next to `ElfWriter` and consume the same `Object`
model. Follow the same principles: take an executor, encode functions as ordered tasks, stream them
out with `execute_ordered`, and seek back to patch headers at the end.
