use super::*;

#[mlir::op(
    "xevm.local_id.y",
    format = "(`range` $range^)? attr-dict `:` type($res)"
)]
pub struct WorkitemIdYOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
