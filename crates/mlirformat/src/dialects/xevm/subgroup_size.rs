use super::*;

use mlircontext::Attr;

#[mlir::op(
    "xevm.subgroup_size",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AnyTypeOf<(I32, I64)>(res))
)]
pub struct SubgroupSizeOp {
    pub range: Option<Attr>,
    pub res: Ty,
}
