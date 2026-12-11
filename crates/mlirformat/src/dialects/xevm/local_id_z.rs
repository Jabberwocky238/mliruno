use super::*;

#[mlir::op(
    "xevm.local_id.z",
    format = "(`range` $range^)? attr-dict `:` type($res)"
)]
pub struct WorkitemIdZOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
