use super::*;

use mlircontext::Attr;

#[mlir::op(
    "rocdl.workgroup.id.x",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(Pure, LLVM_Type(res))
)]
pub struct BlockIdXOp {
    #[attr(dialect = "llvm.constant_range")]
    pub range: Option<Attr>,
    pub res: Ty,
}
