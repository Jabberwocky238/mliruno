#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GroupNonUniformBallot`: Result is a bitfield value combining the Predicate value from all     invocations in the group that execute the same dynamic instance of this     instruction. The bit is set to one if the corresponding invocation is     active and the Predicate for that invocation evaluated to true;     otherwise, it is set to zero.
///
/// Result Type  must be a vector of four components of integer type scalar,
/// whose Signedness operand is 0.
///
/// Result is a set of bitfields where the first invocation is represented
/// in the lowest bit of the first vector component and the last (up to the
/// size of the group) is the higher bit number of the last bitmask needed
/// to represent all bits of the group invocations.
///
/// Execution must be Workgroup or Subgroup Scope.
///
/// Predicate must be a Boolean type.
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.GroupNonUniformBallot <Subgroup> %predicate : vector<4xi32>
/// ```
#[mlir::op("spirv.GroupNonUniformBallot", format = "$execution_scope $predicate attr-dict `:` type($result)", results(result), ods("execution_scope" = C::DialectCases("spirv.scope", Pick::OneOf(&["CrossDevice", "Device", "Workgroup", "Subgroup", "Invocation", "QueueFamily", "ShaderCallKHR"]))), kinds(operands = [K::Bool], results = [K::Vector]))]
pub struct GroupNonUniformBallotOp<'a> {
    #[slot(predicate_ty)]
    pub predicate: ValueId,
    #[attr(dialect = "spirv.scope")]
    pub execution_scope: Attribute<'a>,
    #[dtype(is = i1)]
    pub predicate_ty: Type<'a>,
    pub result: Type<'a>,
}
