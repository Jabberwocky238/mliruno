#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use super::_verify::Tosa as Rules;
use alloc::vec::Vec;
use alloc::format;

/// `tosa.concat_shape`: Concatenates a list of shapes.
///
/// Concatenates a list of shapes into a new shape with length equal to the sum
/// of the lengths of the inputs.
#[mlir::op(
    "tosa.concat_shape",
    format = "$input attr-dict `:` functional-type($input, $output)",
    results(output),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        TosaOp,
        TosaResolvableShapeOperands,
        TosaShapeOperator
    ),
    effects(),
    types(
        "input" = Tp::Dialect("tosa.shape"),
        "output" = Tp::Dialect("tosa.shape")
    ),
    verifier
)]
pub struct ConcatShapeOp<'a> {
    #[slot(input_ty)]
    pub input: Vec<ValueId>,
    pub input_ty: Vec<Type<'a>>,
    #[dtype(strip = "tosa.shape")]
    pub output: Type<'a>,
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> crate::VerifyOp<'a> for ConcatShapeOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let __outputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().results(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let __inputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().operands(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let input = __inputs.first().filter(|_| __inputs.len() == v.ssa().operands(op).len());
            if __inputs.len() == v.ssa().operands(op).len() {
                if v.ssa().operands(op).is_empty() {
                    return Err("requires at least one input shape".into());
                }
                let Some(ins) = __inputs.iter().map(Rules::shape_rank).collect::<Option<Vec<u64>>>() else { return Ok(()) };
                if ins.contains(&0) {
                    return Err("requires all inputs shapes have a rank greater than 0".into());
                }
                let sum: u64 = ins.iter().sum();
                if let Some(out) = __outputs.first().and_then(Rules::shape_rank)
                    && out != sum
                {
                    return Err(format!("requires output shape rank to be equal to the sum of the input shape ranks ({sum}), got {out}"));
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
        accept concat_shape_accept_0 {
            input: r#"func.func @test_concat_shape() -> !tosa.shape<4> {
  %a = tosa.const_shape {values = dense<[4, 9]> : tensor<2xindex>} : () -> !tosa.shape<2>
  %b = tosa.const_shape {values = dense<[5, 19]> : tensor<2xindex>} : () -> !tosa.shape<2>
  %c = tosa.concat_shape %a, %b : (!tosa.shape<2>, !tosa.shape<2>) -> !tosa.shape<4>
  return %c : !tosa.shape<4>
}
"#,
            custom: r#"module {
  func.func @test_concat_shape() -> !tosa.shape<4> {
    %0 = tosa.const_shape  {values = dense<[4, 9]> : tensor<2xindex>} : () -> !tosa.shape<2>
    %1 = tosa.const_shape  {values = dense<[5, 19]> : tensor<2xindex>} : () -> !tosa.shape<2>
    %2 = tosa.concat_shape %0, %1 : (!tosa.shape<2>, !tosa.shape<2>) -> !tosa.shape<4>
    return %2 : !tosa.shape<4>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> !tosa.shape<4>, sym_name = "test_concat_shape"}> ({
    %0 = "tosa.const_shape"() <{values = dense<[4, 9]> : tensor<2xindex>}> : () -> !tosa.shape<2>
    %1 = "tosa.const_shape"() <{values = dense<[5, 19]> : tensor<2xindex>}> : () -> !tosa.shape<2>
    %2 = "tosa.concat_shape"(%0, %1) : (!tosa.shape<2>, !tosa.shape<2>) -> !tosa.shape<4>
    "func.return"(%2) : (!tosa.shape<4>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept concat_shape_accept_1 {
            input: r#"func.func @test_concat_shape_rank6() -> !tosa.shape<12> {
  %a = tosa.const_shape {values = dense<[1, 2, 3, 4, 5, 6]> : tensor<6xindex>} : () -> !tosa.shape<6>
  %b = tosa.const_shape {values = dense<[7, 8, 9, 10, 11, 12]> : tensor<6xindex>} : () -> !tosa.shape<6>
  %c = tosa.concat_shape %a, %b : (!tosa.shape<6>, !tosa.shape<6>) -> !tosa.shape<12>
  return %c : !tosa.shape<12>
}
"#,
            custom: r#"module {
  func.func @test_concat_shape_rank6() -> !tosa.shape<12> {
    %0 = tosa.const_shape  {values = dense<[1, 2, 3, 4, 5, 6]> : tensor<6xindex>} : () -> !tosa.shape<6>
    %1 = tosa.const_shape  {values = dense<[7, 8, 9, 10, 11, 12]> : tensor<6xindex>} : () -> !tosa.shape<6>
    %2 = tosa.concat_shape %0, %1 : (!tosa.shape<6>, !tosa.shape<6>) -> !tosa.shape<12>
    return %2 : !tosa.shape<12>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> !tosa.shape<12>, sym_name = "test_concat_shape_rank6"}> ({
    %0 = "tosa.const_shape"() <{values = dense<[1, 2, 3, 4, 5, 6]> : tensor<6xindex>}> : () -> !tosa.shape<6>
    %1 = "tosa.const_shape"() <{values = dense<[7, 8, 9, 10, 11, 12]> : tensor<6xindex>}> : () -> !tosa.shape<6>
    %2 = "tosa.concat_shape"(%0, %1) : (!tosa.shape<6>, !tosa.shape<6>) -> !tosa.shape<12>
    "func.return"(%2) : (!tosa.shape<12>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept concat_shape_accept_2 {
            input: r#"func.func @test_concat_shape() -> !tosa.shape<5> {
  %0 = tosa.const_shape {values = dense<[10]> : tensor<1xindex>} : () -> !tosa.shape<1>
  %1 = tosa.const_shape {values = dense<[10, 15]> : tensor<2xindex>} : () -> !tosa.shape<2>
  %2 = tosa.const_shape {values = dense<[5, 2]> : tensor<2xindex>} : () -> !tosa.shape<2>
  %3 = tosa.concat_shape %0, %1, %2 : (!tosa.shape<1>, !tosa.shape<2>, !tosa.shape<2>) -> !tosa.shape<5>
  return %3 : !tosa.shape<5>
}
"#,
            custom: r#"module {
  func.func @test_concat_shape() -> !tosa.shape<5> {
    %0 = tosa.const_shape  {values = dense<10> : tensor<1xindex>} : () -> !tosa.shape<1>
    %1 = tosa.const_shape  {values = dense<[10, 15]> : tensor<2xindex>} : () -> !tosa.shape<2>
    %2 = tosa.const_shape  {values = dense<[5, 2]> : tensor<2xindex>} : () -> !tosa.shape<2>
    %3 = tosa.concat_shape %0, %1, %2 : (!tosa.shape<1>, !tosa.shape<2>, !tosa.shape<2>) -> !tosa.shape<5>
    return %3 : !tosa.shape<5>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> !tosa.shape<5>, sym_name = "test_concat_shape"}> ({
    %0 = "tosa.const_shape"() <{values = dense<10> : tensor<1xindex>}> : () -> !tosa.shape<1>
    %1 = "tosa.const_shape"() <{values = dense<[10, 15]> : tensor<2xindex>}> : () -> !tosa.shape<2>
    %2 = "tosa.const_shape"() <{values = dense<[5, 2]> : tensor<2xindex>}> : () -> !tosa.shape<2>
    %3 = "tosa.concat_shape"(%0, %1, %2) : (!tosa.shape<1>, !tosa.shape<2>, !tosa.shape<2>) -> !tosa.shape<5>
    "func.return"(%3) : (!tosa.shape<5>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify concat_shape_reject_verify_3 {
            input: r#"func.func @test_concat_shape_no_inputs() -> !tosa.shape<0> {
  %0 = tosa.concat_shape {} : () -> !tosa.shape<0>
  return %0 : !tosa.shape<0>
}
"#,
            error: r#"'tosa.concat_shape' op requires at least one input shape"#,
        }
        reject_verify concat_shape_reject_verify_4 {
            input: r#"func.func @test_concat_shape_rank_0() -> !tosa.shape<0> {
  %0 = tosa.const_shape {values = dense<[]> : tensor<0xindex>} : () -> !tosa.shape<0>
  %1 = tosa.const_shape {values = dense<[]> : tensor<0xindex>} : () -> !tosa.shape<0>
  %2 = tosa.const_shape {values = dense<[]> : tensor<0xindex>} : () -> !tosa.shape<0>
  %3 = tosa.concat_shape %0, %1, %2 : (!tosa.shape<0>, !tosa.shape<0>, !tosa.shape<0>) -> !tosa.shape<0>
  return %3 : !tosa.shape<0>
}
"#,
            error: r#"'tosa.concat_shape' op requires all inputs shapes have a rank greater than 0"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::VerifyOp<'a> for ConcatShapeOp<'a> {}
