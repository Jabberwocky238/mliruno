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
#[mlir::op(
    "nvgpu.extf",
    verifier,
    format = "$in attr-dict `:` type($in) `to` type($out)",
    results(out),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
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
        "relu" = C::Bool
    ),
    types(
        "in" = Tp::Or(&[
            Tp::AnyFloat,
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::AnyFloat)
            ])
        ]),
        "out" = Tp::Or(&[
            Tp::AnyFloat,
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::AnyFloat)
            ])
        ])
    )
)]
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

impl<'a> crate::VerifyOp<'a> for ExtfOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            if let (Some(&a), Some(&b)) = (ssa.operands(op).first(), ssa.results(op).first()) {
                let (a, b) = (ssa.value_type(a), ssa.value_type(b));
                let vector = |t: &crate::Type<'_>| matches!(t, crate::Type::Shaped(s) if s.kind == crate::ShapedKind::Vector);
                if vector(a) != vector(b) {
                    return Err(alloc::format!("input and output must both be scalars or both be vectors, got '{a}' and '{b}'"));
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
        accept extf_accept_0 {
            input: r#"func.func @cvt_float_e5m2_to_f16(%in : vector<8xf8E5M2>) {
  %out = nvgpu.extf %in : vector<8xf8E5M2> to vector<8xf16>
  return 
}
"#,
            custom: r#"module {
  func.func @cvt_float_e5m2_to_f16(%arg0: vector<8xf8E5M2>) {
    %0 = nvgpu.extf %arg0 : vector<8xf8E5M2> to vector<8xf16>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<8xf8E5M2>) -> (), sym_name = "cvt_float_e5m2_to_f16"}> ({
  ^bb0(%arg0: vector<8xf8E5M2>):
    %0 = "nvgpu.extf"(%arg0) <{relu = false, rnd = #nvvm.fp_rnd_mode<rn>}> : (vector<8xf8E5M2>) -> vector<8xf16>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept extf_accept_1 {
            input: r#"func.func @cvt_float_e3m2_to_f16(%in : vector<8xf6E3M2FN>) {
  %out = nvgpu.extf %in : vector<8xf6E3M2FN> to vector<8xf16>
  return
}
"#,
            custom: r#"module {
  func.func @cvt_float_e3m2_to_f16(%arg0: vector<8xf6E3M2FN>) {
    %0 = nvgpu.extf %arg0 : vector<8xf6E3M2FN> to vector<8xf16>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<8xf6E3M2FN>) -> (), sym_name = "cvt_float_e3m2_to_f16"}> ({
  ^bb0(%arg0: vector<8xf6E3M2FN>):
    %0 = "nvgpu.extf"(%arg0) <{relu = false, rnd = #nvvm.fp_rnd_mode<rn>}> : (vector<8xf6E3M2FN>) -> vector<8xf16>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept extf_accept_2 {
            input: r#"func.func @cvt_float_e2m3_to_f16(%in : vector<8xf6E2M3FN>) {
  %out = nvgpu.extf %in : vector<8xf6E2M3FN> to vector<8xf16>
  return 
}
"#,
            custom: r#"module {
  func.func @cvt_float_e2m3_to_f16(%arg0: vector<8xf6E2M3FN>) {
    %0 = nvgpu.extf %arg0 : vector<8xf6E2M3FN> to vector<8xf16>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<8xf6E2M3FN>) -> (), sym_name = "cvt_float_e2m3_to_f16"}> ({
  ^bb0(%arg0: vector<8xf6E2M3FN>):
    %0 = "nvgpu.extf"(%arg0) <{relu = false, rnd = #nvvm.fp_rnd_mode<rn>}> : (vector<8xf6E2M3FN>) -> vector<8xf16>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify extf_reject_verify_3 {
            input: r#"func.func @fpext_scalar_vector_mismatch(%in : f8E4M3FN) {
  %out = nvgpu.extf %in : f8E4M3FN to vector<1xf16>
  return
}
"#,
            error: r#"'nvgpu.extf' op input and output must both be scalars or both be vectors, got 'f8E4M3FN' and 'vector<1xf16>'"#,
        }
        reject_verify extf_reject_verify_4 {
            input: r#"func.func @fpext_rank0_vector(%in : vector<f8E4M3FN>) {
  %out = nvgpu.extf %in : vector<f8E4M3FN> to vector<f16>
  return
}
"#,
            error: r#"'nvgpu.extf' op operand #0 must be floating-point or vector of floating-point values, but got 'vector<f8E4M3FN>'"#,
        }
    }
}
