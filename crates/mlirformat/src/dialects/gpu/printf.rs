use super::*;

use mlircontext::Attr;

#[mlir::op(
    "gpu.printf",
    format = "$format attr-dict (`,` $args^ `:` type($args))?",
    traits(WritesAny, StrAttr(format), AnyTypeOf<GPU_PrintfArg>(args))
)]
pub struct PrintfOp {
    pub args: Vec<ValueId>,
    pub format: Attr,
}
