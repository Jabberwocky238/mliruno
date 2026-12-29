use super::*;

use mlircontext::Attr;

#[mlir::op(
    "xevm.local_id.x",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AnyTypeOf<(I32, I64)>(res))
)]
pub struct WorkitemIdXOp {
    pub range: Option<Attr>,
    pub res: Ty,
}
