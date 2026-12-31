# 行为与改写规则

除了 trait 位，现有 pass 对你的 op 一无所知。要让它们理解你的 op，就为 op 结构体实现相应的**行为**，并登记进 pass 实例。

## 先用 trait 位

很多问题只靠位就能回答；在 `traits(..)` 里声明：

| 位 | 对 pass 的影响 |
| --- | --- |
| `NoMemoryEffect`（或 `Pure` 一类的组合） | DCE 可以删掉结果没人用的 op，CSE 可以合并 |
| `HasRecursiveMemoryEffects` | 副作用 = 内部各 op 的并集 |
| `Reads(addr, result)`、`Writes(addr, value)`、`Allocates(result)`…… | op 碰哪些内存，见下 |
| `IsTerminator`、`ReturnLike` | 块结构、region 控制流 |
| `IsCommutative` | canonicalize 把常量挪到右边 |
| `IsolatedFromAbove` | op 可以被借出、并行处理 |
| `ConstantLike` | 折叠与 CSE 把它当常量 |

只有位不够时才实现行为。

## 访存

访存在 op 里声明，不往 pass 里登记：

```rust
#[mlir::op(
    "mydsp.load",
    format = "$addr attr-dict `:` type($addr) `->` type($result)",
    traits(Reads(addr, result))
)]
pub struct MyLoad {
    pub addr: ValueId,
    pub result: Ty,
}
```

所有 pass（DCE、CSE、GVN、LICM、调度）都看得到。什么都没声明、也没有 `NoMemoryEffect` 的 op 按"什么都可能碰"处理，这总是安全的。

这样写不出来时，在 `traits(..)` 里加 `CustomMemAccess`，然后手写：

```rust
use mliruno::context::OpId;
use mliruno::format::{Access, AccessSize, MemAccess, MemAccessFn, SsaCfg};

impl MemAccess for MyOdd {
    // 漏写这一行编译不过
    const ACCESS: Option<MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _ssa: &SsaCfg<'_>, _op: OpId) -> Option<Vec<Access>> {
        Some(vec![Access::write(self.addr, AccessSize::Whole)])   // None：不知道
    }
}
```

## 登记行为

其他行为是为 op 结构体实现的 trait，登记进流水线的 `Behaviors`：

```rust
let mut behaviors = Behaviors::upstream(&dialects);
behaviors.op::<SatAdd>().fold();
```

整条流水线共用这一张表：登记一次，所有 pass 都看得到。它只能配建表用的那份 `Dialects`，配错时流水线报错。

## 现有的行为

| 行为 | trait | 在 `Behaviors` 上 | 回答什么 |
| --- | --- | --- | --- |
| 折叠 | `Fold`、`Materialize` | `fold()` | 折成常量 / 已有值；为方言建常量 op |
| 跳转 | `Branch` | `branch()` | 哪些 operand 传给哪个 successor 的块参数 |
| region 控制流 | `RegionBranch`、`RegionTerminator` | `region()` | 控制如何进入、循环、离开 region（`scf.for`、`scf.if`……） |
| 内存槽提升 | `Allocation`、`SlotAccess` | `promote()` | 哪些 op 分配 / 读 / 写可提升的槽（mem2reg） |
| 内联 | — | `InlineTable`（`Inline` 自带） | 哪些 op 是调用、可调用者、返回 |
| 缓冲化 | `Bufferize` | `bufferize()` | 张量 op 怎样变成 memref op |

`Behaviors::upstream(&dialects)` 登记全部上游实现；`Behaviors::new(&dialects)` 是空表。

## 折叠

```rust
use mliruno::context::Attribute;
use mliruno::pass::{Fold, Folded};

impl<'a> Fold<'a> for SatAdd {
    /// `consts[i]`：第 i 个 operand 是常量时它的值
    fn fold(&self, _ssa: &SsaCfg<'a>, _op: OpId, consts: &[Option<&Attribute<'a>>]) -> Option<Vec<Folded>> {
        match consts {
            [_, Some(rhs)] if is_zero(rhs) => Some(vec![Folded::Value(self.lhs)]),   // x + 0 → x
            _ => None,                                                               // 折不动
        }
    }
}
behaviors.op::<SatAdd>().fold();
```

`fold` 对每个结果返回已有的值或常量属性。常量由方言的 `Materialize` 实现变回 op。可选的 `fold_in_place` 可以改为返回修改后的
op 副本，例如合并了常量 operand 之后。`is_zero` 是你自己的辅助函数：

```rust
fn is_zero(a: &Attribute<'_>) -> bool { a.as_i64() == Some(0) }
```

## 改写规则

规则是独立的单元，带根 op 类型和优先级。它只通过 `RuleRewriter` 修改 IR，`RuleRewriter` 记下每处改动，驱动据此知道要重新查看哪些 op。

```rust
use mliruno::context::OpId;
use mliruno::pass::{Rule, RuleRewriter};

/// sat_add(x, 0) → x
pub struct SatAddZero;

impl<'a> Rule<'a> for SatAddZero {
    type Root = SatAdd;
    const BENEFIT: u16 = 1;

    fn rewrite(&self, r: &SatAdd, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let fold = rw.behaviors().fold();
        let Some(c) = fold.constant_attr(rw.ctx(), rw.ssa(), r.rhs) else { return false };   // 不匹配 → 什么都不改
        if !is_zero(&c) { return false }
        rw.replace(op, &[r.lhs]);
        true
    }
}

let mut canon = Canonicalize::new();
canon.rules_mut().add(SatAddZero);
```

常用的 `Rewriter` 方法：`ssa()`、`ctx()`、`behaviors()`、`create(&t, before)` / `create_at(&t, at)`、`create_value`、`replace_with`、
`update`、`replace`、`replace_all_uses`、`erase`、`inline_region_before`、`split_block`、`merge_blocks`、`clone_region`。

规矩：

- 规则不匹配时返回 `false`，**不做任何改动**。
- 新 op 从结构体建（`rw.create(&MulAcc { .. }, op)`），不从原始 `Operation` 建。
- 规则会在不同函数上并发运行：规则结构体里不能有共享的可变状态。

## 代码放哪里

在 mliruno 内部，行为实现放在 `mlirpass/src/behaviors/<行为>/<方言>.rs`，在各张表的 `upstream()` 里登记。
在你自己的 crate 里每个行为一个文件，在构建 pass 的地方登记。
