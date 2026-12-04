#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `bufferization.to_tensor`: create a tensor-like type from a buffer-like type
///
/// An operation that creates a tensor from a buffer. The result value is a
/// tensor-like type that must match the corresponding buffer-like operand as
/// per TensorLikeType::verifyCompatibleBufferType(). For builtins (TensorType
/// and BaseMemRefType), this means that shapes and element types match between
/// the tensor and the buffer.
///
/// The opposite of this op is `to_buffer`. Together, these two ops are
/// useful for source/target materializations when doing type conversions
/// involving tensors and buffers.
///
/// Example:
///
/// ```mlir
/// // Produces a value of tensor<4x?xf32> type.
/// %t = bufferization.to_tensor %m : memref<4x?xf32, #layout, 0> to tensor<4x?xf32>
/// ```
///
/// If the `writable` unit attribute is set, the produced tensor is considered
/// "writable" during bufferization. Otherwise, every OpOperand that bufferizes
/// to a write to the future buffer of the resulting tensor (or an alias
/// thereof) will bufferize out-of-place to prevent emitting any writes to
/// `memref` during bufferization.
///
/// The `restrict` unit attribute (similar to the C `restrict` keyword)
/// indicates that the produced tensor result is the only way for the tensor
/// IR to gain access to the `memref` operand (or an alias thereof). E.g.,
/// there must be no other `to_tensor` op with the same or with an aliasing
/// `memref` operand.
///
/// Note: Only `to_tensor` ops with the `restrict` unit attribute are supported
/// by One-Shot Bufferize. Other IR is rejected. (To support `to_tensor`
/// without `restrict`, One-Shot Bufferize would have to analyze memref IR.)
/// Ops that have incorrect usage of `restrict` may bufferize incorrectly.
///
/// Example:
///
/// ```text
/// %t = bufferization.to_tensor %m restrict writable : memref<4xf32> to tensor<4xf32>
///
/// // %t is writable, so the tensor.insert may bufferize in-place in the
/// // absence of other conflicts.
/// %r = tensor.insert %f into %t[%idx] : tensor<4xf32>
/// ```
///
/// `to_tensor` ops are not bufferized. They are expected to fold away after
/// bufferization. If there are non-bufferizable ops in the IR and
/// `allowUnknownOps` is set, they may be part of the resulting IR and not fold
/// away. However, such IR is no longer bufferizable with One-Shot Bufferize.
#[mlir::op(
    "bufferization.to_tensor",
    format = "$buffer (`restrict` $restrict^)? (`writable` $writable^)? attr-dict `:` type($buffer) `to` type($result)",
    results(result),
    traits(
        SameOperandsAndResultElementType,
        SameOperandsAndResultShape
    ),
    effects(read(operand = 0)),
    ods(
        "restrict" = C::Unit,
        "writable" = C::Unit
    )
)]
pub struct ToTensorOp<'a> {
    #[slot(buffer_ty)]
    pub buffer: ValueId,
    pub restrict: bool,
    pub writable: bool,
    pub buffer_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept to_tensor_accept_0 {
            input: r#"func.func @dim_of_tensor_load(%arg0: memref<?xf32>) -> index {
  %c0 = arith.constant 0 : index
  %0 = bufferization.to_tensor %arg0 : memref<?xf32> to tensor<?xf32>
  %1 = tensor.dim %0, %c0 : tensor<?xf32>
  return %1 : index
}
"#,
            custom: r#"module {
  func.func @dim_of_tensor_load(%arg0: memref<?xf32>) -> index {
    %c0 = arith.constant 0 : index
    %0 = bufferization.to_tensor %arg0 : memref<?xf32> to tensor<?xf32>
    %dim = tensor.dim %0, %c0 : tensor<?xf32>
    return %dim : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32>) -> index, sym_name = "dim_of_tensor_load"}> ({
  ^bb0(%arg0: memref<?xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "bufferization.to_tensor"(%arg0) : (memref<?xf32>) -> tensor<?xf32>
    %2 = "tensor.dim"(%1, %0) : (tensor<?xf32>, index) -> index
    "func.return"(%2) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept to_tensor_accept_1 {
            input: r#"func.func @tensor_load_of_buffer_cast(%arg0: tensor<?xf32>) -> tensor<?xf32> {
  %0 = bufferization.to_buffer %arg0 : tensor<?xf32> to memref<?xf32>
  %1 = bufferization.to_tensor %0 : memref<?xf32> to tensor<?xf32>
  return %1 : tensor<?xf32>
}
"#,
            custom: r#"module {
  func.func @tensor_load_of_buffer_cast(%arg0: tensor<?xf32>) -> tensor<?xf32> {
    %0 = bufferization.to_buffer %arg0 : tensor<?xf32> to memref<?xf32>
    %1 = bufferization.to_tensor %0 : memref<?xf32> to tensor<?xf32>
    return %1 : tensor<?xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?xf32>) -> tensor<?xf32>, sym_name = "tensor_load_of_buffer_cast"}> ({
  ^bb0(%arg0: tensor<?xf32>):
    %0 = "bufferization.to_buffer"(%arg0) : (tensor<?xf32>) -> memref<?xf32>
    %1 = "bufferization.to_tensor"(%0) : (memref<?xf32>) -> tensor<?xf32>
    "func.return"(%1) : (tensor<?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept to_tensor_accept_2 {
            input: r#"func.func @buffer_cast_of_tensor_load(%arg0: memref<?xf32>) -> memref<?xf32> {
  %0 = bufferization.to_tensor %arg0 : memref<?xf32> to tensor<?xf32>
  %1 = bufferization.to_buffer %0 : tensor<?xf32> to memref<?xf32>
  return %1 : memref<?xf32>
}
"#,
            custom: r#"module {
  func.func @buffer_cast_of_tensor_load(%arg0: memref<?xf32>) -> memref<?xf32> {
    %0 = bufferization.to_tensor %arg0 : memref<?xf32> to tensor<?xf32>
    %1 = bufferization.to_buffer %0 : tensor<?xf32> to memref<?xf32>
    return %1 : memref<?xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32>) -> memref<?xf32>, sym_name = "buffer_cast_of_tensor_load"}> ({
  ^bb0(%arg0: memref<?xf32>):
    %0 = "bufferization.to_tensor"(%arg0) : (memref<?xf32>) -> tensor<?xf32>
    %1 = "bufferization.to_buffer"(%0) : (tensor<?xf32>) -> memref<?xf32>
    "func.return"(%1) : (memref<?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept to_tensor_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32>) -> index, sym_name = "dim_of_tensor_load"}> ({
  ^bb0(%arg0: memref<?xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "bufferization.to_tensor"(%arg0) <{restrict = unit}> : (memref<?xf32>) -> tensor<?xf32>
    %2 = "tensor.dim"(%1, %0) : (tensor<?xf32>, index) -> index
    "func.return"(%2) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @dim_of_tensor_load(%arg0: memref<?xf32>) -> index {
    %c0 = arith.constant 0 : index
    %0 = bufferization.to_tensor %arg0 restrict : memref<?xf32> to tensor<?xf32>
    %dim = tensor.dim %0, %c0 : tensor<?xf32>
    return %dim : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32>) -> index, sym_name = "dim_of_tensor_load"}> ({
  ^bb0(%arg0: memref<?xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "bufferization.to_tensor"(%arg0) <{restrict}> : (memref<?xf32>) -> tensor<?xf32>
    %2 = "tensor.dim"(%1, %0) : (tensor<?xf32>, index) -> index
    "func.return"(%2) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept to_tensor_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32>) -> index, sym_name = "dim_of_tensor_load"}> ({
  ^bb0(%arg0: memref<?xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "bufferization.to_tensor"(%arg0) <{writable = unit}> : (memref<?xf32>) -> tensor<?xf32>
    %2 = "tensor.dim"(%1, %0) : (tensor<?xf32>, index) -> index
    "func.return"(%2) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @dim_of_tensor_load(%arg0: memref<?xf32>) -> index {
    %c0 = arith.constant 0 : index
    %0 = bufferization.to_tensor %arg0 writable : memref<?xf32> to tensor<?xf32>
    %dim = tensor.dim %0, %c0 : tensor<?xf32>
    return %dim : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32>) -> index, sym_name = "dim_of_tensor_load"}> ({
  ^bb0(%arg0: memref<?xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "bufferization.to_tensor"(%arg0) <{writable}> : (memref<?xf32>) -> tensor<?xf32>
    %2 = "tensor.dim"(%1, %0) : (tensor<?xf32>, index) -> index
    "func.return"(%2) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
