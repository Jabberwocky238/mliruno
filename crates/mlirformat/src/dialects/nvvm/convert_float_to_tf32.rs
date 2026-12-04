#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.convert.float.to.tf32`: Convert the given float input to TF32
///
/// This Op converts the given f32 input to tf32.
/// The result `res` is represented as an i32 type.
/// The `relu` attribute, when set, lowers to the '.relu' variant of
/// the cvt instruction. The `rnd` and `sat` attributes specify the
/// the rounding and saturation modes respectively.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#data-movement-and-conversion-instructions-cvt)
#[mlir::op("nvvm.convert.float.to.tf32", format = "$src attr-dict", results(res), ods("rnd" = C::DialectCases("nvvm.fp_rnd_mode", Pick::OneOf(&["none", "rn", "rm", "rp", "rz", "rna", "rs"])), "sat" = C::DialectCases("nvvm.sat_mode", Pick::OneOf(&["none", "satfinite", "sat"])), "relu" = C::Bool), kinds(operands = [K::Float], results = [K::Integer]))]
pub struct ConvertFloatToTF32Op<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[attr(dialect = "nvvm.fp_rnd_mode", default = "<none>")]
    pub rnd: Option<Attribute<'a>>,
    #[attr(dialect = "nvvm.sat_mode", default = "<none>")]
    pub sat: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'a>>,
    #[dtype(is = f32)]
    pub src_ty: Type<'a>,
    #[dtype(is = i32)]
    pub res: Type<'a>,
}
