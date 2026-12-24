# Command-line Tools

Every tool prints its full option list with `--help` (in Chinese). The tables below cover the common ones.

## `uno-opt` — run passes on IR text

`uno-opt` reads IR text, runs a pass pipeline and prints the result (the counterpart of `mlir-opt`).

```sh
uno-opt input.mlir --canonicalize --cse              # passes in command-line order
uno-opt input.mlir --pass-pipeline='builtin.module(func.func(canonicalize,cse))'
uno-opt input.mlir --canonicalize="region-simplify=aggressive"
uno-opt input.mlir --mlir-print-op-generic           # print in generic form
uno-opt input.mlir --split-input-file                # process each `// -----` chunk separately
uno-opt input.mlir --mlir-disable-threading          # run on the calling thread only (default: thread pool)
uno-opt input.mlir --mlir-timing                     # per-phase timings on stderr
cat input.mlir | uno-opt - -o out.mlir
```

| option | meaning |
| --- | --- |
| `[input]` | input file; missing or `-` is stdin |
| `-o <file>` | output file; missing or `-` is stdout |
| `-p`, `--pass-pipeline=<p>` | textual pipeline; an op name with parentheses means "nest on these ops, in parallel" |
| `--canonicalize[=opts]` | canonicalize; option `region-simplify=normal\|aggressive` |
| `--cse`, `--trivial-dce`, `--mem2reg` | common-subexpression elimination, trivial dead-code (and unreachable-block) elimination, slot promotion |
| `--mlir-print-op-generic` | generic form |
| `--split-input-file` | split at `// -----` |
| `--mlir-disable-threading` | single-threaded executor |
| `--mlir-timing` | timings for parse / each pipeline / print |
| `--verify` | check op constraints, dominance and symbol references before and after the pipeline |
| `--verify-diagnostics` | check the `expected-error` comments in the input |
| `--verify-roundtrip` | print, parse and print again; both must agree |
| `--target`, `--march`, `--mabi` | target machine for `-c` / `-S` |
| `-c`, `-S` | write an object file / assembly instead of IR |

If the input has no outer `module` (top level is `func.func` etc.), one is added while the pipeline runs and removed afterwards, as
in `mlir-opt`.

### From IR to an object file

There is no compiler driver and no `-O`: write the pipeline out.

```sh
uno-opt x.mlir --target=riscv32 --march=rv32imafdc --mabi=ilp32d -c -o x.o \
  -p 'builtin.module(llvm-sroa{ptr-bits=32},mem2reg,instcombine,cse,convert-llvm-to-riscv{march=rv32imafdc abi=ilp32d},riscv-regalloc{march=rv32imafdc})'
```

Starting from `arith` / `scf`, begin with `convert-scf-to-cf,convert-arith-to-riscv{..}` instead.

## `uno-mc` — assemble and disassemble

`uno-mc` uses the target dialects' `AsmParse`/`AsmPrint` and `MCParse`/`MCPrint`. Option names follow
`llvm-mc`.

```sh
echo 'add x0, x1, #16' | uno-mc --triple=aarch64 --show-encoding
#   add x0, x1, #16          // encoding: [0x20,0x40,0x00,0x91]

echo '0x20 0x40 0x00 0x91' | uno-mc --triple=aarch64 --disassemble
echo 'c.addi a0, 1' | uno-mc --triple=riscv64 --mattr=+c --show-encoding
```

| option | meaning |
| --- | --- |
| `--triple` / `--arch` | `aarch64`, `riscv64`, `riscv32`, `x86_64`, `i386` (only the architecture part is used) |
| `--mattr=+c,+m` | extensions; unknown ones are ignored |
| `--show-encoding` | append the encoding to each instruction |
| `--filetype=obj` | write an ELF object file instead of text; `--target-abi` sets the RISC-V float ABI |
| `--disassemble` | input is bytes in text form (`0x20 0x40`, `[0x20,0x40]`, decimal) |
| `-o <file>` | output file |

## `uno-ld` — link

A static linker for ELF (like `ld.lld`). It adds nothing on its own: pass `crt1.o`, `libc.a` and so on yourself.

```sh
uno-ld -o a.out crt1.o crti.o main.o -L/usr/lib/musl -lc crtn.o
uno-ld -T link.ld -o firmware.elf start.o main.o
```

| option | meaning |
| --- | --- |
| `-o <file>` | output file (default `a.out`) |
| `-e <symbol>` | entry symbol |
| `-T <script>` | linker script |
| `-L <dir>`, `-l <name>` | library search path, link `lib<name>.a` |
| `-m <emulation>` | `aarch64linux`, `elf_x86_64`, `elf_i386`, `elf64lriscv`, `elf32lriscv`; default: from the first `.o` |
| `--relax`, `--no-relax` | linker relaxation (on by default) |

## `uno-readelf` — inspect ELF files

Options follow `llvm-readelf` (`-h` is the file header; help is only `--help`).

```sh
uno-readelf -h a.out        # file header
uno-readelf -S a.o          # section headers
uno-readelf -s -r a.o       # symbols and relocations
uno-readelf -a a.out        # -h -l -S -s -r
uno-readelf -x .text a.o    # hex dump of a section
```

| option | meaning |
| --- | --- |
| `-h` | file header |
| `-l` / `--segments` | program headers and section → segment mapping |
| `-S` / `--sections` | section headers |
| `-s` / `--syms` | `.symtab` and `.dynsym` |
| `-r` / `--relocations` | relocations |
| `-g` | section groups (COMDAT) |
| `-x <section>` | hex dump by name or index (repeatable) |
| `-e` / `-a` | `-h -l -S` / `-h -l -S -s -r` |
