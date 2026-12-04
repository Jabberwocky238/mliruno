#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.is_broadcastable`: Determines if 2+ shapes can be successfully broadcasted
///
/// Given multiple input shapes or extent tensors, return a predicate
/// specifying if they are broadcastable. This broadcastable follows the same
/// logic as what shape.broadcast documents.
///
/// Concretely, shape.is_broadcastable returning true implies that
/// shape.broadcast will not give an error, and shape.cstr_broadcastable will
/// not result in an assertion failure. Similarly, false implies an error or
/// assertion failure.
///
/// Example:
/// ```mlir
/// %true = shape.is_broadcastable [2,2], [3,1,2]
/// %false = shape.is_broadcastable [2,2], [3,2]
/// ```
#[mlir::op(
    "shape.is_broadcastable",
    format = "$shapes attr-dict `:` type($shapes)",
    results(result),
    traits(IsCommutative),
    kinds(results = [K::Integer]),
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
        "result" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        )
    )
)]
pub struct IsBroadcastableOp<'a> {
    #[slot(shapes_ty)]
    pub shapes: Vec<ValueId>,
    pub shapes_ty: Vec<Type<'a>>,
    #[dtype(is = i1)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept is_broadcastable_accept_0 {
            input: r#"func.func @is_broadcastable_on_same_shape(%shape : !shape.shape) -> i1 {
  %0 = shape.is_broadcastable %shape, %shape, %shape
      : !shape.shape, !shape.shape, !shape.shape
  return %0 : i1
}
"#,
            custom: r#"module {
  func.func @is_broadcastable_on_same_shape(%arg0: !shape.shape) -> i1 {
    %0 = shape.is_broadcastable %arg0, %arg0, %arg0 : !shape.shape, !shape.shape, !shape.shape
    return %0 : i1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!shape.shape) -> i1, sym_name = "is_broadcastable_on_same_shape"}> ({
  ^bb0(%arg0: !shape.shape):
    %0 = "shape.is_broadcastable"(%arg0, %arg0, %arg0) : (!shape.shape, !shape.shape, !shape.shape) -> i1
    "func.return"(%0) : (i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept is_broadcastable_accept_1 {
            input: r#"func.func @try_is_broadcastable (%a : tensor<2xindex>, %b : tensor<3xindex>, %c : tensor<2xindex>) -> i1 {
  %0 = shape.is_broadcastable %a, %b, %c : tensor<2xindex>, tensor<3xindex>, tensor<2xindex>
  return %0 : i1
}
"#,
            custom: r#"module {
  func.func @try_is_broadcastable(%arg0: tensor<2xindex>, %arg1: tensor<3xindex>, %arg2: tensor<2xindex>) -> i1 {
    %0 = shape.is_broadcastable %arg0, %arg1, %arg2 : tensor<2xindex>, tensor<3xindex>, tensor<2xindex>
    return %0 : i1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<2xindex>, tensor<3xindex>, tensor<2xindex>) -> i1, sym_name = "try_is_broadcastable"}> ({
  ^bb0(%arg0: tensor<2xindex>, %arg1: tensor<3xindex>, %arg2: tensor<2xindex>):
    %0 = "shape.is_broadcastable"(%arg0, %arg1, %arg2) : (tensor<2xindex>, tensor<3xindex>, tensor<2xindex>) -> i1
    "func.return"(%0) : (i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept is_broadcastable_accept_2 {
            input: r#"func.func @is_broadcastable_on_duplicate_shapes(%a : !shape.shape, %b : !shape.shape)
    -> i1 {
  %0 = shape.is_broadcastable %a, %b, %a, %a, %a, %b : !shape.shape,
      !shape.shape, !shape.shape, !shape.shape, !shape.shape, !shape.shape
  return %0 : i1
}
"#,
            custom: r#"module {
  func.func @is_broadcastable_on_duplicate_shapes(%arg0: !shape.shape, %arg1: !shape.shape) -> i1 {
    %0 = shape.is_broadcastable %arg0, %arg1, %arg0, %arg0, %arg0, %arg1 : !shape.shape, !shape.shape, !shape.shape, !shape.shape, !shape.shape, !shape.shape
    return %0 : i1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!shape.shape, !shape.shape) -> i1, sym_name = "is_broadcastable_on_duplicate_shapes"}> ({
  ^bb0(%arg0: !shape.shape, %arg1: !shape.shape):
    %0 = "shape.is_broadcastable"(%arg0, %arg1, %arg0, %arg0, %arg0, %arg1) : (!shape.shape, !shape.shape, !shape.shape, !shape.shape, !shape.shape, !shape.shape) -> i1
    "func.return"(%0) : (i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept is_broadcastable_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!shape.shape) -> i1, sym_name = "is_broadcastable_on_same_shape"}> ({
  ^bb0(%arg0: !shape.shape):
    %0 = "shape.is_broadcastable"() : () -> i1
    "func.return"(%0) : (i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @is_broadcastable_on_same_shape(%arg0: !shape.shape) -> i1 {
    %0 = shape.is_broadcastable  : 
    return %0 : i1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!shape.shape) -> i1, sym_name = "is_broadcastable_on_same_shape"}> ({
  ^bb0(%arg0: !shape.shape):
    %0 = "shape.is_broadcastable"() : () -> i1
    "func.return"(%0) : (i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
