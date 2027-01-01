# mliruno

[English](README.md) | 中文

用 Rust 写的并行优先编译器基础设施，借鉴 MLIR：同一个 op 结构体读写 IR、汇编和机器码；每个目标都是一个方言。
自带面向 aarch64/riscv/x86-64 的 rustc 后端。

mliruno 独立于 MLIR 和 LLVM，不承诺与它们的文本、语义或输出兼容。解析、打印、每个 pass、目标文件输出都跑在同一个无锁线程池上。
还在开发中，接口会变。

**不追求单线程编译速度。** mliruno 只为多线程编译设计和调优；某项改动让单线程变慢，不算退化。任务按函数拆分，所以函数级 pass
要嵌套写成 `func.func(...)`：直接写在整个模块上的 pass 是串行跑的。

## 现状

| 目标 | 状态 |
| --- | --- |
| aarch64 Linux | 主力目标。rustc 后端能编真实 crate，release 产物和 LLVM 大致持平 |
| riscv64 / riscv32 | 有选指令、调度、寄存器分配和自带链接器；没有向量化 |
| x86-64 Linux | 能跑测试程序；一些常见 crate 还编不过 |
| macOS、Windows | 不支持（没有 Mach-O / COFF） |

aarch64 上产物耗时是 LLVM 的 0.96–0.99 倍，大输入下 `uno-opt` 比 `mlir-opt` 快 3–9 倍；见[基准测试](docs/zh-CN/src/benchmark.md)。

## 快速上手

```sh
cargo build --release --features dialect-aarch64   # uno-opt、uno-mc、uno-ld、uno-readelf
uno-opt input.mlir --canonicalize --cse
echo 'add x0, x1, #16' | uno-mc --triple=aarch64 --show-encoding
```

## 架构特性

**架构方言缺省一个都不编**：它们占了代码的大头（光 x86 就有几千条指令），用到哪个架构就点名哪个。0.3.18 起有这些特性。

| 特性 | 加上什么 |
| --- | --- |
| `dialect-x86` | `x86` 方言（含 AVX / AMX op）、`LlvmToX86`、`VectorToAmx`，x86 的调度与寄存器分配 |
| `dialect-aarch64` | `aarch64` 方言、`LlvmToAarch64`，aarch64 的窥孔、调度与寄存器分配 |
| `dialect-riscv` | `riscv` 方言（rv32 与 rv64）、`LlvmToRiscv`、`ArithToRiscv`，riscv 的调度与寄存器分配 |

```sh
cargo build --release --features dialect-riscv                  # 只要一个
cargo build --release --features dialect-x86,dialect-aarch64    # 要两个
cargo build --release --all-features                            # 全要，很占内存
```

```toml
[dependencies]
mliruno = { version = "=0.4.0-stage.6", default-features = false, features = ["dialect-riscv"] }   # default-features = false：不带 mimalloc
```

- 一个都不开时，其余方言（`arith`、`llvm`、`arm`、`gpu` 等）和它们的 pass 都在，`uno-ld`、`uno-readelf` 仍认所有架构。
- `LoopVectorize`、`SlpVectorize` 要开 `dialect-x86` 或 `dialect-aarch64`。
- 报找不到 `dialects::x86`、`LlvmToX86` 之类，不认识某个 pass，或不支持某个 `--triple`，多半是没开对应的特性。
- 某个架构的测试只在开了它的特性时才跑；全跑用 `cargo test --workspace --all-features`。
- `mlirformat`、`mlirpass`、`mlirtarget` 也各有这三个特性。rustc 后端三个全开。

## 文档

- [文档](https://jabberwocky238.github.io/mliruno/zh-CN/)（[English](https://jabberwocky238.github.io/mliruno/)、[源文件](docs/zh-CN/src/SUMMARY.md)）：设计、[使用](docs/zh-CN/src/usage/overview.md)
  （命令行工具、库、rustc 后端）与扩展。构建：`mdbook build docs/zh-CN`。
- [基准测试](docs/zh-CN/src/benchmark.md)：数字、方法与复现步骤。
- [SPEC.md](SPEC.md)：设计以它为准，第 12 章是待办和已知缺口。

## 许可证

Apache 2.0 加 UNO 例外（条款与 LLVM 例外相同）：mliruno 的代码随编译进入你的产物时，不要求附带许可证或署名。见 [LICENSE](LICENSE)。
`crates/unoalloc` 派生自上游代码，仍是 Apache 2.0 加 LLVM 例外，见[它的 LICENSE](crates/unoalloc/LICENSE)。
