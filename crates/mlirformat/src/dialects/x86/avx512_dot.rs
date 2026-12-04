#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `x86.avx512.dot`: Dot BF16 op
///
/// The `dot` op is an AVX512-BF16 specific op that can lower to the proper
/// LLVMAVX512BF16 operation `llvm.dpbf16ps` depending on the width of MLIR
/// vectors it is applied to.
///
/// #### From the Intel Intrinsics Guide:
///
/// Compute dot-product of BF16 (16-bit) floating-point pairs in `a` and `b`,
/// accumulating the intermediate single-precision (32-bit) floating-point
/// elements with elements in `src`, and store the results in `dst`.
///
/// Example:
/// ```mlir
/// %dst = x86.avx512.dot %src, %a, %b : vector<32xbf16> -> vector<16xf32>
/// ```
#[mlir::op("x86.avx512.dot", format = "$src `,` $a `,` $b attr-dict `:` type($a) `->` type($src)", results(dst), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, X86IntrinsicOp), effects(), kinds(operands = [K::Vector, K::Vector, K::Vector], results = [K::Vector]))]
pub struct DotBF16Op<'a> {
    #[slot(dst)]
    pub src: ValueId,
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(a_ty)]
    pub b: ValueId,
    pub a_ty: Type<'a>,
    pub dst: Type<'a>,
}
