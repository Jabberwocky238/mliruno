use super::*;

use mlircontext::Attr;

/// Call operation
#[mlir::op(
    "emitc.call",
    format = "$callee `(` $operands `)` attr-dict `:` functional-type($operands, results)"
)]
pub struct CallOp {
    pub callee: Attr,
    pub operands: Vec<ValueId>,
    pub arg_attrs: Option<Attr>,
    pub res_attrs: Option<Attr>,
    pub result: Vec<Ty>,
}
