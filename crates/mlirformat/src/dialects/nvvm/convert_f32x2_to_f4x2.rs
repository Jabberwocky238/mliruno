#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.convert.f32x2.to.f4x2`: Convert a pair of float inputs to f4x2
///
/// This Op converts each of the given float inputs to the specified fp4 type.
/// The result `dst` is returned as an i8 type where the converted values are
/// packed such that the value converted from `a` is stored in the upper 4 bits
/// of `dst` and the value converted from `b` is stored in the lower 4 bits of
/// `dst`.
/// The `relu` attribute, when set, lowers to the '.relu' variant of
/// the cvt instruction.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#data-movement-and-conversion-instructions-cvt)
#[mlir::op("nvvm.convert.f32x2.to.f4x2", format = "$a `,` $b attr-dict `:` type($dst) `(` $dstTy `)`", results(dst), ods("relu" = C::Bool, "dstTy" = C::Type(None)), kinds(operands = [K::Float, K::Float], results = [K::Integer]))]
pub struct ConvertF32x2ToF4x2Op<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(b_ty)]
    pub b: ValueId,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'a>>,
    #[attr(name = "dstTy")]
    pub dst_ty: Attribute<'a>,
    #[dtype(is = f32)]
    pub a_ty: Type<'a>,
    #[dtype(is = f32)]
    pub b_ty: Type<'a>,
    #[dtype(is = i8)]
    pub dst: Type<'a>,
}
