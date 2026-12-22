# 设计哲学

mliruno 由少数几条信念塑造。下面每节讲一条，以及它在代码里强制了什么。

## 1. 并行是架构，不是优化

> 单线程不要求比谁快；多线程必须快于所有编译器。

编译器通常先按顺序写，之后再一个热点一个热点地并行化。mliruno 反过来：工作单元从一开始就设计成可拆分的。

- 所有解析、翻译和 pass 都**接收执行器**（`functable::Executor`，pass 内部用 `&dyn Exec`）。库从不自己选；
  只有入口（工具的 `main`）选 `SingleThreadExecutor` 或 `MultiThreadExecutor`。没有 `_in` 之类的并行版本函数——执行器就是唯一签名的一部分。
- IR 容器可以**拆开再合并**：`SsaCfg::fork` / `absorb` 与 `lend` / `unlend` 让不同线程构建或修改 IR 的不相交部分，id 往返不变。
- **不用锁。** 禁止 `Mutex`、`RwLock` 等。共享状态用原子量，而且尽量少用：分叉出的 `SsaCfg` 共用的
  id 段计数器、类型驻留表、rustc 后端分派任务。
- 输出**按顺序流式**写出：`Executor::execute_ordered` 在后面的任务还在跑时，就按任务顺序交回结果，ELF 文件可以逐个函数写出。

## 2. IR 就是汇编

MLIR 到 LLVM 方言为止，之后交给另一套后端：它有自己的 IR（MIR）、自己的打印器和编码器。mliruno 里没有这道边界：

- 目标方言（`aarch64`、`riscv`、`x86`）与 `arith`、`scf` 在同一个 crate、同一个容器、同一个 pass 管理器里。
- 一个 op 结构体最多实现三对 trait——`IRParse`/`IRPrint`、`AsmParse`/`AsmPrint`、`MCParse`/`MCPrint`——
  同一个 `aarch64.madd` 既是 IR 文字，也是一行汇编，也是一个 32 位机器字。
- 寄存器放在**值的类型上**（分配前 `!aarch64.x`，分配后 `!aarch64.x<5>`）。寄存器分配只改类型，op 不变。

## 3. 枯燥的部分在编译期生成

`#[mlir::op]` 宏是本库的核心。它从三段格式字符串**在编译期**生成 IR 文字（`format`）、汇编（`asmfmt`）、
机器码（`mcfmt`）的解析和打印代码，类似 MLIR 的 TableGen，但不需要单独的工具，也不在运行时解释。
格式字符串或 trait 名写错就是编译错误。

宏刻意保持小：一种汇编写法 ↔ 一种编码。别名、按值选编码、压缩指令、不定长编码都对着同样的 trait 手写。
没有通用的 `custom<...>` 逃生口；需要它的 op 一律手写，共用片段放方言辅助函数。

## 4. 值得用静态类型的地方用静态类型，必须 `dyn` 的地方才 `dyn`

- IR 存无类型的 `Operation`；pass 操作**类型化的 op 结构体**，用 `ssa.op(id).get::<T>()`（经 `Op::from_op`）取得。
  解析必须落到已注册的结构体——未知 op 是错误，不会被原样放过。
- 按类型注册：`dialect.register_op::<AddI>()`。表里存的是一个指针，指向编译期为这个类型造好的记录：
  它的常量和一组函数指针。没有 `dyn`，没有反射，不分配内存。
- op 注册时得到稠密编号；打印按编号分派，汇编解析用助记符哈希表，机器码解码用分桶掩码表。查找从不线性扫描。

## 5. trait 回答"有没有"，行为跟着 pass 走

MLIR 给 op 挂 interface（`MemoryEffectOpInterface`、`BranchOpInterface`……），用 `dyn_cast` 分派。mliruno 把两个问题分开：

- **这个 op 有没有性质 X？** trait 位图里的一位：`traits(NoMemoryEffect, IsTerminator)`，由 `ctx.has_trait(op, Traits::X)` 回答。
- **这个 op 怎么做 X？** 一个 Rust trait（`Fold`、`Branch`、`Select`……），在 `mlirpass` 里为具体 op 结构体实现，
  汇总进每个行为一张的表，**表归使用它的 pass 所有**。`mlirformat` 里的 op 结构体不知道自己有哪些行为。

访存是例外：它是 op 本身的事实，所以写在 op 定义里（`traits(Reads(addr, result))`），所有 pass 读同一份。

好处：任何人都可以往某个 pass 实例的表里登记，让现有 pass 认识新 op——不改 op，也不改 pass。

## 6. 显式优于隐式

- 控制流的边一律显式。条件跳转有两个 successor，落空目标必须是布局上的下一块；没有终结指令的块会得到一个
  0 字节的 `<ns>.fallthrough`。这样避开了 LLVM MIR 围绕隐式落空的一长串 bug。
- 编码时从不计算地址。每个块或符号引用都成为一个 `Fixup`；块的 fixup 由方言在布局后回填，符号的 fixup 变成重定位。
- 格式层不做松弛：放不下的跳转是 `PrintError`。选更长的形式是 pass 的事（计划中），不是打印的副作用。
- 没有全局状态；库不靠环境变量决定行为，读的只有诊断开关和默认关着的试验开关。`Context` 是"相对单例"：一个普通值，自己创建、自己传递。

## 7. 接口小，边界清楚

- 每个 crate 只做一件事：`mlircontext`（原始数据、基础 trait）、`mlirformat`（读写）、`mlirpass`（变换）、
  `mlirtarget`（容器）。`mlirtarget` 不依赖 `mlirpass`。
- op 自己的约束写在 op 定义里；跨 op 的检查（支配、符号引用）是一个 pass。两者都只在要求时才跑。
- 模块一律私有；公开接口用 `pub use` 导出并尽量收窄。唯一的 `pub mod` 是方言树（`mlirformat::dialects::<方言>::<Op>`）。
- crate 之间按精确的发布版本号（`=x.y.z`）依赖，不用 path。
