#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GroupNonUniformShuffleDown`: Result is the Value of the invocation identified by the current     invocation’s id within the group + Delta.
///
/// Result Type  must be a scalar or vector of floating-point type, integer
/// type, or Boolean type.
///
/// Execution is a Scope. It must be either Workgroup or Subgroup.
///
///  The type of Value must be the same as Result Type.
///
/// Delta  must be a scalar of integer type, whose Signedness operand is 0.
///
/// Delta is treated as unsigned and the resulting value is undefined if
/// Delta is greater than or equal to the size of the group, or if the
/// current invocation’s id within the group + Delta is either an inactive
/// invocation or greater than or equal to the size of the group.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.GroupNonUniformShuffleDown <Subgroup> %val, %delta : f32, i32
/// ```
#[mlir::op("spirv.GroupNonUniformShuffleDown", format = "$execution_scope $value `,` $delta attr-dict `:` type($value) `,` type($delta)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("execution_scope" = C::DialectCases("spirv.scope", Pick::OneOf(&["CrossDevice", "Device", "Workgroup", "Subgroup", "Invocation", "QueueFamily", "ShaderCallKHR"]))), kinds(operands = [K::Any, K::Integer]))]
pub struct GroupNonUniformShuffleDownOp<'a> {
    #[slot(result)]
    pub value: ValueId,
    #[slot(delta_ty)]
    pub delta: ValueId,
    #[attr(dialect = "spirv.scope")]
    pub execution_scope: Attribute<'a>,
    pub delta_ty: Type<'a>,
    pub result: Type<'a>,
}
