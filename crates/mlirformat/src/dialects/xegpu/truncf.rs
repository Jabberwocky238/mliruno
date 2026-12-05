#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xegpu.truncf`: It performs floating point truncation from higher precision to lower precision.
///
/// The `xegpu.truncf` operation truncates floating point values from a higher
/// precision type to a lower precision type.
/// Converts `f16` and `bf16` to microscaling float types.
/// Rounding mode defaults to round to nearest even.
///
/// Example:
/// ```mlir
///   %res = xegpu.truncf %src : vector<16xf16> -> vector<16xf8E5M2>
/// ```
#[mlir::op(
    "xegpu.truncf",
    verifier,
    format = "$source attr-dict `:` qualified(type($source)) `->` qualified(type($result))",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(
        operands = [K::Vector],
        results = [K::Vector]
    ),
    types(
        "source" = Tp::And(&[
            Tp::FixedVector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Or(&[
                Tp::Float(FloatKind::F4E2M1FN),
                Tp::Float(FloatKind::F8E4M3FN),
                Tp::Float(FloatKind::F8E5M2),
                Tp::Float(FloatKind::F8E8M0FNU),
                Tp::Float(FloatKind::F16),
                Tp::Float(FloatKind::F32),
                Tp::Float(FloatKind::F64),
                Tp::Float(FloatKind::BF16),
                Tp::Float(FloatKind::TF32)
            ]))
        ]),
        "result" = Tp::And(&[
            Tp::FixedVector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Or(&[
                Tp::Float(FloatKind::F4E2M1FN),
                Tp::Float(FloatKind::F8E4M3FN),
                Tp::Float(FloatKind::F8E5M2),
                Tp::Float(FloatKind::F8E8M0FNU),
                Tp::Float(FloatKind::F16),
                Tp::Float(FloatKind::F32),
                Tp::Float(FloatKind::F64),
                Tp::Float(FloatKind::BF16),
                Tp::Float(FloatKind::TF32)
            ]))
        ])
    ),
    matches(
        "all of {source, result} have same rank" = Same(
            What::Rank,
            &[
                "source",
                "result"
            ]
        ),
        "all of {source, result} have same shape" = Same(
            What::Shape,
            &[
                "source",
                "result"
            ]
        )
    )
)]
pub struct TruncfOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    pub source_ty: Type<'a>,
    pub result: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for TruncfOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            let (ins, outs) = super::Rules::types(ssa, op);
            if let (Some(a), Some(b)) = (ins.first().and_then(crate::Type::bit_width), outs.first().and_then(crate::Type::bit_width))
                && a <= b
            {
                return Err("input type must be wider than result type.".into());
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        reject_verify truncf_reject_verify_0 {
            input: r#"func.func @truncf_invalid_result_size(%a: vector<8x16xf16>) {
  %1 = xegpu.truncf %a : vector<8x16xf16> -> vector<8x16xf32>
  return
}
"#,
            error: r#"'xegpu.truncf' op input type must be wider than result type."#,
        }
        accept truncf_hand_cover_0 {
            input: r#"gpu.module @m {
  gpu.func @f(%a: vector<8x16xf16>) {
    %r = xegpu.truncf %a : vector<8x16xf16> -> vector<8x16xf8E5M2>
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @m {
    gpu.func @f(%arg0: vector<8x16xf16>) {
      %0 = xegpu.truncf %arg0 : vector<8x16xf16> -> vector<8x16xf8E5M2>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "m"}> ({
    "gpu.func"() <{function_type = (vector<8x16xf16>) -> ()}> ({
    ^bb0(%arg0: vector<8x16xf16>):
      %0 = "xegpu.truncf"(%arg0) : (vector<8x16xf16>) -> vector<8x16xf8E5M2>
      "gpu.return"() : () -> ()
    }) {sym_name = "f"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
