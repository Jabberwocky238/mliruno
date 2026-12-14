use super::*;

#[mlir::op(
    "func.call",
    format = "$callee `(` $operands `)` attr-dict `:` functional-type($operands, $results)",
    traits(MemRefsNormalizable, FlatSymbolRefAttr(callee), DictArrayAttr(arg_attrs, res_attrs), AnyType(operands, results))
)]
pub struct Call {
    pub callee: Attribute<'static>,
    pub operands: Vec<ValueId>,
    pub arg_attrs: Option<Attribute<'static>>,
    pub res_attrs: Option<Attribute<'static>>,
    pub no_inline: bool,
    pub results: Vec<Type<'static>>,
}
