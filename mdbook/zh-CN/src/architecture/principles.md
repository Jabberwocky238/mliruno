# 设计原则

这些规则在所有 crate、所有阶段都成立。它们比什么都更决定 API 的样子，读代码之前先了解它们会有帮助。

## 强类型：不声明就报错

程序接受的每个 op 都声明为 Rust 结构体。声明就是契约：名字、操作数、结果、region、后继、property 及其类型。
文本对不上就报错，错误指向出问题的文本。没有 `allowUnknownOperations` 模式，也不能把未知文本原样保留。
通用形式（`"x.y"(...)`）只是 op 的另一种**写法**，不是另一种 op。

## 不用动态派发，不用反射

- 没有 `dyn Op`，没有以 interface 为对象的 trait object，没有 `TypeId`、`core::any`、downcast、`dlopen`。
- **op 集合**是 enum。方言是它的 op 组成的 enum（叶子都是 `Box`：两个机器字）；注册表是方言组成的 enum（三个机器字）。
  大小不随最大的 op 变大。
- interface 是普通 trait；enum 这一层由生成的 `match` 派发。
- pass 和 pattern 是类型；它们的集合是类型列表（`()`、`(P, Rest)`、`BothPasses<A, B>`）。
- 运行时按名字选择的只有 pass 管线（`--pass-pipeline`），对静态类型列表逐个比较，编译期单态化。
- 插件只做静态组合：外部方言是使用方自己 op 集合的一个变体，编译进去。

（mlirllvm 不依赖 MLIR，不在此列。）

## 没有全局状态

不用 `static` 项，尽量不用 `'static`。线程池、pass 集合、注册表都是调用方持有的值或类型。连并行建 IR 用的
共享段计数器也是装在 `Arc` 里传给 fork 出的 `SSA`。

## 并行且确定

id 是（段，下标）。每份并行工作有自己的段，建 id 不需要加锁，合并只是整行搬运，不重新编号。所有并行路径都经过
`moremath::Executor`；换成 `ThreadSingle`，同一套代码串行运行，输出与 `ThreadMulti` 逐字节相同。

## 行为以上游为准

期望输出只来自真实的上游工具（MLIR/LLVM 23.1.5），作为参照文件提交并原样比较。测试不会先用本项目的解析器读一遍
期望输出再比较，不会在运行时按错误信息跳过用例，也不用底线数字代替通过。必须排除的用例显式列出并写明原因。

## 小的对外接口

- 模块一律私有（`mod x;`，不写 `pub mod`）；对外的东西用 `pub use` 导出，取够用的最小可见性。唯一的例外是
  mlirformat 的方言层（`mlirformat::scf` 等）。
- 一个 crate 不重导出别的 crate 的东西，唯一例外是主包重导出自己的宏子 crate（`mlirformat` ↔ `mlirformat-macros`）。
  使用方只经主包引用宏。
- 建 op 用 `X { 必需字段, ..Default::default() }`（或先 default 再赋值），不写超长的位置参数 `new`。
