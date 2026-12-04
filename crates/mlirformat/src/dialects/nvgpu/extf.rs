#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvgpu.extf`: Extend floating-point to wider floating-point
///
/// Extend a floating-point value to a wider floating-point type.
/// Destination must be strictly wider than source.
///
/// Supported paths:
///   f4 (f4E2M1FN) -> f16, bf16
///   f6 (f6E2M3FN, f6E3M2FN) -> f16, bf16
///   f8 (f8E4M3FN, f8E5M2, f8E8M0FNU) -> f16, bf16
///   f16 -> f32
///   bf16 -> f32
///
/// Example:
/// ```mlir
/// %r = nvgpu.extf %in : vector<8xf8E4M3FN> to vector<8xf16>
/// %r = nvgpu.extf %in : vector<8xf6E3M2FN> to vector<8xf16>
/// %r = nvgpu.extf %in : vector<4xf8E5M2> to vector<4xf32>
/// %r = nvgpu.extf %in : f8E4M3FN to f32
/// ```
#[mlir::op("nvgpu.extf", format = "$in attr-dict `:` type($in) `to` type($out)", results(out), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("rnd" = C::DialectCases("nvvm.fp_rnd_mode", Pick::OneOf(&["none", "rn", "rm", "rp", "rz", "rna", "rs"])), "relu" = C::Bool))]
pub struct ExtfOp<'a> {
    #[slot(in_ty, name = "in")]
    pub in_: ValueId,
    #[attr(dialect = "nvvm.fp_rnd_mode", default = "<rn>")]
    pub rnd: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'a>>,
    pub in_ty: Type<'a>,
    pub out: Type<'a>,
}
