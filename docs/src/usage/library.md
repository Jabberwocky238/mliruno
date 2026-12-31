# Using the Library

Depend on the aggregate crate only:

```toml
[dependencies]
mliruno = { version = "=0.4.0-stage.2", features = ["dialect-riscv"] }   # name the targets you need; none by default
```

Everything is reachable through the short names `mliruno::{context, format, pass, target}`.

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
use functable::MultiThreadExecutor;

let exec = MultiThreadExecutor::default();   // one thread: MultiThreadExecutor::from(NonZeroUsize::MIN)
```

The library never picks an executor itself. Pick one at your entry point and pass it down.

## 3. Parse, transform, print

```rust
use mliruno::pass::{Behaviors, Canonicalize, CommonSubexpressionElimination, PassManager};

let src = std::fs::read_to_string("input.mlir")?;
let mut ssa = dialects.parse((&exec, &ctx), &src)?;          // SsaCfg borrows `src`

let pm = PassManager::on("func.func")
    .add(Canonicalize::new())
    .add(CommonSubexpressionElimination::new());
let behaviors = Behaviors::upstream(&dialects);              // shared by every pass
pm.run(&exec, &dialects, &behaviors, &mut ssa)?;             // each func.func in parallel

let text = dialects.print((&exec, &ctx), &ssa, /* generic */ false);
```

## 4. Inspect and edit IR

```rust
use mliruno::format::dialects::arith::AddI;

// every op: top-level ops and everything nested inside them, in preorder
let ops: Vec<_> = ssa.block(ssa.top()).ops().flat_map(|top| ssa.op(top).preorder()).collect();
for op in ops {
    if let Some(mut add) = ssa.op(op).get::<AddI>() {
        std::mem::swap(&mut add.lhs, &mut add.rhs);
        ssa.op_mut(op).update(&add)?;          // write back in place
    }
}
```

> Traversal lives on the handles: `ssa.op(op)`, `ssa.value(v)`, `ssa.block(b)`, `ssa.region(r)`, and their `_mut` versions. See the
> rustdoc of `OpRef`, `ValueRef`, `BlockRef` and `RegionRef` in `mliruno::format`.

## 5. Assembly and machine code

Target dialects read and write assembly and machine code per region:

```rust
let ops = dialects.parse_asm("aarch64", &ctx, &mut ssa, region, "add x0, x1, #16\nret\n")?;
let asm = dialects.print_asm(&ctx, &ssa, region)?;
let mc  = dialects.print_mc(&ctx, &ssa, region, /* loop alignment in bytes */ 0)?;   // bytes + unresolved symbol fixups
```

## 6. Write an object file or executable

```rust
use mliruno::target::{Aarch64, AsmText, ElfObject, ElfWriter, Linker, Memory, Module, ObjectBuilder, OsFile, Target};

// Object file, written function by function:
let builder = ObjectBuilder::new();
let module = Module::new(&dialects, &ctx, &ssa, ssa.top());
ElfObject::new(ElfWriter::new(Aarch64::new()), &builder, module).emit(&mut OsFile::create("out.o")?, &exec)?;

// Assembly text, into memory:
let mut text = Memory::new();
AsmText::new(Module::new(&dialects, &ctx, &ssa, ssa.top())).emit(&mut text, &exec)?;

// Static link:
let mut l = Linker::new(Aarch64::new());
l.add_elf("out.o", std::fs::read("out.o")?)?;
l.emit(&mut OsFile::create("a.out")?, &exec)?;
```

By this point the IR must consist of machine instructions with registers assigned; run instruction selection and register
allocation first.

Error types: `ParseError`, `PrintError`, `SsaError` (format), `PassError` (pass), `TargetError`
(target). `SsaError` does not implement `std::error::Error`, so convert it before using `?` into a boxed error.
