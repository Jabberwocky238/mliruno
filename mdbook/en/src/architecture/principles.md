# Design principles

These rules hold in every crate and every phase. They shape the APIs more than anything else, so it
helps to know them before reading the code.

## Strongly typed: undeclared is an error

Every op the program accepts is declared as a Rust struct. The declaration is the contract: name,
operands, results, regions, successors, properties and their types. Text that does not match is an
error that points at the text. There is no `allowUnknownOperations` mode and no way to keep unknown
text as is. The generic form (`"x.y"(...)`) is only another way of *writing* an op, not another kind
of op.

## No dynamic dispatch, no reflection

- No `dyn Op`, no trait objects of interfaces, no `TypeId`, `core::any`, downcast, `dlopen`.
- An **op set** is an enum. A dialect is an enum of its ops (each leaf a `Box`: two machine words); a
  registry is an enum of dialects (three machine words). Size does not grow with the largest op.
- Interfaces are ordinary traits; at the enum level a generated `match` dispatches them.
- Passes and patterns are types; sets of them are type lists (`()`, `(P, Rest)`, `BothPasses<A, B>`).
- The one choice by name at run time is the pass pipeline (`--pass-pipeline`), resolved by comparing
  against a static list of types, monomorphized at compile time.
- Plugins compose statically: an external dialect is a variant of the user's own op set, compiled in.

(mlirllvm does not depend on MLIR and is outside this rule.)

## No global state

No `static` items and as little `'static` as possible. A thread pool, a pass set, a registry are
values or types the caller owns. Even the shared segment counter for parallel IR building travels in
an `Arc` passed to forked `SSA`s.

## Parallel, deterministic

Ids are `(segment, index)` pairs. Each piece of parallel work gets its own segment, so creating ids
needs no lock and merging moves whole rows without renumbering. Every parallel path goes through a
`moremath::Executor`; with `ThreadSingle` the same code runs serially, and the output is byte for byte
the same as with `ThreadMulti`.

## Behaviour is upstream's

Expected outputs come only from the real upstream tools (MLIR/LLVM 23.1.5), committed as reference
files and compared verbatim. A test never parses its expected output with this project's own parser
to compare, never skips a case at run time by its error message, and never settles for a threshold
number. Cases that must be excluded are listed explicitly with a reason.

## Small surfaces

- Modules are private (`mod x;`, never `pub mod`); what is public is exported with `pub use`, at the
  narrowest visibility that works. The one exception is mlirformat's dialect layer
  (`mlirformat::scf`, ...).
- A crate does not re-export another crate's items, except a main crate re-exporting its own macro
  crate (`mlirformat` ↔ `mlirformat-macros`). Users name macros through the main crate only.
- Ops are built with `X { required fields, ..Default::default() }` (or default and assign), not with
  long positional `new` functions.
