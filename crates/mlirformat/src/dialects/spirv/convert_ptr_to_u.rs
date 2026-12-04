#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.ConvertPtrToU`: Bit pattern-preserving conversion of a pointer to     an unsigned scalar integer of possibly different bit width.
///
/// Result Type must be a scalar of integer type, whose Signedness operand is 0.
///
/// Pointer must be a physical pointer type. If the bit width of Pointer is
/// smaller than that of Result Type, the conversion zero extends Pointer.
/// If the bit width of Pointer is larger than that of Result Type,
/// the conversion truncates Pointer.
///
/// For same bit width Pointer and Result Type, this is the same as OpBitcast.
///
/// #### Example:
///
/// ```mlir
/// %1 = spirv.ConvertPtrToU %0 : !spirv.ptr<i32, Generic> to i32
/// ```
#[mlir::op("spirv.ConvertPtrToU", format = "$pointer attr-dict `:` type($pointer) `to` type($result)", results(result), kinds(results = [K::Integer]))]
pub struct ConvertPtrToUOp<'a> {
    #[slot(pointer_ty)]
    pub pointer: ValueId,
    pub pointer_ty: Type<'a>,
    pub result: Type<'a>,
}
