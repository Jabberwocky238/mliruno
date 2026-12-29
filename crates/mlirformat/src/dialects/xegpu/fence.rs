use super::*;

/// It synchronizes memory accesses.
#[mlir::op(
    "xegpu.fence",
    format = "`memory_kind` `=` $memory_kind `,` `fence_scope` `=` $fence_scope attr-dict"
)]
pub struct FenceOp {
    pub memory_kind: MemorySpace,
    pub fence_scope: FenceScope,
}
