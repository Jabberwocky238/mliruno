use super::*;

#[mlir::op(
    "llvm.intr.coro.promise",
    format = "$handle `,` $align `,` $from attr-dict `:` functional-type($handle $align $from, $res)",
    results(res)
)]
pub struct CoroPromiseOp {
    #[slot(handle_ty)]
    pub handle: ValueId,
    #[slot(align_ty)]
    pub align: ValueId,
    #[slot(from_ty)]
    pub from: ValueId,
    pub handle_ty: Type<'static>,
    #[dtype(is = i32)]
    pub align_ty: Type<'static>,
    #[dtype(is = i1)]
    pub from_ty: Type<'static>,
    pub res: Type<'static>,
}
