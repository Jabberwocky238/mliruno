use super::*;

#[mlir::op(
    "gpu.printf",
    format = "$format attr-dict (`,` $args^ `:` type($args))?"
)]
pub struct PrintfOp {
    pub args: Vec<ValueId>,
    pub format: Attribute<'static>,
}
