#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.intr.ubsantrap",
    format = "prop-dict attr-dict",
    ods("failureKind" = C::Int {
        width: 8,
        sign: Sign::Signless,
        min: None,
        cases: None
    })
)]
pub struct UBSanTrap<'a> {
    #[attr(name = "failureKind", int = "i8")]
    pub failure_kind: Attribute<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_ubsantrap_written {
            input: r#"func.func @f() {
  "llvm.intr.ubsantrap"() <{failureKind = 0 : i8}> : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    llvm.intr.ubsantrap <{failureKind = 0 : i8}>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "llvm.intr.ubsantrap"() <{failureKind = 0 : i8}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
