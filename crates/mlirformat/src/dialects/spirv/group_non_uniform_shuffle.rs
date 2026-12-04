#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GroupNonUniformShuffle`: Result is the Value of the invocation identified by the id Id.
///
/// Result Type  must be a scalar or vector of floating-point type, integer
/// type, or Boolean type.
///
/// Execution is a Scope. It must be either Workgroup or Subgroup.
///
///  The type of Value must be the same as Result Type.
///
/// Id  must be a scalar of integer type, whose Signedness operand is 0.
///
/// The resulting value is undefined if Id is an inactive invocation, or is
/// greater than or equal to the size of the group.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.GroupNonUniformShuffle <Subgroup> %val, %id : f32, i32
/// ```
#[mlir::op("spirv.GroupNonUniformShuffle", format = "$execution_scope $value `,` $id attr-dict `:` type($value) `,` type($id)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("execution_scope" = C::DialectCases("spirv.scope", Pick::OneOf(&["CrossDevice", "Device", "Workgroup", "Subgroup", "Invocation", "QueueFamily", "ShaderCallKHR"]))), kinds(operands = [K::Any, K::Integer]))]
pub struct GroupNonUniformShuffleOp<'a> {
    #[slot(result)]
    pub value: ValueId,
    #[slot(id_ty)]
    pub id: ValueId,
    #[attr(dialect = "spirv.scope")]
    pub execution_scope: Attribute<'a>,
    pub id_ty: Type<'a>,
    pub result: Type<'a>,
}
