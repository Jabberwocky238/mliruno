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
#[mlir::op(
    "nvvm.convert.f32x2.to.f8x2",
    format = "$a `,` $b attr-dict `:` type($dst) `(` $dstTy `)`",
    results(dst),
    ods(
        "rnd" = C::DialectCases(
            "nvvm.fp_rnd_mode",
            Pick::OneOf(&[
                "none",
                "rn",
                "rm",
                "rp",
                "rz",
                "rna",
                "rs"
            ])
        ),
        "sat" = C::DialectCases(
            "nvvm.sat_mode",
            Pick::OneOf(&[
                "none",
                "satfinite",
                "sat"
            ])
        ),
        "relu" = C::Bool,
        "dstTy" = C::Type(None)
    ),
    kinds(operands = [
        K::Float,
        K::Float
    ]),
    types(
        "a" = Tp::Float(FloatKind::F32),
        "b" = Tp::Float(FloatKind::F32),
        "dst" = Tp::Or(&[
            Tp::Int(
                Some(16),
                Some(Sign::Signless)
            ),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Int(
                    Some(8),
                    Some(Sign::Signless)
                )),
                Tp::NumElements(
                    Cmp::Eq,
                    2
                )
            ])
        ])
    )
)]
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

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept convert_f32x2_to_f8x2_upstream {
            input: r#"llvm.func @convert_f32x2_to_f8x2_e5m2(%srcA : f32, %srcB : f32) {
  %res1 = nvvm.convert.f32x2.to.f8x2 %srcA, %srcB {rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>} : i16 (f8E5M2)
  %res2 = nvvm.convert.f32x2.to.f8x2 %srcA, %srcB {relu = true, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>} : i16 (f8E5M2)
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @convert_f32x2_to_f8x2_e5m2(%arg0: f32, %arg1: f32) {
    %0 = nvvm.convert.f32x2.to.f8x2 %arg0, %arg1 {rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>} : i16(f8E5M2)
    %1 = nvvm.convert.f32x2.to.f8x2 %arg0, %arg1 {relu = true, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>} : i16(f8E5M2)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, f32)>, linkage = #llvm.linkage<external>, sym_name = "convert_f32x2_to_f8x2_e5m2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f32, %arg1: f32):
    %0 = "nvvm.convert.f32x2.to.f8x2"(%arg0, %arg1) <{dstTy = f8E5M2, relu = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>}> : (f32, f32) -> i16
    %1 = "nvvm.convert.f32x2.to.f8x2"(%arg0, %arg1) <{dstTy = f8E5M2, relu = true, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>}> : (f32, f32) -> i16
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
