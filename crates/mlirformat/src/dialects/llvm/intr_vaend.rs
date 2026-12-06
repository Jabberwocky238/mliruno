use super::*;

#[mlir::op(
    "llvm.intr.vaend",
    format = "$arg_list attr-dict `:` qualified(type($arg_list))"
)]
pub struct VaEndOp {
    #[slot(arg_list_ty)]
    pub arg_list: ValueId,
    pub arg_list_ty: Type<'static>,
}
