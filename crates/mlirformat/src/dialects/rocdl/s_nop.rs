#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Insert a number of NOP cycles.
///
/// Example:
/// ```mlir
/// // Insert a no-op.
/// rocdl.s.nop 0
/// ```
#[mlir::op(
    "rocdl.s.nop",
    format = "attr-dict $count",
    ods("count" = C::Int {
        width: 16,
        sign: Sign::Signless,
        min: None,
        cases: None
    })
)]
pub struct SNopOp<'a> {
    #[attr(int = "i16")]
    pub count: Attribute<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept s_nop_written {
            input: r#"func.func @f() {
  "rocdl.s.nop"() <{count = 0 : i16}> : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    rocdl.s.nop 0
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "rocdl.s.nop"() <{count = 0 : i16}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
