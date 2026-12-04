#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvgpu.truncf`: Truncate floating-point to narrower floating-point
///
/// Truncate a floating-point value to a smaller floating-point type.
/// Destination must be strictly narrower than source.
///
/// Supported paths:
///   f16  -> f8 (f8E4M3FN, f8E5M2, f8E8M0FNU), f6 (f6E2M3FN, f6E3M2FN),
///           f4 (f4E2M1FN)
///   bf16 -> f8 (f8E4M3FN, f8E5M2, f8E8M0FNU), f6 (f6E2M3FN, f6E3M2FN),
///           f4 (f4E2M1FN)
///   f32  -> f16, bf16, f8 (f8E4M3FN, f8E5M2, f8E8M0FNU),
///           f6 (f6E2M3FN, f6E3M2FN), f4 (f4E2M1FN)
///   f64  -> f32, f16, bf16
///
/// The `random_bits` operand enables stochastic rounding (RS mode) for
/// f32->f16/bf16 conversions; when provided, `rnd` must be RS.
///
/// Example:
/// ```mlir
/// %r = nvgpu.truncf %in : vector<8xf32> to vector<8xf8E4M3FN>
/// %r = nvgpu.truncf %in : vector<8xf32> to vector<8xf6E2M3FN>
/// %r = nvgpu.truncf %in : f32 to f16
/// %r = nvgpu.truncf %in : vector<2x4xf16> to vector<2x4xf8E5M2>
/// ```
#[mlir::op("nvgpu.truncf", format = "$in (`,` $random_bits^)? attr-dict `:` type($in) `to` type($out)", results(out), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("rnd" = C::DialectCases("nvvm.fp_rnd_mode", Pick::OneOf(&["none", "rn", "rm", "rp", "rz", "rna", "rs"])), "sat" = C::DialectCases("nvvm.sat_mode", Pick::OneOf(&["none", "satfinite"])), "relu" = C::Bool))]
pub struct TruncfOp<'a> {
    #[slot(in_ty, name = "in")]
    pub in_: ValueId,
    #[slot(random_bits_ty)]
    pub random_bits: Vec<ValueId>,
    #[attr(dialect = "nvvm.fp_rnd_mode", default = "<rn>")]
    pub rnd: Option<Attribute<'a>>,
    #[attr(dialect = "nvvm.sat_mode", default = "<satfinite>")]
    pub sat: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'a>>,
    pub in_ty: Type<'a>,
    #[dtype(is = i32)]
    pub random_bits_ty: Type<'a>,
    pub out: Type<'a>,
}
