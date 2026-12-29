use super::*;

use mlircontext::Attr;

/// It synchronizes memory accesses.
#[mlir::op(
    "xegpu.fence",
    format = "`memory_kind` `=` $memory_kind `,` `fence_scope` `=` $fence_scope attr-dict",
    traits(XegpuFence(memory_kind, fence_scope))
)]
pub struct FenceOp {
    #[attr(dialect = "xegpu<memory_space")]
    pub memory_kind: Attr,
    #[attr(dialect = "xegpu<fence_scope")]
    pub fence_scope: Attr,
}
