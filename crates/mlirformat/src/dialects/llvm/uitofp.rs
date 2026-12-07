use super::*;

#[mlir::op(
    "llvm.uitofp",
    format = "(`nneg` $nonNeg^)? $arg attr-dict `:` type($arg) `to` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct UIToFPOp {
    pub arg: ValueId,
    #[name = "nonNeg"]
    pub non_neg: bool,
    pub res: Type<'static>,
}
