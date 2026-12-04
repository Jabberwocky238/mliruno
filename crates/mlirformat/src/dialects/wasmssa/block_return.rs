#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.block_return`: Return from the current block
///
/// Escape from the current nesting level and return the control flow to its successor.
/// Optionally, mark the arguments that should be transfered to the successor block.
///
/// This shouldn't be confused with branch operations that targets the label defined
/// by the nesting level operation.
///
/// For instance, a `wasmssa.block_return` in a loop will give back control to the
/// successor of the loop, where a `branch` targeting the loop will flow back to the entry block of the loop.
///
/// Example:
///
/// ```mlir
/// wasmssa.block_return
/// ```
#[mlir::op(
    "wasmssa.block_return",
    format = "($inputs^ `:` type($inputs))? attr-dict",
    traits(IsTerminator),
    types("inputs" = Tp::Or(&[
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
    ]))
)]
pub struct BlockReturnOp<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    pub inputs_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept block_return_upstream {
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
        accept block_return_cover_0 {
            input: r#"wasmssa.func @func_1(%arg0 : !wasmssa<local ref to i32>) -> i32 {
  %cond = wasmssa.local_get %arg0 : ref to i32
  %var = wasmssa.local of type i32
  %zero = wasmssa.const 0
  wasmssa.if %cond : {
    %c1 = wasmssa.const 1 : i32
    wasmssa.local_set %var : ref to i32 to %c1 : i32
    wasmssa.block_return
  } >^bb1
 ^bb1:
  %res = wasmssa.local_get %var : ref to i32
  wasmssa.return %res : i32
}
"#,
            custom: r#"module {
  wasmssa.func @func_1(%arg0: !wasmssa<local ref to i32>) -> i32 {
    %0 = wasmssa.local_get %arg0 : ref to i32
    %1 = wasmssa.local of type i32
    %2 = wasmssa.const 0 : i64
    wasmssa.if %0 : {
      %4 = wasmssa.const 1 : i32
      wasmssa.local_set %1 : ref to i32 to %4 : i32
      wasmssa.block_return
    } > ^bb1
  ^bb1:  // pred: ^bb0
    %3 = wasmssa.local_get %1 : ref to i32
    wasmssa.return %3 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = (i32) -> i32, sym_name = "func_1"}> ({
  ^bb0(%arg0: !wasmssa<local ref to i32>):
    %0 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to i32>) -> i32
    %1 = "wasmssa.local"() <{type = i32}> : () -> !wasmssa<local ref to i32>
    %2 = "wasmssa.const"() <{value = 0 : i64}> : () -> i64
    "wasmssa.if"(%0)[^bb1] ({
      %4 = "wasmssa.const"() <{value = 1 : i32}> : () -> i32
      "wasmssa.local_set"(%1, %4) : (!wasmssa<local ref to i32>, i32) -> ()
      "wasmssa.block_return"() : () -> ()
    }, {
    }) : (i32) -> ()
  ^bb1:  // pred: ^bb0
    %3 = "wasmssa.local_get"(%1) : (!wasmssa<local ref to i32>) -> i32
    "wasmssa.return"(%3) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
