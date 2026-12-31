# Pass 与行为

`mlirpass` 负责任意形态的 IR 变换，覆盖整个 IR 范围——从 `scf` 循环到 aarch64 指令——始终基于 `SsaCfg`。

## `Pass` trait

每个 pass 是一个结构体。`PassManager` 本身也是 `Pass`，所以可以嵌套。

```rust
pub trait Pass<E: Executor + Sync>: Send + Sync {
    fn name(&self) -> &str;
    fn anchor(&self) -> Option<&str> { None }   // 例如 Some("func.func")
    fn per_function(&self) -> bool { false }    // 只改单个函数内部
    fn run(&self, exec: &E, rw: &mut PassRewriter<'_, '_>, op: OpId) -> Result<(), PassError>;
}
```

- `rw` 是改 IR 的唯一途径：读用 `rw.ssa()`，改用它的方法（`create_at`、`replace`、`erase` 等）；`rw.ctx()`、`rw.dialects()`、
  `rw.behaviors()` 也从它取。
- `exec` 是入口建好、原样传下来的执行器。并行工作经 `exec.scope(|s| { s.execute(任务, None); .. })`，用法同
  `std::thread::scope`：任务可以借用调用方的东西，加入后随时可能开始跑，`scope` 返回时全部完成；任务里还可以再 `scope`（嵌套并行）。
  池线程的栈是 4 MiB：会随输入长度加深的递归改用堆上的待办表。
- pass 在一个 op 及其内部运行。锚点与 op 对不上是错误，不会静默跳过。

## 嵌套并行

```rust
let pm = PassManager::on("func.func")
    .add(Canonicalize::new())
    .add(CommonSubexpressionElimination::new());
let behaviors = Behaviors::upstream(&dialects);
pm.run(&MultiThreadExecutor::default(), &dialects, &behaviors, &mut ssa)?;
```

- `PassManager::on(anchor)` 对每个名为 `anchor` 的顶层 op 依次运行各 pass。`nest(anchor, inner)` 对当前 op 的
  **直接子 op** 中名为 `anchor` 的每一个运行 `inner`。
- 这些 op 经 `SsaCfg::lend` 借出成独立 IR，由执行器并行处理，完成后 `unlend` 归还，id 不变。
- 并行处理的 op 必须与外界隔离（没有 operand、result、successor，不引用外部的值），否则报错。
- 相邻的声明了 `per_function` 的 pass 会成组：每个函数只借出一次，跑完整组再归还。
- 只有一个 op 时不借出，原地运行（借出的开销是 O(函数大小)）；借不借与线程数无关，任何线程数产物相同。
- 流水线可以在运行时按名字组装（`Vec<Box<dyn Pass>>`），`uno-opt` 的 `--pass-pipeline` 就是这样做的。

## 行为

trait 位回答"op 有没有 X"。op **怎么**做某件事是*行为*，在 `mlirpass` 里定义和实现，按行为组织而不是按 op 组织：

| 行为 | Rust trait | 在 `Behaviors` 上 | 使用者 |
| --- | --- | --- | --- |
| 常量折叠 | `Fold` / `Materialize` | `fold()` | canonicalize、转换 |
| 跳转 operand | `Branch` | `branch()` | region 化简、CFG pass |
| region 控制流 | `RegionBranch` | `region()` | canonicalize、数据流 |
| 内存槽提升 | `Allocation` / `SlotAccess` | `promote()` | mem2reg |
| 缓冲化 | `Bufferize` | `bufferize()` | one-shot-bufferize |
| 改写规则 | `Rule` | `RuleTable` | canonicalize、instcombine、各种转换 |
| 选指令 | `Select` | （固定列表，内部用） | `convert-llvm-to-*` |

模式总是一样的：

- 行为是为**具体 op 结构体**实现的 Rust trait。op 结构体（在 `mlirformat`）不知道自己有哪些行为。
- 只有一张表 `Behaviors`：行是 op，列是行为。注册时就知道具体类型 `T`，查询时直接调 `T` 的实现——没有向下转型。
- 表按某一份 `Dialects` 建一次，**整条流水线共用**，pass 只借用。扩展登记一次，所有 pass 都看得到：
  `behaviors.op::<MyOp>().fold()`。改写规则例外：用规则的 pass 自带 `RuleTable`。
- 实现按方言分文件；`Behaviors::upstream(&dialects)` 把它们全部登记进去。
- 只有一个 op 才有的处理，写成那个 op 的方法，不做成行为。

## 访存

只有一个来源：op 定义。`traits(..)` 里写 `Reads(addr, value)`、`Writes(..)`、`ReadsBytes(addr, len)`、`Allocates(result)`、`Frees(x)`、
`ReadsAny`、`Ordered(..)` 等；这样写不出来的 op 手写 `MemAccess`。pass 向注册表（`Dialects`）查询，次序是：`NoMemoryEffect` → 没有；
声明了 → 声明的那些；`HasRecursiveMemoryEffects` → 再加上内部的 op；都没有 → 未知，按"什么都可能碰"处理。

别名层（`mlirpass/src/analysis/alias/`）建在它上面：一份数据布局、一种把地址拆成基址加偏移的办法、一份逃逸分析，GVN、LICM、调度和向量化都用它。
和上游 MLIR 同名的 pass（`cse`、`canonicalize`、`loop-invariant-code-motion`）保持上游语义，更强的版本是单独的 `llvm-*` pass。

## 分析

`mlirpass/src/analysis/` 放从 IR 算出来、供 pass 查询的结构体：支配树、自然循环、活跃性、调用图、整数范围、别名等，一个分析一个文件夹。它们只读 IR。
依赖是单向的：`behaviors` ← `analysis` ← `passes`。随 op 不同的部分是行为，分析去查行为表，不按 op 分支。

## 优化与代码生成

`llvm` 方言有一套 LLVM 式的中端，在 `passes/dialects/llvm/`（SROA、instcombine、GVN、循环优化、约束消除、循环与 SLP 向量化……）。
之后按目标依次是：选指令（逐个 op 翻译，不做优化）、删多余的扩展、调度、寄存器分配，aarch64 最后还有一遍清理。
次序写在 `exts/rustc_codegen_mliruno/src/target.rs`。

## 改写规则

规范化模式是独立的 `Rule` 单元，带根 op 类型和优先级。没有回调：规则通过 `Rewriter` 修改 IR，`Rewriter` 记下每处改动，
驱动据此决定哪些 op 要再看一遍。

```rust
pub trait Rule<'a>: Send + Sync {
    type Root: Op<'a>;
    const BENEFIT: u16 = 1;
    /// 匹配不上时返回 false（且不做任何改动）
    fn rewrite(&self, root: &Self::Root, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool;
}
```

## 源码布局

```text
mlirpass/src/
  behaviors/<行为>/{mod.rs, <方言>.rs}      定义、注册表、按方言的实现
  layout/                                   类型的大小、对齐、字段偏移
  analysis/                                 支配、循环、块频率、整数范围、别名
  passes/manager.rs                         PassManager
  passes/transforms/                        通用变换、调度、寄存器分配
  passes/conversions/<源>_to_<目标>.rs       例如 arith_to_llvm、scf_to_cf、llvm_to_riscv
  passes/dialects/<方言>/...                 方言专属 pass（llvm 中端在这里）
```

结构体用全称（`TrivialDeadCodeElimination`、`CommonSubexpressionElimination`），文件名保留缩写（`cse.rs`）。
