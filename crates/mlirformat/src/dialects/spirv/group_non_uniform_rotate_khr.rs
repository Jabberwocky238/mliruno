#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GroupNonUniformRotateKHR`: Rotate values across invocations within a subgroup.
///
/// Return the Value of the invocation whose id within the group is calculated
/// as follows:
///
/// LocalId = SubgroupLocalInvocationId if Execution is Subgroup or
///           LocalInvocationId if Execution is Workgroup
/// RotationGroupSize = ClusterSize when ClusterSize is present, otherwise
/// RotationGroupSize = SubgroupMaxSize if the Kernel capability is declared
///                     and SubgroupSize if not.
/// Invocation ID = ( (LocalId + Delta) & (RotationGroupSize - 1) ) +
///                 (LocalId & ~(RotationGroupSize - 1))
///
/// Result Type must be a scalar or vector of floating-point type, integer
/// type, or Boolean type.
///
/// Execution is a Scope. It must be either Workgroup or Subgroup.
///
/// The type of Value must be the same as Result Type.
///
/// Delta must be a scalar of integer type, whose Signedness operand is 0.
/// Delta must be dynamically uniform within Execution.
///
/// Delta is treated as unsigned and the resulting value is undefined if the
/// selected lane is inactive.
///
/// ClusterSize is the size of cluster to use. ClusterSize must be a scalar of
/// integer type, whose Signedness operand is 0. ClusterSize must come from a
/// constant instruction. Behavior is undefined unless ClusterSize is at least
/// 1 and a power of 2. If ClusterSize is greater than the declared
/// SubGroupSize, executing this instruction results in undefined behavior.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %four = spirv.Constant 4 : i32
/// %0 = spirv.GroupNonUniformRotateKHR <Subgroup> %value, %delta : f32, i32 -> f32
/// %1 = spirv.GroupNonUniformRotateKHR <Workgroup> %value, %delta,
///      cluster_size(%four) : f32, i32, i32 -> f32
/// ```
#[mlir::op("spirv.GroupNonUniformRotateKHR", format = "$execution_scope $value `,` $delta (`,` `cluster_size` `(` $cluster_size^ `)`)? attr-dict `:` type($value) `,` type($delta) (`,` type($cluster_size)^)? `->` qualified(type($result))", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("execution_scope" = C::DialectCases("spirv.scope", Pick::OneOf(&["CrossDevice", "Device", "Workgroup", "Subgroup", "Invocation", "QueueFamily", "ShaderCallKHR"]))))]
pub struct GroupNonUniformRotateKHROp<'a> {
    #[slot(result)]
    pub value: ValueId,
    #[slot(delta_ty)]
    pub delta: ValueId,
    #[slot(cluster_size_ty)]
    pub cluster_size: Vec<ValueId>,
    #[attr(dialect = "spirv.scope")]
    pub execution_scope: Attribute<'a>,
    pub delta_ty: Type<'a>,
    pub cluster_size_ty: Vec<Type<'a>>,
    pub result: Type<'a>,
}
