# mlircontext

[English](README.md) | 中文

mliruno 的上下文层，不依赖 mliruno 的其他 crate。

- `Context`：相对单例，显式传递，避免重复构建；不是全局变量。
- `Operation`：op 的原始、无类型状态，建 op 也用它（`with_*`）。
- `ControlFlowGraph`：IR 的来源：op、块、region、块之间的边、类型。
- `StaticSingleAssignment`：在它引用的图上查值的定义与使用，并经它改图。表第一次查时才建，缓存在图里，经它改图就跟着改。
- `DominatorTree`：一个 region 的支配树，存在它引用的图里，控制流变了才重建。
- 驻留：类型、属性、字符串在每个 `Context` 里各存一份，用 4 字节句柄（`Ty`、`Attr`、`Sym`）引用；表无锁，由它建出的 IR 共享同一张。句柄故意不可排序。
- 基础 trait：`Op`、`TypeTrait`、`AttrTrait`；trait 名常量 `Traits`。
- IR 原始数据：各类 id、`TypeData`、`AttrData`。嵌套的类型、属性、名字都是句柄；常量存数值，不存文本。

解析、打印、常量运算、仿射运算都不在这里。

结构化的 op 实现 `Op`，结构化的方言类型、属性同样实现 `TypeTrait` / `AttrTrait`：`from_op` 从 `Operation` 取出结构体，`state` 反向生成；派生 `Default`，字段公开。
