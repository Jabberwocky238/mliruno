# 上游还是插件？

要加任何东西，先问一句：**它在上游 MLIR / LLVM 23.1.5 里吗？**

- **在**：它属于 mliruno 本身（mlirformat、mlirpass、mlirtarget、mlirllvm），和那里的其他东西一样对照上游工具核对。
- **不在**：它是**扩展**，放在**你自己的** crate 里，mliruno 从不点名它。厂商指令集扩展（平头哥玄铁 `XThead*`）、
  加速器方言、公司自己的 pass、C 前端，都是扩展。

例如玄铁的 `XThead*` 扩展不属于上游 MLIR：MLIR 没有 xthead 方言（唯一与 RISC-V 相关的方言 `vcix` 是 SiFive 的
向量协处理器接口）。所以[案例](riscvc.md)在自己的 crate 里声明 `xuantie` 方言和 pass，再与 mliruno 的组合。

## 静态组合，不加载插件

没有 `dlopen`，没有运行时注册表，没有 `Plugin::register`。扩展是**编译进去**的：

| 层 | 你在自己的 crate 里写什么 | 怎样接入 mliruno |
|---|---|---|
| op | 带 `#[mlir::op]` 的结构体 | — |
| 方言 | `#[mlir::dialect("ns", ops = [..])]` enum | 成为你的注册表的一个变体 |
| 注册表 | `#[mlir::registry]` enum，加上 `#[mlirformat::mlir::upstream]` | 它**就是**一切运行于其上的 `O` |
| op 是什么 | `impl BranchOpInterface for MyOp` 等（mlirformat 的 trait） | 列进方言的 `interfaces = [..]` |
| fold、canonicalize | `impl DialectRewrites<'a, O> for MyDialect`（mlirpass 的 trait） | `canonicalize` 经注册表取到 |
| pattern | `impl Pattern<'a, O>` | 在你的 pass 里、`apply_greedily` |
| pass | `impl Pass<'a, O, X>` | `BothPasses<mlirpass::Transforms, Mine>` |
| 驱动程序 | 你自己的 `main` | 用你的注册表解析、跑你的 pass 集合 |
| LLVM IR 一侧 | mlirllvm 的 `Plugin`：intrinsic、LLVM pass | `Registry::load(&MyPlugin)` |

上游的一切——解析器、打印器、校验器、通用 pass、导出器——在你的注册表上照常工作。需要你的某个 op 的 pass 写
`O: Contains<MyOp>`；没有你的方言的注册表编译不过它。

## mliruno 可以为你增加什么

有时扩展需要一个 mliruno 没有的钩子。这时 mliruno 增加的是**通用的扩展点**（对任何扩展都有用，形状仿照上游），
而不是扩展本身。例如生成 mlirllvm 后端不认识的指令是通用需求（上游的答案是 `.insn`）；玄铁的具体指令仍留在扩展
crate 里。

本部分其余章节按你实际编写的顺序逐层介绍。
