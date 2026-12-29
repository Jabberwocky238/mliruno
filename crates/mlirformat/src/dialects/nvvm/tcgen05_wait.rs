use super::*;

/// Tcgen05 wait operations
#[mlir::op(
    "nvvm.tcgen05.wait",
    format = "$kind attr-dict"
)]
pub struct Tcgen05WaitOp {
    pub kind: Tcgen05WaitKind,
}
