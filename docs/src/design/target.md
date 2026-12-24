# Target Output and Linking

`mlirtarget` turns IR into artifacts: ELF object files, static ELF executables, assembly text, and code in memory that can
be called (JIT). Mach-O, COFF, DWARF, EmitC, SPIR-V, PIE and dynamic linking do not exist yet.

Two traits split the work. A `Target` is *what* to write — `ElfObject`, `Linker`, `AsmText`. A `TargetEmitter` is *where* it goes —
`OsFile` or `Memory`. Any target works with any emitter; the JIT writes an object into `Memory` and loads it from there.

```rust
pub trait Target { fn emit(&self, out: &mut dyn TargetEmitter, exec: &MultiThreadExecutor) -> Result<(), TargetError>; }
pub trait TargetEmitter: Write + Seek {}
```

## Containers only

- Encoding a single instruction is entirely the op's own `MCPrint` / `AsmPrint`. `mlirtarget` never
  encodes instructions.
- `mlirtarget` handles everything above instructions: section and segment layout, symbol tables,
  relocations, file and module headers.
- Output is **streamed** and cooperates with the executor: each function is one task; they are
  encoded in batches, and each batch is written in order before the next one starts. Emitters can seek: a placeholder header is written first and patched at the end.

## Object files

Three layers:

- **`Object`** — format-independent model: sections (code / data / read-only / bss), symbols (local /
  global / weak; function / object / untyped), relocations described by the dialect's **fixup name**
  (`Fixups::name`, e.g. `branch26`, `adrp_page21`).
- **`ObjectBuilder`** — module → `Object`. Each `func.func` with a body is encoded with `print_mc` into
  `.text` and becomes a function symbol; declarations become undefined symbols;
  the binding follows the op's linkage. Global data comes from the `GlobalData` behavior (table
  `DataTable`, owned by the builder); `memref.global` and `llvm.mlir.global` are implemented, including thread-locals.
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
l.add_elf("crt1.o", crt1_bytes)?;        // an ELF relocatable file (Vec<u8>)
l.add_archive("libc.a", &libc_a)?;       // a GNU ar archive
l.entry("_start");                       // default
l.emit(&mut OsFile::create("a.out")?, &exec)?;
```

- Archive members are pulled on demand until no new undefined strong references appear.
- Strong beats weak and COMMON; two strong definitions are an error; undefined weak symbols are 0.
- `.text.*` etc. are merged by name, COMMON goes to `.bss`, GOT relocations get a `.got` slot.
- Three `PT_LOAD` segments (read-only incl. headers, executable, writable) plus `PT_GNU_STACK`.
- Linker scripts (`Linker::script`): `SECTIONS`, `MEMORY`, `PHDRS`, the common subset of GNU ld.
- Relaxation (RISC-V calls and addresses, x86-64 GOT loads, aarch64 `adrp`), COMDAT groups, string merging, `.eh_frame` merging.
- Thread-local storage in static executables, for all four architectures.
- The relocations musl static linking needs on aarch64, x86-64, i386 and RISC-V are covered.

Validation: `scripts/link-check.sh` links the produced objects with both ld.lld and `Linker`
(bare `_start`, and `main` against musl's `crt1.o crti.o libc.a crtn.o`) and runs them under
qemu-user on all four architectures. `scripts/link-cmp.py` compares the layout with ld.lld section by section.

## JIT

```rust
let mut jit = JitEngine::new(Aarch64::new())?;
jit.add(&object, &exec, &|name| resolve_in_host(name))?;   // `object` is any Target that writes ELF
let f = jit.function("f");                                 // borrows the engine
```

- `CodeCache` owns the executable memory: allocation, installing code, invalidation, and collecting retired code. It belongs to
  the caller; nothing is global.
- Every function is called through an entry stub, so replacing a function means changing one slot.
- Machine code need not come from an ELF object: build a `CodeBlock` (bytes, symbols, `CodeReloc`s with ELF type numbers) and pass it
  to `CodeCache::install`, or a whole batch to `install_module`, which looks up symbols and applies relocations in parallel.
- Leaving compiled code when a guess is wrong: a guard branches to a cold block that stores the live values into a buffer the caller
  passes in and returns an exit number. These are ordinary ops, so no stack maps are needed. `CodeCache::add_exit` records where each
  value is and its type; rebuilding the frame is up to you.
- Code can depend on a premise you number yourself (`DependsOn::Premise`): `invalidate` makes all code that depends on it
  unreachable for new calls. Calls already running continue.
- Tested on macOS arm64 and Linux x86-64. There is no tiering yet.
