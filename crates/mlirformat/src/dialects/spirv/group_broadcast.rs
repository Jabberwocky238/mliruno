#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GroupBroadcast`: Broadcast the Value of the invocation identified by the local id LocalId     to the result of all invocations in the group.
///
/// All invocations of this module within Execution must reach this point of
/// execution.
///
/// Behavior is undefined if this instruction is used in control flow that
/// is non-uniform within Execution.
///
/// Result Type  must be a scalar or vector of floating-point type, integer
/// type, or Boolean type.
///
/// Execution must be Workgroup or Subgroup Scope.
///
/// The type of Value must be the same as Result Type.
///
/// LocalId must be an integer datatype. It can be a scalar, or a vector
/// with 2 components or a vector with 3 components. LocalId must be the
/// same for all invocations in the group.
///
/// #### Example:
///
/// ```mlir
/// %scalar_value = ... : f32
/// %vector_value = ... : vector<4xf32>
/// %scalar_localid = ... : i32
/// %vector_localid = ... : vector<3xi32>
/// %0 = spirv.GroupBroadcast <Subgroup> %scalar_value, %scalar_localid : f32, i32
/// %1 = spirv.GroupBroadcast <Workgroup> %vector_value, %vector_localid :
///   vector<4xf32>, vector<3xi32>
/// ```
#[mlir::op("spirv.GroupBroadcast", format = "$execution_scope $value `,` $localid attr-dict `:` type($value) `,` type($localid)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("execution_scope" = C::DialectCases("spirv.scope", Pick::OneOf(&["CrossDevice", "Device", "Workgroup", "Subgroup", "Invocation", "QueueFamily", "ShaderCallKHR"]))))]
pub struct GroupBroadcastOp<'a> {
    #[slot(result)]
    pub value: ValueId,
    #[slot(localid_ty)]
    pub localid: ValueId,
    #[attr(dialect = "spirv.scope")]
    pub execution_scope: Attribute<'a>,
    pub localid_ty: Type<'a>,
    pub result: Type<'a>,
}
