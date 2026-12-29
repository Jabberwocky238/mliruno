use super::*;

use mlircontext::Attr;

#[mlir::op(
    "rocdl.workitem.id.y",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(Pure, LLVM_Type(res))
)]
pub struct ThreadIdYOp {
    #[attr(dialect = "llvm.constant_range")]
    pub range: Option<Attr>,
    pub res: Ty,
}
