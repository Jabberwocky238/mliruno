use super::*;

#[mlir::op(
    "llvm.indirectbr", generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator)
)]
pub struct IndirectBrOp {
    #[slot(addr_ty)]
    pub addr: ValueId,
    #[slot(succ_operands_ty, name = "succOperands")]
    pub succ_operands: Vec<ValueId>,
    #[attr(dense = "i32")]
    pub indbr_operand_segments: Attribute<'static>,
    #[successor]
    pub successors: Vec<BlockId>,
    pub addr_ty: Type<'static>,
    pub succ_operands_ty: Vec<Type<'static>>,
}
