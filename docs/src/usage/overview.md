# Usage

mliruno can be used in three ways:

- **Command-line tools** — `uno-opt`, `uno-mc`, `uno-ld` and `uno-readelf`, shipped with the root crate. They mirror the
  options of `mlir-opt`, `llvm-mc`, `ld.lld` and `llvm-readelf` where that makes sense, which also makes
  side-by-side comparison easy. See [Command-line Tools](cli.md).
- **As a library** — depend on the `mliruno` crate and drive parsing, passes and output yourself. See
  [Using the Library](library.md).
- **As a rustc backend** — compile Rust crates through mliruno; see below.

## Building

```sh
git clone <repository> mliruno && cd mliruno
cargo build --release --features dialect-aarch64    # the library and the four tools, with one target
ls target/release/{uno-opt,uno-mc,uno-ld,uno-readelf}
```

No target dialect is built by default. Name the ones you need with `--features dialect-x86,dialect-aarch64,dialect-riscv`, or use
`--all-features`; without the feature, that target's dialect, passes and `--triple` are missing.

Requirements: a recent stable Rust toolchain with edition 2024. `mlirformat` defines more than seven thousand ops, so a build needs
a lot of memory; building the whole rustc backend peaked at 26 GB.

Always measure performance with `--release`; debug builds of the generated parsers are much slower
and are not representative.

## The rustc backend

Needs nightly Rust with the `rustc-dev` component (its `rust-toolchain.toml` asks for it).

```sh
cd exts/rustc_codegen_mliruno && cargo build --release
rustc +nightly -Zcodegen-backend=target/release/librustc_codegen_mliruno.dylib \
    --target aarch64-unknown-linux-gnu -O --emit=obj --crate-type=lib foo.rs     # .so on Linux
```

aarch64 Linux is the main target; riscv works; on x86-64 several common crates do not compile yet. Unwinding is off by default
(`MLIRUNO_UNWIND=1` turns it on), so a panic aborts the program.
