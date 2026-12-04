#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use super::_verify::Nvvm as Rules;
use crate::FloatKind;
use crate::Type;

/// `nvvm.subf`: Performs floating point subtraction of the given arguments `lhs` and `rhs`
///
/// The `nvvm.subf` operation performs floating point subtraction of two
/// operands.
///
/// It supports the same type combinations and modifiers as `nvvm.addf`.
/// This is equivalent to `nvvm.addf(lhs, -rhs)`.
///
/// For more information, see PTX ISA:
/// - [floating point subtraction](https://docs.nvidia.com/cuda/parallel-thread-execution/#floating-point-instructions-sub)
/// - [half-precision floating point subtraction](https://docs.nvidia.com/cuda/parallel-thread-execution/#half-precision-floating-point-instructions-sub)
#[mlir::op(
    "nvvm.subf",
    format = "$lhs `,` $rhs attr-dict `:` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultType
    ),
    effects(),
    ods(
        "rnd" = C::DialectCases(
            "nvvm.fp_rnd_mode",
            Pick::OneOf(&[
                "none",
                "rm",
                "rn",
                "rp",
                "rz"
            ])
        ),
        "sat" = C::DialectCases(
            "nvvm.sat_mode",
            Pick::OneOf(&[
                "none",
                "sat"
            ])
        ),
        "ftz" = C::Bool
    ),
    types(
        "lhs" = Tp::Or(&[
            Tp::Float(FloatKind::F16),
            Tp::Float(FloatKind::BF16),
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::BF16),
                    Tp::Float(FloatKind::F32),
                    Tp::Float(FloatKind::F64)
                ])),
                Tp::NumElements(
                    Cmp::Eq,
                    2
                )
            ])
        ]),
        "rhs" = Tp::Or(&[
            Tp::Float(FloatKind::F16),
            Tp::Float(FloatKind::BF16),
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::BF16),
                    Tp::Float(FloatKind::F32),
                    Tp::Float(FloatKind::F64)
                ])),
                Tp::NumElements(
                    Cmp::Eq,
                    2
                )
            ])
        ]),
        "res" = Tp::Or(&[
            Tp::Float(FloatKind::F16),
            Tp::Float(FloatKind::BF16),
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::BF16),
                    Tp::Float(FloatKind::F32),
                    Tp::Float(FloatKind::F64)
                ])),
                Tp::NumElements(
                    Cmp::Eq,
                    2
                )
            ])
        ])
    ),
    verifier
)]
pub struct SubFOp<'a> {
    #[slot(res)]
    pub lhs: ValueId,
    #[slot(res)]
    pub rhs: ValueId,
    #[attr(dialect = "nvvm.fp_rnd_mode", default = "<none>")]
    pub rnd: Option<Attribute<'a>>,
    #[attr(dialect = "nvvm.sat_mode", default = "<none>")]
    pub sat: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub ftz: Option<Attribute<'a>>,
    pub res: Type<'a>,
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> crate::VerifyOp<'a> for SubFOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let is = |k: FloatKind| matches!(Rules::base(op), Some(Type::Float(f)) if *f == k);
            let (rnd, sat, ftz) = (Rules::case(op, "rnd", "none"), Rules::case(op, "sat", "none"), Rules::flag(op, "ftz"));
            if is(FloatKind::F64) && (sat != "none" || ftz) {
                return Err("FTZ and saturation are not supported for additions/subtractions involving f64 type".into());
            }
            if is(FloatKind::F16) && !matches!(&*rnd, "rn" | "none") {
                return Err("only RN rounding mode is supported for f16 and vector<2xf16> additions/subtractions".into());
            }
            if is(FloatKind::BF16) {
                if !matches!(&*rnd, "rn" | "none") {
                    return Err("only RN rounding mode is supported for bf16 and vector<2xbf16> additions/subtractions".into());
                }
                if sat != "none" || ftz {
                    return Err("FTZ and saturation are not supported for bf16 and vector<2xbf16> additions/subtractions".into());
                }
            }
            if is(FloatKind::F16) && ftz && sat == "none" {
                return Err("FTZ with no saturation is not supported for f16 and vector<2xf16> additions/subtractions".into());
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept subf_accept_0 {
            input: r#"llvm.func @subf_canonicalize(%arg0 : f32, %arg1 : f32) -> f32 {
  %0 = nvvm.subf %arg0, %arg1 : f32
  llvm.return %0 : f32
}
"#,
            custom: r#"module {
  llvm.func @subf_canonicalize(%arg0: f32, %arg1: f32) -> f32 {
    %0 = nvvm.subf %arg0, %arg1 : f32
    llvm.return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32, f32)>, linkage = #llvm.linkage<external>, sym_name = "subf_canonicalize", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f32, %arg1: f32):
    %0 = "nvvm.subf"(%arg0, %arg1) <{ftz = false, rnd = #nvvm.fp_rnd_mode<none>, sat = #nvvm.sat_mode<none>}> : (f32, f32) -> f32
    "llvm.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify subf_reject_verify_1 {
            input: r#"llvm.func @subf_invalid_f16_ftz_no_sat(%a : f16, %b : f16) -> f16 {
  %f1 = nvvm.subf %a, %b {ftz=true} : f16
  llvm.return %f1 : f16
}
"#,
            error: r#"'nvvm.subf' op FTZ with no saturation is not supported for f16 and vector<2xf16> additions/subtractions"#,
        }
        reject_verify subf_reject_verify_2 {
            input: r#"llvm.func @subf_invalid_f16_rnd_mode(%a : f16, %b : f16) -> f16 {
  %f1 = nvvm.subf %a, %b {rnd = #nvvm.fp_rnd_mode<rm>} : f16
  llvm.return %f1 : f16
}
"#,
            error: r#"'nvvm.subf' op only RN rounding mode is supported for f16 and vector<2xf16> additions/subtractions"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::VerifyOp<'a> for SubFOp<'a> {}
