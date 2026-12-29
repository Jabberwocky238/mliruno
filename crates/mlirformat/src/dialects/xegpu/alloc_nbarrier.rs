use super::*;

use mlircontext::Attr;

/// It allocates a set of named barriers.
#[mlir::op(
    "xegpu.alloc_nbarrier",
    format = "$nbarrier_num attr-dict",
    traits(AllocNbarrier(nbarrier_num), I64Attr(nbarrier_num))
)]
pub struct AllocNbarrierOp {
    #[attr(int = "i64")]
    pub nbarrier_num: Attr,
}
