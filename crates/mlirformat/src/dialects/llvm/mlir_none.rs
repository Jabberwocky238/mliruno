use super::*;

#[mlir::op(
    "llvm.mlir.none",
    format = "attr-dict `:` type($res)",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct NoneTokenOp {
    #[dtype(is = token)]
    pub res: Type<'static>,
}
