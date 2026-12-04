#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.copysign`: Copy sign from one floating point value to the other.
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.copysign %b %c : f32
/// ```
#[mlir::op(
    "wasmssa.copysign",
    format = "$lhs $rhs `:` type($lhs) attr-dict",
    results(result),
    types(
        "lhs" = Tp::Or(&[
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64)
        ]),
        "rhs" = Tp::Or(&[
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64)
        ]),
        "result" = Tp::Or(&[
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
pub struct CopySignOp<'a> {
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
        accept copysign_accept_0 {
            input: r#"wasmssa.func exported @copysign_f32(%arg0: !wasmssa<local ref to f32>, %arg1: !wasmssa<local ref to f32>) -> f32 {
    %v0 = wasmssa.local_get %arg0 : ref to f32
    %v1 = wasmssa.local_get %arg1 : ref to f32
    %op = wasmssa.copysign %v0 %v1: f32
    wasmssa.return %op : f32
}

wasmssa.func exported @copysign_f64(%arg0: !wasmssa<local ref to f64>, %arg1: !wasmssa<local ref to f64>) -> f64 {
    %v0 = wasmssa.local_get %arg0 : ref to f64
    %v1 = wasmssa.local_get %arg1 : ref to f64
    %op = wasmssa.copysign %v0 %v1: f64
    wasmssa.return %op : f64
}
"#,
            custom: r#"module {
  wasmssa.func exported @copysign_f32(%arg0: !wasmssa<local ref to f32>, %arg1: !wasmssa<local ref to f32>) -> f32 {
    %0 = wasmssa.local_get %arg0 : ref to f32
    %1 = wasmssa.local_get %arg1 : ref to f32
    %2 = wasmssa.copysign %0 %1 : f32
    wasmssa.return %2 : f32
  }
  wasmssa.func exported @copysign_f64(%arg0: !wasmssa<local ref to f64>, %arg1: !wasmssa<local ref to f64>) -> f64 {
    %0 = wasmssa.local_get %arg0 : ref to f64
    %1 = wasmssa.local_get %arg1 : ref to f64
    %2 = wasmssa.copysign %0 %1 : f64
    wasmssa.return %2 : f64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{exported, functionType = (f32, f32) -> f32, sym_name = "copysign_f32"}> ({
  ^bb0(%arg2: !wasmssa<local ref to f32>, %arg3: !wasmssa<local ref to f32>):
    %3 = "wasmssa.local_get"(%arg2) : (!wasmssa<local ref to f32>) -> f32
    %4 = "wasmssa.local_get"(%arg3) : (!wasmssa<local ref to f32>) -> f32
    %5 = "wasmssa.copysign"(%3, %4) : (f32, f32) -> f32
    "wasmssa.return"(%5) : (f32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{exported, functionType = (f64, f64) -> f64, sym_name = "copysign_f64"}> ({
  ^bb0(%arg0: !wasmssa<local ref to f64>, %arg1: !wasmssa<local ref to f64>):
    %0 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to f64>) -> f64
    %1 = "wasmssa.local_get"(%arg1) : (!wasmssa<local ref to f64>) -> f64
    %2 = "wasmssa.copysign"(%0, %1) : (f64, f64) -> f64
    "wasmssa.return"(%2) : (f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
