use super::*;

#[mlir::op(
    "xevm.subgroup_size",
    format = "(`range` $range^)? attr-dict `:` type($res)"
)]
pub struct SubgroupSizeOp {
    pub range: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
