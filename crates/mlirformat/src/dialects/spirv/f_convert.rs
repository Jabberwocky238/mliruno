#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Type;

/// `spirv.FConvert`: Convert value numerically from one floating-point width to another     width.
///
/// Result Type must be a scalar or vector of floating-point type.
///
/// Float Value must be a scalar or vector of floating-point type.  It must
/// have the same number of components as Result Type.  The component width
/// cannot equal the component width in Result Type.
///
/// Results are computed per component.
///
/// #### Example:
///
/// ```mlir
/// %1 = spirv.FConvert %0 : f32 to f64
/// %3 = spirv.FConvert %2 : vector<3xf32> to vector<3xf64>
/// ```
#[mlir::op(
    "spirv.FConvert",
    format = "$operand attr-dict `:` type($operand) `to` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultShape,
        UsableInSpecConstantOp
    ),
    effects(),
    types(
        "operand" = Tp::Or(&[
            Tp::Float(FloatKind::F16),
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64),
            Tp::Float(FloatKind::BF16),
            Tp::Float(FloatKind::F8E4M3FN),
            Tp::Float(FloatKind::F8E5M2),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::FixedVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::F32),
                    Tp::Float(FloatKind::F64),
                    Tp::Float(FloatKind::BF16),
                    Tp::Float(FloatKind::F8E4M3FN),
                    Tp::Float(FloatKind::F8E5M2)
                ])),
                Tp::Or(&[
                    Tp::NumElements(
                        Cmp::Eq,
                        2
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        3
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        4
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        8
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        16
                    )
                ])
            ]),
            Tp::Dialect("spirv.coopmatrix")
        ]),
        "result" = Tp::Or(&[
            Tp::Float(FloatKind::F16),
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64),
            Tp::Float(FloatKind::BF16),
            Tp::Float(FloatKind::F8E4M3FN),
            Tp::Float(FloatKind::F8E5M2),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::FixedVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::F32),
                    Tp::Float(FloatKind::F64),
                    Tp::Float(FloatKind::BF16),
                    Tp::Float(FloatKind::F8E4M3FN),
                    Tp::Float(FloatKind::F8E5M2)
                ])),
                Tp::Or(&[
                    Tp::NumElements(
                        Cmp::Eq,
                        2
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        3
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        4
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        8
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        16
                    )
                ])
            ]),
            Tp::Dialect("spirv.coopmatrix")
        ])
    ),
    verifier
)]
pub struct FConvertOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
    pub result: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for FConvertOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let __outputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().results(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let __inputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().operands(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let typed = __inputs.len() == v.ssa().operands(op).len() && __outputs.len() == v.ssa().results(op).len();
            let (ins, outs) = (&__inputs, &__outputs);
            if typed {
                if let (Some(a), Some(b)) = (ins.first(), outs.first())
                    && matches!(a, Type::Integer { .. } | Type::Float(_) | Type::Shaped(_))
                    && let (Some(x), Some(y)) = (a.bit_width(), b.bit_width())
                    && x == y
                {
                    return Err(alloc::format!("expected the different bit widths for operand type and result type, but provided {} and {}", a.element_type(), b.element_type()));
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
        accept fconvert_accept_0 {
            input: r#"func.func @f_convert_scalar(%arg0 : f32) -> f64 {
  %0 = spirv.FConvert %arg0 : f32 to f64
  spirv.ReturnValue %0 : f64
}
"#,
            custom: r#"module {
  func.func @f_convert_scalar(%arg0: f32) -> f64 {
    %0 = spirv.FConvert %arg0 : f32 to f64
    spirv.ReturnValue %0 : f64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> f64, sym_name = "f_convert_scalar"}> ({
  ^bb0(%arg0: f32):
    %0 = "spirv.FConvert"(%arg0) : (f32) -> f64
    "spirv.ReturnValue"(%0) : (f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept fconvert_accept_1 {
            input: r#"func.func @f_convert_bf16_to_f32_scalar(%arg0 : bf16) -> f32 {
  %0 = spirv.FConvert %arg0 : bf16 to f32
  spirv.ReturnValue %0 : f32
}
"#,
            custom: r#"module {
  func.func @f_convert_bf16_to_f32_scalar(%arg0: bf16) -> f32 {
    %0 = spirv.FConvert %arg0 : bf16 to f32
    spirv.ReturnValue %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (bf16) -> f32, sym_name = "f_convert_bf16_to_f32_scalar"}> ({
  ^bb0(%arg0: bf16):
    %0 = "spirv.FConvert"(%arg0) : (bf16) -> f32
    "spirv.ReturnValue"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept fconvert_accept_2 {
            input: r#"func.func @f_convert_vector(%arg0 : vector<3xf32>) -> vector<3xf64> {
  %0 = spirv.FConvert %arg0 : vector<3xf32> to vector<3xf64>
  spirv.ReturnValue %0 : vector<3xf64>
}
"#,
            custom: r#"module {
  func.func @f_convert_vector(%arg0: vector<3xf32>) -> vector<3xf64> {
    %0 = spirv.FConvert %arg0 : vector<3xf32> to vector<3xf64>
    spirv.ReturnValue %0 : vector<3xf64>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<3xf32>) -> vector<3xf64>, sym_name = "f_convert_vector"}> ({
  ^bb0(%arg0: vector<3xf32>):
    %0 = "spirv.FConvert"(%arg0) : (vector<3xf32>) -> vector<3xf64>
    "spirv.ReturnValue"(%0) : (vector<3xf64>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify fconvert_reject_verify_3 {
            input: r#"func.func @f_convert_vector(%arg0 : f32) -> f32 {
  %0 = spirv.FConvert %arg0 : f32 to f32
  spirv.ReturnValue %0 : f32
}
"#,
            error: r#"'spirv.FConvert' op expected the different bit widths for operand type and result type, but provided 'f32' and 'f32'"#,
        }
    }
}
