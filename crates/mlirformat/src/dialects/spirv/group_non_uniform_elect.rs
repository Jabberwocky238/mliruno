#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GroupNonUniformElect`: Result is true only in the active invocation with the lowest id in the     group, otherwise result is false.
///
/// Result Type must be a Boolean type.
///
/// Execution must be Workgroup or Subgroup Scope.
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.GroupNonUniformElect <Workgroup> : i1
/// ```
#[mlir::op("spirv.GroupNonUniformElect", format = "$execution_scope attr-dict `:` type($result)", results(result), ods("execution_scope" = C::DialectCases("spirv.scope", Pick::OneOf(&["CrossDevice", "Device", "Workgroup", "Subgroup", "Invocation", "QueueFamily", "ShaderCallKHR"]))), kinds(results = [K::Bool]))]
pub struct GroupNonUniformElectOp<'a> {
    #[attr(dialect = "spirv.scope")]
    pub execution_scope: Attribute<'a>,
    #[dtype(is = i1)]
    pub result: Type<'a>,
}
