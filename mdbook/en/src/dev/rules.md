# Engineering rules

Rules that hold across the repository, on top of the [design principles](../architecture/principles.md).

## Code

- No `static` items (no global variables); as little `'static` as possible.
- No `pub mod` (nor `pub(crate) mod`): modules are private, exported items go through `pub use`, at
  the narrowest visibility that works. Exception: mlirformat's dialect modules.
- A crate does not `pub use` another crate's items (except its own macro crate).
- No `macro_rules!` wrapping attribute or function-like proc macros (for example generating a family
  of `#[mlir::op]` structs). Write each definition out, or improve the proc macro.
- In a proc-macro crate, one macro per file; `lib.rs` only declares modules and the `#[proc_macro*]`
  entry points that call into them.
- Build ops with `X { required, ..Default::default() }` or `X::state(XParts { .. }, ..)`, not
  positional `new` functions.
- No unregistered ops, anywhere: no `allowUnknownOperations`, no verbatim fallback.
- An API used only by tests is the wrong architecture: remove it.

## Crates

- No new crates beyond the current set (moremath, mlircontext, mlirformat, mlirpass, mlirtarget,
  mlirllvm, the root package, and `fuzz/`).
- Deleting a directory and updating the `Cargo.toml` that names it happen in the same commit.

## Moving code

Large moves and mechanical rewrites are done by scripts in `scripts/restructure/`; the commit holds
only the script's output, so it can be replayed and reviewed.

## Working in the repository

- No git worktrees, no copies of the repository elsewhere: all changes happen in the working tree.
- Several people (and agents) work at once: stage and commit your own files in one step, never undo
  other files in bulk.
- The repository is not `rustfmt`-clean: format only files you created, not whole crates.
