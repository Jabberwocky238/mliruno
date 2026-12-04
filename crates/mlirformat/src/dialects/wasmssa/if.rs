#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.if`: Execute the if region if condition value is non-zero, the else region otherwise.
///
/// Execute the if region if the condition is non-zero. Otherwise the else region is executed.
/// The else region can be empty but must return the same datatype as the if region.
/// If clauses can be nested.
///
///  Example:
///
/// ```mlir
///  // Runs the if clause is %a is non-zero
///  wasmssa.if %a {
///     // Execute if %a is non-zero
///  } else {
///     // else clause
///  }
/// ```
///
#[mlir::op(
    "wasmssa.if",
    format = "$condition (`(`$inputs^`)` `:` type($inputs))? attr-dict  `:` $if custom<ElseRegion>($else) `>` $target",
    traits(IsTerminator),
    types(
        "condition" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "inputs" = Tp::Or(&[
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
pub struct IfOp<'a> {
    #[slot(condition_ty)]
    pub condition: ValueId,
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[region(name = "if")]
    pub if_: RegionId,
    #[region(name = "else")]
    pub else_: RegionId,
    #[successor]
    pub target: BlockId,
    #[dtype(is = i32)]
    pub condition_ty: Type<'a>,
    pub inputs_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept if_upstream {
            input: r#"wasmssa.func @func_0(%arg0 : !wasmssa<local ref to i32>) -> i32 {
  %cond = wasmssa.local_get %arg0 : ref to i32
  wasmssa.if %cond : {
    %c0 = wasmssa.const 0.5 : f32
    wasmssa.block_return %c0 : f32
  } else {
   %c1 = wasmssa.const 0.25 : f32
   wasmssa.block_return %c1 : f32
  } >^bb1
 ^bb1(%retVal: f32):
  wasmssa.return %retVal : f32
}
"#,
            custom: r#"module {
  wasmssa.func @func_0(%arg0: !wasmssa<local ref to i32>) -> i32 {
    %0 = wasmssa.local_get %arg0 : ref to i32
    wasmssa.if %0 : {
      %2 = wasmssa.const 5.000000e-01 : f32
      wasmssa.block_return %2 : f32
    } "else "{
      %2 = wasmssa.const 2.500000e-01 : f32
      wasmssa.block_return %2 : f32
    }> ^bb1
  ^bb1(%1: f32):  // pred: ^bb0
    wasmssa.return %1 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = (i32) -> i32, sym_name = "func_0"}> ({
  ^bb0(%arg0: !wasmssa<local ref to i32>):
    %0 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to i32>) -> i32
    "wasmssa.if"(%0)[^bb1] ({
      %3 = "wasmssa.const"() <{value = 5.000000e-01 : f32}> : () -> f32
      "wasmssa.block_return"(%3) : (f32) -> ()
    }, {
      %2 = "wasmssa.const"() <{value = 2.500000e-01 : f32}> : () -> f32
      "wasmssa.block_return"(%2) : (f32) -> ()
    }) : (i32) -> ()
  ^bb1(%1: f32):  // pred: ^bb0
    "wasmssa.return"(%1) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept if_variant7_hand_cover_0 {
            input: r#"wasmssa.func @f() -> i32 {
  %a = wasmssa.const 1 : i32
  %c = wasmssa.const 2 : i32
  wasmssa.if %c(%a) : i32 : {
  ^bb0(%x: i32):
    wasmssa.block_return %x : i32
  } > ^bb1
^bb1(%r: i32):
  wasmssa.return %r : i32
}
"#,
            custom: r#"module {
  wasmssa.func @f() -> i32 {
    %0 = wasmssa.const 1 : i32
    %1 = wasmssa.const 2 : i32
    wasmssa.if %1(%0) : i32 : {
    ^bb0(%arg0: i32):
      wasmssa.block_return %arg0 : i32
    } > ^bb1
  ^bb1(%2: i32):  // pred: ^bb0
    wasmssa.return %2 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = () -> i32, sym_name = "f"}> ({
    %0 = "wasmssa.const"() <{value = 1 : i32}> : () -> i32
    %1 = "wasmssa.const"() <{value = 2 : i32}> : () -> i32
    "wasmssa.if"(%1, %0)[^bb1] ({
    ^bb0(%arg0: i32):
      "wasmssa.block_return"(%arg0) : (i32) -> ()
    }, {
    }) : (i32, i32) -> ()
  ^bb1(%2: i32):  // pred: ^bb0
    "wasmssa.return"(%2) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
