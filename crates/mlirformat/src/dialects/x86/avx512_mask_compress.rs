#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `x86.avx512.mask.compress`: Masked compress op
///
/// The mask.compress op is an AVX512 specific op that can lower to the
/// `llvm.mask.compress` instruction. Instead of `src`, a constant vector
/// vector attribute `constant_src` may be specified. If neither `src` nor
/// `constant_src` is specified, the remaining elements in the result vector are
/// set to zero.
///
/// #### From the Intel Intrinsics Guide:
///
/// Contiguously store the active integer/floating-point elements in `a` (those
/// with their respective bit set in writemask `k`) to `dst`, and pass through the
/// remaining elements from `src`.
#[mlir::op("x86.avx512.mask.compress", format = "$k `,` $a (`,` $src^)? attr-dict `:` type($dst) (`,` type($src)^)?", results(dst), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, X86IntrinsicOp), effects(), kinds(results = [K::Vector]))]
pub struct MaskCompressOp<'a> {
    #[slot(k_ty)]
    pub k: ValueId,
    #[slot(dst)]
    pub a: ValueId,
    #[slot(src_ty)]
    pub src: Vec<ValueId>,
    pub constant_src: Option<Attribute<'a>>,
    #[dtype(i1 = dst)]
    pub k_ty: Type<'a>,
    pub src_ty: Vec<Type<'a>>,
    pub dst: Type<'a>,
}
