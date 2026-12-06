# mliruno

[English](README.md) | 中文

mliruno 是一套借鉴 MLIR 格式的编译器基础设施，并行优先：多线程下要快于所有现有编译器。"IR 即汇编"——
同一套 op 既能读写 IR 文字，也能读写汇编和机器码。与 MLIR / LLVM 的输出没有兼容性要求。

本 crate 只做聚合导出，不含实现；各成员 crate 以短名导出：

| 路径 | crate | 作用 |
| --- | --- | --- |
| `mliruno::context` | `mlircontext` | `Context`（相对单例）、`Operation`、`Op` / `TypeTrait` / `AttrTrait` 等基础 trait 与 IR 原始数据 |
| `mliruno::format` | `mlirformat` | `SsaCfg`；IR / Asm / MC 三种模式的读写 trait；全部方言（`format::dialects::<方言>`） |
| `mliruno::pass` | `mlirpass` | `Pass` / `PassManager`，按 op 嵌套原生并行 |
| `mliruno::target` | `mlirtarget` | 目标输出容器（ELF / .o / EmitC / SPIR-V 等） |
| `mliruno::moremath` | `moremath` | 通用数学与执行器（`ThreadSingle` / `ThreadMulti`） |

crate 之间一律用精确版本依赖（`=x.y.z`）。设计以仓库根目录的 `SPEC.md` 为准。
