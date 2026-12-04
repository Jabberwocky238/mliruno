#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.wrap`: Cast an i64 to i32 by using a wrapping mechanism: y = x mod 2^32
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.wrap %b : i64 to i32
/// ```
#[mlir::op(
    "wasmssa.wrap",
    format = "$input `:` type($input) `to` type($result) attr-dict",
    results(result),
    types(
        "input" = Tp::Int(
            Some(64),
            Some(Sign::Signless)
        ),
        "result" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        )
    )
)]
pub struct WrapOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept wrap_accept_0 {
            input: r#"module {
  wasmssa.func @i64_wrap(%arg0: !wasmssa<local ref to i64>) -> i32 {
    %0 = wasmssa.local_get %arg0 :  ref to i64
    %1 = wasmssa.wrap %0 : i64 to i32
    wasmssa.return %1 : i32
  }
}
"#,
            custom: r#"module {
  wasmssa.func @i64_wrap(%arg0: !wasmssa<local ref to i64>) -> i32 {
    %0 = wasmssa.local_get %arg0 : ref to i64
    %1 = wasmssa.wrap %0 : i64 to i32
    wasmssa.return %1 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = (i64) -> i32, sym_name = "i64_wrap"}> ({
  ^bb0(%arg0: !wasmssa<local ref to i64>):
    %0 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to i64>) -> i64
    %1 = "wasmssa.wrap"(%0) : (i64) -> i32
    "wasmssa.return"(%1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
