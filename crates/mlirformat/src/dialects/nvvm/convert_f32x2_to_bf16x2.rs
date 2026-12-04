#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.convert.f32x2.to.bf16x2`: Convert two F32 values to packed bf16x2.
///
/// Converts two F32 values to packed bf16x2 format with
/// the specified rounding mode. The `src_hi` and `src_lo` parameters
/// correspond to operands `a` and `b` in the PTX ISA, respectively.
///
/// The `random_bits` parameter is required for stochastic rounding and
/// provides the [random bits](https://docs.nvidia.com/cuda/parallel-thread-execution/#cvt-rs-rbits-layout-bf16) to be used for the conversion.
///
/// The `relu` attribute clamps negative results to 0.
///
/// The `sat` attribute determines saturation behavior.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#data-movement-and-conversion-instructions-cvt)
#[mlir::op("nvvm.convert.f32x2.to.bf16x2", format = "$src_hi `,` $src_lo (`,` $random_bits^)? attr-dict `:` type($dst)", results(dst), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("rnd" = C::DialectCases("nvvm.fp_rnd_mode", Pick::OneOf(&["none", "rn", "rm", "rp", "rz", "rna", "rs"])), "sat" = C::DialectCases("nvvm.sat_mode", Pick::OneOf(&["none", "satfinite", "sat"])), "relu" = C::Bool), kinds(results = [K::Vector]))]
pub struct ConvertF32x2ToBF16x2Op<'a> {
    #[slot(src_hi_ty)]
    pub src_hi: ValueId,
    #[slot(src_lo_ty)]
    pub src_lo: ValueId,
    #[slot(random_bits_ty)]
    pub random_bits: Vec<ValueId>,
    #[attr(dialect = "nvvm.fp_rnd_mode", default = "<none>")]
    pub rnd: Option<Attribute<'a>>,
    #[attr(dialect = "nvvm.sat_mode", default = "<none>")]
    pub sat: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'a>>,
    #[dtype(is = f32)]
    pub src_hi_ty: Type<'a>,
    #[dtype(is = f32)]
    pub src_lo_ty: Type<'a>,
    #[dtype(is = i32)]
    pub random_bits_ty: Type<'a>,
    pub dst: Type<'a>,
}
