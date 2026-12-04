#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.ConvertUToPtr`: Bit pattern-preserving conversion of an unsigned scalar integer     to a pointer.
///
/// Result Type must be a physical pointer type.
///
/// Integer Value must be a scalar of integer type, whose Signedness
/// operand is 0. If the bit width of Integer Value is smaller
/// than that of Result Type, the conversion zero extends Integer Value.
/// If the bit width of Integer Value is larger than that of Result Type,
/// the conversion truncates Integer Value.
///
/// For same-width Integer Value and Result Type, this is the same as OpBitcast.
///
/// #### Example:
///
/// ```mlir
/// %1 = spirv.ConvertUToPtr %0 :  i32 to !spirv.ptr<i32, Generic>
/// ```
#[mlir::op("spirv.ConvertUToPtr", format = "$operand attr-dict `:` type($operand) `to` type($result)", results(result), traits(UnsignedOp), kinds(operands = [K::Integer]))]
pub struct ConvertUToPtrOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
    pub result: Type<'a>,
}
