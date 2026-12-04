#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Sleep for a number of clock cycles.
///
/// Example:
/// ```mlir
/// // Sleep for a minimum duration.
/// rocdl.s.sleep 0
/// ```
#[mlir::op(
    "rocdl.s.sleep",
    format = "attr-dict $count",
    ods("count" = C::Int {
        width: 32,
        sign: Sign::Signless,
        min: None,
        cases: None
    })
)]
pub struct SSleepOp<'a> {
    #[attr(int = "i32")]
    pub count: Attribute<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept s_sleep_written {
            input: r#"func.func @f() {
  "rocdl.s.sleep"() <{count = 0 : i32}> : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    rocdl.s.sleep 0
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "rocdl.s.sleep"() <{count = 0 : i32}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
