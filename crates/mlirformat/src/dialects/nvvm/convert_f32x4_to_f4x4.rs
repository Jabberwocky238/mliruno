#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.convert.f32x4.to.f4x4`: Convert vector<4xf32> to packed f4x4 with stochastic rounding (.rs) and satfinite
///
/// Converts a vector<4xf32> to packed f4x4 format using
/// stochastic rounding (.rs) mode with SATFINITE saturation. Randomness is
/// provided by the `rbits` parameter. The `dstTy` attribute specifies the
/// target floating-point format. The `relu` attribute clamps negative results to 0.
///
/// Note: These operations always use RS rounding mode and SATFINITE saturation mode.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#data-movement-and-conversion-instructions-cvt)
#[mlir::op("nvvm.convert.f32x4.to.f4x4", format = "$src `,` $rbits attr-dict `:` type($src) `->` type($dst) `(` $dstTy `)`", results(dst), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NVVMRequiresSM = [1003, 1033]), effects(), ods("relu" = C::Bool, "dstTy" = C::Type(None)), kinds(operands = [K::Vector, K::Integer], results = [K::Integer]))]
pub struct ConvertF32x4ToF4x4Op<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(rbits_ty)]
    pub rbits: ValueId,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'a>>,
    #[attr(name = "dstTy")]
    pub dst_ty: Attribute<'a>,
    pub src_ty: Type<'a>,
    #[dtype(is = i32)]
    pub rbits_ty: Type<'a>,
    #[dtype(is = i16)]
    pub dst: Type<'a>,
}
