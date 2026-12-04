#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GroupNonUniformAll`: Evaluates a predicate for all tangled invocations within the Execution     scope, resulting in true if predicate evaluates to true for all tangled     invocations within the Execution scope, otherwise the result is false.
///
/// Result Type must be a Boolean type.
///
/// Execution is the scope defining the scope restricted tangle affected by
/// this command. It must be Subgroup.
///
/// Predicate must be a Boolean type.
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
/// %predicate = ... : i1
/// %0 = spirv.GroupNonUniformAll <Subgroup> %predicate : i1
/// ```
#[mlir::op("spirv.GroupNonUniformAll", format = "$execution_scope $predicate attr-dict `:` type($result)", results(result), ods("execution_scope" = C::DialectCases("spirv.scope", Pick::OneOf(&["CrossDevice", "Device", "Workgroup", "Subgroup", "Invocation", "QueueFamily", "ShaderCallKHR"]))), kinds(operands = [K::Bool], results = [K::Bool]))]
pub struct GroupNonUniformAllOp<'a> {
    #[slot(predicate_ty)]
    pub predicate: ValueId,
    #[attr(dialect = "spirv.scope")]
    pub execution_scope: Attribute<'a>,
    #[dtype(is = i1)]
    pub predicate_ty: Type<'a>,
    #[dtype(is = i1)]
    pub result: Type<'a>,
}
