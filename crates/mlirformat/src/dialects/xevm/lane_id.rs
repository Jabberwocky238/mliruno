use super::*;

#[mlir::op(
    "xevm.lane_id",
    format = "(`range` $range^)? attr-dict `:` type($res)"
)]
pub struct LaneIdOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
