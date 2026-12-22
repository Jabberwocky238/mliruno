# 简介

**mliruno** 是用 Rust 写的并行优先的编译器基础设施。它借鉴了 [MLIR](https://mlir.llvm.org/) 的文本格式和分层思路——
operation、region、block、方言、属性、类型——但它是独立项目：

- **并行优先。** 所有解析、翻译和 pass 都接收执行器。单线程速度不是目标；开多线程时，mliruno 要快过所有现有编译器。
- **IR 就是汇编。** 同一个 op 结构体读写三种表示：IR 文字、汇编、机器码。`aarch64.add_imm` 这样的目标指令也只是一个 op。
- **不承诺兼容。** mliruno 不追求与 `mlir-opt`、`opt`、`clang` 的文本、语义或输出一致。上游工具用来对照和测性能，
  不作为正确性的定义。

## 包含什么

| 路径 | crate | 用途 |
| --- | --- | --- |
| `mliruno::context` | `mlircontext` | `Context`、`Operation`、基础 trait `Op` / `TypeTrait` / `AttrTrait`、IR 原始数据 |
| `mliruno::format` | `mlirformat` | `SsaCfg`、IR / Asm / MC 读写 trait、`#[mlir::op]` 宏、全部方言 |
| `mliruno::pass` | `mlirpass` | `Pass`、`PassManager`、行为（折叠、改写规则……）、变换与转换、优化、选指令、寄存器分配 |
| `mliruno::target` | `mlirtarget` | 目标文件模型、ELF 写出、静态链接器、汇编文本、JIT |
| `mliruno::moremath` | `moremath` | 额外数值类型（bf16、f16、tf32、i4……）与支配树；执行器在 `functable` |

根包附带四个命令行工具：`uno-opt`（对应 `mlir-opt`）、`uno-mc`（对应 `llvm-mc`）、`uno-ld`（对应 `ld.lld`，静态链接）、
`uno-readelf`（对应 `llvm-readelf`）。`exts/rustc_codegen_mliruno` 是 rustc 后端，用 mliruno 代替 LLVM 编译 Rust crate。

## 怎么读这本书

- [设计哲学](philosophy.md) 讲 mliruno *为什么*是现在这个样子。建议先读，其他地方的大部分规则都由它推出。
- [设计](design/overview.md) 逐层介绍：IR 容器、三种模式、控制流与 fixup、pass、目标输出。
- [使用](usage/overview.md) 介绍命令行工具和库接口。
- [扩展 mliruno](extending/overview.md) 是多数读者最需要的部分：怎样添加自己的 op、方言、行为、pass 和目标——
  尤其是在**你自己的 crate** 里做，而不 fork mliruno。

仓库根目录的 `SPEC.md` 是权威规范。本书与 `SPEC.md` 不一致时以 `SPEC.md` 为准，并应修正本书。
