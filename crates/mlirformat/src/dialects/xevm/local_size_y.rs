use super::*;

use mlircontext::Attr;

#[mlir::op(
    "xevm.local_size.y",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AnyTypeOf<(I32, I64)>(res))
)]
pub struct WorkgroupDimYOp {
    pub range: Option<Attr>,
    pub res: Ty,
}
