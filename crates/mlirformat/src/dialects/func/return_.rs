use super::*;

#[mlir::op(
    "func.return",
    format = "attr-dict ($operands^ `:` type($operands))?",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, MemRefsNormalizable, NoMemoryEffect, ReturnLike, HasParent(FuncOp), AnyType(operands), ReturnMatchesFunc(operands))
)]
pub struct Return {
    pub operands: Vec<ValueId>,
}
