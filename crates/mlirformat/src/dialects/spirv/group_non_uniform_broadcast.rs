#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GroupNonUniformBroadcast`: Result is the Value of the invocation identified by the id Id to all     active invocations in the group.
///
/// Result Type  must be a scalar or vector of floating-point type, integer
/// type, or Boolean type.
///
/// Execution must be Workgroup or Subgroup Scope.
///
/// The type of Value must be the same as Result Type.
///
/// Id  must be a scalar of integer type, whose Signedness operand is 0.
///
/// Before version 1.5, Id must come from a constant instruction. Starting
/// with version 1.5, Id must be dynamically uniform.
///
/// The resulting value is undefined if Id is an inactive invocation, or is
/// greater than or equal to the size of the group.
///
/// #### Example:
///
/// ```mlir
/// %scalar_value = ... : f32
/// %vector_value = ... : vector<4xf32>
/// %id = ... : i32
/// %0 = spirv.GroupNonUniformBroadcast <Subgroup> %scalar_value, %id : f32, i32
/// %1 = spirv.GroupNonUniformBroadcast <Workgroup> %vector_value, %id :
///   vector<4xf32>, i32
/// ```
#[mlir::op("spirv.GroupNonUniformBroadcast", format = "$execution_scope $value `,` $id attr-dict `:` type($value) `,` type($id)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("execution_scope" = C::DialectCases("spirv.scope", Pick::OneOf(&["CrossDevice", "Device", "Workgroup", "Subgroup", "Invocation", "QueueFamily", "ShaderCallKHR"]))), kinds(operands = [K::Any, K::Integer]))]
pub struct GroupNonUniformBroadcastOp<'a> {
    #[slot(result)]
    pub value: ValueId,
    #[slot(id_ty)]
    pub id: ValueId,
    #[attr(dialect = "spirv.scope")]
    pub execution_scope: Attribute<'a>,
    pub id_ty: Type<'a>,
    pub result: Type<'a>,
}
