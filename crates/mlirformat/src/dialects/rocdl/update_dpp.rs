#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "rocdl.update.dpp",
    format = "attr-dict $old `,` $src `with` $dppCtrl `,` $rowMask `,` $bankMask `,` $boundCtrl `:` type($src)",
    results(res),
    ods(
        "dppCtrl" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "rowMask" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "bankMask" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "boundCtrl" = C::Int {
            width: 1,
            sign: Sign::Signless,
            min: None,
            cases: None
        }
    ),
    matches("all of {res, src, old} have same type" = Same(
        What::Type,
        &[
            "res",
            "src",
            "old"
        ]
    ))
)]
pub struct DPPUpdateOp<'a> {
    #[slot(res)]
    pub old: ValueId,
    #[slot(res)]
    pub src: ValueId,
    #[attr(name = "dppCtrl", int = "i32")]
    pub dpp_ctrl: Attribute<'a>,
    #[attr(name = "rowMask", int = "i32")]
    pub row_mask: Attribute<'a>,
    #[attr(name = "bankMask", int = "i32")]
    pub bank_mask: Attribute<'a>,
    #[attr(name = "boundCtrl", int = "i1")]
    pub bound_ctrl: Attribute<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept update_dpp_written {
            input: r#"func.func @f(%a0: i32, %a1: i32) {
  %r = "rocdl.update.dpp"(%a0, %a1) <{dppCtrl = 0 : i32, rowMask = 0 : i32, bankMask = 0 : i32, boundCtrl = 0 : i1}> : (i32, i32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32, %arg1: i32) {
    %0 = rocdl.update.dpp %arg0, %arg1 with 0, 0, 0, false : i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "rocdl.update.dpp"(%arg0, %arg1) <{bankMask = 0 : i32, boundCtrl = false, dppCtrl = 0 : i32, rowMask = 0 : i32}> : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
