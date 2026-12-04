#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.shr_s`: Arithmetic right shift.      Consume an integer and an integer shift amount. The first     integer shall be shifted right by N bits, where N is the value of the     second integer.      Vacated bits on the left shall be filled with the sign bit.
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.shr_s %b by %c bits : i64
/// ```
#[mlir::op(
    "wasmssa.shr_s",
    format = "$val `by` $bits `bits` `:` type($val) attr-dict",
    results(result),
    types(
        "val" = Tp::Or(&[
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Signless)
            )
        ]),
        "bits" = Tp::Or(&[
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
    matches("all of {val, bits, result} have same type" = Same(
        What::Type,
        &[
            "val",
            "bits",
            "result"
        ]
    ))
)]
pub struct ShRSOp<'a> {
    #[slot(result)]
    pub val: ValueId,
    #[slot(result)]
    pub bits: ValueId,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept shr_s_accept_0 {
            input: r#"wasmssa.func exported @shr_s_i32(%arg0: !wasmssa<local ref to i32>, %arg1: !wasmssa<local ref to i32>) -> i32 {
    %v0 = wasmssa.local_get %arg0 : ref to i32
    %v1 = wasmssa.local_get %arg1 : ref to i32
    %op = wasmssa.shr_s %v0 by %v1 bits : i32
    wasmssa.return %op : i32
}

wasmssa.func exported @shr_s_i64(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>) -> i64 {
    %v0 = wasmssa.local_get %arg0 : ref to i64
    %v1 = wasmssa.local_get %arg1 : ref to i64
    %op = wasmssa.shr_s %v0 by %v1 bits : i64
    wasmssa.return %op : i64
}
"#,
            custom: r#"module {
  wasmssa.func exported @shr_s_i32(%arg0: !wasmssa<local ref to i32>, %arg1: !wasmssa<local ref to i32>) -> i32 {
    %0 = wasmssa.local_get %arg0 : ref to i32
    %1 = wasmssa.local_get %arg1 : ref to i32
    %2 = wasmssa.shr_s %0 by %1 bits : i32
    wasmssa.return %2 : i32
  }
  wasmssa.func exported @shr_s_i64(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>) -> i64 {
    %0 = wasmssa.local_get %arg0 : ref to i64
    %1 = wasmssa.local_get %arg1 : ref to i64
    %2 = wasmssa.shr_s %0 by %1 bits : i64
    wasmssa.return %2 : i64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{exported, functionType = (i32, i32) -> i32, sym_name = "shr_s_i32"}> ({
  ^bb0(%arg2: !wasmssa<local ref to i32>, %arg3: !wasmssa<local ref to i32>):
    %3 = "wasmssa.local_get"(%arg2) : (!wasmssa<local ref to i32>) -> i32
    %4 = "wasmssa.local_get"(%arg3) : (!wasmssa<local ref to i32>) -> i32
    %5 = "wasmssa.shr_s"(%3, %4) : (i32, i32) -> i32
    "wasmssa.return"(%5) : (i32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{exported, functionType = (i64, i64) -> i64, sym_name = "shr_s_i64"}> ({
  ^bb0(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>):
    %0 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to i64>) -> i64
    %1 = "wasmssa.local_get"(%arg1) : (!wasmssa<local ref to i64>) -> i64
    %2 = "wasmssa.shr_s"(%0, %1) : (i64, i64) -> i64
    "wasmssa.return"(%2) : (i64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
