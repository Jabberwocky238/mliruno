#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "nvvm.setmaxregister",
    format = "$action $regCount attr-dict",
    ods(
        "regCount" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "action" = C::DialectCases(
            "nvvm.action",
            Pick::OneOf(&[
                "decrease",
                "increase"
            ])
        )
    )
)]
pub struct SetMaxRegisterOp<'a> {
    #[attr(name = "regCount", int = "i32")]
    pub reg_count: Attribute<'a>,
    #[attr(dialect = "nvvm<action")]
    pub action: Attribute<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept setmaxregister_accept_0 {
            input: r#"func.func @set_max_register() {
  nvvm.setmaxregister increase 232

  nvvm.setmaxregister decrease 40
  func.return
}
"#,
            custom: r#"module {
  func.func @set_max_register() {
    nvvm.setmaxregister increase 232
    nvvm.setmaxregister decrease 40
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "set_max_register"}> ({
    "nvvm.setmaxregister"() <{action = #nvvm<action increase>, regCount = 232 : i32}> : () -> ()
    "nvvm.setmaxregister"() <{action = #nvvm<action decrease>, regCount = 40 : i32}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
