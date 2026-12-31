# mlirpass

[English](README.md) | 中文

mliruno 的 IR 变换层，依赖 `mlircontext`、`mlirformat` 与寄存器分配器 `unoalloc`。负责任意形态的 IR 变换。

- `Pass`：每个 pass 是一个结构体，在一个 op 上运行；`PassManager` 自身也是 `Pass`，可以嵌套。
- 原生并行：`PassManager::nest` 让内层管线跑在某类子 op 上，这些子 op 借出成独立的 IR 交给执行器并行处理，
  完成后归还。被嵌套的 op 必须与外界隔离（同 MLIR 的 `IsolatedFromAbove`）。
- 行为（`Fold`、`Branch`、`Select` 等）是 trait，按具体 op 结构体实现，静态派发。
- 内容：上游风格的变换与方言转换；llvm 方言上的 LLVM 式中端（SROA、GVN、循环优化、向量化等）；aarch64、riscv、x86-64 的选指令、调度与寄存器分配。
- 执行器：入口建一个 `functable::MultiThreadExecutor`，一路传下去。

## Pass、行为、分析怎么配合

| 层 | 目录 | 回答 | 能不能改 IR |
|---|---|---|---|
| 行为 behavior | `src/behaviors/` | 这个 op 怎么做：折叠、副作用、分支去向、选指令 | 只经传进来的改写接口（如 `Rewriter`） |
| 分析 analysis | `src/analysis/` | 这段 IR 的事实：支配、循环、别名、活跃、调用图 | 不能，只读 |
| 变换 pass | `src/passes/` | 改什么、按什么次序改 | 能 |

依赖只有一个方向：`behaviors` ← `analysis` ← `passes`。行为不引用分析，分析不引用 pass。

一段代码放哪层：
- 随 op 不同而不同：一类 op 共有的写成行为 trait，按具体 op 结构体实现；只有一个 op 有的，挂在那个 op 自己身上。分析和 pass 查行为表，不写按 op 分支的长 `match`，也不比 op 名字符串。
- 从 IR 算出来的事实：写成分析，一个分析一个文件夹；只有一个 pass 用也放这里。动手前先看 `src/analysis/mod.rs` 的清单，有现成的就用。
- 打算怎么改、改到哪了：留在 pass 里（计划、工作表）。

一次运行：
1. 整条流水线共用一份行为表（`Behaviors::upstream(&dialects)`；外部扩展往这一份上登记自己的 op），pass 从 `rw.behaviors()` 借用。
2. pass 构造分析，分析需要按 op 区分时查这份表。
3. pass 按分析的结果决定，再改 IR。
4. IR 变了，缓存按版本号自己判断还作不作数，pass 不用声明。

复杂度：
- 循环从 `rw.loops(region)` 取：每个函数一份缓存，相邻的按函数 pass 共用，控制流没变就给现成的。其余分析按函数算一次、反复查；不要在每个 op、每个调用点上重新搜一遍图。
- 判重和查找用 `IdSet` / `IdMap`，不用 `Vec::contains`。
- 改动能推出新结果时就增量更新。例：`Inline` 每个函数用 `BlockSccs::looped` 算一次哪些块在环里；内联进来的调用在不在环里，由调用点和它在被调者里的原块推出，不重算。
- 支配关系从 `rw.dominators(region)` 取：树存在图里，控制流变了才重建。树在时不能改 IR，所以先查好再改。

x86、aarch64、riscv 的选指令、调度与寄存器分配由特性 `dialect-x86`、`dialect-aarch64`、`dialect-riscv` 开关，缺省都不开。
