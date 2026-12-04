#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GroupNonUniformFMin`: A floating point minimum group operation of all Value operands     contributed by active invocations in the group.
///
/// Result Type  must be a scalar or vector of floating-point type.
///
/// Execution must be Workgroup or Subgroup Scope.
///
/// The identity I for Operation is +INF. If Operation is ClusteredReduce,
/// ClusterSize must be specified.
///
///  The type of Value must be the same as Result Type.  The method used to
/// perform the group operation on the contributed Value(s) from active
/// invocations is implementation defined. From the set of Value(s) provided
/// by active invocations within a subgroup, if for any two Values one of
/// them is a NaN, the other is chosen. If all Value(s) that are used by the
/// current invocation are NaN, then the result is an undefined value.
///
/// ClusterSize is the size of cluster to use. ClusterSize must be a scalar
/// of integer type, whose Signedness operand is 0. ClusterSize must come
/// from a constant instruction. ClusterSize must be at least 1, and must be
/// a power of 2. If ClusterSize is greater than the declared SubGroupSize,
/// executing this instruction results in undefined behavior.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %four = spirv.Constant 4 : i32
/// %scalar = ... : f32
/// %vector = ... : vector<4xf32>
/// %0 = spirv.GroupNonUniformFMin <Workgroup> <Reduce> %scalar : f32 -> i32
/// %1 = spirv.GroupNonUniformFMin <Subgroup> <ClusteredReduce> %vector cluster_size(%four) : vector<4xf32>, i32 -> vector<4xf32>
/// ```
#[mlir::op("spirv.GroupNonUniformFMin", format = "$execution_scope $group_operation $value (`cluster_size``(` $cluster_size^ `)`)? attr-dict `:` type($value) (`,` type($cluster_size)^)? `->` qualified(type($result))", results(result), ods("execution_scope" = C::DialectCases("spirv.scope", Pick::OneOf(&["CrossDevice", "Device", "Workgroup", "Subgroup", "Invocation", "QueueFamily", "ShaderCallKHR"])), "group_operation" = C::DialectCases("spirv.group_operation", Pick::OneOf(&["Reduce", "InclusiveScan", "ExclusiveScan", "ClusteredReduce", "PartitionedReduceNV", "PartitionedInclusiveScanNV", "PartitionedExclusiveScanNV"]))))]
pub struct GroupNonUniformFMinOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(cluster_size_ty)]
    pub cluster_size: Vec<ValueId>,
    #[attr(dialect = "spirv.scope")]
    pub execution_scope: Attribute<'a>,
    #[attr(dialect = "spirv.group_operation")]
    pub group_operation: Attribute<'a>,
    pub value_ty: Type<'a>,
    pub cluster_size_ty: Vec<Type<'a>>,
    pub result: Type<'a>,
}
