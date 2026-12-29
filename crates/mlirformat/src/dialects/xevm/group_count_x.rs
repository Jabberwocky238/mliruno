use super::*;

use mlircontext::Attr;

#[mlir::op(
    "xevm.group_count.x",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AnyTypeOf<(I32, I64)>(res))
)]
pub struct GridDimXOp {
    pub range: Option<Attr>,
    pub res: Ty,
}
