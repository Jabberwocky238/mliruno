# unoalloc

The register allocator of mliruno: a fork of [regalloc2](https://github.com/bytecodealliance/regalloc2) 0.15.2
(Bytecode Alliance), itself derived from IonMonkey's backtracking allocator. Only `mlirpass` uses it.

- Two algorithms: `Ion` (default, better code) and `Fastalloc`.
- What changed: the splitting strategy, and a large cleanup — the fuzzing harnesses, serialization and unused features of upstream are gone.
- Direction: a generic allocator, with the number, width and classes of registers decided at run time.

The algorithm is described in upstream's [design overview](https://github.com/bytecodealliance/regalloc2/tree/main/doc); it does not cover our changes.

## License

Apache 2.0 with LLVM Exception, as upstream; see `LICENSE`. Parts derive from regalloc.rs, under the same license.
