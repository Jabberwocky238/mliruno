#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.assuming_all`: Return a logical AND of all witnesses
///
/// Used to simplify constraints as any single failing precondition is enough
/// to prevent execution.
///
/// "assuming" operations represent an execution order restriction to the
/// compiler, information for dependent code to rely on (by assuming), and
/// nothing else. They should not exist after a program is fully lowered and
/// ready to execute.
///
/// Example:
/// ```mlir
/// %w0 = shape.cstr_broadcastable [2,2], [3,1,2] // Passing
/// %w1 = shape.cstr_broadcastable [2,2], [3,2] // Failure
/// %w2 = shape.cstr_eq [1,2], [1,2], [1,2] // Passing
/// %wf = shape.assuming_all %w0, %w1 // Failure
/// %wt = shape.assuming_all %w0, %w2 // Passing
/// ```
#[mlir::op(
    "shape.assuming_all",
    format = "$inputs attr-dict",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        IsCommutative
    ),
    effects(),
    types(
        "inputs" = Tp::Dialect("shape.witness"),
        "result" = Tp::Dialect("shape.witness")
    ),
    verifier
)]
pub struct AssumingAllOp<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[dtype(is = "!shape.witness")]
    pub inputs_ty: Type<'a>,
    #[dtype(is = "!shape.witness")]
    pub result: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for AssumingAllOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            if v.ssa().operands(op).is_empty() {
                return Err("no operands specified".into());
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept assuming_all_accept_0 {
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
        accept assuming_all_accept_1 {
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
        accept assuming_all_accept_2 {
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
        reject_verify assuming_all_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?xindex>, tensor<?xindex>) -> !shape.witness, sym_name = "assuming_all_duplicate_operands"}> ({
  ^bb0(%arg0: tensor<?xindex>, %arg1: tensor<?xindex>):
    %0 = "shape.cstr_broadcastable"(%arg0, %arg1) : (tensor<?xindex>, tensor<?xindex>) -> !shape.witness
    %1 = "shape.assuming_all"() : () -> !shape.witness
    "func.return"(%1) : (!shape.witness) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'shape.assuming_all' op no operands specified"#,
        }
    }
}
