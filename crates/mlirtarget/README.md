# mlirtarget

English | [中文](README.zh-CN.md)

The target output layer of mliruno; depends on `mlircontext`, `mlirformat` and `moremath`, not on `mlirpass`
(it sits at the same level).

Through traits and target constraints it turns IR into target artifacts: ELF, .o, EmitC, SPIR-V, x86 and so on.
This crate only provides **containers** — layout, symbols, relocations, headers; encoding a single instruction is
each op's `MCPrint` / `AsmPrint`. Output is seekable and streaming, chunked per function for parallelism.
