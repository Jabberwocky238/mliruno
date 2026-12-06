# mliruno

English | [中文](README.zh-CN.md)

mliruno is a parallel-first compiler infrastructure modelled on the MLIR format: multi-threaded, it aims to
beat every existing compiler. "IR is assembly" — the same ops read and write IR text, assembly and machine
code. No compatibility with MLIR / LLVM output is intended.

This crate only re-exports its members under short names and contains no code of its own:

| path | crate | purpose |
| --- | --- | --- |
| `mliruno::context` | `mlircontext` | `Context` (a relative singleton), `Operation`, base traits `Op` / `TypeTrait` / `AttrTrait`, raw IR data |
| `mliruno::format` | `mlirformat` | `SsaCfg`; read/write traits for the IR / Asm / MC modes; all dialects (`format::dialects::<dialect>`) |
| `mliruno::pass` | `mlirpass` | `Pass` / `PassManager`, natively parallel by nested op |
| `mliruno::target` | `mlirtarget` | target output containers (ELF / .o / EmitC / SPIR-V, ...) |
| `mliruno::moremath` | `moremath` | general math and executors (`ThreadSingle` / `ThreadMulti`) |

Crates depend on each other by exact version only (`=x.y.z`). `SPEC.md` at the repository root is authoritative.
