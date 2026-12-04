#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.cstr_eq`: Determines if all input shapes are equal
///
/// Given 1 or more input shapes, determine if all shapes are the exact same.
///
/// "cstr" operations represent runtime assertions.
///
/// Example:
/// ```mlir
/// %w0 = shape.cstr_eq [1,2], [1,2], [1,2] // Passing
/// %w1 = shape.cstr_eq [2,2], [1,2] // Failure
/// ```
#[mlir::op(
    "shape.cstr_eq",
    format = "$shapes attr-dict `:` type($shapes)",
    results(result),
    traits(IsCommutative),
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
        "result" = Tp::Dialect("shape.witness")
    )
)]
pub struct CstrEqOp<'a> {
    #[slot(shapes_ty)]
    pub shapes: Vec<ValueId>,
    pub shapes_ty: Vec<Type<'a>>,
    #[dtype(is = "!shape.witness")]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cstr_eq_accept_0 {
            input: r#"func.func @assuming_all_to_cstr_eq(%a : !shape.shape, %b : tensor<?xindex>,
    %c : tensor<3xindex>) -> !shape.witness {
  %0 = shape.cstr_eq %a, %b : !shape.shape, tensor<?xindex>
  %1 = shape.cstr_eq %b, %c : tensor<?xindex>, tensor<3xindex>
  %2 = shape.assuming_all %0, %1
  return %2 : !shape.witness
}
"#,
            custom: r#"module {
  func.func @assuming_all_to_cstr_eq(%arg0: !shape.shape, %arg1: tensor<?xindex>, %arg2: tensor<3xindex>) -> !shape.witness {
    %0 = shape.cstr_eq %arg0, %arg1 : !shape.shape, tensor<?xindex>
    %1 = shape.cstr_eq %arg1, %arg2 : tensor<?xindex>, tensor<3xindex>
    %2 = shape.assuming_all %0, %1
    return %2 : !shape.witness
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!shape.shape, tensor<?xindex>, tensor<3xindex>) -> !shape.witness, sym_name = "assuming_all_to_cstr_eq"}> ({
  ^bb0(%arg0: !shape.shape, %arg1: tensor<?xindex>, %arg2: tensor<3xindex>):
    %0 = "shape.cstr_eq"(%arg0, %arg1) : (!shape.shape, tensor<?xindex>) -> !shape.witness
    %1 = "shape.cstr_eq"(%arg1, %arg2) : (tensor<?xindex>, tensor<3xindex>) -> !shape.witness
    %2 = "shape.assuming_all"(%0, %1) : (!shape.witness, !shape.witness) -> !shape.witness
    "func.return"(%2) : (!shape.witness) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cstr_eq_accept_1 {
            input: r#"func.func @assuming_all_to_cstr_eq(%a : !shape.shape, %b : tensor<?xindex>,
    %c : tensor<3xindex>, %d : tensor<3xindex>) -> !shape.witness {
  %0 = shape.cstr_eq %a, %b : !shape.shape, tensor<?xindex>
  %1 = shape.cstr_eq %c, %d : tensor<3xindex>, tensor<3xindex>
  %2 = shape.assuming_all %0, %1
  return %2 : !shape.witness
}
"#,
            custom: r#"module {
  func.func @assuming_all_to_cstr_eq(%arg0: !shape.shape, %arg1: tensor<?xindex>, %arg2: tensor<3xindex>, %arg3: tensor<3xindex>) -> !shape.witness {
    %0 = shape.cstr_eq %arg0, %arg1 : !shape.shape, tensor<?xindex>
    %1 = shape.cstr_eq %arg2, %arg3 : tensor<3xindex>, tensor<3xindex>
    %2 = shape.assuming_all %0, %1
    return %2 : !shape.witness
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!shape.shape, tensor<?xindex>, tensor<3xindex>, tensor<3xindex>) -> !shape.witness, sym_name = "assuming_all_to_cstr_eq"}> ({
  ^bb0(%arg0: !shape.shape, %arg1: tensor<?xindex>, %arg2: tensor<3xindex>, %arg3: tensor<3xindex>):
    %0 = "shape.cstr_eq"(%arg0, %arg1) : (!shape.shape, tensor<?xindex>) -> !shape.witness
    %1 = "shape.cstr_eq"(%arg2, %arg3) : (tensor<3xindex>, tensor<3xindex>) -> !shape.witness
    %2 = "shape.assuming_all"(%0, %1) : (!shape.witness, !shape.witness) -> !shape.witness
    "func.return"(%2) : (!shape.witness) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cstr_eq_accept_2 {
            input: r#"func.func @cstr_broadcastable(%arg0: tensor<?xindex>, %arg1: tensor<?xindex>) -> !shape.witness {
  %witness = shape.cstr_broadcastable %arg0, %arg1 : tensor<?xindex>, tensor<?xindex>
  return %witness : !shape.witness
}

func.func @cstr_eq(%arg0: tensor<?xindex>, %arg1: tensor<?xindex>) -> !shape.witness {
  %witness = shape.cstr_eq %arg0, %arg1 : tensor<?xindex>, tensor<?xindex>
  return %witness : !shape.witness
}

func.func @cstr_require(%arg0: i1) -> !shape.witness {
  %witness = shape.cstr_require %arg0, "msg"
  return %witness : !shape.witness
}
"#,
            custom: r#"module {
  func.func @cstr_broadcastable(%arg0: tensor<?xindex>, %arg1: tensor<?xindex>) -> !shape.witness {
    %0 = shape.cstr_broadcastable %arg0, %arg1 : tensor<?xindex>, tensor<?xindex>
    return %0 : !shape.witness
  }
  func.func @cstr_eq(%arg0: tensor<?xindex>, %arg1: tensor<?xindex>) -> !shape.witness {
    %0 = shape.cstr_eq %arg0, %arg1 : tensor<?xindex>, tensor<?xindex>
    return %0 : !shape.witness
  }
  func.func @cstr_require(%arg0: i1) -> !shape.witness {
    %0 = shape.cstr_require %arg0, "msg"
    return %0 : !shape.witness
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?xindex>, tensor<?xindex>) -> !shape.witness, sym_name = "cstr_broadcastable"}> ({
  ^bb0(%arg3: tensor<?xindex>, %arg4: tensor<?xindex>):
    %2 = "shape.cstr_broadcastable"(%arg3, %arg4) : (tensor<?xindex>, tensor<?xindex>) -> !shape.witness
    "func.return"(%2) : (!shape.witness) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>, tensor<?xindex>) -> !shape.witness, sym_name = "cstr_eq"}> ({
  ^bb0(%arg1: tensor<?xindex>, %arg2: tensor<?xindex>):
    %1 = "shape.cstr_eq"(%arg1, %arg2) : (tensor<?xindex>, tensor<?xindex>) -> !shape.witness
    "func.return"(%1) : (!shape.witness) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1) -> !shape.witness, sym_name = "cstr_require"}> ({
  ^bb0(%arg0: i1):
    %0 = "shape.cstr_require"(%arg0) <{msg = "msg"}> : (i1) -> !shape.witness
    "func.return"(%0) : (!shape.witness) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cstr_eq_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!shape.shape, tensor<?xindex>, tensor<3xindex>) -> !shape.witness, sym_name = "assuming_all_to_cstr_eq"}> ({
  ^bb0(%arg0: !shape.shape, %arg1: tensor<?xindex>, %arg2: tensor<3xindex>):
    %0 = "shape.cstr_eq"() : () -> !shape.witness
    %1 = "shape.cstr_eq"(%arg1, %arg2) : (tensor<?xindex>, tensor<3xindex>) -> !shape.witness
    %2 = "shape.assuming_all"(%0, %1) : (!shape.witness, !shape.witness) -> !shape.witness
    "func.return"(%2) : (!shape.witness) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @assuming_all_to_cstr_eq(%arg0: !shape.shape, %arg1: tensor<?xindex>, %arg2: tensor<3xindex>) -> !shape.witness {
    %0 = shape.cstr_eq  : 
    %1 = shape.cstr_eq %arg1, %arg2 : tensor<?xindex>, tensor<3xindex>
    %2 = shape.assuming_all %0, %1
    return %2 : !shape.witness
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!shape.shape, tensor<?xindex>, tensor<3xindex>) -> !shape.witness, sym_name = "assuming_all_to_cstr_eq"}> ({
  ^bb0(%arg0: !shape.shape, %arg1: tensor<?xindex>, %arg2: tensor<3xindex>):
    %0 = "shape.cstr_eq"() : () -> !shape.witness
    %1 = "shape.cstr_eq"(%arg1, %arg2) : (tensor<?xindex>, tensor<3xindex>) -> !shape.witness
    %2 = "shape.assuming_all"(%0, %1) : (!shape.witness, !shape.witness) -> !shape.witness
    "func.return"(%2) : (!shape.witness) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
