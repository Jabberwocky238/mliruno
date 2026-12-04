#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GroupNonUniformBallotBitCount`: Result is the number of bits that are set to 1 in Value, considering     only the bits in Value required to represent all bits of the scope     restricted tangle.
///
/// Result Type must be a scalar of integer type, whose Signedness operand
/// is 0.
///
/// Execution is the scope defining the scope restricted tangle affected by
/// this command. It must be Subgroup.
///
/// The identity I for Operation is 0.
///
/// Value must be a vector of four components of integer type scalar, whose
/// Width operand is 32 and whose Signedness operand is 0.
///
/// Value is a set of bitfields where the first invocation is represented in
/// the lowest bit of the first vector component and the last (up to the
/// size of the scope) is the higher bit number of the last bitmask needed
/// to represent all bits of the invocations in the scope restricted tangle.
///
/// An invocation will not execute a dynamic instance of this instruction
/// (X') until all invocations in its scope restricted tangle have executed
/// all dynamic instances that are program-ordered before X'.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %count = spirv.GroupNonUniformBallotBitCount <Subgroup> <Reduce> %val : vector<4xi32> -> i32
/// ```
#[mlir::op("spirv.GroupNonUniformBallotBitCount", format = "$execution_scope $group_operation $value attr-dict `:` type($value) `->` type($result)", results(result), ods("execution_scope" = C::DialectCases("spirv.scope", Pick::OneOf(&["CrossDevice", "Device", "Workgroup", "Subgroup", "Invocation", "QueueFamily", "ShaderCallKHR"])), "group_operation" = C::DialectCases("spirv.group_operation", Pick::OneOf(&["Reduce", "InclusiveScan", "ExclusiveScan", "ClusteredReduce", "PartitionedReduceNV", "PartitionedInclusiveScanNV", "PartitionedExclusiveScanNV"]))), kinds(operands = [K::Vector]))]
pub struct GroupNonUniformBallotBitCountOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[attr(dialect = "spirv.scope")]
    pub execution_scope: Attribute<'a>,
    #[attr(dialect = "spirv.group_operation")]
    pub group_operation: Attribute<'a>,
    pub value_ty: Type<'a>,
    pub result: Type<'a>,
}
