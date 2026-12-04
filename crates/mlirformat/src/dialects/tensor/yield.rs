#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tensor.yield`: Yield a value from a region
///
/// This operation is used to yield a single value from a within a region. It
/// is used to create dynamically sized tensors
/// (see `tensor.generate` and `tensor.pad` ops).
#[mlir::op(
    "tensor.yield",
    format = "$value attr-dict `:` type($value)",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        HasParent = [
            GenerateOp,
            PadOp
        ],
        IsTerminator,
        ReturnLike
    ),
    effects(),
    types("value" = Tp::Not(&Tp::Token))
)]
pub struct YieldOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    pub value_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept yield_accept_0 {
            input: r#"func.func @tensor.generate_static_and_dynamic(%arg0: index) -> tensor<16x?xindex> {
  %result = tensor.generate %arg0 {
  ^bb0(%i: index, %j: index):
    %sum = arith.addi %i, %j : index
    tensor.yield %sum : index
  } : tensor<16x?xindex>
  return %result : tensor<16x?xindex>
}
"#,
            custom: r#"module {
  func.func @tensor.generate_static_and_dynamic(%arg0: index) -> tensor<16x?xindex> {
    %generated = tensor.generate %arg0 {
    ^bb0(%arg1: index, %arg2: index):
      %0 = arith.addi %arg1, %arg2 : index
      tensor.yield %0 : index
    } : tensor<16x?xindex>
    return %generated : tensor<16x?xindex>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> tensor<16x?xindex>, sym_name = "tensor.generate_static_and_dynamic"}> ({
  ^bb0(%arg0: index):
    %0 = "tensor.generate"(%arg0) ({
    ^bb0(%arg1: index, %arg2: index):
      %1 = "arith.addi"(%arg1, %arg2) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      "tensor.yield"(%1) : (index) -> ()
    }) : (index) -> tensor<16x?xindex>
    "func.return"(%0) : (tensor<16x?xindex>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept yield_accept_1 {
            input: r#"func.func @pad_static(%arg0: tensor<3x4xf32>, %pad_value: f32) -> tensor<6x9xf32> {
  %0 = tensor.pad %arg0 low[1, 2] high[2, 3] {
    ^bb0(%arg1 : index, %arg2 : index):
      tensor.yield %pad_value : f32
    } : tensor<3x4xf32> to tensor<6x9xf32>
  return %0 : tensor<6x9xf32>
}
"#,
            custom: r#"module {
  func.func @pad_static(%arg0: tensor<3x4xf32>, %arg1: f32) -> tensor<6x9xf32> {
    %padded = tensor.pad %arg0 low[1, 2] high[2, 3] {
    ^bb0(%arg2: index, %arg3: index):
      tensor.yield %arg1 : f32
    } : tensor<3x4xf32> to tensor<6x9xf32>
    return %padded : tensor<6x9xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<3x4xf32>, f32) -> tensor<6x9xf32>, sym_name = "pad_static"}> ({
  ^bb0(%arg0: tensor<3x4xf32>, %arg1: f32):
    %0 = "tensor.pad"(%arg0) <{operandSegmentSizes = array<i32: 1, 0, 0>, static_high = array<i64: 2, 3>, static_low = array<i64: 1, 2>}> ({
    ^bb0(%arg2: index, %arg3: index):
      "tensor.yield"(%arg1) : (f32) -> ()
    }) : (tensor<3x4xf32>) -> tensor<6x9xf32>
    "func.return"(%0) : (tensor<6x9xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept yield_accept_2 {
            input: r#"func.func @tensor.generate(%m : index, %n : index)
    -> tensor<?x3x?xf32> {
  %tnsr = tensor.generate %m, %n {
    ^bb0(%i : index, %j : index, %k : index):
      %elem = arith.constant 8.0 : f32
      tensor.yield %elem : f32
  } : tensor<?x3x?xf32>
  return %tnsr : tensor<?x3x?xf32>
}
"#,
            custom: r#"module {
  func.func @tensor.generate(%arg0: index, %arg1: index) -> tensor<?x3x?xf32> {
    %generated = tensor.generate %arg0, %arg1 {
    ^bb0(%arg2: index, %arg3: index, %arg4: index):
      %cst = arith.constant 8.000000e+00 : f32
      tensor.yield %cst : f32
    } : tensor<?x3x?xf32>
    return %generated : tensor<?x3x?xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index) -> tensor<?x3x?xf32>, sym_name = "tensor.generate"}> ({
  ^bb0(%arg0: index, %arg1: index):
    %0 = "tensor.generate"(%arg0, %arg1) ({
    ^bb0(%arg2: index, %arg3: index, %arg4: index):
      %1 = "arith.constant"() <{value = 8.000000e+00 : f32}> : () -> f32
      "tensor.yield"(%1) : (f32) -> ()
    }) : (index, index) -> tensor<?x3x?xf32>
    "func.return"(%0) : (tensor<?x3x?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
