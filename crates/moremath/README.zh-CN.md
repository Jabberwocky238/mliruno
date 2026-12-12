# moremath

[English](README.md) | 中文

标准库之外的数，按纯数学处理（`no_std`，不需要 `alloc`）：

| 类型 | 格式 |
| --- | --- |
| `bf16` | 1-8-7 脑浮点：由 `f32` 四舍六入五取偶，由 `f64` 向零舍入；`+ - * /` 正确舍入 |
| `f16` | IEEE 754 binary16 → `f32` / `f64`（精确） |
| `tf32` | `u32` 低 19 位里的 1-8-10 → `f32`（精确） |
| `u1`、`u4`、`i4` | 不足一字节的整数；只能经 `TryFrom` 构造（不会静默截断） |

带上下文的转换（`FromWith` / `IntoWith` / `TryFromWith` / `TryIntoWith`）携带值本身说不清的信息，比如舍入方式。
`transquant!` 把它们串起来：

```rust
use moremath::transquant;
assert_eq!(transquant!(0x3f80_8000u32, u32 to f32 to bf16 to u16), 0x3f80); // 五取偶
assert_eq!(transquant!(1.0f64 + 1e-9, f64 to bf16 with TowardZero to u16), 0x3f80);
```

## 代价

`Cost::cost()` 用一个普通的量说明某样东西的代价（`Quantity`：任何可相加、可比较的量——`f64`、`u64` 或实现者自己的单位）；
`Candidates::cheapest_or(rule)` 从做同一件事的几种办法里挑最便宜的，任何一个无法估价时退回调用者给的 `rule`。
量的含义由实现者决定。

## 执行任务

一个 `Execute` 是一个任务（任何 `FnOnce() -> T + Send` 都是）；`Executor` 运行一组任务，按任务顺序返回输出。
两种执行器实现同样的 trait：

| 执行器 | feature | 如何运行 |
| --- | --- | --- |
| `ThreadSingle` | `alloc`（`no_std`） | 在调用线程上按顺序 |
| `ThreadMulti` | `std` | 无锁，在启动一次的系统线程池上（`default()`：每个 CPU 一个；`from(n)` 指定 `n: NonZeroUsize`）；每个工作线程取下一个未取的任务；一次调用等待整个线程池，因此任务可以借用调用者的数据 |

## 函数指针表

手写的虚表：要执行的代码在运行时按键选出（比如从文件里读到的名字），而候选全是编译期已知的类型。
`FnSet` 是由 `fn` 指针组成的 `Copy` 结构体；`FnSetOf<T>` 为某个类型填好这一组，是关联**常量**（不用全局变量、不分配），
通常对某个 trait 做 blanket 实现；`FnTable<K, V>`（`alloc`）按键存放、保持插入次序，每项另有稳定的位置编号。
`V` 可以就是这组函数指针，也可以是调用方自己的记录（函数指针组加上按类型的数据）。

## 位与小语法

| 宏 | 作用 |
| --- | --- |
| `bit![word, [12..=15]]` / `bit![word, [12..=15], u8]` | 按手册位号读位段（低位在前，必须写 `=`；`[12..16]` 是编译错误）；带类型的形式在位段放不下时 panic |
| `pack![u32, [25..=31] = f7, [0..=6] = 0x2b]` | 由位段拼字；重叠、越界、字面量溢出是编译错误，放不下的变量 panic 并指出位段；可用于 `const fn` |
| `pick!(b == 0 ? u32::MAX : a / b)` | C 的条件运算符，两支都惰性求值 |
| `declare_error! { @name E  Group { V { x: u32 } => "{x}", ... } }` | 把错误表写成 `thiserror` 枚举（调用者需依赖 `thiserror`） |

`bit!` / `pack!` / `pick!` 在过程宏子 crate `moremath-macros` 里，由本 crate 重导出；只依赖 `moremath` 即可。
