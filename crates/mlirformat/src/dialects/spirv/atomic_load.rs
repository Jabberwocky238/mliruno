#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.AtomicLoad`: Atomically load through Pointer using the given Semantics.
///
/// All subparts of the value that is loaded are read atomically with respect
/// to all other atomic accesses to it within Scope.
///
/// Result Type must be a scalar of integer type or floating-point type.
///
/// The type of the value pointed to by Pointer must be the same as Result
/// Type.
///
/// Memory is a memory Scope.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.AtomicLoad <Workgroup> <Acquire> %pointer :
///                       !spirv.ptr<i32, Workgroup>
/// ```
#[mlir::op("spirv.AtomicLoad", format = "$memory_scope $semantics $pointer attr-dict `:` type($pointer)", results(result), ods("memory_scope" = C::DialectCases("spirv.scope", Pick::OneOf(&["CrossDevice", "Device", "Workgroup", "Subgroup", "Invocation", "QueueFamily", "ShaderCallKHR"])), "semantics" = C::Dialect("spirv.memory_semantics")))]
pub struct AtomicLoadOp<'a> {
    #[slot(pointer_ty)]
    pub pointer: ValueId,
    #[attr(dialect = "spirv.scope")]
    pub memory_scope: Attribute<'a>,
    #[attr(dialect = "spirv.memory_semantics")]
    pub semantics: Attribute<'a>,
    pub pointer_ty: Type<'a>,
    #[dtype(el = pointer_ty)]
    pub result: Type<'a>,
}
