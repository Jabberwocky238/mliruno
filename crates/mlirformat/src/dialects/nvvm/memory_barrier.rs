use super::*;

/// Memory barrier operation
#[mlir::op(
    "nvvm.memory.barrier",
    format = "$scope attr-dict"
)]
pub struct MembarOp {
    pub scope: MemScopeKind,
}
