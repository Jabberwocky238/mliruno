#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use super::_verify::Spirv as Rules;
use crate::Type;

/// `spirv.VectorTimesScalar`: Scale a floating-point vector.
///
/// Result Type must be a vector of floating-point type.
///
///  The type of Vector must be the same as Result Type. Each component of
/// Vector is multiplied by Scalar.
///
/// Scalar must have the same type as the Component Type in Result Type.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.VectorTimesScalar %vector, %scalar : vector<4xf32>
/// ```
#[mlir::op(
    "spirv.VectorTimesScalar",
    format = "$vector `,` $scalar attr-dict `:` `(` qualified(type($vector)) `,` qualified(type($scalar)) `)` `->` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(
        operands = [
            K::Vector,
            K::Any
        ],
        results = [K::Vector]
    ),
    types(
        "vector" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Or(&[
                Tp::Float(FloatKind::F16),
                Tp::Float(FloatKind::F32),
                Tp::Float(FloatKind::F64)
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
                )
            ])
        ]),
        "scalar" = Tp::Or(&[
            Tp::Float(FloatKind::F16),
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64)
        ]),
        "result" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Or(&[
                Tp::Float(FloatKind::F16),
                Tp::Float(FloatKind::F32),
                Tp::Float(FloatKind::F64)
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
                )
            ])
        ])
    ),
    verifier
)]
pub struct VectorTimesScalarOp<'a> {
    #[slot(vector_ty)]
    pub vector: ValueId,
    #[slot(scalar_ty)]
    pub scalar: ValueId,
    pub vector_ty: Type<'a>,
    pub scalar_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> crate::VerifyOp<'a> for VectorTimesScalarOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let __outputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().results(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let __inputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().operands(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let typed = __inputs.len() == v.ssa().operands(op).len() && __outputs.len() == v.ssa().results(op).len();
            let (ins, outs) = (&__inputs, &__outputs);
            if typed {
                if let ([vec, scalar], [r]) = (ins.as_slice(), outs.as_slice()) {
                    if !Rules::same(vec, r) {
                        return Err("vector operand and result type mismatch".into());
                    }
                    if matches!(r, Type::Shaped(_)) && !Rules::same(scalar, r.element_type()) {
                        return Err("scalar operand and result element type match".into());
                    }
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
        accept vectortimesscalar_accept_0 {
            input: r#"func.func @vector_times_scalar(%vector: vector<4xf32>, %scalar: f32) -> vector<4xf32> {
  %0 = spirv.VectorTimesScalar %vector, %scalar : (vector<4xf32>, f32) -> vector<4xf32>
  return %0 : vector<4xf32>
}
"#,
            custom: r#"module {
  func.func @vector_times_scalar(%arg0: vector<4xf32>, %arg1: f32) -> vector<4xf32> {
    %0 = spirv.VectorTimesScalar %arg0, %arg1 : (vector<4xf32>, f32) -> vector<4xf32>
    return %0 : vector<4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf32>, f32) -> vector<4xf32>, sym_name = "vector_times_scalar"}> ({
  ^bb0(%arg0: vector<4xf32>, %arg1: f32):
    %0 = "spirv.VectorTimesScalar"(%arg0, %arg1) : (vector<4xf32>, f32) -> vector<4xf32>
    "func.return"(%0) : (vector<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify vectortimesscalar_reject_verify_1 {
            input: r#"func.func @vector_times_scalar(%vector: vector<4xf32>, %scalar: f16) -> vector<4xf32> {
  %0 = spirv.VectorTimesScalar %vector, %scalar : (vector<4xf32>, f16) -> vector<4xf32>
  return %0 : vector<4xf32>
}
"#,
            error: r#"'spirv.VectorTimesScalar' op scalar operand and result element type match"#,
        }
        reject_verify vectortimesscalar_reject_verify_2 {
            input: r#"func.func @vector_times_scalar(%vector: vector<4xf32>, %scalar: f32) -> vector<3xf32> {
  %0 = spirv.VectorTimesScalar %vector, %scalar : (vector<4xf32>, f32) -> vector<3xf32>
  return %0 : vector<3xf32>
}
"#,
            error: r#"'spirv.VectorTimesScalar' op vector operand and result type mismatch"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::VerifyOp<'a> for VectorTimesScalarOp<'a> {}
