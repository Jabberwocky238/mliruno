# 简介

[English](../introduction.html)

**mliruno** 是用 Rust 写的 MLIR：读写 MLIR 文本、表示与校验 IR、运行 pass 与模式改写、把 IR 导出成
LLVM IR / SPIR-V / GLSL / GPU 机器码，以及从 LLVM IR 生成 CPU 机器码和目标文件。

行为参照是 **MLIR / LLVM 23.1.5**（llvm-project `llvmorg-23.1.5`）：文本格式、各方言的汇编格式、每个
pass 的输出，都与上游 `mlir-opt` / `opt` / `llvm-mc` 的输出逐字节核对。参照输出由真实的上游工具生成后
提交进仓库，不手改。

## 它和上游 MLIR 的不同

- **强类型。** 每个 op 都是一个 Rust 结构体，由 `#[mlir::op]` 声明。文本与声明对不上就报错；没有
  `allow-unregistered-dialect`，也没有把未知文本原样保留的兜底。
- **没有动态派发和反射。** 没有 `dyn Op`、`TypeId`、`Any`、downcast，没有运行时注册表，没有 dlopen 插件。
  一个程序认识哪些 op，由它的 **op 集合**（一个 enum）在编译期决定；pass 用到集合里没有的 op 就编译不过。
- **没有全局状态。** 不用 `static` 变量；上下文都是调用方持有的值或类型参数。
- **原生并行。** IR 的 id 按段分配，读、写、pass 都可以拆给 [moremath](crates/moremath.md) 的执行器并行跑，
  结果与单线程逐字节一致。
- **`no_std` + `alloc`。** 核心 crate 关掉 `std` feature 后都能在无标准库的目标上构建。

## 本书的结构

- [上手](getting-started.md)：构建、命令行、作为库使用。
- [架构](architecture/overview.md)：crate 的分工、依赖方向，以及贯穿全局的设计原则。
- [各 crate](crates/mlircontext.md)：逐个介绍 mlircontext、mlirformat、mlirpass、mlirtarget、mlirllvm、moremath。
- [从外部扩展 mliruno](extending/overview.md)：本书的重点——不改 mliruno，集成上游 MLIR 没有的东西（厂商指令集、自己的方言、pass、后端）。
- [开发](dev/testing.md)：测试、验收、版本与工程规则。

> 项目仍在演进中（见仓库根目录的 `SPEC.md`）。本书描述的是第四阶段（mlircontext）之后的架构；标注
> “进行中”的地方，代码可能还没有完全到位。
