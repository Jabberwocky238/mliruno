# Usage

mliruno can be used in two ways:

- **Command-line tools** — `uno-opt`, `uno-mc` and `uno-readelf`, shipped with the root crate. They mirror the
  options of `mlir-opt`, `llvm-mc` and `llvm-readelf` where that makes sense, which also makes
  side-by-side comparison easy. See [Command-line Tools](cli.md).
- **As a library** — depend on the `mliruno` crate and drive parsing, passes and output yourself. See
  [Using the Library](library.md).

## Building

```sh
git clone <repository> mliruno && cd mliruno
cargo build --release            # builds the library and the three tools
ls target/release/{uno-opt,uno-mc,uno-readelf}
```

Requirements: a recent stable Rust toolchain with edition 2024. The repository uses only `std`; there
is no `no_std` support. No environment variables are read at run time.

Always measure performance with `--release`; debug builds of the generated parsers are much slower
and are not representative.
