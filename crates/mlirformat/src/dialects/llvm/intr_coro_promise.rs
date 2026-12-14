use super::*;

#[mlir::op(
    "llvm.intr.coro.promise",
    format = "$handle `,` $align `,` $from attr-dict `:` functional-type($handle $align $from, $res)",
    traits(LLVM_AnyPointer(handle), I32(align), I1(from), LLVM_AnyPointer(res))
)]
pub struct CoroPromiseOp {
    pub handle: ValueId,
    #[dtype(is = i32)]
    pub align: ValueId,
    #[dtype(is = i1)]
    pub from: ValueId,
    pub res: Type<'static>,
}
