use super::*;

#[mlir::op(
    "func.return",
    format = "attr-dict ($operands^ `:` type($operands))?",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, MemRefsNormalizable, NoMemoryEffect, ReturnLike)
)]
pub struct Return {
    pub operands: Vec<ValueId>,
}
