#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GroupNonUniformBroadcastFirst`: Broadcast the value from the active invocation with the lowest id in     the subgroup.
///
/// Result is the Value of the invocation from the active invocations with
/// the lowest id within the Execution scope to all active invocations
/// within the Execution scope.
///
/// Result Type must be a scalar or vector of floating-point type, integer
/// type, or Boolean type.
///
/// Execution must be Subgroup Scope.
///
/// The type of Value must be the same as Result Type.
///
/// #### Example:
///
/// ```mlir
/// %scalar_value = ... : f32
/// %vector_value = ... : vector<4xf32>
/// %0 = spirv.GroupNonUniformBroadcastFirst <Subgroup> %scalar_value : f32
/// %1 = spirv.GroupNonUniformBroadcastFirst <Subgroup> %vector_value : vector<4xf32>
/// ```
#[mlir::op("spirv.GroupNonUniformBroadcastFirst", format = "$execution_scope $value attr-dict `:` type($value)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("execution_scope" = C::DialectCases("spirv.scope", Pick::OneOf(&["CrossDevice", "Device", "Workgroup", "Subgroup", "Invocation", "QueueFamily", "ShaderCallKHR"]))))]
pub struct GroupNonUniformBroadcastFirstOp<'a> {
    #[slot(result)]
    pub value: ValueId,
    #[attr(dialect = "spirv.scope")]
    pub execution_scope: Attribute<'a>,
    pub result: Type<'a>,
}
