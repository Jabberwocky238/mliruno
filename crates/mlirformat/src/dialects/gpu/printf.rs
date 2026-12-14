use super::*;

#[mlir::op(
    "gpu.printf",
    format = "$format attr-dict (`,` $args^ `:` type($args))?",
    traits(WritesAny, StrAttr(format), AnyTypeOf<GPU_PrintfArg>(args))
)]
pub struct PrintfOp {
    pub args: Vec<ValueId>,
    pub format: Attribute<'static>,
}
