# mliruno

English | [中文](README.zh-CN.md)

A parallel-first compiler infrastructure in Rust, inspired by MLIR: one op struct reads and writes IR, assembly and
machine code; every target is a dialect. Includes a rustc backend for aarch64/riscv/x86-64.

mliruno is independent of MLIR and LLVM and does not promise to match their text, semantics or output. Parsing, printing,
every pass and object emission run on one lock-free thread pool. It is under development and its interfaces change.

**Single-threaded compile speed is not a goal.** mliruno is designed and tuned for multi-threaded compilation only; a change
that is slower on one thread is not treated as a regression. Work is split by function, so nest function passes as
`func.func(...)`: a pass placed directly on the module runs serially.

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
cargo build --release --features dialect-aarch64   # uno-opt, uno-mc, uno-ld, uno-readelf
uno-opt input.mlir --canonicalize --cse
echo 'add x0, x1, #16' | uno-mc --triple=aarch64 --show-encoding
```

## Target features

**No target dialect is built by default**: they are most of the code (x86 alone has thousands of instructions), so name the
targets you need. The features exist since 0.3.18.

| feature | what it adds |
| --- | --- |
| `dialect-x86` | `x86` dialect (including AVX / AMX ops), `LlvmToX86`, `VectorToAmx`, x86 scheduling and register allocation |
| `dialect-aarch64` | `aarch64` dialect, `LlvmToAarch64`, aarch64 peephole, scheduling and register allocation |
| `dialect-riscv` | `riscv` dialect (rv32 and rv64), `LlvmToRiscv`, `ArithToRiscv`, riscv scheduling and register allocation |

```sh
cargo build --release --features dialect-riscv                  # one target
cargo build --release --features dialect-x86,dialect-aarch64    # two
cargo build --release --all-features                            # everything; needs a lot of memory
```

```toml
[dependencies]
mliruno = { version = "=0.4.0-stage.6", default-features = false, features = ["dialect-riscv"] }   # default-features = false: no mimalloc
```

- Without any of them you still get all other dialects (`arith`, `llvm`, `arm`, `gpu`, ...), their passes, and `uno-ld` /
  `uno-readelf` for every architecture.
- `LoopVectorize` and `SlpVectorize` need `dialect-x86` or `dialect-aarch64`.
- A missing type or module such as `dialects::x86` or `LlvmToX86`, an unknown pass or an unsupported `--triple` usually means the
  feature is off.
- Tests of a target only run with its feature on; use `cargo test --workspace --all-features` for all of them.
- `mlirformat`, `mlirpass` and `mlirtarget` have the same three features. The rustc backend turns all of them on.

## Documentation

- [Book](https://jabberwocky238.github.io/mliruno/) ([中文](https://jabberwocky238.github.io/mliruno/zh-CN/), [source](docs/src/SUMMARY.md)): design, [usage](docs/src/usage/overview.md)
  (tools, library, rustc backend) and extending mliruno. Build it with `mdbook build docs`.
- [Benchmarks](docs/src/benchmark.md): numbers, method and steps to reproduce.
- [SPEC.md](SPEC.md) (Chinese): the authoritative design; chapter 12 lists open work.

## License

Apache 2.0 with the UNO exception (same terms as the LLVM exception): code of mliruno that ends up in what you compile
carries no license or attribution duty. See [LICENSE](LICENSE). `crates/unoalloc` derives from upstream code and stays under
Apache 2.0 with the LLVM exception; see [its LICENSE](crates/unoalloc/LICENSE).
