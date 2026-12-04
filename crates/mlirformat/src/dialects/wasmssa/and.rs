#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.and`: Compute the bitwise AND between two values
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.and %b %c : i32
/// ```
#[mlir::op(
    "wasmssa.and",
    format = "$lhs $rhs `:` type($lhs) attr-dict",
    results(result),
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
        "result" = Tp::Or(&[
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
        ])
    ),
    matches("all of {lhs, rhs, result} have same type" = Same(
        What::Type,
        &[
            "lhs",
            "rhs",
            "result"
        ]
    ))
)]
pub struct AndOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept and_accept_0 {
            input: r#"wasmssa.func exported @and_i32(%arg0: !wasmssa<local ref to i32>, %arg1: !wasmssa<local ref to i32>) -> i32 {
    %v0 = wasmssa.local_get %arg0 : ref to i32
    %v1 = wasmssa.local_get %arg1 : ref to i32
    %and = wasmssa.and %v0 %v1 : i32
    wasmssa.return %and : i32
}

wasmssa.func exported @and_i64(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>) -> i64 {
    %v0 = wasmssa.local_get %arg0 : ref to i64
    %v1 = wasmssa.local_get %arg1 : ref to i64
    %and = wasmssa.and %v0 %v1 : i64
    wasmssa.return %and : i64
}
"#,
            custom: r#"module {
  wasmssa.func exported @and_i32(%arg0: !wasmssa<local ref to i32>, %arg1: !wasmssa<local ref to i32>) -> i32 {
    %0 = wasmssa.local_get %arg0 : ref to i32
    %1 = wasmssa.local_get %arg1 : ref to i32
    %2 = wasmssa.and %0 %1 : i32
    wasmssa.return %2 : i32
  }
  wasmssa.func exported @and_i64(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>) -> i64 {
    %0 = wasmssa.local_get %arg0 : ref to i64
    %1 = wasmssa.local_get %arg1 : ref to i64
    %2 = wasmssa.and %0 %1 : i64
    wasmssa.return %2 : i64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{exported, functionType = (i32, i32) -> i32, sym_name = "and_i32"}> ({
  ^bb0(%arg2: !wasmssa<local ref to i32>, %arg3: !wasmssa<local ref to i32>):
    %3 = "wasmssa.local_get"(%arg2) : (!wasmssa<local ref to i32>) -> i32
    %4 = "wasmssa.local_get"(%arg3) : (!wasmssa<local ref to i32>) -> i32
    %5 = "wasmssa.and"(%3, %4) : (i32, i32) -> i32
    "wasmssa.return"(%5) : (i32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{exported, functionType = (i64, i64) -> i64, sym_name = "and_i64"}> ({
  ^bb0(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>):
    %0 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to i64>) -> i64
    %1 = "wasmssa.local_get"(%arg1) : (!wasmssa<local ref to i64>) -> i64
    %2 = "wasmssa.and"(%0, %1) : (i64, i64) -> i64
    "wasmssa.return"(%2) : (i64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
