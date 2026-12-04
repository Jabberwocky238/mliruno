#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.convert_u`: Convert integer, interpreted as binary encoded positive value, to floating-point value.      Consume an integer and produces a floating point value containing the rounded value of the original operand. Rounding is round to nearest, tie to even.
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.convert_u %b : i32 to f64
/// ```
#[mlir::op(
    "wasmssa.convert_u",
    format = "$input `:` type($input) `to` type($result) attr-dict",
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
            )
        ]),
        "result" = Tp::Or(&[
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64)
        ])
    )
)]
pub struct ConvertUOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept convert_u_accept_0 {
            input: r#"wasmssa.func @convert_i32_u_to_f32() -> f32 {
  %0 = wasmssa.const 10 : i32
  %1 = wasmssa.convert_u %0 : i32 to f32
  wasmssa.return %1 : f32
}

wasmssa.func @convert_i32_s_to_f32() -> f32 {
  %0 = wasmssa.const 42 : i32
  %1 = wasmssa.convert_s %0 : i32 to f32
  wasmssa.return %1 : f32
}

wasmssa.func @convert_i64_u_to_f32() -> f32 {
  %0 = wasmssa.const 17 : i64
  %1 = wasmssa.convert_u %0 : i64 to f32
  wasmssa.return %1 : f32
}

wasmssa.func @convert_i64s_to_f32() -> f32 {
  %0 = wasmssa.const 10 : i64
  %1 = wasmssa.convert_s %0 : i64 to f32
  wasmssa.return %1 : f32
}

wasmssa.func @convert_i32_u_to_f64() -> f64 {
  %0 = wasmssa.const 10 : i32
  %1 = wasmssa.convert_u %0 : i32 to f64
  wasmssa.return %1 : f64
}

wasmssa.func @convert_i32_s_to_f64() -> f64 {
  %0 = wasmssa.const 42 : i32
  %1 = wasmssa.convert_s %0 : i32 to f64
  wasmssa.return %1 : f64
}

wasmssa.func @convert_i64_u_to_f64() -> f64 {
  %0 = wasmssa.const 17 : i64
  %1 = wasmssa.convert_u %0 : i64 to f64
  wasmssa.return %1 : f64
}

wasmssa.func @convert_i64s_to_f64() -> f64 {
  %0 = wasmssa.const 10 : i64
  %1 = wasmssa.convert_s %0 : i64 to f64
  wasmssa.return %1 : f64
}
"#,
            custom: r#"module {
  wasmssa.func @convert_i32_u_to_f32() -> f32 {
    %0 = wasmssa.const 10 : i32
    %1 = wasmssa.convert_u %0 : i32 to f32
    wasmssa.return %1 : f32
  }
  wasmssa.func @convert_i32_s_to_f32() -> f32 {
    %0 = wasmssa.const 42 : i32
    %1 = wasmssa.convert_s %0 : i32 to f32
    wasmssa.return %1 : f32
  }
  wasmssa.func @convert_i64_u_to_f32() -> f32 {
    %0 = wasmssa.const 17 : i64
    %1 = wasmssa.convert_u %0 : i64 to f32
    wasmssa.return %1 : f32
  }
  wasmssa.func @convert_i64s_to_f32() -> f32 {
    %0 = wasmssa.const 10 : i64
    %1 = wasmssa.convert_s %0 : i64 to f32
    wasmssa.return %1 : f32
  }
  wasmssa.func @convert_i32_u_to_f64() -> f64 {
    %0 = wasmssa.const 10 : i32
    %1 = wasmssa.convert_u %0 : i32 to f64
    wasmssa.return %1 : f64
  }
  wasmssa.func @convert_i32_s_to_f64() -> f64 {
    %0 = wasmssa.const 42 : i32
    %1 = wasmssa.convert_s %0 : i32 to f64
    wasmssa.return %1 : f64
  }
  wasmssa.func @convert_i64_u_to_f64() -> f64 {
    %0 = wasmssa.const 17 : i64
    %1 = wasmssa.convert_u %0 : i64 to f64
    wasmssa.return %1 : f64
  }
  wasmssa.func @convert_i64s_to_f64() -> f64 {
    %0 = wasmssa.const 10 : i64
    %1 = wasmssa.convert_s %0 : i64 to f64
    wasmssa.return %1 : f64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = () -> f32, sym_name = "convert_i32_u_to_f32"}> ({
    %14 = "wasmssa.const"() <{value = 10 : i32}> : () -> i32
    %15 = "wasmssa.convert_u"(%14) : (i32) -> f32
    "wasmssa.return"(%15) : (f32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{functionType = () -> f32, sym_name = "convert_i32_s_to_f32"}> ({
    %12 = "wasmssa.const"() <{value = 42 : i32}> : () -> i32
    %13 = "wasmssa.convert_s"(%12) : (i32) -> f32
    "wasmssa.return"(%13) : (f32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{functionType = () -> f32, sym_name = "convert_i64_u_to_f32"}> ({
    %10 = "wasmssa.const"() <{value = 17 : i64}> : () -> i64
    %11 = "wasmssa.convert_u"(%10) : (i64) -> f32
    "wasmssa.return"(%11) : (f32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{functionType = () -> f32, sym_name = "convert_i64s_to_f32"}> ({
    %8 = "wasmssa.const"() <{value = 10 : i64}> : () -> i64
    %9 = "wasmssa.convert_s"(%8) : (i64) -> f32
    "wasmssa.return"(%9) : (f32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{functionType = () -> f64, sym_name = "convert_i32_u_to_f64"}> ({
    %6 = "wasmssa.const"() <{value = 10 : i32}> : () -> i32
    %7 = "wasmssa.convert_u"(%6) : (i32) -> f64
    "wasmssa.return"(%7) : (f64) -> ()
  }) : () -> ()
  "wasmssa.func"() <{functionType = () -> f64, sym_name = "convert_i32_s_to_f64"}> ({
    %4 = "wasmssa.const"() <{value = 42 : i32}> : () -> i32
    %5 = "wasmssa.convert_s"(%4) : (i32) -> f64
    "wasmssa.return"(%5) : (f64) -> ()
  }) : () -> ()
  "wasmssa.func"() <{functionType = () -> f64, sym_name = "convert_i64_u_to_f64"}> ({
    %2 = "wasmssa.const"() <{value = 17 : i64}> : () -> i64
    %3 = "wasmssa.convert_u"(%2) : (i64) -> f64
    "wasmssa.return"(%3) : (f64) -> ()
  }) : () -> ()
  "wasmssa.func"() <{functionType = () -> f64, sym_name = "convert_i64s_to_f64"}> ({
    %0 = "wasmssa.const"() <{value = 10 : i64}> : () -> i64
    %1 = "wasmssa.convert_s"(%0) : (i64) -> f64
    "wasmssa.return"(%1) : (f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
