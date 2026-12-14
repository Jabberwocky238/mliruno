use super::*;

/// It synchronizes memory accesses.
#[mlir::op(
    "xegpu.fence",
    format = "`memory_kind` `=` $memory_kind `,` `fence_scope` `=` $fence_scope attr-dict",
    traits(Fence(memory_kind, fence_scope))
)]
pub struct FenceOp {
    #[attr(dialect = "xegpu<memory_space")]
    pub memory_kind: Attribute<'static>,
    #[attr(dialect = "xegpu<fence_scope")]
    pub fence_scope: Attribute<'static>,
}
