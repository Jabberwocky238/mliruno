#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.const`: Operator that represents a constant value
///
/// Defines a constant value.
///
/// Example:
///
/// ```mlir
/// // Example of integer constant
/// %a = wasmssa.const 1 : i32
///
/// // Example of floating point constant
/// %b = wasmssa.const 9.000000e+00 : f64
/// ```
#[mlir::op(
    "wasmssa.const",
    format = "$value attr-dict",
    results(result),
    traits(ConstantExprOpTrait),
    types("result" = Tp::Or(&[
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
    ])),
    matches("all of {value, result} have same type" = Same(
        What::Type,
        &[
            "value",
            "result"
        ]
    ))
)]
pub struct ConstOp<'a> {
    pub value: Attribute<'a>,
    #[dtype(of = value)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept const_accept_0 {
            input: r#"wasmssa.func @promote_f32_to_f64() -> f64 {
  %0 = wasmssa.const 3.14 : f32
  %1 = wasmssa.promote %0 : f32 to f64
  wasmssa.return %1 : f64
}
"#,
            custom: r#"module {
  wasmssa.func @promote_f32_to_f64() -> f64 {
    %0 = wasmssa.const 3.140000e+00 : f32
    %1 = wasmssa.promote %0 : f32 to f64
    wasmssa.return %1 : f64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = () -> f64, sym_name = "promote_f32_to_f64"}> ({
    %0 = "wasmssa.const"() <{value = 3.140000e+00 : f32}> : () -> f32
    %1 = "wasmssa.promote"(%0) : (f32) -> f64
    "wasmssa.return"(%1) : (f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept const_accept_1 {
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
        accept const_accept_2 {
            input: r#"wasmssa.func exported @get_some_const() -> (i32, i64, f32, f64) {
%0 = wasmssa.const 17: i32
%1 = wasmssa.const -163 : i64
%2 = wasmssa.const 3.14 : f32
%3 = wasmssa.const -157.5 : f64
wasmssa.return %0, %1, %2, %3 : i32, i64, f32, f64
}
"#,
            custom: r#"module {
  wasmssa.func exported @get_some_const() -> (i32, i64, f32, f64) {
    %0 = wasmssa.const 17 : i32
    %1 = wasmssa.const -163 : i64
    %2 = wasmssa.const 3.140000e+00 : f32
    %3 = wasmssa.const -1.575000e+02 : f64
    wasmssa.return %0, %1, %2, %3 : i32, i64, f32, f64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{exported, functionType = () -> (i32, i64, f32, f64), sym_name = "get_some_const"}> ({
    %0 = "wasmssa.const"() <{value = 17 : i32}> : () -> i32
    %1 = "wasmssa.const"() <{value = -163 : i64}> : () -> i64
    %2 = "wasmssa.const"() <{value = 3.140000e+00 : f32}> : () -> f32
    %3 = "wasmssa.const"() <{value = -1.575000e+02 : f64}> : () -> f64
    "wasmssa.return"(%0, %1, %2, %3) : (i32, i64, f32, f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
