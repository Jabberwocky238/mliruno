use super::*;

/// async call operation
#[mlir::op(
    "async.call",
    format = "$callee `(` $operands `)` attr-dict `:` functional-type($operands, $results)",
    traits(AnyType(operands), AnyTypeOf<Async_AnyValueOrTokenType>(results))
)]
pub struct CallOp {
    pub callee: Attribute<'static>,
    pub operands: Vec<ValueId>,
    pub arg_attrs: Option<Attribute<'static>>,
    pub res_attrs: Option<Attribute<'static>>,
    pub results: Vec<Type<'static>>,
}
