# Introduction

[简体中文](zh-CN/introduction.html)

**mliruno** is MLIR written in Rust: it reads and writes MLIR text, represents and verifies the IR,
runs passes and pattern rewrites, exports the IR as LLVM IR / SPIR-V / GLSL / GPU machine code, and
turns LLVM IR into CPU machine code and object files.

The reference is **MLIR / LLVM 23.1.5** (llvm-project `llvmorg-23.1.5`): the text format, every
dialect's assembly format and every pass's output are checked byte for byte against the upstream
`mlir-opt` / `opt` / `llvm-mc`. Reference outputs are produced by the real upstream tools and committed;
they are never edited by hand.

## How it differs from upstream MLIR

- **Strongly typed.** Every op is a Rust struct declared with `#[mlir::op]`. Text that does not match
  the declaration is an error; there is no `allow-unregistered-dialect` and no fallback that keeps
  unknown text verbatim.
- **No dynamic dispatch, no reflection.** No `dyn Op`, `TypeId`, `Any` or downcast, no run-time
  registry, no dlopen plugins. Which ops a program knows is decided at compile time by its **op set**
  (an enum); a pass that uses an op the set lacks does not compile.
- **No global state.** No `static` variables; contexts are values the caller holds, or type parameters.
- **Parallel by construction.** IR ids are allocated per segment, so reading, writing and passes can be
  split across a [moremath](crates/moremath.md) executor, with output identical byte for byte to a
  single thread.
- **`no_std` + `alloc`.** With the `std` feature off, the core crates build for targets without a
  standard library.

## How this book is organized

- [Getting started](getting-started.md): building, the command line, using it as a library.
- [Architecture](architecture/overview.md): how the crates divide the work, which way the
  dependencies point, and the principles that hold everywhere.
- [The crates](crates/mlircontext.md): mlircontext, mlirformat, mlirpass, mlirtarget, mlirllvm, moremath.
- [Extending mliruno from outside](extending/overview.md): the main topic of this book — integrating what upstream MLIR does not have (a vendor ISA, your own dialect, passes, a backend) without touching mliruno.
- [Development](dev/testing.md): tests, acceptance, versions and engineering rules.

> The project is still moving (see `SPEC.md` at the repository root). This book describes the
> architecture after phase 4 (mlircontext); where a section says *in progress*, the code may not be
> fully there yet.
