#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.erase`: Mark an operation as `erased`
///
/// `pdl.erase` operations are used to specify that an operation should be
/// marked as erased. The semantics of this operation correspond with the
/// `eraseOp` method on a `PatternRewriter`.
///
/// Example:
///
/// ```mlir
/// pdl_interp.erase %root
/// ```
#[mlir::op(
    "pdl_interp.erase",
    format = "$inputOp attr-dict",
    types("inputOp" = Tp::Dialect("pdl.operation"))
)]
pub struct EraseOp<'a> {
    #[slot(input_op_ty, name = "inputOp")]
    pub input_op: ValueId,
    #[dtype(is = "!pdl.operation")]
    pub input_op_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept erase_doc {
            input: r#"func.func @f(%root: !pdl.operation) {
  pdl_interp.erase %root
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !pdl.operation) {
    pdl_interp.erase %arg0
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!pdl.operation) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !pdl.operation):
    "pdl_interp.erase"(%arg0) : (!pdl.operation) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
