use super::*;

#[mlir::op(
    "llvm.return",
    format = "attr-dict ($arg^ `:` type($arg))?",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, ReturnLike)
)]
pub struct ReturnOp {
    pub arg: Vec<ValueId>,
}
