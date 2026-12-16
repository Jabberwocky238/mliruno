# mlircontext

[English](README.md) | 中文

mliruno 的上下文层，只依赖 `moremath`。

- `Context`：相对单例，显式传递，避免重复构建；不是全局变量。
- `Operation`：op 的原始、无类型状态；`OperationState` 用于构建。
- 驻留：类型与字符串在每个 `Context` 里各存一份，用 4 字节句柄（`Ty`、`Sym`）引用；表无锁，由它建出的 IR 共享同一张。句柄故意不可排序。
- 基础 trait：`Op`、`TypeTrait`、`AttrTrait`；trait 名常量 `Traits`。
- IR 原始数据：各类 id、`Str`、`Type`、`Attribute`（常量存数值，不存文本）、位置与诊断。

结构化的 op 类型实现 `Op`：`from_op` 从 `Operation` 取出结构体，`state` 反向生成；派生 `Default`，字段公开。
