#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.push`: push a given number of levels onto the assertion stack
#[mlir::op(
    "smt.push",
    format = "$count attr-dict",
    ods("count" = C::Int {
        width: 32,
        sign: Sign::Signless,
        min: Some(0),
        cases: None
    })
)]
pub struct PushOp<'a> {
    #[attr(int = "i32")]
    pub count: Attribute<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept push_written {
            input: r#"func.func @f() {
  "smt.push"() <{count = 0 : i32}> : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    smt.push 0
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "smt.push"() <{count = 0 : i32}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
