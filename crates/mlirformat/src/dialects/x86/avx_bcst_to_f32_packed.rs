#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `x86.avx.bcst_to_f32.packed`: AVX: Broadcasts BF16/F16 into packed F32 Data.
///
/// #### From the Intel Intrinsics Guide:
///
/// Convert scalar BF16 or F16 (16-bit) floating-point element stored at memory locations
/// starting at location `__A` to a single-precision (32-bit) floating-point,
/// broadcast it to packed single-precision (32-bit) floating-point elements,
/// and store the results in `dst`.
///
/// Example:
/// ```mlir
/// %dst = x86.avx.bcst_to_f32.packed %a : memref<1xbf16> -> vector<8xf32>
/// %dst = x86.avx.bcst_to_f32.packed %a : memref<1xf16> -> vector<8xf32>
/// ```
#[mlir::op("x86.avx.bcst_to_f32.packed", format = "$a attr-dict`:` type($a)`->` type($dst)", results(dst), traits(X86IntrinsicOp), effects(read(op)), kinds(operands = [K::MemRef], results = [K::Vector]))]
pub struct BcstToPackedF32Op<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    pub a_ty: Type<'a>,
    pub dst: Type<'a>,
}
