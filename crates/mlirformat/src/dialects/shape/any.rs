#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.any`: Return any combination of the input shapes
///
/// This operation takes multiple input shapes or extent tensors and returns
/// some combination of their dimensions. This can be best seen with examples
/// below.
///
/// The result is undefined, but still side-effect free, in cases where the
/// inputs have differing ranks or differ in extents of shared dimensions.
///
/// Example:
/// ```mlir
/// %s0 = shape.any [2,?], [?,3] // [2,3]
/// %s1 = shape.any [?,?], [1,2] // [1,2]
/// ```
#[mlir::op(
    "shape.any",
    format = "$inputs attr-dict `:` type($inputs) `->` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        IsCommutative
    ),
    effects(),
    types(
        "inputs" = Tp::Or(&[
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
pub struct AnyOp<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    pub inputs_ty: Vec<Type<'a>>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept any_accept_0 {
            input: r#"func.func @any_of_one(%a : tensor<?xindex>) -> tensor<?xindex> {
  %result = "shape.any"(%a) : (tensor<?xindex>) -> tensor<?xindex>
  return %result : tensor<?xindex>
}
"#,
            custom: r#"module {
  func.func @any_of_one(%arg0: tensor<?xindex>) -> tensor<?xindex> {
    %0 = shape.any %arg0 : tensor<?xindex> -> tensor<?xindex>
    return %0 : tensor<?xindex>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?xindex>) -> tensor<?xindex>, sym_name = "any_of_one"}> ({
  ^bb0(%arg0: tensor<?xindex>):
    %0 = "shape.any"(%arg0) : (tensor<?xindex>) -> tensor<?xindex>
    "func.return"(%0) : (tensor<?xindex>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept any_accept_1 {
            input: r#"func.func @f(%arg0 : !shape.shape, %arg1 : !shape.shape) -> !shape.shape {
  %1 = shape.any %arg0, %arg1 : !shape.shape, !shape.shape -> !shape.shape
  return %1 : !shape.shape
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !shape.shape, %arg1: !shape.shape) -> !shape.shape {
    %0 = shape.any %arg0, %arg1 : !shape.shape, !shape.shape -> !shape.shape
    return %0 : !shape.shape
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!shape.shape, !shape.shape) -> !shape.shape, sym_name = "f"}> ({
  ^bb0(%arg0: !shape.shape, %arg1: !shape.shape):
    %0 = "shape.any"(%arg0, %arg1) : (!shape.shape, !shape.shape) -> !shape.shape
    "func.return"(%0) : (!shape.shape) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept any_accept_2 {
            input: r#"func.func @f(%arg : !shape.shape) -> !shape.shape {
  %0 = shape.const_shape [2, 3, 4] : !shape.shape
  %1 = shape.any %0, %arg : !shape.shape, !shape.shape -> !shape.shape
  return %1 : !shape.shape
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !shape.shape) -> !shape.shape {
    %0 = shape.const_shape [2, 3, 4] : !shape.shape
    %1 = shape.any %0, %arg0 : !shape.shape, !shape.shape -> !shape.shape
    return %1 : !shape.shape
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!shape.shape) -> !shape.shape, sym_name = "f"}> ({
  ^bb0(%arg0: !shape.shape):
    %0 = "shape.const_shape"() <{shape = dense<[2, 3, 4]> : tensor<3xindex>}> : () -> !shape.shape
    %1 = "shape.any"(%0, %arg0) : (!shape.shape, !shape.shape) -> !shape.shape
    "func.return"(%1) : (!shape.shape) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept any_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?xindex>) -> tensor<?xindex>, sym_name = "any_of_one"}> ({
  ^bb0(%arg0: tensor<?xindex>):
    %0 = "shape.any"() : () -> tensor<?xindex>
    "func.return"(%0) : (tensor<?xindex>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @any_of_one(%arg0: tensor<?xindex>) -> tensor<?xindex> {
    %0 = shape.any  :  -> tensor<?xindex>
    return %0 : tensor<?xindex>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?xindex>) -> tensor<?xindex>, sym_name = "any_of_one"}> ({
  ^bb0(%arg0: tensor<?xindex>):
    %0 = "shape.any"() : () -> tensor<?xindex>
    "func.return"(%0) : (tensor<?xindex>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
