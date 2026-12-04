#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.trunc_ui`: Truncate floating point value to unsigned integer.      Consume a floating point value and produces an unsigned integer holding the value truncated toward zero.     Traps if the value is NaN, is infinity, is negative, or is outside the range of the target integer type.
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.trunc_ui %b : f32 to i32
/// ```
#[mlir::op(
    "wasmssa.trunc_ui",
    format = "$input `:` type($input) `to` type($result) attr-dict",
    results(result),
    types(
        "input" = Tp::Or(&[
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64)
        ]),
        "result" = Tp::Or(&[
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Signless)
            )
        ])
    )
)]
pub struct TruncUIOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept trunc_ui_doc {
            input: r#"func.func @f(%b: f32) {
  %a = wasmssa.trunc_ui %b : f32 to i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: f32) {
    %0 = wasmssa.trunc_ui %arg0 : f32 to i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: f32):
    %0 = "wasmssa.trunc_ui"(%arg0) : (f32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
