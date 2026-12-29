use super::*;

use mlircontext::Attr;

#[mlir::op(
    "nvvm.read.ptx.sreg.nclusterid.y",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(I32(res), Pure)
)]
pub struct ClusterDimYOp {
    #[attr(dialect = "llvm.constant_range")]
    pub range: Option<Attr>,
    pub res: Ty,
}
