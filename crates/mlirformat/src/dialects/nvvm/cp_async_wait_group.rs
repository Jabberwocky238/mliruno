#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "nvvm.cp.async.wait.group",
    format = "$n attr-dict",
    ods("n" = C::Int {
        width: 32,
        sign: Sign::Signless,
        min: None,
        cases: None
    })
)]
pub struct CpAsyncWaitGroupOp<'a> {
    #[attr(int = "i32")]
    pub n: Attribute<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cp_async_wait_group_written {
            input: r#"func.func @f() {
  "nvvm.cp.async.wait.group"() <{n = 0 : i32}> : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    nvvm.cp.async.wait.group 0
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "nvvm.cp.async.wait.group"() <{n = 0 : i32}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
