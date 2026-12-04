#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.demote`: Convert a f64 value to f32
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.demote %b : f64 to f32
/// ```
#[mlir::op(
    "wasmssa.demote",
    format = "$input `:` type($input) `to` type($result) attr-dict",
    results(result),
    types(
        "input" = Tp::Float(FloatKind::F64),
        "result" = Tp::Float(FloatKind::F32)
    )
)]
pub struct DemoteOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept demote_accept_0 {
            input: r#"module {
  wasmssa.func @func_0() -> f32 {
    %0 = wasmssa.const 2.240000e+00 : f64
    %1 = wasmssa.demote %0 : f64 to f32
    wasmssa.return %1 : f32
  }
}
"#,
            custom: r#"module {
  wasmssa.func @func_0() -> f32 {
    %0 = wasmssa.const 2.240000e+00 : f64
    %1 = wasmssa.demote %0 : f64 to f32
    wasmssa.return %1 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = () -> f32, sym_name = "func_0"}> ({
    %0 = "wasmssa.const"() <{value = 2.240000e+00 : f64}> : () -> f64
    %1 = "wasmssa.demote"(%0) : (f64) -> f32
    "wasmssa.return"(%1) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
