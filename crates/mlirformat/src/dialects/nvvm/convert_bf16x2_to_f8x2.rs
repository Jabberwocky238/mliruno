#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.convert.bf16x2.to.f8x2`: Convert a pair of bf16 inputs to f8x2
///
/// This Op converts the given bf16 inputs in a bf16x2 vector to the specified
/// f8 type. The result `dst` is represented either as a packed i16 type or as
/// a vector of two i8 types.
/// If `dst` is returned as an i16 type, the converted values are packed such
/// that the value converted from the first element of `a` is stored in the
/// lower 8 bits of `dst` and the value converted from the second element of
/// `a` is stored in the upper 8 bits of `dst`.
/// If `dst` is returned as a vector type, each converted value is stored as an
/// i8 element in the vector.
/// The `rnd` and `sat` attributes specify the rounding and saturation modes
/// respectively.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#data-movement-and-conversion-instructions-cvt)
#[mlir::op("nvvm.convert.bf16x2.to.f8x2", format = "$src attr-dict `:` type($src) `->` type($dst) `(` $dstTy `)`", results(dst), ods("rnd" = C::DialectCases("nvvm.fp_rnd_mode", Pick::OneOf(&["none", "rn", "rm", "rp", "rz", "rna", "rs"])), "sat" = C::DialectCases("nvvm.sat_mode", Pick::OneOf(&["none", "satfinite", "sat"])), "relu" = C::Bool), kinds(operands = [K::Vector]))]
pub struct ConvertBF16x2ToF8x2Op<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[attr(dialect = "nvvm.fp_rnd_mode", default = "<none>")]
    pub rnd: Option<Attribute<'a>>,
    #[attr(dialect = "nvvm.sat_mode", default = "<none>")]
    pub sat: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'a>>,
    #[attr(name = "dstTy")]
    pub dst_ty: Attribute<'a>,
    pub src_ty: Type<'a>,
    pub dst: Type<'a>,
}
