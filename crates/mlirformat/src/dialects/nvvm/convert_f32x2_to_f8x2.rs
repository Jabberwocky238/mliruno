#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.convert.f32x2.to.f8x2`: Convert a pair of float inputs to f8x2
///
/// This Op converts each of the given float inputs to the specified fp8 type.
/// The result `dst` is represented as an i16 type or as a vector
/// of two i8 types.
/// If `dst` is returned as an i16 type, the converted values are packed such
/// that the value converted from `a` is stored in the upper 8 bits of `dst`
/// and the value converted from `b` is stored in the lower 8 bits of `dst`.
/// If `dst` is returned as a vector type, each converted value is stored as an
/// i8 element in the vector.
/// The `rnd` and `sat` attributes specify the rounding and saturation modes respectively.
/// The `relu` attribute, when set, lowers to the '.relu' variant of
/// the cvt instruction.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#data-movement-and-conversion-instructions-cvt)
#[mlir::op("nvvm.convert.f32x2.to.f8x2", format = "$a `,` $b attr-dict `:` type($dst) `(` $dstTy `)`", results(dst), ods("rnd" = C::DialectCases("nvvm.fp_rnd_mode", Pick::OneOf(&["none", "rn", "rm", "rp", "rz", "rna", "rs"])), "sat" = C::DialectCases("nvvm.sat_mode", Pick::OneOf(&["none", "satfinite", "sat"])), "relu" = C::Bool, "dstTy" = C::Type(None)), kinds(operands = [K::Float, K::Float]))]
pub struct ConvertF32x2ToF8x2Op<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(b_ty)]
    pub b: ValueId,
    #[attr(dialect = "nvvm.fp_rnd_mode", default = "<none>")]
    pub rnd: Option<Attribute<'a>>,
    #[attr(dialect = "nvvm.sat_mode", default = "<none>")]
    pub sat: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'a>>,
    #[attr(name = "dstTy")]
    pub dst_ty: Attribute<'a>,
    #[dtype(is = f32)]
    pub a_ty: Type<'a>,
    #[dtype(is = f32)]
    pub b_ty: Type<'a>,
    pub dst: Type<'a>,
}
