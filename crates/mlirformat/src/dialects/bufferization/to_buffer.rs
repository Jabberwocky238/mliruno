#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `bufferization.to_buffer`: cast a tensor-like type to buffer-like type
///
/// An operation that returns the future buffer of a `tensor`.
///
/// ```mlir
/// // Result type is memref<4x?xf32, #layout, 0>
/// %m = bufferization.to_buffer %t : tensor<4x?xf32> to memref<4x?xf32, #layout, 0>
/// ```
///
/// This operation is a specialized variant of the built-in
/// `unrealized_conversion_cast` and is used to make sure that the IR stays
/// valid at any point during the bufferization.
///
/// The `read_only` attribute can optionally be set, indicating to the
/// bufferization that the buffer returned by this op (or an alias created from
/// the returned buffer) will not be written to.
#[mlir::op(
    "bufferization.to_buffer",
    format = "$tensor (`read_only` $read_only^)? attr-dict `:` type($tensor) `to` type($buffer)",
    results(buffer),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultElementType,
        SameOperandsAndResultShape
    ),
    effects(),
    ods("read_only" = C::Unit)
)]
pub struct ToBufferOp<'a> {
    #[slot(tensor_ty)]
    pub tensor: ValueId,
    pub read_only: bool,
    pub tensor_ty: Type<'a>,
    pub buffer: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept to_buffer_accept_0 {
            input: r#"func.func @builtin_unranked(%t: tensor<*xf32>) -> (memref<*xf32>)
{
  %0 = bufferization.to_buffer %t : tensor<*xf32> to memref<*xf32>
  return %0 : memref<*xf32>
}
"#,
            custom: r#"module {
  func.func @builtin_unranked(%arg0: tensor<*xf32>) -> memref<*xf32> {
    %0 = bufferization.to_buffer %arg0 : tensor<*xf32> to memref<*xf32>
    return %0 : memref<*xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<*xf32>) -> memref<*xf32>, sym_name = "builtin_unranked"}> ({
  ^bb0(%arg0: tensor<*xf32>):
    %0 = "bufferization.to_buffer"(%arg0) : (tensor<*xf32>) -> memref<*xf32>
    "func.return"(%0) : (memref<*xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept to_buffer_accept_1 {
            input: r#"func.func @builtin_ranked(%t: tensor<42xf32>) -> (memref<42xf32>)
{
  %0 = bufferization.to_buffer %t : tensor<42xf32> to memref<42xf32>
  return %0 : memref<42xf32>
}
"#,
            custom: r#"module {
  func.func @builtin_ranked(%arg0: tensor<42xf32>) -> memref<42xf32> {
    %0 = bufferization.to_buffer %arg0 : tensor<42xf32> to memref<42xf32>
    return %0 : memref<42xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<42xf32>) -> memref<42xf32>, sym_name = "builtin_ranked"}> ({
  ^bb0(%arg0: tensor<42xf32>):
    %0 = "bufferization.to_buffer"(%arg0) : (tensor<42xf32>) -> memref<42xf32>
    "func.return"(%0) : (memref<42xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept to_buffer_accept_2 {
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
        accept to_buffer_cover_0 {
            input: r#"func.func @tensor_cast_to_unranked_buffer(%arg0 : tensor<4x6x16x32xi8>) ->
  memref<*xi8> {
  %0 = tensor.cast %arg0 : tensor<4x6x16x32xi8> to tensor<*xi8>
  %1 = bufferization.to_buffer %0 read_only : tensor<*xi8> to memref<*xi8>
  return %1 : memref<*xi8>
}
"#,
            custom: r#"module {
  func.func @tensor_cast_to_unranked_buffer(%arg0: tensor<4x6x16x32xi8>) -> memref<*xi8> {
    %cast = tensor.cast %arg0 : tensor<4x6x16x32xi8> to tensor<*xi8>
    %0 = bufferization.to_buffer %cast read_only : tensor<*xi8> to memref<*xi8>
    return %0 : memref<*xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<4x6x16x32xi8>) -> memref<*xi8>, sym_name = "tensor_cast_to_unranked_buffer"}> ({
  ^bb0(%arg0: tensor<4x6x16x32xi8>):
    %0 = "tensor.cast"(%arg0) : (tensor<4x6x16x32xi8>) -> tensor<*xi8>
    %1 = "bufferization.to_buffer"(%0) <{read_only}> : (tensor<*xi8>) -> memref<*xi8>
    "func.return"(%1) : (memref<*xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
