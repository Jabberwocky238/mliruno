#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.cstr_broadcastable`: Determines if 2+ shapes can be successfully broadcasted
///
/// Given input shapes or extent tensors, return a witness specifying if they
/// are broadcastable. This broadcastable follows the same logic as what
/// shape.broadcast documents.
///
/// "cstr" operations represent runtime assertions.
///
/// Example:
/// ```mlir
/// %w0 = shape.cstr_broadcastable [2,2], [3,1,2] // Passing
/// %w1 = shape.cstr_broadcastable [2,2], [3,2] // Failure
/// ```
#[mlir::op(
    "shape.cstr_broadcastable",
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
    ),
    verifier
)]
pub struct CstrBroadcastableOp<'a> {
    #[slot(shapes_ty)]
    pub shapes: Vec<ValueId>,
    pub shapes_ty: Vec<Type<'a>>,
    #[dtype(is = "!shape.witness")]
    pub result: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for CstrBroadcastableOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            if v.ssa().operands(op).len() < 2 {
                return Err("required at least 2 input shapes".into());
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cstr_broadcastable_accept_0 {
            input: r#"func.func @broadcast(%a : tensor<2xindex>, %b : tensor<3xindex>, %c : tensor<2xindex>) -> !shape.witness {
  %0 = shape.cstr_broadcastable %a, %b, %c : tensor<2xindex>, tensor<3xindex>, tensor<2xindex>
  return %0 : !shape.witness
}
"#,
            custom: r#"module {
  func.func @broadcast(%arg0: tensor<2xindex>, %arg1: tensor<3xindex>, %arg2: tensor<2xindex>) -> !shape.witness {
    %0 = shape.cstr_broadcastable %arg0, %arg1, %arg2 : tensor<2xindex>, tensor<3xindex>, tensor<2xindex>
    return %0 : !shape.witness
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<2xindex>, tensor<3xindex>, tensor<2xindex>) -> !shape.witness, sym_name = "broadcast"}> ({
  ^bb0(%arg0: tensor<2xindex>, %arg1: tensor<3xindex>, %arg2: tensor<2xindex>):
    %0 = "shape.cstr_broadcastable"(%arg0, %arg1, %arg2) : (tensor<2xindex>, tensor<3xindex>, tensor<2xindex>) -> !shape.witness
    "func.return"(%0) : (!shape.witness) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cstr_broadcastable_accept_1 {
            input: r#"func.func @assuming_all_duplicate_operands(%arg0 : tensor<?xindex>,
    %arg1 : tensor<?xindex>) -> !shape.witness {
  %0 = shape.cstr_broadcastable %arg0, %arg1 : tensor<?xindex>, tensor<?xindex>
  %1 = shape.assuming_all %0, %0, %0
  return %1 : !shape.witness
}
"#,
            custom: r#"module {
  func.func @assuming_all_duplicate_operands(%arg0: tensor<?xindex>, %arg1: tensor<?xindex>) -> !shape.witness {
    %0 = shape.cstr_broadcastable %arg0, %arg1 : tensor<?xindex>, tensor<?xindex>
    %1 = shape.assuming_all %0, %0, %0
    return %1 : !shape.witness
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?xindex>, tensor<?xindex>) -> !shape.witness, sym_name = "assuming_all_duplicate_operands"}> ({
  ^bb0(%arg0: tensor<?xindex>, %arg1: tensor<?xindex>):
    %0 = "shape.cstr_broadcastable"(%arg0, %arg1) : (tensor<?xindex>, tensor<?xindex>) -> !shape.witness
    %1 = "shape.assuming_all"(%0, %0, %0) : (!shape.witness, !shape.witness, !shape.witness) -> !shape.witness
    "func.return"(%1) : (!shape.witness) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cstr_broadcastable_accept_2 {
            input: r#"func.func @cstr_broadcastable_on_duplicate_shapes(%a : !shape.shape,
    %b : !shape.shape) -> !shape.witness {
  %0 = shape.cstr_broadcastable %a, %b, %a, %a, %a, %b : !shape.shape,
      !shape.shape, !shape.shape, !shape.shape, !shape.shape, !shape.shape
  return %0 : !shape.witness
}
"#,
            custom: r#"module {
  func.func @cstr_broadcastable_on_duplicate_shapes(%arg0: !shape.shape, %arg1: !shape.shape) -> !shape.witness {
    %0 = shape.cstr_broadcastable %arg0, %arg1, %arg0, %arg0, %arg0, %arg1 : !shape.shape, !shape.shape, !shape.shape, !shape.shape, !shape.shape, !shape.shape
    return %0 : !shape.witness
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!shape.shape, !shape.shape) -> !shape.witness, sym_name = "cstr_broadcastable_on_duplicate_shapes"}> ({
  ^bb0(%arg0: !shape.shape, %arg1: !shape.shape):
    %0 = "shape.cstr_broadcastable"(%arg0, %arg1, %arg0, %arg0, %arg0, %arg1) : (!shape.shape, !shape.shape, !shape.shape, !shape.shape, !shape.shape, !shape.shape) -> !shape.witness
    "func.return"(%0) : (!shape.witness) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify cstr_broadcastable_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<2xindex>, tensor<3xindex>, tensor<2xindex>) -> !shape.witness, sym_name = "broadcast"}> ({
  ^bb0(%arg0: tensor<2xindex>, %arg1: tensor<3xindex>, %arg2: tensor<2xindex>):
    %0 = "shape.cstr_broadcastable"() : () -> !shape.witness
    "func.return"(%0) : (!shape.witness) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'shape.cstr_broadcastable' op required at least 2 input shapes"#,
        }
    }
}
