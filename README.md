# mliruno

English | [中文](README.zh-CN.md)

mliruno is a compiler infrastructure written in Rust. It borrows its format and ideas from MLIR but is an independent
project: it does not promise to match the text, semantics or output of MLIR or LLVM. Two ideas drive it:

- **IR is assembly.** One op struct reads and writes IR text, assembly and machine code. Every target is a dialect, and
  high-level dialects convert straight to it instead of going through `llvm`.
- **Parallel first.** Parsing, printing, every pass and object emission run on one thread pool, without locks. The goal is to
  beat every existing compiler when running multi-threaded.

It is under development and its interfaces change.

## What works today

| target | status |
| --- | --- |
| aarch64 Linux | The main target. The rustc backend compiles real crates, and release code runs about as fast as LLVM's (see below) |
| riscv64 / riscv32 | Instruction selection, scheduling, register allocation and our own linker; no vectorization |
| x86-64 Linux | Runs the test programs; several common crates do not compile yet (missing intrinsics and thread-locals) |
| macOS, Windows | Not supported: there is no Mach-O or COFF writer |

Not there yet: DWARF debug info, dynamic linking and PIE, SPIR-V. Panic unwinding is implemented but off by default.

## Speed

aarch64, measured 2026-12-16:

| | against LLVM / mlir-opt |
| --- | --- |
| Generated code (release, geometric mean of 57 items) | 0.96–0.99× the time, i.e. about the same; the worst, regex, is 54% slower |
| Compiling 21 crates | 1.03× the time in release, 1.1–1.3× in debug |
| `uno-opt` on 41 MiB of MLIR | 3–9× faster than `mlir-opt`; slightly slower on very small inputs because it starts slowly |

Full numbers, method and steps to reproduce: [BENCHMARK.md](BENCHMARK.md).

## Try it

Build the command-line tools (needs the Rust 2024 edition):

```sh
cargo build --release          # target/release/uno-opt, uno-mc, uno-ld, uno-readelf
```

`mlirformat` defines more than seven thousand ops, so a first build needs a lot of memory (building the whole rustc backend
peaked at 26 GB).

Run passes:

```sh
uno-opt input.mlir --canonicalize --cse
uno-opt input.mlir --pass-pipeline='builtin.module(func.func(canonicalize,cse))'
```

Assemble and disassemble:

```sh
echo 'add x0, x1, #16' | uno-mc --triple=aarch64 --show-encoding
echo '0x20 0x40 0x00 0x91' | uno-mc --triple=aarch64 --disassemble
```

Compile Rust with mliruno (needs nightly and the `rustc-dev` component):

```sh
cd exts/rustc_codegen_mliruno && cargo build --release
rustc +nightly -Zcodegen-backend=target/release/librustc_codegen_mliruno.dylib \
    --target aarch64-unknown-linux-gnu -O --emit=obj --crate-type=lib foo.rs
```

(The library ends in `.so` on Linux.)

## Layout

Users depend on the single crate `mliruno`. It has no code of its own and re-exports its members under short names:

| path | crate | purpose |
| --- | --- | --- |
| `mliruno::context` | [`mlircontext`](crates/mlircontext/README.md) | `Context`, `Operation`, raw types and attributes, base traits |
| `mliruno::format` | [`mlirformat`](crates/mlirformat/README.md) | `SsaCfg`; reading and writing IR, assembly and machine code; all dialects; the op macro `#[mlir::op]` |
| `mliruno::pass` | [`mlirpass`](crates/mlirpass/README.md) | passes and dialect conversions, mid-end optimization, instruction selection, register allocation |
| `mliruno::target` | [`mlirtarget`](crates/mlirtarget/README.md) | ELF objects, linker, assembly text, JIT |
| `mliruno::moremath` | [`moremath`](crates/moremath/README.md) | number types beyond the standard library; the executors `ThreadSingle` / `ThreadMulti` |

There is also [`unoalloc`](crates/unoalloc/README.md) (the register allocator, a fork of regalloc2, used only by `mlirpass`)
and `exts/rustc_codegen_mliruno` (the rustc backend, a separate workspace). Crates depend on each other by exact version (`=x.y.z`).

[SPEC.md](SPEC.md) (in Chinese) is the authority on design; its chapter 12 lists open work and known gaps.
