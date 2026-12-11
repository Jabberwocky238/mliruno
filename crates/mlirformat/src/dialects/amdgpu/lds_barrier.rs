use super::*;

/// Barrier that includes a wait for LDS memory operations.
#[mlir::op(
    "amdgpu.lds_barrier",
    format = "attr-dict"
)]
pub struct LDSBarrierOp {
}
