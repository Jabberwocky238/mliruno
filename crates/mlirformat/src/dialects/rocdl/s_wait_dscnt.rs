#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.s.wait.dscnt`: Wait until DSCNT is less than or equal to `count`
///
/// Wait for the counter specified to be less-than or equal-to the `count`
/// before continuing.
///
/// Available on gfx12+.
///
/// Example:
/// ```mlir
/// // Wait for data-sharing counter to drain.
/// rocdl.s.wait.dscnt 0
/// ```
#[mlir::op(
    "rocdl.s.wait.dscnt",
    format = "$count attr-dict",
    ods("count" = C::Int {
        width: 16,
        sign: Sign::Signless,
        min: None,
        cases: None
    })
)]
pub struct WaitDscntOp<'a> {
    #[attr(int = "i16")]
    pub count: Attribute<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept s_wait_dscnt_written {
            input: r#"func.func @f() {
  "rocdl.s.wait.dscnt"() <{count = 0 : i16}> : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    rocdl.s.wait.dscnt 0
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "rocdl.s.wait.dscnt"() <{count = 0 : i16}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
