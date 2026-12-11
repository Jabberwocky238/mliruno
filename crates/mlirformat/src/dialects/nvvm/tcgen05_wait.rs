use super::*;

/// Tcgen05 wait operations
#[mlir::op(
    "nvvm.tcgen05.wait",
    format = "$kind attr-dict"
)]
pub struct Tcgen05WaitOp {
    #[attr(dialect = "nvvm.tcgen05_wait")]
    pub kind: Attribute<'static>,
}
