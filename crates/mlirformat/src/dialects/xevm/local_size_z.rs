use super::*;

#[mlir::op(
    "xevm.local_size.z",
    format = "(`range` $range^)? attr-dict `:` type($res)"
)]
pub struct WorkgroupDimZOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
