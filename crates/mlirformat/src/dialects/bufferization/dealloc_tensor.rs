#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `bufferization.dealloc_tensor`: release underlying storage format of given tensor
///
/// `bufferization.dealloc_tensor` is a buffer deallocation in tensor land. This
/// op can be used for manual buffer deallocation. Some bufferizations (such as
/// One-Shot Bufferize) take care of buffer deallocation, in which case this op
/// is usually not needed. Details can be found in the documentation of the
/// respective bufferization passes.
///
/// In case of a dense tensor, this op lowers to a `memref.dealloc` op during
/// bufferization.
///
/// In case of a sparse tensor, this op releases the underlying sparse storage
/// format for a tensor that materialized earlier through a `new` operation, a
/// `convert` operation with annotated destination tensor type (unless the
/// convert is folded away), or a `bufferization.alloc_tensor` operation. The
/// release operation should only be called once for any materialized tensor.
/// After this operation, any subsequent `memref` querying operation on the
/// tensor returns undefined results.
///
/// Example:
///
/// ```mlir
/// bufferization.dealloc_tensor %tensor : tensor<1024x1024xf64, #CSR>
/// ```
#[mlir::op(
    "bufferization.dealloc_tensor",
    format = "$tensor attr-dict `:` type($tensor)",
    kinds(operands = [K::Tensor]),
    types("tensor" = Tp::And(&[
        Tp::Tensor,
        Tp::Elem(&Tp::Not(&Tp::Token))
    ]))
)]
pub struct DeallocTensorOp<'a> {
    #[slot(tensor_ty)]
    pub tensor: ValueId,
    pub tensor_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept dealloc_tensor_accept_0 {
            input: r#"#SparseVector = #sparse_tensor.encoding<{map = (d0) -> (d0 : compressed)}>

func.func @sparse_dealloc(%arg0: tensor<128xf64, #SparseVector>) {
  bufferization.dealloc_tensor %arg0 : tensor<128xf64, #SparseVector>
  return
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>
module {
  func.func @sparse_dealloc(%arg0: tensor<128xf64, #sparse>) {
    bufferization.dealloc_tensor %arg0 : tensor<128xf64, #sparse>
    return
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<128xf64, #sparse>) -> (), sym_name = "sparse_dealloc"}> ({
  ^bb0(%arg0: tensor<128xf64, #sparse>):
    "bufferization.dealloc_tensor"(%arg0) : (tensor<128xf64, #sparse>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept dealloc_tensor_accept_1 {
            input: r#"#Tensor1  = #sparse_tensor.encoding<{
  map = (d0, d1) -> (d0 : compressed, d1 : compressed)
}>

module {
  func.func @main() {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c2 = arith.constant 2 : index
    %d0 = arith.constant 0.0 : f64

    %ti = arith.constant sparse<[[0, 0], [0, 7], [1, 2], [4, 2], [5, 3], [6, 4], [6, 6], [9, 7]],
                          [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]> : tensor<10x8xf64>

    %ts = sparse_tensor.convert %ti : tensor<10x8xf64> to tensor<10x8xf64, #Tensor1>

    sparse_tensor.print %ts : tensor<10x8xf64, #Tensor1>

    bufferization.dealloc_tensor %ts : tensor<10x8xf64, #Tensor1>

    return
  }
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed, d1 : compressed) }>
module {
  func.func @main() {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c2 = arith.constant 2 : index
    %cst = arith.constant 0.000000e+00 : f64
    %cst_0 = arith.constant sparse<[[0, 0], [0, 7], [1, 2], [4, 2], [5, 3], [6, 4], [6, 6], [9, 7]], [1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00, 5.000000e+00, 6.000000e+00, 7.000000e+00, 8.000000e+00]> : tensor<10x8xf64>
    %0 = sparse_tensor.convert %cst_0 : tensor<10x8xf64> to tensor<10x8xf64, #sparse>
    sparse_tensor.print %0 : tensor<10x8xf64, #sparse>
    bufferization.dealloc_tensor %0 : tensor<10x8xf64, #sparse>
    return
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed, d1 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 2 : index}> : () -> index
    %3 = "arith.constant"() <{value = 0.000000e+00 : f64}> : () -> f64
    %4 = "arith.constant"() <{value = sparse<[[0, 0], [0, 7], [1, 2], [4, 2], [5, 3], [6, 4], [6, 6], [9, 7]], [1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00, 5.000000e+00, 6.000000e+00, 7.000000e+00, 8.000000e+00]> : tensor<10x8xf64>}> : () -> tensor<10x8xf64>
    %5 = "sparse_tensor.convert"(%4) : (tensor<10x8xf64>) -> tensor<10x8xf64, #sparse>
    "sparse_tensor.print"(%5) : (tensor<10x8xf64, #sparse>) -> ()
    "bufferization.dealloc_tensor"(%5) : (tensor<10x8xf64, #sparse>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept dealloc_tensor_accept_2 {
            input: r#"#CSR_hi = #sparse_tensor.encoding<{
  map = (i, j) -> ( i : dense, j : loose_compressed)
}>

module {
  func.func @main() {
    %c0 = arith.constant 0 : index
    %f0 = arith.constant 0.0 : f64
    %d = arith.constant dense<[[ 1.0,  2.0,  3.0,  4.0 ],
                               [ 5.0,  6.0,  7.0,  8.0 ],
                               [ 0.0,  0.0,  5.5,  0.0 ],
                               [ 9.0, 10.0, 11.0, 12.0 ],
                               [13.0, 14.0, 15.0, 16.0 ]]> : tensor<5x4xf64>
    %s = sparse_tensor.convert %d : tensor<5x4xf64> to tensor<5x4xf64, #CSR_hi>

    sparse_tensor.print %s : tensor<5x4xf64, #CSR_hi>

    bufferization.dealloc_tensor %s: tensor<5x4xf64, #CSR_hi>

    return
  }
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : loose_compressed) }>
module {
  func.func @main() {
    %c0 = arith.constant 0 : index
    %cst = arith.constant 0.000000e+00 : f64
    %cst_0 = arith.constant dense<[[1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00], [5.000000e+00, 6.000000e+00, 7.000000e+00, 8.000000e+00], [0.000000e+00, 0.000000e+00, 5.500000e+00, 0.000000e+00], [9.000000e+00, 1.000000e+01, 1.100000e+01, 1.200000e+01], [1.300000e+01, 1.400000e+01, 1.500000e+01, 1.600000e+01]]> : tensor<5x4xf64>
    %0 = sparse_tensor.convert %cst_0 : tensor<5x4xf64> to tensor<5x4xf64, #sparse>
    sparse_tensor.print %0 : tensor<5x4xf64, #sparse>
    bufferization.dealloc_tensor %0 : tensor<5x4xf64, #sparse>
    return
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : loose_compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 0.000000e+00 : f64}> : () -> f64
    %2 = "arith.constant"() <{value = dense<[[1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00], [5.000000e+00, 6.000000e+00, 7.000000e+00, 8.000000e+00], [0.000000e+00, 0.000000e+00, 5.500000e+00, 0.000000e+00], [9.000000e+00, 1.000000e+01, 1.100000e+01, 1.200000e+01], [1.300000e+01, 1.400000e+01, 1.500000e+01, 1.600000e+01]]> : tensor<5x4xf64>}> : () -> tensor<5x4xf64>
    %3 = "sparse_tensor.convert"(%2) : (tensor<5x4xf64>) -> tensor<5x4xf64, #sparse>
    "sparse_tensor.print"(%3) : (tensor<5x4xf64, #sparse>) -> ()
    "bufferization.dealloc_tensor"(%3) : (tensor<5x4xf64, #sparse>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
