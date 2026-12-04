#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.shape_eq`: Returns whether the input shapes or extent tensors are equal
///
/// Takes one or more shape or extent tensor operands and determines whether
/// they are equal. When extent tensors are compared to shapes they are
/// regarded as their equivalent non-error shapes. Error shapes can be tested
/// for equality like any other shape value, meaning that the error value is
/// equal to itself.
#[mlir::op(
    "shape.shape_eq",
    format = "$shapes attr-dict `:` type($shapes)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        IsCommutative
    ),
    effects(),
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
pub struct ShapeEqOp<'a> {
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
        accept shape_eq_accept_0 {
            input: r#"func.func @shape_eq(%a : tensor<?xindex>, %b : tensor<?xindex>) -> i1 {
  %result = shape.shape_eq %a, %b : tensor<?xindex>, tensor<?xindex>
  return %result : i1
}
"#,
            custom: r#"module {
  func.func @shape_eq(%arg0: tensor<?xindex>, %arg1: tensor<?xindex>) -> i1 {
    %0 = shape.shape_eq %arg0, %arg1 : tensor<?xindex>, tensor<?xindex>
    return %0 : i1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?xindex>, tensor<?xindex>) -> i1, sym_name = "shape_eq"}> ({
  ^bb0(%arg0: tensor<?xindex>, %arg1: tensor<?xindex>):
    %0 = "shape.shape_eq"(%arg0, %arg1) : (tensor<?xindex>, tensor<?xindex>) -> i1
    "func.return"(%0) : (i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept shape_eq_accept_1 {
            input: r#"func.func @shape_eq_do_not_fold(%a : !shape.shape) -> i1 {
  %b = shape.const_shape [4, 5, 6] : !shape.shape
  %result = shape.shape_eq %a, %b : !shape.shape, !shape.shape
  return %result : i1
}
"#,
            custom: r#"module {
  func.func @shape_eq_do_not_fold(%arg0: !shape.shape) -> i1 {
    %0 = shape.const_shape [4, 5, 6] : !shape.shape
    %1 = shape.shape_eq %arg0, %0 : !shape.shape, !shape.shape
    return %1 : i1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!shape.shape) -> i1, sym_name = "shape_eq_do_not_fold"}> ({
  ^bb0(%arg0: !shape.shape):
    %0 = "shape.const_shape"() <{shape = dense<[4, 5, 6]> : tensor<3xindex>}> : () -> !shape.shape
    %1 = "shape.shape_eq"(%arg0, %0) : (!shape.shape, !shape.shape) -> i1
    "func.return"(%1) : (i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept shape_eq_accept_2 {
            input: r#"func.func @shape_eq(%a : tensor<?xindex>, %b : tensor<?xindex>, %c : tensor<?xindex>) -> i1 {
  %result = shape.shape_eq %a, %b, %c : tensor<?xindex>, tensor<?xindex>, tensor<?xindex>
  return %result : i1
}
"#,
            custom: r#"module {
  func.func @shape_eq(%arg0: tensor<?xindex>, %arg1: tensor<?xindex>, %arg2: tensor<?xindex>) -> i1 {
    %0 = shape.shape_eq %arg0, %arg1, %arg2 : tensor<?xindex>, tensor<?xindex>, tensor<?xindex>
    return %0 : i1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?xindex>, tensor<?xindex>, tensor<?xindex>) -> i1, sym_name = "shape_eq"}> ({
  ^bb0(%arg0: tensor<?xindex>, %arg1: tensor<?xindex>, %arg2: tensor<?xindex>):
    %0 = "shape.shape_eq"(%arg0, %arg1, %arg2) : (tensor<?xindex>, tensor<?xindex>, tensor<?xindex>) -> i1
    "func.return"(%0) : (i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept shape_eq_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?xindex>, tensor<?xindex>) -> i1, sym_name = "shape_eq"}> ({
  ^bb0(%arg0: tensor<?xindex>, %arg1: tensor<?xindex>):
    %0 = "shape.shape_eq"() : () -> i1
    "func.return"(%0) : (i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @shape_eq(%arg0: tensor<?xindex>, %arg1: tensor<?xindex>) -> i1 {
    %0 = shape.shape_eq  : 
    return %0 : i1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?xindex>, tensor<?xindex>) -> i1, sym_name = "shape_eq"}> ({
  ^bb0(%arg0: tensor<?xindex>, %arg1: tensor<?xindex>):
    %0 = "shape.shape_eq"() : () -> i1
    "func.return"(%0) : (i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
