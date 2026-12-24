# mlirtarget

English | [中文](README.zh-CN.md)

The target output layer of mliruno; depends on `mlircontext`, `mlirformat` and `moremath`, not on `mlirpass`
(it sits at the same level).

It turns IR into artifacts: ELF objects, assembly text, static ELF executables (its own linker) and code in memory (JIT, aarch64 or x86-64 host).
A `Target` says what to write, a `TargetEmitter` where (`OsFile` or `Memory`). Mach-O, COFF, PIE, dynamic linking, DWARF and SPIR-V are not done.
This crate only provides **containers** — layout, symbols, relocations, headers; encoding a single instruction is
each op's `MCPrint` / `AsmPrint`. Output is seekable and streaming, chunked per function for parallelism.

The x86, aarch64 and riscv instructions and fixups in object output are behind the features `dialect-x86`, `dialect-aarch64` and `dialect-riscv`, all off by default.
