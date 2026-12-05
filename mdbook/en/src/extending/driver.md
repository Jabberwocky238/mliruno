# Your own driver

The `mliruno` binary runs on mliruno's registry and pass set, fixed at its compile time. An extension
therefore ships **its own driver**: a `main` that parses with its registry, runs its pass set and
writes its output. It is a few dozen lines.

```rust
use moremath::{Executor, ThreadMulti};

type All = mlirpass::BothPasses<mlirpass::Transforms, Mine>;

fn compile(src: &str, pipeline: &str, threads: usize) -> Result<String, Box<dyn std::error::Error>> {
    let pool = ThreadMulti::from(threads);                   // one pool for everything
    let (mut ssa, aliases) = mlirformat::parse::<Ops>(src)?;
    mlirformat::verify(&ssa)?;
    let pm = mlirpass::parse::<Ops, ThreadMulti, All, mlirpass::NoVerify>(pipeline)?;
    let module = ssa.block_ops(ssa.top()).next().ok_or("empty input")?; // the top-level builtin.module
    pm.run(&mut ssa, module, &pool)?;
    Ok(mlirformat::print(&ssa, &aliases, false)?)
}
```

Conventions worth keeping from the upstream tools:

- Accept `mlir-opt`'s flags where they apply (`--pass-pipeline`, `-o`, `-`, `--mlir-disable-threading`),
  so scripts and tests written for `mlir-opt` keep working.
- One executor for parsing, passes and printing; `--mlir-disable-threading` means `ThreadMulti::from(1)`.
- Errors exit with status 1 and a message, never a panic.

The front end — C in the [case study](riscvc.md) — is yours too: it builds an `SSA<Ops>` directly
(`ssa.create(..)` with `X::state(XParts { .. }, ..)`), or prints MLIR text for `parse`.
