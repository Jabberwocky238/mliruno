# mliruno

[English](README.md) | 中文

mliruno 是用 Rust 写的编译器基础设施，格式和思路借鉴 MLIR，但是独立项目，不承诺与 MLIR / LLVM 的文本、语义或输出兼容。两个出发点：

- **IR 就是汇编**：同一个 op 结构体既能读写 IR 文字，也能读写汇编和机器码。每个目标是一个方言，高层方言直接转换过去，不必绕道 llvm。
- **并行优先**：解析、打印、每个 pass、目标文件输出都跑在同一个线程池上，不用锁。目标是多线程下快于所有现有编译器。

还在开发中，接口会变。

## 现在能做什么

| 目标 | 状态 |
| --- | --- |
| aarch64 Linux | 主力目标。rustc 后端能编真实的 crate，release 产物和 LLVM 大致持平（见下） |
| riscv64 / riscv32 | 有选指令、调度、寄存器分配和自带的链接器；没有向量化 |
| x86-64 Linux | 能跑测试程序；一些常见 crate 还编不过，缺部分内建函数和线程局部变量 |
| macOS、Windows | 不支持：没有 Mach-O 和 COFF |

还没有：DWARF 调试信息、动态链接与 PIE、SPIR-V。panic 展开已实现，缺省关闭。

## 速度

aarch64，2026-12-16 测：

| | 对 LLVM / mlir-opt |
| --- | --- |
| 产物速度（release，57 项的几何平均） | 耗时是 LLVM 的 0.96–0.99 倍，即大致持平；最差的 regex 慢 54% |
| 编译 21 个 crate | 耗时是 LLVM 的 1.03 倍（release）、1.1–1.3 倍（debug） |
| `uno-opt` 处理 41 MiB 的 MLIR | 比 `mlir-opt` 快 3–9 倍；很小的输入因为启动慢，反而略慢 |

完整数字、方法和复现步骤见 [BENCHMARK.zh-CN.md](BENCHMARK.zh-CN.md)。

## 试一试

构建命令行工具（需要 Rust 2024 edition）：

```sh
cargo build --release          # target/release/uno-opt、uno-mc、uno-ld、uno-readelf
```

`mlirformat` 有七千多个 op，第一次构建要占很多内存（实测整个后端一起编，峰值 26 GB）。

跑 pass：

```sh
uno-opt input.mlir --canonicalize --cse
uno-opt input.mlir --pass-pipeline='builtin.module(func.func(canonicalize,cse))'
```

汇编与反汇编：

```sh
echo 'add x0, x1, #16' | uno-mc --triple=aarch64 --show-encoding
echo '0x20 0x40 0x00 0x91' | uno-mc --triple=aarch64 --disassemble
```

用 mliruno 编 Rust（要 nightly 和 `rustc-dev` 组件）：

```sh
cd exts/rustc_codegen_mliruno && cargo build --release
rustc +nightly -Zcodegen-backend=target/release/librustc_codegen_mliruno.dylib \
    --target aarch64-unknown-linux-gnu -O --emit=obj --crate-type=lib foo.rs
```

（Linux 上是 `.so`。）

## 结构

使用方只依赖 `mliruno` 一个包。它自己没有代码，只把各成员以短名导出：

| 路径 | crate | 作用 |
| --- | --- | --- |
| `mliruno::context` | [`mlircontext`](crates/mlircontext/README.zh-CN.md) | `Context`、`Operation`、类型与属性的原始数据、基础 trait |
| `mliruno::format` | [`mlirformat`](crates/mlirformat/README.zh-CN.md) | `SsaCfg`；IR / 汇编 / 机器码的读写；全部方言；op 定义宏 `#[mlir::op]` |
| `mliruno::pass` | [`mlirpass`](crates/mlirpass/README.zh-CN.md) | pass 与方言转换、中端优化、选指令、寄存器分配 |
| `mliruno::target` | [`mlirtarget`](crates/mlirtarget/README.zh-CN.md) | ELF 目标文件、链接器、汇编文本、JIT |
| `mliruno::moremath` | [`moremath`](crates/moremath/README.zh-CN.md) | 标准库之外的数值类型、执行器 `ThreadSingle` / `ThreadMulti` |

另有 [`unoalloc`](crates/unoalloc/README.md)（寄存器分配器，fork 自 regalloc2，只给 `mlirpass` 用）和
`exts/rustc_codegen_mliruno`（rustc 后端，独立 workspace）。crate 之间用精确版本依赖（`=x.y.z`）。

设计以 [SPEC.md](SPEC.md) 为准，待办和已知缺口在它的第 12 章。
