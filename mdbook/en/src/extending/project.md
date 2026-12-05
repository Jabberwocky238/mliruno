# Setting up an extension crate

An extension is an ordinary Cargo project **outside** mliruno's workspace that depends on published
versions from crates.io.

```toml
[package]
name = "my-extension"
version = "0.1.0"
edition = "2021"

[dependencies]
mliruno = { version = "=0.1.1", default-features = false, features = ["std", "dialect.llvm"] }
mlircontext = "=0.1.7"
moremath = { version = "=0.2.3", features = ["std"] }

# not a member of any enclosing workspace
[workspace]
```

- **Pin exact versions** (`=x.y.z`). mliruno's crates move their patch number for changes that are
  not compatible; you upgrade explicitly and adapt in that change.
- **One copy of each.** Your crate, mlirformat and mlirpass must agree on one mlircontext and one
  mlirformat, since `SSA<O>` passes between them in memory. Take the versions mliruno's published
  manifest uses.
- **Features select upstream.** `dialect.<name>` turns an upstream dialect on (and the dialects it
  depends on); `target.<cpu>` a CPU backend of mlirllvm. Turn on only what your program needs: a
  dialect that is off is not in `#[mlirformat::mlir::upstream]`'s registry and its passes are not built.
- **Macros through the main crate.** Write `mlirformat::mlir::op` (or `mliruno::format::mlir::op`), never
  depend on `mlirformat-macros` yourself.

> *In progress:* the published `mliruno` 0.1.0 still has the old architecture; the extension API
> described here comes with the next published versions (mliruno 0.1.1, mlirpass 0.16.1,
> mlirllvm 0.1.1). mlircontext 0.1.7 and mlirformat 0.13.5 are already out.

## Layout

A layout that grows well, following mliruno's own (one op per file, one dialect per directory):

```text
my-extension/
├── Cargo.toml          # own [workspace]
├── src/
│   ├── main.rs         # the driver
│   ├── registry.rs     # #[mlir::registry] enum Ops
│   ├── dialect/        # mod.rs: #[mlir::dialect]; one file per op
│   ├── rewrites/       # DialectRewrites, folds, canonicalization patterns
│   ├── passes/         # one file per pass
│   └── backend/        # mlirllvm Plugin: intrinsics, LLVM passes
└── tests/              # expected outputs from reference tools, never from yourself
```
