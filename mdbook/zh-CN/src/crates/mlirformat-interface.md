# interface

interface 是**普通 trait，谁定义 trait 谁实现**：

- 描述 op **是什么**的（`BranchOpInterface`、`RegionBranchOpInterface`、`InferTypeOpInterface`、memory effect、
  符号、`CastOpInterface`、`ViewLikeOpInterface` 等）：在 mlirformat 定义，也在 mlirformat 实现，写在 op 文件里。
- 涉及 **pass 过程**的（fold、canonicalization pattern、常量物化、bufferize、inline、ConvertToLLVM / ConvertToEmitC）：
  在 mlirpass 定义，并在 mlirpass 给 mlirformat 的 op 实现——本地 trait 给外部类型实现，孤儿规则允许。

## op 这一层

interface 的超 trait 是 `Op`；只读方法取 `&self`、`SSA` 和 `OpId`：

```rust
impl<'a> BranchOpInterface<'a> for CondBr<'a> {
    fn get_successor_operands<O: Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, index: u32)
        -> SuccessorOperands<'a>
    {
        group_successor(ssa, op, 1 + index as usize)
    }
    // ...
}
```

修改 IR 的方法是关联函数，取 `&mut SSA`（或 rewriter）和 `OpId`，自己用 `get::<Self>` 读 op——这样不会出现
借着 `SSA` 里的 op 又去改 `SSA` 的借用冲突。

## enum 这一层

每个 interface 附带一个 visitor 和一个 `…Ops` trait：

```rust
pub trait BranchOpInterfaceVisitor<'a> {
    type Out;
    fn visit<T: BranchOpInterface<'a>>(self, op: &T) -> Self::Out;
}

pub trait BranchOpInterfaceOps<'a> {
    fn visit_branch_op_interface<V: BranchOpInterfaceVisitor<'a>>(&self, v: V) -> Option<V::Out>;
}
```

`#[mlir::dialect]` 按方言的 `interfaces = [..]` 列表给方言 enum 写出 `…Ops`（一个 `match`，没列出的 op 返回 `None`），
`#[mlir::registry]` 委托给各个方言。辅助函数为调用方包好 visitor：

```rust
fn successor_operands<'a, O: Registry<'a> + BranchOpInterfaceOps<'a>>(ssa: &SSA<'a, O>, op: OpId, index: u32)
    -> Option<SuccessorOperands<'a>>;
```

pass 在约束里写明它需要的 interface：`fn run<O: Registry<'a> + BranchOpInterfaceOps<'a>>(..)`。

列了但没写 `impl` 编译报错；写了 `impl` 但没列，由验收脚本查出。
