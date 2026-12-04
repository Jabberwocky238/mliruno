#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.ge`: Check if a float value is greater or equal to another
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.ge %b %c : i32
/// ```
#[mlir::op(
    "wasmssa.ge",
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
pub struct GeOp<'a> {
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
        accept ge_written {
            input: r#"func.func @f(%a0: f32, %a1: f32) {
  %r = "wasmssa.ge"(%a0, %a1) : (f32, f32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: f32, %arg1: f32) {
    %0 = wasmssa.ge %arg0 %arg1 : f32 -> i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, f32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: f32, %arg1: f32):
    %0 = "wasmssa.ge"(%arg0, %arg1) : (f32, f32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
