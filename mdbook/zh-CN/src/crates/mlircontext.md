# mlircontext：SSA 与 op 集合

mlircontext 是核心，对应上游的 `mlir/IR`：唯一的一份 IR `SSA<'a, O>`，以及 op 集合要满足的 trait。
它是 `no_std` + `alloc`，除 moremath 外不依赖任何 MLIR 相关的 crate。它没有宏：写 op、方言、注册表的宏都在
[mlirformat](mlirformat.md)。

## op

op 是一个**只含 property**（存在 op 上的属性）的结构体，加上一个 `OpSpec`：

```rust
pub trait Op { const SPEC: &'static OpSpec; }
```

`OpSpec` 写出 op 的名字，操作数、结果、后继、region 的分组（`Group::one`、`Group::optional`、`Group::variadic`），
以及 `Traits`（trait 集合与 memory effect）。操作数、结果、后继、region **不是**结构体的字段，它们在 `SSA` 里。
改操作数从不需要重建 op 结构体。

mlirpass 测试里手写的一个 op：

```rust
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Add;

impl Op for Add {
    const SPEC: &'static OpSpec = &OpSpec {
        operands: &[Group::one("lhs"), Group::one("rhs")],
        results: &[Group::one("result")],
        traits: Traits { set: TraitSet { is_commutative: true, ..TraitSet::EMPTY },
                         effects: Effects::Known(&[]), ..Traits::NONE },
        ..OpSpec::new("toy.add")
    };
}
```

实际中 op 用 mlirformat 的 `#[mlir::op]` 声明，它会写出这些以及更多东西。

## op 集合：`Registry` 与 `Contains<T>`

注册表是**列出程序认识的全部 op 的 enum**，每个叶子装在 `Box` 里，就是 `SSA<'a, O>` 的 `O`。没有运行时
context：不同的 op 集合类型**就是**不同的 context。

- `Registry` 提供 op 名与 `OpSpec`、克隆、比较，以及集合中全部 op 的 spec 列表。
- `Contains<T>` 表示集合里有 op `T`。`ssa.get::<T>(op)`、`ssa.get_mut::<T>(op)`、`ssa.create(T { .. }, state)`
  都靠它（内部是 `match`）。用到 `T` 的代码把它写进约束 `O: Registry + Contains<T>`，集合里没有 `T` 时编译不过。

大小：方言 enum 是 tag 加一个 `Box`，两个机器字；注册表再加一个 tag，三个机器字。

## `SSA<'a, O>`

值有定义点和使用列表；op 有序地放在 block 里，block 在 region 里，region 属于 op。解析建立它；打印、校验、
pass、导出都直接用它。生命周期 `'a` 是类型、属性、位置所借用的源文本。

| | |
| --- | --- |
| 建立 | `create(T { .. }, OperationState::default().operand(v).result(ty).region())`、`insert(op, At::End(block))`、`detach`、`move_op`、`erase`、`replace_op` |
| 修改 | `set_operand`、`set_operand_group`、`replace_all_uses`、`replace_uses_if`、`set_successor`、`add_block`、`add_arg`、`erase_arg`、`split_block`、`splice`、`splice_region`、`clone_op`（带 `Mapping`） |
| 查询 | `get::<T>(op)`、`operands`、`operand_group`、`results`、`successors`、`regions`、`uses`、`def`、`defining_op`、`parent_op`、`block_ops`、`preorder`、`postorder` |
| 拆分 | `fork` / `absorb`（分开读入的几块合成一份 IR）、`lend` / `unlend`（把 isolated op 拆出去，在任意线程上修改后合并回来） |

### id 与段

`OpId`、`ValueId`、`BlockId`、`RegionId` 都是一个 `NonZeroU64`：高 32 位是**段**，低 32 位是段内下标。每个 `SSA`
在自己的段里建 id，所以分开建立或修改的部分合并回来时 id 一个都不变，与用哪个执行器无关。段号来自一个经 `Arc`
传给 fork 出的 `SSA` 的共享计数器，不是全局变量。

### 不在 `SSA` 里的东西

- 撤销日志和增量校验属于 mlirpass 的 rewriter（与上游一致）。
- 符号表缓存属于 mlirpass。
- 诊断由调用方传入的 `Diagnostics` 收集。
- alias 只是语法：读入时展开，打印时重新生成。
- dialect resource **在** `SSA` 里：上游把它们放在 context 中，而这里没有运行时 context。

## feature

| feature | 默认 | 作用 |
| --- | --- | --- |
| `std` | 是 | 打开 serde 的 `std`；关掉时为 `no_std` + `alloc` |
