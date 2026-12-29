use super::*;

use mlircontext::Attr;

#[mlir::op(
    "xevm.local_id.z",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AnyTypeOf<(I32, I64)>(res))
)]
pub struct WorkitemIdZOp {
    pub range: Option<Attr>,
    pub res: Ty,
}
