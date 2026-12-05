# 给自己的 op 实现 interface

上游的 pass 通过 interface 看你的 op：`cse` 要知道一个 op 是纯的，`canonicalize` 要知道哪些 op 是常量，控制流化简要
知道哪些 op 是分支。

## 先是 trait 和 effect

pass 问的很多问题，声明本身就回答了：

- `#[mlir::op]` 中的 `traits(..)`：`IsTerminator`、`Commutative`、`ConstantLike`、`IsolatedFromAbove`、
  `SameOperandsAndResultType` 等；
- `effects(..)`：纯的写 `effects()`，以及 `effects(read(operand = 0))`、`alloc(result = 0)` 等。

`cse` 和 `trivial-dce` 仅凭这些就能处理你的 op。

## mlirformat 定义的 interface

描述 op **是什么**的 interface（`BranchOpInterface`、`RegionBranchOpInterface`、`InferTypeOpInterface`、
`CastOpInterface`、`ViewLikeOpInterface`、`SymbolOpInterface` 等）是 mlirformat 的 trait。在你的 crate 里为你的 op 实现它
——你的类型、外部的 trait：

```rust
impl<'a> mlirformat::InferTypeOpInterface<'a> for Mula<'a> { /* .. */ }
```

并把这个 op 列进方言的 `interfaces = [..]`，让方言 enum 能派发到它：

```rust
#[mlir::dialect("xuantie", ops = [..], interfaces = [InferTypeOpInterface(Mula, Muls)])]
pub enum XuantieDialect<'a> {}
```

注册表委托给方言；约束为 `O: InferTypeOpInterfaceOps<'a>` 的 pass 现在就能看到你的 op。列了但没写 `impl` 编译不过。

## mlirpass 定义的 interface

涉及 pass 过程的 interface（fold、canonicalize、常量物化、bufferize、`ConvertToLLVM` 等）是 mlirpass 的 trait。同样在你的
crate 里为你的方言或 op 实现——见 [fold、canonicalize 与 pattern](rewrites.md)。

## 你自己的 interface

只有你的扩展需要的 interface 就是你 crate 里的一个 trait；需要 enum 层派发时，配上你自己的 visitor / `…Ops`。上游不需要知道。
