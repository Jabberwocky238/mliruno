use super::*;

use mlircontext::Attr;

#[mlir::op(
    "transform.pdl_match",
    format = "$pattern_name `in` $root attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, SymbolRefAttr(pattern_name))
)]
pub struct PDLMatchOp {
    pub root: ValueId,
    pub pattern_name: Attr,
    pub matched: Ty,
}
