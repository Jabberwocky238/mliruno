use super::*;

use mlircontext::Attr;

/// async call operation
#[mlir::op(
    "async.call",
    format = "$callee `(` $operands `)` attr-dict `:` functional-type($operands, $results)",
    traits(AnyType(operands), AnyTypeOf<Async_AnyValueOrTokenType>(results))
)]
pub struct CallOp {
    pub callee: Attr,
    pub operands: Vec<ValueId>,
    pub arg_attrs: Option<Attr>,
    pub res_attrs: Option<Attr>,
    pub results: Vec<Ty>,
}
