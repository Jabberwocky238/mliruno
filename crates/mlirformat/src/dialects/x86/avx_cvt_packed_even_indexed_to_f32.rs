#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `x86.avx.cvt.packed.even.indexed_to_f32`: AVX: Convert packed BF16/F16 even-indexed elements into packed F32 Data.
///
/// #### From the Intel Intrinsics Guide:
///
/// Convert packed BF16 or F16 (16-bit) floating-point even-indexed elements stored at
/// memory locations starting at location `__A` to packed single-precision
/// (32-bit) floating-point elements, and store the results in `dst`.
///
/// Example:
/// ```mlir
/// %dst = x86.avx.cvt.packed.even.indexed_to_f32 %a : memref<16xbf16> -> vector<8xf32>
/// %dst = x86.avx.cvt.packed.even.indexed_to_f32 %a : memref<16xf16> -> vector<8xf32>
/// ```
#[mlir::op("x86.avx.cvt.packed.even.indexed_to_f32", format = "$a attr-dict`:` type($a)`->` type($dst)", results(dst), traits(X86IntrinsicOp), effects(read(op)), kinds(operands = [K::MemRef], results = [K::Vector]))]
pub struct CvtPackedEvenIndexedToF32Op<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    pub a_ty: Type<'a>,
    pub dst: Type<'a>,
}
