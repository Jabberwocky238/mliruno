#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.yield`: Acc yield and termination operation
///
/// `acc.yield` is a special terminator operation for block inside regions in
/// various acc ops (including parallel, loop, atomic.update). It returns values
/// to the immediately enclosing acc op.
#[mlir::op(
    "acc.yield",
    format = "attr-dict ($operands^ `:` type($operands))?",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        HasParent = [
            FirstprivateRecipeOp,
            LoopOp,
            ParallelOp,
            PrivateRecipeOp,
            ReductionRecipeOp,
            ReductionInitOp,
            ReductionCombineRegionOp,
            SerialOp,
            AtomicUpdateOp,
            crate::dialects::acc::ComputeRegionOp
        ],
        IsTerminator,
        ReturnLike
    ),
    effects(),
    types("operands" = Tp::Not(&Tp::Token))
)]
pub struct YieldOp<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub operands_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept yield_accept_0 {
            input: r#"func.func @update_no_op(%x : memref<i32>) {
  acc.atomic.update %x : memref<i32> {
  ^bb0(%xval : i32):
    acc.yield %xval : i32
  }
  return
}
"#,
            custom: r#"module {
  func.func @update_no_op(%arg0: memref<i32>) {
    acc.atomic.update %arg0 : memref<i32> {
    ^bb0(%arg1: i32):
      acc.yield %arg1 : i32
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<i32>) -> (), sym_name = "update_no_op"}> ({
  ^bb0(%arg0: memref<i32>):
    "acc.atomic.update"(%arg0) ({
    ^bb0(%arg1: i32):
      "acc.yield"(%arg1) : (i32) -> ()
    }) : (memref<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept yield_accept_1 {
            input: r#"func.func @acc_unstructured_loop() {
  acc.loop {
    acc.yield
  } attributes {independent = [#acc.device_type<none>], unstructured}
  return
}
"#,
            custom: r#"module {
  func.func @acc_unstructured_loop() {
    acc.loop {
      acc.yield
    } attributes {independent = [#acc.device_type<none>], unstructured}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "acc_unstructured_loop"}> ({
    "acc.loop"() <{independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>, unstructured}> ({
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept yield_accept_2 {
            input: r#"func.func @update_write_op(%x : memref<i32>, %value: i32) {
  acc.atomic.update %x : memref<i32> {
  ^bb0(%xval : i32):
    acc.yield %value : i32
  }
  return
}
"#,
            custom: r#"module {
  func.func @update_write_op(%arg0: memref<i32>, %arg1: i32) {
    acc.atomic.update %arg0 : memref<i32> {
    ^bb0(%arg2: i32):
      acc.yield %arg1 : i32
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<i32>, i32) -> (), sym_name = "update_write_op"}> ({
  ^bb0(%arg0: memref<i32>, %arg1: i32):
    "acc.atomic.update"(%arg0) ({
    ^bb0(%arg2: i32):
      "acc.yield"(%arg1) : (i32) -> ()
    }) : (memref<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
