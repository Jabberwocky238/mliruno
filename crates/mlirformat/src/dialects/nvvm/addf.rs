#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use super::_verify::Nvvm as Rules;
use crate::FloatKind;
use crate::Type;

// The nvvm ops of a custom form of MLIR's C++ (`NVVMDialect.cpp`): the matrix multiply-accumulate
// ops, their operands in fragments `A[..] B[..] C[..]` and the PTX types of the multiplicands
// left out where the operand types tell them


// ---- from nvvm.gen.rs ----

/// `nvvm.addf`: Performs floating point addition of the given arguments `lhs` and `rhs`
///
/// The `nvvm.addf` operation performs floating point addition of two floating
/// point operands of the same type.
///
/// The rounding mode is specified by the `rnd` attribute, saturation mode by
/// the `sat` attribute, and flush-to-zero by the `ftz` attribute.
///
/// For more information, see PTX ISA:
/// - [floating point addition](https://docs.nvidia.com/cuda/parallel-thread-execution/#floating-point-instructions-add)
/// - [half-precision floating point addition](https://docs.nvidia.com/cuda/parallel-thread-execution/#half-precision-floating-point-instructions-add)
#[mlir::op(
    "nvvm.addf",
    format = "$lhs `,` $rhs attr-dict `:` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        IsCommutative,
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
pub struct AddFOp<'a> {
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
impl<'a> crate::VerifyOp<'a> for AddFOp<'a> {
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
        reject_verify addf_reject_verify_0 {
            input: r#"llvm.func @addf_invalid_f16_ftz_no_sat(%a : f16, %b : f16) -> f16 {
  %f1 = nvvm.addf %a, %b {ftz=true} : f16
  llvm.return %f1 : f16
}
"#,
            error: r#"'nvvm.addf' op FTZ with no saturation is not supported for f16 and vector<2xf16> additions/subtractions"#,
        }
        reject_verify addf_reject_verify_1 {
            input: r#"llvm.func @addf_invalid_f16_rnd_mode(%a : f16, %b : f16) -> f16 {
  %f1 = nvvm.addf %a, %b {rnd = #nvvm.fp_rnd_mode<rm>} : f16
  llvm.return %f1 : f16
}
"#,
            error: r#"'nvvm.addf' op only RN rounding mode is supported for f16 and vector<2xf16> additions/subtractions"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::VerifyOp<'a> for AddFOp<'a> {}
