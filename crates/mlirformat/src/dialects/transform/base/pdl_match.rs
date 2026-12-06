use super::*;

#[mlir::op(
    "transform.pdl_match",
    format = "$pattern_name `in` $root attr-dict `:` functional-type(operands, results)",
    results(matched)
)]
pub struct PDLMatchOp {
    #[slot(root_ty)]
    pub root: ValueId,
    pub pattern_name: Attribute<'static>,
    pub root_ty: Type<'static>,
    pub matched: Type<'static>,
}
