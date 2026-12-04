#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use super::_verify::Tosa as Rules;
use crate::Attribute;
use crate::Type;
use alloc::format;

/// `tosa.concat`: Concatenates tensors along one dimension.
///
/// Concatenate a list of tensors along a given axis.
/// No data conversion happens during a concat operation.
#[mlir::op(
    "tosa.concat",
    format = "$input1 attr-dict `:` functional-type($input1, $output)",
    results(output),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        TosaOp,
        TosaResolvableShapeOperands
    ),
    effects(),
    ods("axis" = C::Int {
        width: 32,
        sign: Sign::Signless,
        min: None,
        cases: None
    }),
    kinds(results = [K::Tensor]),
    types(
        "input1" = Tp::Or(&[
            Tp::UnrankedTensor,
            Tp::And(&[
                Tp::RankedTensor,
                Tp::DimsNonZero,
                Tp::Rank(
                    Cmp::Ge,
                    1
                )
            ])
        ]),
        "output" = Tp::Or(&[
            Tp::UnrankedTensor,
            Tp::And(&[
                Tp::RankedTensor,
                Tp::DimsNonZero,
                Tp::Rank(
                    Cmp::Ge,
                    1
                )
            ])
        ])
    ),
    verifier
)]
pub struct ConcatOp<'a> {
    #[slot(input1_ty)]
    pub input1: Vec<ValueId>,
    #[attr(int = "i32")]
    pub axis: Attribute<'a>,
    pub input1_ty: Vec<Type<'a>>,
    pub output: Type<'a>,
}

impl crate::VerifyOp for ConcatOp<'_> {
    fn verify(&self, cx: &crate::VerifyCx<'_, '_>) -> Result<(), crate::Invalid> {
        cx.check(|_, op| {
            let typed = op.ty.inputs.len() == op.operands.len() && op.ty.results.len() == op.results.len();
            if !typed {
                        return Ok(());
                    }
                    fn elem<'t>(t: Option<&'t Type<'t>>) -> Option<&'t Type<'t>> {
                        match t {
                            Some(Type::Shaped(s)) => Some(&*s.elem),
                            _ => None,
                        }
                    }
            if op.operands.is_empty() {
                return Err("expect at least one input".into());
            }
            let axis = match crate::op::prop(op, "axis") {
                Some(Attribute::Int { lit, .. }) => lit.trim().parse::<i64>().ok(),
                _ => None,
            };
            if let (Some(axis), Some(r)) = (axis, op.ty.inputs.iter().find_map(Rules::rank))
                && (axis < 0 || axis >= r as i64)
            {
                return Err(format!("expect axis to be within range 0 < axis < rank(input1[firstRankedTensorIdx]), got {axis}"));
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept concat_accept_0 {
            input: r#"func.func @concat_fold(%arg0: tensor<?x1xf32>) -> tensor<?x1xf32> {
  %0 = tosa.concat %arg0 {axis = 0 : i32}: (tensor<?x1xf32>) -> tensor<?x1xf32>
  return %0 : tensor<?x1xf32>
}
"#,
            custom: r#"module {
  func.func @concat_fold(%arg0: tensor<?x1xf32>) -> tensor<?x1xf32> {
    %0 = tosa.concat %arg0 {axis = 0 : i32} : (tensor<?x1xf32>) -> tensor<?x1xf32>
    return %0 : tensor<?x1xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x1xf32>) -> tensor<?x1xf32>, sym_name = "concat_fold"}> ({
  ^bb0(%arg0: tensor<?x1xf32>):
    %0 = "tosa.concat"(%arg0) <{axis = 0 : i32}> : (tensor<?x1xf32>) -> tensor<?x1xf32>
    "func.return"(%0) : (tensor<?x1xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept concat_accept_1 {
            input: r#"func.func @concat_fold_cast(%arg0: tensor<?x1xf32>) -> tensor<?x?xf32> {
  %0 = tosa.concat %arg0 {axis = 0 : i32}: (tensor<?x1xf32>) -> tensor<?x?xf32>
  return %0 : tensor<?x?xf32>
}
"#,
            custom: r#"module {
  func.func @concat_fold_cast(%arg0: tensor<?x1xf32>) -> tensor<?x?xf32> {
    %0 = tosa.concat %arg0 {axis = 0 : i32} : (tensor<?x1xf32>) -> tensor<?x?xf32>
    return %0 : tensor<?x?xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x1xf32>) -> tensor<?x?xf32>, sym_name = "concat_fold_cast"}> ({
  ^bb0(%arg0: tensor<?x1xf32>):
    %0 = "tosa.concat"(%arg0) <{axis = 0 : i32}> : (tensor<?x1xf32>) -> tensor<?x?xf32>
    "func.return"(%0) : (tensor<?x?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept concat_accept_2 {
            input: r#"func.func @concat_axis_dyn(%arg0: tensor<?x3xf32>, %arg1: tensor<?x3xf32>) -> () {

  %0 = "tosa.concat"(%arg0, %arg1) { axis = 0 : i32} : (tensor<?x3xf32>, tensor<?x3xf32>)  -> (tensor<?x3xf32>)
  return
}
"#,
            custom: r#"module {
  func.func @concat_axis_dyn(%arg0: tensor<?x3xf32>, %arg1: tensor<?x3xf32>) {
    %0 = tosa.concat %arg0, %arg1 {axis = 0 : i32} : (tensor<?x3xf32>, tensor<?x3xf32>) -> tensor<?x3xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x3xf32>, tensor<?x3xf32>) -> (), sym_name = "concat_axis_dyn"}> ({
  ^bb0(%arg0: tensor<?x3xf32>, %arg1: tensor<?x3xf32>):
    %0 = "tosa.concat"(%arg0, %arg1) <{axis = 0 : i32}> : (tensor<?x3xf32>, tensor<?x3xf32>) -> tensor<?x3xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify concat_reject_verify_3 {
            input: r#"func.func @test_concat_zero_inputs() {
  %0 = tosa.concat {axis = 0 : i32} : () -> tensor<*xf32>
}
"#,
            error: r#"'tosa.concat' op expect at least one input"#,
        }
        reject_verify concat_reject_verify_4 {
            input: r#"func.func @test_concat_axis_negative(%arg0: tensor<1x2xf32>, %arg1: tensor<2x2xf32>) -> tensor<2x2xf32> {
  %0 = tosa.concat %arg0, %arg1 {axis = -1 : i32} : (tensor<1x2xf32>, tensor<2x2xf32>) -> tensor<2x2xf32>
  return %0 : tensor<2x2xf32>
}
"#,
            error: r#"'tosa.concat' op expect axis to be within range 0 < axis < rank(input1[firstRankedTensorIdx]), got -1"#,
        }
    }
}
