#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.convert.f4x2.to.bf16x2`: Convert a pair of f4 inputs to bf16x2
///
/// This Op converts the given f4 inputs in a packed i8 to bf16.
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
/// // Basic conversion; the f4x2 source is packed in a single i8.
/// %res1 = nvvm.convert.f4x2.to.bf16x2 %src
///     : i8 (f4E2M1FN) -> vector<2xbf16>
///
/// // Conversion with relu and saturation.
/// %res2 = nvvm.convert.f4x2.to.bf16x2 %src
///     {relu = true, sat = #nvvm.sat_mode<satfinite>}
///     : i8 (f4E2M1FN) -> vector<2xbf16>
///
/// // Conversion with a packed ue8m0 scale-factor.
/// %res3 = nvvm.convert.f4x2.to.bf16x2 %src, %scaleFactor
///     : i8 (f4E2M1FN) -> vector<2xbf16>
/// ```
#[mlir::op("nvvm.convert.f4x2.to.bf16x2", format = "$src (`,` $scaleFactor^)? attr-dict `:` type($src) `(` $srcType `)` `->` type($dst)", results(dst), ods("sat" = C::DialectCases("nvvm.sat_mode", Pick::OneOf(&["none", "satfinite"])), "relu" = C::Bool), kinds(results = [K::Vector]))]
pub struct ConvertF4x2ToBF16x2Op<'a> {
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
    #[dtype(is = i8)]
    pub src_ty: Type<'a>,
    #[dtype(is = i16)]
    pub scale_factor_ty: Type<'a>,
    pub dst: Type<'a>,
}
