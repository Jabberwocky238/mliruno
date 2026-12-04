#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tensor.generate`: Creates a dynamically sized tensor from elements
///
/// This operation creates a dynamically sized tensor with elements of any type.
/// It expects one index operand per dynamic extent of the result tensor.
///
/// The body region defines the tensor's elements. It takes index operands as
/// its region arguments that span the index space. The element at the given
/// position is yielded with the `yield` operation (see `YieldOp`). There is
/// no defined ordering to the invocations of the body. It is conceptually
/// a "parallel map" operation.
///
/// Example:
///
/// ```mlir
///   %tnsr = tensor.generate %m, %n {
///   ^bb0(%i : index, %j : index, %k : index):
///     ...
///     yield %elem : f32
///   } : tensor<?x3x?f32>
/// ```
#[mlir::op(
    "tensor.generate",
    asm_name = "generated",
    format = "$dynamicExtents $body attr-dict `:` type($result)",
    results(result),
    traits(
        HasRecursiveMemoryEffects,
        SingleBlock,
        SingleBlockImplicitTerminator = YieldOp
    ),
    kinds(results = [K::Tensor]),
    types(
        "dynamicExtents" = Tp::Index,
        "result" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct GenerateOp<'a> {
    #[slot(dynamic_extents_ty, name = "dynamicExtents")]
    pub dynamic_extents: Vec<ValueId>,
    pub body: RegionId,
    #[dtype(is = index)]
    pub dynamic_extents_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept generate_accept_0 {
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
        accept generate_accept_1 {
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
        accept generate_accept_2 {
            input: r#"func.func @to_buffer_not_read_only(%idx : index, %f: f32) -> f32 {
  %t = tensor.generate {
  ^bb0(%i : index):
    tensor.yield %f : f32
  } : tensor<5xf32>
  %m = bufferization.to_buffer %t : tensor<5xf32> to memref<5xf32>
  %2 = tensor.extract %t[%idx] : tensor<5xf32>
  return %2 : f32
}
"#,
            custom: r#"module {
  func.func @to_buffer_not_read_only(%arg0: index, %arg1: f32) -> f32 {
    %generated = tensor.generate  {
    ^bb0(%arg2: index):
      tensor.yield %arg1 : f32
    } : tensor<5xf32>
    %0 = bufferization.to_buffer %generated : tensor<5xf32> to memref<5xf32>
    %extracted = tensor.extract %generated[%arg0] : tensor<5xf32>
    return %extracted : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, f32) -> f32, sym_name = "to_buffer_not_read_only"}> ({
  ^bb0(%arg0: index, %arg1: f32):
    %0 = "tensor.generate"() ({
    ^bb0(%arg2: index):
      "tensor.yield"(%arg1) : (f32) -> ()
    }) : () -> tensor<5xf32>
    %1 = "bufferization.to_buffer"(%0) : (tensor<5xf32>) -> memref<5xf32>
    %2 = "tensor.extract"(%0, %arg0) : (tensor<5xf32>, index) -> f32
    "func.return"(%2) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
