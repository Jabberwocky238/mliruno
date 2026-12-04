#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GroupNonUniformShuffleXor`: Result is the Value of the invocation identified by the current     invocation’s id within the group xor’ed with Mask.
///
/// Result Type  must be a scalar or vector of floating-point type, integer
/// type, or Boolean type.
///
/// Execution is a Scope. It must be either Workgroup or Subgroup.
///
///  The type of Value must be the same as Result Type.
///
/// Mask  must be a scalar of integer type, whose Signedness operand is 0.
///
/// The resulting value is undefined if current invocation’s id within the
/// group xor’ed with Mask is an inactive invocation, or is greater than or
/// equal to the size of the group.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.GroupNonUniformShuffleXor <Subgroup> %val, %mask : f32, i32
/// ```
#[mlir::op("spirv.GroupNonUniformShuffleXor", format = "$execution_scope $value `,` $mask attr-dict `:` type($value) `,` type($mask)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("execution_scope" = C::DialectCases("spirv.scope", Pick::OneOf(&["CrossDevice", "Device", "Workgroup", "Subgroup", "Invocation", "QueueFamily", "ShaderCallKHR"]))), kinds(operands = [K::Any, K::Integer]))]
pub struct GroupNonUniformShuffleXorOp<'a> {
    #[slot(result)]
    pub value: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[attr(dialect = "spirv.scope")]
    pub execution_scope: Attribute<'a>,
    pub mask_ty: Type<'a>,
    pub result: Type<'a>,
}
