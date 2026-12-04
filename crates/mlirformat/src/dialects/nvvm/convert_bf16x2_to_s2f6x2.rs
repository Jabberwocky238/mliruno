#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.convert.bf16x2.to.s2f6x2`: Convert a pair of BF16 inputs to S2F6x2
///
/// This Op converts each of the given BF16 inputs in a bf16x2 vector to the
/// S2F6x2 type. The result `dst` can be either a packed i16 type or a vector
/// of two i8 types.
/// If `dst` is returned as an i16 type, the converted values are packed such
/// that the value converted from the first element of `a` is stored in the
/// lower 8 bits of `dst` and the value converted from the second element of
/// `a` is stored in the upper 8 bits of `dst`.
/// If `dst` is returned as a vector type, each converted value is stored as an
/// i8 element in the vector.
/// The `relu` attribute, when set, lowers to the '.relu' variant
/// of the cvt instruction.
/// The optional scaling-factors for each of the inputs are provided through
/// the operand `scaleFactor` as a packed i16 type. Only `ue8m0` is supported
/// as the type of the scale-factor currently.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#data-movement-and-conversion-instructions-cvt)
#[mlir::op("nvvm.convert.bf16x2.to.s2f6x2", format = "$src (`,` $scaleFactor^)? attr-dict `:` type($src) `->` type($dst)", results(dst), ods("relu" = C::Bool))]
pub struct ConvertBF16x2ToS2F6x2Op<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(scale_factor_ty, name = "scaleFactor")]
    pub scale_factor: Vec<ValueId>,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'a>>,
    pub src_ty: Type<'a>,
    #[dtype(is = i16)]
    pub scale_factor_ty: Type<'a>,
    pub dst: Type<'a>,
}
