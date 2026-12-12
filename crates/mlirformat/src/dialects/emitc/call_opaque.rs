use super::*;

/// Opaque call operation
#[mlir::op(
    "emitc.call_opaque",
    format = "$callee `(` $arg_operands `)` prop-dict attr-dict `:` functional-type($arg_operands, results)"
)]
pub struct CallOpaqueOp {
    pub callee: String,
    pub args: Option<Attribute<'static>>,
    pub template_args: Option<Attribute<'static>>,
    pub arg_operands: Vec<ValueId>,
    pub result: Vec<Type<'static>>,
}
