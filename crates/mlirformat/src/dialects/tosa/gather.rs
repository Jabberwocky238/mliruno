#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use super::_verify::Tosa as Rules;
use crate::Type;

/// `tosa.gather`: Gather operation.
///
/// Generate a tensor for which each element in the output is a subtensor of the
/// values tensor based on the indices. N is the number of batches, W the number
/// of indices in each batch, K the range of each index and C the number data
/// channels for each index.
///
/// This operation is not pure. Undefined behaviour may occur if the specified
/// indices are out of range.
#[mlir::op(
    "tosa.gather",
    format = "$values `,` $indices attr-dict `:` functional-type($values $indices, $output)",
    results(output),
    traits(
        TosaOp,
        TosaResolvableShapeOperands
    ),
    effects(),
    kinds(
        operands = [
            K::Tensor,
            K::Any
        ],
        results = [K::Tensor]
    ),
    types(
        "values" = Tp::Or(&[
            Tp::UnrankedTensor,
            Tp::And(&[
                Tp::RankedTensor,
                Tp::DimsNonZero,
                Tp::HasRank,
                Tp::Rank(
                    Cmp::Eq,
                    3
                )
            ])
        ]),
        "indices" = Tp::Or(&[
            Tp::UnrankedTensor,
            Tp::And(&[
                Tp::RankedTensor,
                Tp::DimsNonZero,
                Tp::HasRank,
                Tp::Rank(
                    Cmp::Eq,
                    2
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(32),
                        Some(Sign::Signless)
                    ),
                    Tp::Int(
                        Some(64),
                        Some(Sign::Signless)
                    )
                ]))
            ])
        ]),
        "output" = Tp::Or(&[
            Tp::UnrankedTensor,
            Tp::And(&[
                Tp::RankedTensor,
                Tp::DimsNonZero,
                Tp::HasRank,
                Tp::Rank(
                    Cmp::Eq,
                    3
                )
            ])
        ])
    ),
    verifier
)]
pub struct GatherOp<'a> {
    #[slot(values_ty)]
    pub values: ValueId,
    #[slot(indices_ty)]
    pub indices: ValueId,
    pub values_ty: Type<'a>,
    pub indices_ty: Type<'a>,
    pub output: Type<'a>,
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> crate::VerifyOp<'a> for GatherOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let __outputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().results(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let __inputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().operands(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let typed = __inputs.len() == v.ssa().operands(op).len() && __outputs.len() == v.ssa().results(op).len();
            if !typed {
                        return Ok(());
                    }
                    fn elem<'t>(t: Option<&'t Type<'t>>) -> Option<&'t Type<'t>> {
                        match t {
                            Some(Type::Shaped(s)) => Some(&*s.elem),
                            _ => None,
                        }
                    }
            Rules::gather_scatter(v.ssa(), op)?;
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept gather_accept_0 {
            input: r#"func.func @test_gather(%arg0: tensor<13x21x3xf32>, %arg1: tensor<13x26xi32>) -> tensor<13x26x3xf32> {
  %0 = tosa.gather %arg0, %arg1 : (tensor<13x21x3xf32>, tensor<13x26xi32>) -> tensor<13x26x3xf32>
  return %0 : tensor<13x26x3xf32>
}
"#,
            custom: r#"module {
  func.func @test_gather(%arg0: tensor<13x21x3xf32>, %arg1: tensor<13x26xi32>) -> tensor<13x26x3xf32> {
    %0 = tosa.gather %arg0, %arg1 : (tensor<13x21x3xf32>, tensor<13x26xi32>) -> tensor<13x26x3xf32>
    return %0 : tensor<13x26x3xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<13x21x3xf32>, tensor<13x26xi32>) -> tensor<13x26x3xf32>, sym_name = "test_gather"}> ({
  ^bb0(%arg0: tensor<13x21x3xf32>, %arg1: tensor<13x26xi32>):
    %0 = "tosa.gather"(%arg0, %arg1) : (tensor<13x21x3xf32>, tensor<13x26xi32>) -> tensor<13x26x3xf32>
    "func.return"(%0) : (tensor<13x26x3xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept gather_accept_1 {
            input: r#"func.func @test_gather_bool_i32(%arg0: tensor<13x21x3xi1>, %arg1: tensor<13x26xi32>) -> tensor<13x26x3xi1> {
  %0 = tosa.gather %arg0, %arg1 : (tensor<13x21x3xi1>, tensor<13x26xi32>) -> tensor<13x26x3xi1>
  return %0 : tensor<13x26x3xi1>
}
"#,
            custom: r#"module {
  func.func @test_gather_bool_i32(%arg0: tensor<13x21x3xi1>, %arg1: tensor<13x26xi32>) -> tensor<13x26x3xi1> {
    %0 = tosa.gather %arg0, %arg1 : (tensor<13x21x3xi1>, tensor<13x26xi32>) -> tensor<13x26x3xi1>
    return %0 : tensor<13x26x3xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<13x21x3xi1>, tensor<13x26xi32>) -> tensor<13x26x3xi1>, sym_name = "test_gather_bool_i32"}> ({
  ^bb0(%arg0: tensor<13x21x3xi1>, %arg1: tensor<13x26xi32>):
    %0 = "tosa.gather"(%arg0, %arg1) : (tensor<13x21x3xi1>, tensor<13x26xi32>) -> tensor<13x26x3xi1>
    "func.return"(%0) : (tensor<13x26x3xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept gather_accept_2 {
            input: r#"func.func @test_gather_bool_i64(%arg0: tensor<13x21x3xi1>, %arg1: tensor<13x26xi64>) -> tensor<13x26x3xi1> {
  %0 = tosa.gather %arg0, %arg1 : (tensor<13x21x3xi1>, tensor<13x26xi64>) -> tensor<13x26x3xi1>
  return %0 : tensor<13x26x3xi1>
}
"#,
            custom: r#"module {
  func.func @test_gather_bool_i64(%arg0: tensor<13x21x3xi1>, %arg1: tensor<13x26xi64>) -> tensor<13x26x3xi1> {
    %0 = tosa.gather %arg0, %arg1 : (tensor<13x21x3xi1>, tensor<13x26xi64>) -> tensor<13x26x3xi1>
    return %0 : tensor<13x26x3xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<13x21x3xi1>, tensor<13x26xi64>) -> tensor<13x26x3xi1>, sym_name = "test_gather_bool_i64"}> ({
  ^bb0(%arg0: tensor<13x21x3xi1>, %arg1: tensor<13x26xi64>):
    %0 = "tosa.gather"(%arg0, %arg1) : (tensor<13x21x3xi1>, tensor<13x26xi64>) -> tensor<13x26x3xi1>
    "func.return"(%0) : (tensor<13x26x3xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify gather_reject_verify_3 {
            input: r#"func.func @test_gather_invalid_out_N(%arg0: tensor<13x21x3xf32>, %arg1: tensor<13x26xi32>) -> tensor<12x26x3xf32> {
  %0 = tosa.gather %arg0, %arg1 : (tensor<13x21x3xf32>, tensor<13x26xi32>) -> tensor<12x26x3xf32>
  return %0 : tensor<12x26x3xf32>
}
"#,
            error: r#"'tosa.gather' op requires output dimension 0 to have size 13, got 12"#,
        }
        reject_verify gather_reject_verify_4 {
            input: r#"func.func @test_gather_invalid_out_W(%arg0: tensor<13x21x3xf32>, %arg1: tensor<13x26xi32>) -> tensor<13x28x3xf32> {
  %0 = tosa.gather %arg0, %arg1 : (tensor<13x21x3xf32>, tensor<13x26xi32>) -> tensor<13x28x3xf32>
  return %0 : tensor<13x28x3xf32>
}
"#,
            error: r#"'tosa.gather' op requires output dimension 1 to have size 26, got 28"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::VerifyOp<'a> for GatherOp<'a> {}
