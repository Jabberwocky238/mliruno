use super::*;

#[mlir::op(
    "xevm.group_count.y",
    format = "(`range` $range^)? attr-dict `:` type($res)"
)]
pub struct GridDimYOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
