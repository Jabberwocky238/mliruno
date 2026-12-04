#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.div_ui`: Divide values interpreted as unsigned int
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.div_ui %b %c : i32
/// ```
#[mlir::op(
    "wasmssa.div_ui",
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
pub struct DivUIOp<'a> {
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
        accept div_ui_accept_0 {
            input: r#"wasmssa.func @div_i32_si(%arg0: !wasmssa<local ref to i32>, %arg1: !wasmssa<local ref to i32>) -> i32 {
%v0 = wasmssa.local_get %arg0 : ref to i32
%v1 = wasmssa.local_get %arg1 : ref to i32
%0 = wasmssa.div_si %v0 %v1 : i32
wasmssa.return %0 : i32
}

wasmssa.func @div_i64_si(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>) -> i64 {
%v0 = wasmssa.local_get %arg0 : ref to i64
%v1 = wasmssa.local_get %arg1 : ref to i64
%0 = wasmssa.div_si %v0 %v1 : i64
wasmssa.return %0 : i64
}

wasmssa.func @div_i32_ui(%arg0: !wasmssa<local ref to i32>, %arg1: !wasmssa<local ref to i32>) -> i32 {
%v0 = wasmssa.local_get %arg0 : ref to i32
%v1 = wasmssa.local_get %arg1 : ref to i32
%0 = wasmssa.div_ui %v0 %v1 : i32
wasmssa.return %0 : i32
}

wasmssa.func @div_i64_ui(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>) -> i64 {
%v0 = wasmssa.local_get %arg0 : ref to i64
%v1 = wasmssa.local_get %arg1 : ref to i64
%0 = wasmssa.div_ui %v0 %v1 : i64
wasmssa.return %0 : i64
}

wasmssa.func @div_f32(%arg0: !wasmssa<local ref to f32>, %arg1: !wasmssa<local ref to f32>) -> f32 {
%v0 = wasmssa.local_get %arg0 : ref to f32
%v1 = wasmssa.local_get %arg1 : ref to f32
%0 = wasmssa.div %v0 %v1 : f32
wasmssa.return %0 : f32
}

wasmssa.func @div_f64(%arg0: !wasmssa<local ref to f64>, %arg1: !wasmssa<local ref to f64>) -> f64 {
%v0 = wasmssa.local_get %arg0 : ref to f64
%v1 = wasmssa.local_get %arg1 : ref to f64
%0 = wasmssa.div %v0 %v1 : f64
wasmssa.return %0 : f64
}
"#,
            custom: r#"module {
  wasmssa.func @div_i32_si(%arg0: !wasmssa<local ref to i32>, %arg1: !wasmssa<local ref to i32>) -> i32 {
    %0 = wasmssa.local_get %arg0 : ref to i32
    %1 = wasmssa.local_get %arg1 : ref to i32
    %2 = wasmssa.div_si %0 %1 : i32
    wasmssa.return %2 : i32
  }
  wasmssa.func @div_i64_si(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>) -> i64 {
    %0 = wasmssa.local_get %arg0 : ref to i64
    %1 = wasmssa.local_get %arg1 : ref to i64
    %2 = wasmssa.div_si %0 %1 : i64
    wasmssa.return %2 : i64
  }
  wasmssa.func @div_i32_ui(%arg0: !wasmssa<local ref to i32>, %arg1: !wasmssa<local ref to i32>) -> i32 {
    %0 = wasmssa.local_get %arg0 : ref to i32
    %1 = wasmssa.local_get %arg1 : ref to i32
    %2 = wasmssa.div_ui %0 %1 : i32
    wasmssa.return %2 : i32
  }
  wasmssa.func @div_i64_ui(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>) -> i64 {
    %0 = wasmssa.local_get %arg0 : ref to i64
    %1 = wasmssa.local_get %arg1 : ref to i64
    %2 = wasmssa.div_ui %0 %1 : i64
    wasmssa.return %2 : i64
  }
  wasmssa.func @div_f32(%arg0: !wasmssa<local ref to f32>, %arg1: !wasmssa<local ref to f32>) -> f32 {
    %0 = wasmssa.local_get %arg0 : ref to f32
    %1 = wasmssa.local_get %arg1 : ref to f32
    %2 = wasmssa.div %0 %1 : f32
    wasmssa.return %2 : f32
  }
  wasmssa.func @div_f64(%arg0: !wasmssa<local ref to f64>, %arg1: !wasmssa<local ref to f64>) -> f64 {
    %0 = wasmssa.local_get %arg0 : ref to f64
    %1 = wasmssa.local_get %arg1 : ref to f64
    %2 = wasmssa.div %0 %1 : f64
    wasmssa.return %2 : f64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = (i32, i32) -> i32, sym_name = "div_i32_si"}> ({
  ^bb0(%arg10: !wasmssa<local ref to i32>, %arg11: !wasmssa<local ref to i32>):
    %15 = "wasmssa.local_get"(%arg10) : (!wasmssa<local ref to i32>) -> i32
    %16 = "wasmssa.local_get"(%arg11) : (!wasmssa<local ref to i32>) -> i32
    %17 = "wasmssa.div_si"(%15, %16) : (i32, i32) -> i32
    "wasmssa.return"(%17) : (i32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{functionType = (i64, i64) -> i64, sym_name = "div_i64_si"}> ({
  ^bb0(%arg8: !wasmssa<local ref to i64>, %arg9: !wasmssa<local ref to i64>):
    %12 = "wasmssa.local_get"(%arg8) : (!wasmssa<local ref to i64>) -> i64
    %13 = "wasmssa.local_get"(%arg9) : (!wasmssa<local ref to i64>) -> i64
    %14 = "wasmssa.div_si"(%12, %13) : (i64, i64) -> i64
    "wasmssa.return"(%14) : (i64) -> ()
  }) : () -> ()
  "wasmssa.func"() <{functionType = (i32, i32) -> i32, sym_name = "div_i32_ui"}> ({
  ^bb0(%arg6: !wasmssa<local ref to i32>, %arg7: !wasmssa<local ref to i32>):
    %9 = "wasmssa.local_get"(%arg6) : (!wasmssa<local ref to i32>) -> i32
    %10 = "wasmssa.local_get"(%arg7) : (!wasmssa<local ref to i32>) -> i32
    %11 = "wasmssa.div_ui"(%9, %10) : (i32, i32) -> i32
    "wasmssa.return"(%11) : (i32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{functionType = (i64, i64) -> i64, sym_name = "div_i64_ui"}> ({
  ^bb0(%arg4: !wasmssa<local ref to i64>, %arg5: !wasmssa<local ref to i64>):
    %6 = "wasmssa.local_get"(%arg4) : (!wasmssa<local ref to i64>) -> i64
    %7 = "wasmssa.local_get"(%arg5) : (!wasmssa<local ref to i64>) -> i64
    %8 = "wasmssa.div_ui"(%6, %7) : (i64, i64) -> i64
    "wasmssa.return"(%8) : (i64) -> ()
  }) : () -> ()
  "wasmssa.func"() <{functionType = (f32, f32) -> f32, sym_name = "div_f32"}> ({
  ^bb0(%arg2: !wasmssa<local ref to f32>, %arg3: !wasmssa<local ref to f32>):
    %3 = "wasmssa.local_get"(%arg2) : (!wasmssa<local ref to f32>) -> f32
    %4 = "wasmssa.local_get"(%arg3) : (!wasmssa<local ref to f32>) -> f32
    %5 = "wasmssa.div"(%3, %4) : (f32, f32) -> f32
    "wasmssa.return"(%5) : (f32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{functionType = (f64, f64) -> f64, sym_name = "div_f64"}> ({
  ^bb0(%arg0: !wasmssa<local ref to f64>, %arg1: !wasmssa<local ref to f64>):
    %0 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to f64>) -> f64
    %1 = "wasmssa.local_get"(%arg1) : (!wasmssa<local ref to f64>) -> f64
    %2 = "wasmssa.div"(%0, %1) : (f64, f64) -> f64
    "wasmssa.return"(%2) : (f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
