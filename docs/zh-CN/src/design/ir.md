# IR：SsaCfg 与 Operation

`SsaCfg`（在 `mlirformat`）定下了整个编译器的基调：mliruno 里**所有**分析和变换都基于它进行。它保留 MLIR 的分层——
operation、region、block、value、属性、类型、方言——存储模型则为并行而设计。

## 存储

- operation、value、block、region 各存一张按 id（`OpId`、`ValueId`、`BlockId`、`RegionId`）索引的表，彼此用 id 引用。
- 每个 value 记录定义处与全部使用（use-def 链始终最新）。
- op 节点存一个无类型的 `Operation`——名字、平铺的 operand / result / successor / region 列表、分组大小、属性、loc、
  结果类型——以及它在块里的前后链接；读入的 op 还记着自己在源文本里的字节偏移。

一切都经借用 IR 的**句柄**访问：只读用 `ssa.op(id)`、`ssa.value(v)`、`ssa.block(b)`、`ssa.region(r)`，修改用 `op_mut` / `value_mut` /
`block_mut` / `region_mut`。`SsaCfg` 自己只留整份 IR 层面的操作。

```rust
let users = ssa.value(v).uses();
let first = ssa.block(b).first_op();
ssa.op_mut(op).erase();
```

## 拆分与合并

每个 `SsaCfg` 在自己的 **id 段**里分配新 id。在此之上有两对操作：

| 操作 | 含义 |
| --- | --- |
| `fork` / `absorb` | 单独构建新 IR（可以在别的线程），再合并回来 |
| `lend` / `unlend` | 把一个与外界隔离的 op 借出成独立的 `SsaCfg`，在别处修改后归还 |

往返之后 id 不变，外面持有的引用依然有效。id 段计数器是原子量，不是锁。

## Operation 与 op 结构体

一个 op 有两种视图：

- **`Operation`**（定义在 `mlircontext`）是原始、无类型的状态。IR 里存的就是它，通用格式的解析 / 打印也只碰它。
- **op 结构体**是类型化视图，每个 op 一个，例如 `mlirformat::dialects::arith::AddI`。它是普通结构体：字段 `pub`、
  `#[derive(Default)]`、不带生命周期参数，是 pass 打交道的对象。

每个 op 结构体都实现 `mlircontext::Op`：`from_op` 从 `Operation` 取出结构体，`state` 反过来。

```rust
if let Some(add) = ssa.op(op).get::<arith::AddI>() {   // Op::from_op
    // add.lhs, add.rhs, add.overflow_flags, add.result
}
ssa.op(op).is::<arith::AddI>();                        // 只问是哪个 op，不构造结构体
```

把修改后的结构体写回：

| 调用 | 效果 |
| --- | --- |
| `ssa.op_mut(op).update(&t)` | 原地写回，同名 op：`OpId`、结果 id、region 都不变；更新 operand（及 use 链）、successor、属性、property、结果类型 |
| `ssa.op_mut(op).rewrite(&t, kind)` | 换成另一个 op（A → B）：在旧 op 前新建，region 搬过去，旧结果的使用改指新结果，删掉旧 op |

两者只核对个数（结果组、region 组）。region 的*内容*通过块和 region 的句柄改，不经结构体。

新建 op 一律从结构体出发，不手排 operand 分组：用 `Default` 加字段赋值构造
（`AddI { lhs, rhs, result, ..Default::default() }`），由宏生成的 `Op::state()` 给出 `OperationState`。

## 方言与注册

- `Dialect`（在 `mlirformat`）带 `NAMESPACE` 和一张 `OpTable`。注册发生在**运行时**，按**类型**注册：`dialect.register_op::<AddI>()`。
- 表把（方言，名字）映射到一条 `OpRecord`：每个 op 类型一条，编译期造好，存它的常量和解析、打印、检查用的函数指针。
  op 没有的钩子是 `None`，不占代码。汇编和机器码能力分别用 `register_asm` / `register_mc` 单独登记。
- `Dialects` 汇集多个方言；每个注册的 op 得到一个稠密编号，存进 `Operation::kind`，打印时按编号直接分派。
- op 只能注册进某个方言。未注册的 op 是解析错误。

## trait 是位

op 上的 `traits(IsTerminator, NoMemoryEffect, ...)` **不会**生成 Rust trait 实现。trait 名是 `mlircontext::Traits` 上的字符串常量；
宏生成 `Op::TRAITS`，名字写错编译不过。`Dialects::declare_traits(&mut ctx)` 在 `Context` 里填好每个 op 的位图，
`ctx.has_trait(op, Traits::IS_TERMINATOR)` 就是查表。

## Context

`Context`（在 `mlircontext`）持有 trait 位图，以及类型、属性和字符串的驻留表。它是*相对*单例——只为让相等的对象在同一个
context 内可以匹配——而且是普通值：自己创建、按引用传递。没有全局 context。

驻留的对象用 4 字节句柄引用：类型是 `Ty`，属性是 `Attr`，字符串是 `Sym`。比较两个类型就是比较两个数。表只追加、无锁，由同一个 context 建出的
`SsaCfg`（以及它的分叉和借出部分）共享一张。句柄故意不能排序：编号取决于线程调度，不能影响输出。
`Operation` 里的类型和属性都存句柄；op 结构体的类型字段是 `Ty`，属性字段还是结构化的 `Attribute`。

常量存的是数值，不是当初写下的文本。

## 别名

别名定义（`#map = ...`、`!t = ...`）在解析时展开；`SsaCfg` 不保留别名。打印时重新取别名。哪些属性取别名由各方言决定
（`#[mlir::dialect("ns", aliases(loop_unroll, encoding = "sparse"))]`），不用全局表。

## affine map

`AffineMap`、`AffineSet` 是多方言共用的内建属性，由文本或表达式构造：

```rust
let m = AffineMap::parse("(d0, d1) -> (d1)").unwrap();
let id = AffineMap::identity(2);
let s = AffineSet::parse("(d0)[s0] : (d0 - s0 >= 0)").unwrap();
```
