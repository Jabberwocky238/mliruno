use super::*;

/// Call operation
#[mlir::op(
    "emitc.call",
    format = "$callee `(` $operands `)` attr-dict `:` functional-type($operands, results)"
)]
pub struct CallOp {
    pub callee: Attribute<'static>,
    pub operands: Vec<ValueId>,
    pub arg_attrs: Option<Attribute<'static>>,
    pub res_attrs: Option<Attribute<'static>>,
    pub result: Vec<Type<'static>>,
}
