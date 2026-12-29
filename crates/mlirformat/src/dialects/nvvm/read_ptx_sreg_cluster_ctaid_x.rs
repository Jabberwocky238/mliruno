use super::*;

use mlircontext::Attr;

#[mlir::op(
    "nvvm.read.ptx.sreg.cluster.ctaid.x",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(I32(res), Pure)
)]
pub struct BlockInClusterIdXOp {
    #[attr(dialect = "llvm.constant_range")]
    pub range: Option<Attr>,
    pub res: Ty,
}
