use super::*;

use mlircontext::Attr;

#[mlir::op(
    "xevm.lane_id",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(AnyTypeOf<(I32, I64)>(res))
)]
pub struct LaneIdOp {
    pub range: Option<Attr>,
    pub res: Ty,
}
