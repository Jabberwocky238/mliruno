#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.convert.f6x2.to.bf16x2`: Convert a pair of f6 inputs to bf16x2
///
/// This Op converts the given f6 inputs in a i8x2 vector to bf16.
///
/// The result `dst` is represented as a vector of bf16 elements.
///
/// The `relu` attribute, when set, lowers to the '.relu' variant of
/// the cvt instruction.
///
/// The `sat` attribute specifies the saturation mode.
///
/// The optional scaling-factors for each of the inputs are provided through
/// the operand `scaleFactor` as a packed i16 type. Only `ue8m0` is supported
/// as the type of the scale-factor currently.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#data-movement-and-conversion-instructions-cvt)
///
///
/// Example:
///
/// ```mlir
/// // Basic conversion from f6E2M3FN.
/// %res1 = nvvm.convert.f6x2.to.bf16x2 %src
///     : vector<2xi8> (f6E2M3FN) -> vector<2xbf16>
///
/// // Conversion from f6E3M2FN with relu and saturation.
/// %res2 = nvvm.convert.f6x2.to.bf16x2 %src
///     {relu = true, sat = #nvvm.sat_mode<satfinite>}
///     : vector<2xi8> (f6E3M2FN) -> vector<2xbf16>
///
/// // Conversion with a packed ue8m0 scale-factor.
/// %res3 = nvvm.convert.f6x2.to.bf16x2 %src, %scaleFactor
///     : vector<2xi8> (f6E2M3FN) -> vector<2xbf16>
/// ```
#[mlir::op("nvvm.convert.f6x2.to.bf16x2", format = "$src (`,` $scaleFactor^)? attr-dict `:` type($src) `(` $srcType `)` `->` type($dst)", results(dst), ods("sat" = C::DialectCases("nvvm.sat_mode", Pick::OneOf(&["none", "satfinite"])), "relu" = C::Bool), kinds(results = [K::Vector]))]
pub struct ConvertF6x2ToBF16x2Op<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(scale_factor_ty, name = "scaleFactor")]
    pub scale_factor: Vec<ValueId>,
    #[attr(name = "srcType")]
    pub src_type: Attribute<'a>,
    #[attr(dialect = "nvvm.sat_mode", default = "<none>")]
    pub sat: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'a>>,
    pub src_ty: Type<'a>,
    #[dtype(is = i16)]
    pub scale_factor_ty: Type<'a>,
    pub dst: Type<'a>,
}
