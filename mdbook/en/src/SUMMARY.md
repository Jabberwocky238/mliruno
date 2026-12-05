# Summary

[Introduction](introduction.md)

# Getting started

- [Quick start](getting-started.md)
- [Command line](cli.md)

# Architecture

- [Overview](architecture/overview.md)
- [Design principles](architecture/principles.md)

# The crates

- [mlircontext: SSA and op sets](crates/mlircontext.md)
- [mlirformat: read, write, verify](crates/mlirformat.md)
  - [Declaring ops](crates/mlirformat-op.md)
  - [Dialects and registries](crates/mlirformat-dialect.md)
  - [Interfaces](crates/mlirformat-interface.md)
- [mlirpass: transformations](crates/mlirpass.md)
- [mlirtarget: export](crates/mlirtarget.md)
- [mlirllvm: LLVM IR to machine code](crates/mlirllvm.md)
- [moremath: numbers and executors](crates/moremath.md)

# Extending mliruno from outside

- [Upstream or plugin?](extending/overview.md)
- [Setting up an extension crate](extending/project.md)
- [Ops, dialect and registry](extending/dialect.md)
- [Interfaces on your ops](extending/interfaces.md)
- [Folds, canonicalization and patterns](extending/rewrites.md)
- [Passes and pass sets](extending/passes.md)
- [Your own driver](extending/driver.md)
- [Down to machine code](extending/backend.md)
- [Case study: a XuanTie RISC-V C compiler](extending/riscvc.md)

# Development

- [Testing and acceptance](dev/testing.md)
- [Versions and publishing](dev/versioning.md)
- [Engineering rules](dev/rules.md)
