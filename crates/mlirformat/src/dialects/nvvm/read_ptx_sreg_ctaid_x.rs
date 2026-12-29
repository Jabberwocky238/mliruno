use super::*;

use mlircontext::Attr;

#[mlir::op(
    "nvvm.read.ptx.sreg.ctaid.x",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(I32(res), Pure)
)]
pub struct BlockIdXOp {
    #[attr(dialect = "llvm.constant_range")]
    pub range: Option<Attr>,
    pub res: Ty,
}
