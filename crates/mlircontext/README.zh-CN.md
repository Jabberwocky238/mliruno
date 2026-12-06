# mlircontext

[English](README.md) | 中文

mliruno 的上下文层，只依赖 `moremath`。

- `Context`：相对单例，显式传递，避免重复构建；不是全局变量。
- `Operation`：op 的原始、无类型状态；`OperationState` 用于构建。
- 基础 trait：`Op`、`TypeTrait`、`AttrTrait`；trait 名常量 `Traits`。
- IR 原始数据：各类 id、`Str`、`Type`、`Attribute`、常量、位置与诊断。

结构化的 op 类型实现 `TryFrom<&Operation>`，派生 `Default`，字段公开。
