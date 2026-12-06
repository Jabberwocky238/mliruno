use super::*;

#[mlir::op(
    "gpu.printf",
    format = "$format attr-dict (`,` $args^ `:` type($args))?"
)]
pub struct PrintfOp {
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    pub format: Attribute<'static>,
    pub args_ty: Vec<Type<'static>>,
}
