#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `sparse_tensor.new`: Materializes a new sparse tensor from given source
///
/// Materializes a sparse tensor with contents taken from an opaque pointer
/// provided by `source`. For targets that have access to a file system,
/// for example, this pointer may be a filename (or file) of a sparse
/// tensor in a particular external storage format. The form of the operation
/// is kept deliberately very general to allow for alternative implementations
/// in the future, such as pointers to buffers or runnable initialization
/// code. The operation is provided as an anchor that materializes a properly
/// typed sparse tensor with inital contents into a computation.
///
/// Reading in a symmetric matrix will result in just the lower/upper triangular
/// part of the matrix (so that only relevant information is stored). Proper
/// symmetry support for operating on symmetric matrices is still TBD.
///
/// Example:
///
/// ```mlir
/// sparse_tensor.new %source : !Source to tensor<1024x1024xf64, #CSR>
/// ```
#[mlir::op(
    "sparse_tensor.new",
    format = "$source attr-dict `:` type($source) `to` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(results = [K::Tensor]),
    types(
        "source" = Tp::Not(&Tp::Token),
        "result" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct NewOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    pub source_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept new_accept_0 {
            input: r#"#SparseVector = #sparse_tensor.encoding<{map = (d0) -> (d0 : compressed)}>

func.func @sparse_new(%arg0: !llvm.ptr) -> tensor<128xf64, #SparseVector> {
  %0 = sparse_tensor.new %arg0 : !llvm.ptr to tensor<128xf64, #SparseVector>
  return %0 : tensor<128xf64, #SparseVector>
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>
module {
  func.func @sparse_new(%arg0: !llvm.ptr) -> tensor<128xf64, #sparse> {
    %0 = sparse_tensor.new %arg0 : !llvm.ptr to tensor<128xf64, #sparse>
    return %0 : tensor<128xf64, #sparse>
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr) -> tensor<128xf64, #sparse>, sym_name = "sparse_new"}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "sparse_tensor.new"(%arg0) : (!llvm.ptr) -> tensor<128xf64, #sparse>
    "func.return"(%0) : (tensor<128xf64, #sparse>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept new_accept_1 {
            input: r#"#CSR = #sparse_tensor.encoding<{
  map = (d0, d1) -> (d0 : dense, d1 : compressed)
}>

#CSC = #sparse_tensor.encoding<{
  map = (d0, d1) -> (d1 : dense, d0 : compressed)
}>

#COO = #sparse_tensor.encoding<{
  map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton)
}>

func.func @sparse_new(%arg0: !llvm.ptr) -> tensor<?x?xf32, #CSR> {
  %0 = sparse_tensor.new %arg0 : !llvm.ptr to tensor<?x?xf32, #CSR>
  return %0 : tensor<?x?xf32, #CSR>
}

func.func @sparse_new_csc(%arg0: !llvm.ptr) -> tensor<?x?xf32, #CSC> {
  %0 = sparse_tensor.new %arg0 : !llvm.ptr to tensor<?x?xf32, #CSC>
  return %0 : tensor<?x?xf32, #CSC>
}

func.func @sparse_new_coo(%arg0: !llvm.ptr) -> tensor<?x?xf32, #COO> {
  %0 = sparse_tensor.new %arg0 : !llvm.ptr to tensor<?x?xf32, #COO>
  return %0 : tensor<?x?xf32, #COO>
}

func.func @sparse_out( %arg0: tensor<10x20xf32, #CSR>, %arg1: !llvm.ptr) -> () {
  sparse_tensor.out %arg0, %arg1 : tensor<10x20xf32, #CSR>, !llvm.ptr
  return
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : compressed) }>
#sparse1 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d1 : dense, d0 : compressed) }>
#sparse2 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton) }>
module {
  func.func @sparse_new(%arg0: !llvm.ptr) -> tensor<?x?xf32, #sparse> {
    %0 = sparse_tensor.new %arg0 : !llvm.ptr to tensor<?x?xf32, #sparse>
    return %0 : tensor<?x?xf32, #sparse>
  }
  func.func @sparse_new_csc(%arg0: !llvm.ptr) -> tensor<?x?xf32, #sparse1> {
    %0 = sparse_tensor.new %arg0 : !llvm.ptr to tensor<?x?xf32, #sparse1>
    return %0 : tensor<?x?xf32, #sparse1>
  }
  func.func @sparse_new_coo(%arg0: !llvm.ptr) -> tensor<?x?xf32, #sparse2> {
    %0 = sparse_tensor.new %arg0 : !llvm.ptr to tensor<?x?xf32, #sparse2>
    return %0 : tensor<?x?xf32, #sparse2>
  }
  func.func @sparse_out(%arg0: tensor<10x20xf32, #sparse>, %arg1: !llvm.ptr) {
    sparse_tensor.out %arg0, %arg1 : tensor<10x20xf32, #sparse>, !llvm.ptr
    return
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : compressed) }>
#sparse1 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d1 : dense, d0 : compressed) }>
#sparse2 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton) }>
"builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr) -> tensor<?x?xf32, #sparse>, sym_name = "sparse_new"}> ({
  ^bb0(%arg4: !llvm.ptr):
    %2 = "sparse_tensor.new"(%arg4) : (!llvm.ptr) -> tensor<?x?xf32, #sparse>
    "func.return"(%2) : (tensor<?x?xf32, #sparse>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!llvm.ptr) -> tensor<?x?xf32, #sparse1>, sym_name = "sparse_new_csc"}> ({
  ^bb0(%arg3: !llvm.ptr):
    %1 = "sparse_tensor.new"(%arg3) : (!llvm.ptr) -> tensor<?x?xf32, #sparse1>
    "func.return"(%1) : (tensor<?x?xf32, #sparse1>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!llvm.ptr) -> tensor<?x?xf32, #sparse2>, sym_name = "sparse_new_coo"}> ({
  ^bb0(%arg2: !llvm.ptr):
    %0 = "sparse_tensor.new"(%arg2) : (!llvm.ptr) -> tensor<?x?xf32, #sparse2>
    "func.return"(%0) : (tensor<?x?xf32, #sparse2>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<10x20xf32, #sparse>, !llvm.ptr) -> (), sym_name = "sparse_out"}> ({
  ^bb0(%arg0: tensor<10x20xf32, #sparse>, %arg1: !llvm.ptr):
    "sparse_tensor.out"(%arg0, %arg1) : (tensor<10x20xf32, #sparse>, !llvm.ptr) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept new_accept_2 {
            input: r#"!Filename = !llvm.ptr

#DCSR = #sparse_tensor.encoding<{
  map = (d0, d1) -> (d0 : compressed, d1 : compressed)
}>

#eltwise_mult = {
  indexing_maps = [
    affine_map<(i,j) -> (i,j)>  // X (out)
  ],
  iterator_types = ["parallel", "parallel"],
  doc = "X(i,j) *= X(i,j)"
}

module {
  func.func @kernel_eltwise_mult(%argx: tensor<?x?xf64, #DCSR>)
    -> tensor<?x?xf64, #DCSR> {
    %0 = linalg.generic #eltwise_mult
      outs(%argx: tensor<?x?xf64, #DCSR>) {
      ^bb(%x: f64):
        %0 = arith.mulf %x, %x : f64
        linalg.yield %0 : f64
    } -> tensor<?x?xf64, #DCSR>
    return %0 : tensor<?x?xf64, #DCSR>
  }

  func.func private @getTensorFilename(index) -> (!Filename)

  func.func @main() {
    %d0 = arith.constant 0.0 : f64
    %c0 = arith.constant 0 : index

    %fileName = call @getTensorFilename(%c0) : (index) -> (!Filename)
    %x = sparse_tensor.new %fileName : !Filename to tensor<?x?xf64, #DCSR>

    %0 = call @kernel_eltwise_mult(%x) : (tensor<?x?xf64, #DCSR>) -> tensor<?x?xf64, #DCSR>

    sparse_tensor.print %0 : tensor<?x?xf64, #DCSR>

    bufferization.dealloc_tensor %x : tensor<?x?xf64, #DCSR>

    return
  }
}
"#,
            custom: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed, d1 : compressed) }>
module {
  func.func @kernel_eltwise_mult(%arg0: tensor<?x?xf64, #sparse>) -> tensor<?x?xf64, #sparse> {
    %0 = linalg.generic {doc = "X(i,j) *= X(i,j)", indexing_maps = [#map], iterator_types = ["parallel", "parallel"]} outs(%arg0 : tensor<?x?xf64, #sparse>) {
    ^bb0(%out: f64):
      %1 = arith.mulf %out, %out : f64
      linalg.yield %1 : f64
    } -> tensor<?x?xf64, #sparse>
    return %0 : tensor<?x?xf64, #sparse>
  }
  func.func private @getTensorFilename(index) -> !llvm.ptr
  func.func @main() {
    %cst = arith.constant 0.000000e+00 : f64
    %c0 = arith.constant 0 : index
    %0 = call @getTensorFilename(%c0) : (index) -> !llvm.ptr
    %1 = sparse_tensor.new %0 : !llvm.ptr to tensor<?x?xf64, #sparse>
    %2 = call @kernel_eltwise_mult(%1) : (tensor<?x?xf64, #sparse>) -> tensor<?x?xf64, #sparse>
    sparse_tensor.print %2 : tensor<?x?xf64, #sparse>
    bufferization.dealloc_tensor %1 : tensor<?x?xf64, #sparse>
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed, d1 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x?xf64, #sparse>) -> tensor<?x?xf64, #sparse>, sym_name = "kernel_eltwise_mult"}> ({
  ^bb0(%arg0: tensor<?x?xf64, #sparse>):
    %5 = "linalg.generic"(%arg0) <{doc = "X(i,j) *= X(i,j)", indexing_maps = [#map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 0, 1>}> ({
    ^bb0(%arg1: f64):
      %6 = "arith.mulf"(%arg1, %arg1) <{fastmath = #arith.fastmath<none>}> : (f64, f64) -> f64
      "linalg.yield"(%6) : (f64) -> ()
    }) : (tensor<?x?xf64, #sparse>) -> tensor<?x?xf64, #sparse>
    "func.return"(%5) : (tensor<?x?xf64, #sparse>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index) -> !llvm.ptr, sym_name = "getTensorFilename", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "arith.constant"() <{value = 0.000000e+00 : f64}> : () -> f64
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "func.call"(%1) <{callee = @getTensorFilename}> : (index) -> !llvm.ptr
    %3 = "sparse_tensor.new"(%2) : (!llvm.ptr) -> tensor<?x?xf64, #sparse>
    %4 = "func.call"(%3) <{callee = @kernel_eltwise_mult}> : (tensor<?x?xf64, #sparse>) -> tensor<?x?xf64, #sparse>
    "sparse_tensor.print"(%4) : (tensor<?x?xf64, #sparse>) -> ()
    "bufferization.dealloc_tensor"(%3) : (tensor<?x?xf64, #sparse>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
