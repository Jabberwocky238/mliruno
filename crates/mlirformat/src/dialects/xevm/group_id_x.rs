use super::*;

#[mlir::op(
    "xevm.group_id.x",
    format = "(`range` $range^)? attr-dict `:` type($res)"
)]
pub struct WorkgroupIdXOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
