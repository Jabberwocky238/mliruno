#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `x86.avx512.mask.rndscale`: Masked roundscale op
///
/// The mask.rndscale op is an AVX512 specific op that can lower to the proper
/// LLVMAVX512 operation: `llvm.mask.rndscale.ps.512` or
/// `llvm.mask.rndscale.pd.512` instruction depending on the type of vectors it
/// is applied to.
///
/// #### From the Intel Intrinsics Guide:
///
/// Round packed floating-point elements in `a` to the number of fraction bits
/// specified by `imm`, and store the results in `dst` using writemask `k`
/// (elements are copied from src when the corresponding mask bit is not set).
#[mlir::op("x86.avx512.mask.rndscale", format = "$src `,` $k `,` $a `,` $imm `,` $rounding attr-dict `:` type($dst)", results(dst), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, X86IntrinsicOp), effects(), kinds(operands = [K::Vector, K::Integer, K::Vector, K::Any, K::Integer], results = [K::Vector]))]
pub struct MaskRndScaleOp<'a> {
    #[slot(dst)]
    pub src: ValueId,
    #[slot(k_ty)]
    pub k: ValueId,
    #[slot(dst)]
    pub a: ValueId,
    #[slot(imm_ty)]
    pub imm: ValueId,
    #[slot(rounding_ty)]
    pub rounding: ValueId,
    #[dtype(is = i32)]
    pub k_ty: Type<'a>,
    #[dtype(width = dst)]
    pub imm_ty: Type<'a>,
    #[dtype(is = i32)]
    pub rounding_ty: Type<'a>,
    pub dst: Type<'a>,
}
