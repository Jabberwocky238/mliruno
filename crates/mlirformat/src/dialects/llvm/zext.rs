use super::*;

#[mlir::op(
    "llvm.zext",
    format = "(`nneg` $nonNeg^)? $arg attr-dict `:` type($arg) `to` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct ZExtOp {
    pub arg: ValueId,
    #[name = "nonNeg"]
    pub non_neg: bool,
    pub res: Type<'static>,
}
