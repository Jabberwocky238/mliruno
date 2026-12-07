# Using the Library

Depend on the aggregate crate only:

```toml
[dependencies]
mliruno = "=0.3.0"
```

Everything is reachable through the short names `mliruno::{context, format, pass, target, moremath}`.

## 1. Register dialects

A `Dialects` set holds the dialects you want to read and write. The `dialect!` convenience macro
returns a dialect with **all** of its ops registered; you can also build a dialect op by op.

```rust
use mliruno::context::Context;
use mliruno::format::{dialect, Dialects};

let mut dialects = Dialects::new();
dialects.add(dialect!(Builtin));
dialects.add(dialect!(Func));
dialects.add(dialect!(Arith));
dialects.add(dialect!(Scf));

let mut ctx = Context::new();
dialects.declare_traits(&mut ctx);   // fill the trait bitmaps used by ctx.has_trait
```

Registering only what you need keeps lookups small and makes unexpected ops fail loudly:

```rust
use mliruno::format::Dialect as _;
use mliruno::format::dialects::arith::{ArithDialect, AddI, Constant};

let mut arith = ArithDialect::default();   // empty table
arith.register_op::<AddI>();
arith.register_op::<Constant>();
dialects.add(arith);
```

## 2. Choose an executor (only here)

```rust
use mliruno::moremath::{ThreadMulti, ThreadSingle};

let exec = ThreadMulti::default();   // or &ThreadSingle
```

The library never picks an executor itself. Pick one at your entry point and pass it down.

## 3. Parse, transform, print

```rust
use mliruno::pass::{Canonicalize, CommonSubexpressionElimination, PassCx, PassManager};

let src = std::fs::read_to_string("input.mlir")?;
let mut ssa = dialects.parse(&ctx, &src, &exec)?;          // SsaCfg borrows `src`

let pm = PassManager::on("func.func")
    .add(Canonicalize::new())
    .add(CommonSubexpressionElimination::new());
pm.run(PassCx::new(&ctx, &dialects), &mut ssa, &exec)?;   // each func.func in parallel

let text = dialects.print(&ctx, &ssa, /* generic */ false, &exec);
```

## 4. Inspect and edit IR

```rust
use mliruno::format::dialects::arith::AddI;

// every op: top-level ops and everything nested inside them, in preorder
let ops: Vec<_> = ssa.block_ops(ssa.top()).flat_map(|top| ssa.preorder(top)).collect();
for op in ops {
    if let Some(mut add) = ssa.get::<AddI>(op) {
        std::mem::swap(&mut add.lhs, &mut add.rhs);
        ssa.update(op, &add)?;                 // write back in place
    }
}
```

> Traversal lives on `SsaCfg`: `top`, `block_ops`, `preorder`, `regions`, `blocks`, `results`, `uses` …;
> see the rustdoc of `mliruno::format::SsaCfg`.

## 5. Assembly and machine code

Target dialects read and write assembly and machine code per region:

```rust
let ops = dialects.parse_asm("aarch64", &ctx, &mut ssa, region, "add x0, x1, #16\nret\n")?;
let asm = dialects.print_asm(&ctx, &ssa, region)?;
let mc  = dialects.print_mc(&ctx, &ssa, region)?;   // bytes + unresolved symbol fixups
```

## 6. Write an object file or executable

```rust
use mliruno::target::{Aarch64, ElfArch, ElfWriter, Linker, ObjectBuilder};

// Object file, streamed function by function:
let builder = ObjectBuilder::new();
let mut out = std::fs::File::create("out.o")?;
ElfWriter::new(Aarch64::new())
    .write_module(&builder, &exec, &dialects, &ctx, &ssa, ssa.top(), &mut out)?;

// Or build the format-independent Object, then link it statically:
let obj = builder.build(&exec, &dialects, &ctx, &ssa, ssa.top(), &Aarch64::new().layout())?;
let mut l = Linker::new(Aarch64::new());
l.add_object("main.o", &obj)?;
l.link(&mut std::fs::File::create("a.out")?)?;
```

Error types: `ParseError`, `PrintError`, `SsaError` (format), `PassError` (pass), `TargetError`
(target). All of them carry a message suitable for printing.
