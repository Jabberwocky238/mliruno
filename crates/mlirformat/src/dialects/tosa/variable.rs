#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.variable`: Defines a variable
///
/// Defines a new TOSA variable. This is a persistent mutable value across multiple
/// TOSA graph invocations. Modifications are expressed using read/write semantics.
#[mlir::op(
    "tosa.variable",
    format = "$sym_name attr-dict custom<VariableOpTypeOrInitialValue>($var_shape, $type, $initial_value)",
    traits(
        TosaOp,
        TosaResolvableShapeOperands
    ),
    ods(
        "sym_name" = C::Str,
        "var_shape" = C::Elements {
            elem: Elem::Index,
            shape: None
        },
        "type" = C::Type(None)
    )
)]
pub struct VariableOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    pub var_shape: Attribute<'a>,
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
    pub initial_value: Option<Attribute<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept variable_accept_0 {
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
        accept variable_accept_1 {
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
        accept variable_accept_2 {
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
    }
}

impl<'a> crate::SymbolOpInterface<'a> for VariableOp<'a> {}
