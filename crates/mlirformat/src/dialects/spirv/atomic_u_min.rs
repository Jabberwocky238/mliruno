#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.AtomicUMin`: Perform the following steps atomically with respect to any other atomic     accesses within Scope to the same location:
///
/// 1) load through Pointer to get an Original Value,
///
/// 2) get a New Value by finding the smallest unsigned integer of Original
/// Value and Value, and
///
/// 3) store the New Value back through Pointer.
///
/// The instruction’s result is the Original Value.
///
/// Result Type must be an integer type scalar.
///
///  The type of Value must be the same as Result Type.  The type of the
/// value pointed to by Pointer must be the same as Result Type.
///
/// Memory must be a valid memory Scope.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.AtomicUMin <Device> <None> %pointer, %value :
///                     !spirv.ptr<i32, StorageBuffer>
/// ```
#[mlir::op("spirv.AtomicUMin", format = "$memory_scope $semantics $pointer `,` $value attr-dict `:` type($pointer)", results(result), traits(UnsignedOp), ods("memory_scope" = C::DialectCases("spirv.scope", Pick::OneOf(&["CrossDevice", "Device", "Workgroup", "Subgroup", "Invocation", "QueueFamily", "ShaderCallKHR"])), "semantics" = C::Dialect("spirv.memory_semantics")), kinds(operands = [K::Any, K::Integer], results = [K::Integer]))]
pub struct AtomicUMinOp<'a> {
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
    #[dtype(el = pointer_ty)]
    pub result: Type<'a>,
}
