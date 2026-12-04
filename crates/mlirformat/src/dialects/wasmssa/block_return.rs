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
#[mlir::op("wasmssa.block_return", format = "($inputs^ `:` type($inputs))? attr-dict", traits(IsTerminator))]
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
    }
}
