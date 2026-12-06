use super::*;

#[mlir::op(
    "llvm.switch",
    format = "$value `:` type($value) `,` $defaultDestination (`(` $defaultOperands^ `:` type($defaultOperands) `)`)? custom<SwitchOpCases>(ref(type($value)), $case_values, $caseDestinations, $caseOperands, type($caseOperands)) attr-dict",
    traits(AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable, IsTerminator)
)]
pub struct SwitchOp {
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(default_operands_ty, name = "defaultOperands")]
    pub default_operands: Vec<ValueId>,
    #[slot(case_operands_ty, name = "caseOperands", groups = "case_operand_segments")]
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
    pub value_ty: Type<'static>,
    pub default_operands_ty: Vec<Type<'static>>,
    pub case_operands_ty: Vec<Type<'static>>,
}
