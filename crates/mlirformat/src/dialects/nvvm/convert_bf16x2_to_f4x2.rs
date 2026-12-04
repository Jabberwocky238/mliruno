#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.convert.bf16x2.to.f4x2`: Convert an bf16x2 input to f4x2
///
/// This Op converts each of the given BF16 inputs in an bf16x2 vector to the specified fp4 type.
/// The result `dst` is returned as an i8 type where the converted values are
/// packed such that the value converted from the first element of `a` is
/// stored in the lower 4 bits of `dst` and the value converted from the second
/// element of `a` is stored in the upper 4 bits of `dst`.
/// The `relu` attribute, when set, lowers to the '.relu' variant of
/// the cvt instruction.
#[mlir::op("nvvm.convert.bf16x2.to.f4x2", format = "$src attr-dict `:` type($src) `->` type($dst) `(` $dstTy `)`", results(dst), ods("relu" = C::Bool), kinds(operands = [K::Vector], results = [K::Integer]))]
pub struct ConvertBF16x2ToF4x2Op<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'a>>,
    #[attr(name = "dstTy")]
    pub dst_ty: Attribute<'a>,
    pub src_ty: Type<'a>,
    #[dtype(is = i8)]
    pub dst: Type<'a>,
}
