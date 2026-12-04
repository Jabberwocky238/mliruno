#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.sqrt`: Floating point square root
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.sqrt %b : f32
/// ```
#[mlir::op(
    "wasmssa.sqrt",
    format = "$src`:` type($src) attr-dict",
    results(result),
    types(
        "src" = Tp::Or(&[
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64)
        ]),
        "result" = Tp::Or(&[
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64)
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
pub struct SqrtOp<'a> {
    #[slot(result)]
    pub src: ValueId,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept sqrt_accept_0 {
            input: r#"wasmssa.func @sqrt_f32(%arg0: !wasmssa<local ref to f32>) -> f32 {
    %local = wasmssa.local_get %arg0 : ref to f32
    %op = wasmssa.sqrt %local : f32
    wasmssa.return %op : f32
}

wasmssa.func @sqrt_f64(%arg0: !wasmssa<local ref to f64>) -> f64 {
    %local = wasmssa.local_get %arg0 : ref to f64
    %op = wasmssa.sqrt %local : f64
    wasmssa.return %op : f64
}
"#,
            custom: r#"module {
  wasmssa.func @sqrt_f32(%arg0: !wasmssa<local ref to f32>) -> f32 {
    %0 = wasmssa.local_get %arg0 : ref to f32
    %1 = wasmssa.sqrt %0 : f32
    wasmssa.return %1 : f32
  }
  wasmssa.func @sqrt_f64(%arg0: !wasmssa<local ref to f64>) -> f64 {
    %0 = wasmssa.local_get %arg0 : ref to f64
    %1 = wasmssa.sqrt %0 : f64
    wasmssa.return %1 : f64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = (f32) -> f32, sym_name = "sqrt_f32"}> ({
  ^bb0(%arg1: !wasmssa<local ref to f32>):
    %2 = "wasmssa.local_get"(%arg1) : (!wasmssa<local ref to f32>) -> f32
    %3 = "wasmssa.sqrt"(%2) : (f32) -> f32
    "wasmssa.return"(%3) : (f32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{functionType = (f64) -> f64, sym_name = "sqrt_f64"}> ({
  ^bb0(%arg0: !wasmssa<local ref to f64>):
    %0 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to f64>) -> f64
    %1 = "wasmssa.sqrt"(%0) : (f64) -> f64
    "wasmssa.return"(%1) : (f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
