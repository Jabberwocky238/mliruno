use super::*;

#[mlir::op(
    "llvm.va_arg",
    format = "$arg attr-dict `:` functional-type($arg, $res)"
)]
pub struct VaArgOp {
    pub arg: ValueId,
    pub res: Type<'static>,
}
