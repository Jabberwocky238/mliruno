# mlirpass

[English](README.md) | 中文

mliruno 的 IR 变换层，依赖 `mlircontext`、`mlirformat`、`moremath` 与寄存器分配器 `unoalloc`。负责任意形态的 IR 变换。

- `Pass`：每个 pass 是一个结构体，在一个 op 上运行；`PassManager` 自身也是 `Pass`，可以嵌套。
- 原生并行：`PassManager::nest` 让内层管线跑在某类子 op 上，这些子 op 借出成独立的 IR 交给执行器并行处理，
  完成后归还。被嵌套的 op 必须与外界隔离（同 MLIR 的 `IsolatedFromAbove`）。
- 行为（`Fold`、`Branch`、`Select` 等）是 trait，按具体 op 结构体实现，静态派发。
- 内容：上游风格的变换与方言转换；llvm 方言上的 LLVM 式中端（SROA、GVN、循环优化、向量化等）；aarch64、riscv、x86-64 的选指令、调度与寄存器分配。
- 执行器：入口传任意 `functable::Executor`（`SingleThreadExecutor` / `MultiThreadExecutor`）。

x86、aarch64、riscv 的选指令、调度与寄存器分配由特性 `dialect-x86`、`dialect-aarch64`、`dialect-riscv` 开关，缺省都不开。
