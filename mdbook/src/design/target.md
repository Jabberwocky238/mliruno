# Target Output and Linking

`mlirtarget` writes IR out as files: ELF executables, `.o` object files, and later EmitC, SPIR-V,
Mach-O, COFF.

## Containers only

- Encoding a single instruction is entirely the op's own `MCPrint` / `AsmPrint`. `mlirtarget` never
  encodes instructions.
- `mlirtarget` handles everything above instructions: section and segment layout, symbol tables,
  relocations, file and module headers.
- Output is **streamed** and cooperates with the executor: each function is one task; finished
  functions are written in order with `Executor::execute_ordered` while later ones are still being
  encoded. The output is `Write + Seek`: a placeholder header is written first and patched at the end.

## Object files

Three layers:

- **`Object`** — format-independent model: sections (code / data / read-only / bss), symbols (local /
  global / weak; function / object / untyped), relocations described by the dialect's **fixup name**
  (`Fixups::name`, e.g. `branch26`, `adrp_page21`).
- **`ObjectBuilder`** — module → `Object`. Each `func.func` with a body is encoded with `print_mc` into
  `.text` and becomes a function symbol; declarations become undefined symbols;
  `sym_visibility = "private"` is local. Global data comes from the `GlobalData` behavior (table
  `DataTable`, owned by the builder and extensible); `memref.global` is implemented.
- **`Layout`** — pointer size, endianness, function alignment and padding, from `ElfArch::layout`.

Architecture differences go through `ElfArch`: machine number, class, endianness, `e_flags`, REL vs.
RELA, and the fixup → relocation mapping (one fixup may map to several relocations, e.g.
`R_RISCV_RELAX`). Implemented: `Aarch64` (incl. big-endian), `X86_64`, `I386`, `Riscv` (rv32/rv64).

Writing is streaming and byte-identical to building an `Object` first and writing it.

## Static linker

`Linker` produces static `ET_EXEC` files without an external linker:

```rust
let mut l = Linker::new(arch);
l.add_object("main.o", &obj)?;          // an Object built by ObjectBuilder
l.add_elf("crt1.o", crt1_bytes)?;        // an ELF relocatable file
l.add_archive("libc.a", &libc_a)?;       // a GNU ar archive
l.entry("_start");                       // default
l.link(&mut out)?;                       // out: Write + Seek
```

- Archive members are pulled on demand until no new undefined strong references appear.
- Strong beats weak and COMMON; two strong definitions are an error; undefined weak symbols are 0.
- `.text.*` etc. are merged by name, COMMON goes to `.bss`, GOT relocations get a `.got` slot.
- Three `PT_LOAD` segments (read-only incl. headers, executable, writable) plus `PT_GNU_STACK`.
- `LinkArch` covers every relocation musl static linking needs on aarch64, x86-64, i386 and RISC-V.

Validation: `scripts/link-check.sh` links the produced objects with both ld.lld and `Linker`
(bare `_start`, and `main` against musl's `crt1.o crti.o libc.a crtn.o`) and runs them under
qemu-user on all four architectures.
