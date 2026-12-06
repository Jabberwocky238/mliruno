# mlirpass

[English](README.md) | 中文

mliruno 的 IR 变换层，依赖 `mlircontext`、`mlirformat`、`moremath`。负责任意形态的 IR 变换。

- `Pass`：每个 pass 是一个结构体，在一个 op 上运行；`PassManager` 自身也是 `Pass`，可以嵌套。
- 原生并行：`PassManager::nest` 让内层管线跑在某类子 op 上，这些子 op 借出成独立的 IR 交给执行器并行处理，
  完成后归还。被嵌套的 op 必须与外界隔离（同 MLIR 的 `IsolatedFromAbove`）。
- 执行器：入口传任意 `moremath::Executor`（`ThreadSingle` / `ThreadMulti`）。
