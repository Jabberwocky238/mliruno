use super::*;

use mlircontext::Attr;

#[mlir::op(
    "xevm.subgroup_id",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AnyTypeOf<(I32, I64)>(res))
)]
pub struct SubgroupIdOp {
    pub range: Option<Attr>,
    pub res: Ty,
}
