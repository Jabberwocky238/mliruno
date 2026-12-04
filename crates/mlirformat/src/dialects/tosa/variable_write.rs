#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use super::_verify::Tosa as Rules;
use crate::Type;

/// `tosa.variable_write`: write_buffer operator
///
/// Assigns a value to the pseudo-buffer resource holding a persistent mutable tensor.
#[mlir::op(
    "tosa.variable_write",
    format = "$name attr-dict `,` $input1 `:` type($input1)",
    traits(
        TosaOp,
        TosaResolvableShapeOperands
    ),
    ods("name" = C::Str),
    kinds(operands = [K::Tensor]),
    types("input1" = Tp::And(&[
        Tp::Tensor,
        Tp::Or(&[
            Tp::And(&[
                Tp::RankedTensor,
                Tp::DimsNonZero
            ]),
            Tp::UnrankedTensor
        ])
    ])),
    verifier
)]
pub struct VariableWriteOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[attr(symbol)]
    pub name: Attribute<'a>,
    pub input1_ty: Type<'a>,
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> crate::VerifyOp<'a> for VariableWriteOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let __inputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().operands(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let __outputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().results(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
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
            Rules::variable(v, op)?;
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept variable_write_accept_0 {
            input: r#"module {
  tosa.variable @var_x : tensor<f32>
  func.func @test_stateful_ops(%arg0: tensor<f32>) -> (tensor<f32>) {
    tosa.variable_write @var_x, %arg0 : tensor<f32>
    %0 = tosa.variable_read @var_x : tensor<f32>
    return %0 : tensor<f32>
  }
}
"#,
            custom: r#"module {
  tosa.variable @var_x : tensor<f32>
  func.func @test_stateful_ops(%arg0: tensor<f32>) -> tensor<f32> {
    tosa.variable_write @var_x, %arg0 : tensor<f32>
    %0 = tosa.variable_read @var_x : tensor<f32>
    return %0 : tensor<f32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "tosa.variable"() <{sym_name = "var_x", type = f32, var_shape = dense<> : tensor<0xindex>}> : () -> ()
  "func.func"() <{function_type = (tensor<f32>) -> tensor<f32>, sym_name = "test_stateful_ops"}> ({
  ^bb0(%arg0: tensor<f32>):
    "tosa.variable_write"(%arg0) <{name = "var_x"}> : (tensor<f32>) -> ()
    %0 = "tosa.variable_read"() <{name = "var_x"}> : () -> tensor<f32>
    "func.return"(%0) : (tensor<f32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept variable_write_accept_1 {
            input: r#"module {
  tosa.variable @var_x = dense<7.000000e+00> : tensor<1xf32>
  func.func @test_stateful_ops(%arg0: tensor<1xf32>) -> (tensor<1xf32>) {
    tosa.variable_write @var_x, %arg0 : tensor<1xf32>
    %0 = tosa.variable_read @var_x : tensor<1xf32>
    return %0 : tensor<1xf32>
  }
}
"#,
            custom: r#"module {
  tosa.variable @var_x = dense<7.000000e+00> : tensor<1xf32>
  func.func @test_stateful_ops(%arg0: tensor<1xf32>) -> tensor<1xf32> {
    tosa.variable_write @var_x, %arg0 : tensor<1xf32>
    %0 = tosa.variable_read @var_x : tensor<1xf32>
    return %0 : tensor<1xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "tosa.variable"() <{initial_value = dense<7.000000e+00> : tensor<1xf32>, sym_name = "var_x", type = f32, var_shape = dense<1> : tensor<1xindex>}> : () -> ()
  "func.func"() <{function_type = (tensor<1xf32>) -> tensor<1xf32>, sym_name = "test_stateful_ops"}> ({
  ^bb0(%arg0: tensor<1xf32>):
    "tosa.variable_write"(%arg0) <{name = "var_x"}> : (tensor<1xf32>) -> ()
    %0 = "tosa.variable_read"() <{name = "var_x"}> : () -> tensor<1xf32>
    "func.return"(%0) : (tensor<1xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept variable_write_accept_2 {
            input: r#"module {
  tosa.variable @stored_var = dense<3.14> : tensor<f32>

  func.func @test_variable_scalar(%arg0: tensor<f32>) -> () {
    %0 = tosa.variable_read @stored_var : tensor<f32>
    %1 = "tosa.add"(%arg0, %0) : (tensor<f32>, tensor<f32>) -> tensor<f32>
    tosa.variable_write @stored_var, %1 : tensor<f32>
    return
  }
}
"#,
            custom: r#"module {
  tosa.variable @stored_var = dense<3.140000e+00> : tensor<f32>
  func.func @test_variable_scalar(%arg0: tensor<f32>) {
    %0 = tosa.variable_read @stored_var : tensor<f32>
    %1 = tosa.add %arg0, %0 : (tensor<f32>, tensor<f32>) -> tensor<f32>
    tosa.variable_write @stored_var, %1 : tensor<f32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "tosa.variable"() <{initial_value = dense<3.140000e+00> : tensor<f32>, sym_name = "stored_var", type = f32, var_shape = dense<> : tensor<0xindex>}> : () -> ()
  "func.func"() <{function_type = (tensor<f32>) -> (), sym_name = "test_variable_scalar"}> ({
  ^bb0(%arg0: tensor<f32>):
    %0 = "tosa.variable_read"() <{name = "stored_var"}> : () -> tensor<f32>
    %1 = "tosa.add"(%arg0, %0) : (tensor<f32>, tensor<f32>) -> tensor<f32>
    "tosa.variable_write"(%1) <{name = "stored_var"}> : (tensor<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify variable_write_reject_verify_3 {
            input: r#"func.func @test_variable_write_no_declaration(%arg0: tensor<f32>) -> () {
  tosa.variable_write @stored_var, %arg0 : tensor<f32>
  return
}
"#,
            error: r#"'tosa.variable_write' op 'stored_var' has not been declared by 'tosa.variable'"#,
        }
        reject_verify variable_write_reject_verify_4 {
            input: r#"module {
  tosa.variable @stored_var = dense<-1.2> : tensor<2x4x8xf32>

  func.func @test_variable_write_type_mismatch(%arg0: tensor<2x4x8xi32>) -> () {
    tosa.variable_write @stored_var, %arg0 : tensor<2x4x8xi32>
    return
  }
}
"#,
            error: r#"'tosa.variable_write' op require same element type for 'input1' ('i32') and the input tensor ('f32')"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::VerifyOp<'a> for VariableWriteOp<'a> {}
