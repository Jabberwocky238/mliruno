#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.le`: Check if a float value is less or equal to another
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.le %b %c : i32
/// ```
#[mlir::op(
    "wasmssa.le",
    format = "$lhs $rhs `:` type($lhs) `->` type($result) attr-dict",
    results(result),
    kinds(results = [K::Integer]),
    types(
        "lhs" = Tp::Or(&[
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64)
        ]),
        "rhs" = Tp::Or(&[
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64)
        ]),
        "result" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        )
    ),
    matches("all of {lhs, rhs} have same type" = Same(
        What::Type,
        &[
            "lhs",
            "rhs"
        ]
    ))
)]
pub struct LeOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(lhs_ty)]
    pub rhs: ValueId,
    pub lhs_ty: Type<'a>,
    #[dtype(is = i32)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept le_written {
            input: r#"func.func @f(%a0: f32, %a1: f32) {
  %r = "wasmssa.le"(%a0, %a1) : (f32, f32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: f32, %arg1: f32) {
    %0 = wasmssa.le %arg0 %arg1 : f32 -> i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, f32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: f32, %arg1: f32):
    %0 = "wasmssa.le"(%arg0, %arg1) : (f32, f32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
