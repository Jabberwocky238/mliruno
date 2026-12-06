use super::*;

#[mlir::op(
    "llvm.indirectbr", generic_only,
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator)
)]
pub struct IndirectBrOp {
    pub addr: ValueId,
    #[name = "succOperands"]
    pub succ_operands: Vec<ValueId>,
    #[attr(dense = "i32")]
    pub indbr_operand_segments: Attribute<'static>,
    #[successor]
    pub successors: Vec<BlockId>,
}
