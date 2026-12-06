use super::*;

#[mlir::op(
    "llvm.intr.vastart",
    format = "$arg_list attr-dict `:` qualified(type($arg_list))"
)]
pub struct VaStartOp {
    #[slot(arg_list_ty)]
    pub arg_list: ValueId,
    pub arg_list_ty: Type<'static>,
}
