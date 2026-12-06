use super::*;

#[mlir::op(
    "llvm.switch", generic_only,
    traits(AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable, IsTerminator)
)]
pub struct SwitchOp {
    pub value: ValueId,
    #[name = "defaultOperands"]
    pub default_operands: Vec<ValueId>,
    #[name = "caseOperands"]
    pub case_operands: Vec<ValueId>,
    pub case_values: Option<Attribute<'static>>,
    #[attr(dense = "i32")]
    pub case_operand_segments: Attribute<'static>,
    #[attr(dense = "i32")]
    pub branch_weights: Option<Attribute<'static>>,
    #[successor(name = "defaultDestination")]
    pub default_destination: BlockId,
    #[successor(name = "caseDestinations")]
    pub case_destinations: Vec<BlockId>,
}
