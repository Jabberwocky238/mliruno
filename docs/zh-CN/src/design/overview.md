# 设计

这一部分逐层介绍 mliruno。crate 之间严格分层：

```text
            moremath            数值类型、支配树
               │
           mlircontext          Context、Operation、Op/TypeTrait/AttrTrait、id、原始类型/属性
               │
           mlirformat           SsaCfg、IR/Asm/MC trait、#[mlir::op]、全部方言
             ┌─┴─┐
      mlirpass   mlirtarget     变换、代码生成  |  容器（ELF、链接器、JIT）
             └─┬─┘
            mliruno             只做导出；附带 uno-opt / uno-mc / uno-ld / uno-readelf
```

| crate | 依赖 |
| --- | --- |
| `moremath` | — |
| `mlircontext` | `moremath` |
| `mlirformat` | `mlircontext`、`moremath`、`functable` |
| `unoalloc` | —（寄存器分配器，fork 自 regalloc2；不导出） |
| `mlirpass` | `mlirformat`、`mlircontext`、`moremath`、`unoalloc`、`functable` |
| `mlirtarget` | `mlirformat`、`mlircontext`、`moremath`、`functable`（**不**依赖 `mlirpass`） |
| `mliruno` | 除 `unoalloc` 外的以上各 crate；命令行工具另用 `functable` |

`functable` 是仓库外的库，提供执行器与函数指针表。其他第三方依赖没有列出。

`mlirpass` 与 `mlirtarget` 同层：目标层只负责排布和写出格式层已经编好的内容。为目标做准备的 pass
（寄存器分配、指令调度、块布局）属于 `mlirpass`。

## 根包

`mliruno` 不含实现，只把每个成员 crate 整体以短名导出：

```rust
pub use mlircontext as context;
pub use mlirformat as format;
pub use mlirpass as pass;
pub use mlirtarget as target;
pub use moremath;
```

使用方写 `mliruno::format::SsaCfg`、`mliruno::pass::Canonicalize` 等。

## rustc 后端

`exts/rustc_codegen_mliruno` 不在这张图里：它是独立 workspace，需要 nightly Rust。rustc 负责解析、类型检查和单态化；后端从 MIR 直接建
`llvm` 方言的 op，跑 `mlirpass` 的中端和代码生成 pass，再用 `mlirtarget` 写出 `.o`。主力目标是 aarch64 Linux。

## 版本

crate 之间的所有依赖——包括主包与它自己的 `-macros` 子 crate——都是精确的发布版本（`foo = "=x.y.z"`），
不用 `path =`，也不用 `workspace = true`。本地开发时由根 `Cargo.toml` 的 `[patch.crates-io]` 指向 `crates/`。

## 各章

- [IR：SsaCfg 与 Operation](ir.md)——所有分析与变换共用的唯一容器。
- [三种模式与 op 宏](modes.md)——从一个结构体得到 IR 文字、汇编、机器码。
- [地址与控制流](control-flow.md)——fixup、显式边、寄存器跨块。
- [Pass 与行为](passes.md)——嵌套并行的 pass 管理器、行为、访存。
- [目标输出与链接](target.md)——目标文件模型、流式 ELF 写出、静态链接器、JIT。
