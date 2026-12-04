#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.shape_of`: Returns shape of a value or shaped type operand
///
/// The operation takes a value or a shaped operand as an argument and it
/// returns a shape or extent tensor.
#[mlir::op(
    "shape.shape_of",
    format = "$arg attr-dict `:` type($arg) `->` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "arg" = Tp::Or(&[
            Tp::And(&[
                Tp::Shaped,
                Tp::Elem(&Tp::Not(&Tp::Token))
            ]),
            Tp::Dialect("shape.value_shape")
        ]),
        "result" = Tp::Or(&[
            Tp::Dialect("shape.shape"),
            Tp::And(&[
                Tp::RankedTensor,
                Tp::HasRank,
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::Elem(&Tp::Index)
            ])
        ])
    )
)]
pub struct ShapeOfOp<'a> {
    #[slot(arg_ty)]
    pub arg: ValueId,
    pub arg_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept shape_of_accept_0 {
            input: r#"func.func @shape_of(%arg : tensor<*xf32>) {
  %shape = shape.shape_of %arg : tensor<*xf32> -> !shape.shape
  return
}
"#,
            custom: r#"module {
  func.func @shape_of(%arg0: tensor<*xf32>) {
    %0 = shape.shape_of %arg0 : tensor<*xf32> -> !shape.shape
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<*xf32>) -> (), sym_name = "shape_of"}> ({
  ^bb0(%arg0: tensor<*xf32>):
    %0 = "shape.shape_of"(%arg0) : (tensor<*xf32>) -> !shape.shape
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept shape_of_accept_1 {
            input: r#"func.func @shape_of_zero_d(%arg : tensor<f32>) {
  %shape = shape.shape_of %arg : tensor<f32> -> tensor<?xindex>
  return
}
"#,
            custom: r#"module {
  func.func @shape_of_zero_d(%arg0: tensor<f32>) {
    %0 = shape.shape_of %arg0 : tensor<f32> -> tensor<?xindex>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<f32>) -> (), sym_name = "shape_of_zero_d"}> ({
  ^bb0(%arg0: tensor<f32>):
    %0 = "shape.shape_of"(%arg0) : (tensor<f32>) -> tensor<?xindex>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept shape_of_accept_2 {
            input: r#"func.func @shape_of_unranked(%arg : tensor<*xf32>) {
  %shape = shape.shape_of %arg : tensor<*xf32> -> tensor<?xindex>
  return
}
"#,
            custom: r#"module {
  func.func @shape_of_unranked(%arg0: tensor<*xf32>) {
    %0 = shape.shape_of %arg0 : tensor<*xf32> -> tensor<?xindex>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<*xf32>) -> (), sym_name = "shape_of_unranked"}> ({
  ^bb0(%arg0: tensor<*xf32>):
    %0 = "shape.shape_of"(%arg0) : (tensor<*xf32>) -> tensor<?xindex>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
