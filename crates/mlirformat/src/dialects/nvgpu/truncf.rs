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
#[mlir::op(
    "nvgpu.truncf",
    verifier,
    format = "$in (`,` $random_bits^)? attr-dict `:` type($in) `to` type($out)",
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
        "sat" = C::DialectCases(
            "nvvm.sat_mode",
            Pick::OneOf(&[
                "none",
                "satfinite"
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
        "random_bits" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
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

impl<'a> crate::VerifyOp<'a> for TruncfOp<'a> {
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
        accept truncf_accept_0 {
            input: r#"func.func @cvt_large_f32_to_f16(%in : vector<400xf32>) -> vector<400xf16> {
  %out = nvgpu.truncf %in : vector<400xf32> to vector<400xf16>
  return %out : vector<400xf16>
}

func.func @cvt_large_f32_to_bf16(%in : vector<400xf32>) -> vector<400xbf16> {
  %out = nvgpu.truncf %in : vector<400xf32> to vector<400xbf16>
  return %out : vector<400xbf16>
}

func.func @cvt_large_f32_to_f8(%in : vector<400xf32>) -> vector<400xf8E4M3FN> {
  %out = nvgpu.truncf %in : vector<400xf32> to vector<400xf8E4M3FN>
  return %out : vector<400xf8E4M3FN>
}

func.func @cvt_large_f32_to_f6(%in : vector<400xf32>) -> vector<400xf6E2M3FN> {
  %out = nvgpu.truncf %in : vector<400xf32> to vector<400xf6E2M3FN>
  return %out : vector<400xf6E2M3FN>
}

func.func @cvt_large_f32_to_f4(%in : vector<400xf32>) -> vector<400xf4E2M1FN> {
  %out = nvgpu.truncf %in : vector<400xf32> to vector<400xf4E2M1FN>
  return %out : vector<400xf4E2M1FN>
}

func.func @cvt_large_f16_to_f8(%in : vector<400xf16>) -> vector<400xf8E4M3FN> {
  %out = nvgpu.truncf %in : vector<400xf16> to vector<400xf8E4M3FN>
  return %out : vector<400xf8E4M3FN>
}

func.func @cvt_large_bf16_to_f6(%in : vector<400xbf16>) -> vector<400xf6E3M2FN> {
  %out = nvgpu.truncf %in : vector<400xbf16> to vector<400xf6E3M2FN>
  return %out : vector<400xf6E3M2FN>
}
"#,
            custom: r#"module {
  func.func @cvt_large_f32_to_f16(%arg0: vector<400xf32>) -> vector<400xf16> {
    %0 = nvgpu.truncf %arg0 : vector<400xf32> to vector<400xf16>
    return %0 : vector<400xf16>
  }
  func.func @cvt_large_f32_to_bf16(%arg0: vector<400xf32>) -> vector<400xbf16> {
    %0 = nvgpu.truncf %arg0 : vector<400xf32> to vector<400xbf16>
    return %0 : vector<400xbf16>
  }
  func.func @cvt_large_f32_to_f8(%arg0: vector<400xf32>) -> vector<400xf8E4M3FN> {
    %0 = nvgpu.truncf %arg0 : vector<400xf32> to vector<400xf8E4M3FN>
    return %0 : vector<400xf8E4M3FN>
  }
  func.func @cvt_large_f32_to_f6(%arg0: vector<400xf32>) -> vector<400xf6E2M3FN> {
    %0 = nvgpu.truncf %arg0 : vector<400xf32> to vector<400xf6E2M3FN>
    return %0 : vector<400xf6E2M3FN>
  }
  func.func @cvt_large_f32_to_f4(%arg0: vector<400xf32>) -> vector<400xf4E2M1FN> {
    %0 = nvgpu.truncf %arg0 : vector<400xf32> to vector<400xf4E2M1FN>
    return %0 : vector<400xf4E2M1FN>
  }
  func.func @cvt_large_f16_to_f8(%arg0: vector<400xf16>) -> vector<400xf8E4M3FN> {
    %0 = nvgpu.truncf %arg0 : vector<400xf16> to vector<400xf8E4M3FN>
    return %0 : vector<400xf8E4M3FN>
  }
  func.func @cvt_large_bf16_to_f6(%arg0: vector<400xbf16>) -> vector<400xf6E3M2FN> {
    %0 = nvgpu.truncf %arg0 : vector<400xbf16> to vector<400xf6E3M2FN>
    return %0 : vector<400xf6E3M2FN>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<400xf32>) -> vector<400xf16>, sym_name = "cvt_large_f32_to_f16"}> ({
  ^bb0(%arg6: vector<400xf32>):
    %6 = "nvgpu.truncf"(%arg6) <{relu = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>}> : (vector<400xf32>) -> vector<400xf16>
    "func.return"(%6) : (vector<400xf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<400xf32>) -> vector<400xbf16>, sym_name = "cvt_large_f32_to_bf16"}> ({
  ^bb0(%arg5: vector<400xf32>):
    %5 = "nvgpu.truncf"(%arg5) <{relu = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>}> : (vector<400xf32>) -> vector<400xbf16>
    "func.return"(%5) : (vector<400xbf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<400xf32>) -> vector<400xf8E4M3FN>, sym_name = "cvt_large_f32_to_f8"}> ({
  ^bb0(%arg4: vector<400xf32>):
    %4 = "nvgpu.truncf"(%arg4) <{relu = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>}> : (vector<400xf32>) -> vector<400xf8E4M3FN>
    "func.return"(%4) : (vector<400xf8E4M3FN>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<400xf32>) -> vector<400xf6E2M3FN>, sym_name = "cvt_large_f32_to_f6"}> ({
  ^bb0(%arg3: vector<400xf32>):
    %3 = "nvgpu.truncf"(%arg3) <{relu = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>}> : (vector<400xf32>) -> vector<400xf6E2M3FN>
    "func.return"(%3) : (vector<400xf6E2M3FN>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<400xf32>) -> vector<400xf4E2M1FN>, sym_name = "cvt_large_f32_to_f4"}> ({
  ^bb0(%arg2: vector<400xf32>):
    %2 = "nvgpu.truncf"(%arg2) <{relu = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>}> : (vector<400xf32>) -> vector<400xf4E2M1FN>
    "func.return"(%2) : (vector<400xf4E2M1FN>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<400xf16>) -> vector<400xf8E4M3FN>, sym_name = "cvt_large_f16_to_f8"}> ({
  ^bb0(%arg1: vector<400xf16>):
    %1 = "nvgpu.truncf"(%arg1) <{relu = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>}> : (vector<400xf16>) -> vector<400xf8E4M3FN>
    "func.return"(%1) : (vector<400xf8E4M3FN>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<400xbf16>) -> vector<400xf6E3M2FN>, sym_name = "cvt_large_bf16_to_f6"}> ({
  ^bb0(%arg0: vector<400xbf16>):
    %0 = "nvgpu.truncf"(%arg0) <{relu = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>}> : (vector<400xbf16>) -> vector<400xf6E3M2FN>
    "func.return"(%0) : (vector<400xf6E3M2FN>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify truncf_reject_verify_1 {
            input: r#"func.func @fptrunc_scalar_vector_mismatch(%in : f32) {
  %out = nvgpu.truncf %in : f32 to vector<1xf16>
  return
}
"#,
            error: r#"'nvgpu.truncf' op input and output must both be scalars or both be vectors, got 'f32' and 'vector<1xf16>'"#,
        }
        reject_verify truncf_reject_verify_2 {
            input: r#"func.func @fptrunc_rank0_vector(%in : vector<f32>) {
  %out = nvgpu.truncf %in : vector<f32> to vector<f16>
  return
}
"#,
            error: r#"'nvgpu.truncf' op operand #0 must be floating-point or vector of floating-point values, but got 'vector<f32>'"#,
        }
        accept truncf_cover_0 {
            input: r#"func.func @fptrunc_f32_to_f16_rs(%in : vector<4xf32>, %rbits : i32) {
  %out = nvgpu.truncf %in, %rbits {rnd = #nvvm.fp_rnd_mode<rs>}
      : vector<4xf32> to vector<4xf16>
  return
}
"#,
            custom: r#"module {
  func.func @fptrunc_f32_to_f16_rs(%arg0: vector<4xf32>, %arg1: i32) {
    %0 = nvgpu.truncf %arg0, %arg1 {rnd = #nvvm.fp_rnd_mode<rs>} : vector<4xf32> to vector<4xf16>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf32>, i32) -> (), sym_name = "fptrunc_f32_to_f16_rs"}> ({
  ^bb0(%arg0: vector<4xf32>, %arg1: i32):
    %0 = "nvgpu.truncf"(%arg0, %arg1) <{relu = false, rnd = #nvvm.fp_rnd_mode<rs>, sat = #nvvm.sat_mode<satfinite>}> : (vector<4xf32>, i32) -> vector<4xf16>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
