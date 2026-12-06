use super::*;

#[mlir::op(
    "func.call",
    format = "$callee `(` $operands `)` attr-dict `:` functional-type($operands, $results)",
    results(results),
    traits(MemRefsNormalizable)
)]
pub struct Call {
    pub callee: Attribute<'static>,
    #[slot(arg_types)]
    pub operands: Vec<ValueId>,
    pub arg_attrs: Option<Attribute<'static>>,
    pub res_attrs: Option<Attribute<'static>>,
    pub no_inline: bool,
    pub arg_types: Vec<Type<'static>>,
    pub results: Vec<Type<'static>>,
}
