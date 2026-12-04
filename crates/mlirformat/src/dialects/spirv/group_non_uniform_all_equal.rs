#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GroupNonUniformAllEqual`: Evaluates a value for all tangled invocations within the Execution     scope. The result is true if Value is equal for all tangled invocations     within the Execution scope. Otherwise, the result is false.
///
/// Result Type must be a Boolean type.
///
/// Execution is the scope defining the scope restricted tangle affected by
/// this command. It must be Subgroup.
///
/// Value must be a scalar or vector of floating-point type, integer type,
/// or Boolean type. The compare operation is based on this type, and if it
/// is a floating-point type, an ordered-and-equal compare is used.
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
/// %scalar_value = ... : f32
/// %vector_value = ... : vector<4xf32>
/// %0 = spirv.GroupNonUniformAllEqual <Subgroup> %scalar_value : f32, i1
/// %1 = spirv.GroupNonUniformAllEqual <Subgroup> %vector_value : vector<4xf32>, i1
/// ```
#[mlir::op("spirv.GroupNonUniformAllEqual", format = "$execution_scope $value attr-dict `:` type($value) `,` type($result)", results(result), ods("execution_scope" = C::DialectCases("spirv.scope", Pick::OneOf(&["CrossDevice", "Device", "Workgroup", "Subgroup", "Invocation", "QueueFamily", "ShaderCallKHR"]))), kinds(results = [K::Bool]))]
pub struct GroupNonUniformAllEqualOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[attr(dialect = "spirv.scope")]
    pub execution_scope: Attribute<'a>,
    pub value_ty: Type<'a>,
    #[dtype(is = i1)]
    pub result: Type<'a>,
}
