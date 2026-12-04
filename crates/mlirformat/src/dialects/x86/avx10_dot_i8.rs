#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from x86.gen.rs ----

/// `x86.avx10.dot.i8`: AVX10 Dot Int8 op
///
/// The `dot` op is an AVX10-Int8 specific op that can lower to the proper
/// LLVMAVX10-INT8 operation `llvm.vpdpbssd.512`.
///
/// Multiply groups of 4 adjacent pairs of signed 8-bit integers in `a` with
/// corresponding signed 8-bit integers in `b`, producing 4 intermediate signed 16-bit
/// results. Sum these 4 results with the corresponding 32-bit integer in `w`, and
/// store the packed 32-bit results in `dst`.
///
/// Example:
/// ```mlir
/// %dst = x86.avx10.dot.i8 %w, %a, %b : vector<64xi8> -> vector<16xi32>
/// ```
#[mlir::op("x86.avx10.dot.i8", format = "$w `,` $a `,` $b attr-dict `:` type($a) `->` type($w)", results(dst), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, X86IntrinsicOp), effects(), kinds(operands = [K::Vector, K::Vector, K::Vector], results = [K::Vector]))]
pub struct AVX10DotInt8Op<'a> {
    #[slot(dst)]
    pub w: ValueId,
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(a_ty)]
    pub b: ValueId,
    pub a_ty: Type<'a>,
    pub dst: Type<'a>,
}
