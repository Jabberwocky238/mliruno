use super::*;

#[mlir::op(
    "xevm.local_id.x",
    format = "(`range` $range^)? attr-dict `:` type($res)"
)]
pub struct WorkitemIdXOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
