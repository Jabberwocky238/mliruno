use super::*;

#[mlir::op(
    "llvm.intr.coro.begin",
    format = "$token `,` $mem attr-dict `:` functional-type($token $mem, $res)",
    traits(AnyTypeOf<Token>(token), LLVM_AnyPointer(mem), LLVM_Type(res))
)]
pub struct CoroBeginOp {
    #[dtype(is = token)]
    pub token: ValueId,
    pub mem: ValueId,
    pub res: Type<'static>,
}
