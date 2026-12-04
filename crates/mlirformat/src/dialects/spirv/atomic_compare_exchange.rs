#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.AtomicCompareExchange`: Perform the following steps atomically with respect to any other atomic     accesses within Scope to the same location:
///
/// 1) load through Pointer to get an Original Value,
///
/// 2) get a New Value from Value only if Original Value equals Comparator,
/// and
///
/// 3) store the New Value back through Pointer'only if 'Original Value
/// equaled Comparator.
///
/// The instruction's result is the Original Value.
///
/// Result Type must be an integer type scalar.
///
/// Use Equal for the memory semantics of this instruction when Value and
/// Original Value compare equal.
///
/// Use Unequal for the memory semantics of this instruction when Value and
/// Original Value compare unequal. Unequal must not be set to Release or
/// Acquire and Release. In addition, Unequal cannot be set to a stronger
/// memory-order then Equal.
///
///  The type of Value must be the same as Result Type.  The type of the
/// value pointed to by Pointer must be the same as Result Type.  This type
/// must also match the type of Comparator.
///
/// Memory is a memory Scope.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```text
/// %0 = spirv.AtomicCompareExchange <Workgroup> <Acquire> <None>
///                                 %pointer, %value, %comparator
///                                 : !spirv.ptr<i32, WorkGroup>
/// ```
#[mlir::op("spirv.AtomicCompareExchange", format = "$memory_scope $equal_semantics $unequal_semantics $pointer `,` $value `,` $comparator attr-dict `:` type($pointer)", results(result), ods("memory_scope" = C::DialectCases("spirv.scope", Pick::OneOf(&["CrossDevice", "Device", "Workgroup", "Subgroup", "Invocation", "QueueFamily", "ShaderCallKHR"])), "equal_semantics" = C::Dialect("spirv.memory_semantics"), "unequal_semantics" = C::Dialect("spirv.memory_semantics")), kinds(operands = [K::Any, K::Integer, K::Integer], results = [K::Integer]))]
pub struct AtomicCompareExchangeOp<'a> {
    #[slot(pointer_ty)]
    pub pointer: ValueId,
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(comparator_ty)]
    pub comparator: ValueId,
    #[attr(dialect = "spirv.scope")]
    pub memory_scope: Attribute<'a>,
    #[attr(dialect = "spirv.memory_semantics")]
    pub equal_semantics: Attribute<'a>,
    #[attr(dialect = "spirv.memory_semantics")]
    pub unequal_semantics: Attribute<'a>,
    pub pointer_ty: Type<'a>,
    #[dtype(el = pointer_ty)]
    pub value_ty: Type<'a>,
    #[dtype(el = pointer_ty)]
    pub comparator_ty: Type<'a>,
    #[dtype(el = pointer_ty)]
    pub result: Type<'a>,
}
