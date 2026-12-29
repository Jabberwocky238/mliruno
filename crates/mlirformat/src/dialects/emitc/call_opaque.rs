use super::*;

use mlircontext::Attr;

/// Opaque call operation
#[mlir::op(
    "emitc.call_opaque",
    format = "$callee `(` $arg_operands `)` prop-dict attr-dict `:` functional-type($arg_operands, results)"
)]
pub struct CallOpaqueOp {
    pub callee: String,
    pub args: Option<Attr>,
    pub template_args: Option<Attr>,
    pub arg_operands: Vec<ValueId>,
    pub result: Vec<Ty>,
}
