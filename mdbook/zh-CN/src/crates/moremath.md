# moremath：数与执行器

moremath 位于依赖图的最底层，做两件事。

## 标准库之外的数

`bf16`、`f16`、`tf32`、`u1` / `u4` / `i4`：位模式、IEEE 舍入与转换，`no_std`。mlirformat 的 `ApInt` / `ApFloat`
和常量折叠建立在它们之上。

## 执行器

工作区里所有并行路径都经过同一个 trait：

```rust
pub trait Executor {
    /// 一次最多能同时跑多少个任务
    fn threads(&self) -> usize;

    /// 运行 `tasks`，只在 `'x` 期间借用执行器
    fn execute<'x, 't, E: Execute<'t>>(&'x self, tasks: Vec<E>) -> Vec<E::Output>;
}
```

| 执行器 | 行为 |
|---|---|
| `ThreadSingle` | 在调用线程上按顺序运行；不需要 `std` |
| `ThreadMulti` | 线程池（`std`）；`ThreadMulti::from(1)` 不启动线程 |

代码以参数 `X: Executor` 接收执行器，而不是自己起线程，由调用方决定——解析、pass、打印共用一个池，或者给一次只编
一个函数的 JIT 用单线程。两种情况下输出相同。

## 宏

`moremath-macros` 是 moremath 自己的宏子 crate（`moremath::bit!` 等），由 moremath 重导出，只经 moremath 使用。
