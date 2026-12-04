#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `x86.avx512.cvt.packed.f32_to_bf16`: Convert packed F32 to packed BF16 Data.
///
/// The `convert_f32_to_bf16` op is an AVX512-BF16 specific op that can lower
/// to the proper LLVMAVX512BF16 operation `llvm.cvtneps2bf16` depending on
/// the width of MLIR vectors it is applied to.
///
/// #### From the Intel Intrinsics Guide:
///
/// Convert packed single-precision (32-bit) floating-point elements in `a` to
/// packed BF16 (16-bit) floating-point elements, and store the results in `dst`.
///
/// Example:
/// ```mlir
/// %dst = x86.avx512.cvt.packed.f32_to_bf16 %a : vector<8xf32> -> vector<8xbf16>
/// ```
#[mlir::op("x86.avx512.cvt.packed.f32_to_bf16", format = "$a attr-dict `:` type($a) `->` type($dst)", results(dst), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, X86IntrinsicOp), effects(), kinds(operands = [K::Vector], results = [K::Vector]))]
pub struct CvtPackedF32ToBF16Op<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    pub a_ty: Type<'a>,
    pub dst: Type<'a>,
}
