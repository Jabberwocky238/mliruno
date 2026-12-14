use super::*;

#[mlir::op(
    "llvm.intr.coro.end",
    format = "$handle `,` $unwind `,` $retvals attr-dict `:` functional-type($handle $unwind $retvals, $res)",
    traits(LLVM_AnyPointer(handle), I1(unwind), AnyTypeOf<Token>(retvals), LLVM_Type(res))
)]
pub struct CoroEndOp {
    pub handle: ValueId,
    #[dtype(is = i1)]
    pub unwind: ValueId,
    #[dtype(is = token)]
    pub retvals: ValueId,
    pub res: Type<'static>,
}
