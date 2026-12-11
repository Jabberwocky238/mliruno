use super::*;

/// Tcgen05 fence operations
#[mlir::op(
    "nvvm.tcgen05.fence",
    format = "$kind attr-dict"
)]
pub struct Tcgen05FenceOp {
    #[attr(dialect = "nvvm.tcgen05_fence")]
    pub kind: Attribute<'static>,
}
