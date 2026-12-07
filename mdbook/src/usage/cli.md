# Command-line Tools

## `opt` — run passes on IR text

`opt` reads IR text, runs a pass pipeline and prints the result (the counterpart of `mlir-opt`).

```sh
opt input.mlir --canonicalize --cse              # passes in command-line order
opt input.mlir --pass-pipeline='builtin.module(func.func(canonicalize,cse))'
opt input.mlir --canonicalize="region-simplify=aggressive"
opt input.mlir --mlir-print-op-generic           # print in generic form
opt input.mlir --split-input-file                # process each `// -----` chunk separately
opt input.mlir --mlir-disable-threading          # use ThreadSingle (default: thread pool)
opt input.mlir --mlir-timing                     # per-phase timings on stderr
cat input.mlir | opt - -o out.mlir
```

| option | meaning |
| --- | --- |
| `[input]` | input file; missing or `-` is stdin |
| `-o <file>` | output file; missing or `-` is stdout |
| `--pass-pipeline=<p>` | textual pipeline; an op name with parentheses means "nest on these ops, in parallel" |
| `--canonicalize[=opts]` | canonicalize; option `region-simplify=normal\|aggressive` |
| `--cse`, `--dce`, `--mem2reg` | common-subexpression elimination, dead-code elimination, slot promotion |
| `--mlir-print-op-generic` | generic form |
| `--split-input-file` | split at `// -----` |
| `--mlir-disable-threading` | single-threaded executor |
| `--mlir-timing` | timings for parse / each pipeline / print |

If the input has no outer `module` (top level is `func.func` etc.), `builtin.module(..)` in a
pipeline refers to the top level.

## `mc` — assemble and disassemble

`mc` uses the target dialects' `AsmParse`/`AsmPrint` and `MCParse`/`MCPrint`. Option names follow
`llvm-mc`.

```sh
echo 'add x0, x1, #16' | mc --triple=aarch64 --show-encoding
#   add x0, x1, #16          // encoding: [0x20,0x40,0x00,0x91]

echo '0x20 0x40 0x00 0x91' | mc --triple=aarch64 --disassemble
echo 'c.addi a0, 1' | mc --triple=riscv64 --mattr=+c --show-encoding
```

| option | meaning |
| --- | --- |
| `--triple` / `--arch` | `aarch64`, `riscv64`, `riscv32`, `x86_64` (only the architecture part is used) |
| `--mattr=+c,+m` | extensions; unknown ones are ignored |
| `--show-encoding` | append the encoding to each instruction |
| `--disassemble` | input is bytes in text form (`0x20 0x40`, `[0x20,0x40]`, decimal) |
| `-o <file>` | output file |

## `readelf` — inspect ELF files

Options follow `llvm-readelf` (`-h` is the file header; help is only `--help`).

```sh
readelf -h a.out        # file header
readelf -S a.o          # section headers
readelf -s -r a.o       # symbols and relocations
readelf -a a.out        # -h -l -S -s -r
readelf -x .text a.o    # hex dump of a section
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
