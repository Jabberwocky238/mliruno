#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GroupNonUniformBallotFindLSB`: Find the least significant bit set to 1 in Value, considering only the     bits in Value required to represent all bits of the group's invocations.     If none of the considered bits is set to 1, the resulting value is     undefined.
///
/// Result Type must be a scalar of integer type, whose Signedness operand
/// is 0.
///
/// Execution is a Scope that identifies the group of invocations affected
/// by this command. It must be Subgroup.
///
/// Value must be a vector of four components of integer type scalar, whose
/// Width operand is 32 and whose Signedness operand is 0.
///
/// Value is a set of bitfields where the first invocation is represented in
/// the lowest bit of the first vector component and the last (up to the
/// size of the group) is the higher bit number of the last bitmask needed
/// to represent all bits of the group invocations.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %vector = ... : vector<4xi32>
/// %0 = spirv.GroupNonUniformBallotFindLSB <Subgroup> %vector : vector<4xi32>, i32
/// ```
#[mlir::op("spirv.GroupNonUniformBallotFindLSB", format = "$execution_scope $value attr-dict `:` type($value) `,` type($result)", results(result), ods("execution_scope" = C::DialectCases("spirv.scope", Pick::OneOf(&["CrossDevice", "Device", "Workgroup", "Subgroup", "Invocation", "QueueFamily", "ShaderCallKHR"]))), kinds(operands = [K::Vector]))]
pub struct GroupNonUniformBallotFindLSBOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[attr(dialect = "spirv.scope")]
    pub execution_scope: Attribute<'a>,
    pub value_ty: Type<'a>,
    pub result: Type<'a>,
}
