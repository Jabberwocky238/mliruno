use super::*;

/// Function return operation
#[mlir::op(
    "emitc.return",
    format = "attr-dict ($operand^ `:` type($operand))?",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, NoMemoryEffect, ReturnLike)
)]
pub struct ReturnOp {
    pub operand: Option<ValueId>,
}
