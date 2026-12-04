#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Instruction-group-level parallelism optimization hint.
///
/// Example:
/// ```mlir
/// // IGLP optimization hint variant 0.
/// rocdl.iglp.opt 0
/// ```
#[mlir::op(
    "rocdl.iglp.opt",
    format = "$variant attr-dict",
    ods("variant" = C::Int {
        width: 32,
        sign: Sign::Signless,
        min: None,
        cases: None
    })
)]
pub struct IglpOpt<'a> {
    #[attr(int = "i32")]
    pub variant: Attribute<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept iglp_opt_written {
            input: r#"func.func @f() {
  "rocdl.iglp.opt"() <{variant = 0 : i32}> : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    rocdl.iglp.opt 0
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "rocdl.iglp.opt"() <{variant = 0 : i32}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
