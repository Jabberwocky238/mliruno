use super::*;

use mlircontext::Attr;

#[mlir::op(
    "func.call",
    format = "$callee `(` $operands `)` attr-dict `:` functional-type($operands, $results)",
    traits(FlatSymbolRefAttr(callee), DictArrayAttr(arg_attrs, res_attrs), AnyType(operands, results))
)]
pub struct Call {
    pub callee: Attr,
    pub operands: Vec<ValueId>,
    pub arg_attrs: Option<Attr>,
    pub res_attrs: Option<Attr>,
    pub no_inline: bool,
    pub results: Vec<Ty>,
}
