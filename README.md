# mliruno

English | [中文](README.zh-CN.md)

A parallel-first compiler infrastructure in Rust, inspired by MLIR: one op struct reads and writes IR, assembly and
machine code; every target is a dialect. Includes a rustc backend for aarch64/riscv/x86-64.

mliruno is independent of MLIR and LLVM and does not promise to match their text, semantics or output. Parsing, printing,
every pass and object emission run on one lock-free thread pool. It is under development and its interfaces change.

## Status

| target | status |
| --- | --- |
| aarch64 Linux | Main target. The rustc backend compiles real crates; release code runs about as fast as LLVM's |
| riscv64 / riscv32 | Instruction selection, scheduling, register allocation, own linker; no vectorization |
| x86-64 Linux | Runs the test programs; several common crates do not compile yet |
| macOS, Windows | Not supported (no Mach-O / COFF writer) |

On aarch64, generated code takes 0.96–0.99× LLVM's time and `uno-opt` is 3–9× faster than `mlir-opt` on large inputs;
see [Benchmarks](docs/src/benchmark.md).

## Quick start

```sh
cargo build --release          # uno-opt, uno-mc, uno-ld, uno-readelf (a first build needs a lot of memory)
uno-opt input.mlir --canonicalize --cse
echo 'add x0, x1, #16' | uno-mc --triple=aarch64 --show-encoding
```

## Documentation

- [Book](https://jabberwocky238.github.io/mliruno/) ([中文](https://jabberwocky238.github.io/mliruno/zh-CN/), [source](docs/src/SUMMARY.md)): design, [usage](docs/src/usage/overview.md)
  (tools, library, rustc backend) and extending mliruno. Build it with `mdbook build docs`.
- [Benchmarks](docs/src/benchmark.md): numbers, method and steps to reproduce.
- [SPEC.md](SPEC.md) (Chinese): the authoritative design; chapter 12 lists open work.

## License

Apache 2.0 with the UNO exception (same terms as the LLVM exception): code of mliruno that ends up in what you compile
carries no license or attribution duty. See [LICENSE](LICENSE). `crates/unoalloc` derives from upstream code and stays under
Apache 2.0 with the LLVM exception; see [its LICENSE](crates/unoalloc/LICENSE).
