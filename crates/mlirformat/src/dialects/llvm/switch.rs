#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.switch", format = "$value `:` type($value) `,` $defaultDestination (`(` $defaultOperands^ `:` type($defaultOperands) `)`)? custom<SwitchOpCases>(ref(type($value)), $case_values, $caseDestinations, $caseOperands, type($caseOperands)) attr-dict", traits(AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable, IsTerminator), effects(), ods("case_operand_segments" = C::DenseArray { elem: Elem::Int(32), order: None, min: None }, "branch_weights" = C::DenseArray { elem: Elem::Int(32), order: None, min: None }))]
pub struct SwitchOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(default_operands_ty, name = "defaultOperands")]
    pub default_operands: Vec<ValueId>,
    #[slot(case_operands_ty, name = "caseOperands", groups = "case_operand_segments")]
    pub case_operands: Vec<ValueId>,
    pub case_values: Option<Attribute<'a>>,
    #[attr(dense = "i32")]
    pub case_operand_segments: Attribute<'a>,
    #[attr(dense = "i32")]
    pub branch_weights: Option<Attribute<'a>>,
    #[successor(name = "defaultDestination")]
    pub default_destination: BlockId,
    #[successor(name = "caseDestinations")]
    pub case_destinations: Vec<BlockId>,
    pub value_ty: Type<'a>,
    pub default_operands_ty: Vec<Type<'a>>,
    pub case_operands_ty: Vec<Type<'a>>,
}
