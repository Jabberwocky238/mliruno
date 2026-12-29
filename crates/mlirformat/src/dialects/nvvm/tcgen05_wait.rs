use super::*;

use mlircontext::Attr;

/// Tcgen05 wait operations
#[mlir::op(
    "nvvm.tcgen05.wait",
    format = "$kind attr-dict",
    traits(AnyAttrOf<(NVVM_Tcgen05WaitKindAttr,)>(kind))
)]
pub struct Tcgen05WaitOp {
    #[attr(dialect = "nvvm.tcgen05_wait")]
    pub kind: Attr,
}
