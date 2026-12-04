#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use super::_verify::Nvvm as Rules;
use crate::Attribute;
use crate::FloatKind;
use alloc::string::ToString;
use crate::Type;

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
#[mlir::op(
    "nvvm.convert.bf16x2.to.f8x2",
    format = "$src attr-dict `:` type($src) `->` type($dst) `(` $dstTy `)`",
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
        "relu" = C::Bool
    ),
    kinds(operands = [K::Vector]),
    types(
        "src" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Float(FloatKind::BF16)),
            Tp::NumElements(
                Cmp::Eq,
                2
            )
        ]),
        "dstTy" = Tp::Or(&[
            Tp::Float(FloatKind::F8E8M0FNU),
            Tp::Float(FloatKind::F8E4M3FN),
            Tp::Float(FloatKind::F8E5M2)
        ]),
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
    ),
    verifier
)]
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

#[cfg(any())] // phase 4 2c: gated
impl<'a> crate::VerifyOp<'a> for ConvertBF16x2ToF8x2Op<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let is = |k: FloatKind| matches!(Rules::base(op), Some(Type::Float(f)) if *f == k);
            let dst = match crate::Op::prop(self, "dstTy").as_ref() {
                Some(Attribute::Type(t)) => t.to_string(),
                _ => return Ok(()),
            };
            let (rnd, sat) = (Rules::case(op, "rnd", "none"), Rules::case(op, "sat", "none"));
            if matches!(&*dst, "f8E4M3FN" | "f8E5M2") {
                if rnd != "rn" {
                    return Err("Only RN rounding mode is supported for conversions from bf16x2 to 'f8E4M3FN' and 'f8E5M2' types".into());
                }
                if sat != "satfinite" {
                    return Err("Only SATFINITE saturation mode is supported for conversions from bf16x2 to 'f8E4M3FN' and 'f8E5M2' types".into());
                }
            } else if dst == "f8E8M0FNU" {
                if !matches!(&*rnd, "rz" | "rp") {
                    return Err("Only RZ and RP rounding modes are supported for conversions from bf16x2 to 'f8E8M0FNU' type".into());
                }
                if Rules::flag(op, "relu") {
                    return Err("relu not supported for conversions to 'f8E8M0FNU' type".into());
                }
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        reject_verify convert_bf16x2_to_f8x2_reject_verify_0 {
            input: r#"llvm.func @convert_bf16x2_to_f8x2_invalid_type(%src : vector<2xbf16>) {
  %res = nvvm.convert.bf16x2.to.f8x2 %src : vector<2xbf16> -> vector<2xi8> (f6E2M3FN)
  llvm.return
}
"#,
            error: r#"'nvvm.convert.bf16x2.to.f8x2' op attribute 'dstTy' failed to satisfy constraint: type attribute of f8E8M0FNU type or f8E4M3FN type or f8E5M2 type"#,
        }
        reject_verify convert_bf16x2_to_f8x2_reject_verify_1 {
            input: r#"llvm.func @convert_bf16x2_to_f8x2_invalid_rounding_1(%src : vector<2xbf16>) {
  %res = nvvm.convert.bf16x2.to.f8x2 %src {rnd = #nvvm.fp_rnd_mode<rm>} : vector<2xbf16> -> vector<2xi8> (f8E4M3FN)
  llvm.return
}
"#,
            error: r#"'nvvm.convert.bf16x2.to.f8x2' op Only RN rounding mode is supported for conversions from bf16x2 to 'f8E4M3FN' and 'f8E5M2' types"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::VerifyOp<'a> for ConvertBF16x2ToF8x2Op<'a> {}
