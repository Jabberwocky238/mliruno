#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `x86.avx512.vp2intersect`: Vp2Intersect op
///
/// The `vp2intersect` op is an AVX512 specific op that can lower to the proper
/// LLVMAVX512 operation: `llvm.vp2intersect.d.512` or
/// `llvm.vp2intersect.q.512` depending on the type of MLIR vectors it is
/// applied to.
///
/// #### From the Intel Intrinsics Guide:
///
/// Compute intersection of packed integer vectors `a` and `b`, and store
/// indication of match in the corresponding bit of two mask registers
/// specified by `k1` and `k2`. A match in corresponding elements of `a` and
/// `b` is indicated by a set bit in the corresponding bit of the mask
/// registers.
#[mlir::op("x86.avx512.vp2intersect", format = "$a `,` $b attr-dict `:` type($a)", results(k1, k2), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, X86IntrinsicOp), effects(), kinds(operands = [K::Vector, K::Vector], results = [K::Vector, K::Vector]))]
pub struct Vp2IntersectOp<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(a_ty)]
    pub b: ValueId,
    pub a_ty: Type<'a>,
    #[dtype(i1 = a_ty)]
    pub k1: Type<'a>,
    #[dtype(i1 = a_ty)]
    pub k2: Type<'a>,
}
