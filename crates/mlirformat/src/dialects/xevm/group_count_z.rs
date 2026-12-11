use super::*;

#[mlir::op(
    "xevm.group_count.z",
    format = "(`range` $range^)? attr-dict `:` type($res)"
)]
pub struct GridDimZOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
