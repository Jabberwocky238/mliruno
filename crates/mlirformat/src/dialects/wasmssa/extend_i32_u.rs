#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.extend_i32_u`: Zero extend i32 to i64.
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.extend_i32_s %b to i64
/// ```
#[mlir::op(
    "wasmssa.extend_i32_u",
    format = "$input `to` type($result) attr-dict",
    results(result),
    kinds(
        operands = [K::Integer],
        results = [K::Integer]
    ),
    types(
        "input" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "result" = Tp::Int(
            Some(64),
            Some(Sign::Signless)
        )
    )
)]
pub struct ExtendUI32Op<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[dtype(is = i32)]
    pub input_ty: Type<'a>,
    #[dtype(is = i64)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept extend_i32_u_hand {
            input: r#"wasmssa.func @f() -> i64 {
  %c = wasmssa.const 10 : i32
  %r = wasmssa.extend_i32_u %c to i64
  wasmssa.return %r : i64
}
"#,
            custom: r#"module {
  wasmssa.func @f() -> i64 {
    %0 = wasmssa.const 10 : i32
    %1 = wasmssa.extend_i32_u %0 to i64
    wasmssa.return %1 : i64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = () -> i64, sym_name = "f"}> ({
    %0 = "wasmssa.const"() <{value = 10 : i32}> : () -> i32
    %1 = "wasmssa.extend_i32_u"(%0) : (i32) -> i64
    "wasmssa.return"(%1) : (i64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
