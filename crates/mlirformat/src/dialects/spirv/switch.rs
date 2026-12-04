#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Switch`: Multi-way branch to one of the operand label `<id>`.
///
/// Selector must have a type of OpTypeInt. Selector is compared for equality to
/// the Target literals.
///
/// Default must be the `<id>` of a label. If Selector does not equal any of the
/// Target literals, control flow branches to the Default label `<id>`.
///
/// Target must be alternating scalar integer literals and the `<id>` of a label.
/// If Selector equals a literal, control flow branches to the following label
/// `<id>`. It is invalid for any two literal to be equal to each other. If Selector
/// does not equal any literal, control flow branches to the Default label `<id>`.
/// Each literal is interpreted with the type of Selector: The bit width of
/// Selector’s type is the width of each literal’s type. If this width is not a
/// multiple of 32-bits and the OpTypeInt Signedness is set to 1, the literal values
/// are interpreted as being sign extended.
///
/// If Selector is an OpUndef, behavior is undefined.
///
/// This instruction must be the last instruction in a block.
///
/// #### Example:
///
/// ```mlir
/// spirv.Switch %selector : si32, [
///   default: ^bb1(%a : i32),
///   0: ^bb1(%b : i32),
///   1: ^bb3(%c : i32)
/// ]
/// ```
#[mlir::op("spirv.Switch", format = "$selector `:` type($selector) `,` `[` `\\n` custom<SwitchOpCases>(ref(type($selector)),$defaultTarget, $defaultOperands, type($defaultOperands), $literals, $targets, $targetOperands, type($targetOperands)) `]` attr-dict", traits(AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable, IsTerminator), effects(), ods("case_operand_segments" = C::DenseArray { elem: Elem::Int(32), order: None, min: None }))]
pub struct SwitchOp<'a> {
    #[slot(selector_ty)]
    pub selector: ValueId,
    #[slot(default_operands_ty, name = "defaultOperands")]
    pub default_operands: Vec<ValueId>,
    #[slot(target_operands_ty, name = "targetOperands", groups = "case_operand_segments")]
    pub target_operands: Vec<ValueId>,
    pub literals: Option<Attribute<'a>>,
    #[attr(dense = "i32")]
    pub case_operand_segments: Attribute<'a>,
    #[successor(name = "defaultTarget")]
    pub default_target: BlockId,
    #[successor]
    pub targets: Vec<BlockId>,
    pub selector_ty: Type<'a>,
    pub default_operands_ty: Vec<Type<'a>>,
    pub target_operands_ty: Vec<Type<'a>>,
}
