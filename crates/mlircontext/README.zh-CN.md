# mlircontext

[English](README.md)

MLIR 在 Rust 中的核心，对应上游的 `mlir/IR`（MLIR **23.1.5**）：唯一的一份 IR `SSA`，以及它所装的
op 集合。`no_std` + `alloc`。

```sh
cargo add mlircontext mliruno-macros   # 宏：mliruno 全部的宏在这一个 crate 里
```

## 不用动态派发，不用反射

没有 `dyn Op`、`TypeId`、`Any`、downcast，也没有运行时查找的注册表。一个程序认识什么，由它的
**op 集合**决定：一个列出全部 op 的 enum。有哪些方言、每个 op 能做什么，都在编译期由这个类型确定。
不在集合里的 op，程序既读不进、也建不出、也匹配不到：用到它的代码编译不过。

## op 与 op 集合

op 是一个只含属性和 property 的结构体，加上一个 `OpSpec`：名字，操作数、结果、后继、region 的
分组（`Group::one`、`optional`、`variadic`），trait 和 memory effect。结构体里没有操作数、结果、后继、
region，它们都在 `SSA` 里。

```rust
use mlircontext::{Group, Op, OpSpec};
use mliruno_macros::{dialect, DialectSet};

#[derive(Debug, Clone, PartialEq)]
pub struct Const { pub value: i64 }

impl Op for Const {
    const SPEC: &'static OpSpec = &OpSpec { results: &[Group::one("result")], ..OpSpec::new("toy.const") };
}

/// 一个方言，只在这里声明一次：它的 op enum，每个 op 一个 Box 变体
#[dialect("toy", ops = [Const])]
pub enum ToyDialect {}

/// op 集合：由各方言 op enum 组成的 enum，只有一层
#[derive(Debug, Clone, PartialEq, DialectSet)]
pub enum MyOps {
    Toy(ToyDialect),
}
```

| 项 | 作用 |
| --- | --- |
| `#[dialect("ns", ops = [A, B<'a>, ..])]` | 写在空 enum 上，是声明方言的唯一地方：生成方言的 op enum `A(Box<A>)`……，以及 `Dialect`（命名空间）、`DialectSet`、每个 op 的 `Contains<A>`、把该 enum 记为 op 所属方言的 `Leaf`；op 名字不是 `ns.<..>` 时编译不过 |
| `#[derive(DialectSet)]` | 写在由方言 op enum 组成的 enum 上：生成 `DialectSet`、每个方言的 `Embed<D>`、其中每个 op 的 `Contains<T>` |
| `DialectSet` | 所装 op 的 spec，集合中每个 op 的 spec |
| `Contains<T>` | 集合里有 op `T`：用到 `T` 的 pass 在约束里写出来（`O: DialectSet + Contains<T>`） |

集合里只放方言，不放另一个集合：上游的方言以各自的变体进入使用方的集合（由定义它们的 crate 提供的
便利宏写出），而不是作为“上游集合”整体嵌进去。

## `SSA<'a, O>`

唯一的 IR：值带有定义点和使用列表；op 有序地放在 block 里，block 在 region 里，region 属于 op。
解析建立它，打印、校验、pass、导出都直接用它。

| | |
| --- | --- |
| 建立 | `create(T { .. }, New::default().operand(v).result(ty).region())`、`insert(op, At::End(block))`、`detach`、`move_op`、`erase`、`replace_op` |
| 修改 | `set_operand`、`set_operand_group`、`replace_all_uses`、`replace_uses_if`、`set_successor`、`add_block`、`add_arg`、`erase_arg`、`split_block`、`splice`、`splice_region`、`clone_op`（带 `Mapping`） |
| 查询 | `get::<T>(op)`、`operands`、`operand_group`、`results`、`successors`、`regions`、`uses`、`def`、`defining_op`、`parent_op`、`block_ops`、`preorder`、`postorder` |
| 拆分 | `fork` / `absorb`（分开读入的几块合成一份 IR）、`lend` / `unlend`（把一个 isolated op 拆出去，在任意线程上修改后合并回来） |

id 按段分配：每个 `SSA` 在自己的段里建 id，所以分开建立或修改的部分合并回来时 id 一个都不变，与用哪个
执行器无关。

不在 `SSA` 里的：撤销日志和增量校验（属于 rewriter）、符号表（属于 pass 库）、诊断（由调用方传入的
`Diagnostics` 收集）。dialect resource 在 `SSA` 里，因为上游把它们放在 context 中。

## feature

| feature | 默认 | 作用 |
| --- | --- | --- |
| `std` | 是 | 给 serde 打开 `std`；关掉时为 `no_std` + `alloc` |

## 许可证

MIT
