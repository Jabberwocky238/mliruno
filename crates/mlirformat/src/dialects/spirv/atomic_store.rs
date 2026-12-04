#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.AtomicStore`: Atomically store through Pointer using the given Semantics.
///
/// All subparts of Value are written atomically with respect to all other
/// atomic accesses to it within Scope.
///
/// The type of the value pointed to by Pointer must be the same as the type
/// of Value, and must be a scalar of integer type or floating-point type.
///
/// Memory is a memory Scope.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// spirv.AtomicStore <Workgroup> <Release> %pointer, %value :
///                   !spirv.ptr<i32, Workgroup>
/// ```
#[mlir::op("spirv.AtomicStore", format = "$memory_scope $semantics $pointer `,` $value attr-dict `:` type($pointer)", ods("memory_scope" = C::DialectCases("spirv.scope", Pick::OneOf(&["CrossDevice", "Device", "Workgroup", "Subgroup", "Invocation", "QueueFamily", "ShaderCallKHR"])), "semantics" = C::Dialect("spirv.memory_semantics")))]
pub struct AtomicStoreOp<'a> {
    #[slot(pointer_ty)]
    pub pointer: ValueId,
    #[slot(value_ty)]
    pub value: ValueId,
    #[attr(dialect = "spirv.scope")]
    pub memory_scope: Attribute<'a>,
    #[attr(dialect = "spirv.memory_semantics")]
    pub semantics: Attribute<'a>,
    pub pointer_ty: Type<'a>,
    #[dtype(el = pointer_ty)]
    pub value_ty: Type<'a>,
}
