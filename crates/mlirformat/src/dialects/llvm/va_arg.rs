use super::*;

#[mlir::op(
    "llvm.va_arg",
    format = "$arg attr-dict `:` functional-type($arg, $res)",
    results(res)
)]
pub struct VaArgOp {
    #[slot(arg_ty)]
    pub arg: ValueId,
    pub arg_ty: Type<'static>,
    pub res: Type<'static>,
}
