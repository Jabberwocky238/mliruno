use super::*;

#[mlir::op("func.call", format = "$callee `(` $operands `)` attr-dict `:` functional-type($operands, $results)", results(results), traits(MemRefsNormalizable), ods("callee" = C::FlatSymbolRef, "no_inline" = C::Unit))]
pub struct Call<'a> {
    pub callee: Attribute<'a>,
    #[slot(arg_types)]
    pub operands: Vec<ValueId>,
    pub arg_attrs: Option<Attribute<'a>>,
    pub res_attrs: Option<Attribute<'a>>,
    pub no_inline: bool,
    pub arg_types: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}
