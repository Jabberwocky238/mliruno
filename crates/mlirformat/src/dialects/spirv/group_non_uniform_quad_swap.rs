#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GroupNonUniformQuadSwap`: Swap the Value of the invocation within the quad with another invocation     in the quad using Direction.
///
/// Result Type must be a scalar or vector of floating-point type, integer type,
/// or Boolean type.
///
/// Execution is a Scope, but has no effect on the behavior of this instruction.
/// It must be Subgroup.
///
/// The type of Value must be the same as Result Type.
///
/// Direction is the kind of swap to perform.
///
/// Direction must be a scalar of integer type, whose Signedness operand is 0.
///
/// Direction must come from a constant instruction.
///
/// The value returned in Result is the value provided to Value by another invocation
/// in the same quad scope instance. The invocation providing this value is
/// determined according to Direction.
///
/// A Direction of 0 indicates a horizontal swap;
/// - Invocations with quad indices of 0 and 1 swap values
/// - Invocations with quad indices of 2 and 3 swap values
/// A Direction of 1 indicates a vertical swap;
/// - Invocations with quad indices of 0 and 2 swap values
/// - Invocations with quad indices of 1 and 3 swap values
/// A Direction of 2 indicates a diagonal swap;
/// - Invocations with quad indices of 0 and 3 swap values
/// - Invocations with quad indices of 1 and 2 swap values
///
/// Direction must be one of the above values.
///
/// If a tangled invocation within the quad reads Value from an invocation not part
/// of the tangled invocation within the same quad, the resulting value is undefined.
///
/// An invocation will not execute a dynamic instance of this instruction (X') until
/// all invocations in its quad have executed all dynamic instances that are program-ordered
/// before X'.
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.GroupNonUniformQuadSwap <Subgroup> <Horizontal> %value : f32
/// %1 = spirv.GroupNonUniformQuadSwap <Subgroup> <Vertical> %value : vector<4xf32>
/// ```
#[mlir::op("spirv.GroupNonUniformQuadSwap", format = "$execution_scope $direction $value attr-dict `:` type($value)", results(result), ods("execution_scope" = C::DialectCases("spirv.scope", Pick::OneOf(&["CrossDevice", "Device", "Workgroup", "Subgroup", "Invocation", "QueueFamily", "ShaderCallKHR"])), "direction" = C::DialectCases("spirv.quad_swap_direction", Pick::OneOf(&["Horizontal", "Vertical", "Diagonal"]))))]
pub struct GroupNonUniformQuadSwapOp<'a> {
    #[slot(result)]
    pub value: ValueId,
    #[attr(dialect = "spirv.scope")]
    pub execution_scope: Attribute<'a>,
    #[attr(dialect = "spirv.quad_swap_direction")]
    pub direction: Attribute<'a>,
    pub result: Type<'a>,
}
