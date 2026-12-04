#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.convert.s2f6x2.to.bf16x2`: Convert s2f6x2 to bf16x2
///
/// This Op converts a pair of s2f6x2 inputs to bf16x2 type. The result `dst`
/// is represented as a vector of two bf16 elements.
///
/// The `relu` attribute, when set, lowers to the '.relu' variant
/// of the cvt instruction.
///
/// The optional scaling-factors for each of the inputs are provided through
/// the operand `scaleFactor` as a packed i16 type. Only `ue8m0` is supported
/// as the type of the scale-factor currently.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#data-movement-and-conversion-instructions-cvt)
#[mlir::op("nvvm.convert.s2f6x2.to.bf16x2", format = "$src (`,` $scaleFactor^)? attr-dict `:` type($src) `->` type($dst)", results(dst), ods("sat" = C::DialectCases("nvvm.sat_mode", Pick::OneOf(&["none", "satfinite", "sat"])), "relu" = C::Bool), kinds(results = [K::Vector]))]
pub struct ConvertS2F6x2ToBF16x2Op<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(scale_factor_ty, name = "scaleFactor")]
    pub scale_factor: Vec<ValueId>,
    #[attr(dialect = "nvvm.sat_mode", default = "<none>")]
    pub sat: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'a>>,
    pub src_ty: Type<'a>,
    #[dtype(is = i16)]
    pub scale_factor_ty: Type<'a>,
    pub dst: Type<'a>,
}
