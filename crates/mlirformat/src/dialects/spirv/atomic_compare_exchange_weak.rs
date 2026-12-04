#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.AtomicCompareExchangeWeak`: Deprecated (use OpAtomicCompareExchange).
///
/// Has the same semantics as OpAtomicCompareExchange.
///
/// Memory must be a valid memory Scope.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.AtomicCompareExchangeWeak <Workgroup> <Acquire> <None>
///                                    %pointer, %value, %comparator
///                                    : !spirv.ptr<i32, WorkGroup>
/// ```
#[mlir::op("spirv.AtomicCompareExchangeWeak", format = "$memory_scope $equal_semantics $unequal_semantics $pointer `,` $value `,` $comparator attr-dict `:` type($pointer)", results(result), ods("memory_scope" = C::DialectCases("spirv.scope", Pick::OneOf(&["CrossDevice", "Device", "Workgroup", "Subgroup", "Invocation", "QueueFamily", "ShaderCallKHR"])), "equal_semantics" = C::Dialect("spirv.memory_semantics"), "unequal_semantics" = C::Dialect("spirv.memory_semantics")), kinds(operands = [K::Any, K::Integer, K::Integer], results = [K::Integer]))]
pub struct AtomicCompareExchangeWeakOp<'a> {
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
