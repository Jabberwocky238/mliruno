use super::*;

/// An operation to declare a function
#[mlir::op(
    "emitc.declare_func",
    format = "$sym_name attr-dict"
)]
pub struct DeclareFuncOp {
    pub sym_name: Attribute<'static>,
}
