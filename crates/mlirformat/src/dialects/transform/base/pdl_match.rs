use super::*;

#[mlir::op(
    "transform.pdl_match",
    format = "$pattern_name `in` $root attr-dict `:` functional-type(operands, results)",
    traits(PdlMatchAttrs(pattern_name))
)]
pub struct PDLMatchOp {
    pub root: ValueId,
    pub pattern_name: Attribute<'static>,
    pub matched: Type<'static>,
}
