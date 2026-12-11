use super::*;

#[mlir::op(
    "xevm.local_size.x",
    format = "(`range` $range^)? attr-dict `:` type($res)"
)]
pub struct WorkgroupDimXOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
