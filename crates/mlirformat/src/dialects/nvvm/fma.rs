#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use super::_verify::Nvvm as Rules;
use crate::FloatKind;
use crate::Type;
use alloc::format;

/// `nvvm.fma`: Performs floating point fused multiply-add operation with support for mixed      precision operands
///
/// The `nvvm.fma` operation performs floating point fused multiply-add of
/// three operands of the same type.
///
/// The rounding mode is specified by the `rnd` attribute, saturation mode by
/// the `sat` attribute, flush-to-zero by the `ftz` attribute, and ReLU by the
/// `relu` attribute.
///
/// Out-of-bounds (OOB) behavior is controlled by the `oob` attribute. `oob`
/// clamps the result to 0 if either of the operands is `OOB NaN` (see [Tensors](https://docs.nvidia.com/cuda/parallel-thread-execution/#tensors)).
///
/// For more information, see PTX ISA:
/// - [floating point fused multiply-add](https://docs.nvidia.com/cuda/parallel-thread-execution/#floating-point-instructions-fma)
/// - [half-precision floating point fused multiply-add](https://docs.nvidia.com/cuda/parallel-thread-execution/#half-precision-floating-point-instructions-fma)
#[mlir::op(
    "nvvm.fma",
    format = "$a `,` $b `,` $c attr-dict `:` type($a)",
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
        "ftz" = C::Bool,
        "relu" = C::Bool,
        "oob" = C::Bool
    ),
    types(
        "a" = Tp::Or(&[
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
        "b" = Tp::Or(&[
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
        "c" = Tp::Or(&[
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
pub struct FmaOp<'a> {
    #[slot(res)]
    pub a: ValueId,
    #[slot(res)]
    pub b: ValueId,
    #[slot(res)]
    pub c: ValueId,
    #[attr(dialect = "nvvm.fp_rnd_mode")]
    pub rnd: Attribute<'a>,
    #[attr(dialect = "nvvm.sat_mode", default = "<none>")]
    pub sat: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub ftz: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub oob: Option<Attribute<'a>>,
    pub res: Type<'a>,
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> crate::VerifyOp<'a> for FmaOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let is = |k: FloatKind| matches!(Rules::base(op), Some(Type::Float(f)) if *f == k);
            let (rnd, sat, ftz) = (Rules::case(op, "rnd", "none"), Rules::case(op, "sat", "none"), Rules::flag(op, "ftz"));
            let (relu, oob) = (Rules::flag(op, "relu"), Rules::flag(op, "oob"));
            if rnd == "none" {
                return Err("rounding mode must be specified".into());
            }
            if relu && sat == "sat" {
                return Err("relu and saturation are not supported together".into());
            }
            if oob && (sat == "sat" || ftz) {
                return Err("oob is not supported with saturation or FTZ".into());
            }
            if !(is(FloatKind::F16) || is(FloatKind::BF16)) && (relu || oob) {
                return Err("relu and oob are only supported for f16 and bf16".into());
            }
            if is(FloatKind::F64) && (sat != "none" || ftz) {
                return Err("FTZ and saturation are not supported for f64 type".into());
            }
            if (is(FloatKind::F16) || is(FloatKind::BF16)) && rnd != "rn" {
                let t = if is(FloatKind::F16) { "f16" } else { "bf16" };
                return Err(format!("only RN rounding mode is supported for {t} and vector<2x{t}>"));
            }
            if is(FloatKind::BF16) && (sat != "none" || ftz) {
                return Err("FTZ and saturation are not supported for bf16 and vector<2xbf16>".into());
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        reject_verify fma_reject_verify_0 {
            input: r#"llvm.func @fma_invalid_rnd_mode(%a : f16, %b : f16, %c : f16) -> f16 {
  %f1 = nvvm.fma %a, %b, %c {rnd = #nvvm.fp_rnd_mode<none>} : f16
  llvm.return %f1 : f16
}
"#,
            error: r#"'nvvm.fma' op rounding mode must be specified"#,
        }
        reject_verify fma_reject_verify_1 {
            input: r#"llvm.func @fma_invalid_oob_f64(%a : f64, %b : f64, %c : f64) -> f64 {
  %f1 = nvvm.fma %a, %b, %c {oob = true, rnd = #nvvm.fp_rnd_mode<rn>} : f64
  llvm.return %f1 : f64
}
"#,
            error: r#"'nvvm.fma' op relu and oob are only supported for f16 and bf16"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::VerifyOp<'a> for FmaOp<'a> {}
