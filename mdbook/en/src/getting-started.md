# Quick start

## Building

The repository is a Cargo workspace. The root package `mliruno` gathers the crates under one name:

| Path | Contents |
|---|---|
| `mliruno::format` | mlirformat: the text format, IR, dialects |
| `mliruno::pass` | mlirpass: passes, pattern rewriting, dialect conversion |
| `mliruno::llvm` | mlirllvm: LLVM IR, optimization, machine code |

The command line needs the `cli` feature:

```sh
cargo build --release --features cli
./target/release/mliruno opt --help
```

Each crate can also be used on its own, for example just to read and write text:

```sh
cargo add mlirformat
```

> Dependencies between the crates name exact published versions from crates.io (see
> [Versions and publishing](dev/versioning.md)): building one crate alone uses the published versions
> it depends on, not the sources next to it.

## As a library: read, verify, write

First define the op set (the registry) your program knows, then read and write over it:

```rust
use mlirformat::arith::ArithDialect;
use mlirformat::builtin::BuiltinDialect;
use mlirformat::cf::CfDialect;
use mlirformat::func::FuncDialect;
use mlirformat::{mlir, parse, print, verify};

/// builtin, func, arith and cf only
#[mlir::registry]
enum Core<'a> {
    Builtin(BuiltinDialect<'a>),
    Func(FuncDialect<'a>),
    Arith(ArithDialect<'a>),
    Cf(CfDialect<'a>),
}

let src = "func.func @f(%a: i32, %b: i32) -> i32 {
  %s = arith.addi %a, %b : i32
  return %s : i32
}";
let (ssa, aliases) = parse::<Core>(src)?;      // text → SSA<Core>
verify(&ssa)?;                                   // is it valid?
let text = print(&ssa, &aliases, false)?;        // SSA → text (true: generic form)
```

An op of a dialect `Core` lacks (say `scf.for`) is reported as unregistered. To know every upstream
dialect, the convenience macro `#[mlirformat::mlir::upstream]` writes a variant for each upstream
dialect whose feature is on; see [Dialects and registries](crates/mlirformat-dialect.md).

## Next

- To use it as `mlir-opt`: [Command line](cli.md).
- To understand what the IR looks like: [mlircontext](crates/mlircontext.md).
- To add your own ops: [Extending mliruno from outside](extending/overview.md).
