#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.const_shape`: Constant Shape operator.
///
/// A node containing a constant shape.
///
/// Example:
///
/// ```mlir
/// // Generic form
/// %out = "tosa.const_shape"() {values = dense<0> : tensor<4xindex>} : () -> !tosa.shape<4>
/// ```
#[mlir::op(
    "tosa.const_shape",
    format = " attr-dict `:` functional-type(, $output)",
    results(output),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        ConstantLike,
        TosaOp,
        TosaResolvableShapeOperands,
        TosaShapeOperator
    ),
    effects(),
    ods("values" = C::Elements {
        elem: Elem::Index,
        shape: None
    }),
    types("output" = Tp::Dialect("tosa.shape"))
)]
pub struct ConstShapeOp<'a> {
    pub values: Attribute<'a>,
    #[dtype(strip = "tosa.shape")]
    pub output: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept const_shape_accept_0 {
            input: r#"func.func @test_const_shape() -> !tosa.shape<4> {
  %cst = tosa.const_shape {values = dense<1> : tensor<4xindex>} : () -> !tosa.shape<4>
  return %cst : !tosa.shape<4>
}
"#,
            custom: r#"module {
  func.func @test_const_shape() -> !tosa.shape<4> {
    %0 = tosa.const_shape  {values = dense<1> : tensor<4xindex>} : () -> !tosa.shape<4>
    return %0 : !tosa.shape<4>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> !tosa.shape<4>, sym_name = "test_const_shape"}> ({
    %0 = "tosa.const_shape"() <{values = dense<1> : tensor<4xindex>}> : () -> !tosa.shape<4>
    "func.return"(%0) : (!tosa.shape<4>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept const_shape_accept_1 {
            input: r#"func.func @const_shape_empty() -> !tosa.shape<0> {
  %res = "tosa.const_shape"() <{values = dense<> : tensor<0xindex>}> : () -> !tosa.shape<0>
  return %res : !tosa.shape<0>
}
"#,
            custom: r#"module {
  func.func @const_shape_empty() -> !tosa.shape<0> {
    %0 = tosa.const_shape  {values = dense<> : tensor<0xindex>} : () -> !tosa.shape<0>
    return %0 : !tosa.shape<0>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> !tosa.shape<0>, sym_name = "const_shape_empty"}> ({
    %0 = "tosa.const_shape"() <{values = dense<> : tensor<0xindex>}> : () -> !tosa.shape<0>
    "func.return"(%0) : (!tosa.shape<0>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept const_shape_accept_2 {
            input: r#"func.func @test_exp2_shape() {
  %a = tosa.const_shape {values = dense<[5, 7, 10, 1]> : tensor<4xindex>} : () -> !tosa.shape<4>
  %b = tosa.exp2_shape %a : (!tosa.shape<4>) -> !tosa.shape<4>
  return
}
"#,
            custom: r#"module {
  func.func @test_exp2_shape() {
    %0 = tosa.const_shape  {values = dense<[5, 7, 10, 1]> : tensor<4xindex>} : () -> !tosa.shape<4>
    %1 = tosa.exp2_shape %0 : (!tosa.shape<4>) -> !tosa.shape<4>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "test_exp2_shape"}> ({
    %0 = "tosa.const_shape"() <{values = dense<[5, 7, 10, 1]> : tensor<4xindex>}> : () -> !tosa.shape<4>
    %1 = "tosa.exp2_shape"(%0) : (!tosa.shape<4>) -> !tosa.shape<4>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
