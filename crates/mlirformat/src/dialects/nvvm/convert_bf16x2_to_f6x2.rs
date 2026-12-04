#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.convert.bf16x2.to.f6x2`: Convert an bf16x2 input to f6x2
///
/// This Op converts each of the given BF16 inputs in an bf16x2 vector to the specified fp6 type. The result `dst` is
/// represented either as an i16 type or as a vector of two i8 types.
/// If `dst` is returned as an i16 type, the converted values are packed such
/// that the value converted from the first element of `a` is stored in the
/// lower 8 bits of `dst` with 2 MSB bits padded with zeros and the value
/// converted from the second element of `a` is stored in the upper 8 bits of
/// `dst` with 2 MSB bits padded with zeros.
/// If `dst` is returned as a vector type, each converted value is stored as an
/// i8 element in the vector with 2 MSB bits padded with zeros.
/// The `relu` attribute, when set, lowers to the '.relu' variant of
/// the cvt instruction.
#[mlir::op("nvvm.convert.bf16x2.to.f6x2", format = "$src attr-dict `:` type($src) `->` type($dst) `(` $dstTy `)`", results(dst), ods("relu" = C::Bool), kinds(operands = [K::Vector]))]
pub struct ConvertBF16x2ToF6x2Op<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'a>>,
    #[attr(name = "dstTy")]
    pub dst_ty: Attribute<'a>,
    pub src_ty: Type<'a>,
    pub dst: Type<'a>,
}
