#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.reinterpret`: Reinterpret the value represented by a bit vector by       bit-casting it to another type of same representation width.
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.reinterpret %b : f32 as i32
/// ```
#[mlir::op(
    "wasmssa.reinterpret",
    format = "$input `:` type($input) `as` type($result) attr-dict",
    results(result),
    types(
        "input" = Tp::Or(&[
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
    )
)]
pub struct ReinterpretOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept reinterpret_accept_0 {
            input: r#"module {
  wasmssa.func @i32.reinterpret_f32() -> i32 {
    %0 = wasmssa.const -1.000000e+00 : f32
    %1 = wasmssa.reinterpret %0 : f32 as i32
    wasmssa.return %1 : i32
  }

  wasmssa.func @i64.reinterpret_f64() -> i64 {
    %0 = wasmssa.const -1.000000e+00 : f64
    %1 = wasmssa.reinterpret %0 : f64 as i64
    wasmssa.return %1 : i64
  }

  wasmssa.func @f32.reinterpret_i32() -> f32 {
    %0 = wasmssa.const -1 : i32
    %1 = wasmssa.reinterpret %0 : i32 as f32
    wasmssa.return %1 : f32
  }

  wasmssa.func @f64.reinterpret_i64() -> f64 {
    %0 = wasmssa.const -1 : i64
    %1 = wasmssa.reinterpret %0 : i64 as f64
    wasmssa.return %1 : f64
  }
}
"#,
            custom: r#"module {
  wasmssa.func @i32.reinterpret_f32() -> i32 {
    %0 = wasmssa.const -1.000000e+00 : f32
    %1 = wasmssa.reinterpret %0 : f32 as i32
    wasmssa.return %1 : i32
  }
  wasmssa.func @i64.reinterpret_f64() -> i64 {
    %0 = wasmssa.const -1.000000e+00 : f64
    %1 = wasmssa.reinterpret %0 : f64 as i64
    wasmssa.return %1 : i64
  }
  wasmssa.func @f32.reinterpret_i32() -> f32 {
    %0 = wasmssa.const -1 : i32
    %1 = wasmssa.reinterpret %0 : i32 as f32
    wasmssa.return %1 : f32
  }
  wasmssa.func @f64.reinterpret_i64() -> f64 {
    %0 = wasmssa.const -1 : i64
    %1 = wasmssa.reinterpret %0 : i64 as f64
    wasmssa.return %1 : f64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = () -> i32, sym_name = "i32.reinterpret_f32"}> ({
    %6 = "wasmssa.const"() <{value = -1.000000e+00 : f32}> : () -> f32
    %7 = "wasmssa.reinterpret"(%6) : (f32) -> i32
    "wasmssa.return"(%7) : (i32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{functionType = () -> i64, sym_name = "i64.reinterpret_f64"}> ({
    %4 = "wasmssa.const"() <{value = -1.000000e+00 : f64}> : () -> f64
    %5 = "wasmssa.reinterpret"(%4) : (f64) -> i64
    "wasmssa.return"(%5) : (i64) -> ()
  }) : () -> ()
  "wasmssa.func"() <{functionType = () -> f32, sym_name = "f32.reinterpret_i32"}> ({
    %2 = "wasmssa.const"() <{value = -1 : i32}> : () -> i32
    %3 = "wasmssa.reinterpret"(%2) : (i32) -> f32
    "wasmssa.return"(%3) : (f32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{functionType = () -> f64, sym_name = "f64.reinterpret_i64"}> ({
    %0 = "wasmssa.const"() <{value = -1 : i64}> : () -> i64
    %1 = "wasmssa.reinterpret"(%0) : (i64) -> f64
    "wasmssa.return"(%1) : (f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
