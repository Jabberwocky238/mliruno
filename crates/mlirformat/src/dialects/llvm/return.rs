use super::*;

#[mlir::op(
    "llvm.return",
    format = "attr-dict ($arg^ `:` type($arg))?",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, NoMemoryEffect, ReturnLike, LLVM_Type(arg), Return(arg))
)]
pub struct ReturnOp {
    pub arg: Vec<ValueId>,
}
