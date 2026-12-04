#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.debug_print`: Prints the input shape or size
///
/// Prints the input dim or shape and passes through input.
///
/// Note: This is intended for testing and debugging only.
///
/// Generic form only (no assembly format).
#[mlir::op(
    "shape.debug_print",
    results(output),
    types(
        "input" = Tp::Or(&[
            Tp::Dialect("shape.size"),
            Tp::Dialect("shape.shape")
        ]),
        "output" = Tp::Or(&[
            Tp::Dialect("shape.size"),
            Tp::Dialect("shape.shape")
        ])
    )
)]
pub struct DebugPrintOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'a>,
    pub output: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept debug_print_hand {
            input: r#"func.func @f(%s: !shape.shape) -> !shape.shape {
  %r = "shape.debug_print"(%s) : (!shape.shape) -> !shape.shape
  return %r : !shape.shape
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !shape.shape) -> !shape.shape {
    %0 = "shape.debug_print"(%arg0) : (!shape.shape) -> !shape.shape
    return %0 : !shape.shape
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!shape.shape) -> !shape.shape, sym_name = "f"}> ({
  ^bb0(%arg0: !shape.shape):
    %0 = "shape.debug_print"(%arg0) : (!shape.shape) -> !shape.shape
    "func.return"(%0) : (!shape.shape) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
