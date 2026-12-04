#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.ne`: Check if two values are different
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.ne %b %c : i32
/// ```
#[mlir::op(
    "wasmssa.ne",
    format = "$lhs $rhs `:` type($lhs) `->` type($result) attr-dict",
    results(result),
    kinds(results = [K::Integer]),
    types(
        "lhs" = Tp::Or(&[
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Signless)
            ),
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64)
        ]),
        "rhs" = Tp::Or(&[
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Signless)
            ),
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
pub struct NeOp<'a> {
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
        accept ne_written {
            input: r#"func.func @f(%a0: i32, %a1: i32) {
  %r = "wasmssa.ne"(%a0, %a1) : (i32, i32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32, %arg1: i32) {
    %0 = wasmssa.ne %arg0 %arg1 : i32 -> i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "wasmssa.ne"(%arg0, %arg1) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
