#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.trunc`: Trunc of floating point value
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.trunc %b : f32
/// ```
#[mlir::op(
    "wasmssa.trunc",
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
pub struct TruncOp<'a> {
    #[slot(result)]
    pub src: ValueId,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept trunc_accept_0 {
            input: r#"module {
  wasmssa.func @func_4() -> f64 {
    %0 = wasmssa.const -1.210000e+01 : f64
    %1 = wasmssa.trunc %0 : f64
    wasmssa.return %1 : f64
  }
  wasmssa.func @func_5() -> f32 {
    %0 = wasmssa.const 1.618000e+00 : f32
    %1 = wasmssa.trunc %0 : f32
    wasmssa.return %1 : f32
  }
}
"#,
            custom: r#"module {
  wasmssa.func @func_4() -> f64 {
    %0 = wasmssa.const -1.210000e+01 : f64
    %1 = wasmssa.trunc %0 : f64
    wasmssa.return %1 : f64
  }
  wasmssa.func @func_5() -> f32 {
    %0 = wasmssa.const 1.618000e+00 : f32
    %1 = wasmssa.trunc %0 : f32
    wasmssa.return %1 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = () -> f64, sym_name = "func_4"}> ({
    %2 = "wasmssa.const"() <{value = -1.210000e+01 : f64}> : () -> f64
    %3 = "wasmssa.trunc"(%2) : (f64) -> f64
    "wasmssa.return"(%3) : (f64) -> ()
  }) : () -> ()
  "wasmssa.func"() <{functionType = () -> f32, sym_name = "func_5"}> ({
    %0 = "wasmssa.const"() <{value = 1.618000e+00 : f32}> : () -> f32
    %1 = "wasmssa.trunc"(%0) : (f32) -> f32
    "wasmssa.return"(%1) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
