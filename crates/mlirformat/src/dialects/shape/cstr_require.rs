#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.cstr_require`: Represents a runtime assertion that an i1 is `true`
///
/// Represents a runtime assertion that an i1 is true. It returns a
/// !shape.witness to order this assertion.
///
/// For simplicity, prefer using other cstr_* ops if they are available for a
/// given constraint.
///
/// Example:
/// ```mlir
/// %bool = ...
/// %w0 = shape.cstr_require %bool, "msg" // Passing if `%bool` is true.
/// ```
///
/// Since this op can be used to express many different possible assertions
/// (depending on whatever computation calculated `pred`), the `msg`
/// should clarify the nature of the assertion for users.
#[mlir::op(
    "shape.cstr_require",
    format = "$pred `,` $msg attr-dict",
    results(result),
    ods("msg" = C::Str),
    kinds(operands = [K::Integer]),
    types(
        "pred" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        ),
        "result" = Tp::Dialect("shape.witness")
    )
)]
pub struct CstrRequireOp<'a> {
    #[slot(pred_ty)]
    pub pred: ValueId,
    pub msg: Attribute<'a>,
    #[dtype(is = i1)]
    pub pred_ty: Type<'a>,
    #[dtype(is = "!shape.witness")]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cstr_require_accept_0 {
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
    }
}
