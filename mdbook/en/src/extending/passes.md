# Passes and pass sets

A pass is a type implementing `mlirpass::Pass`, generic over the op set `O` and executor `X`; its
bounds say what it needs.

```rust
use mlircontext::{Contains, Error, OpId, SSA};
use mlirpass::{Options, Pass};
use moremath::Executor;

/// `xuantie-select`: arith patterns into XuanTie instructions
pub struct XuantieSelect;

impl<'a, O, X> Pass<'a, O, X> for XuantieSelect
where
    O: mlirformat::Registry<'a> + Contains<Mula<'a>> + Contains<arith::Addi<'a>> + Contains<arith::Muli<'a>>,
    X: Executor + Sync,
{
    const NAME: &'static str = "xuantie-select";
    const ANCHOR: Option<&'static str> = Some("func.func");
    const OPTIONS: &'static [&'static str] = &["mac", "condmov"];

    fn run(ssa: &mut SSA<'a, O>, op: OpId, o: &Options<'_>, _: &X) -> Result<(), Error> {
        let mac = o.flag("mac", true)?;
        // build a Selection of the pattern set and apply_greedily on `op`
        Ok(())
    }
}
```

- `NAME` is what `--pass-pipeline` names; `OPTIONS` the options it accepts (`xuantie-select{mac=false}`).
- `ANCHOR` the op it runs on; a pass on an isolated op can run per function in parallel.
- Read typed ops with `ssa.get::<T>(op)`; read groups with generated accessors (`Mula::acc(&ssa, op)`).

## Pass sets

```rust
type Mine = (XuantieSelect, (XuantieLegalize, ()));
type All = mlirpass::BothPasses<mlirpass::Transforms, Mine>;

mlirpass::check_unique::<Ops, X, All>()?;   // names are unique across the set
let pm = mlirpass::parse::<Ops, X, All, mlirpass::NoVerify>(
    "builtin.module(func.func(canonicalize,xuantie-select,cse))")?;
pm.run(&mut ssa, module, &x)?;
```

Sets are type lists, so how you nest or order them does not change the result. Add upstream's
dialect-specific passes the same way, by naming their types.

## Checking after each pass

The fourth parameter of `parse` / `PassManager` is the check run after each pass (`trait Verify`):
`NoVerify`, or your own type that calls `mlirformat::verify`.

## Parallel passes

A pass anchored on an isolated op can work per function: `SSA::lend` takes the op out into its own
`SSA`, a task on `x` changes it, `unlend` puts it back with every id unchanged. The output must be
byte for byte the serial one — test both `ThreadSingle` and `ThreadMulti`.
