# moremath: numbers and executors

moremath is the bottom of the dependency graph. It has two jobs.

## Numbers beyond the standard library

`bf16`, `f16`, `tf32`, `u1` / `u4` / `i4`: bit patterns, IEEE rounding and conversions, `no_std`.
mlirformat's `ApInt` / `ApFloat` and constant folding build on them.

## Executors

Every parallel path in the workspace goes through one trait:

```rust
pub trait Executor {
    /// How many tasks it may run at once.
    fn threads(&self) -> usize;

    /// Runs `tasks`, borrowing the executor for `'x` only.
    fn execute<'x, 't, E: Execute<'t>>(&'x self, tasks: Vec<E>) -> Vec<E::Output>;
}
```

| Executor | Behaviour |
|---|---|
| `ThreadSingle` | runs tasks in order on the calling thread; available without `std` |
| `ThreadMulti` | a thread pool (`std`); `ThreadMulti::from(1)` starts no thread |

Code takes `X: Executor` as a parameter instead of spawning threads itself, so the caller decides —
one pool for parsing, passes and printing, or a single thread for a JIT compiling one function. The
output is the same either way.

## Macros

`moremath-macros` is moremath's own macro crate (`moremath::bit!`, ...), re-exported by moremath and
used only through it.
