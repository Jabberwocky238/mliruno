#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.popcnt`: Population count of an integer.
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.popcnt %b : i32
/// ```
#[mlir::op(
    "wasmssa.popcnt",
    format = "$src`:` type($src) attr-dict",
    results(result),
    types(
        "src" = Tp::Or(&[
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Signless)
            )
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
    ),
    matches("all of {src, result} have same type" = Same(
        What::Type,
        &[
            "src",
            "result"
        ]
    ))
)]
pub struct PopCntOp<'a> {
    #[slot(result)]
    pub src: ValueId,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept popcnt_accept_0 {
            input: r#"wasmssa.func exported @popcnt_i32(%arg0: !wasmssa<local ref to i32>) -> i32 {
    %v = wasmssa.local_get %arg0 : ref to i32
    %op = wasmssa.popcnt %v : i32
    wasmssa.return %op : i32
}

wasmssa.func exported @popcnt_i64(%arg0: !wasmssa<local ref to i64>) -> i64 {
    %v = wasmssa.local_get %arg0 : ref to i64
    %op = wasmssa.popcnt %v : i64
    wasmssa.return %op : i64
}
"#,
            custom: r#"module {
  wasmssa.func exported @popcnt_i32(%arg0: !wasmssa<local ref to i32>) -> i32 {
    %0 = wasmssa.local_get %arg0 : ref to i32
    %1 = wasmssa.popcnt %0 : i32
    wasmssa.return %1 : i32
  }
  wasmssa.func exported @popcnt_i64(%arg0: !wasmssa<local ref to i64>) -> i64 {
    %0 = wasmssa.local_get %arg0 : ref to i64
    %1 = wasmssa.popcnt %0 : i64
    wasmssa.return %1 : i64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{exported, functionType = (i32) -> i32, sym_name = "popcnt_i32"}> ({
  ^bb0(%arg1: !wasmssa<local ref to i32>):
    %2 = "wasmssa.local_get"(%arg1) : (!wasmssa<local ref to i32>) -> i32
    %3 = "wasmssa.popcnt"(%2) : (i32) -> i32
    "wasmssa.return"(%3) : (i32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{exported, functionType = (i64) -> i64, sym_name = "popcnt_i64"}> ({
  ^bb0(%arg0: !wasmssa<local ref to i64>):
    %0 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to i64>) -> i64
    %1 = "wasmssa.popcnt"(%0) : (i64) -> i64
    "wasmssa.return"(%1) : (i64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
