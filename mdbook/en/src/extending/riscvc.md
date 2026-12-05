# Case study: a XuanTie RISC-V C compiler

> *Planned.* `examples/riscvc` is being written; this chapter describes its design and is updated as
> it lands.

`examples/riscvc` is a C compiler for RV32 with T-Head XuanTie's `XThead*` extensions, built entirely
as an extension of mliruno:

- its own Cargo workspace, not a member of mliruno's;
- depending only on published crates (the latest mliruno);
- XuanTie is **not** upstream MLIR, so all of it — dialect, patterns, passes, backend plugin — lives in
  the example; mliruno gains only generic extension points.

It covers everything the standalone [riscvc](https://github.com/Jabberwocky238/riscvc) toolchain does,
and more.

## Pipeline

```text
 C ──front end──► func/arith/cf/memref/llvm + xuantie ──xuantie passes──► llvm dialect
   ──mlirtarget──► .ll ──mlirllvm + XuantieBackend──► .o ──ld──► ELF ──sim──► run
```

| Stage | Built from |
|---|---|
| C front end | the example (the standalone riscvc has none) |
| Parsing, printing, verifying MLIR | mlirformat, on the example's registry `Ops` (upstream dialects + `xuantie`) |
| Generic passes (`canonicalize`, `cse`, lowering to llvm) | mlirpass |
| XuanTie instruction selection (`th.mula`, `th.addsl`, `th.mveqz`, `th.ext`, ...) | the example's patterns and passes |
| `.ll` export | mlirtarget |
| RV32 machine code | mlirllvm (`target.riscv32`) + the example's `XuantieBackend` plugin |
| Assembler, linker, disassembler, simulator | the example, extensible per ISA module as in riscvc |

## Extensions

The ten scalar XuanTie extensions LLVM supports on RV32: `XTheadBa`, `XTheadBb`, `XTheadBs`,
`XTheadCmo`, `XTheadCondMov`, `XTheadFMemIdx`, `XTheadMac`, `XTheadMemIdx`, `XTheadMemPair`,
`XTheadSync`; each selectable at run time, like `-march` (`rv32imfc_xtheadmac_xtheadcondmov`).

## Checked against

As in mliruno: expected outputs from the reference tools (LLVM's `clang`, `llc`, `llvm-mc`,
`llvm-objdump`, `ld.lld` with the XuanTie features), committed and compared verbatim; programs run in
the simulator and their results compared with LLVM-built ones.
