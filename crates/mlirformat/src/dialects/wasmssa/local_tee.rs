#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.local_tee`: Set local to value and return the operand.
///
/// Sets the value of a local variable and returns it.
///
/// Example:
///
/// ```mlir
/// // Sets `%b`, to the value of `%c` and returns it in %a
///  %a = wasmssa.local_tee %b :  ref to i32 to %c : i32
/// ```
#[mlir::op(
    "wasmssa.local_tee",
    format = "$localVar `:` type($localVar) `to` $value `:` type($value) attr-dict",
    results(result),
    types(
        "localVar" = Tp::Dialect("wasmssa.local"),
        "value" = Tp::Or(&[
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Signless)
            ),
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64),
            Tp::Int(
                Some(128),
                Some(Sign::Signless)
            ),
            Tp::Dialect("wasmssa.funcref"),
            Tp::Dialect("wasmssa.externref")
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
            Tp::Float(FloatKind::F64),
            Tp::Int(
                Some(128),
                Some(Sign::Signless)
            ),
            Tp::Dialect("wasmssa.funcref"),
            Tp::Dialect("wasmssa.externref")
        ])
    )
)]
pub struct LocalTeeOp<'a> {
    #[slot(local_var_ty, name = "localVar")]
    pub local_var: ValueId,
    #[slot(value_ty)]
    pub value: ValueId,
    #[dtype(strip = "wasmssa.local")]
    pub local_var_ty: Type<'a>,
    pub value_ty: Type<'a>,
    #[dtype(el = local_var_ty)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept local_tee_accept_0 {
            input: r#"wasmssa.func exported @func_0() -> f32 {
  %0 = wasmssa.local of type f32
  %1 = wasmssa.local of type f32
  %2 = wasmssa.const 8.000000e+00 : f32
  wasmssa.local_set %0 : ref to f32 to %2 : f32
  %3 = wasmssa.local_get %0 : ref to f32
  %4 = wasmssa.const 1.200000e+01 : f32
  %5 = wasmssa.local_tee %1 : ref to f32 to %4 : f32
  %6 = wasmssa.add %3 %5 : f32
  wasmssa.return %6 : f32
}

wasmssa.func exported @func_1() -> i32 {
  %0 = wasmssa.local of type i32
  %1 = wasmssa.local of type i32
  %2 = wasmssa.const 8 : i32
  wasmssa.local_set %0 : ref to i32 to %2 : i32
  %3 = wasmssa.local_get %0 : ref to i32
  %4 = wasmssa.const 12 : i32
  %5 = wasmssa.local_tee %1 : ref to i32 to %4 : i32
  %6 = wasmssa.add %3 %5 : i32
  wasmssa.return %6 : i32
}

wasmssa.func exported @func_2(%arg0: !wasmssa<local ref to i32>) -> i32 {
  %1 = wasmssa.const 3 : i32
  wasmssa.local_set %arg0 : ref to i32 to %1 : i32
  %2 = wasmssa.local_get %arg0 : ref to i32
  wasmssa.return %2 : i32
}
"#,
            custom: r#"module {
  wasmssa.func exported @func_0() -> f32 {
    %0 = wasmssa.local of type f32
    %1 = wasmssa.local of type f32
    %2 = wasmssa.const 8.000000e+00 : f32
    wasmssa.local_set %0 : ref to f32 to %2 : f32
    %3 = wasmssa.local_get %0 : ref to f32
    %4 = wasmssa.const 1.200000e+01 : f32
    %5 = wasmssa.local_tee %1 : ref to f32 to %4 : f32
    %6 = wasmssa.add %3 %5 : f32
    wasmssa.return %6 : f32
  }
  wasmssa.func exported @func_1() -> i32 {
    %0 = wasmssa.local of type i32
    %1 = wasmssa.local of type i32
    %2 = wasmssa.const 8 : i32
    wasmssa.local_set %0 : ref to i32 to %2 : i32
    %3 = wasmssa.local_get %0 : ref to i32
    %4 = wasmssa.const 12 : i32
    %5 = wasmssa.local_tee %1 : ref to i32 to %4 : i32
    %6 = wasmssa.add %3 %5 : i32
    wasmssa.return %6 : i32
  }
  wasmssa.func exported @func_2(%arg0: !wasmssa<local ref to i32>) -> i32 {
    %0 = wasmssa.const 3 : i32
    wasmssa.local_set %arg0 : ref to i32 to %0 : i32
    %1 = wasmssa.local_get %arg0 : ref to i32
    wasmssa.return %1 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{exported, functionType = () -> f32, sym_name = "func_0"}> ({
    %9 = "wasmssa.local"() <{type = f32}> : () -> !wasmssa<local ref to f32>
    %10 = "wasmssa.local"() <{type = f32}> : () -> !wasmssa<local ref to f32>
    %11 = "wasmssa.const"() <{value = 8.000000e+00 : f32}> : () -> f32
    "wasmssa.local_set"(%9, %11) : (!wasmssa<local ref to f32>, f32) -> ()
    %12 = "wasmssa.local_get"(%9) : (!wasmssa<local ref to f32>) -> f32
    %13 = "wasmssa.const"() <{value = 1.200000e+01 : f32}> : () -> f32
    %14 = "wasmssa.local_tee"(%10, %13) : (!wasmssa<local ref to f32>, f32) -> f32
    %15 = "wasmssa.add"(%12, %14) : (f32, f32) -> f32
    "wasmssa.return"(%15) : (f32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{exported, functionType = () -> i32, sym_name = "func_1"}> ({
    %2 = "wasmssa.local"() <{type = i32}> : () -> !wasmssa<local ref to i32>
    %3 = "wasmssa.local"() <{type = i32}> : () -> !wasmssa<local ref to i32>
    %4 = "wasmssa.const"() <{value = 8 : i32}> : () -> i32
    "wasmssa.local_set"(%2, %4) : (!wasmssa<local ref to i32>, i32) -> ()
    %5 = "wasmssa.local_get"(%2) : (!wasmssa<local ref to i32>) -> i32
    %6 = "wasmssa.const"() <{value = 12 : i32}> : () -> i32
    %7 = "wasmssa.local_tee"(%3, %6) : (!wasmssa<local ref to i32>, i32) -> i32
    %8 = "wasmssa.add"(%5, %7) : (i32, i32) -> i32
    "wasmssa.return"(%8) : (i32) -> ()
  }) : () -> ()
  "wasmssa.func"() <{exported, functionType = (i32) -> i32, sym_name = "func_2"}> ({
  ^bb0(%arg0: !wasmssa<local ref to i32>):
    %0 = "wasmssa.const"() <{value = 3 : i32}> : () -> i32
    "wasmssa.local_set"(%arg0, %0) : (!wasmssa<local ref to i32>, i32) -> ()
    %1 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to i32>) -> i32
    "wasmssa.return"(%1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
