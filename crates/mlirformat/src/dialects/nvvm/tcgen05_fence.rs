use super::*;

use mlircontext::Attr;

/// Tcgen05 fence operations
#[mlir::op(
    "nvvm.tcgen05.fence",
    format = "$kind attr-dict",
    traits(AnyAttrOf<(NVVM_Tcgen05FenceKindAttr,)>(kind))
)]
pub struct Tcgen05FenceOp {
    #[attr(dialect = "nvvm.tcgen05_fence")]
    pub kind: Attr,
}
