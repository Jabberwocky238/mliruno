#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.BitFieldSExtract`: Extract a bit field from an object, with sign extension.
///
/// Results are computed per component.
///
/// Result Type must be a scalar or vector of integer type.
///
/// The type of Base must be the same as Result Type.
///
/// If Count is greater than 0: The bits of Base numbered in [Offset, Offset
/// + Count -  1] (inclusive) become the bits numbered [0, Count - 1] of the
/// result. The remaining bits of the result will all be the same as bit
/// Offset + Count -  1 of Base.
///
/// Count  must be an integer type scalar. Count is the number of bits
/// extracted from Base. It will be consumed as an unsigned value. Count can
/// be 0, in which case the result will be 0.
///
/// Offset  must be an integer type scalar. Offset is the lowest-order bit
/// of the bit field to extract from Base.  It will be consumed as an
/// unsigned value.
///
/// The resulting value is undefined if Count or Offset or their sum is
/// greater than the number of bits in the result.
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.BitFieldSExtract %base, %offset, %count : vector<3xi32>, i8, i8
/// ```
#[mlir::op("spirv.BitFieldSExtract", format = "$base `,` $offset `,` $count attr-dict `:` type($base) `,` type($offset) `,` type($count)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SignedOp), effects(), kinds(operands = [K::Any, K::Integer, K::Integer]))]
pub struct BitFieldSExtractOp<'a> {
    #[slot(result)]
    pub base: ValueId,
    #[slot(offset_ty)]
    pub offset: ValueId,
    #[slot(count_ty)]
    pub count: ValueId,
    pub offset_ty: Type<'a>,
    pub count_ty: Type<'a>,
    pub result: Type<'a>,
}
