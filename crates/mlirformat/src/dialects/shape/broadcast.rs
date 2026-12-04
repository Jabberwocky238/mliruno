#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.broadcast`: Returns the broadcasted output shape of two or more inputs
///
/// Returns the broadcasted shape for input shapes or extent tensors. The rest
/// of this description is simplified for the 2 input case but can be extended
/// to more inputs. Both operands can be of type `shape.shape` or
/// `tensor<?xindex>`. The result is of type `shape.shape` and, if both
/// operands are tensors, may be of type `tensor<?xindex>`.
///
/// If the two operand shapes are of different rank the smaller one is padded
/// with 1's from the left. The resulting broadcasted shape is then defined as
///
/// ```text
/// result[i] = lhs[i] if lhs[i] == rhs[i]
///           = lhs[i] if rhs[i] == 1
///           = rhs[i] if lhs[i] == 1.
/// ```
///
/// In case the resulting shape is undefined, i.e. if corresponding extents are
/// different from each other but none is 1, the result is an error shape.
/// Likewise error values are propagated if any of the operands holds an error
/// value. If the result type is an extent tensor (and can therefore not hold
/// the error value) the behavior may be undefined. The optional string
/// attribute can be used to describe the error case.
#[mlir::op(
    "shape.broadcast",
    format = "$shapes attr-dict `:` type($shapes) `->` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        IsCommutative
    ),
    effects(),
    ods("error" = C::Str),
    types(
        "shapes" = Tp::Or(&[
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
pub struct BroadcastOp<'a> {
    #[slot(shapes_ty)]
    pub shapes: Vec<ValueId>,
    pub error: Option<Attribute<'a>>,
    pub shapes_ty: Vec<Type<'a>>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept broadcast_accept_0 {
            input: r#"func.func @broadcast(%arg0 : !shape.shape, %arg1 : !shape.shape) {
  %0 = shape.broadcast %arg0, %arg1
      : !shape.shape, !shape.shape -> !shape.shape
  return
}
"#,
            custom: r#"module {
  func.func @broadcast(%arg0: !shape.shape, %arg1: !shape.shape) {
    %0 = shape.broadcast %arg0, %arg1 : !shape.shape, !shape.shape -> !shape.shape
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!shape.shape, !shape.shape) -> (), sym_name = "broadcast"}> ({
  ^bb0(%arg0: !shape.shape, %arg1: !shape.shape):
    %0 = "shape.broadcast"(%arg0, %arg1) : (!shape.shape, !shape.shape) -> !shape.shape
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept broadcast_accept_1 {
            input: r#"func.func @broadcast_as_from_extent_tensor(%a : tensor<?xindex>) -> !shape.shape {
  %0 = shape.broadcast %a : tensor<?xindex> -> !shape.shape
  return %0 : !shape.shape
}
"#,
            custom: r#"module {
  func.func @broadcast_as_from_extent_tensor(%arg0: tensor<?xindex>) -> !shape.shape {
    %0 = shape.broadcast %arg0 : tensor<?xindex> -> !shape.shape
    return %0 : !shape.shape
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?xindex>) -> !shape.shape, sym_name = "broadcast_as_from_extent_tensor"}> ({
  ^bb0(%arg0: tensor<?xindex>):
    %0 = "shape.broadcast"(%arg0) : (tensor<?xindex>) -> !shape.shape
    "func.return"(%0) : (!shape.shape) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept broadcast_accept_2 {
            input: r#"func.func @broadcast_as_tensor_cast(%a : tensor<3xindex>) -> tensor<?xindex> {
  %0 = shape.broadcast %a : tensor<3xindex> -> tensor<?xindex>
  return %0 : tensor<?xindex>
}
"#,
            custom: r#"module {
  func.func @broadcast_as_tensor_cast(%arg0: tensor<3xindex>) -> tensor<?xindex> {
    %0 = shape.broadcast %arg0 : tensor<3xindex> -> tensor<?xindex>
    return %0 : tensor<?xindex>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<3xindex>) -> tensor<?xindex>, sym_name = "broadcast_as_tensor_cast"}> ({
  ^bb0(%arg0: tensor<3xindex>):
    %0 = "shape.broadcast"(%arg0) : (tensor<3xindex>) -> tensor<?xindex>
    "func.return"(%0) : (tensor<?xindex>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept broadcast_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!shape.shape, !shape.shape) -> (), sym_name = "broadcast"}> ({
  ^bb0(%arg0: !shape.shape, %arg1: !shape.shape):
    %0 = "shape.broadcast"(%arg0, %arg1) <{error = "x"}> : (!shape.shape, !shape.shape) -> !shape.shape
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @broadcast(%arg0: !shape.shape, %arg1: !shape.shape) {
    %0 = shape.broadcast %arg0, %arg1 {error = "x"} : !shape.shape, !shape.shape -> !shape.shape
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!shape.shape, !shape.shape) -> (), sym_name = "broadcast"}> ({
  ^bb0(%arg0: !shape.shape, %arg1: !shape.shape):
    %0 = "shape.broadcast"(%arg0, %arg1) <{error = "x"}> : (!shape.shape, !shape.shape) -> !shape.shape
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept broadcast_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!shape.shape, !shape.shape) -> (), sym_name = "broadcast"}> ({
  ^bb0(%arg0: !shape.shape, %arg1: !shape.shape):
    %0 = "shape.broadcast"() : () -> !shape.shape
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @broadcast(%arg0: !shape.shape, %arg1: !shape.shape) {
    %0 = shape.broadcast  :  -> !shape.shape
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!shape.shape, !shape.shape) -> (), sym_name = "broadcast"}> ({
  ^bb0(%arg0: !shape.shape, %arg1: !shape.shape):
    %0 = "shape.broadcast"() : () -> !shape.shape
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
