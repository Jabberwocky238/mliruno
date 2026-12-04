#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.rem_ui`: Calculate the remainder of dividing two integer values as an unsigned integer
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.rem_ui %b %c : i32
/// ```
#[mlir::op(
    "wasmssa.rem_ui",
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
            )
        ]),
        "rhs" = Tp::Or(&[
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
    matches("all of {lhs, rhs, result} have same type" = Same(
        What::Type,
        &[
            "lhs",
            "rhs",
            "result"
        ]
    ))
)]
pub struct RemUIOp<'a> {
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
        accept rem_ui_accept_0 {
            input: r#"wasmssa.func exported @rem_ui_32(%arg0: !wasmssa<local ref to i32>, %arg1: !wasmssa<local ref to i32>) -> i32 {
    %v0 = wasmssa.local_get %arg0: ref to i32
    %v1 = wasmssa.local_get %arg1: ref to i32
    %rem = wasmssa.rem_ui %v0 %v1 : i32
    wasmssa.return %rem : i32
}

wasmssa.func exported @rem_si_32(%arg0: !wasmssa<local ref to i32>, %arg1: !wasmssa<local ref to i32>) -> i32 {
    %v0 = wasmssa.local_get %arg0: ref to i32
    %v1 = wasmssa.local_get %arg1: ref to i32
    %rem = wasmssa.rem_si %v0 %v1 : i32
    wasmssa.return %rem : i32
}

wasmssa.func exported @rem_ui_64(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>) -> i64 {
    %v0 = wasmssa.local_get %arg0: ref to i64
    %v1 = wasmssa.local_get %arg1: ref to i64
    %rem = wasmssa.rem_ui %v0 %v1 : i64
    wasmssa.return %rem : i64
}

wasmssa.func exported @rem_si_64(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>) -> i64 {
    %v0 = wasmssa.local_get %arg0: ref to i64
    %v1 = wasmssa.local_get %arg1: ref to i64
    %rem = wasmssa.rem_si %v0 %v1 : i64
    wasmssa.return %rem : i64
}
"#,
            custom: r#"module {
  wasmssa.func exported @rem_ui_32(%arg0: !wasmssa<local ref to i32>, %arg1: !wasmssa<local ref to i32>) -> i32 {
    %0 = wasmssa.local_get %arg0 : ref to i32
    %1 = wasmssa.local_get %arg1 : ref to i32
    %2 = wasmssa.rem_ui %0 %1 : i32
    wasmssa.return %2 : i32
  }
  wasmssa.func exported @rem_si_32(%arg0: !wasmssa<local ref to i32>, %arg1: !wasmssa<local ref to i32>) -> i32 {
    %0 = wasmssa.local_get %arg0 : ref to i32
    %1 = wasmssa.local_get %arg1 : ref to i32
    %2 = wasmssa.rem_si %0 %1 : i32
    wasmssa.return %2 : i32
  }
  wasmssa.func exported @rem_ui_64(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>) -> i64 {
    %0 = wasmssa.local_get %arg0 : ref to i64
    %1 = wasmssa.local_get %arg1 : ref to i64
    %2 = wasmssa.rem_ui %0 %1 : i64
    wasmssa.return %2 : i64
  }
  wasmssa.func exported @rem_si_64(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>) -> i64 {
    %0 = wasmssa.local_get %arg0 : ref to i64
    %1 = wasmssa.local_get %arg1 : ref to i64
    %2 = wasmssa.rem_si %0 %1 : i64
    wasmssa.return %2 : i64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{exported, functionType = (i32, i32) -> i32, sym_name = "rem_ui_32"}> ({
  ^bb0(%arg6: !wasmssa<local ref to i32>, %arg7: !wasmssa<local ref to i32>):
    %9 = "wasmssa.local_get"(%arg6) : (!wasmssa<local ref to i32>) -> i32
    %10 = "wasmssa.local_get"(%arg7) : (!wasmssa<local ref to i32>) -> i32
    %11 = "wasmssa.rem_ui"(%9, %10) : (i32, i32) -> i32
    "wasmssa.return"(%11) : (i32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{exported, functionType = (i32, i32) -> i32, sym_name = "rem_si_32"}> ({
  ^bb0(%arg4: !wasmssa<local ref to i32>, %arg5: !wasmssa<local ref to i32>):
    %6 = "wasmssa.local_get"(%arg4) : (!wasmssa<local ref to i32>) -> i32
    %7 = "wasmssa.local_get"(%arg5) : (!wasmssa<local ref to i32>) -> i32
    %8 = "wasmssa.rem_si"(%6, %7) : (i32, i32) -> i32
    "wasmssa.return"(%8) : (i32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{exported, functionType = (i64, i64) -> i64, sym_name = "rem_ui_64"}> ({
  ^bb0(%arg2: !wasmssa<local ref to i64>, %arg3: !wasmssa<local ref to i64>):
    %3 = "wasmssa.local_get"(%arg2) : (!wasmssa<local ref to i64>) -> i64
    %4 = "wasmssa.local_get"(%arg3) : (!wasmssa<local ref to i64>) -> i64
    %5 = "wasmssa.rem_ui"(%3, %4) : (i64, i64) -> i64
    "wasmssa.return"(%5) : (i64) -> ()
  }) : () -> ()
  "wasmssa.func"() <{exported, functionType = (i64, i64) -> i64, sym_name = "rem_si_64"}> ({
  ^bb0(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>):
    %0 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to i64>) -> i64
    %1 = "wasmssa.local_get"(%arg1) : (!wasmssa<local ref to i64>) -> i64
    %2 = "wasmssa.rem_si"(%0, %1) : (i64, i64) -> i64
    "wasmssa.return"(%2) : (i64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
