#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.convert.f16x2.to.f8x2`: Convert an f16x2 input to f8x2
///
/// This Op converts the given f16 inputs in an f16x2 vector to the specified
/// f8 type.
/// The result `dst` is represented as an i16 type or as a vector
/// of two i8 types.
/// If `dst` is returned as an i16 type, the converted values from `a`
/// are packed such that the value converted from the first element of `a`
/// is stored in the upper 8 bits of `dst` and the value converted from the
/// second element of `a` is stored in the lower 8 bits of `dst`.
/// If `dst` is returned as a vector type, each converted value is stored as an
/// i8 element in the vector.
/// The `relu` attribute, when set, lowers to the '.relu' variant of
/// the cvt instruction.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#data-movement-and-conversion-instructions-cvt)
#[mlir::op("nvvm.convert.f16x2.to.f8x2", format = "$a attr-dict `:` type($a) `->` type($dst) `(` $dstTy `)`", results(dst), ods("relu" = C::Bool, "dstTy" = C::Type(None)), kinds(operands = [K::Vector]))]
pub struct ConvertF16x2ToF8x2Op<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'a>>,
    #[attr(name = "dstTy")]
    pub dst_ty: Attribute<'a>,
    pub a_ty: Type<'a>,
    pub dst: Type<'a>,
}
