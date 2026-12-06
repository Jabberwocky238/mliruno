use super::*;

#[mlir::op(
    "llvm.zext",
    format = "(`nneg` $nonNeg^)? $arg attr-dict `:` type($arg) `to` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable)
)]
pub struct ZExtOp {
    pub arg: ValueId,
    #[name = "nonNeg"]
    #[attr]
    pub non_neg: bool,
    pub res: Type<'static>,
}
